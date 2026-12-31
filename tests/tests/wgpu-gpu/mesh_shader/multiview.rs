//! V15, V17 to V19 and V23 of `docs/mesh-shader-rework-tests.md`

use std::num::NonZeroU32;

use wgpu_test::{
    apply, gpu_test, GpuTestConfiguration, GpuTestInitializer, TestParameters, TestingContext,
};

use super::harness::{
    create_shader, mesh_params, render, uniforms, Draw, Geometry, Program, UNWRITTEN,
};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_LARGEST_MULTIVIEW,
        MESH_LARGEST_MULTIVIEW_EARLY_TESTS,
        MESH_LARGEST_MULTIVIEW_COLOR,
        MESH_MOST_LOCATIONS_TWO_VIEWS,
        MESH_TWO_VIEWS,
        MESH_THREE_VIEWS,
        MESH_EIGHT_VIEWS,
        MESH_VIEW_MATRICES,
        MESH_SETTERS_PER_VIEW,
        MESH_MULTIVIEW_RUNS,
        MESH_MULTIVIEW_UNREAD_PRIMITIVE_DATA,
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

/// V19, the second part: 64/64 with 15 locations, all of which count once for each view.
#[apply(gpu_test!)]
pub static MESH_MOST_LOCATIONS_TWO_VIEWS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(2).limits(wgpu::Limits {
        max_multiview_view_count: 2,
        max_mesh_multiview_view_count: 2,
        max_mesh_output_locations: 30,
        ..wgpu::Limits::default().using_recommended_minimum_mesh_shader_values()
    }))
    .run_async(|ctx| async move {
        let locations = 0..14;
        let members: String = locations
            .clone()
            .map(|l| format!("@location({l}) @interpolate(flat, first) a{l}: vec4<u32>,\n"))
            .collect();
        let stores: String = locations
            .clone()
            .map(|l| format!("v.a{l} = value(i, {l}, view);\n"))
            .collect();
        // Single components, because of the WARP crash that `MESH_MOST_LOCATIONS` found.
        let checks: String = locations
            .flat_map(|l| ["x", "y", "z", "w"].map(|c| (l, c)))
            .map(|(l, c)| format!("wrong |= u32(v.a{l}.{c} != value(i, {l}, view).{c});\n"))
            .collect();
        let source = format!(
            "
            struct V {{ @builtin(position) position: vec4<f32>, {members} }}
            fn value(i: u32, location: u32, view: u32) -> vec4<u32> {{
                return vec4(i, location, view, i * 100 + location * 2 + view);
            }}
            @mesh(triangles) @vertices(64, V) @primitives(64) @workgroup_size(64)
            fn ms_main(
                @builtin(local_invocation_index) i: u32,
                @builtin(view_index) view: u32,
            ) {{
                setMeshOutputs(64, 64);
                var v: V;
                v.position = ring(i, 64);
                {stores}
                setVertex(i, v);
                setPrimitiveIndices(i, vec3(i, ring_corner(i, 1, 64), ring_corner(i, 2, 64)));
            }}
            @fragment
            fn fs_main(v: V, @builtin(view_index) view: u32) -> @location(0) vec4<u32> {{
                let i = v.a0.x;
                var wrong = 0u;
                {checks}
                if wrong != 0 {{ atomicStore(&records[i][3], 1); }}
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
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        for i in 0..64 {
            output.assert_record(i, &[1, 1, UNWRITTEN]);
        }
        output.assert_no_records_from(64);
    });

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
                // Only 85 primitives fit next to each other, so the others have no area.
                fn corners(i: u32) -> vec3<u32> {
                    if i / 85 != params.x { return vec3(255); }
                    return i % 85 * 3 + vec3(0, 1, 2);
                }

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
            for first in (0..primitives).step_by(85) {
                let draw = Draw {
                    params: [first / 85, 0, 0, 0],
                    ..Draw::new(Geometry::mesh(mesh), fragment)
                };
                let output = render(&ctx, &program, &[draw]).await;
                for view in 0..2 {
                    println!("{fragment}, primitives from {first}, view {view}");
                    output.assert_layer(view, |x, y| {
                        let pixel = 16 * y + x;
                        let primitive = first + pixel;
                        if pixel >= 85 || primitive >= primitives {
                            return [0; 4];
                        }
                        let data = value(primitive, view + 2);
                        match with_index {
                            false => data,
                            true => [1000 + primitive, value(pixel, view)[1], data[1], data[3]],
                        }
                    });
                }
            }
        }
    });

/// V15. `view_index` selects a matrix from a uniform buffer and a color from a constant.
#[apply(gpu_test!)]
pub static MESH_VIEW_MATRICES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(2))
    .run_async(|ctx| async move {
        // The first swaps x and y. The second halves the size and moves to the lower right,
        // with centers on those of pixels.
        #[rustfmt::skip]
        let matrices = [
            [[0f32, 1., 0., 0.], [1., 0., 0., 0.], [0., 0., 1., 0.], [0., 0., 0., 1.]],
            [[0.5, 0., 0., 0.], [0., 0.5, 0., 0.], [0., 0., 1., 0.], [0.53125, -0.53125, 0., 1.]],
        ];
        let (layout, bind_group) = uniforms(
            &ctx.device,
            wgpu::ShaderStages::MESH,
            bytemuck::bytes_of(&matrices),
        );
        let program = |views| Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) color: vec3<u32>,
                }
                @group(1) @binding(0) var<uniform> matrices: array<mat4x4<f32>, 2>;
                const COLORS = array(vec3(1u, 2u, 3u), vec3(40u, 50u, 60u));

                @mesh(triangles) @vertices(192, V) @primitives(64) @workgroup_size(64)
                fn ms_main(
                    @builtin(local_invocation_index) i: u32,
                    @builtin(view_index) view_index: u32,
                ) {
                    setMeshOutputs(192, 64);
                    let view = view_index + params.x;
                    for (var c = 0u; c < 3; c++) {
                        // Every other pixel in x and y, so that nothing overlaps at half the size.
                        let position = pixel_corner(i % 8 * 2 + i / 8 * 32, c);
                        let color = COLORS[view] * (i + 1);
                        setVertex(3 * i + c, V(matrices[view] * position, color));
                    }
                    setPrimitiveIndices(i, 3 * i + vec3(0, 1, 2));
                }
                @fragment
                fn fs_main(v: V) -> @location(0) vec4<u32> { return vec4(v.color, 1); }",
            views,
            resources: Some((&layout, &bind_group)),
            ..Default::default()
        };
        let draw = |view| Draw {
            params: [view, 0, 0, 0],
            ..Draw::new(Geometry::mesh("ms_main"), "fs_main")
        };
        let both = render(&ctx, &program(2), &[draw(0)]).await;
        let mut images = Vec::new();
        for view in 0..2 {
            let single = render(&ctx, &program(1), &[draw(view)]).await;
            both.assert_layer(view, |x, y| single.pixels[(y * 16 + x) as usize]);
            let red = single.pixels.iter().map(|pixel| pixel[0]);
            assert_eq!(red.clone().filter(|&red| red > 0).count(), 64);
            images.push(red.collect::<Vec<_>>());
        }
        assert_ne!(images[0], images[1]);
        // Triangle 1 of the first view
        assert_eq!(both.pixels[13 * 16 + 15], [2, 4, 6, 1]);
    });

/// V17. Only one view culls odd triangles, and the other one lacks a vertex of every third.
#[apply(gpu_test!)]
pub static MESH_SETTERS_PER_VIEW: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(2))
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) color: u32,
                }
                struct P { @builtin(cull_primitive) cull: bool }
                @mesh(triangles) @vertices(192, V) @primitives(64, P) @workgroup_size(64)
                fn ms_main(
                    @builtin(local_invocation_index) i: u32,
                    @builtin(view_index) view: u32,
                ) {
                    setMeshOutputs(192, 64);
                    for (var c = 0u; c < 3; c++) {
                        if view == 0 || i % 3 != 0 || c != 2 {
                            var position = pixel_corner(i, c);
                            if c == 2 { position.z = 0.75; }
                            setVertex(3 * i + c, V(position, i + 100 * view));
                        }
                    }
                    setPrimitiveIndices(i, 3 * i + vec3(0, 1, 2));
                    setPrimitive(i, P(view == 0 && i % 2 == 1));
                }
                @mesh(triangles) @vertices(192, V) @primitives(64, P) @workgroup_size(64)
                fn ms_dirty(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(192, 64);
                    for (var c = 0u; c < 3; c++) {
                        var position = pixel_corner(i, c);
                        position.z = 0.75;
                        setVertex(3 * i + c, V(position, 900));
                    }
                    setPrimitiveIndices(i, 3 * i + vec3(0, 1, 2));
                    setPrimitive(i, P(false));
                }
                @fragment
                fn fs_dirty() -> @location(0) vec4<u32> { return vec4(0); }
                // Wherever the third corner comes from, it makes the depth at the center 0.5625,
                // unless it is `(0, 0, 0, 0)`.
                @fragment
                fn fs_main(v: V) -> @location(0) vec4<u32> {
                    return vec4(v.color, u32(v.position.z > 0.51), 0, 1);
                }",
            views: 2,
            ..Default::default()
        };
        let dirty = Geometry::Mesh {
            task: None,
            mesh: "ms_dirty",
            grid: [1000, 1, 1],
        };
        let draws = [
            Draw::new(dirty, "fs_dirty"),
            Draw::new(Geometry::mesh("ms_main"), "fs_main"),
        ];
        let output = render(&ctx, &program, &draws).await;
        output.assert_layer(0, |x, y| match y * 16 + x {
            i @ 0..64 if i % 2 == 0 => [i, 1, 0, 1],
            _ => [0; 4],
        });
        output.assert_layer(1, |x, y| {
            let i = y * 16 + x;
            let pixel = output.pixels[(256 + i) as usize];
            // Triangles that lack a vertex may draw something, anywhere, but not with a position
            // that was set for the other view or in the earlier draw.
            let is_clean = (100..164).contains(&pixel[0])
                && (pixel[0] - 100) % 3 == 0
                && pixel[1..] == [0, 0, 1];
            match i {
                _ if is_clean => pixel,
                0..64 if i % 3 != 0 => [i + 100, 1, 0, 1],
                _ => [0; 4],
            }
        });
    });

/// V18. Each workgroup runs at least once and at most once per view.
#[apply(gpu_test!)]
pub static MESH_MULTIVIEW_RUNS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(2))
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) color: vec2<u32>,
                }
                struct Payload { id: u32, colors: array<u32, 2> }
                var<task_payload> payload: Payload;

                @task @payload(payload) @workgroup_size(1)
                fn ts_main(@builtin(workgroup_id) id: vec3<u32>) {
                    atomicAdd(&records[id.x][0], 1);
                    payload = Payload(id.x, array(1000 + id.x, 2000 + id.x));
                    emitMeshTasks(2, 1, 1);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload)
                @workgroup_size(1)
                fn ms_main(
                    @builtin(workgroup_id) id: vec3<u32>,
                    @builtin(view_index) view: u32,
                ) {
                    setMeshOutputs(3, 1);
                    let index = 2 * payload.id + id.x;
                    atomicAdd(&records[index + 128][0], 1);
                    let color = select(payload.colors[0], payload.colors[1], view == 1);
                    for (var i = 0u; i < 3; i++) {
                        setVertex(i, V(pixel_corner(index, i), vec2(color, view)));
                    }
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                }
                @fragment
                fn fs_main(v: V) -> @location(0) vec4<u32> { return vec4(v.color, 0, 1); }",
            views: 2,
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_main",
            grid: [64, 1, 1],
        };
        let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
        for view in 0..2 {
            output.assert_layer(view, |x, y| match y * 16 + x {
                i @ 0..128 => [1000 * (view + 1) + i / 2, view, 0, 1],
                _ => [0; 4],
            });
        }
        for (name, records) in [("task", 0..64), ("mesh", 128..256)] {
            let runs: Vec<_> = output.records[records].iter().map(|r| r[0]).collect();
            println!("runs of {name} workgroups: {runs:?}");
            assert!(runs.iter().all(|runs| (1..=2).contains(runs)), "{name}");
        }
    });

/// Apple's driver only has the bug if the fragment shader reads per-primitive data. See
/// section 1.16 of `docs/mesh-shader-rework-plan.md`.
#[apply(gpu_test!)]
pub static MESH_MULTIVIEW_UNREAD_PRIMITIVE_DATA: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(multiview_params(2).features(wgpu::Features::PRIMITIVE_INDEX))
    .run_async(|ctx| async move {
        let program = |format| Program {
            enables: "enable primitive_index;",
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) data: vec4<u32>,
                }
                struct P {
                    @builtin(primitive_index) index: u32,
                    @location(1) @interpolate(per_primitive) data: u32,
                }
                @mesh(triangles) @vertices(192, V) @primitives(64, P) @workgroup_size(64)
                fn ms_main(
                    @builtin(local_invocation_index) i: u32,
                    @builtin(view_index) view: u32,
                ) {
                    setMeshOutputs(192, 64);
                    for (var c = 0u; c < 3; c++) {
                        let data = vec4(i, i + 100, i + 200, i + 1000 * view);
                        setVertex(3 * i + c, V(pixel_corner(i, c), data));
                    }
                    setPrimitiveIndices(i, 3 * i + vec3(0, 1, 2));
                    setPrimitive(i, P(5000 + i, 6000 + i));
                }
                struct Input { @location(1) @interpolate(per_primitive) data: u32 }
                @fragment
                fn fs_main(
                    v: V, p: Input, @builtin(primitive_index) index: u32,
                ) -> @location(0) vec4<u32> {
                    atomicAdd(&records[v.data.x][0], 1);
                    return v.data;
                }
                @fragment
                fn fs_depth(
                    v: V, p: Input, @builtin(primitive_index) index: u32,
                ) -> @builtin(frag_depth) f32 {
                    return f32(v.data.x + v.data.w) / 4096.0;
                }",
            format,
            views: 2,
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program(wgpu::TextureFormat::Rgba32Uint), &[draw]).await;
        for view in 0..2 {
            output.assert_layer(view, |x, y| match y * 16 + x {
                i @ 0..64 => [i, i + 100, i + 200, i + 1000 * view],
                _ => [0; 4],
            });
        }
        for i in 0..64 {
            assert_eq!(output.records[i][0], 2, "triangle {i}");
        }
        output.assert_no_records_from(64);

        // Depth outputs have the bug, too.
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_depth");
        let output = render(&ctx, &program(wgpu::TextureFormat::Depth32Float), &[draw]).await;
        for view in 0..2 {
            output.assert_layer(view, |x, y| {
                let depth = match y * 16 + x {
                    i @ 0..64 => (2 * i + 1000 * view) as f32 / 4096.0,
                    _ => 1.0,
                };
                [depth.to_bits(), 0, 0, 0]
            });
        }
    });
