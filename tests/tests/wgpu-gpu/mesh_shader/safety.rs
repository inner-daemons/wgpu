//! X05 and X06 of `docs/mesh-shader-rework-tests.md`

use wgpu::ShaderRuntimeChecks;
use wgpu_test::{apply, gpu_test, GpuTestConfiguration, GpuTestInitializer};

use super::{
    basic::check_ring,
    harness::{mesh_params, render, Draw, Geometry, Program, UNWRITTEN},
};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_CHECKS_OFF,
        MESH_OUT_OF_RANGE_ELEMENTS,
        MESH_OUT_OF_RANGE_INDICES,
        MESH_UNWRITTEN_ATTRIBUTES,
    ]);
}

const NO_OUTPUT_CHECKS: ShaderRuntimeChecks = ShaderRuntimeChecks {
    mesh_shader_output_checks: false,
    ..ShaderRuntimeChecks::checked()
};
const NO_ZERO_INIT: ShaderRuntimeChecks = ShaderRuntimeChecks {
    mesh_shader_output_zero_init: false,
    ..ShaderRuntimeChecks::checked()
};
const NO_TASK_CHECKS: ShaderRuntimeChecks = ShaderRuntimeChecks {
    task_shader_dispatch_tracking: false,
    ..ShaderRuntimeChecks::checked()
};

/// X05. The shader doesn't depend on any check.
#[apply(gpu_test!)]
pub static MESH_CHECKS_OFF: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        for checks in [
            ShaderRuntimeChecks::checked(),
            NO_OUTPUT_CHECKS,
            NO_ZERO_INIT,
            NO_TASK_CHECKS,
            ShaderRuntimeChecks {
                // A bug must not hang the GPU.
                force_loop_bounding: true,
                ..ShaderRuntimeChecks::unchecked()
            },
        ] {
            for has_task in [false, true] {
                check_ring(&ctx, checks, has_task, [64, 124], 1).await;
            }
        }
    });

/// X06 and O14. All elements in range are written, so nothing depends on zeroing.
#[apply(gpu_test!)]
pub static MESH_OUT_OF_RANGE_ELEMENTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = |checks| Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) data: u32,
                }
                struct P {
                    @location(1) @interpolate(per_primitive) id: u32,
                    @location(2) @interpolate(per_primitive) data: u32,
                }
                fn output(i: u32, id: u32, data: u32) {
                    setVertex(i, V(ring(i, 6), data));
                    setPrimitiveIndices(i, vec3(i, i + 2, i + 4) % 6);
                    setPrimitive(i, P(id, data));
                }
                @mesh(triangles) @vertices(64, V) @primitives(64, P) @workgroup_size(6)
                fn ms_main(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(6, 6);
                    output(i, i, 100 + i);
                    for (var k = 0u; k < 4; k++) { output(params[k], 200, 200); }
                    output(params.x - 7, 200, 200);
                }
                @fragment
                fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {
                    atomicStore(&records[p.id][1], v.data);
                    atomicStore(&records[p.id][2], p.data);
                    atomicAdd(&records[p.id][0], 1);
                    return vec4(1);
                }",
            checks,
            ..Default::default()
        };
        for checks in [ShaderRuntimeChecks::checked(), NO_ZERO_INIT] {
            let draw = Draw {
                // The last index is `u32::MAX`.
                params: [6, 255, 256, 1000],
                ..Draw::new(Geometry::mesh("ms_main"), "fs_main")
            };
            let output = render(&ctx, &program(checks), &[draw]).await;
            for i in 0..6 {
                output.assert_record(i, &[100 + i as u32; 2]);
            }
            output.assert_no_records_from(6);
        }
    });

/// X06 and O15
#[apply(gpu_test!)]
pub static MESH_OUT_OF_RANGE_INDICES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = |checks| Program {
            source: "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) data: u32,
                }
                struct P { @location(1) @interpolate(per_primitive) id: u32 }
                @mesh(triangles) @vertices(64, V) @primitives(8, P) @workgroup_size(4)
                fn ms_main(@builtin(local_invocation_index) i: u32) {
                    setMeshOutputs(3, 8);
                    if i < 3 { setVertex(i, V(ring(i, 3), i)); }
                    setPrimitiveIndices(i, vec3(0, 1, params[i]));
                    setPrimitive(i, P(i));
                    setPrimitiveIndices(i + 4, vec3(params[i], 0, 1));
                    setPrimitive(i + 4, P(i + 4));
                }
                @fragment
                fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {
                    atomicStore(&records[p.id][1], v.data);
                    atomicAdd(&records[p.id][0], 1);
                    return vec4(1);
                }",
            checks,
            ..Default::default()
        };
        for checks in [ShaderRuntimeChecks::checked(), NO_ZERO_INIT] {
            let draw = Draw {
                params: [2, 3, 200, u32::MAX],
                ..Draw::new(Geometry::mesh("ms_main"), "fs_main")
            };
            let output = render(&ctx, &program(checks), &[draw]).await;
            for i in 0..8 {
                output.assert_record(i, &[if i < 4 { 0 } else { 2 }]);
                // The same triangle as the one with valid indices
                assert_eq!(output.records[i][0], output.records[0][0]);
            }
            output.assert_no_records_from(8);
        }
    });

/// O05, X06 and X07. The first draw leaves other values behind. All indices are valid.
#[apply(gpu_test!)]
pub static MESH_UNWRITTEN_ATTRIBUTES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        const SOURCE: &str = "
                struct V {
                    @builtin(position) position: vec4<f32>,
                    @location(0) @interpolate(flat, first) id: u32,
                }
                struct P {
                    @builtin(cull_primitive) cull: bool,
                    @location(1) @interpolate(per_primitive) a: vec4<u32>,
                    @location(2) @interpolate(per_primitive) b: vec4<f32>,
                }
                struct PrimitiveInput {
                    @location(1) @interpolate(per_primitive) a: vec4<u32>,
                    @location(2) @interpolate(per_primitive) b: vec4<f32>,
                }
                fn triangle(i: u32) -> vec3<u32> {
                    return vec3(i, ring_corner(i, 1, MAX), ring_corner(i, 2, MAX));
                }
                @mesh(triangles) @vertices(MAX, V) @primitives(MAX, P) @workgroup_size(128)
                fn ms_dirty(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(MAX, MAX);
                    for (var i = lid; i < MAX; i += 128) {
                        setVertex(i, V(ring(i, MAX), 0xDEADBEEF));
                        setPrimitiveIndices(i, vec3(MAX - 1));
                        setPrimitive(i, P(true, vec4(0xDEADBEEF), vec4(1e30)));
                    }
                }
                @mesh(triangles) @vertices(MAX, V) @primitives(MAX, P) @workgroup_size(128)
                fn ms_main(@builtin(local_invocation_index) lid: u32) {
                    setMeshOutputs(MAX, MAX);
                    for (var i = lid; i < MAX; i += 128) {
                        setVertex(i, V(ring(i, MAX), i));
                        setPrimitiveIndices(i, triangle(i));
                        if (i & 1) == 0 {
                            setPrimitive(i, P(false, vec4(i + 1), vec4(1.0)));
                        }
                    }
                }
                @fragment
                fn fs_dirty(p: PrimitiveInput) -> @location(0) vec4<u32> {
                    return p.a + vec4<u32>(p.b);
                }
                @fragment
                fn fs_main(v: V, p: PrimitiveInput) -> @location(0) vec4<u32> {
                    // Several workgroups draw this primitive.
                    if (v.id & 1) == 1 && (any(p.a != vec4(0)) || any(p.b != vec4(0.0))) {
                        atomicStore(&records[v.id][9], 1);
                    }
                    for (var i = 0u; i < 4; i++) {
                        atomicStore(&records[v.id][1 + i], p.a[i]);
                        atomicStore(&records[v.id][5 + i], bitcast<u32>(p.b[i]));
                    }
                    atomicAdd(&records[v.id][0], 1);
                    return vec4(1);
                }";
        // With at most 128 elements, each invocation zeroes one instead of looping.
        for max in [256, 128] {
            let source = format!("const MAX = {max}u;\n{SOURCE}");
            let program = |checks, zero_initialize_workgroup_memory| Program {
                source: &source,
                checks,
                zero_initialize_workgroup_memory,
                ..Default::default()
            };
            // On an M3, leftovers only showed up with this many workgroups.
            for (dirty_workgroups, workgroups) in [(16, 1), (1000, 64)] {
                let geometry = |mesh, count| Geometry::Mesh {
                    task: None,
                    mesh,
                    grid: [count, 1, 1],
                };
                let draws = [
                    Draw::new(geometry("ms_dirty", dirty_workgroups), "fs_dirty"),
                    Draw::new(geometry("ms_main", workgroups), "fs_main"),
                ];
                for (checks, zero_initialize_workgroup_memory) in [
                    (ShaderRuntimeChecks::checked(), true),
                    (ShaderRuntimeChecks::checked(), false),
                    (NO_OUTPUT_CHECKS, true),
                ] {
                    let program = program(checks, zero_initialize_workgroup_memory);
                    let output = render(&ctx, &program, &draws).await;
                    for i in 0..max {
                        let (a, b) = match i % 2 {
                            0 => (i as u32 + 1, 1f32.to_bits()),
                            _ => (0, 0),
                        };
                        output.assert_record(i, &[a, a, a, a, b, b, b, b, UNWRITTEN]);
                    }
                }
            }
        }
    });
