//! B02 to B14 of `docs/mesh-shader-rework-tests.md`

use wgpu_test::{
    apply, gpu_test, FailureCase, GpuTestConfiguration, GpuTestInitializer, TestingContext,
};

use super::harness::{mesh_params, render, Draw, Geometry, Output, Program, SIZE};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_RING,
        MESH_PIXELS,
        MESH_LINES,
        MESH_POINTS,
        MESH_NO_PRIMITIVE_TYPE,
        MESH_PRIMITIVE_BUILT_INS,
        MESH_COMPUTED_CULL_PRIMITIVE,
        MESH_ATTRIBUTE_TYPES,
        MESH_ATTRIBUTE_TYPES_F16,
        MESH_INTERPOLATION,
        MESH_PAYLOAD,
        MESH_PAYLOAD_STARTS_ZEROED,
        MESH_ORDER,
        MESH_CLIP_DISTANCES,
        MESH_UNREAD_OUTPUTS,
    ]);
}

/// Draw the triangles of `ring.wgsl` and check the records.
pub async fn check_ring(
    ctx: &TestingContext,
    checks: wgpu::ShaderRuntimeChecks,
    has_task: bool,
    [vertices, primitives]: [u32; 2],
    rotation: u32,
) {
    let seed = 0x1234_5678;
    let program = Program {
        source: include_str!("ring.wgsl"),
        checks,
        ..Default::default()
    };
    let geometry = Geometry::Mesh {
        task: has_task.then_some("ts_main"),
        mesh: if has_task { "ms_task" } else { "ms_main" },
        grid: [1; 3],
    };
    let draw = Draw {
        params: [vertices, primitives, rotation, seed],
        constants: &[
            ("max_vertices", vertices.into()),
            ("max_primitives", primitives.into()),
        ],
        ..Draw::new(geometry, "fs_main")
    };
    let output = render(ctx, &program, &[draw]).await;
    for i in 0..primitives {
        let first = (i + rotation * vertices / 3) % vertices;
        output.assert_record(i as usize, &[first, first ^ seed, !i ^ seed]);
    }
    output.assert_no_records_from(primitives as usize);
}

/// B02 and L04
#[apply(gpu_test!)]
pub static MESH_RING: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        for counts in [[3, 1], [4, 2], [64, 124], [256, 256]] {
            for rotation in 0..3 {
                check_ring(&ctx, Default::default(), false, counts, rotation).await;
            }
        }
        // L04: counts around multiples of 32
        for counts in [
            [31, 33],
            [32, 32],
            [33, 31],
            [63, 65],
            [65, 63],
            [127, 129],
            [128, 128],
            [129, 127],
            [255, 256],
            [256, 255],
        ] {
            check_ring(&ctx, Default::default(), false, counts, 1).await;
        }
    });

/// B03
#[apply(gpu_test!)]
pub static MESH_PIXELS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) id: u32,
                }
                struct P { @location(1) @interpolate(per_primitive) id: u32 }
                @mesh(triangles) @vertices(255, V) @primitives(85, P) @workgroup_size(85)
                fn ms_main(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(255, 85);
                    for (var corner = 0u; corner < 3; corner++) {
                        let vertex = 3 * i + corner;
                        setVertex(vertex, V(pixel_corner(i, corner), vertex));
                    }
                    setPrimitiveIndices(i, vec3(3 * i, 3 * i + 1, 3 * i + 2));
                    setPrimitive(i, P(i));
                }
                @fragment
                fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {
                    return vec4(p.id, v.id, 0, 1);
                }",
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        output.assert_pixels(|x, y| {
            let i = y * SIZE + x;
            if i < 85 {
                [i, 3 * i, 0, 1]
            } else {
                [0; 4]
            }
        });
    });

/// B04
#[apply(gpu_test!)]
pub static MESH_LINES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) id: u32,
                }
                struct P { @location(1) @interpolate(per_primitive) id: u32 }
                @mesh(lines) @vertices(64, V) @primitives(64, P) @workgroup_size(64)
                fn ms_ring(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(64, 64);
                    setVertex(i, V(ring(i, 64), i));
                    setPrimitiveIndices(i, vec2(i, (i + 32) % 64));
                    setPrimitive(i, P(i));
                }
                // Through the centers of the eighth row. lavapipe 26.2.6 draws lines wrongly
                // if they need clipping, also with shaders from glslang.
                @mesh(lines) @vertices(2, V) @primitives(1, P) @workgroup_size(1)
                fn ms_row() {
                    setMeshOutputs(2, 1);
                    setVertex(0, V(vec4(-1.0, 0.0625, 0.5, 1.0), 0));
                    setVertex(1, V(vec4(1.0, 0.0625, 0.5, 1.0), 1));
                    setPrimitiveIndices(0, vec2(0, 1));
                    setPrimitive(0, P(5));
                }
                @fragment
                fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {
                    atomicStore(&records[p.id][1], v.id);
                    atomicAdd(&records[p.id][0], 1);
                    return vec4(p.id, 0, 0, 1);
                }",
            topology: wgpu::PrimitiveTopology::LineList,
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_ring"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        for i in 0..64 {
            output.assert_record(i, &[i as u32]);
        }
        output.assert_no_records_from(64);

        let draw = Draw::new(Geometry::mesh("ms_row"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        output.assert_pixels(|_, y| if y == 7 { [5, 0, 0, 1] } else { [0; 4] });
    });

/// B05
#[apply(gpu_test!)]
pub static MESH_POINTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::EXPERIMENTAL_MESH_SHADER_POINTS))
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat) id: u32,
                }
                struct P { @location(1) @interpolate(per_primitive) id: u32 }
                @mesh(points) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(256, 256);
                    for (var i = lid; i < 256; i += 128) {
                        setVertex(i, V(pixel(i, vec2(0.0)), i));
                        setPrimitiveIndices(i, 255 - i);
                        setPrimitive(i, P(i));
                    }
                }
                @fragment
                fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {
                    atomicStore(&records[p.id][1], v.id);
                    atomicAdd(&records[p.id][0], 1);
                    return vec4(v.id, p.id, 0, 1);
                }",
            topology: wgpu::PrimitiveTopology::PointList,
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        output.assert_pixels(|x, y| {
            let i = y * SIZE + x;
            [i, 255 - i, 0, 1]
        });
        for i in 0..256 {
            assert_eq!(output.records[i][..2], [1, 255 - i as u32]);
        }
    });

/// B06
#[apply(gpu_test!)]
pub static MESH_NO_PRIMITIVE_TYPE: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) id: u32,
                }
                @mesh(triangles) @vertices(256, V) @primitives(256) @workgroup_size(128)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(256, 256);
                    for (var i = lid; i < 256; i += 128) {
                        setVertex(i, V(ring(i, 256), i));
                        setPrimitiveIndices(i, vec3(
                            i, ring_corner(i, 1, 256), ring_corner(i, 2, 256)));
                    }
                }
                @fragment
                fn fs_main(v: V) -> @location(0) vec4<u32> {
                    atomicStore(&records[v.id][1], ~v.id);
                    atomicAdd(&records[v.id][0], 1);
                    return vec4(1);
                }",
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        for i in 0..256 {
            output.assert_record(i, &[!(i as u32)]);
        }
    });

/// `set_primitive` must cull odd primitives, and give the others the index `1000 - i`.
async fn check_primitive_built_ins(ctx: &TestingContext, set_primitive: &str) {
    let source = format!(
        "
        struct V {{
            @builtin(position) position: vec4<f32>,
            @location(0) @interpolate(flat, first) id: u32,
        }}
        struct P {{
            @builtin(cull_primitive) cull: bool,
            @builtin(primitive_index) index: u32,
        }}
        @mesh(triangles) @vertices(64, V) @primitives(64, P) @workgroup_size(64)
        fn ms_main(@builtin(local_invocation_index) i: u32) {{
            setMeshOutputs(64, 64);
            setVertex(i, V(ring(i, 64), i));
            setPrimitiveIndices(i, vec3(i, ring_corner(i, 1, 64), ring_corner(i, 2, 64)));
            {set_primitive}
        }}
        @fragment
        fn fs_main(v: V, @builtin(primitive_index) index: u32) -> @location(0) vec4<u32> {{
            atomicStore(&records[v.id][1], index);
            atomicAdd(&records[v.id][0], 1);
            return vec4(1);
        }}"
    );
    let program = Program {
        enables: "enable primitive_index;",
        source: &source,
        ..Default::default()
    };
    let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
    let output = render(ctx, &program, &[draw]).await;
    for i in 0..64 {
        if i % 2 == 0 {
            output.assert_record(i, &[1000 - i as u32]);
        } else {
            output.assert_no_record(i);
        }
    }
    output.assert_no_records_from(64);
}

/// B07
#[apply(gpu_test!)]
pub static MESH_PRIMITIVE_BUILT_INS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::PRIMITIVE_INDEX))
    .run_async(|ctx| async move {
        let set_primitive = "
            if (i & 1) == 1 {
                setPrimitive(i, P(true, 1000 - i));
            } else {
                setPrimitive(i, P(false, 1000 - i));
            }";
        check_primitive_built_ins(&ctx, set_primitive).await;
    });

/// B07 with a computed `cull_primitive`
#[apply(gpu_test!)]
pub static MESH_COMPUTED_CULL_PRIMITIVE: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(
        mesh_params()
            .features(wgpu::Features::PRIMITIVE_INDEX)
            // lavapipe 26.2.6 only handles constants, also with shaders from glslang.
            // On aarch64 it reads garbage. On x86_64 LLVM aborts the process with
            // "Cannot emit physreg copy instruction".
            .skip(FailureCase::llvmpipe()),
    )
    .run_async(|ctx| async move {
        check_primitive_built_ins(&ctx, "setPrimitive(i, P((i & 1) == 1, 1000 - i));").await;
    });

/// Pass a value of each type from every vertex and primitive to the fragment shader.
async fn check_attribute_types(ctx: &TestingContext, enables: &str, scalars: &[&str]) {
    for &scalar in scalars {
        for size in 1..=4usize {
            let ty = match size {
                1 => scalar.to_string(),
                _ => format!("vec{size}<{scalar}>"),
            };
            // All of these are exact, also in `f16`.
            let value = |i: u32, component: usize| {
                let value = (i * 4) as i32 + component as i32;
                match scalar {
                    "u32" => value as u32,
                    "i32" => (-value) as u32,
                    _ => (value as f32 * -0.25).to_bits(),
                }
            };
            let components = (0..size)
                .map(|component| {
                    let value = format!("(i * 4 + {component})");
                    match scalar {
                        "u32" => value,
                        "i32" => format!("-i32{value}"),
                        _ => format!("{scalar}{value} * -0.25"),
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            let stores = (0..size)
                .flat_map(|component| {
                    let accessor = match size {
                        1 => String::new(),
                        _ => format!("[{component}]"),
                    };
                    [("v", 1), ("p", 5)].map(|(name, offset)| {
                        let word = offset + component;
                        let value = match scalar {
                            "f16" => format!("f32({name}.value{accessor})"),
                            _ => format!("{name}.value{accessor}"),
                        };
                        format!("atomicStore(&records[p.id][{word}], bitcast<u32>({value}));\n")
                    })
                })
                .collect::<String>();
            let source = format!(
                "
                struct V {{
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) value: {ty},
                }}
                struct P {{
                    @location(1) @interpolate(per_primitive) id: u32,
                    @location(2) @interpolate(per_primitive) value: {ty},
                }}
                fn make(i: u32) -> {ty} {{ return {ty}({components}); }}
                @mesh(triangles) @vertices(64, V) @primitives(64, P) @workgroup_size(64)
                fn ms_main(@builtin(local_invocation_index) i: u32) {{
                    setMeshOutputs(64, 64);
                    setVertex(i, V(ring(i, 64), make(i)));
                    setPrimitiveIndices(i, vec3(
                        i, ring_corner(i, 1, 64), ring_corner(i, 2, 64)));
                    setPrimitive(i, P(i, make(i + 64)));
                }}
                @fragment
                fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {{
                    {stores}
                    atomicAdd(&records[p.id][0], 1);
                    return vec4(1);
                }}"
            );
            let program = Program {
                enables,
                source: &source,
                ..Default::default()
            };
            let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
            let output = render(ctx, &program, &[draw]).await;
            for i in 0..64 {
                let record = &output.records[i as usize];
                assert!(record[0] > 0, "{ty} {i}");
                for component in 0..size {
                    assert_eq!(record[1 + component], value(i, component), "{ty} {i}");
                    assert_eq!(record[5 + component], value(i + 64, component), "{ty} {i}");
                }
            }
        }
    }
}

/// B08
#[apply(gpu_test!)]
pub static MESH_ATTRIBUTE_TYPES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        check_attribute_types(&ctx, "", &["f32", "i32", "u32"]).await;
    });

/// B08 for `f16`
#[apply(gpu_test!)]
pub static MESH_ATTRIBUTE_TYPES_F16: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::SHADER_F16))
    .run_async(|ctx| async move {
        check_attribute_types(&ctx, "enable f16;", &["f16"]).await;
    });

/// B09
#[apply(gpu_test!)]
pub static MESH_INTERPOLATION: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().downlevel_flags(wgpu::DownlevelFlags::LINEAR_INTERPOLATION))
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) perspective: vec2<f32>,
                    @location(1) @interpolate(linear) linear: vec2<f32>,
                }
                fn vertex(i: u32) -> V {
                    let position = ring(i, 3);
                    let w = f32(1u << i);
                    let value = vec2(f32(i == 1), f32(i == 2)) + 0.25;
                    return V(position * w, value, value);
                }
                @vertex
                fn vs_main(@builtin(vertex_index) i: u32) -> V {
                    return vertex(i);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1) @workgroup_size(3)
                fn ms_main(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(3, 1);
                    setVertex(i, vertex(i));
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                }
                @fragment
                fn fs_main(v: V) -> @location(0) vec4<f32> {
                    return vec4(v.perspective, v.linear);
                }",
            format: wgpu::TextureFormat::Rgba32Float,
            ..Default::default()
        };
        let vertices = Geometry::Vertices {
            entry_point: "vs_main",
            count: 3,
        };
        let mut images = Vec::new();
        for geometry in [vertices, Geometry::mesh("ms_main")] {
            let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
            let pixels = output.pixels.iter();
            images.push(pixels.map(|p| p.map(f32::from_bits)).collect::<Vec<_>>());
        }
        let mut max_difference = 0f32;
        for (expected, pixel) in images[0].iter().zip(&images[1]) {
            for (a, b) in expected.iter().zip(pixel) {
                assert!((a - b).abs() < 1e-4, "{expected:?} {pixel:?}");
            }
            max_difference = max_difference.max((pixel[0] - pixel[2]).abs());
        }
        // The two kinds of interpolation differ.
        assert!(max_difference > 0.1);
    });

/// B10
#[apply(gpu_test!)]
pub static MESH_PAYLOAD: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct Payload { id: u32, words: array<u32, 1024> }
                struct V { @builtin(position) position: vec4<f32> }
                struct P { @location(0) @interpolate(per_primitive) data: vec3<u32> }
                var<task_payload> payload: Payload;

                fn word(id: u32, i: u32) -> u32 { return (id * 1024 + i) * 2654435761u; }

                @task @payload(payload) @workgroup_size(64)
                fn ts_main(
                    @builtin(workgroup_id) workgroup: vec3<u32>,
                    @builtin(local_invocation_index) lid: u32,
                ) {
                    let id = workgroup.x + 4 * workgroup.y + 16 * workgroup.z;
                    if lid == 63 { payload.id = id; }
                    for (var i = lid; i < 1024; i += 64) {
                        payload.words[i] = word(id, i);
                    }
                    emitMeshTasks(2, 1, 1);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload)
                @workgroup_size(1)
                fn ms_main(@builtin(workgroup_id) workgroup: vec3<u32>) {
                    setMeshOutputs(3, 1);
                    var wrong = 0u;
                    for (var i = 0u; i < 1024; i++) {
                        wrong += u32(payload.words[i] != word(payload.id, i));
                    }
                    for (var i = 0u; i < 3; i++) { setVertex(i, V(fullscreen(i))); }
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                    setPrimitive(0, P(vec3(payload.id * 2 + workgroup.x, wrong, payload.id)));
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    atomicStore(&records[p.data.x][1], p.data.y);
                    atomicStore(&records[p.data.x][2], p.data.z);
                    atomicAdd(&records[p.data.x][0], 1);
                    return vec4(1);
                }",
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_main",
            grid: [4; 3],
        };
        let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
        for i in 0..128 {
            assert_eq!(output.records[i][..3], [SIZE * SIZE, 0, i as u32 / 2]);
        }
        output.assert_no_records_from(128);
    });

/// B11
#[apply(gpu_test!)]
pub static MESH_PAYLOAD_STARTS_ZEROED: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P {
                    @location(0) @interpolate(per_primitive) id: u32,
                    @location(1) @interpolate(per_primitive) words: vec4<u32>,
                }
                var<task_payload> payload: array<vec4<u32>, 16>;

                @task @payload(payload) @workgroup_size(16)
                fn ts_dirty(@builtin(local_invocation_index) i: u32) {
                    payload[i] = vec4(0xDEADBEEF);
                    emitMeshTasks(1, 1, 1);
                }
                @task @payload(payload) @workgroup_size(16)
                fn ts_one(@builtin(local_invocation_index) i: u32) {
                    if i == 7 { payload[0].w = 7; }
                    emitMeshTasks(1, 1, 1);
                }
                @task @payload(payload) @workgroup_size(16)
                fn ts_none() {
                    emitMeshTasks(1, 1, 1);
                }
                @mesh(triangles) @vertices(3, V) @primitives(16, P) @payload(payload)
                @workgroup_size(16)
                fn ms_main(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(3, 16);
                    if i < 3 { setVertex(i, V(fullscreen(i))); }
                    setPrimitiveIndices(i, vec3(0, 1, 2));
                    setPrimitive(i, P(i, payload[i]));
                }
                @fragment
                fn fs_dirty(p: P) -> @location(0) vec4<u32> {
                    return p.words;
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    for (var i = 0u; i < 4; i++) {
                        atomicStore(&records[p.id][1 + i], p.words[i]);
                    }
                    atomicAdd(&records[p.id][0], 1);
                    return vec4(1);
                }",
            ..Default::default()
        };
        for (task, first_words) in [("ts_one", [0, 0, 0, 7]), ("ts_none", [0; 4])] {
            let draw = |task, fragment, count| {
                let geometry = Geometry::Mesh {
                    task: Some(task),
                    mesh: "ms_main",
                    grid: [count, 1, 1],
                };
                Draw::new(geometry, fragment)
            };
            // On an M3, leftovers only showed up with this many workgroups.
            let draws = [
                draw("ts_dirty", "fs_dirty", 4096),
                draw(task, "fs_main", 256),
            ];
            let output = render(&ctx, &program, &draws).await;
            output.assert_record(0, &first_words);
            for i in 1..16 {
                output.assert_record(i, &[0; 4]);
            }
        }
    });

/// B12
#[apply(gpu_test!)]
pub static MESH_ORDER: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P { @location(0) @interpolate(per_primitive) id: u32 }
                var<task_payload> payload: u32;

                @mesh(triangles) @vertices(3, V) @primitives(85, P) @workgroup_size(85)
                fn ms_many(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(3, 85);
                    if i < 3 { setVertex(i, V(fullscreen(i))); }
                    setPrimitiveIndices(i, vec3(0, 1, 2));
                    setPrimitive(i, P(i));
                }

                fn output(id: u32) {
                    for (var i = 0u; i < 3; i++) { setVertex(i, V(fullscreen(i))); }
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                    setPrimitive(0, P(id));
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
                fn ms_one(@builtin(workgroup_id) workgroup: vec3<u32>) {
                    setMeshOutputs(3, 1);
                    output(params.x + workgroup.x);
                }
                @task @payload(payload) @workgroup_size(1)
                fn ts_main(@builtin(workgroup_id) workgroup: vec3<u32>) {
                    payload = workgroup.x;
                    emitMeshTasks(1, 1, 1);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload)
                @workgroup_size(1)
                fn ms_task() {
                    setMeshOutputs(3, 1);
                    output(payload);
                }

                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    return vec4(p.id, 0, 0, 1);
                }",
            ..Default::default()
        };
        let assert_last = |output: Output, id| output.assert_pixels(|_, _| [id, 0, 0, 1]);

        let draw = Draw::new(Geometry::mesh("ms_many"), "fs_main");
        assert_last(render(&ctx, &program, &[draw]).await, 84);

        let workgroups = Geometry::Mesh {
            task: None,
            mesh: "ms_one",
            grid: [1000, 1, 1],
        };
        let draw = Draw::new(workgroups, "fs_main");
        assert_last(render(&ctx, &program, &[draw]).await, 999);

        let task_workgroups = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_task",
            grid: [1000, 1, 1],
        };
        let draw = Draw::new(task_workgroups, "fs_main");
        assert_last(render(&ctx, &program, &[draw]).await, 999);

        let draws = [5, 3].map(|id| Draw {
            params: [id, 0, 0, 0],
            ..Draw::new(Geometry::mesh("ms_one"), "fs_main")
        });
        assert_last(render(&ctx, &program, &draws).await, 3);
    });

/// B13
#[apply(gpu_test!)]
pub static MESH_CLIP_DISTANCES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::CLIP_DISTANCES))
    .run_async(|ctx| async move {
        let program = Program {
            enables: "enable clip_distances;",
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @builtin(clip_distances) clip: array<f32, 2>,
                }
                @mesh(triangles) @vertices(3, V) @primitives(1) @workgroup_size(3)
                fn ms_main(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(3, 1);
                    var v: V;
                    v.position = fullscreen(i);
                    v.clip[0] = 1.0;
                    v.clip[1] = v.position.x;
                    setVertex(i, v);
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                }
                @fragment
                fn fs_main() -> @location(0) vec4<u32> { return vec4(1); }",
            ..Default::default()
        };
        let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
        let output = render(&ctx, &program, &[draw]).await;
        output.assert_pixels(|x, _| [u32::from(x >= SIZE / 2); 4]);
    });

/// B14
#[apply(gpu_test!)]
pub static MESH_UNREAD_OUTPUTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::PRIMITIVE_INDEX))
    .run_async(|ctx| async move {
        let program = Program {
            enables: "enable primitive_index;",
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) a: vec4<f32>,
                    @location(2) @interpolate(flat) b: vec2<u32>,
                }
                struct P {
                    @builtin(primitive_index) index: u32,
                    @location(1) @interpolate(per_primitive) c: vec2<u32>,
                    @location(3) @interpolate(per_primitive) d: vec4<f32>,
                }
                @mesh(triangles) @vertices(192, V) @primitives(64, P) @workgroup_size(64)
                fn ms_main(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(192, 64);
                    for (var corner = 0u; corner < 3; corner++) {
                        let v = V(pixel_corner(i, corner), vec4(9.0), vec2(8));
                        setVertex(3 * i + corner, v);
                    }
                    setPrimitiveIndices(i, vec3(3 * i, 3 * i + 1, 3 * i + 2));
                    setPrimitive(i, P(500 + i, vec2(i, i * i), vec4(7.0)));
                }
                @fragment
                fn fs_location(
                    @location(1) @interpolate(per_primitive) c: vec2<u32>,
                ) -> @location(0) vec4<u32> {
                    return vec4(c, 0, 1);
                }
                @fragment
                fn fs_index(@builtin(primitive_index) index: u32) -> @location(0) vec4<u32> {
                    return vec4(index, 0, 0, 1);
                }",
            ..Default::default()
        };
        for fragment in ["fs_location", "fs_index"] {
            let draw = Draw::new(Geometry::mesh("ms_main"), fragment);
            let output = render(&ctx, &program, &[draw]).await;
            output.assert_pixels(|x, y| {
                let i = y * SIZE + x;
                match fragment {
                    _ if i >= 64 => [0; 4],
                    "fs_location" => [i, i * i, 0, 1],
                    _ => [500 + i, 0, 0, 1],
                }
            });
        }
    });
