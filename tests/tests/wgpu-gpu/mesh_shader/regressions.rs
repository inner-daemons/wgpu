//! Group R of `docs/mesh-shader-rework-tests.md`

use wgpu_test::{apply, gpu_test, GpuTestConfiguration, GpuTestInitializer};

use super::harness::{mesh_params, render, Draw, Geometry, Program};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.push(MESH_INDEX_BEFORE_BARRIER);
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
