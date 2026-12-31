use wgpu::{
    util::{BufferInitDescriptor, DeviceExt},
    Backends, ColorTargetState, ColorWrites, Features, FragmentState, InstanceFlags, Limits,
    MeshPipelineDescriptor, MeshState, RenderPipelineDescriptor, ShaderModuleDescriptor, TaskState,
    TextureFormat, VertexState,
};
use wgpu_test::{
    apply, gpu_test, image::ReadbackBuffers, FailureCase, GpuTestConfiguration, GpuTestInitializer,
    TestParameters, TestingContext,
};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.push(DRAW_INDEX);
    tests.push(DRAW_INDEX_MESH_NO_TASK);
    tests.push(DRAW_INDEX_MESH_TASK);
    tests.push(DRAW_INDEX_TASK_NO_MESH);
    tests.push(MULTI_DRAW_INDIRECT_DRAW_INDEX_NEAR_FULL_VALIDATION_BUFFER);
    tests.push(DRAW_INDEX_VALUES);
}

async fn test(ctx: TestingContext) {
    const CODE: &str = "\
enable draw_index;

struct Input {
    @builtin(draw_index) draw_index: u32,
}

@vertex
fn vertex(input: Input) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(input.draw_index), 1.0, 1.0, 1.0);
}
@fragment
fn fragment() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 1.0, 1.0, 1.0);
}
";
    let module = ctx.device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Borrowed(CODE)),
    });
    let _pipeline = ctx
        .device
        .create_render_pipeline(&RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: VertexState {
                module: &module,
                entry_point: Some("vertex"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(FragmentState {
                module: &module,
                entry_point: Some("fragment"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: TextureFormat::Rgba8Unorm,
                    blend: None,
                    write_mask: ColorWrites::all(),
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
}

#[apply(gpu_test!)]
static DRAW_INDEX: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(
        TestParameters::default()
            .features(Features::SHADER_DRAW_INDEX)
            // https://github.com/gfx-rs/wgpu/issues/9184
            .expect_fail(
                wgpu_test::FailureCase::molten_vk()
                    .validation_error("could not be compiled into pipeline")
                    .validation_error("vkDestroyDevice")
                    .unexpected_error("Unexpected Vulkan error: ERROR_INITIALIZATION_FAILED"),
            ),
    )
    .run_async(test);

async fn test_mesh(ctx: TestingContext, use_task: bool, mesh_uses_draw_id: bool) {
    const CODE: &str = "\
enable draw_index;
enable wgpu_mesh_shader;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
}
struct PrimitiveOutput {
    @builtin(triangle_indices) indices: vec3<u32>,
}
struct MeshOutput {
    @builtin(vertices) vertices: array<VertexOutput, 3>,
    @builtin(vertex_count) vertex_count: u32,
    @builtin(primitives) primitives: array<PrimitiveOutput, 3>,
    @builtin(primitive_count) primitive_count: u32,
}
var<workgroup> mesh_output: MeshOutput;
struct TaskPayload { value: u32 }
var<task_payload> payload: TaskPayload;

@task
@payload(payload)
@workgroup_size(1)
fn task(@builtin(draw_index) id: u32) -> @builtin(mesh_task_size) vec3<u32> {
    return vec3<u32>(1, 1, 1);
}

@mesh(mesh_output)
@payload(payload)
@workgroup_size(1)
fn mesh_ts(MESH_DRAW_INDEX1) {
    mesh_output.vertex_count = 0;
    mesh_output.primitive_count = 0;
}

@mesh(mesh_output)
@workgroup_size(1)
fn mesh_no_ts(MESH_DRAW_INDEX2) {
    mesh_output.vertex_count = 0;
    mesh_output.primitive_count = 0;
}
@fragment
fn fragment() -> @location(0) vec4<f32> {
    return vec4<f32>(1.0, 1.0, 1.0, 1.0);
}
";

    let used_code = CODE
        .replace(
            "MESH_DRAW_INDEX2",
            if mesh_uses_draw_id {
                "@builtin(draw_index) id: u32"
            } else {
                ""
            },
        )
        .replace(
            "MESH_DRAW_INDEX1",
            if mesh_uses_draw_id && use_task {
                "@builtin(draw_index) id: u32"
            } else {
                ""
            },
        );
    let module = ctx.device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(std::borrow::Cow::Owned(used_code)),
    });
    let _ = ctx.device.create_mesh_pipeline(&MeshPipelineDescriptor {
        label: None,
        layout: None,
        task: use_task.then_some(TaskState {
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
        }),
        mesh: MeshState {
            module: &module,
            entry_point: Some(if use_task { "mesh_ts" } else { "mesh_no_ts" }),
            compilation_options: Default::default(),
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(FragmentState {
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            targets: &[Some(ColorTargetState {
                format: TextureFormat::Rgba8Unorm,
                blend: None,
                write_mask: ColorWrites::all(),
            })],
        }),
        multiview: None,
        cache: None,
    });
}

fn mesh_params() -> TestParameters {
    // TODO: when support for mesh shaders in naga on dx12/metal lands enable those backends
    TestParameters::default()
        .features(Features::SHADER_DRAW_INDEX | Features::EXPERIMENTAL_MESH_SHADER)
        .skip(FailureCase::backend(Backends::DX12 | Backends::METAL))
        .limits(Limits::defaults().using_recommended_minimum_mesh_shader_values())
}

#[apply(gpu_test!)]
static DRAW_INDEX_TASK_NO_MESH: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(async |ctx| test_mesh(ctx, true, false).await);

#[apply(gpu_test!)]
static DRAW_INDEX_MESH_NO_TASK: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(async |ctx| test_mesh(ctx, false, true).await);

#[apply(gpu_test!)]
static DRAW_INDEX_MESH_TASK: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().expect_fail(FailureCase::always()))
    .run_async(async |ctx| test_mesh(ctx, true, true).await);

/// Parameters of the tests that draw with a pipeline that writes `draw_index + 1` into the
/// texel of each draw.
fn readback_params() -> TestParameters {
    TestParameters::default()
        .features(Features::SHADER_DRAW_INDEX)
        .downlevel_flags(wgpu::DownlevelFlags::INDIRECT_EXECUTION)
        .limits(Limits::downlevel_defaults())
        .instance_flags(InstanceFlags::VALIDATION_INDIRECT_CALL)
        // https://github.com/gfx-rs/wgpu/issues/9184
        .expect_fail(
            FailureCase::molten_vk()
                .validation_error("could not be compiled into pipeline")
                .validation_error("vkDestroyDevice")
                .unexpected_error("Unexpected Vulkan error: ERROR_INITIALIZATION_FAILED"),
        )
}

#[apply(gpu_test!)]
static MULTI_DRAW_INDIRECT_DRAW_INDEX_NEAR_FULL_VALIDATION_BUFFER: GpuTestConfiguration =
    GpuTestConfiguration::new()
        .parameters(
            TestParameters::default()
                .features(Features::SHADER_DRAW_INDEX)
                .downlevel_flags(wgpu::DownlevelFlags::INDIRECT_EXECUTION)
                .limits(Limits::downlevel_defaults())
                .instance_flags(InstanceFlags::VALIDATION_INDIRECT_CALL)
                // https://github.com/gfx-rs/wgpu/issues/9184
                .expect_fail(
                    FailureCase::molten_vk()
                        .validation_error("could not be compiled into pipeline")
                        .validation_error("vkDestroyDevice")
                        .unexpected_error("Unexpected Vulkan error: ERROR_INITIALIZATION_FAILED"),
                )
                // https://github.com/gfx-rs/wgpu/issues/9187
                .expect_fail(FailureCase::kosmic_krisp().panic("assertion failed: result_buffer")),
        )
        .run_async(multi_draw_near_full_validation_buffer);

async fn multi_draw_near_full_validation_buffer(ctx: TestingContext) {
    const SHADER: &str = "\
enable draw_index;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) draw_index: u32,
}

@vertex
fn vertex(
    @builtin(vertex_index) vertex_index: u32,
    @builtin(draw_index) draw_index: u32,
) -> VertexOutput {
    // A triangle that covers only the center of one of the three texels.
    let center = (f32(vertex_index / 3u) + 0.5) / 3.0 * 2.0 - 1.0;
    let corners = array(vec2(-0.3, -2.0), vec2(0.3, -2.0), vec2(0.0, 2.0));
    let position = vec2(center, 0.0) + corners[vertex_index % 3u];
    return VertexOutput(vec4<f32>(position, 0.0, 1.0), draw_index);
}

@fragment
fn fragment(input: VertexOutput) -> @location(0) u32 {
    return input.draw_index + 1u;
}
";
    // One less than the number of draws that fit in a validation buffer.
    const FILL_COUNT: u32 = 1_048_560 / 16 - 1;

    let device = &ctx.device;
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: VertexState {
            module: &module,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(FragmentState {
            module: &module,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(TextureFormat::R8Uint.into())],
        }),
        multiview_mask: None,
        cache: None,
    });

    let fill_buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: u64::from(FILL_COUNT) * size_of::<wgpu::util::DrawIndirectArgs>() as u64,
        usage: wgpu::BufferUsages::INDIRECT,
        mapped_at_creation: false,
    });
    let args: Vec<u8> = (0..3)
        .flat_map(|draw| {
            wgpu::util::DrawIndirectArgs {
                vertex_count: 3,
                instance_count: 1,
                first_vertex: 3 * draw,
                first_instance: 0,
            }
            .as_bytes()
            .to_vec()
        })
        .collect();
    let args_buffer = device.create_buffer_init(&BufferInitDescriptor {
        label: None,
        contents: &args,
        usage: wgpu::BufferUsages::INDIRECT,
    });

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 3,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TextureFormat::R8Uint,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&Default::default());
    let readback = ReadbackBuffers::new(device, &texture);

    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.multi_draw_indirect(&fill_buffer, 0, FILL_COUNT);
        pass.multi_draw_indirect(&args_buffer, 0, 3);
    }
    readback.copy_from(device, &mut encoder, &texture);
    ctx.queue.submit([encoder.finish()]);

    readback.assert_buffer_contents(&ctx, &[1, 2, 3]).await;
}

#[apply(gpu_test!)]
static DRAW_INDEX_VALUES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(
        readback_params()
            // https://github.com/gfx-rs/wgpu/issues/9187
            .expect_fail(FailureCase::kosmic_krisp().panic("assertion failed: result_buffer")),
    )
    .run_async(draw_index_values);

async fn draw_index_values(ctx: TestingContext) {
    let device = &ctx.device;
    let args = draw_args_buffer(device, 3);
    let indexed_args = draw_indexed_args_buffer(device, 3);

    check_draw_indices(&ctx, [1, 0, 0], |pass, _| pass.draw(0..3, 0..1)).await;
    check_draw_indices(&ctx, [1, 0, 0], |pass, indices| {
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed(0..3, 0, 0..1);
    })
    .await;
    check_draw_indices(&ctx, [1, 0, 0], |pass, _| pass.draw_indirect(&args, 0)).await;
    check_draw_indices(&ctx, [1, 0, 0], |pass, indices| {
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.draw_indexed_indirect(&indexed_args, 0);
    })
    .await;
    check_draw_indices(&ctx, [1, 2, 3], |pass, _| {
        pass.multi_draw_indirect(&args, 0, 3)
    })
    .await;
    check_draw_indices(&ctx, [1, 2, 3], |pass, indices| {
        pass.set_index_buffer(indices.slice(..), wgpu::IndexFormat::Uint32);
        pass.multi_draw_indexed_indirect(&indexed_args, 0, 3);
    })
    .await;
    // A direct draw after a multi-draw reads 0 again.
    check_draw_indices(&ctx, [1, 2, 1], |pass, _| {
        pass.multi_draw_indirect(&args, 0, 2);
        pass.draw(6..9, 0..1);
    })
    .await;
}

/// Arguments of `count` draws, where draw `i` covers texel `i`.
fn draw_args_buffer(device: &wgpu::Device, count: u32) -> wgpu::Buffer {
    let args: Vec<u8> = (0..count)
        .flat_map(|draw| {
            wgpu::util::DrawIndirectArgs {
                vertex_count: 3,
                instance_count: 1,
                first_vertex: 3 * draw,
                first_instance: 0,
            }
            .as_bytes()
            .to_vec()
        })
        .collect();
    device.create_buffer_init(&BufferInitDescriptor {
        label: None,
        contents: &args,
        usage: wgpu::BufferUsages::INDIRECT,
    })
}

/// Arguments of `count` indexed draws, where draw `i` covers texel `i`.
fn draw_indexed_args_buffer(device: &wgpu::Device, count: u32) -> wgpu::Buffer {
    let args: Vec<u8> = (0..count)
        .flat_map(|draw| {
            wgpu::util::DrawIndexedIndirectArgs {
                index_count: 3,
                instance_count: 1,
                first_index: 3 * draw,
                base_vertex: 0,
                first_instance: 0,
            }
            .as_bytes()
            .to_vec()
        })
        .collect();
    device.create_buffer_init(&BufferInitDescriptor {
        label: None,
        contents: &args,
        usage: wgpu::BufferUsages::INDIRECT,
    })
}

/// Renders into three texels with `encode`, and checks that they hold `expected`. Each draw
/// writes `draw_index + 1` into the texel `vertex_index / 3`. `encode` gets an index buffer
/// whose indices are equal to their positions.
async fn check_draw_indices(
    ctx: &TestingContext,
    expected: [u8; 3],
    encode: impl FnOnce(&mut wgpu::RenderPass<'_>, &wgpu::Buffer),
) {
    const SHADER: &str = "\
enable draw_index;

struct VertexOutput {
    @builtin(position) position: vec4<f32>,
    @location(0) @interpolate(flat) draw_index: u32,
}

@vertex
fn vertex(
    @builtin(vertex_index) vertex_index: u32,
    @builtin(draw_index) draw_index: u32,
) -> VertexOutput {
    // A triangle that covers only the center of one of the three texels.
    let center = (f32(vertex_index / 3u) + 0.5) / 3.0 * 2.0 - 1.0;
    let corners = array(vec2(-0.3, -2.0), vec2(0.3, -2.0), vec2(0.0, 2.0));
    let position = vec2(center, 0.0) + corners[vertex_index % 3u];
    return VertexOutput(vec4<f32>(position, 0.0, 1.0), draw_index);
}

@fragment
fn fragment(input: VertexOutput) -> @location(0) u32 {
    return input.draw_index + 1u;
}
";

    let device = &ctx.device;
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(SHADER.into()),
    });
    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: VertexState {
            module: &module,
            entry_point: Some("vertex"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(FragmentState {
            module: &module,
            entry_point: Some("fragment"),
            compilation_options: Default::default(),
            targets: &[Some(TextureFormat::R8Uint.into())],
        }),
        multiview_mask: None,
        cache: None,
    });

    let indices: Vec<u32> = (0..9).collect();
    let index_buffer = device.create_buffer_init(&BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(&indices),
        usage: wgpu::BufferUsages::INDEX,
    });

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: 3,
            height: 1,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TextureFormat::R8Uint,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&Default::default());
    let readback = ReadbackBuffers::new(device, &texture);

    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        encode(&mut pass, &index_buffer);
    }
    readback.copy_from(device, &mut encoder, &texture);
    ctx.queue.submit([encoder.finish()]);

    readback.assert_buffer_contents(ctx, &expected).await;
}
