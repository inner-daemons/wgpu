//! Group R of `docs/mesh-shader-rework-tests.md`

use core::num::NonZeroU32;

use wgpu::util::DeviceExt;
use wgpu_test::{apply, gpu_test, GpuTestConfiguration, GpuTestInitializer};

use super::harness::{mesh_params, render, Draw, Geometry, Program};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_INDEX_BEFORE_BARRIER,
        MESH_DRAW_NUM_WORKGROUPS,
        MESH_BINDING_ARRAYS,
        MESH_CONSTANT_ZERO_COUNTS,
        MESH_UNUSED_PRIMITIVE_OUTPUTS,
    ]);
}

/// R01. Mesa 25.2's lavapipe drew nothing for such a shader.
#[apply(gpu_test!)]
pub static MESH_INDEX_BEFORE_BARRIER: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: include_str!("index_before_barrier.wgsl"),
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        output.assert_pixels(|_, _| [1, 2, 3, 4]);
    });

/// D3D12 has no input for `num_workgroups`, so it comes from three root constants.
#[apply(gpu_test!)]
pub static MESH_DRAW_NUM_WORKGROUPS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P { @location(0) @interpolate(per_primitive) grid: vec3<u32> }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(3)
                fn ms_main(
                    @builtin(local_invocation_index) i: u32,
                    @builtin(num_workgroups) grid: vec3<u32>,
                ) {
                    setMeshOutputs(3, 1);
                    setVertex(i, V(fullscreen(i)));
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                    setPrimitive(0, P(grid));
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    return vec4(p.grid, 1);
                }",
            ..Default::default()
        };
        let geometry = |grid| Geometry::Mesh {
            task: None,
            mesh: "ms_main",
            grid,
        };
        for grid in [[1, 2, 3], [3, 1, 2]] {
            let output = render(&ctx, &program, &[Draw::new(geometry(grid), "fs_main")]).await;
            output.assert_pixels(|_, _| [grid[0], grid[1], grid[2], 1]);
        }
    });

/// Metal needs to know which stages use the resources of a binding array.
#[apply(gpu_test!)]
pub static MESH_BINDING_ARRAYS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(
        mesh_params()
            .features(
                wgpu::Features::TEXTURE_BINDING_ARRAY
                    | wgpu::Features::BUFFER_BINDING_ARRAY
                    | wgpu::Features::STORAGE_RESOURCE_BINDING_ARRAY,
            )
            .limits(wgpu::Limits {
                max_binding_array_elements_per_shader_stage: 4,
                ..wgpu::Limits::default().using_recommended_minimum_mesh_shader_values()
            }),
    )
    .run_async(|ctx| async move {
        let device = &ctx.device;
        let views = [11u32, 22].map(|value| {
            let texture = device.create_texture_with_data(
                &ctx.queue,
                &wgpu::TextureDescriptor {
                    label: None,
                    size: wgpu::Extent3d::default(),
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: wgpu::TextureDimension::D2,
                    format: wgpu::TextureFormat::R32Uint,
                    usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                    view_formats: &[],
                    texture_binding_view_dimension: None,
                },
                Default::default(),
                bytemuck::bytes_of(&value),
            );
            texture.create_view(&Default::default())
        });
        let buffers = [vec![0u32, 33], vec![0, 44, 0, 0]].map(|words| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&words),
                usage: wgpu::BufferUsages::STORAGE,
            })
        });
        let types = [
            wgpu::BindingType::Texture {
                sample_type: wgpu::TextureSampleType::Uint,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Storage { read_only: true },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
        ];
        let mesh_stages = wgpu::ShaderStages::TASK | wgpu::ShaderStages::MESH;
        for visibility in [
            mesh_stages | wgpu::ShaderStages::VERTEX_FRAGMENT,
            mesh_stages,
        ] {
            let entries = [0, 1].map(|binding| wgpu::BindGroupLayoutEntry {
                binding,
                visibility,
                ty: types[binding as usize],
                count: NonZeroU32::new(2),
            });
            let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                label: None,
                entries: &entries,
            });
            let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &layout,
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureViewArray(&[&views[0], &views[1]]),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::BufferArray(&[
                            buffers[0].as_entire_buffer_binding(),
                            buffers[1].as_entire_buffer_binding(),
                        ]),
                    },
                ],
            });
            let program = Program {
                enables: "enable wgpu_binding_array;",
                source: "
                    struct Words { words: array<u32> }
                    @group(1) @binding(0) var textures: binding_array<texture_2d<u32>, 2>;
                    @group(1) @binding(1) var<storage, read> buffers: binding_array<Words, 2>;

                    struct V { @builtin(position) position: vec4<f32> }
                    struct P { @location(0) @interpolate(per_primitive) color: vec4<u32> }
                    var<task_payload> payload: vec4<u32>;

                    @task @payload(payload) @workgroup_size(1)
                    fn ts_main() {
                        payload = vec4(
                            textureLoad(textures[params.x], vec2(0), 0).x,
                            buffers[params.x].words[1],
                            arrayLength(&buffers[params.x].words),
                            1);
                        emitMeshTasks(1, 1, 1);
                    }
                    @mesh(triangles) @vertices(6, V) @primitives(2, P) @payload(payload)
                    @workgroup_size(1)
                    fn ms_main() {
                        setMeshOutputs(6, 2);
                        for (var i = 0u; i < 6; i++) {
                            setVertex(i, V(pixel_corner(i / 3, i % 3)));
                        }
                        setPrimitiveIndices(0, vec3(0, 1, 2));
                        setPrimitiveIndices(1, vec3(3, 4, 5));
                        setPrimitive(0, P(payload));
                        setPrimitive(1, P(vec4(
                            textureLoad(textures[params.y], vec2(0), 0).x,
                            buffers[params.y].words[1],
                            arrayLength(&buffers[params.y].words),
                            2)));
                    }
                    @fragment
                    fn fs_main(p: P) -> @location(0) vec4<u32> { return p.color; }",
                resources: Some((&layout, &bind_group)),
                ..Default::default()
            };
            let geometry = Geometry::Mesh {
                task: Some("ts_main"),
                mesh: "ms_main",
                grid: [1; 3],
            };
            let values = [[11, 33, 2], [22, 44, 4]];
            for index in [0, 1] {
                println!("{visibility:?}, element {index}");
                let draw = Draw {
                    params: [index, 1 - index, 0, 0],
                    ..Draw::new(geometry, "fs_main")
                };
                let output = render(&ctx, &program, &[draw]).await;
                output.assert_pixels(|x, y| {
                    let [a, b, c] = values[((x + index) % 2) as usize];
                    match [x, y] {
                        [0 | 1, 0] => [a, b, c, x + 1],
                        _ => [0; 4],
                    }
                });
            }
        }
    });

/// Without a workaround, lavapipe writes out of bounds if it can tell that no outputs are ever
/// written, and then crashes or hangs.
#[apply(gpu_test!)]
pub static MESH_CONSTANT_ZERO_COUNTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        const ONE: &str = "@location(0) @interpolate(per_primitive) a: vec4<u32>";
        const THREE: &str = "
            @location(0) @interpolate(per_primitive) a: vec4<u32>,
            @location(1) @interpolate(per_primitive) b: f32,
            @location(2) @interpolate(per_primitive) c: vec2<i32>";
        const CULL: &str = "@builtin(cull_primitive) cull: bool";
        let triangles = (
            "triangles",
            "vec3(0)",
            wgpu::PrimitiveTopology::TriangleList,
        );
        let lines = ("lines", "vec2(0)", wgpu::PrimitiveTopology::LineList);
        let cases = [
            ("0, 0", ONE, triangles),
            ("0, 0", THREE, triangles),
            ("0, 0", CULL, triangles),
            ("0, 0", ONE, lines),
            ("3, 0", ONE, triangles),
            ("0, 1", ONE, triangles),
            ("zero, zero", ONE, triangles),
            // Only the driver evaluates these.
            ("params.x & 0, params.x & 0", ONE, triangles),
            ("local, local", ONE, triangles),
        ];
        for (counts, members, (topology, indices, primitive_topology)) in cases {
            println!("{counts}, {topology}, {members}");
            // D3D12 rejects the pipeline if an input that is read is never written.
            let (input, color) = match members.contains("@location(0)") {
                true => (ONE, "a + 1"),
                false => ("", "vec4(1)"),
            };
            let source = format!(
                "
                override zero: u32 = 0;
                struct V {{ @builtin(position) position: vec4<f32> }}
                struct P {{ {members} }}
                @mesh({topology}) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {{
                    var local = 0u;
                    setMeshOutputs({counts});
                    setVertex(lid, V(fullscreen(lid)));
                    setPrimitiveIndices(lid, {indices});
                    setPrimitive(lid, P());
                    atomicAdd(&records[0][0], 1);
                }}
                @fragment
                fn fs_main({input}) -> @location(0) vec4<u32> {{ return {color}; }}"
            );
            let program = Program {
                source: &source,
                topology: primitive_topology,
                ..Default::default()
            };
            let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
            let output = render(&ctx, &program, &[draw]).await;
            assert_eq!(output.records[0][0], 1);
            output.assert_pixels(|_, _| [0; 4]);
        }
    });

/// Like [`MESH_CONSTANT_ZERO_COUNTS`], but with a triangle, and without zeroing.
#[apply(gpu_test!)]
pub static MESH_UNUSED_PRIMITIVE_OUTPUTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let mut checks = wgpu::ShaderRuntimeChecks::checked();
        checks.mesh_shader_output_zero_init = false;
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P {
                    @location(0) @interpolate(per_primitive) a: vec4<f32>,
                    @location(1) @interpolate(per_primitive) b: vec4<f32>,
                    @location(2) @interpolate(per_primitive) c: vec4<f32>,
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(3, 1);
                    for (var i = 0u; i < 3; i++) { setVertex(i, V(fullscreen(i))); }
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                    if lid < 0 { setPrimitive(0, P()); }
                }
                @fragment
                fn fs_main() -> @location(0) vec4<u32> { return vec4(1); }",
            checks,
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        output.assert_pixels(|_, _| [1; 4]);
    });
