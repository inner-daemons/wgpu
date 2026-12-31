//! O22, O26, O30, O33 and O35 of `docs/mesh-shader-rework-tests.md`, which need their own passes

use wgpu::util::DeviceExt;
use wgpu_test::{apply, gpu_test, GpuTestConfiguration, GpuTestInitializer, TestingContext};

use super::harness::mesh_params;

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_STORAGE_THEN_COMPUTE,
        MESH_COMPUTE_THEN_STORAGE,
        MESH_MANY_DRAWS,
        MESH_OCCLUSION_QUERIES,
        MESH_BINDING_SIZES_AND_IMMEDIATES,
    ]);
}

pub(super) fn shader(device: &wgpu::Device, source: &str) -> wgpu::ShaderModule {
    device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: None,
        source: wgpu::ShaderSource::Wgsl(format!("enable wgpu_mesh_shader;\n{source}").into()),
    })
}

pub(super) struct Pipeline<'a> {
    pub module: &'a wgpu::ShaderModule,
    pub layout: Option<&'a wgpu::PipelineLayout>,
    pub task: Option<&'a str>,
    pub mesh: &'a str,
    pub fragment: &'a str,
    pub format: wgpu::TextureFormat,
    pub constants: &'a [(&'a str, f64)],
    pub cull_mode: Option<wgpu::Face>,
    pub depth_stencil: Option<wgpu::DepthStencilState>,
    pub samples: u32,
}

impl<'a> Pipeline<'a> {
    pub fn new(module: &'a wgpu::ShaderModule, mesh: &'a str, fragment: &'a str) -> Self {
        Self {
            module,
            layout: None,
            task: None,
            mesh,
            fragment,
            format: wgpu::TextureFormat::Rgba8Unorm,
            constants: &[],
            cull_mode: None,
            depth_stencil: None,
            samples: 1,
        }
    }

    pub fn build(self, device: &wgpu::Device) -> wgpu::RenderPipeline {
        let compilation_options = wgpu::PipelineCompilationOptions {
            constants: self.constants,
            ..Default::default()
        };
        device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
            label: None,
            layout: self.layout,
            task: self.task.map(|entry_point| wgpu::TaskState {
                module: self.module,
                entry_point: Some(entry_point),
                compilation_options: compilation_options.clone(),
            }),
            mesh: wgpu::MeshState {
                module: self.module,
                entry_point: Some(self.mesh),
                compilation_options: compilation_options.clone(),
            },
            fragment: Some(wgpu::FragmentState {
                module: self.module,
                entry_point: Some(self.fragment),
                targets: &[Some(self.format.into())],
                compilation_options,
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: self.cull_mode,
                ..Default::default()
            },
            depth_stencil: self.depth_stencil,
            multisample: wgpu::MultisampleState {
                count: self.samples,
                ..Default::default()
            },
            multiview_mask: None,
            cache: None,
        })
    }
}

pub(super) fn target(
    device: &wgpu::Device,
    [width, height]: [u32; 2],
    format: wgpu::TextureFormat,
    sample_count: u32,
) -> (wgpu::Texture, wgpu::TextureView) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: match sample_count {
            1 => wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            _ => wgpu::TextureUsages::RENDER_ATTACHMENT,
        },
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&Default::default());
    (texture, view)
}

pub(super) fn color_attachment(
    view: &wgpu::TextureView,
) -> Option<wgpu::RenderPassColorAttachment<'_>> {
    Some(wgpu::RenderPassColorAttachment {
        view,
        resolve_target: None,
        depth_slice: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
            store: wgpu::StoreOp::Store,
        },
    })
}

pub(super) async fn read<T: bytemuck::Pod>(ctx: &TestingContext, buffer: &wgpu::Buffer) -> Vec<T> {
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, Result::unwrap);
    ctx.async_poll(wgpu::PollType::wait_indefinitely())
        .await
        .unwrap();
    bytemuck::pod_collect_to_vec(&slice.get_mapped_range().unwrap())
}

fn buffer(device: &wgpu::Device, size: u64, usage: wgpu::BufferUsages) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size,
        usage,
        mapped_at_creation: false,
    })
}

fn bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    bindings: &[(u32, wgpu::BindingResource<'_>)],
) -> wgpu::BindGroup {
    let entries: Vec<_> = bindings
        .iter()
        .map(|(binding, resource)| wgpu::BindGroupEntry {
            binding: *binding,
            resource: resource.clone(),
        })
        .collect();
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout,
        entries: &entries,
    })
}

/// O22
#[apply(gpu_test!)]
pub static MESH_STORAGE_THEN_COMPUTE: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let device = &ctx.device;
        let module = shader(
            device,
            "
            @group(0) @binding(0) var<storage, read_write> written: array<u32, 512>;
            var<task_payload> payload: u32;

            @task @payload(payload) @workgroup_size(64)
            fn ts_main(
                @builtin(workgroup_id) id: vec3<u32>,
                @builtin(local_invocation_index) lid: u32,
            ) {
                let i = 64 * id.x + lid;
                written[i] = 1000 + i;
                if lid == 0 { payload = id.x; }
                emitMeshTasks(1, 1, 1);
            }
            struct V { @builtin(position) position: vec4<f32> }
            @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(64)
            fn ms_main(@builtin(local_invocation_index) lid: u32) {
                setMeshOutputs(0, 0);
                let i = 256 + 64 * payload + lid;
                written[i] = 1000 + i;
            }
            @fragment
            fn fs_main() -> @location(0) vec4<f32> { return vec4(1.0); }

            @group(0) @binding(1) var<storage, read> source: array<u32, 512>;
            @group(0) @binding(2) var<storage, read_write> copy: array<u32, 512>;
            @compute @workgroup_size(64)
            fn cs_main(@builtin(global_invocation_id) id: vec3<u32>) {
                copy[id.x] = source[id.x] + 1;
            }",
        );
        let render = Pipeline {
            task: Some("ts_main"),
            ..Pipeline::new(&module, "ms_main", "fs_main")
        }
        .build(device);
        let compute = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: Some("cs_main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let usage = wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC;
        let written = buffer(device, 4 * 512, usage);
        let copy = buffer(device, 4 * 512, usage);
        let readback = buffer(
            device,
            4 * 512,
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        );
        let render_group = bind_group(
            device,
            &render.get_bind_group_layout(0),
            &[(0, written.as_entire_binding())],
        );
        let compute_group = bind_group(
            device,
            &compute.get_bind_group_layout(0),
            &[
                (1, written.as_entire_binding()),
                (2, copy.as_entire_binding()),
            ],
        );
        let (_texture, view) = target(device, [4, 4], wgpu::TextureFormat::Rgba8Unorm, 1);

        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color_attachment(&view)],
                ..Default::default()
            });
            pass.set_pipeline(&render);
            pass.set_bind_group(0, &render_group, &[]);
            pass.draw_mesh_tasks(4, 1, 1);
        }
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&compute);
            pass.set_bind_group(0, &compute_group, &[]);
            pass.dispatch_workgroups(8, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&copy, 0, &readback, 0, readback.size());
        ctx.queue.submit([encoder.finish()]);

        let copied: Vec<u32> = read(&ctx, &readback).await;
        assert_eq!(copied, (0..512).map(|i| 1001 + i).collect::<Vec<_>>());
    });

/// O35. The task and mesh shaders pass on what they read as per-primitive data, so that they write
/// to nothing themselves.
#[apply(gpu_test!)]
pub static MESH_COMPUTE_THEN_STORAGE: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let device = &ctx.device;
        let module = shader(
            device,
            "
            @group(0) @binding(0) var<storage, read_write> written: array<u32, 128>;
            @group(0) @binding(1) var written_texture: texture_storage_2d<r32uint, write>;
            @compute @workgroup_size(64)
            fn cs_main(@builtin(global_invocation_id) id: vec3<u32>) {
                written[id.x] = 1000 + id.x;
                if id.x < 64 {
                    textureStore(written_texture, vec2(id.x, 0), vec4(2000 + id.x));
                }
            }

            @group(0) @binding(2) var<storage, read> source: array<u32, 128>;
            @group(0) @binding(3) var source_texture: texture_storage_2d<r32uint, read>;
            var<task_payload> payload: array<u32, 64>;

            @task @payload(payload) @workgroup_size(64)
            fn ts_main(@builtin(local_invocation_index) lid: u32) {
                payload[lid] = source[lid];
                emitMeshTasks(1, 1, 1);
            }
            struct V { @builtin(position) position: vec4<f32> }
            struct P { @location(0) @interpolate(per_primitive) values: vec3<u32> }
            @mesh(triangles) @vertices(192, V) @primitives(64, P) @payload(payload)
            @workgroup_size(64)
            fn ms_main(@builtin(local_invocation_index) i: u32) {
                setMeshOutputs(192, 64);
                let center = vec2(f32(i % 8), f32(i / 8)) + 0.5;
                for (var c = 0u; c < 3; c++) {
                    var offsets = array(vec2(0.0, -0.4), vec2(-0.4, 0.4), vec2(0.4, 0.4));
                    let p = (center + offsets[c]) / 4.0;
                    setVertex(3 * i + c, V(vec4(p.x - 1.0, 1.0 - p.y, 0.5, 1.0)));
                }
                setPrimitiveIndices(i, 3 * i + vec3(0u, 1u, 2u));
                let texel = textureLoad(source_texture, vec2(i, 0)).x;
                setPrimitive(i, P(vec3(payload[i], source[64 + i], texel)));
            }
            @fragment
            fn fs_main(p: P) -> @location(0) vec4<u32> { return vec4(p.values, 1); }",
        );
        let compute = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: Some("cs_main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let format = wgpu::TextureFormat::Rgba32Uint;
        let render = Pipeline {
            task: Some("ts_main"),
            format,
            ..Pipeline::new(&module, "ms_main", "fs_main")
        }
        .build(device);
        let written = buffer(device, 4 * 128, wgpu::BufferUsages::STORAGE);
        let storage_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width: 64,
                height: 1,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::R32Uint,
            usage: wgpu::TextureUsages::STORAGE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let storage_view = storage_texture.create_view(&Default::default());
        let compute_group = bind_group(
            device,
            &compute.get_bind_group_layout(0),
            &[
                (0, written.as_entire_binding()),
                (1, wgpu::BindingResource::TextureView(&storage_view)),
            ],
        );
        let render_group = bind_group(
            device,
            &render.get_bind_group_layout(0),
            &[
                (2, written.as_entire_binding()),
                (3, wgpu::BindingResource::TextureView(&storage_view)),
            ],
        );
        let (texture, view) = target(device, [8, 8], format, 1);
        let readback = wgpu_test::image::ReadbackBuffers::new(device, &texture);

        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_compute_pass(&Default::default());
            pass.set_pipeline(&compute);
            pass.set_bind_group(0, &compute_group, &[]);
            pass.dispatch_workgroups(2, 1, 1);
        }
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color_attachment(&view)],
                ..Default::default()
            });
            pass.set_pipeline(&render);
            pass.set_bind_group(0, &render_group, &[]);
            pass.draw_mesh_tasks(1, 1, 1);
        }
        readback.copy_from(device, &mut encoder, &texture);
        ctx.queue.submit([encoder.finish()]);

        let pixels = readback.retrieve(&ctx, wgpu::TextureAspect::All).await;
        let pixels: Vec<[u32; 4]> = bytemuck::pod_collect_to_vec(pixels.all());
        let expected: Vec<_> = (0..64).map(|i| [1000 + i, 1064 + i, 2000 + i, 1]).collect();
        assert_eq!(pixels, expected);
    });

/// O26. Draw `i` colors pixel `i`, which it only knows from its bind group.
#[apply(gpu_test!)]
pub static MESH_MANY_DRAWS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        const SIZE: [u32; 2] = [40, 25];
        const DRAWS: u32 = SIZE[0] * SIZE[1];
        const PIPELINES: u32 = 10;
        let device = &ctx.device;
        let module = shader(
            device,
            "
            @id(0) override k: u32 = 0;
            @group(0) @binding(0) var<uniform> draw: vec4<u32>;
            var<task_payload> payload: u32;
            struct V { @builtin(position) position: vec4<f32> }
            struct P { @location(0) @interpolate(per_primitive) k: u32 }

            fn output(i: u32) {
                let center = vec2(f32(i % 40), f32(i / 40)) + 0.5;
                for (var c = 0u; c < 3; c++) {
                    var offsets = array(vec2(0.0, -0.4), vec2(-0.4, 0.4), vec2(0.4, 0.4));
                    let p = (center + offsets[c]) / vec2(20.0, 12.5);
                    setVertex(c, V(vec4(p.x - 1.0, 1.0 - p.y, 0.5, 1.0)));
                }
                setPrimitiveIndices(0, vec3(0, 1, 2));
                setPrimitive(0, P(k));
            }
            @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
            fn ms_main() {
                setMeshOutputs(3, 1);
                output(draw.x);
            }

            @task @payload(payload) @workgroup_size(1)
            fn ts_main() {
                payload = draw.x;
                emitMeshTasks(1, 1, 1);
            }
            @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload) @workgroup_size(1)
            fn ms_task() {
                setMeshOutputs(3, 1);
                output(payload);
            }

            @fragment
            fn fs_main(p: P) -> @location(0) vec4<u32> { return vec4(draw.x, p.k, 1, 1); }",
        );
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::TASK
                    | wgpu::ShaderStages::MESH
                    | wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        // Every other pipeline has a task shader.
        let pipelines: Vec<_> = (0..PIPELINES)
            .map(|k| {
                let task = k % 2 == 1;
                Pipeline {
                    layout: Some(&pipeline_layout),
                    task: task.then_some("ts_main"),
                    format: wgpu::TextureFormat::Rgba32Uint,
                    constants: &[("0", f64::from(k))],
                    ..Pipeline::new(&module, if task { "ms_task" } else { "ms_main" }, "fs_main")
                }
                .build(device)
            })
            .collect();
        let groups: Vec<_> = (0..DRAWS)
            .map(|i| {
                let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: bytemuck::bytes_of(&[i, 0, 0, 0]),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
                bind_group(device, &layout, &[(0, params.as_entire_binding())])
            })
            .collect();
        let format = wgpu::TextureFormat::Rgba32Uint;
        let (texture, view) = target(device, SIZE, format, 1);
        let readback = wgpu_test::image::ReadbackBuffers::new(device, &texture);

        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color_attachment(&view)],
                ..Default::default()
            });
            for (i, group) in groups.iter().enumerate() {
                pass.set_pipeline(&pipelines[i % pipelines.len()]);
                pass.set_bind_group(0, group, &[]);
                pass.draw_mesh_tasks(1, 1, 1);
            }
        }
        readback.copy_from(device, &mut encoder, &texture);
        ctx.queue.submit([encoder.finish()]);

        let pixels = readback.retrieve(&ctx, wgpu::TextureAspect::All).await;
        let pixels: Vec<[u32; 4]> = bytemuck::pod_collect_to_vec(pixels.all());
        for (i, pixel) in (0..DRAWS).zip(&pixels) {
            assert_eq!(*pixel, [i, i % PIPELINES, 1, 1], "pixel {i}");
        }
    });

/// O30
#[apply(gpu_test!)]
pub static MESH_OCCLUSION_QUERIES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let device = &ctx.device;
        let module = shader(
            device,
            "
            override vertices: u32 = 3;
            override primitives: u32 = 1;
            override x: f32 = 0.0;
            override z: f32 = 0.5;
            override reversed: bool = false;
            override culled: bool = false;
            override emitted: u32 = 1;
            var<task_payload> payload: u32;
            struct V { @builtin(position) position: vec4<f32> }
            struct P { @builtin(cull_primitive) cull: bool }

            fn output() {
                setVertex(0, V(vec4(x, 0.8, z, 1.0)));
                setVertex(1, V(vec4(x - 0.8, -0.8, z, 1.0)));
                setVertex(2, V(vec4(x + 0.8, -0.8, z, 1.0)));
                setPrimitiveIndices(0, select(vec3(0u, 1u, 2u), vec3(0u, 2u, 1u), reversed));
                setPrimitive(0, P(culled));
            }
            @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
            fn ms_main() {
                setMeshOutputs(vertices, primitives);
                output();
            }

            @task @payload(payload) @workgroup_size(1)
            fn ts_main() { emitMeshTasks(emitted, 1, 1); }
            @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload) @workgroup_size(1)
            fn ms_task() {
                setMeshOutputs(vertices, primitives);
                output();
            }

            @fragment
            fn fs_main() -> @location(0) vec4<f32> { return vec4(1.0); }",
        );
        let depth_format = wgpu::TextureFormat::Depth32Float;
        let pipeline = |task: bool, constants: &[(&str, f64)]| {
            Pipeline {
                task: task.then_some("ts_main"),
                constants,
                cull_mode: Some(wgpu::Face::Back),
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: depth_format,
                    depth_write_enabled: Some(true),
                    depth_compare: Some(wgpu::CompareFunction::Less),
                    stencil: Default::default(),
                    bias: Default::default(),
                }),
                ..Pipeline::new(&module, if task { "ms_task" } else { "ms_main" }, "fs_main")
            }
            .build(device)
        };
        // The expected visibility, whether there is a task shader, and its constants. Nothing is in
        // the depth buffer before the first visible triangle, so the depth test can't hide the
        // others.
        type Case<'a> = (bool, bool, &'a [(&'a str, f64)]);
        let cases: [Case<'_>; 10] = [
            (false, false, &[("vertices", 0.0), ("primitives", 0.0)]),
            (false, false, &[("primitives", 0.0)]),
            (false, false, &[("reversed", 1.0)]),
            (false, false, &[("culled", 1.0)]),
            (false, false, &[("x", 3.0)]),
            (false, true, &[("emitted", 0.0)]),
            (true, false, &[]),
            // Behind the previous triangle
            (false, false, &[("z", 0.7)]),
            (true, true, &[("z", 0.2)]),
            (true, false, &[("z", 0.1)]),
        ];
        let pipelines: Vec<_> = cases
            .iter()
            .map(|&(_, task, constants)| pipeline(task, constants))
            .collect();

        let queries = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: None,
            ty: wgpu::QueryType::Occlusion,
            count: cases.len() as u32,
        });
        let size = 8 * cases.len() as u64;
        let resolved = buffer(
            device,
            size,
            wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC,
        );
        let readback = buffer(
            device,
            size,
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        );
        let (_texture, view) = target(device, [16, 16], wgpu::TextureFormat::Rgba8Unorm, 1);
        let (_depth, depth_view) = target(device, [16, 16], depth_format, 1);

        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color_attachment(&view)],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: Some(&queries),
                ..Default::default()
            });
            for (i, pipeline) in pipelines.iter().enumerate() {
                pass.begin_occlusion_query(i as u32);
                pass.set_pipeline(pipeline);
                pass.draw_mesh_tasks(1, 1, 1);
                pass.end_occlusion_query();
            }
        }
        encoder.resolve_query_set(&queries, 0..cases.len() as u32, &resolved, 0);
        encoder.copy_buffer_to_buffer(&resolved, 0, &readback, 0, size);
        ctx.queue.submit([encoder.finish()]);

        let samples: Vec<u64> = read(&ctx, &readback).await;
        let visible: Vec<bool> = samples.iter().map(|&count| count != 0).collect();
        let expected: Vec<bool> = cases.iter().map(|case| case.0).collect();
        assert_eq!(visible, expected, "{samples:?}");
    });

fn sized(buffer: &wgpu::Buffer, size: u64) -> wgpu::BindingResource<'_> {
    wgpu::BindingResource::Buffer(wgpu::BufferBinding {
        buffer,
        offset: 0,
        size: wgpu::BufferSize::new(size),
    })
}

/// O33. The stages use different sets of bindings, since Metal passes buffer sizes to each of
/// them separately.
#[apply(gpu_test!)]
pub static MESH_BINDING_SIZES_AND_IMMEDIATES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(
        mesh_params()
            .features(wgpu::Features::IMMEDIATES)
            .limits(wgpu::Limits {
                max_immediate_size: 16,
                ..wgpu::Limits::default().using_recommended_minimum_mesh_shader_values()
            }),
    )
    .run_async(|ctx| async move {
        let device = &ctx.device;
        let module = shader(
            device,
            "
            struct B { head: vec4<u32>, tail: array<vec3<f32>> }
            @group(0) @binding(0) var<storage, read> a: array<u32>;
            @group(0) @binding(1) var<storage, read> b: B;
            @group(0) @binding(2) var<storage, read> c: array<vec2<u32>>;
            @group(0) @binding(3) var<storage, read_write> out: array<u32, 32>;
            var<immediate> values: vec4<u32>;
            var<task_payload> payload: u32;

            fn write(first: u32, x: u32, y: u32) {
                let at = first + 16 * values.x;
                out[at] = x;
                out[at + 1] = y;
                out[at + 2] = values.y;
                out[at + 3] = values.z;
                out[at + 4] = values.w;
            }
            @task @payload(payload) @workgroup_size(1)
            fn ts_main() {
                write(0, arrayLength(&a) + a[0], arrayLength(&b.tail) + b.head.x);
                emitMeshTasks(1, 1, 1);
            }
            struct V { @builtin(position) position: vec4<f32> }
            @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(1)
            fn ms_main() {
                setMeshOutputs(0, 0);
                write(8, arrayLength(&c) + c[0].x, arrayLength(&a) + a[0]);
            }
            @fragment
            fn fs_main() -> @location(0) vec4<f32> { return vec4(1.0); }",
        );
        let visibility = wgpu::ShaderStages::TASK | wgpu::ShaderStages::MESH;
        let entry = |binding, read_only| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                entry(0, true),
                entry(1, true),
                entry(2, true),
                entry(3, false),
            ],
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 16,
        });
        let pipeline = Pipeline {
            layout: Some(&pipeline_layout),
            task: Some("ts_main"),
            ..Pipeline::new(&module, "ms_main", "fs_main")
        }
        .build(device);
        // Larger than the bindings
        let input = |first: u32| {
            let mut contents = [0u32; 256];
            contents[0] = first;
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&contents),
                usage: wgpu::BufferUsages::STORAGE,
            })
        };
        let [a, b, c] = [input(100), input(200), input(300)];
        let out = buffer(
            device,
            4 * 32,
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        );
        let readback = buffer(
            device,
            4 * 32,
            wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        );
        let group = bind_group(
            device,
            &layout,
            &[
                (0, sized(&a, 4 * 7)),
                (1, sized(&b, 16 + 16 * 5)),
                (2, sized(&c, 8 * 11)),
                (3, out.as_entire_binding()),
            ],
        );
        let (_texture, view) = target(device, [4, 4], wgpu::TextureFormat::Rgba8Unorm, 1);

        let mut encoder = device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[color_attachment(&view)],
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &group, &[]);
            for draw in 0..2u32 {
                let values = [draw, 10 + draw, 20 + draw, 30 + draw];
                pass.set_immediates(0, bytemuck::cast_slice(&values));
                pass.draw_mesh_tasks(1, 1, 1);
            }
        }
        encoder.copy_buffer_to_buffer(&out, 0, &readback, 0, out.size());
        ctx.queue.submit([encoder.finish()]);

        let words: Vec<u32> = read(&ctx, &readback).await;
        for (draw, words) in (0..).zip(words.chunks(16)) {
            let immediates = [10 + draw, 20 + draw, 30 + draw];
            for (stage, lengths) in [(0, [107, 205]), (8, [311, 107])] {
                assert_eq!(words[stage..][..2], lengths, "draw {draw}, word {stage}");
                assert_eq!(
                    words[stage + 2..][..3],
                    immediates,
                    "draw {draw}, word {stage}"
                );
            }
        }
    });
