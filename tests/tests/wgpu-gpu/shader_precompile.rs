//! Precompiling a recorded pipeline must give the SPIR-V that wgpu-hal gives
//! the driver.

use wgpu::hal::api::Vulkan;
use wgpu_shaders::{precompile, vulkan::VulkanProfile, Blob, Profile};
use wgpu_test::{apply, gpu_test, GpuTestConfiguration, TestParameters, TestingContext};

pub fn all_tests(vec: &mut Vec<wgpu_test::GpuTestInitializer>) {
    vec.extend([
        PRECOMPILE_COMPUTE,
        PRECOMPILE_COMPUTE_NO_DEBUG,
        PRECOMPILE_COMPUTE_OVERRIDES,
        PRECOMPILE_RENDER,
    ]);
}

const COMPUTE: &str = "
    struct Params { count: u32, matrix: mat2x2f }
    @group(0) @binding(2) var<uniform> params: Params;
    @group(0) @binding(7) var<storage, read_write> out: array<f32>;
    @group(2) @binding(4) var<storage, read_write> total: atomic<u32>;
    var<workgroup> scratch: array<f32, 16>;

    @compute @workgroup_size(16)
    fn main(@builtin(local_invocation_index) i: u32) {
        for (var n = 0u; n < params.count; n++) {
            scratch[i] += params.matrix[n % 2u].x;
        }
        workgroupBarrier();
        out[i / params.count] = scratch[15u - i];
        atomicAdd(&total, i);
    }

    @compute @workgroup_size(1)
    fn unused() { out[0] = 1.0; }
";

const OVERRIDES: &str = "
    override size: u32;
    override scale: f32 = 1.0;
    override doubled = scale * 2.0;
    override unused_without_default: u32;
    const table = array<f32, 3>(1.0, 2.0, 3.0);

    @group(0) @binding(7) var<storage, read_write> out: array<f32>;
    var<workgroup> scratch: array<f32, size * 2>;

    @compute @workgroup_size(size)
    fn main(@builtin(local_invocation_index) i: u32) {
        scratch[i] = doubled + table[i % 3u];
        workgroupBarrier();
        out[i] = scratch[(i + 1u) % size] * scale;
    }

    @compute @workgroup_size(unused_without_default)
    fn unused() { out[0] = 1.0; }
";

const RENDER: &str = "
    struct Varyings {
        @builtin(position) position: vec4f,
        @location(0) color: vec3f,
    }
    @group(0) @binding(5) var<uniform> offset: vec4f;
    @group(1) @binding(3) var tex: texture_2d<f32>;
    @group(1) @binding(9) var samp: sampler;

    @vertex fn vs(@location(0) position: vec2f, @location(1) color: vec3f) -> Varyings {
        return Varyings(vec4f(position, 0.0, 1.0) + offset, color);
    }
    @fragment fn fs(in: Varyings) -> @location(0) vec4f {
        return textureSample(tex, samp, in.color.xy) + textureLoad(tex, vec2i(in.position.xy), 0);
    }
";

fn parameters() -> TestParameters {
    TestParameters::default()
        .test_features_limits()
        .downlevel_flags(wgpu::DownlevelFlags::COMPUTE_SHADERS)
}

#[apply(gpu_test!)]
static PRECOMPILE_COMPUTE: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(parameters())
    .run_sync(|ctx| check(&ctx, 1, |ctx| compute(ctx, COMPUTE, &[]), zero_init_differs));

#[apply(gpu_test!)]
static PRECOMPILE_COMPUTE_NO_DEBUG: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(parameters().remove_instance_flags(wgpu::InstanceFlags::DEBUG))
    .run_sync(|ctx| check(&ctx, 1, |ctx| compute(ctx, COMPUTE, &[]), zero_init_differs));

#[apply(gpu_test!)]
static PRECOMPILE_COMPUTE_OVERRIDES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(parameters())
    .run_sync(|ctx| {
        let constants = [("size", 8.0), ("scale", 3.0)];
        check(
            &ctx,
            1,
            |ctx| compute(ctx, OVERRIDES, &constants),
            zero_init_differs,
        )
    });

#[apply(gpu_test!)]
static PRECOMPILE_RENDER: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(TestParameters::default().test_features_limits())
    .run_sync(|ctx| {
        check(&ctx, 2, render, |_, _, _| {});
    });

fn compute(ctx: &TestingContext, source: &str, constants: &[(&str, f64)]) {
    let module = module(ctx, source);
    let _pipeline = ctx
        .device
        .create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: Some("compute"),
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: wgpu::PipelineCompilationOptions {
                constants,
                ..Default::default()
            },
            cache: None,
        });
}

fn render(ctx: &TestingContext) {
    let module = module(ctx, RENDER);
    let _pipeline = ctx
        .device
        .create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("render"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[Some(wgpu::VertexBufferLayout {
                    array_stride: 20,
                    step_mode: wgpu::VertexStepMode::Vertex,
                    attributes: &wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x3],
                })],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::TextureFormat::Rgba8Unorm.into())],
            }),
            multiview_mask: None,
            cache: None,
        });
}

fn module(ctx: &TestingContext, source: &str) -> wgpu::ShaderModule {
    ctx.device
        .create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("module label"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        })
}

fn check(
    ctx: &TestingContext,
    stages: usize,
    create_pipeline: impl FnOnce(&TestingContext),
    compare: impl FnOnce(&VulkanProfile, &[u32], &[u32]),
) {
    let Some(hal_device) = (unsafe { ctx.device.as_hal::<Vulkan>() }) else {
        return;
    };
    let core_device = ctx.device.as_core().unwrap();

    core_device.start_pipeline_recording();
    hal_device.start_spirv_capture();
    create_pipeline(ctx);
    let used_by_hal = hal_device.finish_spirv_capture();
    let recording = core_device.finish_pipeline_recording();

    let local = hal_device.shader_profile().clone();
    log::info!("local profile: {local:?}");
    let other = VulkanProfile {
        zero_initialize_workgroup_memory: !local.zero_initialize_workgroup_memory,
        ..local.clone()
    };
    let blobs = precompile(
        &recording,
        &[Profile::Vulkan(local.clone()), Profile::Vulkan(other)],
    );
    let blobs: Vec<_> = blobs
        .into_iter()
        .map(|b| match b.blob.unwrap() {
            Blob::SpirV(words) => words,
        })
        .collect();

    assert_eq!(used_by_hal.len(), stages);
    assert_eq!(blobs.len(), 2 * stages);
    let (for_local, for_other) = blobs.split_at(stages);
    // Not `assert_eq`, which would print all the words.
    assert!(for_local == used_by_hal, "precompiled SPIR-V differs");
    compare(&local, &for_local[0], &for_other[0]);
}

fn zero_init_differs(local: &VulkanProfile, for_local: &[u32], for_other: &[u32]) {
    assert_eq!(
        has_workgroup_initializer(for_local),
        local.zero_initialize_workgroup_memory
    );
    assert_eq!(
        has_workgroup_initializer(for_other),
        !local.zero_initialize_workgroup_memory
    );
}

fn has_workgroup_initializer(spv: &[u32]) -> bool {
    const OP_VARIABLE: u32 = 59;
    const STORAGE_CLASS_WORKGROUP: u32 = 4;

    let mut rest = &spv[5..];
    while let [first, ..] = *rest {
        let (instruction, tail) = rest.split_at((first >> 16) as usize);
        if first & 0xffff == OP_VARIABLE
            && instruction[3] == STORAGE_CLASS_WORKGROUP
            && instruction.len() == 5
        {
            return true;
        }
        rest = tail;
    }
    false
}
