//! O09 and O11 of `docs/mesh-shader-rework-tests.md`, and subgroup operations

use wgpu::ShaderRuntimeChecks;
use wgpu_test::{apply, gpu_test, FailureCase, GpuTestConfiguration, GpuTestInitializer};

use super::harness::{mesh_params, render, Draw, Geometry, Program, UNWRITTEN};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_OUTPUT_ORDER,
        MESH_RACING_OUTPUTS,
        MESH_WORKGROUP_MEMORY_STARTS_ZEROED,
        MESH_SUBGROUPS,
    ]);
}

const NO_ZERO_INIT: ShaderRuntimeChecks = ShaderRuntimeChecks {
    mesh_shader_output_zero_init: false,
    ..ShaderRuntimeChecks::checked()
};

/// O09. Another invocation than the one that zeroes an element writes it. Without
/// zero-initialization, no barrier separates these writes from setting the counts, which
/// Metal only does in the first invocation. Delaying it makes the others write before that.
#[apply(gpu_test!)]
pub static MESH_OUTPUT_ORDER: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        for size in [2, 64, 128] {
            let source = format!(
                "
                struct V {{
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) data: vec2<u32>,
                }}
                struct P {{
                    @location(1) @interpolate(per_primitive) data: vec2<u32>,
                    @location(2) @interpolate(per_primitive) early: u32,
                }}
                var<workgroup> written: atomic<u32>;

                @mesh(triangles) @vertices(128, V) @primitives(128, P) @workgroup_size({size})
                fn ms_main(
                    @builtin(local_invocation_index) lid: u32,
                    @builtin(workgroup_id) id: vec3<u32>,
                ) {{
                    var early = 0u;
                    if lid == 0 {{
                        for (var i = 0u; i < params.x; i++) {{ early += atomicLoad(&written); }}
                    }}
                    setMeshOutputs(128, 128);
                    for (var k = lid; k < 128; k += {size}) {{
                        let i = (k + 127) % 128;
                        let data = vec2(i, i + 1 + 128 * id.x);
                        setVertex(i, V(ring(i, 128), data));
                        setPrimitiveIndices(i, vec3(
                            i, ring_corner(i, 1, 128), ring_corner(i, 2, 128)));
                        setPrimitive(i, P(data, early));
                    }}
                    atomicAdd(&written, 1);
                }}
                @fragment
                fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {{
                    let i = p.data.x;
                    if any(v.data != p.data) || p.data.y % 128 != (i + 1) % 128 || p.data.y == 0 {{
                        atomicStore(&records[i][1], p.data.y);
                    }}
                    if p.early > 0 {{ atomicStore(&records[i][2], p.early); }}
                    atomicAdd(&records[i][0], 1);
                    return vec4(1);
                }}"
            );
            for checks in [ShaderRuntimeChecks::checked(), NO_ZERO_INIT] {
                for delay in [0, 200] {
                    let program = Program {
                        source: &source,
                        checks,
                        ..Default::default()
                    };
                    let draw = |count| Draw {
                        params: [delay, 0, 0, 0],
                        ..Draw::new(
                            Geometry::Mesh {
                                task: None,
                                mesh: "ms_main",
                                grid: [count, 1, 1],
                            },
                            "fs_main",
                        )
                    };
                    let one = render(&ctx, &program, &[draw(1)]).await;
                    let many = render(&ctx, &program, &[draw(1000)]).await;
                    let context = format!(
                        "size {size}, zero-init {}, delay {delay}",
                        checks.mesh_shader_output_zero_init
                    );
                    for i in 0..128 {
                        let [hits, wrong, ..] = many.records[i];
                        assert!(one.records[i][0] > 0, "{context}, element {i}");
                        assert_eq!(hits, 1000 * one.records[i][0], "{context}, element {i}");
                        assert_eq!(wrong, UNWRITTEN, "{context}, element {i}");
                    }
                    many.assert_no_records_from(128);
                    // Primitive 127 is the first that the first invocation writes.
                    let early = many.records[127][2] != UNWRITTEN;
                    println!("{context}: others wrote before the first invocation: {early}");
                }
            }
        }
    });

/// O11
#[apply(gpu_test!)]
pub static MESH_RACING_OUTPUTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        for checks in [ShaderRuntimeChecks::checked(), NO_ZERO_INIT] {
            let program = Program {
                source: "
                    struct V {
                        @builtin(position) position: vec4<f32>,
                        @location(0) @interpolate(flat, first) a: vec4<u32>,
                        @location(1) @interpolate(flat, first) b: vec4<u32>,
                    }
                    struct P {
                        @location(2) @interpolate(per_primitive) a: vec4<u32>,
                        @location(3) @interpolate(per_primitive) b: vec4<u32>,
                    }
                    fn value(lid: u32) -> vec4<u32> {
                        return lid * 8 + vec4(1, 2, 3, 4);
                    }
                    @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(128)
                    fn ms_main(
                        @builtin(local_invocation_index) lid: u32,
                        @builtin(workgroup_id) id: vec3<u32>,
                    ) {
                        setMeshOutputs(3, 1);
                        for (var i = 0u; i < 3; i++) {
                            let corner = pixel_corner(id.x % 256, i);
                            setVertex(i, V(corner, value(lid), value(lid) + 4));
                        }
                        // The corners are the same, whatever invocation wins.
                        setPrimitiveIndices(0, vec3(0, 1, 2));
                        setPrimitive(0, P(value(lid), value(lid) + 4));
                    }
                    @fragment
                    fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {
                        var values = array(v.a, v.b, p.a, p.b);
                        var wrong = 0u;
                        var mixed = 0u;
                        for (var i = 0u; i < 4; i++) {
                            let first = vec4(1u, 2u, 3u, 4u) + 4 * (i % 2);
                            let writer = (values[i] - first) / 8;
                            wrong += u32(any(writer * 8 + first != values[i]));
                            wrong += u32(any(writer >= vec4(128u)));
                            mixed += u32(any(writer != values[i & 2].xxxx / 8));
                        }
                        return vec4(1, wrong, mixed, values[2].x / 8);
                    }",
                checks,
                ..Default::default()
            };
            let geometry = Geometry::Mesh {
                task: None,
                mesh: "ms_main",
                grid: [256, 1, 1],
            };
            let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
            let mut writers = std::collections::BTreeMap::new();
            for (i, &[drawn, wrong, mixed, writer]) in output.pixels.iter().enumerate() {
                assert_eq!([drawn, wrong], [1, 0], "workgroup {i}: {writer}, {mixed}");
                *writers.entry((writer, mixed > 0)).or_insert(0) += 1;
            }
            println!("(winning invocation, mixed): workgroups {writers:?}");
        }
    });

/// Every workgroup leaves other values behind.
#[apply(gpu_test!)]
pub static MESH_WORKGROUP_MEMORY_STARTS_ZEROED: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(
        // `llvmpipe_draw_mesh_tasks` in Mesa doesn't zero this memory, unlike its code for compute
        // shaders. Read in Mesa's source, and seen with 26.2.6.
        mesh_params()
            .expect_fail(FailureCase::llvmpipe().panic("assertion `left == right` failed")),
    )
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P { @location(0) @interpolate(per_primitive) wrong: vec2<u32> }
                var<task_payload> payload: u32;
                var<workgroup> words: array<u32, 256>;
                var<workgroup> wrong: atomic<u32>;

                fn count_wrong(lid: u32) {
                    var count = 0u;
                    for (var i = lid; i < 256; i += 64) { count += u32(words[i] != 0); }
                    workgroupBarrier();
                    for (var i = lid; i < 256; i += 64) { words[i] = 0xDEADBEEF; }
                    atomicAdd(&wrong, count);
                    workgroupBarrier();
                }
                @task @payload(payload) @workgroup_size(64)
                fn ts_main(@builtin(local_invocation_index) lid: u32) {
                    count_wrong(lid);
                    if lid == 9 { payload = atomicLoad(&wrong); }
                    emitMeshTasks(4, 1, 1);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload)
                @workgroup_size(64)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(3, 1);
                    count_wrong(lid);
                    if lid < 3 { setVertex(lid, V(fullscreen(lid))); }
                    if lid == 9 {
                        setPrimitiveIndices(0, vec3(0, 1, 2));
                        setPrimitive(0, P(vec2(payload, atomicLoad(&wrong))));
                    }
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    if p.wrong.x != 0 { atomicStore(&records[0][1], p.wrong.x); }
                    if p.wrong.y != 0 { atomicStore(&records[0][2], p.wrong.y); }
                    atomicAdd(&records[0][0], 1);
                    return vec4(1);
                }",
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_main",
            grid: [256, 1, 1],
        };
        let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
        assert_eq!(
            output.records[0][..3],
            [4 * 256 * 256, UNWRITTEN, UNWRITTEN]
        );
    });

/// Metal's documentation only describes subgroup operations for compute and fragment shaders.
#[apply(gpu_test!)]
pub static MESH_SUBGROUPS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::SUBGROUP))
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P {
                    @location(0) @interpolate(per_primitive) task_result: vec4<u32>,
                    @location(1) @interpolate(per_primitive) mesh_result: vec4<u32>,
                }
                var<task_payload> payload: vec4<u32>;
                var<workgroup> sum: atomic<u32>;
                var<workgroup> subgroups: atomic<u32>;
                var<workgroup> wrong: atomic<u32>;

                fn test(lid: u32, id: u32, size: u32) {
                    // lavapipe doesn't zero workgroup memory.
                    atomicStore(&sum, 0);
                    atomicStore(&subgroups, 0);
                    atomicStore(&wrong, 0);
                    workgroupBarrier();
                    let total = subgroupAdd(lid + 1);
                    let count = subgroupAdd(1u);
                    let ballot = countOneBits(subgroupBallot(true));
                    let highest = subgroupMax(lid);
                    let before = subgroupExclusiveAdd(1u);
                    let first = subgroupBroadcastFirst(lid);
                    if before == 0 {
                        atomicAdd(&sum, total);
                        atomicAdd(&subgroups, count);
                        if first != lid { atomicAdd(&wrong, 1); }
                    }
                    let bits = ballot.x + ballot.y + ballot.z + ballot.w;
                    if bits != count || count > size || id >= size || before >= count
                        || highest < lid || first > highest {
                        atomicAdd(&wrong, 1);
                    }
                }

                @task @payload(payload) @workgroup_size(100)
                fn ts_main(
                    @builtin(local_invocation_index) lid: u32,
                    @builtin(subgroup_invocation_id) id: u32,
                    @builtin(subgroup_size) size: u32,
                ) {
                    test(lid, id, size);
                    workgroupBarrier();
                    if lid == 0 {
                        payload = vec4(
                            atomicLoad(&sum), atomicLoad(&subgroups), atomicLoad(&wrong), size);
                    }
                    emitMeshTasks(1, 1, 1);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload)
                @workgroup_size(100)
                fn ms_main(
                    @builtin(local_invocation_index) lid: u32,
                    @builtin(subgroup_invocation_id) id: u32,
                    @builtin(subgroup_size) size: u32,
                ) {
                    setMeshOutputs(3, 1);
                    test(lid, id, size);
                    workgroupBarrier();
                    if lid < 3 { setVertex(lid, V(fullscreen(lid))); }
                    if lid == 99 {
                        setPrimitiveIndices(0, vec3(0, 1, 2));
                        setPrimitive(0, P(payload, vec4(
                            atomicLoad(&sum), atomicLoad(&subgroups), atomicLoad(&wrong), size)));
                    }
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    atomicStore(&records[0][1], p.task_result.w);
                    atomicStore(&records[0][2], p.mesh_result.w);
                    let right = vec3(5050u, 100u, 0u);
                    return vec4(
                        u32(all(p.task_result.xyz == right)), u32(all(p.mesh_result.xyz == right)),
                        p.task_result.z, p.mesh_result.z);
                }",
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_main",
            grid: [1; 3],
        };
        let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
        output.assert_pixels(|_, _| [1, 1, 0, 0]);
        println!("subgroup sizes: {:?}", &output.records[0][1..3]);
    });
