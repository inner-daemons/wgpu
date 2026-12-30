use std::{
    collections::{BTreeMap, BTreeSet},
    io::{BufRead, BufReader},
    path::Path,
    process::Stdio,
};

use anyhow::{bail, Context};

use crate::{
    cli::{ValidateHlslCommand, ValidateSubcommand},
    fs::open_file,
    path::join_path,
    process::{which, EasyCommand},
};

type Job = Box<dyn FnOnce() -> anyhow::Result<()> + Send + std::panic::UnwindSafe + 'static>;

pub(crate) fn validate(cmd: ValidateSubcommand) -> anyhow::Result<()> {
    let mut jobs = vec![];
    collect_validation_jobs(&mut jobs, cmd)?;

    let progress_bar = indicatif::ProgressBar::new(jobs.len() as u64);

    let (tx_results, rx_results) = std::sync::mpsc::channel();
    let enqueuing_thread = std::thread::spawn(move || -> anyhow::Result<()> {
        for job in jobs {
            let tx_results = tx_results.clone();
            crate::jobserver::start_job_thread(move || {
                let result = match std::panic::catch_unwind(job) {
                    Ok(result) => result,
                    Err(payload) => Err(match payload.downcast_ref::<&str>() {
                        Some(message) => {
                            anyhow::anyhow!("Validation job thread panicked: {message}")
                        }
                        None => anyhow::anyhow!("Validation job thread panicked"),
                    }),
                };
                tx_results.send(result).unwrap();
            })?;
        }
        Ok(())
    });

    let mut all_good = true;
    for result in rx_results {
        if let Err(error) = result {
            all_good = false;
            progress_bar.suspend(|| {
                log::error!("{error:#}");
            });
        }
        progress_bar.inc(1);
    }

    progress_bar.finish_and_clear();

    anyhow::ensure!(
        all_good,
        "failed to validate one or more files, see above output for more details"
    );

    if let Err(error) = enqueuing_thread.join().unwrap() {
        bail!("Error enqueuing jobs:\n{error:#}");
    }

    Ok(())
}

fn collect_validation_jobs(jobs: &mut Vec<Job>, cmd: ValidateSubcommand) -> anyhow::Result<()> {
    let snapshots_base_out = join_path(["tests", "out"]);
    match cmd {
        ValidateSubcommand::Spirv => {
            let spirv_as = "spirv-as";
            which(spirv_as)?;

            let spirv_val = "spirv-val";
            which(spirv_val)?;

            push_job_for_each_file(snapshots_base_out, "spv/*.spvasm", jobs, |path| {
                validate_spirv(&path, spirv_as, spirv_val)
            });
        }
        ValidateSubcommand::Metal => {
            let xcrun = "xcrun";
            which(xcrun)?;
            push_job_for_each_file(snapshots_base_out, "msl/*.metal", jobs, |path| {
                validate_metal(&path, xcrun)
            });
        }
        ValidateSubcommand::Glsl => {
            let glslang_validator = "glslangValidator";
            which(glslang_validator)?;
            for (glob, type_arg) in [
                ("glsl/*.Vertex.glsl", "vert"),
                ("glsl/*.Fragment.glsl", "frag"),
                ("glsl/*.Compute.glsl", "comp"),
            ] {
                push_job_for_each_file(&snapshots_base_out, glob, jobs, |path| {
                    validate_glsl(&path, type_arg, glslang_validator)
                });
            }
        }
        ValidateSubcommand::Dot => {
            let dot = "dot";
            which(dot)?;
            push_job_for_each_file(snapshots_base_out, "dot/*.dot", jobs, |path| {
                validate_dot(&path, dot)
            });
        }
        ValidateSubcommand::Wgsl => {
            let mut paths = vec![];
            crate::glob::for_each_file(snapshots_base_out, "wgsl/*.wgsl", |path_result| {
                try_push_job(jobs, |_| {
                    paths.push(path_result?.to_owned());
                    Ok(())
                })
            });
            // SPIR-V doesn't carry WGSL's uniformity guarantees.
            let (spv_paths, paths): (Vec<_>, Vec<_>) = paths.into_iter().partition(|path| {
                path.file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("spv-"))
            });
            if !paths.is_empty() {
                jobs.push(Box::new(move || validate_wgsl(&paths, &[])));
            }
            if !spv_paths.is_empty() {
                // All `ValidationFlags` except `CONTROL_FLOW_UNIFORMITY`.
                jobs.push(Box::new(move || {
                    validate_wgsl(&spv_paths, &["--validate", "59"])
                }));
            }
        }
        ValidateSubcommand::Hlsl(cmd) => {
            let bin;
            let validator: fn(&Path, hlsl_snapshots::ConfigItem, &str) -> anyhow::Result<()>;
            match cmd {
                ValidateHlslCommand::Dxc => {
                    bin = "dxc";
                    which(bin)?;
                    validator = validate_hlsl_with_dxc;
                }
                ValidateHlslCommand::Fxc => {
                    bin = "fxc";
                    which(bin)?;
                    validator = validate_hlsl_with_fxc;
                }
            }

            crate::glob::for_each_file(snapshots_base_out, "hlsl/*.hlsl", |path_result| {
                try_push_job(jobs, |jobs| {
                    let path = path_result?;
                    let source = path.clone();
                    jobs.push(Box::new(move || {
                        check_swizzle_stores(&std::fs::read_to_string(&source)?)
                            .with_context(|| format!("in {}", source.display()))
                    }));
                    push_job_for_each_hlsl_config_item(&path, bin, jobs, validator)?;
                    Ok(())
                })
            });
        }
        ValidateSubcommand::All => {
            for subcmd in ValidateSubcommand::all() {
                let should_validate = match &subcmd {
                    ValidateSubcommand::Wgsl
                    | ValidateSubcommand::Spirv
                    | ValidateSubcommand::Glsl
                    | ValidateSubcommand::Dot => true,
                    ValidateSubcommand::Metal => cfg!(target_vendor = "apple"),
                    // The FXC compiler is only available on Windows.
                    //
                    // The DXC compiler can be built and run on any platform,
                    // but they don't make Linux releases and it's not clear
                    // what Git commit actually works on Linux, so restrict
                    // that to Windows as well.
                    ValidateSubcommand::Hlsl(
                        ValidateHlslCommand::Dxc | ValidateHlslCommand::Fxc,
                    ) => cfg!(target_os = "windows"),
                    ValidateSubcommand::All => continue,
                };
                if should_validate {
                    collect_validation_jobs(jobs, subcmd)?;
                }
            }
        }
    };

    Ok(())
}

fn push_job_for_each_file(
    top_dir: impl AsRef<Path>,
    pattern: impl AsRef<Path>,
    jobs: &mut Vec<Job>,
    f: impl FnOnce(std::path::PathBuf) -> anyhow::Result<()>
        + Clone
        + Send
        + std::panic::UnwindSafe
        + 'static,
) {
    crate::glob::for_each_file(top_dir, pattern, move |path_result| {
        // Let each job closure stand on its own.
        let f = f.clone();
        jobs.push(Box::new(|| f(path_result?)));
    });
}

/// Call `f` to extend `jobs`, but if `f` itself fails, push a job that reports that.
fn try_push_job(jobs: &mut Vec<Job>, f: impl FnOnce(&mut Vec<Job>) -> anyhow::Result<()>) {
    if let Err(error) = f(jobs) {
        jobs.push(Box::new(|| Err(error)));
    }
}

fn validate_spirv(path: &Path, spirv_as: &str, spirv_val: &str) -> anyhow::Result<()> {
    let second_line = {
        let mut file = BufReader::new(open_file(path)?);
        let mut buf = String::new();
        file.read_line(&mut buf)
            .with_context(|| format!("failed to read first line from {path:?}"))?;
        buf.clear();
        file.read_line(&mut buf)
            .with_context(|| format!("failed to read second line from {path:?}"))?;
        buf
    };
    let expected_header_prefix = "; Version: ";
    let Some(version) = second_line
        .strip_prefix(expected_header_prefix)
        .map(str::trim)
    else {
        bail!("no {expected_header_prefix:?} header found in {path:?}");
    };

    // We pipe the snapshot into `spirv-as` instead of passing its path, so that we
    // can rewrite `NonSemantic.DebugPrintf` instructions on the way in.
    //
    // Our `.spvasm` snapshots are produced by rspirv's disassembler, which prints the
    // instruction operand of an `OpExtInst` for that set by its symbolic name:
    //
    //     %17 = OpExtInst %void %15 DebugPrintf %16 %12 %13 %14
    //
    // `spirv-as` doesn't accept that name:
    //
    //     error: Couldn't translate unknown extended instruction name 'DebugPrintf'
    //     to unsigned integer.
    //
    // SPIRV-Tools treats `NonSemantic.DebugPrintf` as an unknown non-semantic set, and
    // its assembler only accepts numeric instruction operands for such sets. (Its own
    // `spirv-dis` emits the numeric form for the same reason.) So we replace the name
    // with its instruction number, `1`, which is the only instruction in that set.
    let source = std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {path:?}"))?
        .lines()
        .map(|line| {
            if line.contains(" OpExtInst ") {
                line.replace(" DebugPrintf ", " 1 ") + "\n"
            } else {
                line.to_owned() + "\n"
            }
        })
        .collect::<String>();

    let assemble = |source: &str| -> anyhow::Result<Vec<u8>> {
        let mut spirv_as_cmd = EasyCommand::new(spirv_as, |cmd| {
            cmd.arg("--target-env")
                .arg(format!("spv{version}"))
                .args(["-o", "-", "-"])
        });
        let assembled_spirv = spirv_as_cmd.output_with_stdin(source.as_bytes())?;
        if !assembled_spirv.status.success() {
            bail!(
                "Failed to assemble {path:?} with {spirv_as_cmd}:\n{}",
                String::from_utf8_lossy(&assembled_spirv.stderr)
            );
        }
        Ok(assembled_spirv.stdout)
    };
    // Returns the messages of `spirv-val` if the module is invalid.
    let validate = |spirv: &[u8], args: &[&str]| -> anyhow::Result<Option<String>> {
        let output = EasyCommand::simple(spirv_val, args).output_with_stdin(spirv)?;
        Ok((!output.status.success()).then(|| {
            format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            )
        }))
    };
    let error_message = |args: &[&str], messages: &str| {
        format!(
            "Failed to validate {path:?} with {}.
Note: Labels and line numbers will not match the input file.
      Use this command to view the corresponding spvasm:
      '{spirv_as} --target-env spv{version} {} -o - | spirv-dis'\n{messages}",
            EasyCommand::simple(spirv_val, args),
            path.display(),
        )
    };

    let assembled_spirv = assemble(&source)?;
    if let Some(messages) = validate(&assembled_spirv, &[])? {
        bail!("{}", error_message(&[], &messages));
    }

    if source.contains("OpCapability MeshShadingEXT") {
        let args = ["--target-env", "vulkan1.3"];
        let mut messages = validate(&assembled_spirv, &args)?;
        // Naga puts explicit layouts on the types of workgroup variables, see
        // <https://github.com/gfx-rs/wgpu/issues/7696>. `spirv-val` stops at the first
        // error, so look for others in a copy without these layouts.
        if messages
            .as_ref()
            .is_some_and(|messages| messages.contains("[VUID-StandaloneSpirv-None-10684]"))
        {
            messages = validate(&assemble(&strip_workgroup_layouts(&source))?, &args)?;
        }
        if let Some(messages) = messages {
            bail!("{}", error_message(&args, &messages));
        }
    }

    Ok(())
}

/// Removes the `Offset`, `ArrayStride` and `MatrixStride` decorations from all types
/// that are used in the `Workgroup` storage class.
fn strip_workgroup_layouts(source: &str) -> String {
    let mut operands = BTreeMap::new();
    let mut pending = vec![];
    for line in source.lines() {
        match *line.split_whitespace().collect::<Vec<_>>() {
            [_, "=", "OpTypePointer", "Workgroup", pointee] => pending.push(pointee),
            [id, "=", "OpTypeStruct", ref members @ ..] => {
                operands.insert(id, members.to_vec());
            }
            [id, "=", "OpTypeArray" | "OpTypeRuntimeArray", element, ..] => {
                operands.insert(id, vec![element]);
            }
            _ => {}
        }
    }

    let mut types = BTreeSet::new();
    while let Some(id) = pending.pop() {
        if types.insert(id) {
            pending.extend(operands.get(id).into_iter().flatten());
        }
    }

    source
        .lines()
        .filter(|line| match *line.split_whitespace().collect::<Vec<_>>() {
            ["OpMemberDecorate", id, _, "Offset" | "MatrixStride", _]
            | ["OpDecorate", id, "ArrayStride", _] => !types.contains(id),
            _ => true,
        })
        .flat_map(|line| [line, "\n"])
        .collect()
}

fn validate_metal(path: &Path, xcrun: &str) -> anyhow::Result<()> {
    let first_line = {
        let mut file = BufReader::new(open_file(path)?);
        let mut buf = String::new();
        file.read_line(&mut buf)
            .with_context(|| format!("failed to read header from {path:?}"))?;
        buf
    };
    let expected_header_prefix = "// language: ";
    let Some(language) = first_line.strip_prefix(expected_header_prefix) else {
        bail!("no {expected_header_prefix:?} header found in {path:?}");
    };
    let language = language.strip_suffix('\n').unwrap_or(language);
    let std_arg = if language.starts_with("metal1") || language.starts_with("metal2") {
        format!("-std=macos-{language}")
    } else {
        format!("-std={language}")
    };
    let warnings_as_errors = ["-Werror=constant-conversion"];
    EasyCommand::new(xcrun, |cmd| {
        cmd.args(["-sdk", "macosx", "metal", "-mmacosx-version-min=10.11"])
            .arg(std_arg)
            .args(warnings_as_errors)
            .args(["-x", "metal", &*path.to_string_lossy(), "-o", "/dev/null"])
    })
    .success()
}

fn validate_glsl(path: &Path, type_arg: &str, glslang_validator: &str) -> anyhow::Result<()> {
    EasyCommand::new(glslang_validator, |cmd| {
        cmd.args([&*path.to_string_lossy(), "-S"]).arg(type_arg)
    })
    .success()
}

fn validate_dot(path: &Path, dot: &str) -> anyhow::Result<()> {
    let file = open_file(path)?;
    EasyCommand::new(dot, |cmd| {
        cmd.stdin(Stdio::from(file)).stdout(Stdio::null())
    })
    .success()
}

fn validate_wgsl(paths: &[std::path::PathBuf], extra_args: &[&str]) -> anyhow::Result<()> {
    EasyCommand::new("cargo", |cmd| {
        cmd.args(["run", "-p", "naga-cli", "--", "--bulk-validate"])
            .args(extra_args)
            .args(paths)
    })
    .success()
}

fn push_job_for_each_hlsl_config_item(
    path: &Path,
    bin: &str,
    jobs: &mut Vec<Job>,
    validator: impl FnMut(&Path, hlsl_snapshots::ConfigItem, &str) -> anyhow::Result<()>
        + Clone
        + Send
        + std::panic::UnwindSafe
        + 'static,
) -> anyhow::Result<()> {
    let hlsl_snapshots::Config {
        vertex,
        fragment,
        compute,
        task,
        mesh,
    } = hlsl_snapshots::Config::from_path(path.with_extension("ron"))?;
    for shader in [vertex, fragment, compute, task, mesh]
        .into_iter()
        .flatten()
    {
        // Let each job closure stand on its own.
        let mut validator = validator.clone();
        let path = path.to_owned();
        let bin = bin.to_owned();
        jobs.push(Box::new(move || validator(&path, shader, &bin)));
    }
    Ok(())
}

fn validate_hlsl_with_dxc(
    file: &Path,
    config_item: hlsl_snapshots::ConfigItem,
    dxc: &str,
) -> anyhow::Result<()> {
    // Reference:
    // <https://github.com/microsoft/DirectXShaderCompiler/blob/6ee4074a4b43fa23bf5ad27e4f6cafc6b835e437/tools/clang/docs/UsingDxc.rst>.

    // Parse shader model version (e.g. "cs_6_2" -> major=6, minor=2)
    let mut parts = config_item.target_profile.split('_').skip(1);
    let major: u8 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor: u8 = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);

    let mut args = vec!["-Wno-parentheses-equality", "-HV", "2018"];
    // -enable-16bit-types requires SM 6.2+
    if major > 6 || (major == 6 && minor >= 2) {
        args.push("-enable-16bit-types");
    }

    let stage = &config_item.target_profile[..3];
    if !matches!(stage, "as_" | "ms_") {
        args.extend(["-Zi", "-Qembed_debug", "-Od"]);
        return validate_hlsl(file, dxc, &config_item, &args).map(|_| ());
    }

    let mut profiles = vec![config_item.target_profile.clone()];
    // Whether DXC can copy a payload depends on the shader model.
    if file.ends_with("wgsl-mesh-payload-copies.hlsl") {
        profiles.push(format!("{stage}6_9"));
    }
    for target_profile in profiles {
        let config_item = hlsl_snapshots::ConfigItem {
            entry_point: config_item.entry_point.clone(),
            target_profile,
        };
        for level in [&["-O3"][..], &["-Zi", "-Qembed_debug", "-Od"]] {
            let dxil = validate_hlsl(file, dxc, &config_item, &[&args[..], level].concat())?;
            if stage == "ms_" {
                check_view_index_arrays(&dxil)?;
            }
        }
    }
    Ok(())
}

/// DXC drops a store like `a[i]._m00_m01[j] = x` without an error. So reject all stores
/// through an index into a matrix swizzle.
fn check_swizzle_stores(hlsl: &str) -> anyhow::Result<()> {
    for (number, line) in (1..).zip(hlsl.lines()) {
        for (start, _) in line.match_indices("._m") {
            let swizzle = &line[start + 1..];
            let end = swizzle.find(|c: char| c != '_' && !c.is_ascii_alphanumeric());
            let Some(index) = end.and_then(|end| swizzle[end..].strip_prefix('[')) else {
                continue;
            };
            let mut depth = 1;
            let after = index.trim_start_matches(|c| {
                match c {
                    '[' => depth += 1,
                    ']' => depth -= 1,
                    _ => {}
                }
                depth > 0
            });
            let after = after.trim_start_matches(']').trim_start();
            if after.starts_with('=') && !after.starts_with("==") {
                bail!("line {number}: DXC drops this store: {}", line.trim());
            }
        }
    }
    Ok(())
}

#[test]
fn swizzle_stores() {
    for store in [
        "p.a[min(uint(i), 1u)]._m10_m11_m12[min(uint(j), 2u)] = x;",
        "if (i == 0u) { p.m._m00_m01[k[0]] = x; }",
        "p.m._m00_m01[0]=x;",
    ] {
        assert!(check_swizzle_stores(store).is_err(), "{store}");
    }
    for other in [
        "p.a[1]._m10_m11_m12.y = p.a[0]._m10_m11_m12[min(uint(j), 2u)];",
        "p.a[1]._m10_m11_m12 = x;",
        "bool b = p.m._m00_m01[k[0]] == x;",
    ] {
        assert!(check_swizzle_stores(other).is_ok(), "{other}");
    }
}

/// D3D12 forbids mesh shaders to index temporary arrays with a value that depends on
/// `SV_ViewID`, but DXC doesn't report it. So reject all of them, if the shader uses it.
fn check_view_index_arrays(dxil: &str) -> anyhow::Result<()> {
    if !dxil.contains("call i32 @dx.op.viewID.i32(") {
        return Ok(());
    }
    let array = dxil.lines().find(|line| {
        let is_variable = line.contains(" = internal ") && line.contains(" global ");
        line.contains(" = alloca [") || is_variable
    });
    match array {
        Some(array) => bail!("mesh shader with `SV_ViewID` has a temporary array: {array}"),
        None => Ok(()),
    }
}

fn validate_hlsl_with_fxc(
    file: &Path,
    config_item: hlsl_snapshots::ConfigItem,
    fxc: &str,
) -> anyhow::Result<()> {
    let Some(Ok(shader_model_major_version)) = config_item
        .target_profile
        .split('_')
        .nth(1)
        .map(|segment| segment.parse::<u8>())
    else {
        bail!(
            "expected target profile of the form \
                 `{{model}}_{{major}}_{{minor}}`, found invalid target \
                 profile {:?} in file {}",
            config_item.target_profile,
            file.display()
        )
    };
    // NOTE: This isn't implemented by `fxc.exe`; see
    // <https://learn.microsoft.com/en-us/windows/win32/direct3dtools/dx-graphics-tools-fxc-syntax#profiles>.
    if shader_model_major_version < 6 {
        // Reference:
        // <https://learn.microsoft.com/en-us/windows/win32/direct3dtools/dx-graphics-tools-fxc-syntax>.
        validate_hlsl(file, fxc, &config_item, &["-Zi", "-Od"]).map(|_| ())
    } else {
        log::debug!(
            "skipping config. item {config_item:?} because the \
             shader model major version is > 6"
        );
        Ok(())
    }
}

fn validate_hlsl(
    file: &Path,
    bin: &str,
    config_item: &hlsl_snapshots::ConfigItem,
    params: &[&str],
) -> anyhow::Result<String> {
    let hlsl_snapshots::ConfigItem {
        entry_point,
        target_profile,
    } = config_item;
    EasyCommand::new(bin, |cmd| {
        cmd.arg(file)
            .arg("-T")
            .arg(target_profile)
            .arg("-E")
            .arg(entry_point)
            .args(params)
    })
    .success_with_stdout()
    .with_context(|| {
        format!(
            "failed to validate entry point {entry_point:?} with profile \
                 {target_profile:?}"
        )
    })
}
