//! O29 and X08 of `docs/mesh-shader-rework-tests.md`, which compare with vertex pipelines

use wgpu::util::DeviceExt;
use wgpu_test::{
    apply, gpu_test, image::ReadbackBuffers, GpuTestConfiguration, GpuTestInitializer,
    TestingContext,
};

use super::{
    harness::mesh_params,
    passes::{color_attachment, shader, target, Pipeline},
};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([MESH_MSAA, MESH_SAME_IMAGE_AS_VERTICES]);
}

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// Runs `draw` in its own pass, and returns the pixels of the single-sampled result.
async fn draw_image(
    ctx: &TestingContext,
    size: u32,
    samples: u32,
    draw: impl FnOnce(&mut wgpu::RenderPass<'_>),
) -> Vec<[u8; 4]> {
    let device = &ctx.device;
    let (texture, view) = target(device, [size; 2], FORMAT, 1);
    let multisampled = (samples > 1).then(|| target(device, [size; 2], FORMAT, samples));
    let mut attachment = color_attachment(&view).unwrap();
    if let Some((_, multisampled)) = &multisampled {
        attachment.view = multisampled;
        attachment.resolve_target = Some(&view);
    }
    let readback = ReadbackBuffers::new(device, &texture);
    let mut encoder = device.create_command_encoder(&Default::default());
    if samples > 1 {
        // D3D12 reports an uninitialized resolve target: https://github.com/gfx-rs/wgpu/issues/11225
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[color_attachment(&view)],
            ..Default::default()
        });
    }
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(attachment)],
            ..Default::default()
        });
        draw(&mut pass);
    }
    readback.copy_from(device, &mut encoder, &texture);
    ctx.queue.submit([encoder.finish()]);
    let pixels = readback.retrieve(ctx, wgpu::TextureAspect::All).await;
    bytemuck::pod_collect_to_vec(pixels.all())
}

fn vertex_pipeline(
    device: &wgpu::Device,
    module: &wgpu::ShaderModule,
    fragment: &str,
    samples: u32,
) -> wgpu::RenderPipeline {
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: wgpu::VertexState {
            module,
            entry_point: Some("vs_main"),
            compilation_options: Default::default(),
            buffers: &[],
        },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some(fragment),
            targets: &[Some(FORMAT.into())],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: wgpu::MultisampleState {
            count: samples,
            ..Default::default()
        },
        multiview_mask: None,
        cache: None,
    })
}

#[track_caller]
fn assert_close(mesh: &[[u8; 4]], vertex: &[[u8; 4]], tolerance: u8, allowed: usize) {
    assert_eq!(mesh.len(), vertex.len());
    let different: Vec<_> = mesh
        .iter()
        .zip(vertex)
        .enumerate()
        .filter(|(_, (mesh, vertex))| (0..4).any(|c| mesh[c].abs_diff(vertex[c]) > tolerance))
        .collect();
    assert!(
        different.len() <= allowed,
        "{} pixels differ, the first are {:?}",
        different.len(),
        &different[..different.len().min(5)],
    );
}

/// O29. Each of 16 stripes covers the left half of the pixels of a column.
#[apply(gpu_test!)]
pub static MESH_MSAA: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().downlevel_flags(
        wgpu::DownlevelFlags::FRAGMENT_WRITABLE_STORAGE
            | wgpu::DownlevelFlags::MULTISAMPLED_SHADING,
    ))
    .run_async(|ctx| async move {
        let device = &ctx.device;
        let module = shader(
            device,
            "
            struct V { @builtin(position) position: vec4<f32> }
            fn corner(column: u32, i: u32) -> V {
                let x = (f32(column) + 0.5 * f32(i & 1)) / 8.0 - 1.0;
                return V(vec4(x, f32(i >> 1) * 2.0 - 1.0, 0.5, 1.0));
            }
            fn indices(triangle: u32) -> vec3<u32> {
                let first = 4 * (triangle / 2);
                return first + select(vec3(0u, 1u, 2u), vec3(2u, 1u, 3u), (triangle & 1) == 1);
            }
            @mesh(triangles) @vertices(64, V) @primitives(32) @workgroup_size(64)
            fn ms_main(@builtin(local_invocation_index) i: u32) {
                setMeshOutputs(64, 32);
                setVertex(i, corner(i / 4, i % 4));
                if i < 32 { setPrimitiveIndices(i, indices(i)); }
            }
            @vertex
            fn vs_main(@builtin(vertex_index) i: u32) -> V {
                let index = indices(i / 3)[i % 3];
                return corner(index / 4, index % 4);
            }
            @fragment
            fn fs_white() -> @location(0) vec4<f32> { return vec4(1.0); }
            // Shows which samples are covered.
            @fragment
            fn fs_sample(@builtin(sample_index) s: u32) -> @location(0) vec4<f32> {
                return vec4(f32(s == 0), f32(s == 1), f32(s == 2), 1.0);
            }",
        );
        for fragment in ["fs_white", "fs_sample"] {
            let mesh = Pipeline {
                samples: 4,
                ..Pipeline::new(&module, "ms_main", fragment)
            }
            .build(device);
            let vertex = vertex_pipeline(device, &module, fragment, 4);
            let mesh = draw_image(&ctx, 16, 4, |pass| {
                pass.set_pipeline(&mesh);
                pass.draw_mesh_tasks(1, 1, 1);
            })
            .await;
            let vertex = draw_image(&ctx, 16, 4, |pass| {
                pass.set_pipeline(&vertex);
                pass.draw(0..96, 0..1);
            })
            .await;
            assert_close(&mesh, &vertex, 1, 0);
            // With the standard sample positions, half of the samples.
            for pixel in &mesh {
                assert!(pixel[3].abs_diff(128) <= 1, "{fragment}: {pixel:?}");
            }
        }
    });

/// Quads per side of the grid, and of a meshlet
const QUADS: u32 = 70;
const MESHLET: u32 = 7;

/// X08. 9800 triangles
#[apply(gpu_test!)]
pub static MESH_SAME_IMAGE_AS_VERTICES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().downlevel_flags(
        wgpu::DownlevelFlags::FRAGMENT_WRITABLE_STORAGE | wgpu::DownlevelFlags::VERTEX_STORAGE,
    ))
    .run_async(|ctx| async move {
        // Every triangle covers at least 7 pixels.
        const SIZE: u32 = 768;
        const SIDE: u32 = QUADS / MESHLET;
        let device = &ctx.device;
        // A turned grid with uneven spacing. Both pipelines read the same bits.
        let positions: Vec<[f32; 4]> = (0..(QUADS + 1) * (QUADS + 1))
            .map(|i| {
                let jitter = |seed: u32| (i.wrapping_mul(seed) % 101) as f32 / 101.0 - 0.5;
                let x = (i % (QUADS + 1)) as f32 + 0.6 * jitter(37);
                let y = (i / (QUADS + 1)) as f32 + 0.6 * jitter(59);
                let [x, y] = [x, y].map(|v| v / QUADS as f32 * 1.5 - 0.75);
                let (sin, cos) = 0.3f32.sin_cos();
                [x * cos - y * sin, x * sin + y * cos, 0.5, 1.0]
            })
            .collect();
        // In the order in which the meshlets draw them
        let corner = |x: u32, y: u32| y * (QUADS + 1) + x;
        let mut indices = Vec::new();
        for meshlet in 0..SIDE * SIDE {
            for quad in 0..MESHLET * MESHLET {
                let x = meshlet % SIDE * MESHLET + quad % MESHLET;
                let y = meshlet / SIDE * MESHLET + quad / MESHLET;
                indices.extend([corner(x, y), corner(x + 1, y), corner(x, y + 1)]);
                indices.extend([corner(x, y + 1), corner(x + 1, y), corner(x + 1, y + 1)]);
            }
        }
        let module = shader(
            device,
            "
            @group(0) @binding(0) var<storage, read> positions: array<vec4<f32>>;
            struct V {
                @builtin(position) position: vec4<f32>,
                @location(0) color: vec3<f32>,
            }
            fn vertex(i: u32) -> V {
                let color = vec3<u32>(i * 37, i * 91, i * 151) % 256;
                return V(positions[i], vec3<f32>(color) / 255.0);
            }
            @mesh(triangles) @vertices(64, V) @primitives(98) @workgroup_size(64)
            fn ms_main(
                @builtin(workgroup_id) id: vec3<u32>,
                @builtin(local_invocation_index) lid: u32,
            ) {
                setMeshOutputs(64, 98);
                let first = 7 * id.xy;
                let at = first + vec2(lid % 8, lid / 8);
                setVertex(lid, vertex(at.y * 71 + at.x));
                for (var i = lid; i < 98; i += 64) {
                    let quad = i / 2;
                    let a = quad / 7 * 8 + quad % 7;
                    setPrimitiveIndices(i,
                        select(vec3(a, a + 1, a + 8), vec3(a + 8, a + 1, a + 9), i % 2 == 1));
                }
            }
            @vertex
            fn vs_main(@builtin(vertex_index) i: u32) -> V { return vertex(i); }
            @fragment
            fn fs_main(v: V) -> @location(0) vec4<f32> { return vec4(v.color, 1.0); }",
        );
        let positions = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&positions),
            usage: wgpu::BufferUsages::STORAGE,
        });
        let index_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: None,
            contents: bytemuck::cast_slice(&indices),
            usage: wgpu::BufferUsages::INDEX,
        });
        let bind = |pipeline: &wgpu::RenderPipeline| {
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(0),
                entries: &[wgpu::BindGroupEntry {
                    binding: 0,
                    resource: positions.as_entire_binding(),
                }],
            })
        };
        let mesh = Pipeline::new(&module, "ms_main", "fs_main").build(device);
        let vertex = vertex_pipeline(device, &module, "fs_main", 1);
        let [mesh_group, vertex_group] = [bind(&mesh), bind(&vertex)];
        let mesh = draw_image(&ctx, SIZE, 1, |pass| {
            pass.set_pipeline(&mesh);
            pass.set_bind_group(0, &mesh_group, &[]);
            pass.draw_mesh_tasks(SIDE, SIDE, 1);
        })
        .await;
        let vertex = draw_image(&ctx, SIZE, 1, |pass| {
            pass.set_pipeline(&vertex);
            pass.set_bind_group(0, &vertex_group, &[]);
            pass.set_index_buffer(index_buffer.slice(..), wgpu::IndexFormat::Uint32);
            pass.draw_indexed(0..indices.len() as u32, 0, 0..1);
        })
        .await;
        // The grid covers 9/16 of the target.
        let covered = vertex.iter().filter(|pixel| pixel[3] == 255).count();
        assert!(covered > vertex.len() / 2, "{covered}");
        // A few pixels may be on an edge that the pipelines round differently.
        assert_close(&mesh, &vertex, 2, 4);
    });
