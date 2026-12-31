/*!
IR passes that backends run on a module before writing it.

Each backend calls `run` on the module it is given, a [`Cow`] the caller may
pass borrowed or owned, and the module's [`ModuleInfo`]. The caller decides
which entry points the module contains, must replace its overrides with
constants first, for example with
[`process_overrides`](crate::back::pipeline_constants::process_overrides), and
must have validated it.

A pass that changes a borrowed module works on a copy; an owned module is
changed in place. A pass may leave unused items, forward references among a
function's expressions, and calls to functions that come later in the arena:
if any pass changed the module, the runner compacts it, which removes the
unused items and puts the rest in order, then validates it again and returns
the new info. If no pass changed the module, the runner returns the module and
info it was given. With [`PassOptions::compact`], the runner always compacts,
and removes everything the entry points don't use.
*/
#![cfg_attr(
    not(any(glsl_out, hlsl_out, msl_out, spv_out)),
    allow(
        dead_code,
        reason = "shared helpers can be dead if none of the enabled backends need it"
    )
)]

mod emit;
mod mesh_output;

pub use mesh_output::{MeshOutputError, MeshOutputOptions};

use alloc::{borrow::Cow, boxed::Box, string::String};

use crate::{
    compact::{try_compact, Dropped, KeepUnused, ReorderError},
    inline::InlineStrategy,
    valid::{
        validate_task_body, Capabilities, ModuleInfo, ValidationError, ValidationFlags, Validator,
    },
    Block, Module, ShaderStage, Statement, WithSpan,
};

/// An error produced while running the passes a backend requested.
#[derive(Clone, Debug, thiserror::Error)]
pub enum PassError {
    #[error(transparent)]
    Reorder(#[from] ReorderError),
    #[error("module failed revalidation after backend passes")]
    Validation(#[from] Box<WithSpan<ValidationError>>),
    #[error("`{0}` sets mesh shader outputs, but isn't a mesh shader entry point")]
    SetterOutsideMeshShader(String),
    #[error("task shader `{0}` must call `emitMeshTasks` once, at the end of its body")]
    MissingEmitMeshTasks(String),
    #[error(transparent)]
    MeshOutput(#[from] MeshOutputError),
}

/// Options for the IR passes a backend runs before writing a module.
///
/// The SPIR-V, HLSL, MSL and GLSL backends' `Options` each hold one.
#[derive(Clone, Copy, Debug, Default, Hash, PartialEq, Eq)]
#[cfg_attr(feature = "serialize", derive(serde::Serialize))]
#[cfg_attr(feature = "deserialize", derive(serde::Deserialize))]
#[cfg_attr(feature = "deserialize", serde(default))]
pub struct PassOptions {
    /// After the passes, remove everything the module's entry points don't
    /// use, so the output doesn't depend on what unused items the module had.
    ///
    /// If `false`, the module is compacted only if a pass changed it, and then
    /// unused items the caller left in are kept.
    pub compact: bool,
}

/// The passes a backend requests.
#[derive(Clone, Debug)]
pub(crate) struct Passes {
    /// See [`PassOptions::compact`].
    pub compact: bool,
    /// Which calls to inline, next to those of functions that set mesh shader
    /// outputs. This runs before the other passes.
    pub inline: InlineStrategy,
    /// Prepare the outputs of mesh shaders. `None` for backends without them.
    pub mesh_output: Option<MeshOutputOptions>,
    /// See `spv::Options::workaround_unwritten_mesh_outputs`.
    pub workaround_unwritten_mesh_outputs: bool,
}

/// The passes for `options`, with every other pass off. Backends turn on the
/// passes they need with struct update syntax.
impl From<PassOptions> for Passes {
    fn from(options: PassOptions) -> Self {
        let PassOptions { compact } = options;
        Self {
            compact,
            inline: InlineStrategy::Never,
            mesh_output: None,
            workaround_unwritten_mesh_outputs: false,
        }
    }
}

/// Run `passes` on `module`, whose validation results are `info`.
///
/// Return the module the backend should write and its [`ModuleInfo`], which
/// are `module` and `info` themselves if no pass changed anything.
pub(crate) fn run<'a>(
    module: Cow<'a, Module>,
    info: &'a ModuleInfo,
    passes: &Passes,
) -> Result<(Cow<'a, Module>, Cow<'a, ModuleInfo>), PassError> {
    let Passes {
        compact,
        inline,
        mesh_output,
        workaround_unwritten_mesh_outputs,
    } = *passes;
    // Possible if the module was validated without `ValidationFlags::BLOCKS`.
    for ep in &module.entry_points {
        if ep.stage == ShaderStage::Task && validate_task_body(&ep.function.body).is_err() {
            return Err(PassError::MissingEmitMeshTasks(ep.name.clone()));
        }
    }

    // Each pass calls `Cow::to_mut` only if it will change the module, which
    // copies a borrowed module and is free for an owned one, reports whether
    // it changed it, and adds what it left for compaction to remove to
    // `dropped`.
    // Inlining runs before the other passes.
    let mut module = module;
    let mut dropped = Dropped::default();
    let (mut changed, inlined) = crate::inline::inline_in_place(&mut module, info, inline);
    dropped.functions = inlined;
    if let Some(options) = mesh_output {
        changed |= mesh_output::run(
            &mut module,
            info,
            options,
            workaround_unwritten_mesh_outputs,
        )?;
    }
    let (module, info) = finish(module, info, changed, compact, &dropped)?;

    // Possible if `info` comes from a validation without `ValidationFlags::BLOCKS`,
    // which doesn't record setters. So look at the functions themselves.
    let functions = module
        .functions
        .iter()
        .map(|(_, function)| (function.name.as_ref(), function));
    let entry_points = module
        .entry_points
        .iter()
        .filter(|ep| ep.stage != ShaderStage::Mesh)
        .map(|ep| (Some(&ep.name), &ep.function));
    if let Some((name, _)) = functions
        .chain(entry_points)
        .find(|&(_, function)| sets_mesh_outputs(&function.body))
    {
        let name = name.cloned().unwrap_or_default();
        return Err(PassError::SetterOutsideMeshShader(name));
    }
    Ok((module, info))
}

/// Return whether `block` or a block in it has a statement for mesh shader outputs.
fn sets_mesh_outputs(block: &Block) -> bool {
    block.iter().any(|statement| match *statement {
        Statement::SetMeshOutputs { .. }
        | Statement::SetMeshVertex { .. }
        | Statement::SetMeshPrimitive { .. }
        | Statement::SetMeshPrimitiveIndices { .. } => true,
        Statement::Block(ref block) => sets_mesh_outputs(block),
        Statement::If {
            ref accept,
            ref reject,
            ..
        } => sets_mesh_outputs(accept) || sets_mesh_outputs(reject),
        Statement::Switch { ref cases, .. } => {
            cases.iter().any(|case| sets_mesh_outputs(&case.body))
        }
        Statement::Loop {
            ref body,
            ref continuing,
            ..
        } => sets_mesh_outputs(body) || sets_mesh_outputs(continuing),
        _ => false,
    })
}

/// Compact `module` if a pass `changed` it or `compact` is set, and validate
/// it again. Otherwise return `module` and `info` unchanged.
///
/// Compaction removes the items in `dropped`, and with `compact` everything
/// else unused too. Named expressions count as used, so a pass that leaves an
/// expression unused should not name it. Forward references must follow the
/// rule described in [`ReorderError`].
fn finish<'a>(
    mut module: Cow<'a, Module>,
    info: &'a ModuleInfo,
    changed: bool,
    compact: bool,
    dropped: &Dropped,
) -> Result<(Cow<'a, Module>, Cow<'a, ModuleInfo>), PassError> {
    if compact {
        try_compact(module.to_mut(), KeepUnused::No, dropped)?;
    } else if changed {
        // The caller chose what the module contains, so keep what's unused.
        try_compact(module.to_mut(), KeepUnused::Yes, dropped)?;
    } else {
        return Ok((module, Cow::Borrowed(info)));
    }
    // The caller already validated the module, maybe without the uniformity
    // analysis, which can also give another answer after inlining.
    let flags = ValidationFlags::all() - ValidationFlags::CONTROL_FLOW_UNIFORMITY;
    let info = Validator::new(flags, Capabilities::all()).validate(&module)?;
    Ok((module, Cow::Owned(info)))
}
