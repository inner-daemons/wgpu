//! Task payloads that a backend needs its own code for

use wgpu_test::{
    apply, gpu_test, FailureCase, GpuTestConfiguration, GpuTestInitializer, TestingContext,
};

use super::harness::{mesh_params, render, Draw, Geometry, Program, RECORDS, UNWRITTEN};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_PAYLOAD_LAYOUTS,
        MESH_SMALL_PAYLOADS,
        MESH_SMALL_PAYLOADS_F16,
        MESH_LARGEST_PAYLOAD,
        MESH_TASK_NUM_WORKGROUPS,
        MESH_PAYLOAD_COMPONENTS,
        MESH_PAYLOAD_COMPONENTS_F16,
    ]);
}

/// The bits of `wrong` in `payload_layouts.wgsl`
const MEMBERS: &[&str] = &[
    "v",
    "after",
    "flag",
    "m33",
    "m43",
    "m22",
    "m33s[0]",
    "m33s[1]",
    "m43s[0]",
    "m43s[1]",
    "m22s[0]",
    "m22s[1]",
    "vectors[0]",
    "vectors[1]",
    "vectors[2]",
    "outer",
    "outers[0]",
    "outers[1]",
];
/// The bits of `parts` in `payload_layouts.wgsl`
const ACCESSES: &[&str] = &[
    "m33[column]",
    "m43[column][row]",
    "m43s[i][column]",
    "m22[column]",
    "m22[column][row]",
    "m22s[i][column][row]",
    "m33s[i][column][row]",
    "outers[i].inner.m[column]",
    "outers[i].big[0].x",
    "outers[1 - i].big[column][row]",
    "vectors[i][row]",
    "outers[i]",
];

/// O19 and R02. DXC crashes when some of these are copied as a whole.
#[apply(gpu_test!)]
pub static MESH_PAYLOAD_LAYOUTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: include_str!("payload_layouts.wgsl"),
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_main",
            grid: [1; 3],
        };
        for params in [[0, 1, 1, 0], [100, 0, 1, 1]] {
            let draw = Draw {
                params,
                ..Draw::new(geometry, "fs_main")
            };
            let output = render(&ctx, &program, &[draw]).await;
            let [copy, parts, locals, _] = output.pixels[0];
            let names = |bits: u32, names: &[&'static str]| -> Vec<_> {
                let is_set = |&(bit, _): &(usize, _)| bits >> bit & 1 != 0;
                let names = names.iter().copied().enumerate();
                names.filter(is_set).map(|(_, name)| name).collect()
            };
            let wrong = [
                ("payload", names(copy, MEMBERS)),
                ("parts of the payload", names(parts, ACCESSES)),
                ("local variables, without a payload", names(locals, MEMBERS)),
            ];
            assert!(
                wrong.iter().all(|w| w.1.is_empty()),
                "{params:?}: {wrong:?}"
            );
            output.assert_pixels(|_, _| [0, 0, 0, 1]);
        }
    });

/// Emit 2x3x4 workgroups with a payload of type `ty`, once for a mesh shader with
/// `num_workgroups` and once for one without.
///
/// `fill` writes the payload, and `is_right` checks it.
async fn check_payload(ctx: &TestingContext, enables: &str, ty: &str, fill: &str, is_right: &str) {
    let source = format!(
        "
        struct Structure {{ value: {ty} }}
        struct V {{ @builtin(position) position: vec4<f32> }}
        struct P {{ @location(0) @interpolate(per_primitive) data: vec4<u32> }}
        var<task_payload> payload: {ty};
        var<task_payload> structure: Structure;

        fn fill() -> {ty} {{ var value: {ty}; {fill} return value; }}
        fn is_right(value: {ty}) -> bool {{ {is_right} }}

        @task @payload(payload) @workgroup_size(1)
        fn ts_plain() {{ payload = fill(); emitMeshTasks(2, 3, 4); }}
        @task @payload(structure) @workgroup_size(1)
        fn ts_structure() {{ structure.value = fill(); emitMeshTasks(2, 3, 4); }}

        fn index(id: vec3<u32>) -> u32 {{ return id.x + 2 * (id.y + 3 * id.z); }}
        fn output(id: vec3<u32>, data: vec4<u32>) {{
            for (var i = 0u; i < 3; i++) {{ setVertex(i, V(pixel_corner(index(id), i))); }}
            setPrimitiveIndices(0, vec3(0, 1, 2));
            setPrimitive(0, P(data));
        }}

        @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload) @workgroup_size(1)
        fn ms_plain(@builtin(workgroup_id) id: vec3<u32>) {{
            setMeshOutputs(3, 1);
            output(id, vec4(u32(is_right(payload)), 2, 3, 4));
        }}
        @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload) @workgroup_size(1)
        fn ms_plain_grid(
            @builtin(workgroup_id) id: vec3<u32>,
            @builtin(num_workgroups) grid: vec3<u32>,
        ) {{
            setMeshOutputs(3, 1);
            output(id, vec4(u32(is_right(payload)), grid));
        }}
        @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(structure) @workgroup_size(1)
        fn ms_structure(@builtin(workgroup_id) id: vec3<u32>) {{
            setMeshOutputs(3, 1);
            output(id, vec4(u32(is_right(structure.value)), 2, 3, 4));
        }}
        @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(structure) @workgroup_size(1)
        fn ms_structure_grid(
            @builtin(workgroup_id) id: vec3<u32>,
            @builtin(num_workgroups) grid: vec3<u32>,
        ) {{
            setMeshOutputs(3, 1);
            output(id, vec4(u32(is_right(structure.value)), grid));
        }}

        @fragment
        fn fs_main(p: P) -> @location(0) vec4<u32> {{ return p.data; }}"
    );
    let program = Program {
        enables,
        source: &source,
        ..Default::default()
    };
    for (task, mesh) in [
        ("ts_plain", "ms_plain"),
        ("ts_plain", "ms_plain_grid"),
        ("ts_structure", "ms_structure"),
        ("ts_structure", "ms_structure_grid"),
    ] {
        let geometry = Geometry::Mesh {
            task: Some(task),
            mesh,
            grid: [1; 3],
        };
        let draw = Draw {
            params: [7, 0, 0, 0],
            ..Draw::new(geometry, "fs_main")
        };
        let output = render(ctx, &program, &[draw]).await;
        println!("{mesh} with {ty}");
        output.assert_pixels(|x, y| match y * 16 + x {
            0..24 => [1, 2, 3, 4],
            _ => [0; 4],
        });
    }
}

/// L10, R04 and G23. DXC rejects payloads under 4 bytes.
#[apply(gpu_test!)]
pub static MESH_SMALL_PAYLOADS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        check_payload(&ctx, "", "u32", "value = params.x;", "return value == 7;").await;
        check_payload(&ctx, "", "bool", "value = params.x == 7;", "return value;").await;
    });

/// L10, R04 and G23
#[apply(gpu_test!)]
pub static MESH_SMALL_PAYLOADS_F16: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::SHADER_F16))
    .run_async(|ctx| async move {
        check_payload(
            &ctx,
            "enable f16;",
            "f16",
            "value = f16(params.x);",
            "return value == 7.0h;",
        )
        .await;
        check_payload(
            &ctx,
            "enable f16;",
            "vec3<f16>",
            "value = vec3(f16(params.x), 2.0h, 3.0h);",
            "return all(value == vec3(7.0h, 2.0h, 3.0h));",
        )
        .await;
    });

/// G23. The hidden grid must fit next to it.
#[apply(gpu_test!)]
pub static MESH_LARGEST_PAYLOAD: GpuTestConfiguration = GpuTestConfiguration::new()
    // It passes on lavapipe 26.2.6, but takes 30 seconds.
    .parameters(mesh_params().skip(FailureCase::llvmpipe()))
    .run_async(|ctx| async move {
        let count = ctx.device_limits.max_task_payload_size / 4;
        let source = format!(
            "
            struct V {{ @builtin(position) position: vec4<f32> }}
            struct P {{ @location(0) @interpolate(per_primitive) data: vec4<u32> }}
            var<task_payload> payload: array<u32, {count}>;

            @task @payload(payload) @workgroup_size(64)
            fn ts_main(@builtin(local_invocation_index) lid: u32) {{
                for (var i = lid; i < {count}; i += 64) {{ payload[i] = i * params.x + 1; }}
                emitMeshTasks(2, 3, 4);
            }}
            @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload)
            @workgroup_size(1)
            fn ms_main(
                @builtin(workgroup_id) id: vec3<u32>,
                @builtin(num_workgroups) grid: vec3<u32>,
            ) {{
                setMeshOutputs(3, 1);
                var wrong = 0u;
                for (var i = 0u; i < {count}; i++) {{
                    wrong += u32(payload[i] != i * params.x + 1);
                }}
                let index = id.x + 2 * (id.y + 3 * id.z);
                for (var i = 0u; i < 3; i++) {{ setVertex(i, V(pixel_corner(index, i))); }}
                setPrimitiveIndices(0, vec3(0, 1, 2));
                setPrimitive(0, P(vec4(wrong, grid)));
            }}
            @fragment
            fn fs_main(p: P) -> @location(0) vec4<u32> {{ return p.data; }}"
        );
        let program = Program {
            source: &source,
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_main",
            grid: [1; 3],
        };
        let draw = Draw {
            params: [7, 0, 0, 0],
            ..Draw::new(geometry, "fs_main")
        };
        let output = render(&ctx, &program, &[draw]).await;
        output.assert_pixels(|x, y| match y * 16 + x {
            0..24 => [0, 2, 3, 4],
            _ => [0; 4],
        });
    });

/// The part of G14 with a task shader: each stage sees its own grid.
#[apply(gpu_test!)]
pub static MESH_TASK_NUM_WORKGROUPS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P {
                    @location(0) @interpolate(per_primitive) task_grid: vec3<u32>,
                    @location(1) @interpolate(per_primitive) mesh_grid: vec3<u32>,
                }
                struct Inputs {
                    @builtin(num_workgroups) grid: vec3<u32>,
                    @builtin(workgroup_id) id: vec3<u32>,
                    @builtin(local_invocation_index) i: u32,
                }
                struct Payload { grid: vec3<u32>, id: u32 }
                var<task_payload> payload: Payload;

                @task @payload(payload) @workgroup_size(4)
                fn ts_main(in: Inputs) {
                    if in.i == 3 { payload = Payload(in.grid, in.id.y); }
                    emitMeshTasks(2, 3, 4);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload)
                @workgroup_size(3)
                fn ms_main(in: Inputs) {
                    setMeshOutputs(3, 1);
                    let index = 24 * payload.id + in.id.x + 2 * (in.id.y + 3 * in.id.z);
                    setVertex(in.i, V(pixel_corner(index, in.i)));
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                    setPrimitive(0, P(payload.grid, in.grid));
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    let scale = vec3(1u, 10u, 100u);
                    return vec4(dot(p.task_grid, scale), dot(p.mesh_grid, scale), 0, 1);
                }",
            ..Default::default()
        };
        let geometry = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_main",
            grid: [1, 2, 1],
        };
        let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
        output.assert_pixels(|x, y| match y * 16 + x {
            0..48 => [121, 432, 0, 1],
            _ => [0; 4],
        });
    });

/// Every invocation stores to other components of the same vectors and matrices. A store that
/// writes the whole vector loses those of others.
async fn check_component_stores(ctx: &TestingContext, enables: &str, scalar: &str) {
    let source = format!(
        "
        struct Payload {{
            v4: vec4<{scalar}>,
            v3: vec3<{scalar}>,
            after: {scalar},
            v2: vec2<{scalar}>,
            v3s: array<vec3<{scalar}>, 5>,
            v2s: array<vec2<{scalar}>, 5>,
            m33: mat3x3<{scalar}>,
            m43s: array<mat4x3<{scalar}>, 2>,
            m22s: array<mat2x2<{scalar}>, 2>,
            m34: mat3x4<{scalar}>,
        }}
        struct V {{ @builtin(position) position: vec4<f32> }}
        struct P {{ @location(0) @interpolate(per_primitive) data: vec3<u32> }}
        var<task_payload> payload: Payload;

        fn value(task: u32, i: u32) -> {scalar} {{ return {scalar}((task * 7 + i) % 1021 + 1); }}

        @task @payload(payload) @workgroup_size(94)
        fn ts_main(
            @builtin(local_invocation_index) lid: u32,
            @builtin(workgroup_id) id: vec3<u32>,
        ) {{
            let x = value(id.x, lid);
            if lid < 4 {{ payload.v4[lid] = x; }}
            if lid == 4 {{ payload.v3.x = x; }}
            if lid == 5 {{ payload.v3.y = x; }}
            if lid == 6 {{ payload.v3.z = x; }}
            if lid == 7 {{ payload.after = x; }}
            if lid >= 8 && lid < 10 {{ payload.v2[lid - 8] = x; }}
            if lid >= 10 && lid < 25 {{ let k = lid - 10; payload.v3s[k / 3][k % 3] = x; }}
            if lid >= 25 && lid < 35 {{ let k = lid - 25; payload.v2s[k / 2][k % 2] = x; }}
            if lid >= 35 && lid < 44 {{ let k = lid - 35; payload.m33[k / 3][k % 3] = x; }}
            if lid >= 44 && lid < 68 {{
                let k = lid - 44;
                payload.m43s[k / 12][k / 3 % 4][k % 3] = x;
            }}
            if lid >= 68 && lid < 76 {{
                let k = lid - 68;
                payload.m22s[k / 4][k / 2 % 2][k % 2] = x;
            }}
            if lid >= 76 && lid < 88 {{ let k = lid - 76; payload.m34[k / 4][k % 4] = x; }}
            emitMeshTasks(1, 1, 1);
        }}

        fn load(i: u32) -> {scalar} {{
            if i < 4 {{ return payload.v4[i]; }}
            if i < 7 {{ return payload.v3[i - 4]; }}
            if i == 7 {{ return payload.after; }}
            if i < 10 {{ return payload.v2[i - 8]; }}
            if i < 25 {{ let k = i - 10; return payload.v3s[k / 3][k % 3]; }}
            if i < 35 {{ let k = i - 25; return payload.v2s[k / 2][k % 2]; }}
            if i < 44 {{ let k = i - 35; return payload.m33[k / 3][k % 3]; }}
            if i < 68 {{ let k = i - 44; return payload.m43s[k / 12][k / 3 % 4][k % 3]; }}
            if i < 76 {{ let k = i - 68; return payload.m22s[k / 4][k / 2 % 2][k % 2]; }}
            let k = i - 76;
            return payload.m34[k / 4][k % 4];
        }}
        @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload) @workgroup_size(1)
        fn ms_main() {{
            setMeshOutputs(3, 1);
            // The values are consecutive, so any of them tells which workgroup this is.
            var wrong = 0u;
            var last = 100u;
            for (var i = 1u; i < 88; i++) {{
                let difference = (u32(load(i)) + 1021 - u32(load(0))) % 1021;
                if difference != i {{ wrong++; last = i; }}
            }}
            let index = u32(load(0)) % 256;
            for (var i = 0u; i < 3; i++) {{ setVertex(i, V(pixel_corner(index, i))); }}
            setPrimitiveIndices(0, vec3(0, 1, 2));
            setPrimitive(0, P(vec3(index, wrong, last)));
        }}
        @fragment
        fn fs_main(p: P) -> @location(0) vec4<u32> {{
            if p.data.y != 0 {{ atomicStore(&records[p.data.x][1], p.data.z); }}
            atomicAdd(&records[p.data.x][0], 1);
            return vec4(1);
        }}"
    );
    let program = Program {
        enables,
        source: &source,
        ..Default::default()
    };
    let geometry = Geometry::Mesh {
        task: Some("ts_main"),
        mesh: "ms_main",
        grid: [1021, 1, 1],
    };
    let output = render(ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
    let hits: u32 = output.records.iter().map(|record| record[0]).sum();
    let wrong: Vec<_> = output.records.iter().map(|record| record[1]).collect();
    assert_eq!(hits, 1021);
    assert_eq!(
        wrong, [UNWRITTEN; RECORDS],
        "{scalar}: component of a wrong value"
    );
}

#[apply(gpu_test!)]
pub static MESH_PAYLOAD_COMPONENTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move { check_component_stores(&ctx, "", "f32").await });

#[apply(gpu_test!)]
pub static MESH_PAYLOAD_COMPONENTS_F16: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::SHADER_F16))
    .run_async(|ctx| async move { check_component_stores(&ctx, "enable f16;", "f16").await });
