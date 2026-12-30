//! V19 and V23 of `docs/mesh-shader-rework-tests.md`

use std::num::NonZeroU32;

use wgpu_test::{
    apply, gpu_test, GpuTestConfiguration, GpuTestInitializer, TestParameters, TestingContext,
};

use super::harness::{create_shader, mesh_params, render, Draw, Geometry, Program, UNWRITTEN};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_LARGEST_MULTIVIEW,
        MESH_LARGEST_MULTIVIEW_EARLY_TESTS,
        MESH_LARGEST_MULTIVIEW_COLOR,
        MESH_TWO_VIEWS,
        MESH_THREE_VIEWS,
        MESH_EIGHT_VIEWS,
    ]);
}

fn multiview_params(views: u32) -> TestParameters {
    let features = wgpu::Features::MULTIVIEW | wgpu::Features::EXPERIMENTAL_MESH_SHADER_MULTIVIEW;
    mesh_params().features(features).limits(wgpu::Limits {
        max_multiview_view_count: views,
        max_mesh_multiview_view_count: views,
        ..wgpu::Limits::default().using_recommended_minimum_mesh_shader_values()
    })
}

/// V23. Every view has its triangles in its own row, and its own color.
async fn check_views(ctx: &TestingContext, views: u32) {
    let source = "
        struct V { @builtin(position) position: vec4<f32> }
        var<task_payload> payload: vec4<u32>;

        fn output(i: u32, row: u32) {
            for (var corner = 0u; corner < 3; corner++) {
                setVertex(3 * i + corner, V(pixel_corner(16 * row + i, corner)));
            }
            setPrimitiveIndices(i, vec3(3 * i, 3 * i + 1, 3 * i + 2));
        }
        @mesh(triangles) @vertices(48, V) @primitives(16) @workgroup_size(16)
        fn ms_main(@builtin(local_invocation_index) i: u32, @builtin(view_index) view: u32) {
            setMeshOutputs(48, 16);
            output(i, view + params.x);
        }
        @task @payload(payload) @workgroup_size(4)
        fn ts_main(@builtin(local_invocation_index) i: u32) {
            payload[i] = params.x + i;
            emitMeshTasks(1, 1, 1);
        }
        @mesh(triangles) @vertices(48, V) @primitives(16) @payload(payload) @workgroup_size(16)
        fn ms_task(@builtin(local_invocation_index) i: u32, @builtin(view_index) view: u32) {
            setMeshOutputs(48, 16);
            output(i, view + payload[i % 4] - i % 4);
        }
        @fragment
        fn fs_main(@builtin(view_index) view: u32) -> @location(0) vec4<u32> {
            return vec4(100 + view + params.x, 0, 0, 1);
        }";
    for has_task in [false, true] {
        let geometry = Geometry::Mesh {
            task: has_task.then_some("ts_main"),
            mesh: if has_task { "ms_task" } else { "ms_main" },
            grid: [1; 3],
        };
        let draw = |layer| Draw {
            params: [layer, 0, 0, 0],
            ..Draw::new(geometry, "fs_main")
        };
        let program = |views| Program {
            source,
            views,
            ..Default::default()
        };
        let all = render(ctx, &program(views), &[draw(0)]).await;
        for layer in 0..views {
            println!("layer {layer} of {views}, with a task shader: {has_task}");
            let expected = |_, y| match y {
                _ if y == layer => [100 + layer, 0, 0, 1],
                _ => [0; 4],
            };
            let single = render(ctx, &program(1), &[draw(layer)]).await;
            single.assert_pixels(expected);
            all.assert_layer(layer, expected);
        }
    }
}

#[apply(gpu_test!)]
pub static MESH_TWO_VIEWS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(2))
    .run_async(|ctx| async move { check_views(&ctx, 2).await });

#[apply(gpu_test!)]
pub static MESH_THREE_VIEWS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(3))
    .run_async(|ctx| async move { check_views(&ctx, 3).await });

#[apply(gpu_test!)]
pub static MESH_EIGHT_VIEWS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(8))
    .run_async(|ctx| async move { check_views(&ctx, 8).await });

/// V19. `attributes` are those of the fragment shader.
async fn check_largest(ctx: &TestingContext, attributes: &str) {
    let source = format!(
        "
        struct V {{
            @builtin(position) position: vec4<f32>,
            @location(0) @interpolate(flat, first) data: vec4<u32>,
        }}
        struct P {{ @location(1) @interpolate(per_primitive) data: vec4<u32> }}

        fn value(i: u32, view: u32) -> vec4<u32> {{
            return vec4(i, i * 3 + view, ~i, i ^ (view * 1000));
        }}
        @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
        fn ms_main(
            @builtin(local_invocation_index) lid: u32,
            @builtin(view_index) view: u32,
        ) {{
            setMeshOutputs(256, 256);
            for (var i = lid; i < 256; i += 128) {{
                setVertex(i, V(ring(i, 256), value(i, view)));
                setPrimitiveIndices(i, vec3(
                    i, ring_corner(i, 1, 256), ring_corner(i, 2, 256)));
                setPrimitive(i, P(value(i, view + 2)));
            }}
        }}
        @fragment {attributes}
        fn fs_main(v: V, p: P, @builtin(view_index) view: u32) -> @location(0) vec4<u32> {{
            let i = p.data.x;
            if any(v.data != value(i, view)) || any(p.data != value(i, view + 2)) {{
                atomicStore(&records[i][3], 1);
            }}
            atomicStore(&records[i][1 + view], 1);
            atomicAdd(&records[i][0], 1);
            return vec4(1);
        }}"
    );
    let program = Program {
        source: &source,
        views: 2,
        ..Default::default()
    };
    // A bug in Apple's driver, so wgpu rejects the pipeline. See section 1.16 of
    // `docs/mesh-shader-rework-plan.md`.
    if ctx.adapter_info.backend == wgpu::Backend::Metal && !attributes.contains("force") {
        let module = &create_shader(&ctx.device, &program);
        let scope = ctx.device.push_error_scope(wgpu::ErrorFilter::Internal);
        let _ = ctx
            .device
            .create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
                label: None,
                layout: None,
                task: None,
                mesh: wgpu::MeshState {
                    module,
                    entry_point: Some("ms_main"),
                    compilation_options: Default::default(),
                },
                fragment: Some(wgpu::FragmentState {
                    module,
                    entry_point: Some("fs_main"),
                    targets: &[Some(program.format.into())],
                    compilation_options: Default::default(),
                }),
                primitive: Default::default(),
                depth_stencil: None,
                multisample: Default::default(),
                multiview_mask: NonZeroU32::new(0b11),
                cache: None,
            });
        let error = pollster::block_on(scope.pop()).unwrap().to_string();
        assert!(error.contains("early_depth_test(force)"), "{error}");
        return;
    }
    let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
    let output = render(ctx, &program, &[draw]).await;
    for i in 0..256 {
        output.assert_record(i, &[1, 1, UNWRITTEN]);
    }
}

#[apply(gpu_test!)]
pub static MESH_LARGEST_MULTIVIEW: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(2))
    .run_async(|ctx| async move { check_largest(&ctx, "").await });

#[apply(gpu_test!)]
pub static MESH_LARGEST_MULTIVIEW_EARLY_TESTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(2).features(wgpu::Features::SHADER_EARLY_DEPTH_TEST))
    .run_async(|ctx| async move { check_largest(&ctx, "@early_depth_test(force)").await });

/// V19 with fragment shaders that only write a color. They don't read `view_index`, because
/// Metal's compiler can crash if they also read per-primitive data.
#[apply(gpu_test!)]
pub static MESH_LARGEST_MULTIVIEW_COLOR: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(2).features(wgpu::Features::PRIMITIVE_INDEX))
    .run_async(|ctx| async move {
        let program = Program {
            enables: "enable primitive_index;",
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) data: vec4<u32>,
                }
                struct P { @location(1) @interpolate(per_primitive) data: vec4<u32> }
                struct P2 {
                    @builtin(primitive_index) index: u32,
                    @location(1) @interpolate(per_primitive) data: vec4<u32>,
                }

                fn value(i: u32, view: u32) -> vec4<u32> {
                    return vec4(i, i * 3 + view, i + 7, i ^ (view * 1000));
                }
                fn vertex(i: u32, view: u32) {
                    setVertex(i, V(pixel_corner(i / 3, i % 3), value(i / 3, view)));
                }
                // The last primitive of each pixel stays visible.
                fn corners(i: u32) -> vec3<u32> { return i % 85 * 3 + vec3(0, 1, 2); }

                @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
                fn ms_main(
                    @builtin(local_invocation_index) lid: u32,
                    @builtin(view_index) view: u32,
                ) {
                    setMeshOutputs(256, 256);
                    for (var i = lid; i < 256; i += 128) {
                        vertex(i, view);
                        setPrimitiveIndices(i, corners(i));
                        setPrimitive(i, P(value(i, view + 2)));
                    }
                }
                // The most primitives with 3 locations, of which wgpu counts one more.
                @mesh(triangles) @vertices(256, V) @primitives(160, P2) @workgroup_size(128)
                fn ms_index(
                    @builtin(local_invocation_index) lid: u32,
                    @builtin(view_index) view: u32,
                ) {
                    setMeshOutputs(256, 160);
                    for (var i = lid; i < 256; i += 128) {
                        vertex(i, view);
                        if i < 160 {
                            setPrimitiveIndices(i, corners(i));
                            setPrimitive(i, P2(1000 + i, value(i, view + 2)));
                        }
                    }
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> { return p.data; }
                @fragment
                fn fs_index(
                    v: V, p: P, @builtin(primitive_index) index: u32,
                ) -> @location(0) vec4<u32> {
                    return vec4(index, v.data.y, p.data.yw);
                }",
            views: 2,
            ..Default::default()
        };
        let value = |i: u32, view: u32| [i, i * 3 + view, i + 7, i ^ (view * 1000)];
        for with_index in [false, true] {
            let (mesh, fragment, primitives) = match with_index {
                false => ("ms_main", "fs_main", 256),
                true => ("ms_index", "fs_index", 160),
            };
            let draw = Draw::new(Geometry::mesh(mesh), fragment);
            let output = render(&ctx, &program, &[draw]).await;
            for view in 0..2 {
                println!("{fragment}, view {view}");
                output.assert_layer(view, |x, y| {
                    let pixel = 16 * y + x;
                    if pixel >= 85 {
                        return [0; 4];
                    }
                    let primitive = pixel + (primitives - 1 - pixel) / 85 * 85;
                    let data = value(primitive, view + 2);
                    match with_index {
                        false => data,
                        true => [1000 + primitive, value(pixel, view)[1], data[1], data[3]],
                    }
                });
            }
        }
    });
