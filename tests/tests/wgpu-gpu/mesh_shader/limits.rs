//! G05 and group L of `docs/mesh-shader-rework-tests.md`

use wgpu_test::{
    apply, gpu_test, FailureCase, GpuTestConfiguration, GpuTestInitializer, TestParameters,
    TestingContext,
};

use super::harness::{
    mesh_params, render, with_limits, Draw, Geometry, Output, Program, UNWRITTEN,
};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.extend([
        MESH_MOST_WORKGROUPS,
        MESH_LOCATIONS,
        MESH_LOCATIONS_CLIP_DISTANCES,
        MESH_LOCATIONS_POINTS,
        MESH_MOST_LOCATIONS,
        MESH_LOCATIONS_RAISED,
        MESH_LOCATIONS_RAISED_FEW_VERTICES,
        MESH_LOCATIONS_RAISED_MOST,
        MESH_HIGHEST_LOCATION,
        MESH_ADAPTER_PAYLOAD,
        MESH_WORKGROUP_SHAPES,
        MESH_FULL_MEMORY,
        MESH_EVERYTHING_FULL,
        MESH_EVERYTHING_FULL_WITH_MOST_LOCATIONS,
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

/// What a mesh shader outputs. All vertices and primitives are written.
#[derive(Clone, Copy, Debug)]
struct Outputs {
    is_points: bool,
    /// The number of vertices and primitives
    counts: [u32; 2],
    /// The number of locations with a `vec4` for each vertex and primitive
    attributes: [u32; 2],
    /// Each clips one side, which leaves a regular polygon around the center of the target.
    clip_distances: u32,
    cull_primitive: bool,
    primitive_index: bool,
}

impl Outputs {
    /// The first of `locations` in the vertices is the position.
    const fn new(counts: [u32; 2], locations: [u32; 2]) -> Self {
        Self {
            is_points: false,
            counts,
            attributes: [locations[0] - 1, locations[1]],
            clip_distances: 0,
            cull_primitive: false,
            primitive_index: false,
        }
    }

    /// How many primitives the fragment shader can tell apart
    fn ids(&self) -> Option<u32> {
        let [vertices, primitives] = self.counts;
        if self.attributes[1] > 0 || self.primitive_index {
            Some(primitives)
        } else {
            (self.attributes[0] > 0).then_some(vertices.min(primitives))
        }
    }

    /// The attributes of the mesh shader
    fn attributes(&self) -> String {
        let [vertices, primitives] = self.counts;
        let topology = if self.is_points {
            "points"
        } else {
            "triangles"
        };
        let has_type = self.attributes[1] > 0 || self.cull_primitive || self.primitive_index;
        let ty = if has_type { ", P" } else { "" };
        format!("@mesh({topology}) @vertices({vertices}, V) @primitives({primitives}{ty})")
    }

    /// The structures, a function `write_outputs` for each of 128 invocations, and the fragment
    /// shader. It stores a bit mask of wrong locations in the second word of a record.
    fn source(&self) -> String {
        let [vertices, primitives] = self.counts;
        let mut members = [String::new(), String::new()];
        let mut stores = [String::new(), String::new()];
        let mut comparisons = String::new();
        for location in 0..self.attributes[0] + self.attributes[1] {
            let is_primitive = usize::from(location >= self.attributes[0]);
            let ty = ["u32", "f32", "i32"][location as usize % 3];
            let interpolation = ["flat, first", "per_primitive"][is_primitive];
            members[is_primitive] += &format!(
                "@location({location}) @interpolate({interpolation}) a{location}: vec4<{ty}>,\n"
            );
            stores[is_primitive] +=
                &format!("value.a{location} = vec4<{ty}>(values(i, {location}));\n");
            let (input, element) =
                [("v", format!("id % {vertices}")), ("p", "id".into())][is_primitive].clone();
            // WARP 1.0.20 crashes if this compares whole vectors, probably because of how DXC
            // optimizes `values`. See section 1.9 of `docs/mesh-shader-rework-plan.md`.
            for (i, component) in ["x", "y", "z", "w"].iter().enumerate() {
                comparisons += &format!(
                    "wrong |= u32({input}.a{location}.{component} != {ty}(component({element}, {location}, {i}))) << {location};\n"
                );
            }
        }
        let [vertex_members, primitive_members] = members;
        let [mut vertex_stores, mut primitive_stores] = stores;

        let mut inputs = vec![];
        if self.attributes[0] > 0 {
            inputs.push("v: VertexInput");
        }
        if self.attributes[1] > 0 {
            inputs.push("p: Input");
        }
        if self.primitive_index {
            inputs.push("@builtin(primitive_index) index: u32");
        }
        let inputs = inputs.join(", ");
        let id = if self.attributes[1] > 0 {
            format!("u32(p.a{}.x) / 256", self.attributes[0])
        } else if self.primitive_index {
            "index / 3".to_string()
        } else if self.attributes[0] > 0 {
            "u32(v.a0.x) / 256".to_string()
        } else {
            "0u".to_string()
        };
        if self.primitive_index {
            comparisons += "wrong |= u32(index != 3 * id) << 31;\n";
            primitive_stores += "value.index = 3 * i;\n";
        }

        let clip_distances = match self.clip_distances {
            0 => String::new(),
            count => {
                vertex_stores += &format!(
                    "for (var c = 0u; c < {count}; c++) {{
                        let angle = 6.2831853 * f32(c) / {count};
                        value.clip[c] =
                            dot(value.position.xy, vec2(cos(angle), sin(angle))) + 0.5;
                    }}\n"
                );
                format!("@builtin(clip_distances) clip: array<f32, {count}>,")
            }
        };
        let mut built_ins = String::new();
        if self.cull_primitive {
            built_ins += "@builtin(cull_primitive) cull: bool,\n";
            primitive_stores += "value.cull = false;\n";
        }
        if self.primitive_index {
            built_ins += "@builtin(primitive_index) index: u32,\n";
        }
        let primitive_struct = match primitive_members.len() + built_ins.len() {
            0 => String::new(),
            _ => format!("struct P {{ {built_ins} {primitive_members} }}"),
        };
        let input_struct = match primitive_members.len() {
            0 => String::new(),
            _ => format!("struct Input {{ {primitive_members} }}"),
        };
        let set_primitive = match primitive_struct.len() {
            0 => String::new(),
            _ => format!("var value: P; {primitive_stores} setPrimitive(i, value);"),
        };
        let (position, indices) = if self.is_points {
            ("pixel(i, vec2(0.0))".to_string(), format!("i % {vertices}"))
        } else {
            (
                format!("ring(i, {vertices})"),
                format!(
                    "vec3(ring_corner(i, 0, {vertices}), ring_corner(i, 1, {vertices}),
                        ring_corner(i, 2, {vertices}))"
                ),
            )
        };
        format!(
            "
            struct V {{
                @builtin(position) position: vec4<f32>,
                {clip_distances}
                {vertex_members}
            }}
            struct VertexInput {{
                @builtin(position) position: vec4<f32>,
                {vertex_members}
            }}
            {primitive_struct}
            {input_struct}
            fn component(i: u32, location: u32, c: u32) -> u32 {{
                return i * 256 + location * 4 + c;
            }}
            fn values(i: u32, location: u32) -> vec4<u32> {{
                return vec4(component(i, location, 0), component(i, location, 1),
                    component(i, location, 2), component(i, location, 3));
            }}
            fn write_outputs(lid: u32) {{
                for (var i = lid; i < {vertices}; i += 128) {{
                    var value: V;
                    value.position = {position};
                    {vertex_stores}
                    setVertex(i, value);
                }}
                for (var i = lid; i < {primitives}; i += 128) {{
                    setPrimitiveIndices(i, {indices});
                    {set_primitive}
                }}
            }}
            @fragment
            fn fs_main({inputs}) -> @location(0) vec4<u32> {{
                let id = {id};
                var wrong = 0u;
                {comparisons}
                if wrong != 0 {{ atomicStore(&records[id][1], wrong); }}
                atomicAdd(&records[id][0], 1);
                return vec4(1);
            }}"
        )
    }

    fn enables(&self) -> &'static str {
        match (self.clip_distances > 0, self.primitive_index) {
            (false, false) => "",
            (true, false) => "enable clip_distances;",
            (false, true) => "enable primitive_index;",
            (true, true) => "enable clip_distances; enable primitive_index;",
        }
    }

    fn check(&self, output: &Output) {
        if self.clip_distances > 0 {
            output.assert_pixels(|x, y| {
                let [x, y] = [x as f32 / 8.0 - 0.9375, 0.9375 - y as f32 / 8.0];
                let is_visible = (0..self.clip_distances).all(|c| {
                    let angle = core::f32::consts::TAU * c as f32 / self.clip_distances as f32;
                    x * angle.cos() + y * angle.sin() + 0.5 > 0.0
                });
                [u32::from(is_visible); 4]
            });
        }
        let Some(ids) = self.ids() else {
            assert!(output.records[0][0] > 0, "{self:?} draws nothing");
            return;
        };
        for (i, record) in output.records.iter().enumerate() {
            // With fewer than 3 vertices, no triangle has an area.
            let is_hit = (i as u32) < ids && (self.counts[0] > 2 || self.is_points);
            assert_eq!(record[0] > 0, is_hit, "{self:?}, record {i}");
            assert_eq!(
                record[1], UNWRITTEN,
                "{self:?}, record {i}: wrong locations"
            );
        }
    }

    fn topology(&self) -> wgpu::PrimitiveTopology {
        match self.is_points {
            true => wgpu::PrimitiveTopology::PointList,
            false => wgpu::PrimitiveTopology::TriangleList,
        }
    }
}

async fn check_outputs(ctx: &TestingContext, outputs: Outputs) {
    let source = format!(
        "{}
        {} @workgroup_size(128)
        fn ms_main(@builtin(local_invocation_index) lid: u32) {{
            setMeshOutputs({}, {});
            write_outputs(lid);
        }}",
        outputs.source(),
        outputs.attributes(),
        outputs.counts[0],
        outputs.counts[1],
    );
    let program = Program {
        enables: outputs.enables(),
        source: &source,
        topology: outputs.topology(),
        ..Default::default()
    };
    // Other workgroups run at the same time.
    let geometry = Geometry::Mesh {
        task: None,
        mesh: "ms_main",
        grid: [16, 1, 1],
    };
    println!("{outputs:?}");
    let output = render(ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
    outputs.check(&output);
}

/// L01, with the default limits. The largest ones that they allow, and one location less.
#[apply(gpu_test!)]
pub static MESH_LOCATIONS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::PRIMITIVE_INDEX))
    .run_async(|ctx| async move {
        const FULL: [u32; 2] = [256, 256];
        let with_built_ins = |outputs| Outputs {
            cull_primitive: true,
            primitive_index: true,
            ..outputs
        };
        for outputs in [
            Outputs::new(FULL, [8, 0]),
            Outputs::new(FULL, [1, 7]),
            Outputs::new(FULL, [4, 4]),
            Outputs::new(FULL, [7, 0]),
            Outputs::new([3, 1], [8, 0]),
            Outputs::new(FULL, [1, 0]),
            with_built_ins(Outputs::new(FULL, [1, 0])),
            with_built_ins(Outputs::new(FULL, [6, 0])),
            with_built_ins(Outputs::new(FULL, [3, 3])),
        ] {
            check_outputs(&ctx, outputs).await;
        }
    });

/// L01 with clip distances
#[apply(gpu_test!)]
pub static MESH_LOCATIONS_CLIP_DISTANCES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::CLIP_DISTANCES))
    .run_async(|ctx| async move {
        for (clip_distances, locations) in [(7, [1, 0]), (4, [3, 1])] {
            let outputs = Outputs {
                clip_distances,
                ..Outputs::new([256, 256], locations)
            };
            check_outputs(&ctx, outputs).await;
        }
        // L02, with 9 locations
        if ctx.adapter.limits().max_mesh_output_locations >= 9 {
            let ctx = with_limits(&ctx, |limits, _| limits.max_mesh_output_locations = 9).await;
            let outputs = Outputs {
                clip_distances: 8,
                ..Outputs::new([128, 128], [1, 0])
            };
            check_outputs(&ctx, outputs).await;
        }
    });

/// L01 and L04 with points, whose hidden size takes one location
#[apply(gpu_test!)]
pub static MESH_LOCATIONS_POINTS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params().features(wgpu::Features::EXPERIMENTAL_MESH_SHADER_POINTS))
    .run_async(|ctx| async move {
        for (counts, locations) in [
            ([256, 256], [7, 0]),
            ([256, 256], [2, 5]),
            ([1, 1], [7, 0]),
            ([1, 256], [1, 6]),
        ] {
            let outputs = Outputs {
                is_points: true,
                ..Outputs::new(counts, locations)
            };
            check_outputs(&ctx, outputs).await;
        }
    });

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
            // Pipelines take long to compile on lavapipe, so it only gets one from the middle here.
            let (first, tested) = match limit {
                _ if ctx.adapter_info.driver == "llvmpipe" => (splits.len() / 2, 1),
                0..=8 => (0, 8),
                _ => (0, 3),
            };
            let step = splits.len().div_ceil(tested);
            for split in splits.iter().skip(first).step_by(step) {
                check_outputs(&ctx, Outputs::new(counts, *split)).await;
            }
            check_outputs(&ctx, Outputs::new(counts, *splits.last().unwrap())).await;
        }
    });

fn params_with_locations(mesh_output: u32, inter_stage: u32) -> TestParameters {
    mesh_params().limits(wgpu::Limits {
        max_mesh_output_locations: mesh_output,
        max_inter_stage_shader_variables: inter_stage,
        ..wgpu::Limits::default().using_recommended_minimum_mesh_shader_values()
    })
}

/// The cases of section 8.4 that need more than the default. Those that the adapter doesn't have
/// enough locations for are left out.
async fn check_raised(ctx: &TestingContext, cases: &[([u32; 2], [u32; 2])]) {
    let ctx = with_limits(ctx, |limits, adapter| {
        limits.max_mesh_output_locations = adapter.max_mesh_output_locations;
        limits.max_inter_stage_shader_variables = adapter.max_inter_stage_shader_variables;
    })
    .await;
    for &(counts, locations) in cases {
        let outputs = Outputs::new(counts, locations);
        let [vertex, primitive] = locations;
        let limits = &ctx.device_limits;
        if vertex + primitive > limits.max_mesh_output_locations
            || vertex - 1 + primitive > limits.max_inter_stage_shader_variables
        {
            println!("skipped: {outputs:?}");
            continue;
        }
        check_outputs(&ctx, outputs).await;
    }
}

/// L02, up to 16 locations
#[apply(gpu_test!)]
pub static MESH_LOCATIONS_RAISED: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let cases = [
            ([255, 255], [8, 0]),
            ([128, 128], [8, 8]),
            ([128, 128], [15, 1]),
            ([128, 128], [15, 0]),
            ([224, 32], [8, 8]),
            ([1, 256], [8, 7]),
            ([160, 1], [12, 4]),
        ];
        check_raised(&ctx, &cases).await;
    });

/// L02, 30 locations
#[apply(gpu_test!)]
pub static MESH_LOCATIONS_RAISED_FEW_VERTICES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(params_with_locations(30, 29))
    .run_async(|ctx| async move {
        let cases = [
            ([64, 124], [28, 2]),
            ([64, 128], [28, 2]),
            ([96, 32], [20, 4]),
        ];
        check_raised(&ctx, &cases).await;
    });

/// L02, 31 locations. Apart from the others, because lavapipe compiles these slowly.
#[apply(gpu_test!)]
pub static MESH_LOCATIONS_RAISED_MOST: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(params_with_locations(31, 30))
    .run_async(|ctx| async move {
        let cases = [
            ([64, 64], [31, 0]),
            ([64, 64], [1, 30]),
            ([33, 33], [31, 0]),
            ([32, 32], [31, 0]),
        ];
        check_raised(&ctx, &cases).await;
    });

/// L02, case 47: the highest location number, in the vertices and in the primitives.
#[apply(gpu_test!)]
pub static MESH_HIGHEST_LOCATION: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(params_with_locations(8, 31))
    .run_async(|ctx| async move {
        for (vertex, primitive) in [
            ("@location(30) @interpolate(flat, first) a: u32,", ""),
            ("", "@location(30) @interpolate(per_primitive) a: u32,"),
        ] {
            let in_vertex = !vertex.is_empty();
            let source = format!(
                "
                struct V {{ @builtin(position) position: vec4<f32>, {vertex} }}
                struct P {{ @builtin(cull_primitive) cull: bool, {primitive} }}
                struct Input {{ {vertex} {primitive} }}
                @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
                fn ms_main() {{
                    setMeshOutputs(3, 1);
                    for (var i = 0u; i < 3; i++) {{
                        var v: V;
                        v.position = fullscreen(i);
                        {set_vertex}
                        setVertex(i, v);
                    }}
                    setPrimitiveIndices(0, vec3(0, 1, 2));
                    var p: P;
                    {set_primitive}
                    setPrimitive(0, p);
                }}
                @fragment
                fn fs_main(input: Input) -> @location(0) vec4<u32> {{
                    atomicStore(&records[0][1], input.a);
                    atomicAdd(&records[0][0], 1);
                    return vec4(1);
                }}",
                set_vertex = if in_vertex { "v.a = 3030;" } else { "" },
                set_primitive = if in_vertex { "" } else { "p.a = 3030;" },
            );
            let program = Program {
                source: &source,
                ..Default::default()
            };
            let draw = Draw::new(Geometry::mesh("ms_main"), "fs_main");
            let output = render(&ctx, &program, &[draw]).await;
            output.assert_record(0, &[3030]);
        }
    });

/// L12. Does nothing if the adapter has no more than the default.
#[apply(gpu_test!)]
pub static MESH_ADAPTER_PAYLOAD: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let size = ctx.adapter.limits().max_task_payload_size;
        if size == ctx.device_limits.max_task_payload_size {
            println!("the adapter has the default of {size} bytes");
            return;
        }
        let ctx = with_limits(&ctx, |limits, adapter| {
            limits.max_task_payload_size = adapter.max_task_payload_size;
        })
        .await;
        let count = size / 4;
        println!("{size} bytes");
        let source = format!(
            "
            struct V {{ @builtin(position) position: vec4<f32> }}
            var<task_payload> payload: array<u32, {count}>;

            fn word(i: u32) -> u32 {{ return (i + params.x) * 2654435761u; }}

            @task @payload(payload) @workgroup_size(128)
            fn ts_main(@builtin(local_invocation_index) lid: u32) {{
                for (var i = lid; i < {count}; i += 128) {{ payload[i] = word(i); }}
                emitMeshTasks(1, 1, 1);
            }}
            @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload)
            @workgroup_size(128)
            fn ms_main(@builtin(local_invocation_index) lid: u32) {{
                setMeshOutputs(0, 0);
                var right = 0u;
                for (var i = lid; i < {count}; i += 128) {{ right += u32(payload[i] == word(i)); }}
                atomicAdd(&records[0][1], right);
            }}
            @fragment
            fn fs_main() -> @location(0) vec4<u32> {{ return vec4(1); }}"
        );
        let program = Program {
            source: &source,
            // The code that zeroes the payload takes lavapipe over 30 seconds to compile, and
            // every word is written here.
            zero_initialize_workgroup_memory: ctx.adapter_info.driver != "llvmpipe",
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
        assert_eq!(output.records[0][1].wrapping_sub(UNWRITTEN), count);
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

/// L20 and R13. Each invocation appears once.
#[apply(gpu_test!)]
pub static MESH_WORKGROUP_SHAPES: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        for [x, y, z] in [
            [128, 1, 1],
            [1, 128, 1],
            [1, 1, 128],
            [2, 4, 16],
            [8, 4, 4],
            [5, 5, 5],
            [1, 1, 127],
            [1, 1, 1],
        ] {
            println!("{x}x{y}x{z}");
            let source = format!(
                "
                struct V {{ @builtin(position) position: vec4<f32> }}
                var<task_payload> payload: u32;
                fn log(first: u32, lid: u32, local: vec3<u32>) {{
                    if any(local >= vec3({x}u, {y}u, {z}u))
                        || lid != local.x + {x} * (local.y + {y} * local.z) {{
                        atomicStore(&records[255][1], lid);
                    }}
                    log_run(first + lid);
                }}
                @task @payload(payload) @workgroup_size({x}, {y}, {z})
                fn ts_main(
                    @builtin(local_invocation_index) lid: u32,
                    @builtin(local_invocation_id) local: vec3<u32>,
                ) {{
                    log(0, lid, local);
                    emitMeshTasks(1, 1, 1);
                }}
                @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload)
                @workgroup_size({x}, {y}, {z})
                fn ms_main(
                    @builtin(local_invocation_index) lid: u32,
                    @builtin(local_invocation_id) local: vec3<u32>,
                ) {{
                    setMeshOutputs(0, 0);
                    log(1000, lid, local);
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
                grid: [1; 3],
            };
            let output = render(&ctx, &program, &[Draw::new(geometry, "fs_main")]).await;
            let count = x * y * z;
            output.assert_runs((0..count).chain(1000..1000 + count));
        }
    });

/// How many words of memory the stages use, and how many workgroups there are.
#[derive(Clone, Copy, Debug)]
struct Memory {
    /// Without a payload, there is no task shader.
    payload: Option<u32>,
    task: u32,
    mesh: u32,
    /// How many task workgroups there are, and how many mesh workgroups each of them emits
    grid: [u32; 2],
    has_num_workgroups: bool,
}

/// 128 invocations write all of the memory, and then each checks what another one wrote. The second
/// draw also checks that it doesn't see what the first one wrote.
async fn check_memory(ctx: &TestingContext, mut memory: Memory, outputs: Outputs) {
    // Compiling the code that zeroes the full sizes takes lavapipe over a minute.
    if ctx.adapter_info.driver == "llvmpipe" {
        memory.payload = memory.payload.map(|words| words.min(500));
        memory.task = memory.task.min(500);
        memory.mesh = memory.mesh.min(500);
    }
    println!("{memory:?}, {outputs:?}");
    let Memory {
        payload,
        task,
        mesh,
        grid,
        has_num_workgroups,
    } = memory;
    let [task_count, emitted] = grid;
    let payload_words = payload.unwrap_or(1);
    let source = format!(
        "{}
        var<task_payload> payload: array<u32, {payload_words}>;
        var<workgroup> task_words: array<u32, {task}>;
        var<workgroup> mesh_words: array<u32, {mesh}>;

        fn word(i: u32, seed: u32) -> u32 {{ return (i + seed) * 2654435761u; }}
        // Stores the results where the fragment shader doesn't.
        fn report(stage: u32, leftovers: u32, wrong: u32) {{
            if leftovers != 0 {{ atomicStore(&records[0][2 + 3 * stage], leftovers); }}
            if wrong != 0 {{ atomicStore(&records[0][3 + 3 * stage], wrong); }}
            atomicAdd(&records[0][4 + 3 * stage], 1);
        }}
        // Word 0 of the payload is the seed.
        fn check_payload(lid: u32, seed: u32) -> u32 {{
            var wrong = 0u;
            for (var i = lid; i < {payload_words}; i += 128) {{
                wrong += u32(i > 0 && payload[i] != word(i, seed));
            }}
            return wrong;
        }}

        @task @payload(payload) @workgroup_size(128)
        fn ts_main(
            @builtin(local_invocation_index) lid: u32,
            @builtin(workgroup_id) id: vec3<u32>,
        ) {{
            let seed = 1000 * id.x + 1;
            var leftovers = 0u;
            for (var i = lid; i < {task}; i += 128) {{ leftovers |= task_words[i]; }}
            for (var i = lid; i < {payload_words}; i += 128) {{ leftovers |= payload[i]; }}
            workgroupBarrier();
            for (var i = lid; i < {task}; i += 128) {{ task_words[i] = word(i, ~seed); }}
            for (var i = lid; i < {payload_words}; i += 128) {{ payload[i] = word(i, seed); }}
            if lid == 0 {{ payload[0] = seed; }}
            workgroupBarrier();
            let other = (lid + 77) % 128;
            var wrong = check_payload(other, seed);
            for (var i = other; i < {task}; i += 128) {{
                wrong += u32(task_words[i] != word(i, ~seed));
            }}
            report(0, leftovers, wrong);
            emitMeshTasks({emitted}, 1, 1);
        }}

        {} {} @workgroup_size(128)
        fn ms_main(
            @builtin(local_invocation_index) lid: u32,
            @builtin(workgroup_id) id: vec3<u32>,
            {}
        ) {{
            setMeshOutputs({}, {});
            let seed = 1000 * id.x + 1;
            var leftovers = 0u;
            for (var i = lid; i < {mesh}; i += 128) {{ leftovers |= mesh_words[i]; }}
            workgroupBarrier();
            for (var i = lid; i < {mesh}; i += 128) {{ mesh_words[i] = word(i, seed); }}
            workgroupBarrier();
            let other = (lid + 77) % 128;
            var wrong = 0u;
            for (var i = other; i < {mesh}; i += 128) {{
                wrong += u32(mesh_words[i] != word(i, seed));
            }}
            {}
            {}
            report(1, leftovers, wrong);
            write_outputs(lid);
        }}",
        outputs.source(),
        outputs.attributes(),
        payload.map_or("", |_| "@payload(payload)"),
        match has_num_workgroups {
            true => "@builtin(num_workgroups) grid: vec3<u32>,",
            false => "",
        },
        outputs.counts[0],
        outputs.counts[1],
        payload.map_or("", |_| "wrong += check_payload(other, payload[0]);"),
        match has_num_workgroups {
            true => format!("wrong += u32(any(grid != vec3({emitted}u, 1, 1)));"),
            false => String::new(),
        },
    );
    let program = Program {
        source: &source,
        ..Default::default()
    };
    let geometry = Geometry::Mesh {
        task: payload.map(|_| "ts_main"),
        mesh: "ms_main",
        grid: match payload {
            Some(_) => [task_count, 1, 1],
            None => [emitted, 1, 1],
        },
    };
    let draw = Draw {
        times: 2,
        ..Draw::new(geometry, "fs_main")
    };
    let output = render(ctx, &program, &[draw]).await;
    outputs.check(&output);
    let runs = match payload {
        Some(_) => [task_count, task_count * emitted],
        None => [0, emitted],
    };
    for (stage, runs) in runs.into_iter().enumerate() {
        let results = &output.records[0][2 + 3 * stage..][..3];
        assert_eq!(results[1], UNWRITTEN, "stage {stage}: wrong words");
        assert_eq!(
            results[2].wrapping_sub(UNWRITTEN),
            draw.times * runs * 128,
            "stage {stage}: invocations"
        );
        assert_eq!(results[0], UNWRITTEN, "stage {stage}: leftovers");
    }
}

/// The largest default payload, and the memory that fits next to it
const LARGEST_PAYLOAD: Memory = Memory {
    payload: Some(3836),
    task: 4352,
    mesh: 3328,
    grid: [2, 2],
    has_num_workgroups: false,
};
const NO_PAYLOAD: Memory = Memory {
    payload: None,
    task: 1,
    mesh: 7164,
    grid: [1, 4],
    has_num_workgroups: false,
};

/// L11 and L21 to L23. Each of these is exactly at both limits for workgroup memory.
#[apply(gpu_test!)]
pub static MESH_FULL_MEMORY: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        let limits = &ctx.device_limits;
        assert_eq!(limits.max_task_payload_size, 4 * 3836);
        for memory in [
            LARGEST_PAYLOAD,
            Memory {
                payload: Some(1),
                task: 8184,
                mesh: 7160,
                ..LARGEST_PAYLOAD
            },
            Memory {
                payload: Some(5),
                task: 8180,
                mesh: 7156,
                ..LARGEST_PAYLOAD
            },
            NO_PAYLOAD,
        ] {
            let payload = memory.payload.map_or(0, |words| words.next_multiple_of(4));
            assert_eq!(
                4 * (payload + memory.mesh),
                limits.max_mesh_workgroup_storage_size
            );
            if memory.payload.is_some() {
                assert_eq!(
                    4 * (payload + memory.task),
                    limits.max_task_workgroup_storage_size
                );
            }
            check_memory(&ctx, memory, Outputs::new([3, 1], [2, 0])).await;
        }
    });

const EVERYTHING: Memory = Memory {
    has_num_workgroups: true,
    ..LARGEST_PAYLOAD
};

/// L30 and L31: memory, payload and outputs at their limits at the same time. On D3D12, payload
/// and outputs then take 48124 of 48128 bytes. Metal doesn't count the payload, so its largest
/// case is the one without.
#[apply(gpu_test!)]
pub static MESH_EVERYTHING_FULL: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(|ctx| async move {
        // Drivers may run out of internal memory.
        let many = Memory {
            grid: [10, 100],
            ..EVERYTHING
        };
        for memory in [LARGEST_PAYLOAD, many, NO_PAYLOAD] {
            check_memory(&ctx, memory, Outputs::new([256, 256], [4, 4])).await;
        }
    });

/// L32. Does nothing if the adapter doesn't support as many locations.
#[apply(gpu_test!)]
pub static MESH_EVERYTHING_FULL_WITH_MOST_LOCATIONS: GpuTestConfiguration =
    GpuTestConfiguration::new()
        .parameters(mesh_params())
        .run_async(|ctx| async move {
            if ctx.adapter.limits().max_mesh_output_locations < 30 {
                return;
            }
            let ctx = with_limits(&ctx, |limits, _| {
                limits.max_mesh_output_locations = 30;
                limits.max_inter_stage_shader_variables = 29;
            })
            .await;
            check_memory(&ctx, EVERYTHING, Outputs::new([64, 124], [28, 2])).await;
        });
