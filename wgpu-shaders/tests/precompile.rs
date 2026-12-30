//! Precompilation from constructed recordings and profiles, without a device.

extern crate wgpu_types as wgt;

use std::{borrow::Cow, sync::Arc};

use wgpu_shaders::{
    precompile,
    vulkan::{assign_slots, ShaderWorkarounds, VulkanProfile},
    Blob, DebugSource, NagaShader, Profile, RecordedLayout, RecordedPipeline, RecordedStage,
    RecordedState, Recording,
};

const SHADER: &str = "
    override size: u32 = 4;
    @group(0) @binding(3) var<storage, read_write> out: array<u32>;
    var<workgroup> shared_values: array<u32, size>;

    @compute @workgroup_size(size)
    fn main(@builtin(local_invocation_index) i: u32) {
        shared_values[i] += i;
        out[i] = shared_values[i];
    }

    @compute @workgroup_size(1)
    fn other() {}
";

fn profile() -> VulkanProfile {
    VulkanProfile {
        spirv_version: (1, 5),
        features: wgt::Features::empty(),
        downlevel_flags: wgt::DownlevelFlags::all(),
        shader_integer_dot_product: false,
        shader_int8: false,
        storage_input_output_16: false,
        robust_buffer_access_2: true,
        robust_image_access: true,
        zero_initialize_workgroup_memory: true,
        max_mesh_workgroups_per_dimension: 0,
        max_mesh_workgroup_total_count: 0,
        workarounds: ShaderWorkarounds::default(),
        debug: false,
        debug_printf: false,
    }
}

fn storage_entry(binding: u32) -> wgt::BindGroupLayoutEntry {
    wgt::BindGroupLayoutEntry {
        binding,
        visibility: wgt::ShaderStages::COMPUTE,
        ty: wgt::BindingType::Buffer {
            ty: wgt::BufferBindingType::Storage { read_only: false },
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    }
}

fn recording(source: &str, capabilities: naga::valid::Capabilities) -> Recording {
    let module = naga::front::wgsl::parse_str(source).unwrap();
    let info = naga::valid::Validator::new(naga::valid::ValidationFlags::all(), capabilities)
        .validate(&module)
        .unwrap();
    Recording {
        pipelines: vec![RecordedPipeline {
            label: None,
            layout: RecordedLayout {
                bind_groups: vec![Some(vec![storage_entry(1), storage_entry(3)])],
                immediate_size: 0,
            },
            stages: vec![RecordedStage {
                shader: Arc::new(NagaShader {
                    module: Cow::Owned(module),
                    info,
                    debug_source: None,
                }),
                stage: naga::ShaderStage::Compute,
                entry_point: "main".into(),
                constants: Default::default(),
                runtime_checks: wgt::ShaderRuntimeChecks::checked(),
                zero_initialize_workgroup_memory: true,
            }],
            state: RecordedState::Compute,
        }],
    }
}

/// The operands of every instruction with the given opcode.
fn instructions(spv: &[u32], opcode: u32) -> Vec<&[u32]> {
    let mut found = Vec::new();
    let mut rest = &spv[5..];
    while let [first, ..] = *rest {
        let (instruction, tail) = rest.split_at((first >> 16) as usize);
        if first & 0xffff == opcode {
            found.push(&instruction[1..]);
        }
        rest = tail;
    }
    found
}

const OP_VARIABLE: u32 = 59;
const OP_DECORATE: u32 = 71;
const DECORATION_BINDING: u32 = 33;
const STORAGE_CLASS_WORKGROUP: u32 = 4;

fn has_workgroup_initializer(spv: &[u32]) -> bool {
    instructions(spv, OP_VARIABLE)
        .iter()
        .any(|ops| ops[2] == STORAGE_CLASS_WORKGROUP && ops.len() == 4)
}

#[test]
fn several_profiles_for_one_backend() {
    let recording = recording(SHADER, naga::valid::Capabilities::empty());
    let native = profile();
    let polyfill = VulkanProfile {
        zero_initialize_workgroup_memory: false,
        ..profile()
    };
    let blobs = precompile(
        &recording,
        &[
            Profile::Vulkan(native.clone()),
            Profile::Vulkan(polyfill),
            Profile::Vulkan(native),
        ],
    );
    let spv: Vec<_> = blobs
        .iter()
        .map(|b| match b.blob.as_ref().unwrap() {
            Blob::SpirV(words) => words.as_slice(),
        })
        .collect();

    assert_eq!(spv[0], spv[2]);
    assert!(has_workgroup_initializer(spv[0]));
    assert!(!has_workgroup_initializer(spv[1]));

    for words in spv {
        let bindings: Vec<_> = instructions(words, OP_DECORATE)
            .into_iter()
            .filter(|ops| ops[1] == DECORATION_BINDING)
            .map(|ops| ops[2])
            .collect();
        assert_eq!(bindings, [1], "WGSL binding 3 is the second entry");
    }
}

#[test]
fn profile_without_a_needed_feature_fails() {
    let recording = recording(
        "enable f16;
        @group(0) @binding(1) var<storage, read_write> out: f32;
        @compute @workgroup_size(1) fn main() { out = f32(f16(out)); }",
        naga::valid::Capabilities::SHADER_FLOAT16,
    );
    let with_f16 = VulkanProfile {
        features: wgt::Features::SHADER_F16,
        ..profile()
    };
    let blobs = precompile(
        &recording,
        &[Profile::Vulkan(profile()), Profile::Vulkan(with_f16)],
    );
    let error = blobs[0].blob.as_ref().unwrap_err().to_string();
    assert!(error.starts_with("Not supported by the profile"), "{error}");
    assert!(blobs[1].blob.is_ok());
}

/// Debug text in a recording only matters to profiles that ask for it.
#[test]
fn debug_source_needs_debug_profile() {
    let plain = recording(SHADER, naga::valid::Capabilities::empty());
    let mut with_source = plain.clone();
    let stage = &mut with_source.pipelines[0].stages[0];
    let mut shader = (*stage.shader).clone();
    shader.debug_source = Some(DebugSource {
        file_name: "label".into(),
        source_code: SHADER.into(),
    });
    stage.shader = Arc::new(shader);

    let debug = VulkanProfile {
        debug: true,
        ..profile()
    };
    let profiles = [Profile::Vulkan(profile()), Profile::Vulkan(debug)];
    let blobs = |recording| -> Vec<Blob> {
        precompile(recording, &profiles)
            .into_iter()
            .map(|b| b.blob.unwrap())
            .collect()
    };
    let (plain, with_source) = (blobs(&plain), blobs(&with_source));
    assert!(plain[0] == with_source[0]);
    assert!(plain[1] != with_source[1]);
}

#[test]
fn external_textures_take_four_slots() {
    let external = wgt::BindGroupLayoutEntry {
        ty: wgt::BindingType::ExternalTexture,
        ..storage_entry(2)
    };
    let slots = assign_slots(&[storage_entry(0), external, storage_entry(7)]);
    let bindings: Vec<_> = slots.iter().map(|&(b, slot)| (b, slot.binding)).collect();
    assert_eq!(bindings, [(0, 0), (2, 1), (7, 5)]);
}
