//! G05, L03 and L13 of `docs/mesh-shader-rework-tests.md`

use wgpu_test::{
    apply, gpu_test, FailureCase, GpuTestConfiguration, GpuTestInitializer, TestingContext,
};

use super::harness::{mesh_params, render, with_limits, Draw, Geometry, Program, UNWRITTEN};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_MOST_WORKGROUPS,
        MESH_MOST_LOCATIONS,
        MESH_LARGEST_PAYLOAD_IN_FLIGHT,
    ]);
}

/// G05. Each workgroup must run once.
#[apply(gpu_test!)]
pub static MESH_MOST_WORKGROUPS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let program = Program {
            source: "
                struct V { @builtin(position) position: vec4<f32> }
                struct P { @location(0) @interpolate(per_primitive) id: u32 }
                var<task_payload> payload: vec3<u32>;

                fn output(id: vec3<u32>) {
                    let index = id.x + 1025 * id.y;
                    for (var i = 0u; i < 3; i++) { setVertex(i, V(pixel_corner(index % 256, i))); }
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                    setPrimitive(0, P(index));
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
                fn ms_main(@builtin(workgroup_id) id: vec3<u32>) {
                    setMeshOutputs(3, 1);
                    output(id);
                }
                @task @payload(payload) @workgroup_size(1)
                fn ts_main() {
                    payload = params.xyz;
                    emitMeshTasks(params.x, params.y, params.z);
                }
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload)
                @workgroup_size(1)
                fn ms_task(@builtin(workgroup_id) id: vec3<u32>) {
                    setMeshOutputs(3, 1);
                    output(id);
                }
                @fragment
                fn fs_main(p: P) -> @location(0) vec4<u32> {
                    atomicAdd(&records[p.id % 256][1 + p.id / 256 % 14], 1);
                    atomicAdd(&records[p.id % 256][0], 1);
                    return vec4(1);
                }",
            ..Default::default()
        };
        const COUNT: u32 = 1025 * 1023;
        assert_eq!(COUNT, ctx.device_limits.max_mesh_workgroup_total_count);
        let direct = Geometry::Mesh {
            task: None,
            mesh: "ms_main",
            grid: [1025, 1023, 1],
        };
        let emitted = Geometry::Mesh {
            task: Some("ts_main"),
            mesh: "ms_task",
            grid: [1; 3],
        };
        for geometry in [direct, emitted] {
            let draw = Draw {
                params: [1025, 1023, 1, 0],
                ..Draw::new(geometry, "fs_main")
            };
            let output = render(&ctx, &program, &[draw]).await;
            for (i, record) in output.records.iter().enumerate() {
                for (j, count) in record[1..15].iter().enumerate() {
                    let first = (i + 256 * j) as u32;
                    let expected = (COUNT - first).div_ceil(256 * 14);
                    assert_eq!(count.wrapping_sub(UNWRITTEN), expected, "workgroup {first}");
                }
            }
        }

        // One more than the limit, which the task shader's check turns into an empty grid
        let draw = Draw {
            params: [1024, 1024, 1, 0],
            ..Draw::new(emitted, "fs_main")
        };
        render(&ctx, &program, &[draw])
            .await
            .assert_no_records_from(0);
    });

/// Draw a mesh shader with `counts` vertices and primitives, and this many locations with
/// a `vec4` for each. The first vertex location is the position.
async fn check_locations(ctx: &TestingContext, counts: [u32; 2], locations: [u32; 2]) {
    let [vertices, primitives] = counts;
    let attributes = [locations[0] - 1, locations[1]];
    let mut members = [String::new(), String::new()];
    let mut values = [String::new(), String::new()];
    let mut comparisons = String::new();
    for location in 0..attributes[0] + attributes[1] {
        let is_primitive = usize::from(location >= attributes[0]);
        let ty = ["u32", "f32", "i32"][location as usize % 3];
        let interpolation = ["flat, first", "per_primitive"][is_primitive];
        members[is_primitive] += &format!(
            "@location({location}) @interpolate({interpolation}) a{location}: vec4<{ty}>,\n"
        );
        values[is_primitive] += &format!(", vec4<{ty}>(value(i, {location}))");
        let (input, element) =
            [("v", format!("id % {vertices}")), ("p", "id".into())][is_primitive].clone();
        // WARP 1.0.20 crashes if this compares whole vectors, probably because of how DXC optimizes
        // `value`. See section 1.9 of `docs/mesh-shader-rework-plan.md`.
        for (i, component) in ["x", "y", "z", "w"].iter().enumerate() {
            comparisons += &format!(
                "wrong |= u32({input}.a{location}.{component} != {ty}(component({element}, {location}, {i}))) << {location};\n"
            );
        }
    }
    let [vertex_members, primitive_members] = members;
    let [vertex_values, primitive_values] = values;
    let (primitive_struct, primitive_type, set_primitive, input, id) = if attributes[1] == 0 {
        (
            "".into(),
            "",
            "".into(),
            "",
            "u32(v.a0.x) / 256".to_string(),
        )
    } else {
        // Without the comma that separates it from the position of a vertex
        let primitive_values = &primitive_values[2..];
        (
            format!("struct P {{ {primitive_members} }}"),
            ", P",
            format!("setPrimitive(i, P({primitive_values}));"),
            ", p: P",
            format!("u32(p.a{}.x) / 256", attributes[0]),
        )
    };
    let source = format!(
        "
        struct V {{ @builtin(position) position: vec4<f32>, {vertex_members} }}
        {primitive_struct}
        fn component(i: u32, location: u32, c: u32) -> u32 {{ return i * 256 + location * 4 + c; }}
        fn value(i: u32, location: u32) -> vec4<u32> {{
            return vec4(component(i, location, 0), component(i, location, 1),
                component(i, location, 2), component(i, location, 3));
        }}
        @mesh(triangles) @vertices({vertices}, V) @primitives({primitives}{primitive_type})
        @workgroup_size(128)
        fn ms_main(@builtin(local_invocation_index) lid: u32) {{
            setMeshOutputs({vertices}, {primitives});
            for (var i = lid; i < {vertices}; i += 128) {{
                setVertex(i, V(ring(i, {vertices}){vertex_values}));
            }}
            for (var i = lid; i < {primitives}; i += 128) {{
                setPrimitiveIndices(i, vec3(
                    ring_corner(i, 0, {vertices}), ring_corner(i, 1, {vertices}),
                    ring_corner(i, 2, {vertices})));
                {set_primitive}
            }}
        }}
        @fragment
        fn fs_main(v: V{input}) -> @location(0) vec4<u32> {{
            let id = ({id});
            var wrong = 0u;
            {comparisons}
            if wrong != 0 {{ atomicStore(&records[id][1], wrong); }}
            atomicAdd(&records[id][0], 1);
            return vec4(1);
        }}",
    );
    let program = Program {
        source: &source,
        ..Default::default()
    };
    // Other workgroups run at the same time.
    let geometry = Geometry::Mesh {
        task: None,
        mesh: "ms_main",
        grid: [16, 1, 1],
    };
    println!("{vertices}/{primitives} with {locations:?} locations");
    let output = render(ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
    // Without attributes, only the first vertex tells primitives apart.
    let ids = match attributes[1] {
        0 => vertices.min(primitives),
        _ => primitives,
    };
    for i in 0..ids {
        output.assert_record(i as usize, &[UNWRITTEN]);
    }
    output.assert_no_records_from(ids as usize);
}

/// L03, for the largest numbers of locations that the rule about the output's size allows
#[apply(gpu_test!)]
pub static MESH_MOST_LOCATIONS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let ctx = with_limits(&ctx, |limits, adapter| {
            limits.max_mesh_output_locations = adapter.max_mesh_output_locations;
            limits.max_inter_stage_shader_variables = adapter.max_inter_stage_shader_variables;
        })
        .await;
        let limit = ctx.device_limits.max_mesh_output_locations;
        let max_attributes = ctx.device_limits.max_inter_stage_shader_variables;
        for counts in [
            [256, 256],
            [128, 128],
            [64, 124],
            [64, 64],
            [256, 64],
            [64, 256],
        ] {
            let sizes = counts.map(|count: u32| count.next_multiple_of(32));
            let mut splits = Vec::new();
            for vertex in 1..=limit.min(2048 / sizes[0]) {
                let primitive = (limit - vertex).min((2048 - vertex * sizes[0]) / sizes[1]);
                let attributes = vertex - 1 + primitive;
                if attributes > 0 && attributes <= max_attributes {
                    splits.push([vertex, primitive]);
                }
            }
            // Pipelines take long to compile on lavapipe, whose limit is 31.
            let tested = if limit > 8 { 3 } else { 8 };
            for split in splits.iter().step_by(splits.len().div_ceil(tested)) {
                check_locations(&ctx, counts, *split).await;
            }
            check_locations(&ctx, counts, *splits.last().unwrap()).await;
        }
    });

/// L13. Metal corrupts payloads that are too large, but only with many in flight.
#[apply(gpu_test!)]
pub static MESH_LARGEST_PAYLOAD_IN_FLIGHT: GpuTestConfiguration = GpuTestConfiguration::new()
    // lavapipe needs 30 seconds for a single one.
    .parameters(mesh_params().skip(FailureCase::llvmpipe()))
    .run_async(|ctx| async move {
        const TASKS: u32 = 4096;
        let ctx = with_limits(&ctx, |limits, adapter| {
            limits.max_task_payload_size = adapter.max_task_payload_size;
        })
        .await;
        let count = ctx.device_limits.max_task_payload_size / 4;
        let source = format!(
            "
            struct V {{ @builtin(position) position: vec4<f32> }}
            struct P {{ @location(0) @interpolate(per_primitive) data: vec3<u32> }}
            var<task_payload> payload: array<u32, {count}>;

            // Word 0 is the number of the task workgroup.
            fn word(task: u32, i: u32) -> u32 {{ return task + i * 2654435761u; }}

            @task @payload(payload) @workgroup_size(64)
            fn ts_main(
                @builtin(local_invocation_index) lid: u32,
                @builtin(workgroup_id) id: vec3<u32>,
            ) {{
                for (var i = lid; i < {count}; i += 64) {{ payload[i] = word(id.x, i); }}
                emitMeshTasks(4, 1, 1);
            }}

            fn output(id: vec3<u32>, wrong_grid: bool) {{
                let task = payload[0];
                var wrong = u32(wrong_grid);
                for (var i = 0u; i < {count}; i++) {{ wrong += u32(payload[i] != word(task, i)); }}
                for (var i = 0u; i < 3; i++) {{ setVertex(i, V(pixel_corner(task % 256, i))); }}
                setPrimitiveIndices(0, vec3(0, 1, 2));
                setPrimitive(0, P(vec3(task, id.x, wrong)));
            }}
            @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload)
            @workgroup_size(1)
            fn ms_main(@builtin(workgroup_id) id: vec3<u32>) {{
                setMeshOutputs(3, 1);
                output(id, false);
            }}
            @mesh(triangles) @vertices(3, V) @primitives(1, P) @payload(payload)
            @workgroup_size(1)
            fn ms_grid(
                @builtin(workgroup_id) id: vec3<u32>,
                @builtin(num_workgroups) grid: vec3<u32>,
            ) {{
                setMeshOutputs(3, 1);
                output(id, any(grid != vec3(4, 1, 1)));
            }}
            @fragment
            fn fs_main(p: P) -> @location(0) vec4<u32> {{
                let id = p.data.x % 256;
                if p.data.z != 0 {{ atomicStore(&records[id][15], p.data.z); }}
                atomicAdd(&records[id][1 + p.data.y], 1);
                atomicAdd(&records[id][0], 1);
                return vec4(1);
            }}"
        );
        let program = Program {
            source: &source,
            ..Default::default()
        };
        for mesh in ["ms_main", "ms_grid"] {
            let geometry = Geometry::Mesh {
                task: Some("ts_main"),
                mesh,
                grid: [TASKS, 1, 1],
            };
            let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
            for (i, record) in output.records.iter().enumerate() {
                assert_eq!(record[15], UNWRITTEN, "{mesh}, wrong words in record {i}");
                assert_eq!(record[0], TASKS / 256 * 4, "{mesh}, record {i}");
                for count in &record[1..5] {
                    assert_eq!(
                        count.wrapping_sub(UNWRITTEN),
                        TASKS / 256,
                        "{mesh}, record {i}"
                    );
                }
            }
        }
    });
