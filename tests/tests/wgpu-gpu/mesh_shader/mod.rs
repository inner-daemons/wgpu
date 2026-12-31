use wgpu::util::DeviceExt;
use wgpu_test::{
    apply, gpu_test, image::ReadbackBuffers, GpuTestConfiguration, GpuTestInitializer,
    TestParameters, TestingContext,
};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_PIPELINE_BASIC_MESH,
        MESH_PIPELINE_BASIC_TASK_MESH,
        MESH_PIPELINE_BASIC_MESH_FRAG,
        MESH_PIPELINE_BASIC_TASK_MESH_FRAG,
        MESH_DRAW,
        MESH_DRAW_NO_TASK,
        MESH_DRAW_DIVERGENT,
        MESH_DRAW_INDIRECT,
        MESH_MULTI_DRAW_INDIRECT,
        MESH_MULTI_DRAW_INDIRECT_COLOR_READBACK,
        MESH_MULTI_DRAW_INDIRECT_COUNT,
        MESH_PIPELINE_BASIC_MESH_NO_DRAW,
        MESH_PIPELINE_BASIC_TASK_MESH_FRAG_NO_DRAW,
        MESH_STORAGE_THEN_COMPUTE,
    ]);
}

fn create_depth(
    device: &wgpu::Device,
) -> (wgpu::Texture, wgpu::TextureView, wgpu::DepthStencilState) {
    let image_size = wgpu::Extent3d {
        width: 64,
        height: 64,
        depth_or_array_layers: 1,
    };
    let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: image_size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Depth32Float,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let depth_view = depth_texture.create_view(&Default::default());
    let state = wgpu::DepthStencilState {
        format: wgpu::TextureFormat::Depth32Float,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::Less), // 1.
        stencil: wgpu::StencilState::default(),           // 2.
        bias: wgpu::DepthBiasState::default(),
    };
    (depth_texture, depth_view, state)
}

struct MeshPipelineTestInfo {
    use_task: bool,
    use_frag: bool,
    draw: bool,
    divergent: bool,
}

fn mesh_pipeline_build(ctx: &TestingContext, info: MeshPipelineTestInfo) {
    let device = &ctx.device;
    let (_depth_image, depth_view, depth_state) = create_depth(device);

    let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[],
        immediate_size: 0,
    });
    let pipeline = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        task: info.use_task.then_some(wgpu::TaskState {
            module: &shader,
            entry_point: Some("ts_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        mesh: wgpu::MeshState {
            module: &shader,
            entry_point: Some(if info.divergent && info.use_task {
                "ms_divergent"
            } else if info.use_task {
                "ms_main"
            } else {
                "ms_no_ts"
            }),
            compilation_options: Default::default(),
        },
        fragment: info.use_frag.then_some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(depth_state),
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });
    if info.draw {
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&pipeline);
            pass.draw_mesh_tasks(1, 1, 1);
        }
        ctx.queue.submit(Some(encoder.finish()));
        ctx.device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
    }
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum DrawType {
    #[allow(dead_code)]
    Standard,
    Indirect,
    MultiIndirect,
    MultiIndirectCount,
}

fn mesh_draw(ctx: &TestingContext, draw_type: DrawType, info: MeshPipelineTestInfo) {
    let device = &ctx.device;
    let (_depth_image, depth_view, depth_state) = create_depth(device);

    let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[],
        immediate_size: 0,
    });
    let pipeline = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        task: info.use_task.then_some(wgpu::TaskState {
            module: &shader,
            entry_point: Some("ts_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        mesh: wgpu::MeshState {
            module: &shader,
            entry_point: Some(if info.divergent && info.use_task {
                "ms_divergent"
            } else if info.use_task {
                "ms_main"
            } else {
                "ms_no_ts"
            }),
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: Some(depth_state),
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });
    let buffer = match draw_type {
        DrawType::Standard => None,
        DrawType::Indirect | DrawType::MultiIndirect | DrawType::MultiIndirectCount => Some(
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                usage: wgpu::BufferUsages::INDIRECT,
                contents: bytemuck::bytes_of(&[1u32; 4]),
            }),
        ),
    };
    let count_buffer = match draw_type {
        DrawType::MultiIndirectCount => Some(device.create_buffer_init(
            &wgpu::util::BufferInitDescriptor {
                label: None,
                usage: wgpu::BufferUsages::INDIRECT,
                contents: bytemuck::bytes_of(&[1u32; 1]),
            },
        )),
        _ => None,
    };
    let mut encoder =
        device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        match draw_type {
            DrawType::Standard => pass.draw_mesh_tasks(1, 1, 1),
            DrawType::Indirect => pass.draw_mesh_tasks_indirect(buffer.as_ref().unwrap(), 0),
            DrawType::MultiIndirect => {
                pass.multi_draw_mesh_tasks_indirect(buffer.as_ref().unwrap(), 0, 1)
            }
            DrawType::MultiIndirectCount => pass.multi_draw_mesh_tasks_indirect_count(
                buffer.as_ref().unwrap(),
                0,
                count_buffer.as_ref().unwrap(),
                0,
                1,
            ),
        }
    }
    ctx.queue.submit(Some(encoder.finish()));
    ctx.device
        .poll(wgpu::PollType::wait_indefinitely())
        .unwrap();
}

async fn mesh_multi_draw_indirect_color_readback(ctx: TestingContext) {
    let device = &ctx.device;
    let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[],
        immediate_size: 0,
    });
    let pipeline = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
        label: None,
        layout: Some(&layout),
        task: Some(wgpu::TaskState {
            module: &shader,
            entry_point: Some("ts_main"),
            compilation_options: wgpu::PipelineCompilationOptions::default(),
        }),
        mesh: wgpu::MeshState {
            module: &shader,
            entry_point: Some("ms_main"),
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module: &shader,
            entry_point: Some("fs_main"),
            targets: &[Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Rgba8Unorm,
                blend: None,
                write_mask: wgpu::ColorWrites::ALL,
            })],
            compilation_options: Default::default(),
        }),
        primitive: wgpu::PrimitiveState {
            cull_mode: Some(wgpu::Face::Back),
            ..Default::default()
        },
        depth_stencil: None,
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });

    // Enough draws to take Metal's ICB path (`ICB_MIN_DRAW_COUNT`).
    let indirect_args = [wgpu::util::DispatchIndirectArgs { x: 1, y: 1, z: 1 }; 512];
    let indirect_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        usage: wgpu::BufferUsages::INDIRECT,
        contents: bytemuck::cast_slice(&indirect_args),
    });

    let texture_size = wgpu::Extent3d {
        width: 64,
        height: 64,
        depth_or_array_layers: 1,
    };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: texture_size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let texture_view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let readback = ReadbackBuffers::new(device, &texture);

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: None,
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &texture_view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations {
                    // Transparent black, so an untouched target reads back as
                    // all zeros and the assertion below cannot pass vacuously.
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        pass.set_pipeline(&pipeline);
        pass.multi_draw_mesh_tasks_indirect(&indirect_buffer, 0, indirect_args.len() as u32);
    }

    readback.copy_from(device, &mut encoder, &texture);
    ctx.queue.submit([encoder.finish()]);

    assert!(
        !readback.are_zero(&ctx).await,
        "multi_draw_mesh_tasks_indirect should render something over the transparent clear"
    );
}

fn default_gpu_test_config(draw_type: DrawType) -> GpuTestConfiguration {
    let params = TestParameters::default();
    // Metal's shader validation layer (MTL_SHADER_VALIDATION=1, which the
    // harness enables) makes GPU-generated mesh commands in indirect command
    // buffers execute without drawing anything on macOS 26+ / Apple9, and
    // reports nothing; the same commands draw correctly without it. That
    // holds with every inherited bind count at 31 too, so it isn't a bind
    // count the commands read past. Multi-draws can be lowered to ICBs on
    // Metal, so they run without shader validation, as the ray-tracing tests
    // already do.
    let params = match draw_type {
        DrawType::MultiIndirect => params.disable_mtl_shader_validation(),
        DrawType::Standard | DrawType::Indirect | DrawType::MultiIndirectCount => params,
    };
    GpuTestConfiguration::new().parameters(
        params
            .instance_flags(wgpu::InstanceFlags::GPU_BASED_VALIDATION)
            .features(
                wgpu::Features::EXPERIMENTAL_MESH_SHADER
                    | wgpu::Features::PASSTHROUGH_SHADERS
                    | match draw_type {
                        DrawType::Standard | DrawType::Indirect | DrawType::MultiIndirect => {
                            wgpu::Features::empty()
                        }
                        DrawType::MultiIndirectCount => wgpu::Features::MULTI_DRAW_INDIRECT_COUNT,
                    },
            )
            .limits(wgpu::Limits::default().using_recommended_minimum_mesh_shader_values())
            .skip(wgpu_test::FailureCase {
                backends: None,
                // Skip Mesa because LLVMPIPE has what is believed to be a driver bug
                vendor: Some(0x10005),
                adapter: None,
                driver: None,
                reasons: vec![],
                behavior: wgpu_test::FailureBehavior::Ignore,
            }),
    )
}

#[apply(gpu_test!)]
pub static MESH_PIPELINE_BASIC_MESH: GpuTestConfiguration =
    default_gpu_test_config(DrawType::Standard).run_sync(|ctx| {
        mesh_pipeline_build(
            &ctx,
            MeshPipelineTestInfo {
                use_task: false,
                use_frag: false,
                draw: true,
                divergent: false,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_PIPELINE_BASIC_TASK_MESH: GpuTestConfiguration =
    default_gpu_test_config(DrawType::Standard).run_sync(|ctx| {
        mesh_pipeline_build(
            &ctx,
            MeshPipelineTestInfo {
                use_task: true,
                use_frag: false,
                draw: true,
                divergent: false,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_PIPELINE_BASIC_MESH_FRAG: GpuTestConfiguration =
    default_gpu_test_config(DrawType::Standard).run_sync(|ctx| {
        mesh_pipeline_build(
            &ctx,
            MeshPipelineTestInfo {
                use_task: false,
                use_frag: true,
                draw: true,
                divergent: false,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_PIPELINE_BASIC_TASK_MESH_FRAG: GpuTestConfiguration =
    default_gpu_test_config(DrawType::Standard).run_sync(|ctx| {
        mesh_pipeline_build(
            &ctx,
            MeshPipelineTestInfo {
                use_task: true,
                use_frag: true,
                draw: true,
                divergent: false,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_PIPELINE_BASIC_MESH_NO_DRAW: GpuTestConfiguration =
    default_gpu_test_config(DrawType::Standard).run_sync(|ctx| {
        mesh_pipeline_build(
            &ctx,
            MeshPipelineTestInfo {
                use_task: false,
                use_frag: false,
                draw: false,
                divergent: false,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_PIPELINE_BASIC_TASK_MESH_FRAG_NO_DRAW: GpuTestConfiguration =
    default_gpu_test_config(DrawType::Standard).run_sync(|ctx| {
        mesh_pipeline_build(
            &ctx,
            MeshPipelineTestInfo {
                use_task: true,
                use_frag: true,
                draw: false,
                divergent: false,
            },
        );
    });

// Mesh draw
#[apply(gpu_test!)]
pub static MESH_DRAW: GpuTestConfiguration =
    default_gpu_test_config(DrawType::Standard).run_sync(|ctx| {
        mesh_draw(
            &ctx,
            DrawType::Standard,
            MeshPipelineTestInfo {
                use_task: true,
                use_frag: true,
                draw: true,
                divergent: false,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_DRAW_NO_TASK: GpuTestConfiguration = default_gpu_test_config(DrawType::Standard)
    .run_sync(|ctx| {
        mesh_draw(
            &ctx,
            DrawType::Standard,
            MeshPipelineTestInfo {
                use_task: false,
                use_frag: true,
                draw: true,
                divergent: false,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_DRAW_DIVERGENT: GpuTestConfiguration = default_gpu_test_config(DrawType::Standard)
    .run_sync(|ctx| {
        mesh_draw(
            &ctx,
            DrawType::Standard,
            MeshPipelineTestInfo {
                use_task: false,
                use_frag: true,
                draw: true,
                divergent: true,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_DRAW_INDIRECT: GpuTestConfiguration = default_gpu_test_config(DrawType::Indirect)
    .run_sync(|ctx| {
        mesh_draw(
            &ctx,
            DrawType::Indirect,
            MeshPipelineTestInfo {
                use_task: true,
                use_frag: true,
                draw: true,
                divergent: false,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_MULTI_DRAW_INDIRECT: GpuTestConfiguration =
    default_gpu_test_config(DrawType::MultiIndirect).run_sync(|ctx| {
        mesh_draw(
            &ctx,
            DrawType::MultiIndirect,
            MeshPipelineTestInfo {
                use_task: true,
                use_frag: true,
                draw: true,
                divergent: false,
            },
        );
    });
#[apply(gpu_test!)]
pub static MESH_MULTI_DRAW_INDIRECT_COLOR_READBACK: GpuTestConfiguration =
    default_gpu_test_config(DrawType::MultiIndirect)
        .run_async(mesh_multi_draw_indirect_color_readback);
#[apply(gpu_test!)]
pub static MESH_MULTI_DRAW_INDIRECT_COUNT: GpuTestConfiguration =
    default_gpu_test_config(DrawType::MultiIndirectCount).run_sync(|ctx| {
        mesh_draw(
            &ctx,
            DrawType::MultiIndirectCount,
            MeshPipelineTestInfo {
                use_task: true,
                use_frag: true,
                draw: true,
                divergent: false,
            },
        );
    });

/// Without the barrier between the passes, this is only reported by synchronization validation
/// with `VK_LAYER_SYNCVAL_SHADER_ACCESSES_HEURISTIC=1`.
#[apply(gpu_test!)]
pub static MESH_STORAGE_THEN_COMPUTE: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(
        TestParameters::default()
            .features(wgpu::Features::EXPERIMENTAL_MESH_SHADER)
            .downlevel_flags(wgpu::DownlevelFlags::FRAGMENT_WRITABLE_STORAGE)
            .limits(wgpu::Limits::default().using_recommended_minimum_mesh_shader_values()),
    )
    .run_async(|ctx| async move { mesh_storage_then_compute(&ctx).await });

async fn mesh_storage_then_compute(ctx: &TestingContext) {
    let device = &ctx.device;
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(
            "
            enable wgpu_mesh_shader;

            @group(0) @binding(0) var<storage, read_write> written: array<u32, 128>;
            var<task_payload> payload: u32;

            @task @payload(payload) @workgroup_size(64)
            fn ts_main(
                @builtin(local_invocation_index) lid: u32,
            ) -> @builtin(mesh_task_size) vec3<u32> {
                written[lid] = 1000 + lid;
                if lid == 0 { payload = 64; }
                return vec3(1, 1, 1);
            }

            struct V { @builtin(position) position: vec4<f32> }
            struct P { @builtin(triangle_indices) indices: vec3<u32> }
            struct MeshOutput {
                @builtin(vertices) vertices: array<V, 3>,
                @builtin(primitives) primitives: array<P, 1>,
                @builtin(vertex_count) vertex_count: u32,
                @builtin(primitive_count) primitive_count: u32,
            }
            var<workgroup> mesh_output: MeshOutput;

            @mesh(mesh_output) @payload(payload) @workgroup_size(64)
            fn ms_main(@builtin(local_invocation_index) lid: u32) {
                let i = payload + lid;
                written[i] = 1000 + i;
            }

            @group(0) @binding(1) var<storage, read> source: array<u32, 128>;
            @group(0) @binding(2) var<storage, read_write> copy: array<u32, 128>;
            @compute @workgroup_size(64)
            fn cs_main(@builtin(global_invocation_id) id: vec3<u32>) {
                copy[id.x] = source[id.x] + 1;
            }"
            .into(),
        ),
    });
    let (_depth_image, depth_view, depth_state) = create_depth(device);
    let render = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
        label: None,
        layout: None,
        task: Some(wgpu::TaskState {
            module: &module,
            entry_point: Some("ts_main"),
            compilation_options: Default::default(),
        }),
        mesh: wgpu::MeshState {
            module: &module,
            entry_point: Some("ms_main"),
            compilation_options: Default::default(),
        },
        fragment: None,
        primitive: Default::default(),
        depth_stencil: Some(depth_state),
        multisample: Default::default(),
        multiview: None,
        cache: None,
    });
    let compute = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: None,
        layout: None,
        module: &module,
        entry_point: Some("cs_main"),
        compilation_options: Default::default(),
        cache: None,
    });

    let buffer = |usage| {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 4 * 128,
            usage,
            mapped_at_creation: false,
        })
    };
    let written = buffer(wgpu::BufferUsages::STORAGE);
    let copy = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let readback = buffer(wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ);
    let render_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &render.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: written.as_entire_binding(),
        }],
    });
    let compute_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &compute.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry {
                binding: 1,
                resource: written.as_entire_binding(),
            },
            wgpu::BindGroupEntry {
                binding: 2,
                resource: copy.as_entire_binding(),
            },
        ],
    });

    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        pass.set_pipeline(&render);
        pass.set_bind_group(0, &render_group, &[]);
        pass.draw_mesh_tasks(1, 1, 1);
    }
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&compute);
        pass.set_bind_group(0, &compute_group, &[]);
        pass.dispatch_workgroups(2, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&copy, 0, &readback, 0, readback.size());
    ctx.queue.submit([encoder.finish()]);

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, Result::unwrap);
    ctx.async_poll(wgpu::PollType::wait_indefinitely())
        .await
        .unwrap();
    let copied: Vec<u32> = bytemuck::pod_collect_to_vec(&slice.get_mapped_range().unwrap());
    assert_eq!(copied, (0..128).map(|i| 1001 + i).collect::<Vec<_>>());
}
