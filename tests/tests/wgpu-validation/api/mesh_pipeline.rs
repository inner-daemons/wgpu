//! Tests of the checks when a mesh pipeline is created. The names of the groups, such as C01, are
//! those of `docs/mesh-shader-rework-tests.md`.

use core::{fmt::Write as _, num::NonZeroU32};

use wgpu::*;
use wgpu_test::{fail, valid};

use PrimitiveTopology::{LineList, LineStrip, PointList, TriangleList, TriangleStrip};

pub fn mesh_limits() -> Limits {
    Limits::defaults().using_recommended_minimum_mesh_shader_values()
}

/// A device with mesh shaders and everything that they can use.
pub fn mesh_device(limits: Limits) -> Device {
    let features = Features::EXPERIMENTAL_MESH_SHADER
        | Features::EXPERIMENTAL_MESH_SHADER_POINTS
        | Features::PRIMITIVE_INDEX
        | Features::SHADER_DRAW_INDEX
        | Features::CLIP_DISTANCES
        | Features::SHADER_F16
        | Features::SHADER_F64
        | Features::SHADER_INT64;
    device_with(features, limits).0
}

/// A device, and the queue that has to live as long as commands are recorded.
pub fn device_with(features: Features, limits: Limits) -> (Device, Queue) {
    Device::noop(&DeviceDescriptor {
        required_features: features,
        required_limits: limits,
        // SAFETY: the noop backend does not execute anything.
        experimental_features: unsafe { ExperimentalFeatures::enabled() },
        ..Default::default()
    })
}

/// A pipeline with the entry points `ts_main`, `ms_main` and `fs_main`.
#[derive(Clone, Copy)]
pub struct Pipeline<'a> {
    pub source: &'a str,
    /// The module of the task shader, if it's a different one.
    pub task_source: Option<&'a str>,
    pub task: bool,
    pub fragment: bool,
    pub topology: PrimitiveTopology,
    pub strip_index_format: Option<IndexFormat>,
    pub bias: i32,
    pub multiview_mask: u32,
    pub constants: &'a [(&'a str, f64)],
    pub layout: Option<&'a PipelineLayout>,
}

impl Default for Pipeline<'_> {
    fn default() -> Self {
        Self {
            source: "",
            task_source: None,
            task: false,
            fragment: false,
            topology: TriangleList,
            strip_index_format: None,
            bias: 0,
            multiview_mask: 0,
            constants: &[],
            layout: None,
        }
    }
}

impl Pipeline<'_> {
    fn create_with(
        &self,
        device: &Device,
        task: Option<&ShaderModule>,
        mesh: &ShaderModule,
        fragment: Option<&ShaderModule>,
    ) -> RenderPipeline {
        let compilation_options = PipelineCompilationOptions {
            constants: self.constants,
            ..Default::default()
        };
        device.create_mesh_pipeline(&MeshPipelineDescriptor {
            label: None,
            layout: self.layout,
            task: task.map(|module| TaskState {
                module,
                entry_point: Some("ts_main"),
                compilation_options: compilation_options.clone(),
            }),
            mesh: MeshState {
                module: mesh,
                entry_point: Some("ms_main"),
                compilation_options: compilation_options.clone(),
            },
            fragment: fragment.map(|module| FragmentState {
                module,
                entry_point: Some("fs_main"),
                compilation_options: compilation_options.clone(),
                targets: &[],
            }),
            primitive: PrimitiveState {
                topology: self.topology,
                strip_index_format: self.strip_index_format,
                ..Default::default()
            },
            depth_stencil: Some(DepthStencilState {
                format: TextureFormat::Depth32Float,
                depth_write_enabled: Some(true),
                depth_compare: Some(CompareFunction::Always),
                stencil: StencilState::default(),
                bias: DepthBiasState {
                    constant: self.bias,
                    ..Default::default()
                },
            }),
            multisample: MultisampleState::default(),
            multiview_mask: NonZeroU32::new(self.multiview_mask),
            cache: None,
        })
    }

    pub fn create(&self, device: &Device) -> RenderPipeline {
        let module = |source: &str| {
            device.create_shader_module(ShaderModuleDescriptor {
                label: None,
                source: ShaderSource::Wgsl(source.into()),
            })
        };
        let mesh = module(self.source);
        let task_module = self.task_source.map(module);
        self.create_with(
            device,
            self.task.then(|| task_module.as_ref().unwrap_or(&mesh)),
            &mesh,
            self.fragment.then_some(&mesh),
        )
    }

    /// Checks that the pipeline is valid, or that each part of `expected` is in the error.
    #[track_caller]
    fn check(&self, device: &Device, expected: Option<&[&str]>) {
        let scope = device.push_error_scope(ErrorFilter::Validation);
        self.create(device);
        let error = pollster::block_on(scope.pop()).map(|error| error.to_string());
        let source = self.source;
        match (error, expected) {
            (None, None) => {}
            (Some(error), None) => panic!("unexpected error: {error}\n{source}"),
            (None, Some(expected)) => panic!("expected an error with {expected:?}\n{source}"),
            (Some(error), Some(expected)) => {
                for part in expected {
                    assert!(error.contains(part), "no {part:?} in {error}\n{source}");
                }
            }
        }
    }

    #[track_caller]
    fn valid(&self, device: &Device) {
        self.check(device, None);
    }

    #[track_caller]
    fn fail(&self, device: &Device, expected: &[&str]) {
        self.check(device, Some(expected));
    }
}

const ENABLE: &str = "
enable f16;
enable clip_distances;
enable draw_index;
enable primitive_index;
enable wgpu_f64;
enable wgpu_int64;
enable wgpu_mesh_shader;
";

/// The outputs of a mesh shader, without the position.
#[derive(Clone, Copy)]
struct Outputs {
    topology: PrimitiveTopology,
    max: [u32; 2],
    /// The user-defined outputs of `V` and `P`.
    user_defined: [u32; 2],
    ty: &'static str,
    /// The first location in `V`. Those of `P` follow.
    first_location: u32,
    clip_distances: u32,
    cull_primitive: bool,
    primitive_index: bool,
    view_index: bool,
    local_invocation_index: bool,
}

impl Default for Outputs {
    fn default() -> Self {
        Self {
            topology: TriangleList,
            max: [1, 1],
            user_defined: [0, 0],
            ty: "vec4<f32>",
            first_location: 0,
            clip_distances: 0,
            cull_primitive: false,
            primitive_index: false,
            view_index: false,
            local_invocation_index: false,
        }
    }
}

impl Outputs {
    /// Returns outputs with the given number of counted locations, including the position.
    fn counted(max: [u32; 2], [vertex, primitive]: [u32; 2]) -> Self {
        Self {
            max,
            user_defined: [vertex - 1, primitive],
            ..Default::default()
        }
    }

    fn source(&self) -> String {
        let mut location = self.first_location;
        let mut members = |count, attribute| {
            let mut members = String::new();
            for _ in 0..count {
                writeln!(
                    members,
                    "@location({location}) {attribute} a{location}: {},",
                    self.ty
                )
                .unwrap();
                location += 1;
            }
            members
        };
        let mut vertex = members(self.user_defined[0], "@interpolate(flat)");
        let mut primitive = members(self.user_defined[1], "@interpolate(per_primitive)");
        if self.clip_distances > 0 {
            let count = self.clip_distances;
            writeln!(vertex, "@builtin(clip_distances) c: array<f32, {count}>,").unwrap();
        }
        if self.cull_primitive {
            primitive += "@builtin(cull_primitive) cull: bool,";
        }
        if self.primitive_index {
            primitive += "@builtin(primitive_index) index: u32,";
        }
        let (primitive, primitive_type) = if primitive.is_empty() {
            (String::new(), "")
        } else {
            (format!("struct P {{ {primitive} }}"), ", P")
        };
        let topology = match self.topology {
            PointList => "points",
            LineList => "lines",
            _ => "triangles",
        };
        let mut inputs = String::new();
        if self.view_index {
            inputs += "@builtin(view_index) view: u32,";
        }
        if self.local_invocation_index {
            inputs += "@builtin(local_invocation_index) lid: u32,";
        }
        let [max_vertices, max_primitives] = self.max;
        format!(
            "{ENABLE}
            struct V {{ @builtin(position) position: vec4<f32>, {vertex} }}
            {primitive}
            @mesh({topology})
            @vertices({max_vertices}, V)
            @primitives({max_primitives}{primitive_type})
            @workgroup_size(1)
            fn ms_main({inputs}) {{ setMeshOutputs(0, 0); }}"
        )
    }

    #[track_caller]
    fn check(&self, device: &Device, multiview_mask: u32, expected: Option<&[&str]>) {
        Pipeline {
            source: &self.source(),
            topology: self.topology,
            multiview_mask,
            ..Default::default()
        }
        .check(device, expected);
    }
}

/// A task and a mesh shader. `task` and `mesh` are their attributes and what's in their bodies.
fn stages(items: &str, task: [&str; 2], mesh: [&str; 2]) -> String {
    format!(
        "{ENABLE}
        {items}
        struct V {{ @builtin(position) position: vec4<f32> }}
        @task {}
        fn ts_main() {{ {} emitMeshTasks(1, 1, 1); }}
        @mesh(triangles) @vertices(3, V) @primitives(1) {}
        fn ms_main() {{ setMeshOutputs(0, 0); {} }}",
        task[0], task[1], mesh[0], mesh[1]
    )
}

const PAYLOAD_MISMATCH: &str = "doesn't match the task stage";

/// C01
#[test]
fn payload_on_both_sides() {
    let device = mesh_device(mesh_limits());
    let task = ["@payload(payload) @workgroup_size(1)", ""];
    let with = stages("var<task_payload> payload: u32;", task, task);
    let without = stages(
        "var<task_payload> payload: u32;",
        task,
        ["@workgroup_size(1)", ""],
    );
    let pipeline = |source, task| Pipeline {
        source,
        task,
        ..Default::default()
    };
    pipeline(&with, true).valid(&device);
    pipeline(&without, false).valid(&device);
    pipeline(&with, false).fail(
        &device,
        &[
            PAYLOAD_MISMATCH,
            "declares a task payload of 4 bytes",
            "has no task payload",
        ],
    );
    pipeline(&without, true).fail(&device, &[PAYLOAD_MISMATCH, "declares no task payload"]);
}

/// C02
#[test]
fn payload_types() {
    let device = mesh_device(mesh_limits());
    let check = |task: [&str; 2], mesh: [&str; 2], same: bool| {
        let attributes = ["@payload(payload) @workgroup_size(1)", ""];
        let source = |[items, ty]: [&str; 2]| {
            stages(
                &format!("{items} var<task_payload> payload: {ty};"),
                attributes,
                attributes,
            )
        };
        let pipeline = Pipeline {
            source: &source(mesh),
            task_source: Some(&source(task)),
            task: true,
            ..Default::default()
        };
        if same {
            pipeline.valid(&device);
        } else {
            pipeline.fail(&device, &[PAYLOAD_MISMATCH]);
        }
    };

    const NESTED: &str = "
        struct A { x: u32, y: vec3<f32> }
        struct B { a: A, b: array<A, 3>, c: mat2x3<f32> }";
    // The same types with other names, declared twice and in another order.
    const RENAMED: &str = "
        alias Row = vec3<f32>;
        struct Outer { p: Inner, q: array<Same, 3>, r: mat2x3<f32> }
        struct Unused { m: mat4x4<f32> }
        struct Same { d: u32, e: Row }
        struct Inner { f: u32, g: vec3<f32> }";
    check([NESTED, "B"], [RENAMED, "Outer"], true);
    check([RENAMED, "Outer"], [NESTED, "B"], true);
    check([NESTED, "A"], [RENAMED, "Same"], true);

    for [task, mesh] in [
        ["array<u32, 4>", "array<u32, 5>"],
        ["vec3<f32>", "vec4<f32>"],
        ["u32", "bool"],
        ["u32", "f32"],
        ["u32", "i32"],
        ["vec4<bool>", "vec4<u32>"],
        ["mat2x4<f32>", "array<vec4<f32>, 2>"],
        ["vec4<u32>", "array<u32, 4>"],
        ["array<vec2<u32>, 4>", "array<vec4<u32>, 2>"],
        ["Mixed", "array<u32, 8>"],
        ["Mixed", "Reordered"],
        ["Mixed", "Longer"],
        ["Packed", "Spread"],
        ["Packed", "Padded"],
        ["array<Packed, 2>", "array<Padded, 2>"],
        ["Pair", "OtherPair"],
        ["SecondLarger", "LastLarger"],
        // Only the length of an array differs, and the padding after it.
        ["Two", "Three"],
        ["array<Two, 2>", "array<Three, 2>"],
        // Only the padding at the end of a member differs.
        ["OuterTight", "OuterLoose"],
        ["array<OuterTight, 2>", "array<OuterLoose, 2>"],
    ] {
        const ITEMS: &str = "
            struct Mixed { a: f32, b: vec4<f32> }
            struct Reordered { b: vec4<f32>, a: f32 }
            struct Longer { a: f32, b: vec4<f32>, c: f32 }
            struct Packed { a: u32, b: u32 }
            struct Spread { a: u32, @align(16) b: u32 }
            struct Padded { a: u32, @size(8) b: u32 }
            struct Wrapped { a: u32 }
            struct Pair { a: Wrapped, b: u32 }
            struct OtherPair { a: u32, b: Wrapped }
            struct SecondLarger { a: u32, @size(8) b: u32, c: u32 }
            struct LastLarger { a: u32, b: u32, @size(8) c: u32 }
            struct Two { a: array<u32, 2>, @align(16) b: u32 }
            struct Three { a: array<u32, 3>, @align(16) b: u32 }
            struct Tight { a: u32 }
            struct Loose { @size(8) a: u32 }
            struct OuterTight { a: Tight, @align(16) b: u32 }
            struct OuterLoose { a: Loose, @align(16) b: u32 }";
        check([ITEMS, task], [ITEMS, mesh], false);
        check([ITEMS, mesh], [ITEMS, task], false);
        check([ITEMS, task], [ITEMS, task], true);
        check([ITEMS, mesh], [ITEMS, mesh], true);
    }

    // The error says so if only the types differ.
    let source = stages(
        "var<task_payload> a: vec4<u32>; var<task_payload> b: vec4<f32>;",
        ["@payload(a) @workgroup_size(1)", ""],
        ["@payload(b) @workgroup_size(1)", ""],
    );
    Pipeline {
        source: &source,
        task: true,
        ..Default::default()
    }
    .fail(&device, &["16 bytes", "Their types must be the same"]);
}

/// C02: a type with many paths to the same types. The tests of wgpu-core have more of them.
#[test]
fn payload_types_with_many_paths() {
    let device = mesh_device(mesh_limits());
    let attributes = ["@payload(payload) @workgroup_size(1)", ""];
    let check = |items: &str, ty: &str, expected: Option<&[&str]>| {
        Pipeline {
            source: &stages(
                &format!("{items} var<task_payload> payload: {ty};"),
                attributes,
                attributes,
            ),
            task: true,
            ..Default::default()
        }
        .check(&device, expected);
    };

    let mut items = "struct S0 { a: u32 }\n".to_string();
    for i in 1..=12 {
        writeln!(items, "struct S{i} {{ a: S{0}, b: S{0} }}", i - 1).unwrap();
    }
    check(&items, "S11", None);
    check(&items, "S12", Some(&["max_task_payload_size", "16384"]));
}

/// C03 and C04
#[test]
fn topologies() {
    let device = mesh_device(mesh_limits());
    for shader in [TriangleList, LineList, PointList] {
        let source = Outputs {
            topology: shader,
            ..Default::default()
        }
        .source();
        for topology in [TriangleList, TriangleStrip, LineList, LineStrip, PointList] {
            let pipeline = Pipeline {
                source: &source,
                topology,
                ..Default::default()
            };
            if topology == shader {
                pipeline.valid(&device);
                Pipeline {
                    strip_index_format: Some(IndexFormat::Uint16),
                    ..pipeline
                }
                .fail(&device, &["Strip index format"]);
            } else {
                pipeline.fail(&device, &["primitive topology", "must match"]);
            }
        }
    }
}

/// C12
#[test]
fn depth_bias() {
    let device = mesh_device(mesh_limits());
    for topology in [TriangleList, LineList, PointList] {
        let source = Outputs {
            topology,
            ..Default::default()
        }
        .source();
        let pipeline = Pipeline {
            source: &source,
            topology,
            bias: 1,
            ..Default::default()
        };
        if topology == TriangleList {
            pipeline.valid(&device);
        } else {
            pipeline.fail(&device, &["Depth bias"]);
        }
    }
}

/// C05
#[test]
fn fragment_inputs() {
    let device = mesh_device(mesh_limits());
    let source = |input: &str| {
        format!(
            "{ENABLE}
            struct V {{
                @builtin(position) position: vec4<f32>,
                @location(0) smooth_: vec4<f32>,
                @location(1) @interpolate(flat) flat_: u32,
                @location(4) @interpolate(flat, either) either: f32,
            }}
            struct P {{
                @location(2) @interpolate(per_primitive) id: u32,
                @location(3) @interpolate(per_primitive) color: vec4<f32>,
            }}
            @mesh(triangles) @vertices(3, V) @primitives(1, P) @workgroup_size(1)
            fn ms_main() {{ setMeshOutputs(0, 0); }}
            @fragment fn fs_main({input}) {{}}"
        )
    };
    let per_primitive = "@interpolate(per_primitive)";
    let flat = "@interpolate(flat)";
    for (input, expected) in [
        ("", None),
        ("v: V, p: P", None),
        ("@location(0) a: vec4<f32>", None),
        (&format!("@location(3) {per_primitive} a: vec4<f32>"), None),
        (&format!("@location(2) {per_primitive} a: u32"), None),
        (&format!("@location(1) {flat} a: u32"), None),
        ("@location(5) a: f32", Some("not provided")),
        ("@location(0) a: vec3<f32>", Some("type")),
        (
            &format!("@location(2) {per_primitive} a: i32"),
            Some("type"),
        ),
        (
            &format!("@location(3) {per_primitive} a: vec3<f32>"),
            Some("type"),
        ),
        (
            &format!("@location(3) {flat} a: vec4<f32>"),
            Some("per_primitive=true, but shader expects per_primitive=false"),
        ),
        (
            "@location(3) a: vec4<f32>",
            Some("per_primitive=true, but shader expects per_primitive=false"),
        ),
        (
            &format!("@location(1) {per_primitive} a: u32"),
            Some("per_primitive=false, but shader expects per_primitive=true"),
        ),
        (
            &format!("@location(0) {per_primitive} a: vec4<f32>"),
            Some("per_primitive=false, but shader expects per_primitive=true"),
        ),
        (
            &format!("@location(0) {flat} a: vec4<f32>"),
            Some("interpolation"),
        ),
        (
            "@location(4) @interpolate(flat, first) a: f32",
            Some("sampling"),
        ),
    ] {
        let source = source(input);
        let pipeline = Pipeline {
            source: &source,
            fragment: true,
            ..Default::default()
        };
        match expected {
            None => pipeline.valid(&device),
            Some(message) => pipeline.fail(&device, &[message]),
        }
    }

    // A vertex shader has no per-primitive outputs.
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: ShaderSource::Wgsl(
            "enable wgpu_mesh_shader;
            struct V { @builtin(position) position: vec4f, @location(0) @interpolate(flat) a: u32 }
            @vertex fn vs() -> V { return V(); }
            @fragment fn fs(@location(0) @interpolate(per_primitive) a: u32) {}"
                .into(),
        ),
    });
    fail(
        &device,
        || {
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: None,
                layout: None,
                vertex: VertexState {
                    module: &module,
                    entry_point: None,
                    compilation_options: Default::default(),
                    buffers: &[],
                },
                fragment: Some(FragmentState {
                    module: &module,
                    entry_point: None,
                    compilation_options: Default::default(),
                    targets: &[Some(ColorTargetState {
                        format: TextureFormat::Rgba8Unorm,
                        blend: None,
                        write_mask: ColorWrites::empty(),
                    })],
                }),
                primitive: PrimitiveState::default(),
                depth_stencil: None,
                multisample: MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        },
        Some("per_primitive=false, but shader expects per_primitive=true"),
    );
}

/// C06
#[test]
fn primitive_index() {
    let device = mesh_device(mesh_limits());
    for (writes, fragment, reads, is_valid) in [
        (true, true, true, true),
        (false, true, false, true),
        (true, false, false, true),
        (true, true, false, true),
        (false, true, true, false),
    ] {
        let mut source = Outputs {
            primitive_index: writes,
            cull_primitive: true,
            ..Default::default()
        }
        .source();
        let input = if reads {
            "@builtin(primitive_index) index: u32"
        } else {
            ""
        };
        writeln!(source, "@fragment fn fs_main({input}) {{}}").unwrap();
        let pipeline = Pipeline {
            source: &source,
            fragment,
            ..Default::default()
        };
        if is_valid {
            pipeline.valid(&device);
        } else {
            pipeline.fail(&device, &["Primitive index can only be used"]);
        }
    }
}

/// C07
#[test]
fn draw_index() {
    let device = mesh_device(mesh_limits());
    let source = |task_input: &str, mesh_payload: &str, mesh_input: &str| {
        format!(
            "{ENABLE}
            struct V {{ @builtin(position) position: vec4<f32> }}
            var<task_payload> payload: u32;
            @task @payload(payload) @workgroup_size(1)
            fn ts_main({task_input}) {{ emitMeshTasks(1, 1, 1); }}
            @mesh(triangles) @vertices(3, V) @primitives(1) {mesh_payload} @workgroup_size(1)
            fn ms_main({mesh_input}) {{ setMeshOutputs(0, 0); }}"
        )
    };
    let input = "@builtin(draw_index) index: u32";
    for (source, task, expected) in [
        (source(input, "@payload(payload)", ""), true, None),
        (source("", "", input), false, None),
        (source("", "", input), true, Some(PAYLOAD_MISMATCH)),
        (
            source("", "@payload(payload)", input),
            true,
            Some("Shader '' validation error"),
        ),
    ] {
        Pipeline {
            source: &source,
            task,
            ..Default::default()
        }
        .check(&device, expected.as_ref().map(core::slice::from_ref));
    }
}

/// C08
#[test]
fn point_feature() {
    let (device, _) = device_with(Features::EXPERIMENTAL_MESH_SHADER, mesh_limits());
    let pipeline = |topology| {
        let source = format!(
            "enable wgpu_mesh_shader;
            struct V {{ @builtin(position) position: vec4<f32> }}
            @mesh({topology}) @vertices(3, V) @primitives(1) @workgroup_size(1)
            fn ms_main() {{ setMeshOutputs(0, 0); }}"
        );
        (
            source,
            if topology == "points" {
                PointList
            } else {
                LineList
            },
        )
    };
    let (source, topology) = pipeline("lines");
    Pipeline {
        source: &source,
        topology,
        ..Default::default()
    }
    .valid(&device);
    let (source, topology) = pipeline("points");
    Pipeline {
        source: &source,
        topology,
        ..Default::default()
    }
    .fail(&device, &["Shader '' validation error"]);
}

const LOCATIONS: &str = "max_mesh_output_locations";
const OUTPUT_SIZE: &str = "the limit is 2048";
const TOO_MANY_VERTICES: &str = "MAX_MESH_OUTPUT_VERTICES";
const TOO_MANY_PRIMITIVES: &str = "MAX_MESH_OUTPUT_PRIMITIVES";

/// C09
#[test]
fn resolved_overrides() {
    let device = mesh_device(Limits {
        max_mesh_output_locations: 9,
        ..mesh_limits()
    });
    let mut members = "@builtin(position) position: vec4<f32>,".to_string();
    for i in 0..8 {
        write!(members, "@location({i}) a{i}: vec4<f32>,").unwrap();
    }
    let source = format!(
        "{ENABLE}
        override N = 1;
        override O = 1u;
        override SIZE = 1;
        struct V {{ {members} }}
        @mesh(triangles) @vertices(N, V) @primitives(O - 1u + 1u) @workgroup_size(SIZE, 2, 2)
        fn ms_main() {{ setMeshOutputs(0, 0); }}
        @mesh(triangles) @vertices(1, V) @primitives(O - 1u) @workgroup_size(1)
        fn unused() {{ setMeshOutputs(0, 0); }}"
    );
    let check = |constants: &[(&str, f64)], expected: Option<&[&str]>| {
        Pipeline {
            source: &source,
            constants,
            ..Default::default()
        }
        .check(&device, expected);
    };
    check(&[], None);
    check(&[("N", 224.)], None);
    check(&[("N", 225.)], Some(&[OUTPUT_SIZE, "2304"]));
    check(&[("N", 257.)], Some(&[TOO_MANY_VERTICES, "257"]));
    check(&[("N", 0.)], Some(&["strictly positive"]));
    check(&[("N", -1.)], Some(&[]));
    check(&[("O", 256.)], None);
    check(&[("O", 257.)], Some(&[TOO_MANY_PRIMITIVES, "257"]));
    check(&[("SIZE", 32.)], None);
    check(
        &[("SIZE", 33.)],
        Some(&["MAX_MESH_INVOCATIONS_PER_WORKGROUP", "132 total"]),
    );
    check(&[("SIZE", 0.)], Some(&[]));

    // The maximum wraps to 4294967295.
    let source = source
        .replace("fn ms_main", "fn other")
        .replace("fn unused", "fn ms_main");
    let pipeline = Pipeline {
        source: &source,
        constants: &[("O", 0.)],
        ..Default::default()
    };
    pipeline.fail(&device, &[TOO_MANY_PRIMITIVES, "4294967295"]);
    Pipeline {
        constants: &[("O", 2.)],
        ..pipeline
    }
    .valid(&device);
}

/// C13
#[test]
fn layouts() {
    let device = mesh_device(mesh_limits());
    let source = format!(
        "{ENABLE}
        @group(0) @binding(0) var<uniform> a: vec4<u32>;
        @group(0) @binding(1) var<uniform> b: vec4<u32>;
        @group(0) @binding(2) var<uniform> c: vec4<u32>;
        struct V {{ @builtin(position) position: vec4<f32> }}
        var<task_payload> payload: u32;
        fn emit() {{ payload = a.x; }}
        fn write() {{ setVertex(0, V(vec4(f32(b.x)))); }}
        @task @payload(payload) @workgroup_size(1)
        fn ts_main() {{ emit(); emitMeshTasks(1, 1, 1); }}
        @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(1)
        fn ms_main() {{ setMeshOutputs(3, 1); write(); }}
        @fragment fn fs_main() {{ if c.x == 0 {{ discard; }} }}"
    );
    let pipeline = Pipeline {
        source: &source,
        task: true,
        fragment: true,
        ..Default::default()
    };
    pipeline.valid(&device);

    let stages = [
        ShaderStages::TASK,
        ShaderStages::MESH,
        ShaderStages::FRAGMENT,
    ];
    for missing in [None, Some(0), Some(1), Some(2)] {
        let entries = [0, 1, 2].map(|binding| BindGroupLayoutEntry {
            binding,
            visibility: if missing == Some(binding) {
                ShaderStages::all_mesh() - stages[binding as usize]
            } else {
                stages[binding as usize]
            },
            ty: BindingType::Buffer {
                ty: BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        });
        let group = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &entries,
        });
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&group)],
            immediate_size: 0,
        });
        let pipeline = Pipeline {
            layout: Some(&layout),
            ..pipeline
        };
        match missing {
            None => pipeline.valid(&device),
            Some(_) => pipeline.fail(&device, &["Visibility flags"]),
        }
    }
}

trait AllMesh {
    fn all_mesh() -> Self;
}
impl AllMesh for ShaderStages {
    fn all_mesh() -> Self {
        Self::TASK | Self::MESH | Self::FRAGMENT
    }
}

/// C20
#[test]
fn output_counts() {
    let device = mesh_device(mesh_limits());
    for max in [1, 255, 256] {
        Outputs::counted([max, 1], [1, 0]).check(&device, 0, None);
        Outputs::counted([1, max], [1, 0]).check(&device, 0, None);
    }
    Outputs::counted([256, 256], [1, 0]).check(&device, 0, None);
    for max in [257, u32::MAX] {
        let value = max.to_string();
        let vertices = [TOO_MANY_VERTICES, &value];
        Outputs::counted([max, 1], [1, 0]).check(&device, 0, Some(&vertices));
        let primitives = [TOO_MANY_PRIMITIVES, &value];
        Outputs::counted([1, max], [1, 0]).check(&device, 0, Some(&primitives));
    }
}

/// C21
#[test]
fn workgroup_sizes() {
    let device = mesh_device(mesh_limits());
    for (size, is_valid) in [
        ("128, 1, 1", true),
        ("1, 128, 1", true),
        ("1, 1, 128", true),
        ("2, 4, 16", true),
        ("8, 4, 4", true),
        ("5, 5, 5", true),
        ("1, 1, 127", true),
        ("129, 1, 1", false),
        ("1, 129, 1", false),
        ("1, 1, 129", false),
        ("43, 3, 1", false),
        ("2, 65, 1", false),
        ("128, 2, 1", false),
    ] {
        for stage in ["TASK", "MESH"] {
            let attributes = |name| {
                let size = if name == stage { size } else { "1" };
                format!("@payload(payload) @workgroup_size({size})")
            };
            let source = stages(
                "var<task_payload> payload: u32;",
                [&attributes("TASK"), ""],
                [&attributes("MESH"), ""],
            );
            let pipeline = Pipeline {
                source: &source,
                task: true,
                ..Default::default()
            };
            if is_valid {
                pipeline.valid(&device);
            } else {
                let dimension = format!("MAX_{stage}_INVOCATIONS_PER_DIMENSION");
                let total = format!("MAX_{stage}_INVOCATIONS_PER_WORKGROUP");
                pipeline.fail(&device, &[&dimension, &total]);
            }
        }
    }
}

/// C22 and C25
#[test]
fn payload_sizes() {
    let raised = Limits {
        max_task_payload_size: 16384,
        ..mesh_limits()
    };
    for (limits, ty, size) in [
        (mesh_limits(), "f16", None),
        (mesh_limits(), "u32", None),
        (mesh_limits(), "vec3<f16>", None),
        (mesh_limits(), "array<u32, 3835>", None),
        (mesh_limits(), "array<u32, 3836>", None),
        (mesh_limits(), "array<u32, 3837>", Some("15348")),
        (mesh_limits(), "array<bool, 3836>", None),
        (mesh_limits(), "array<bool, 3837>", Some("15348")),
        (raised.clone(), "array<u32, 3837>", None),
        (raised.clone(), "array<u32, 4095>", None),
        (raised.clone(), "array<u32, 4096>", None),
        (raised, "array<u32, 4097>", Some("16388")),
    ] {
        let device = mesh_device(limits);
        let attributes = ["@payload(payload) @workgroup_size(1)", ""];
        let source = stages(
            &format!("var<task_payload> payload: {ty};"),
            attributes,
            attributes,
        );
        let pipeline = Pipeline {
            source: &source,
            task: true,
            ..Default::default()
        };
        match size {
            None => pipeline.valid(&device),
            Some(size) => pipeline.fail(&device, &["max_task_payload_size", size]),
        }
        // Only the mesh stage has a payload.
        if let Some(size) = size {
            Pipeline {
                task: false,
                ..pipeline
            }
            .fail(&device, &["max_task_payload_size", size]);
        }
    }
}

/// C23 and C24
#[test]
fn workgroup_memory() {
    #[derive(Clone, Copy, PartialEq)]
    enum Stage {
        Task,
        Mesh,
    }
    use Stage::{Mesh, Task};

    for (stage, payload, count) in [
        (Task, 15344u32, 4352u32),
        (Task, 4, 8184),
        (Task, 20, 8180),
        (Task, 16384, 4092),
        (Mesh, 15344, 3328),
        (Mesh, 4, 7160),
        (Mesh, 16384, 3068),
        (Mesh, 0, 7164),
    ] {
        let (limit, name) = match stage {
            Task => (32752, "max_task_workgroup_storage_size"),
            Mesh => (28656, "max_mesh_workgroup_storage_size"),
        };
        let limits = Limits {
            max_task_payload_size: 16384,
            // Neither stage uses this one.
            max_compute_workgroup_storage_size: 16384,
            ..mesh_limits()
        };
        let device = mesh_device(limits.clone());
        let lowered = mesh_device(Limits {
            max_task_workgroup_storage_size: limits.max_task_workgroup_storage_size
                - u32::from(stage == Task),
            max_mesh_workgroup_storage_size: limits.max_mesh_workgroup_storage_size
                - u32::from(stage == Mesh),
            ..limits.clone()
        });
        let raised = mesh_device(Limits {
            max_task_workgroup_storage_size: limits.max_task_workgroup_storage_size
                + 16 * u32::from(stage == Task),
            max_mesh_workgroup_storage_size: limits.max_mesh_workgroup_storage_size
                + 16 * u32::from(stage == Mesh),
            ..limits
        });

        let check = |device: &Device, count: u32, uses_b: bool, fits: bool| {
            let is_lowered = core::ptr::eq(device, &lowered);
            let items = format!(
                "var<task_payload> payload: array<u32, {}>;
                var<workgroup> a: array<u32, {count}>;
                var<workgroup> b: u32;",
                (payload / 4).max(1)
            );
            let attributes = if payload == 0 {
                ["@workgroup_size(1)", ""]
            } else {
                ["@payload(payload) @workgroup_size(1)", ""]
            };
            let body = if uses_b {
                "a[0] = 1u; b = 1u;"
            } else {
                "a[0] = 1u;"
            };
            let task_attributes = ["@payload(payload) @workgroup_size(1)", ""];
            let source = match stage {
                Task => stages(&items, [task_attributes[0], body], attributes),
                Mesh => stages(&items, task_attributes, [attributes[0], body]),
            };
            let pipeline = Pipeline {
                source: &source,
                task: payload != 0,
                ..Default::default()
            };
            if fits {
                pipeline.valid(device);
            } else {
                let used = (count * 4).next_multiple_of(16)
                    + payload.next_multiple_of(16)
                    + 16 * u32::from(uses_b);
                pipeline.fail(
                    device,
                    &[
                        name,
                        &format!("uses {used} bytes"),
                        &format!("is {}.", limit - u32::from(is_lowered)),
                        &format!("{} of them", payload.next_multiple_of(16)),
                    ],
                );
            }
        };
        check(&device, count, false, true);
        check(&device, count - 4, false, true);
        check(&lowered, count, false, false);
        check(&device, count + 1, false, false);
        check(&device, count, true, false);
        check(&device, count - 4, true, true);
        check(&raised, count + 1, false, true);
    }
}

/// C26, the first table of section 8.4
#[test]
fn locations() {
    #[track_caller]
    fn check(limit: u32, max: [u32; 2], counted: [u32; 2], expected: Option<&[&str]>) {
        let device = mesh_device(Limits {
            max_mesh_output_locations: limit,
            max_inter_stage_shader_variables: 31,
            ..mesh_limits()
        });
        Outputs::counted(max, counted).check(&device, 0, expected);
    }

    for (limit, max, counted) in [
        (8, [256, 256], [8, 0]),
        (8, [256, 256], [1, 7]),
        (8, [256, 256], [4, 4]),
        (8, [256, 256], [7, 0]),
        (8, [1, 1], [8, 0]),
        (31, [255, 255], [8, 0]),
        (16, [128, 128], [8, 8]),
        (16, [128, 128], [15, 1]),
        (16, [128, 128], [15, 0]),
        (30, [64, 124], [28, 2]),
        (31, [64, 128], [28, 2]),
        (31, [64, 64], [31, 0]),
        (31, [64, 64], [1, 30]),
        (31, [33, 33], [31, 0]),
        (31, [32, 32], [31, 0]),
        (31, [96, 32], [20, 4]),
        (31, [224, 32], [8, 8]),
        (31, [1, 256], [8, 7]),
        (31, [160, 1], [12, 4]),
    ] {
        check(limit, max, counted, None);
    }
    for (max, counted, size) in [
        ([256, 256], [9, 0], 2304),
        ([256, 256], [8, 1], 2304),
        ([128, 128], [16, 1], 2176),
        ([129, 128], [8, 8], 2304),
        ([128, 129], [8, 8], 2304),
        ([64, 129], [28, 2], 2112),
        ([65, 124], [28, 2], 2944),
        ([64, 124], [29, 2], 2112),
        ([64, 124], [28, 3], 2176),
        ([97, 32], [20, 4], 2688),
        ([96, 32], [20, 5], 2080),
        ([225, 32], [8, 8], 2304),
        ([1, 256], [1, 8], 2080),
        ([161, 1], [12, 4], 2432),
    ] {
        let [vertices, primitives] = max.map(|max: u32| max.next_multiple_of(32));
        let expected = [
            OUTPUT_SIZE,
            &format!("{vertices} vertices with {} locations", counted[0]),
            &format!("{primitives} primitives with {} locations", counted[1]),
            &format!("{size} in total"),
        ];
        check(31, max, counted, Some(&expected));
    }
    for (limit, max, counted) in [
        (8, [1, 1], [9, 0]),
        (15, [128, 128], [8, 8]),
        (29, [64, 124], [28, 2]),
        (31, [32, 32], [31, 1]),
    ] {
        let expected = [
            LOCATIONS,
            &format!("{} locations per vertex", counted[0]),
            &format!("{} per primitive", counted[1]),
            &format!("is {limit}"),
        ];
        check(limit, max, counted, Some(&expected));
    }
}

/// C26, the second table of section 8.4
#[test]
fn counted_locations() {
    let device = mesh_device(mesh_limits());
    let max = [256, 256];
    let outputs = |vertex, primitive| Outputs {
        max,
        user_defined: [vertex, primitive],
        ..Default::default()
    };
    let with_builtins = |vertex| Outputs {
        cull_primitive: true,
        primitive_index: true,
        ..outputs(vertex, 0)
    };
    let points = |vertex| Outputs {
        topology: PointList,
        ..outputs(vertex, 0)
    };
    let clip_distances = |clip_distances| Outputs {
        clip_distances,
        ..outputs(0, 0)
    };
    let locations: Option<&[&str]> = Some(&[LOCATIONS]);
    for (outputs, expected) in [
        (outputs(0, 0), None),
        (with_builtins(0), None),
        (with_builtins(5), None),
        (with_builtins(6), locations),
        (clip_distances(7), None),
        (clip_distances(8), locations),
        (
            Outputs {
                max: [1, 1],
                ..clip_distances(8)
            },
            locations,
        ),
        (points(6), None),
        (points(7), locations),
        (outputs(7, 0), None),
        (
            Outputs {
                topology: PointList,
                ..clip_distances(7)
            },
            locations,
        ),
        (
            Outputs {
                topology: PointList,
                ..clip_distances(6)
            },
            None,
        ),
        (
            Outputs {
                ty: "u32",
                ..outputs(8, 0)
            },
            locations,
        ),
        // C10: a fragment shader doesn't matter, and there is none in this test.
        (outputs(4, 4), locations),
    ] {
        outputs.check(&device, 0, expected);
    }

    let device = mesh_device(Limits {
        max_mesh_output_locations: 9,
        ..mesh_limits()
    });
    Outputs {
        max: [128, 128],
        ..clip_distances(8)
    }
    .check(&device, 0, None);
}

/// C26: lines have no additional location per vertex, unlike points.
#[test]
fn locations_of_lines() {
    let device = mesh_device(mesh_limits());
    for counted in [[8, 0], [4, 4], [1, 7]] {
        let lines = |[vertex, primitive]: [u32; 2]| Outputs {
            topology: LineList,
            ..Outputs::counted([256, 256], [vertex, primitive])
        };
        lines(counted).check(&device, 0, None);
        lines([counted[0] + 1, counted[1]]).check(&device, 0, Some(&[LOCATIONS]));
        lines([counted[0], counted[1] + 1]).check(&device, 0, Some(&[LOCATIONS]));
    }
}

/// C26, the third table of section 8.4
#[test]
fn location_numbers() {
    for max_mesh_output_locations in [8, 31] {
        let device = mesh_device(Limits {
            max_mesh_output_locations,
            max_inter_stage_shader_variables: 32,
            ..mesh_limits()
        });
        for user_defined in [[1, 0], [0, 1]] {
            for (ty, highest) in [
                ("vec4<f32>", 30),
                ("vec2<f64>", 30),
                ("vec3<f64>", 29),
                ("vec4<f64>", 29),
                ("vec4<u64>", 29),
            ] {
                let outputs = Outputs {
                    user_defined,
                    ty,
                    first_location: highest,
                    ..Default::default()
                };
                outputs.check(&device, 0, None);
                Outputs {
                    first_location: highest + 1,
                    ..outputs
                }
                .check(
                    &device,
                    0,
                    Some(&[
                        "MAX_MESH_OUTPUT_LOCATIONS",
                        &format!("Location[{}]", highest + 1),
                        "below location 31",
                    ]),
                );
            }
        }
    }
}

/// C26: vectors of three or four 64-bit components count as two locations.
#[test]
fn wide_locations() {
    let limits = |max_mesh_output_locations, max_inter_stage_shader_variables| Limits {
        max_mesh_output_locations,
        max_inter_stage_shader_variables,
        ..mesh_limits()
    };
    for user_defined in [[1, 0], [0, 1]] {
        for (ty, count) in [
            ("vec4<f32>", 1),
            ("vec2<f64>", 1),
            ("vec3<f64>", 2),
            ("vec4<i64>", 2),
        ] {
            let outputs = Outputs {
                user_defined,
                ty,
                ..Default::default()
            };
            outputs.check(&mesh_device(limits(1 + count, 16)), 0, None);
            outputs.check(&mesh_device(limits(count, 16)), 0, Some(&[LOCATIONS]));
            outputs.check(&mesh_device(limits(8, count)), 0, None);
            if count == 2 {
                outputs.check(
                    &mesh_device(limits(8, 1)),
                    0,
                    Some(&["max_inter_stage_shader_variables"]),
                );
            }
        }
    }
}

/// For vertex shaders, wgpu counts a location for each output, whatever its type is. Vulkan
/// counts two for vectors of three or four 64-bit components, but that isn't checked yet.
#[test]
fn wide_vertex_outputs() {
    let device = mesh_device(mesh_limits());
    let limit = device.limits().max_inter_stage_shader_variables;
    for ty in ["vec4<f32>", "vec4<f64>"] {
        for (location, expected) in [
            (limit - 1, None),
            (limit, Some("max_inter_stage_shader_variables")),
        ] {
            let source = format!(
                "{ENABLE}
                struct V {{
                    @builtin(position) position: vec4<f32>,
                    @location({location}) @interpolate(flat) a: {ty},
                }}
                @vertex fn vs_main() -> V {{ return V(); }}"
            );
            let module = device.create_shader_module(ShaderModuleDescriptor {
                label: None,
                source: ShaderSource::Wgsl(source.into()),
            });
            let create = || {
                device.create_render_pipeline(&RenderPipelineDescriptor {
                    label: None,
                    layout: None,
                    vertex: VertexState {
                        module: &module,
                        entry_point: None,
                        compilation_options: Default::default(),
                        buffers: &[],
                    },
                    primitive: Default::default(),
                    depth_stencil: Some(DepthStencilState {
                        format: TextureFormat::Depth32Float,
                        depth_write_enabled: Some(true),
                        depth_compare: Some(CompareFunction::Always),
                        stencil: Default::default(),
                        bias: Default::default(),
                    }),
                    multisample: Default::default(),
                    fragment: None,
                    multiview_mask: None,
                    cache: None,
                })
            };
            match expected {
                None => valid(&device, create),
                Some(_) => fail(&device, create, expected),
            };
        }
    }
}

/// C27
#[test]
fn inter_stage_variables() {
    let device = mesh_device(Limits {
        max_mesh_output_locations: 31,
        ..mesh_limits()
    });
    assert_eq!(device.limits().max_inter_stage_shader_variables, 16);
    let expected: Option<&[&str]> =
        Some(&["mesh shader output", "max_inter_stage_shader_variables"]);
    let outputs = |vertex, primitive, first_location| Outputs {
        user_defined: [vertex, primitive],
        first_location,
        ..Default::default()
    };
    for [vertex, primitive] in [[16, 0], [0, 16], [8, 8]] {
        outputs(vertex, primitive, 0).check(&device, 0, None);
        outputs(vertex + 1, primitive, 0).check(&device, 0, expected);
        outputs(vertex, primitive + 1, 0).check(&device, 0, expected);
        // Built-ins don't count.
        Outputs {
            cull_primitive: true,
            primitive_index: true,
            ..outputs(vertex, primitive, 0)
        }
        .check(&device, 0, None);
    }
    for [vertex, primitive] in [[1, 0], [0, 1]] {
        outputs(vertex, primitive, 15).check(&device, 0, None);
        outputs(vertex, primitive, 16).check(&device, 0, expected);
    }

    // The same deductions as for vertex shaders.
    let points = |vertex| Outputs {
        topology: PointList,
        ..outputs(vertex, 0, 0)
    };
    points(15).check(&device, 0, None);
    points(16).check(
        &device,
        0,
        Some(&["max_inter_stage_shader_variables", "PointListPrimitive"]),
    );
    for (limit, expected) in [(2, expected), (3, None)] {
        let device = mesh_device(Limits {
            max_inter_stage_shader_variables: limit,
            ..mesh_limits()
        });
        Outputs {
            ty: "vec4<f64>",
            ..points(1)
        }
        .check(&device, 0, expected);
    }
    let clip_distances = |clip_distances, vertex, primitive, first| Outputs {
        clip_distances,
        ..outputs(vertex, primitive, first)
    };
    clip_distances(4, 15, 0, 0).check(&device, 0, None);
    clip_distances(5, 14, 0, 0).check(&device, 0, None);
    clip_distances(5, 14, 1, 0).check(
        &device,
        0,
        Some(&["max_inter_stage_shader_variables", "ClipDistances"]),
    );
    clip_distances(4, 0, 1, 14).check(&device, 0, None);
    clip_distances(4, 0, 1, 15).check(
        &device,
        0,
        Some(&["max_inter_stage_shader_variables", "ClipDistances"]),
    );
}

const MULTIVIEW: Features = Features::EXPERIMENTAL_MESH_SHADER.union(Features::MULTIVIEW);

fn multiview_limits(views: u32) -> Limits {
    Limits {
        max_multiview_view_count: 32,
        max_mesh_multiview_view_count: views,
        max_mesh_output_locations: 31,
        max_inter_stage_shader_variables: 31,
        ..mesh_limits()
    }
}

/// V11
#[test]
fn multiview_features_and_limits() {
    let mesh_multiview = Features::EXPERIMENTAL_MESH_SHADER_MULTIVIEW;
    let selective = Features::SELECTIVE_MULTIVIEW;
    let all = MULTIVIEW | mesh_multiview | selective;
    let highest = "max_mesh_multiview_view_count";
    let source = "enable wgpu_mesh_shader;
        struct V { @builtin(position) position: vec4<f32> }
        @mesh(triangles) @vertices(3, V) @primitives(1) @workgroup_size(1)
        fn ms_main() { setMeshOutputs(0, 0); }";
    for (features, views, max_views, mask, expected) in [
        (all, 2, 32, 0b11, None),
        (all, 2, 2, 0b11, None),
        (all, 2, 32, 0b10, None),
        (all, 32, 32, u32::MAX, None),
        (all - selective, 2, 32, 0b11, None),
        (all - selective, 2, 32, 0b1, None),
        (all, 0, 32, 0, None),
        (Features::EXPERIMENTAL_MESH_SHADER, 0, 32, 0, None),
        (
            all - mesh_multiview,
            2,
            32,
            0b11,
            Some("EXPERIMENTAL_MESH_SHADER_MULTIVIEW"),
        ),
        (
            all - mesh_multiview,
            2,
            32,
            0b1,
            Some("EXPERIMENTAL_MESH_SHADER_MULTIVIEW"),
        ),
        (
            all - Features::MULTIVIEW - selective,
            2,
            32,
            0b11,
            Some("FeaturesWGPU(MULTIVIEW)"),
        ),
        (all, 2, 32, 0b111, Some(highest)),
        (all, 2, 32, 0b100, Some(highest)),
        (all, 0, 32, 0b1, Some(highest)),
        (all, 31, 32, 1 << 31, Some(highest)),
        (all - selective, 4, 32, 0b10, Some("SELECTIVE_MULTIVIEW")),
        (all - selective, 4, 32, 0b101, Some("SELECTIVE_MULTIVIEW")),
        (all, 2, 1, 0b11, Some("view count limit 1")),
    ] {
        let (device, _) = device_with(
            features,
            Limits {
                max_multiview_view_count: max_views,
                ..multiview_limits(views)
            },
        );
        let pipeline = Pipeline {
            source,
            multiview_mask: mask,
            ..Default::default()
        };
        match expected {
            None => pipeline.valid(&device),
            Some(expected) => pipeline.fail(&device, &[expected]),
        }
    }
}

/// V12
#[test]
fn multiview_locations() {
    let features = MULTIVIEW
        | Features::EXPERIMENTAL_MESH_SHADER_MULTIVIEW
        | Features::SELECTIVE_MULTIVIEW
        | Features::SHADER_F16
        | Features::CLIP_DISTANCES
        | Features::SHADER_DRAW_INDEX
        | Features::PRIMITIVE_INDEX
        | Features::SHADER_F64
        | Features::SHADER_INT64;
    let device = |limit| {
        device_with(
            features,
            Limits {
                max_mesh_output_locations: limit,
                ..multiview_limits(8)
            },
        )
        .0
    };
    // The table in section 5.2 of the design.
    for (max, highest) in [
        ([256, 256], [3, 3, 1]),
        ([128, 128], [4, 7, 3]),
        ([64, 124], [4, 14, 6]),
        ([64, 64], [4, 15, 7]),
    ] {
        for ((limit, mask, views), locations) in [(8, 0b11, 2), (31, 0b10, 2), (31, 0b1111, 4)]
            .into_iter()
            .zip(highest)
        {
            let device = device(limit);
            let outputs = |locations| Outputs {
                view_index: true,
                ..Outputs::counted(max, [locations, 0])
            };
            outputs(locations).check(&device, mask, None);
            let total = views * (locations + 1);
            let expected = if total > limit {
                LOCATIONS
            } else {
                OUTPUT_SIZE
            };
            outputs(locations + 1).check(
                &device,
                mask,
                Some(&[expected, &format!("for each of {views} views")]),
            );
            outputs(locations + 1).check(&device, 0, None);
        }
    }

    // Without `view_index`, only the additional location per primitive counts.
    let device = device(31);
    for (max, counted, fits) in [
        ([256, 256], [7, 0], true),
        ([256, 256], [8, 0], false),
        ([256, 256], [1, 6], true),
        ([256, 256], [1, 7], false),
        ([64, 64], [31, 0], true),
        ([256, 32], [7, 7], true),
        ([256, 32], [7, 8], false),
    ] {
        // Other built-ins make no difference.
        for local_invocation_index in [false, true] {
            let outputs = Outputs {
                local_invocation_index,
                ..Outputs::counted(max, counted)
            };
            for mask in [0b1, 0b11, 0b1000_0000] {
                let expected: &[&str] = &[
                    OUTPUT_SIZE,
                    "one location more",
                    &format!("with {} locations.", counted[1] + 1),
                ];
                outputs.check(&device, mask, (!fits).then_some(expected));
            }
            outputs.check(&device, 0, None);
        }
    }

    // Only the mesh shader's own `view_index` counts.
    let mut source = Outputs::counted([256, 256], [7, 0]).source();
    source += "@fragment fn fs_main(@builtin(view_index) view: u32) {}";
    Pipeline {
        source: &source,
        fragment: true,
        multiview_mask: 0b11,
        ..Default::default()
    }
    .valid(&device);
}

/// V14
#[test]
fn multiview_workgroup_memory() {
    let (device, _) = device_with(
        MULTIVIEW | Features::EXPERIMENTAL_MESH_SHADER_MULTIVIEW,
        multiview_limits(2),
    );
    for (stage, bytes, view_index, mask, fits) in [
        ("mesh", 14320, true, 0b11, true),
        ("mesh", 14324, true, 0b11, false),
        ("mesh", 14324, true, 0b1, true),
        ("mesh", 28640, true, 0b1, true),
        ("mesh", 28640, true, 0, true),
        ("mesh", 28640, false, 0b11, true),
        ("mesh", 28644, false, 0b11, false),
        // A task shader has no views.
        ("task", 32736, true, 0b11, true),
        ("task", 32740, true, 0b11, false),
    ] {
        let write = |name| if name == stage { "a[0] = 1;" } else { "" };
        let input = if view_index {
            "@builtin(view_index) view: u32"
        } else {
            ""
        };
        let source = format!(
            "enable wgpu_mesh_shader;
            struct V {{ @builtin(position) position: vec4<f32> }}
            var<task_payload> payload: u32;
            var<workgroup> a: array<u32, {}>;
            @task @payload(payload) @workgroup_size(1)
            fn ts_main() {{ {} emitMeshTasks(1, 1, 1); }}
            @mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(1)
            fn ms_main({input}) {{ setMeshOutputs(0, 0); {} }}",
            bytes / 4,
            write("task"),
            write("mesh"),
        );
        let pipeline = Pipeline {
            source: &source,
            task: true,
            multiview_mask: mask,
            ..Default::default()
        };
        if fits {
            pipeline.valid(&device);
        } else {
            let limit = format!("max_{stage}_workgroup_storage_size");
            pipeline.fail(&device, &[&limit, "16 of them"]);
        }
    }
}

/// Turning off checks at runtime doesn't turn off those at pipeline creation.
#[test]
fn trusted_modules() {
    let device = mesh_device(mesh_limits());
    for (outputs, expected) in [
        (Outputs::counted([256, 256], [8, 0]), None),
        (
            Outputs::counted([256, 257], [8, 0]),
            Some(TOO_MANY_PRIMITIVES),
        ),
        (Outputs::counted([256, 256], [8, 1]), Some(LOCATIONS)),
    ] {
        // SAFETY: the noop backend does not execute anything.
        let module = unsafe {
            device.create_shader_module_trusted(
                ShaderModuleDescriptor {
                    label: None,
                    source: ShaderSource::Wgsl(outputs.source().into()),
                },
                ShaderRuntimeChecks::unchecked(),
            )
        };
        let create = || Pipeline::default().create_with(&device, None, &module, None);
        match expected {
            None => {
                valid(&device, create);
            }
            Some(expected) => {
                fail(&device, create, Some(expected));
            }
        }
    }
}
