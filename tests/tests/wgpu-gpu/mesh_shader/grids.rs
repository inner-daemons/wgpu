//! Group G of `docs/mesh-shader-rework-tests.md`, without indirect draws

use wgpu_test::{apply, gpu_test, GpuTestConfiguration, GpuTestInitializer, TestingContext};

use super::harness::{mesh_params, render, with_limits, Draw, Geometry, Output, Program};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_SMALL_GRIDS,
        MESH_EMPTY_GRIDS,
        MESH_LONG_GRIDS,
        MESH_EMITTED_GRIDS_OVER_LIMIT,
        MESH_RAISED_WORKGROUP_COUNT,
        MESH_LOWERED_WORKGROUP_COUNT,
        MESH_GRID_PER_TASK,
    ]);
}

/// G01. Every invocation checks its built-ins.
#[apply(gpu_test!)]
pub static MESH_SMALL_GRIDS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct Inputs {
                    @builtin(workgroup_id) id: vec3<u32>,
                    @builtin(num_workgroups) grid: vec3<u32>,
                    @builtin(global_invocation_id) global: vec3<u32>,
                    @builtin(local_invocation_id) local: vec3<u32>,
                    @builtin(local_invocation_index) lid: u32,
                }
                var<task_payload> payload: u32;

                fn log(in: Inputs) {
                    let size = vec3(3u, 2u, 4u);
                    if any(in.grid != params.xyz) || any(in.global != in.id * size + in.local)
                        || in.lid != in.local.x + 3 * (in.local.y + 2 * in.local.z) {
                        atomicStore(&records[255][1], in.lid);
                    }
                    let row = params.x * size.x;
                    log_run(in.global.x + row * (in.global.y + params.y * size.y * in.global.z));
                }

                @mesh(triangles) @vertices(3, V) @primitives(1) @workgroup_size(3, 2, 4)
                fn ms_main(in: Inputs) {
                    setMeshOutputs(0, 0);
                    log(in);
                }
                @task @payload(payload) @workgroup_size(3, 2, 4)
                fn ts_main(in: Inputs) {
                    log(in);
                    emitMeshTasks(0, 0, 0);
                }
                @task @payload(payload) @workgroup_size(1)
                fn ts_emit() { emitMeshTasks(params.x, params.y, params.z); }
                @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload)
                @workgroup_size(3, 2, 4)
                fn ms_task(in: Inputs) {
                    setMeshOutputs(0, 0);
                    log(in);
                }
                @fragment
                fn fs_main() -> @location(0) vec4<u32> { return vec4(1); }",
            ..Default::default()
        };
        for size in [[2, 3, 4], [5, 1, 3], [1, 7, 1]] {
            for (task, mesh, grid) in [
                (None, "ms_main", size),
                (Some("ts_main"), "ms_task", size),
                (Some("ts_emit"), "ms_task", [1; 3]),
            ] {
                println!("{size:?} with {task:?}");
                let draw = Draw {
                    params: [size[0], size[1], size[2], 0],
                    ..Draw::new(Geometry::Mesh { task, mesh, grid }, "fs_main")
                };
                let output = render(&ctx, &program, &[draw]).await;
                output.assert_runs(0..size.iter().product::<u32>() * 24);
                output.assert_pixels(|_, _| [0; 4]);
            }
        }
    });

/// Workgroups that log that they ran. `params.xyz` is the grid that `ts_emit` emits, and
/// `params.w` is where the log of this draw starts.
const LOGGING: &str = "
    struct V { @builtin(position) position: vec4<f32> }
    var<task_payload> payload: vec4<u32>;

    fn log(id: vec3<u32>, grid: vec3<u32>) {
        log_run(params.w + id.x + grid.x * (id.y + grid.y * id.z));
    }
    @mesh(triangles) @vertices(3, V) @primitives(1) @workgroup_size(1)
    fn ms_main(@builtin(workgroup_id) id: vec3<u32>, @builtin(num_workgroups) grid: vec3<u32>) {
        setMeshOutputs(0, 0);
        log(id, grid);
    }
    @task @payload(payload) @workgroup_size(1)
    fn ts_main(@builtin(workgroup_id) id: vec3<u32>, @builtin(num_workgroups) grid: vec3<u32>) {
        log(id, grid);
        emitMeshTasks(0, 0, 0);
    }

    @task @payload(payload) @workgroup_size(1)
    fn ts_emit() {
        log_run(params.w);
        payload = params;
        emitMeshTasks(params.x, params.y, params.z);
    }
    @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(1)
    fn ms_task(@builtin(workgroup_id) id: vec3<u32>) {
        setMeshOutputs(0, 0);
        log_run(payload.w + 1 + id.x + payload.x * (id.y + payload.y * id.z));
    }

    // Shows that draws still work after the others.
    @mesh(triangles) @vertices(3, V) @primitives(1) @workgroup_size(1)
    fn ms_visible() {
        setMeshOutputs(3, 1);
        for (var i = 0u; i < 3; i++) { setVertex(i, V(pixel_corner(params.x, i))); }
        setPrimitiveIndices(0, vec3(0, 1, 2));
    }
    @fragment
    fn fs_main() -> @location(0) vec4<u32> { return vec4(params.x); }";

const DIRECT: Geometry<'_> = Geometry::Mesh {
    task: None,
    mesh: "ms_main",
    grid: [1; 3],
};
const TASK: Geometry<'_> = Geometry::Mesh {
    task: Some("ts_main"),
    mesh: "ms_task",
    grid: [1; 3],
};
const EMITTED: Geometry<'_> = Geometry::Mesh {
    task: Some("ts_emit"),
    mesh: "ms_task",
    grid: [1; 3],
};

/// Draw `grids`, each with its own part of the log, and then a triangle on pixel 5.
///
/// Returns the number at which the log of each draw starts, too.
async fn draw_grids(
    ctx: &TestingContext,
    kind: Geometry<'_>,
    grids: &[[u32; 3]],
) -> (Output, Vec<u32>) {
    let program = Program {
        source: LOGGING,
        ..Default::default()
    };
    let starts: Vec<u32> = (0..grids.len() as u32).map(|i| 1000 * i).collect();
    let mut draws: Vec<_> = grids
        .iter()
        .zip(&starts)
        .map(|(&[x, y, z], &start)| {
            let geometry = match kind {
                Geometry::Mesh { task, mesh, .. } if task != Some("ts_emit") => Geometry::Mesh {
                    task,
                    mesh,
                    grid: [x, y, z],
                },
                kind => kind,
            };
            Draw {
                params: [x, y, z, start],
                ..Draw::new(geometry, "fs_main")
            }
        })
        .collect();
    draws.push(Draw {
        params: [5, 0, 0, 0],
        ..Draw::new(Geometry::mesh("ms_visible"), "fs_main")
    });
    let output = render(ctx, &program, &draws).await;
    output.assert_pixels(|x, y| if [x, y] == [5, 0] { [5; 4] } else { [0; 4] });
    (output, starts)
}

/// G02
#[apply(gpu_test!)]
pub static MESH_EMPTY_GRIDS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let grids = [
            [0, 0, 0],
            [0, 5, 5],
            [5, 0, 5],
            [5, 5, 0],
            [65535, 65535, 0],
        ];
        for kind in [DIRECT, TASK] {
            draw_grids(&ctx, kind, &grids).await.0.assert_runs([]);
        }
        // The task shaders still run.
        let (output, starts) = draw_grids(&ctx, EMITTED, &grids).await;
        output.assert_runs(starts);
    });

/// G03
#[apply(gpu_test!)]
pub static MESH_LONG_GRIDS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        for grid in [[65535, 1, 1], [1, 65535, 1], [1, 1, 65535]] {
            for kind in [DIRECT, TASK] {
                draw_grids(&ctx, kind, &[grid])
                    .await
                    .0
                    .assert_runs(0..65535);
            }
            draw_grids(&ctx, EMITTED, &[grid])
                .await
                .0
                .assert_runs(0..65536);
        }
    });

/// G04 and G07. For most adapters, the limit of the device is below their own.
#[apply(gpu_test!)]
pub static MESH_EMITTED_GRIDS_OVER_LIMIT: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let grids = [
            [65536, 1, 1],
            [1, 65536, 1],
            [1, 1, 65536],
            [0, 65536, 1],
            [1024, 1024, 1],
            [1, 1024, 1024],
            [65535, 17, 1],
            [2049, 2047, 1],
            [65535, 64, 1],
            [2048, 2048, 1],
            [65535, 65, 1],
            // The product wraps around, to 0 or a small number.
            [2048, 2048, 1024],
            [32768, 32768, 4],
            [65535, 65535, 65535],
            [65536, 65536, 1],
            [1, 65536, 65536],
            [0x8000_0001, 2, 1],
            [u32::MAX, u32::MAX, 1],
            [u32::MAX; 3],
        ];
        let (output, starts) = draw_grids(&ctx, EMITTED, &grids).await;
        output.assert_runs(starts);
    });

/// G06, with a limit that has fewer workgroups than the highest one, to save time
#[apply(gpu_test!)]
pub static MESH_RAISED_WORKGROUP_COUNT: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().limits(wgpu::Limits {
        max_mesh_workgroup_total_count: 1024 * 1024,
        ..wgpu::Limits::default().using_recommended_minimum_mesh_shader_values()
    }))
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                var<task_payload> payload: u32;
                @task @payload(payload) @workgroup_size(1)
                fn ts_main() { emitMeshTasks(params.x, params.y, params.z); }
                @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload)
                @workgroup_size(1)
                fn ms_main(@builtin(workgroup_id) id: vec3<u32>) {
                    setMeshOutputs(0, 0);
                    atomicAdd(&records[id.x % 256][0], 1);
                }
                @fragment
                fn fs_main() -> @location(0) vec4<u32> { return vec4(1); }",
            ..Default::default()
        };
        for (grid, runs) in [([1024, 1024, 1], 4096), ([1025, 1024, 1], 0)] {
            let geometry = Geometry::Mesh {
                task: Some("ts_main"),
                mesh: "ms_main",
                grid: [1; 3],
            };
            let draw = Draw {
                params: [grid[0], grid[1], grid[2], 0],
                ..Draw::new(geometry, "fs_main")
            };
            let output = render(&ctx, &program, &[draw]).await;
            for (i, record) in output.records.iter().enumerate() {
                assert_eq!(record[0], runs, "{grid:?}, record {i}");
            }
        }
    });

/// G04, with a limit of the device that is below the default
#[apply(gpu_test!)]
pub static MESH_LOWERED_WORKGROUP_COUNT: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let ctx = with_limits(&ctx, |limits, _| limits.max_mesh_workgroup_total_count = 24).await;
        let grids = [[2, 3, 4], [5, 5, 1], [1, 1, 25], [24, 1, 1]];
        let (output, starts) = draw_grids(&ctx, EMITTED, &grids).await;
        let full = [starts[0], starts[3]]
            .into_iter()
            .flat_map(|i| i + 1..i + 25);
        output.assert_runs(full.chain(starts));
    });

/// G15, G16 and O25. Each of `tasks` task workgroups emits the given expression of its number
/// `i` as mesh workgroups. All workgroups must run once.
async fn check_grid_per_task(
    ctx: &TestingContext,
    tasks: u32,
    emitted: &str,
    count: impl Fn(u32) -> u32,
) {
    let source = format!(
        "
        struct V {{ @builtin(position) position: vec4<f32> }}
        var<task_payload> payload: u32;

        @task @payload(payload) @workgroup_size(2)
        fn ts_main(@builtin(workgroup_id) id: vec3<u32>, @builtin(local_invocation_index) lid: u32) {{
            let i = id.x;
            if lid == 1 {{
                payload = i;
                log_run(i);
            }}
            emitMeshTasks({emitted}, 1, 1);
        }}
        @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(1)
        fn ms_main(@builtin(workgroup_id) id: vec3<u32>) {{
            let is_visible = payload % 2;
            setMeshOutputs(3 * is_visible, is_visible);
            log_run({tasks} + 4 * payload + id.x);
            for (var i = 0u; i < 3; i++) {{ setVertex(i, V(fullscreen(i))); }}
            setPrimitiveIndices(0, vec3(0, 1, 2));
        }}
        @fragment
        fn fs_main() -> @location(0) vec4<u32> {{ return vec4(1); }}"
    );
    let program = Program {
        source: &source,
        ..Default::default()
    };
    let geometry = Geometry::Mesh {
        task: Some("ts_main"),
        mesh: "ms_main",
        grid: [tasks, 1, 1],
    };
    let output = render(ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
    let meshes = (0..tasks).flat_map(|i| {
        let first = tasks + 4 * i;
        first..first + count(i)
    });
    output.assert_runs((0..tasks).chain(meshes));
    output.assert_pixels(|_, _| [1; 4]);
}

#[apply(gpu_test!)]
pub static MESH_GRID_PER_TASK: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        check_grid_per_task(&ctx, 64, "i % 4", |i| i % 4).await;
        check_grid_per_task(&ctx, 10000, "2u", |_| 2).await;
        check_grid_per_task(&ctx, 1000, "u32(i == 999)", |i| u32::from(i == 999)).await;
    });
