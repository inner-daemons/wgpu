//! Group O of `docs/mesh-shader-rework-tests.md`. Others of it are in `outputs.rs`, `payloads.rs`
//! and `safety.rs`.

use wgpu_test::{apply, gpu_test, GpuTestConfiguration, GpuTestInitializer};

use super::harness::{
    mesh_params, render, uniforms, Draw, Geometry, Output, Program, SIZE, UNWRITTEN,
};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_ZERO_COUNTS,
        MESH_COUNTS_ABOVE_MAXIMUM,
        MESH_NOTHING_DRAWN,
        MESH_UNWRITTEN_INDICES,
        MESH_WRITERS,
        MESH_SUBGROUP_ALLOCATION,
        MESH_COMPACTED,
        MESH_NORMALS,
        MESH_REPEATED_TRIANGLE,
        MESH_UNUSED_VERTICES,
        MESH_FACES,
        MESH_MIXED_PIPELINES,
        MESH_DEPTH_ONLY,
        MESH_PAYLOAD_AFTER_BARRIER,
    ]);
}

/// O01 and O02. A count of zero makes both zero, and invocations go on after it.
#[apply(gpu_test!)]
pub static MESH_ZERO_COUNTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P { @location(0) @interpolate(per_primitive) id: u32 }

                fn output(lid: u32) {
                    for (var i = lid; i < 256; i += 64) {
                        setVertex(i, V(fullscreen(i % 3)));
                        setPrimitiveIndices(i, vec3(0, 1, 2));
                        setPrimitive(i, P(i));
                    }
                    log_run(params.z + lid);
                }
                @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(64)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(params.x, params.y);
                    output(lid);
                }
                @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(64)
                fn ms_return(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(params.x, params.y);
                    if params.x == 0 || params.y == 0 { return; }
                    output(lid);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
                fn ms_normal() {
                    setMeshOutputs(3, 1);
                    for (var i = 0u; i < 3; i++) { setVertex(i, V(pixel_corner(37, i))); }
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                    setPrimitive(0, P(1000));
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> { return vec4(p.id, 0, 0, 1); }",
            ..Default::default()
        };
        const COUNTS: [[u32; 2]; 5] = [[0, 0], [0, 1], [3, 0], [0, 256], [256, 0]];
        for mesh in ["ms_main", "ms_return"] {
            let mut draws: Vec<_> = COUNTS
                .iter()
                .zip(0..)
                .map(|(&[vertices, primitives], i)| Draw {
                    params: [vertices, primitives, 64 * i, 0],
                    ..Draw::new(Geometry::mesh(mesh), "fs_main")
                })
                .collect();
            draws.push(Draw::new(Geometry::mesh("ms_normal"), "fs_main"));
            let output = render(&ctx, &program, &draws).await;
            output.assert_pixels(|x, y| match y * SIZE + x {
                37 => [1000, 0, 0, 1],
                _ => [0; 4],
            });
            output.assert_runs(match mesh {
                "ms_main" => 0..64 * COUNTS.len() as u32,
                _ => 0..0,
            });
        }
    });

/// Outputs that show in the records which elements were written, and by what. The number of
/// vertices and primitives come from the parameters.
const RING: &str = "
    const SEED = 0x12345678u;
    struct V {
        @builtin(position) position: vec4<f32>,
        @location(0) @interpolate(flat, first) data: vec2<u32>,
    }
    struct P { @location(1) @interpolate(per_primitive) data: vec2<u32> }

    // Doesn't go out of range, because other tests cover that.
    fn put(i: u32, seed: u32) {
        let count = min(params.x, 256);
        if i < params.x { setVertex(i, V(ring(i, count), vec2(i, i ^ seed))); }
        if i < params.y {
            setPrimitiveIndices(i, vec3(
                i % count, ring_corner(i, 1, count), ring_corner(i, 2, count)));
            setPrimitive(i, P(vec2(i, ~i ^ seed)));
        }
    }
    @fragment
    fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {
        let i = p.data.x;
        atomicStore(&records[i][1], v.data.x);
        atomicStore(&records[i][2], v.data.y);
        atomicStore(&records[i][3], p.data.y);
        atomicAdd(&records[i][0], 1);
        return vec4(1);
    }";

#[track_caller]
fn assert_ring(output: &Output, [vertices, primitives]: [u32; 2]) {
    let seed = 0x1234_5678;
    for i in 0..primitives {
        let first = i % vertices;
        output.assert_record(i as usize, &[first, first ^ seed, !i ^ seed, UNWRITTEN]);
    }
    output.assert_no_records_from(primitives as usize);
}

/// O03 and O24. The maximums come from overrides.
#[apply(gpu_test!)]
pub static MESH_COUNTS_ABOVE_MAXIMUM: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let source = format!(
            "{RING}
            override max_vertices: u32;
            override max_primitives: u32;
            @mesh(triangles) @vertices(max_vertices, V) @primitives(max_primitives, P)
            @workgroup_size(128)
            fn ms_main(@builtin(local_invocation_index) lid: u32) {{
                setMeshOutputs(params.z, params.w);
                for (var i = lid; i < 256; i += 128) {{ put(i, SEED); }}
            }}"
        );
        let program = Program {
            source: &source,
            ..Default::default()
        };
        const MAX: u32 = u32::MAX;
        for (maximums, counts, expected) in [
            ([256, 256], [256, 256], [256, 256]),
            ([256, 256], [257, 257], [256, 256]),
            ([256, 256], [1000, 1000], [256, 256]),
            ([256, 256], [MAX, MAX], [256, 256]),
            ([256, 256], [MAX, 1], [256, 1]),
            ([256, 256], [3, MAX], [3, 256]),
            ([100, 70], [100, 70], [100, 70]),
            ([100, 70], [101, 71], [100, 70]),
            ([70, 100], [256, 256], [70, 100]),
            ([64, 124], [0x8000_0000, 0x8000_0000], [64, 124]),
        ] {
            println!("maximums {maximums:?}, counts {counts:?}");
            let draw = Draw {
                params: [expected[0], expected[1], counts[0], counts[1]],
                constants: &[
                    ("max_vertices", maximums[0].into()),
                    ("max_primitives", maximums[1].into()),
                ],
                ..Draw::new(Geometry::mesh("ms_main"), "fs_main")
            };
            let output = render(&ctx, &program, &[draw]).await;
            assert_ring(&output, expected);
        }
    });

/// O04, O07, O16, O18 and X07. The first draw leaves other values behind, which would be visible.
///
/// No API promises that a triangle without an area draws nothing, so pixels only have to be free of
/// leftovers. See Q9 of `docs/mesh-shader-rework-tests.md`.
#[apply(gpu_test!)]
pub static MESH_NOTHING_DRAWN: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let source = "
            struct V {
                @builtin(position) position: vec4<f32>,
                @location(0) @interpolate(flat, first) a: vec4<u32>,
            }
            struct P {
                @builtin(cull_primitive) cull: bool,
                @location(1) @interpolate(per_primitive) b: vec4<u32>,
            }
            struct PrimitiveInput { @location(1) @interpolate(per_primitive) b: vec4<u32> }

            fn vertex(i: u32) { setVertex(i, V(ring(i, 256), vec4(i))); }
            fn indices(i: u32) {
                setPrimitiveIndices(i, vec3(i, ring_corner(i, 1, 256), ring_corner(i, 2, 256)));
            }
            fn primitive(i: u32) { setPrimitive(i, P(false, vec4(i))); }

            @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
            fn ms_dirty(@builtin(local_invocation_index) lid: u32) {
                setMeshOutputs(256, 256);
                for (var i = lid; i < 256; i += 128) {
                    var position = ring(i, 256);
                    position.z = 0.75;
                    setVertex(i, V(position, vec4(i + 500)));
                    indices(i);
                    setPrimitive(i, P(false, vec4(i + 500)));
                }
            }
            @fragment
            fn fs_dirty(v: V, p: PrimitiveInput) -> @location(0) vec4<u32> {
                if p.b.x < 1000 { discard; }
                return v.a;
            }

            @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
            fn ms_nothing() { setMeshOutputs(256, 256); }

            @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
            fn ms_no_vertices(@builtin(local_invocation_index) lid: u32) {
                setMeshOutputs(256, 256);
                for (var i = lid; i < 256; i += 128) { indices(i); primitive(i); }
            }
            // Every triangle uses exactly one vertex from the last third.
            @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
            fn ms_missing_vertex(@builtin(local_invocation_index) lid: u32) {
                setMeshOutputs(256, 256);
                for (var i = lid; i < 256; i += 128) {
                    if i < 170 { vertex(i); }
                    let k = i % 85;
                    setPrimitiveIndices(i, vec3(k, k + 85, k + 170));
                    primitive(i);
                }
            }
            @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
            fn ms_no_indices(@builtin(local_invocation_index) lid: u32) {
                setMeshOutputs(256, 256);
                for (var i = lid; i < 256; i += 128) { vertex(i); primitive(i); }
            }
            @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
            fn ms_degenerate(@builtin(local_invocation_index) lid: u32) {
                setMeshOutputs(256, 256);
                for (var i = lid; i < 256; i += 128) {
                    vertex(i);
                    if i % 2 == 0 {
                        setPrimitiveIndices(i, vec3(i));
                    } else {
                        setPrimitiveIndices(i, vec3(i, i, 255 - i));
                    }
                    primitive(i);
                }
            }
            @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
            fn ms_culled(@builtin(local_invocation_index) lid: u32) {
                setMeshOutputs(256, 256);
                for (var i = lid; i < 256; i += 128) {
                    vertex(i); indices(i); setPrimitive(i, P(true, vec4(i)));
                }
            }
            @fragment
            fn fs_main(v: V, p: PrimitiveInput) -> @location(0) vec4<u32> {
                // Only positions of the dirty draw have a depth above 0.5.
                return vec4(1, v.a.x, p.b.x, u32(v.position.z > 0.6));
            }";
        let geometry = |mesh, count| Geometry::Mesh {
            task: None,
            mesh,
            grid: [count, 1, 1],
        };
        for zero_initialize_workgroup_memory in [true, false] {
            let program = Program {
                source,
                zero_initialize_workgroup_memory,
                ..Default::default()
            };
            // The dirty draw alone does nothing, but its triangles are visible.
            let dirty = Draw::new(geometry("ms_dirty", 1000), "fs_dirty");
            let output = render(&ctx, &program, &[dirty]).await;
            output.assert_pixels(|_, _| [0; 4]);
            let visible = Draw::new(geometry("ms_dirty", 1), "fs_main");
            let output = render(&ctx, &program, &[visible]).await;
            assert!(output.pixels.iter().any(|&pixel| pixel != [0; 4]));

            /// Whether the attributes of the first vertex and the primitive are the right ones
            type IsRight = fn(u32, u32) -> bool;
            let cases: [(_, IsRight); 6] = [
                ("ms_nothing", |vertex, primitive| {
                    [vertex, primitive] == [0, 0]
                }),
                ("ms_no_vertices", |vertex, _| vertex == 0),
                ("ms_missing_vertex", |vertex, primitive| {
                    vertex == primitive % 85
                }),
                ("ms_no_indices", |vertex, _| vertex == 0),
                ("ms_degenerate", |vertex, primitive| vertex == primitive),
                ("ms_culled", |_, _| false),
            ];
            for (mesh, is_right) in cases {
                let draw = Draw::new(geometry(mesh, 64), "fs_main");
                let output = render(&ctx, &program, &[dirty, draw]).await;
                let mut drawn = 0;
                for (i, &pixel) in output.pixels.iter().enumerate() {
                    if pixel == [0; 4] {
                        continue;
                    }
                    let [_, vertex, primitive, has_leftover_position] = pixel;
                    assert!(
                        primitive < 256
                            && is_right(vertex, primitive)
                            && has_leftover_position == 0,
                        "{mesh}, {zero_initialize_workgroup_memory}, pixel {i}: {pixel:?}"
                    );
                    drawn += 1;
                }
                // lavapipe draws triangles with one missing vertex.
                println!("{mesh}, {zero_initialize_workgroup_memory}: {drawn} pixels drawn");
            }
        }
    });

/// O06 and X07. Every point uses vertex 0. The first draw leaves other indices behind.
#[apply(gpu_test!)]
pub static MESH_UNWRITTEN_INDICES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::EXPERIMENTAL_MESH_SHADER_POINTS))
    .run_async(|ctx| async move {
        const SOURCE: &str = "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat) id: u32,
                }
                fn vertices(lid: u32) {
                    for (var i = lid; i < MAX; i += 128) {
                        setVertex(i, V(pixel(i, vec2(0.0)), i));
                    }
                }
                @mesh(points) @vertices(MAX, V) @primitives(MAX) @workgroup_size(128)
                fn ms_dirty(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(MAX, MAX);
                    vertices(lid);
                    for (var i = lid; i < MAX; i += 128) {
                        setPrimitiveIndices(i, MAX - 1 - i / 2);
                    }
                }
                @mesh(points) @vertices(MAX, V) @primitives(MAX) @workgroup_size(128)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(MAX, MAX);
                    vertices(lid);
                }
                @fragment
                fn fs_dirty() -> @location(0) vec4<u32> { return vec4(0); }
                @fragment
                fn fs_main(v: V) -> @location(0) vec4<u32> {
                    atomicAdd(&records[v.id][0], 1);
                    return vec4(1);
                }";
        // With at most 128 elements, each invocation zeroes one instead of looping.
        for max in [256, 128] {
            let source = format!("const MAX = {max}u;\n{SOURCE}");
            for zero_initialize_workgroup_memory in [true, false] {
                let program = Program {
                    source: &source,
                    topology: wgpu::PrimitiveTopology::PointList,
                    zero_initialize_workgroup_memory,
                    ..Default::default()
                };
                let geometry = |mesh, count| Geometry::Mesh {
                    task: None,
                    mesh,
                    grid: [count, 1, 1],
                };
                let draws = [
                    Draw::new(geometry("ms_dirty", 1000), "fs_dirty"),
                    Draw::new(geometry("ms_main", 64), "fs_main"),
                ];
                let output = render(&ctx, &program, &draws).await;
                assert_eq!(output.records[0][0], 64 * max);
                output.assert_no_records_from(1);
                output.assert_pixels(|x, y| [u32::from(x == 0 && y == 0); 4]);
            }
        }
    });

/// O08, O10, O12, O13, O20 and R06: different ways to write the same outputs.
///
/// The name, and the body after `setMeshOutputs` of a workgroup with 128 invocations.
const WRITERS: &[(&str, &str)] = &[
    (
        "one invocation",
        "if lid == 127 { for (var i = 0u; i < 256; i++) { put(i, SEED); } }",
    ),
    (
        "twice",
        "for (var i = lid; i < 256; i += 128) { put(i, 1); put(i, SEED); }",
    ),
    (
        "twice, from two invocations",
        "for (var i = lid; i < 256; i += 128) { put((i + 77) % 256, 1); }
        workgroupBarrier();
        for (var i = lid; i < 256; i += 128) { put(i, SEED); }",
    ),
    (
        "in all kinds of control flow",
        "var i = lid;
        loop {
            if i >= 256 { break; }
            switch i % 8 {
                case 0, 1: { put(i, SEED); }
                case 2: {
                    for (var j = 0u; j < 4; j++) {
                        if j == 1 { continue; }
                        if j == 2 { put(i, SEED); break; }
                        put(i, j);
                    }
                }
                case 3: {
                    if i % 16 == 3 { put(i, SEED); break; }
                    put(i, SEED);
                }
                case 4, default: {
                    var j = 0u;
                    while j < 3 {
                        for (var k = 0u; k < 3; k++) { put(i, SEED + 4 - j * k); }
                        j++;
                    }
                }
                case 7: {}
            }
            continuing {
                if i % 8 == 7 { put(i, SEED); }
                i += 128;
                break if i >= 256;
            }
        }",
    ),
    (
        "after some have returned",
        "if lid % 2 == 0 { return; }
        for (var i = lid / 2; i < 256; i += 64) { put(i, SEED); }",
    ),
    (
        "in helpers with early returns",
        "for (var i = lid; i < 512; i += 128) {
            if !helper1(i) { break; }
        }",
    ),
    (
        "at places from an atomic counter",
        "for (var i = 0u; i < 2; i++) { put(atomicAdd(&next, 1), SEED); }",
    ),
];

#[apply(gpu_test!)]
pub static MESH_WRITERS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        const SHAPES: [[u32; 2]; 3] = [[256, 256], [64, 124], [3, 1]];
        let mut source = format!(
            "{RING}
            var<workgroup> next: atomic<u32>;
            // Returns whether there may be more to do.
            fn helper1(i: u32) -> bool {{
                if i >= 256 {{ return false; }}
                for (var j = 0u; j < 3; j++) {{
                    if helper2(i, j) {{ return true; }}
                }}
                return false;
            }}
            fn helper2(i: u32, j: u32) -> bool {{
                if j == 0 {{ helper3(i, i); return false; }}
                if i % 3 == 0 && j == 1 {{ helper3(i, SEED); return true; }}
                if j == 1 {{ return false; }}
                helper3(i, SEED);
                return true;
            }}
            fn helper3(i: u32, seed: u32) {{
                if i % 2 == 0 {{ put(i, seed); return; }}
                put(i, seed);
            }}"
        );
        for (i, (_, body)) in WRITERS.iter().enumerate() {
            for (j, [vertices, primitives]) in SHAPES.iter().enumerate() {
                source += &format!(
                    "
                    @mesh(triangles) @vertices({vertices}, V) @primitives({primitives}, P)
                    @workgroup_size(128)
                    fn ms_{i}_{j}(@builtin(local_invocation_index) lid: u32) {{
                        setMeshOutputs(params.x, params.y);
                        {body}
                    }}"
                );
            }
        }
        let program = Program {
            source: &source,
            ..Default::default()
        };
        for (i, (name, _)) in WRITERS.iter().enumerate() {
            for (j, counts) in SHAPES.into_iter().enumerate() {
                println!("written {name}, {counts:?}");
                let geometry = Geometry::Mesh {
                    task: None,
                    mesh: &format!("ms_{i}_{j}"),
                    grid: [16, 1, 1],
                };
                let draw = Draw {
                    params: [counts[0], counts[1], 0, 0],
                    ..Draw::new(geometry, "fs_main")
                };
                let output = render(&ctx, &program, &[draw]).await;
                assert_ring(&output, counts);
            }
        }
    });

/// O20. Each subgroup takes a range of elements, which its invocations share.
#[apply(gpu_test!)]
pub static MESH_SUBGROUP_ALLOCATION: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::SUBGROUP))
    .run_async(|ctx| async move {
        let source = format!(
            "{RING}
            var<workgroup> next: atomic<u32>;
            @mesh(triangles) @vertices(100, V) @primitives(100, P) @workgroup_size(100)
            fn ms_main() {{
                setMeshOutputs(100, 100);
                let count = subgroupAdd(1u);
                var first = 0u;
                let index = subgroupExclusiveAdd(1u);
                if index == 0 {{ first = atomicAdd(&next, count); }}
                put(subgroupBroadcastFirst(first) + index, SEED);
            }}"
        );
        let program = Program {
            source: &source,
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: None,
            mesh: "ms_main",
            grid: [16, 1, 1],
        };
        let draw = Draw {
            params: [100, 100, 0, 0],
            ..Draw::new(geometry, "fs_main")
        };
        let output = render(&ctx, &program, &[draw]).await;
        assert_ring(&output, [100, 100]);
    });

/// O21. The usual way to cull triangles: count those that are left, then write them without gaps.
#[apply(gpu_test!)]
pub static MESH_COMPACTED: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P { @location(0) @interpolate(per_primitive) id: u32 }
                var<workgroup> next: atomic<u32>;
                var<workgroup> count: u32;

                fn is_visible(i: u32) -> bool { return i * 2654435761u % 100 < params.x; }

                @mesh(triangles) @vertices(3, V) @primitives(128, P) @workgroup_size(128)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    var slot = 0u;
                    if is_visible(lid) { slot = atomicAdd(&next, 1); }
                    workgroupBarrier();
                    if lid == 0 { count = atomicLoad(&next); }
                    let primitives = workgroupUniformLoad(&count);
                    setMeshOutputs(3, primitives);
                    if lid < 3 { setVertex(lid, V(fullscreen(lid))); }
                    if is_visible(lid) {
                        setPrimitiveIndices(slot, vec3(0, 1, 2));
                        setPrimitive(slot, P(lid));
                    }
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    atomicAdd(&records[p.id][0], 1);
                    return vec4(1);
                }",
            ..Default::default()
        };
        for percent in [0, 1, 40, 100] {
            let draw = Draw {
                params: [percent, 0, 0, 0],
                ..Draw::new(Geometry::mesh("ms_main"), "fs_main")
            };
            let output = render(&ctx, &program, &[draw]).await;
            for (i, record) in output.records.iter().enumerate() {
                let is_visible = i < 128 && (i as u32).wrapping_mul(2654435761) % 100 < percent;
                let expected = if is_visible { SIZE * SIZE } else { 0 };
                assert_eq!(record[0], expected, "triangle {i} with {percent}%");
            }
        }
    });

/// O23. Outputs can't be read, so a shader that needs its vertices again keeps a copy of them.
#[apply(gpu_test!)]
pub static MESH_NORMALS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P { @location(0) @interpolate(per_primitive) id_and_normal: vec4<i32> }
                // 4 x 4 cells of two triangles
                var<workgroup> positions: array<vec3<i32>, 25>;

                @mesh(triangles) @vertices(25, V) @primitives(32, P) @workgroup_size(32)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(25, 32);
                    if lid < 25 {
                        let x = i32(lid % 5);
                        let y = i32(lid / 5);
                        positions[lid] = vec3(x, y, x * x * y - 3 * y * y);
                        setVertex(lid, V(vec4(f32(x - 2) / 2.0, f32(y - 2) / 2.0, 0.5, 1.0)));
                    }
                    workgroupBarrier();
                    let cell = lid / 2;
                    let corner = cell % 4 + 5 * (cell / 4);
                    let indices = corner + select(vec3(0u, 1, 6), vec3(0u, 6, 5), lid % 2 == 1);
                    let a = positions[indices.x];
                    let b = positions[indices.y] - a;
                    let c = positions[indices.z] - a;
                    let normal = vec3(
                        b.y * c.z - b.z * c.y, b.z * c.x - b.x * c.z, b.x * c.y - b.y * c.x);
                    setPrimitiveIndices(lid, indices);
                    setPrimitive(lid, P(vec4(i32(lid), normal)));
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    let id = p.id_and_normal.x;
                    for (var i = 0; i < 3; i++) {
                        atomicStore(&records[id][1 + i], u32(p.id_and_normal[1 + i]));
                    }
                    atomicAdd(&records[id][0], 1);
                    return vec4(1);
                }",
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        for i in 0..32 {
            let height = |x: i32, y: i32| x * x * y - 3 * y * y;
            let [x, y] = [i / 2 % 4, i / 2 / 4];
            // The slopes along both axes, from the edges of the triangle's right angle.
            let [slope_x, slope_y] = match i % 2 {
                0 => [
                    height(x + 1, y) - height(x, y),
                    height(x + 1, y + 1) - height(x + 1, y),
                ],
                _ => [
                    height(x + 1, y + 1) - height(x, y + 1),
                    height(x, y + 1) - height(x, y),
                ],
            };
            output.assert_record(
                i as usize,
                &[-slope_x as u32, -slope_y as u32, 1, UNWRITTEN],
            );
        }
        output.assert_no_records_from(32);
    });

/// O16. Every copy of a triangle is drawn.
#[apply(gpu_test!)]
pub static MESH_REPEATED_TRIANGLE: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                @mesh(triangles) @vertices(3, V) @primitives(256) @workgroup_size(128)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(3, 256);
                    if lid < 3 { setVertex(lid, V(fullscreen(lid))); }
                    setPrimitiveIndices(lid, vec3(0, 1, 2));
                    setPrimitiveIndices(lid + 128, vec3(1, 2, 0));
                }
                @fragment
                fn fs_main(@builtin(position) p: vec4<f32>) -> @location(0) vec4<u32> {
                    atomicAdd(&records[u32(p.x) + 16 * u32(p.y)][0], 1);
                    return vec4(1);
                }",
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        for record in &output.records {
            assert_eq!(record[0], 256);
        }
    });

/// O17. Positions that no primitive uses can be anything.
#[apply(gpu_test!)]
pub static MESH_UNUSED_VERTICES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                @mesh(triangles) @vertices(256, V) @primitives(1) @workgroup_size(128)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(256, 1);
                    for (var i = lid; i < 256; i += 128) {
                        // Not a number, infinity, minus infinity, and a large number
                        setVertex(i, V(bitcast<vec4<f32>>(vec4(params[i % 4]))));
                        if i % 100 == 50 { setVertex(i, V(fullscreen(i / 100))); }
                    }
                    setPrimitiveIndices(0, vec3(50, 150, 250));
                }
                @fragment
                fn fs_main() -> @location(0) vec4<u32> { return vec4(1, 2, 3, 4); }",
            ..Default::default()
        };
        let draw = Draw {
            params: [
                f32::NAN.to_bits(),
                f32::INFINITY.to_bits(),
                f32::NEG_INFINITY.to_bits(),
                1e38f32.to_bits(),
            ],
            ..Draw::new(Geometry::mesh("ms_main"), "fs_main")
        };
        let output = render(&ctx, &program, &[draw]).await;
        output.assert_pixels(|_, _| [1, 2, 3, 4]);
    });

/// O18 and O32. Triangles face the same way as those of a vertex shader.
#[apply(gpu_test!)]
pub static MESH_FACES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        // Even triangles are counter-clockwise, so they face the front.
        let source = "
            struct V {
                @builtin(position) position: vec4<f32>,
                @location(0) @interpolate(flat, either) id: u32,
            }
            fn vertex(i: u32, corner: u32) -> V {
                let c = (corner * (1 + i % 2)) % 3;
                return V(pixel_corner(i, c), i);
            }
            @vertex
            fn vs_main(@builtin(vertex_index) i: u32) -> V { return vertex(i / 3, i % 3); }
            @mesh(triangles) @vertices(192, V) @primitives(64) @workgroup_size(64)
            fn ms_main(@builtin(local_invocation_index) i: u32) {
                setMeshOutputs(192, 64);
                for (var c = 0u; c < 3; c++) { setVertex(3 * i + c, vertex(i, c)); }
                setPrimitiveIndices(i, 3 * i + vec3(0, 1, 2));
            }
            @fragment
            fn fs_main(v: V, @builtin(front_facing) front: bool) -> @location(0) vec4<u32> {
                return vec4(v.id, u32(front), 0, 1);
            }";
        let vertices = Geometry::Vertices {
            entry_point: "vs_main",
            count: 192,
        };
        for cull_mode in [None, Some(wgpu::Face::Front), Some(wgpu::Face::Back)] {
            let program = Program {
                source,
                cull_mode,
                ..Default::default()
            };
            for geometry in [vertices, Geometry::mesh("ms_main")] {
                let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
                output.assert_pixels(|x, y| {
                    let i = y * SIZE + x;
                    let is_front = i.is_multiple_of(2);
                    let is_culled = match cull_mode {
                        None => false,
                        Some(wgpu::Face::Front) => is_front,
                        Some(wgpu::Face::Back) => !is_front,
                    };
                    match i {
                        0..64 if !is_culled => [i, u32::from(is_front), 0, 1],
                        _ => [0; 4],
                    }
                });
            }
        }
    });

/// O27. All kinds of draws follow each other. Both bind groups are only set once, before the first
/// draw, and every stage reads both. Draws differ in an override.
#[apply(gpu_test!)]
pub static MESH_MIXED_PIPELINES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let stages = wgpu::ShaderStages::TASK
            | wgpu::ShaderStages::MESH
            | wgpu::ShaderStages::VERTEX_FRAGMENT;
        let shared = [50u32, 0, 0, 0];
        let (layout, bind_group) = uniforms(&ctx.device, stages, bytemuck::bytes_of(&shared));
        let program = Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, either) kind: u32,
                }
                override pixel_index: u32;
                @group(1) @binding(0) var<uniform> shared_value: vec4<u32>;
                struct Payload { kind: u32 }
                var<task_payload> payload: Payload;
                @vertex
                fn vs_main(@builtin(vertex_index) i: u32) -> V {
                    return V(pixel_corner(pixel_index, i), params[0] + shared_value.x);
                }
                @vertex
                fn vs_indexed(@builtin(vertex_index) i: u32) -> V {
                    return V(pixel_corner(pixel_index, i), params[1] + shared_value.x);
                }
                fn output(kind: u32) {
                    for (var i = 0u; i < 3; i++) {
                        setVertex(i, V(pixel_corner(pixel_index, i), kind));
                    }
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                }
                @mesh(triangles) @vertices(3, V) @primitives(1) @workgroup_size(1)
                fn ms_main() {
                    setMeshOutputs(3, 1);
                    output(params[2] + shared_value.x);
                }
                @task @payload(payload) @workgroup_size(1)
                fn ts_main() {
                    payload.kind = params[3] + shared_value.x;
                    emitMeshTasks(1, 1, 1);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload)
                @workgroup_size(1)
                fn ms_task() {
                    setMeshOutputs(3, 1);
                    output(payload.kind + params[0] + shared_value.x);
                }
                @fragment
                fn fs_main(v: V) -> @location(0) vec4<u32> {
                    return vec4(v.kind, pixel_index, params[1], shared_value.x);
                }",
            resources: Some((&layout, &bind_group)),
            ..Default::default()
        };
        let kinds = [
            Geometry::Vertices {
                entry_point: "vs_main",
                count: 3,
            },
            Geometry::Indexed {
                entry_point: "vs_indexed",
                count: 3,
            },
            Geometry::mesh("ms_main"),
            Geometry::Mesh {
                task: Some("ts_main"),
                mesh: "ms_task",
                grid: [1; 3],
            },
        ];
        // Each kind follows each other one.
        let order = [0, 2, 1, 3, 0, 3, 1, 2, 0, 1, 0, 2, 3, 2, 1, 3];
        let constants: Vec<_> = (0..16).map(|i| [("pixel_index", f64::from(i))]).collect();
        let draws: Vec<_> = order
            .iter()
            .zip(&constants)
            .map(|(&kind, constants)| Draw {
                params: [10, 20, 30, 40],
                constants,
                ..Draw::new(kinds[kind], "fs_main")
            })
            .collect();
        let output = render(&ctx, &program, &draws).await;
        output.assert_pixels(|x, y| match y {
            0 => [[60, 70, 80, 150][order[x as usize]], x, 20, 50],
            _ => [0; 4],
        });
    });

/// O28. No fragment shader, and 256 triangles that overlap.
#[apply(gpu_test!)]
pub static MESH_DEPTH_ONLY: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                fn depth(i: u32) -> f32 { return f32((i * 77 + 40) % 256 + 1) / 512.0; }
                @mesh(triangles) @vertices(192, V) @primitives(256) @workgroup_size(64)
                fn ms_main(
                    @builtin(local_invocation_index) i: u32,
                    @builtin(workgroup_id) id: vec3<u32>,
                ) {
                    setMeshOutputs(192, 64);
                    let triangle = i + 64 * id.x;
                    for (var c = 0u; c < 3; c++) {
                        var position = pixel_corner(triangle % 100, c);
                        position.z = depth(triangle);
                        setVertex(3 * i + c, V(position));
                    }
                    setPrimitiveIndices(i, 3 * i + vec3(0, 1, 2));
                }",
            format: wgpu::TextureFormat::Depth32Float,
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: None,
            mesh: "ms_main",
            grid: [4, 1, 1],
        };
        let output = render(&ctx, &program, &[Draw::new(geometry, "")]).await;
        let depth = |i: u32| ((i * 77 + 40) % 256 + 1) as f32 / 512.0;
        for (pixel, &[found, ..]) in (0..).zip(&output.pixels) {
            let triangles = (pixel..256).step_by(100).filter(|_| pixel < 100);
            let expected = triangles.map(depth).fold(1.0, f32::min);
            let found = f32::from_bits(found);
            assert!(
                (found - expected).abs() < 1e-5,
                "{pixel}: {found}, {expected}"
            );
        }
    });

/// O34. A barrier orders writes to the payload.
#[apply(gpu_test!)]
pub static MESH_PAYLOAD_AFTER_BARRIER: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct Payload { words: array<u32, 64>, vector: vec4<u32> }
                var<task_payload> payload: Payload;

                fn check(lid: u32, expected: u32, found: u32) {
                    if found != expected { atomicStore(&records[lid][1], found); }
                }
                fn check_words(lid: u32, value: u32) {
                    for (var i = 0u; i < 64; i++) { check(lid, value + i, payload.words[i]); }
                }
                fn write(value: u32) {
                    for (var i = 0u; i < 64; i++) { payload.words[i] = value + i; }
                    payload.vector = vec4(value, value + 1, value + 2, value + 3);
                }

                @task @payload(payload) @workgroup_size(128)
                fn ts_main(
                    @builtin(workgroup_id) id: vec3<u32>,
                    @builtin(local_invocation_index) lid: u32,
                ) {
                    // The last invocation writes different values than the first.
                    for (var round = 0u; round < 2; round++) {
                        let value = 1000 * (2 * id.x + round) + 1;
                        if lid == 127 * round { write(value); }
                        workgroupBarrier();
                        check_words(lid, value);
                        for (var i = 0u; i < 4; i++) { check(lid, value + i, payload.vector[i]); }
                        check(lid, value + lid % 64, payload.words[lid % 64]);
                        workgroupBarrier();
                    }
                    atomicAdd(&records[lid][0], 1);
                    emitMeshTasks(0, 0, 0);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload)
                @workgroup_size(1)
                fn ms_main() { setMeshOutputs(0, 0); }
                @fragment
                fn fs_main() -> @location(0) vec4<u32> { return vec4(1); }",
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_main",
            grid: [1000, 1, 1],
        };
        let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
        for (i, record) in output.records[..128].iter().enumerate() {
            assert_eq!(record[..2], [1000, UNWRITTEN], "invocation {i}");
        }
    });
