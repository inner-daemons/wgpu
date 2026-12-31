use std::num::NonZeroU32;

use wgpu::util::DeviceExt;
use wgpu_test::{
    apply, gpu_test, image::ReadbackBuffers, FailureCase, GpuTestConfiguration, GpuTestInitializer,
    TestParameters,
};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.push(MESH_SHADER_BINDING_ARRAYS);
}

/// The binding arrays are visible to nothing but the task or the mesh stage, so
/// their elements have to be made resident for those stages.
#[apply(gpu_test!)]
static MESH_SHADER_BINDING_ARRAYS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(
        TestParameters::default()
            .features(
                wgpu::Features::EXPERIMENTAL_MESH_SHADER
                    | wgpu::Features::TEXTURE_BINDING_ARRAY
                    | wgpu::Features::BUFFER_BINDING_ARRAY
                    | wgpu::Features::STORAGE_RESOURCE_BINDING_ARRAY,
            )
            .limits(wgpu::Limits {
                max_binding_array_elements_per_shader_stage: 2,
                ..wgpu::Limits::default().using_recommended_minimum_mesh_shader_values()
            })
            // Skip Mesa because LLVMPIPE has what is believed to be a driver bug
            .skip(FailureCase {
                vendor: Some(0x10005),
                ..Default::default()
            }),
    )
    .run_async(|ctx| async move {
        let device = &ctx.device;
        let buffers = [11u32, 22].map(|value| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::bytes_of(&value),
                usage: wgpu::BufferUsages::STORAGE,
            })
        });
        let views = [33u32, 44].map(|value| {
            device
                .create_texture_with_data(
                    &ctx.queue,
                    &wgpu::TextureDescriptor {
                        label: None,
                        size: wgpu::Extent3d::default(),
                        mip_level_count: 1,
                        sample_count: 1,
                        dimension: wgpu::TextureDimension::D2,
                        format: wgpu::TextureFormat::R32Uint,
                        usage: wgpu::TextureUsages::TEXTURE_BINDING,
                        view_formats: &[],
                        texture_binding_view_dimension: None,
                    },
                    Default::default(),
                    bytemuck::bytes_of(&value),
                )
                .create_view(&Default::default())
        });

        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::TASK,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: NonZeroU32::new(2),
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::MESH,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Uint,
                        view_dimension: wgpu::TextureViewDimension::D2,
                        multisampled: false,
                    },
                    count: NonZeroU32::new(2),
                },
            ],
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &layout,
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::BufferArray(&[
                        buffers[0].as_entire_buffer_binding(),
                        buffers[1].as_entire_buffer_binding(),
                    ]),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::TextureViewArray(&[&views[0], &views[1]]),
                },
            ],
        });

        let source = "enable wgpu_mesh_shader;
            enable wgpu_binding_array;

            struct Value { value: u32 }
            @group(0) @binding(0) var<storage> buffers: binding_array<Value, 2>;
            @group(0) @binding(1) var textures: binding_array<texture_2d<u32>, 2>;

            struct Vertex { @builtin(position) position: vec4<f32> }
            struct Primitive {
                @builtin(triangle_indices) indices: vec3<u32>,
                @per_primitive @location(0) @interpolate(flat) color: vec4<u32>,
            }
            struct MeshOutput {
                @builtin(vertices) vertices: array<Vertex, 3>,
                @builtin(primitives) primitives: array<Primitive, 1>,
                @builtin(vertex_count) vertex_count: u32,
                @builtin(primitive_count) primitive_count: u32,
            }
            var<workgroup> mesh_output: MeshOutput;

            struct Payload { values: vec2<u32> }
            var<task_payload> payload: Payload;

            @task @payload(payload) @workgroup_size(1)
            fn ts_main() -> @builtin(mesh_task_size) vec3<u32> {
                payload.values = vec2(buffers[0].value, buffers[1].value);
                return vec3(1, 1, 1);
            }

            @mesh(mesh_output) @payload(payload) @workgroup_size(1)
            fn ms_main() {
                mesh_output.vertex_count = 3;
                mesh_output.primitive_count = 1;
                mesh_output.vertices[0].position = vec4(-1., -1., 0., 1.);
                mesh_output.vertices[1].position = vec4(3., -1., 0., 1.);
                mesh_output.vertices[2].position = vec4(-1., 3., 0., 1.);
                mesh_output.primitives[0].indices = vec3(0, 1, 2);
                mesh_output.primitives[0].color = vec4(
                    payload.values,
                    textureLoad(textures[0], vec2(0), 0).x,
                    textureLoad(textures[1], vec2(0), 0).x,
                );
            }

            @fragment
            fn fs_main(
                @per_primitive @location(0) @interpolate(flat) color: vec4<u32>,
            ) -> @location(0) vec4<u32> {
                return color;
            }";

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
            label: None,
            layout: Some(&pipeline_layout),
            task: Some(wgpu::TaskState {
                module: &shader,
                entry_point: Some("ts_main"),
                compilation_options: Default::default(),
            }),
            mesh: wgpu::MeshState {
                module: &shader,
                entry_point: Some("ms_main"),
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                targets: &[Some(wgpu::TextureFormat::Rgba8Uint.into())],
                compilation_options: Default::default(),
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });

        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d::default(),
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Uint,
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
            pass.set_bind_group(0, &bind_group, &[]);
            pass.draw_mesh_tasks(1, 1, 1);
        }
        readback.copy_from(device, &mut encoder, &texture);
        ctx.queue.submit([encoder.finish()]);

        readback
            .assert_buffer_contents(&ctx, &[11, 22, 33, 44])
            .await;
    });
