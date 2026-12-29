//! Group R of `docs/mesh-shader-rework-tests.md`

use wgpu_test::{apply, gpu_test, GpuTestConfiguration, GpuTestInitializer};

use super::harness::{mesh_params, render, Draw, Geometry, Program};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([MESH_INDEX_BEFORE_BARRIER, MESH_DRAW_NUM_WORKGROUPS]);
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
