//! X01 of `docs/mesh-shader-rework-tests.md`: random outputs, compared with a model on the CPU

use std::collections::HashMap;

use nanorand::{Rng, WyRand};
use wgpu::util::DeviceExt;
use wgpu_test::{apply, gpu_test, GpuTestConfiguration, GpuTestInitializer, TestingContext};

use super::harness::{create_shader, mesh_params, Program, Record, RECORDS, SIZE, UNWRITTEN};

pub fn all_tests(tests: &mut Vec<GpuTestInitializer>) {
    tests.push(MESH_RANDOM_OPERATIONS);
}

const CASES: u64 = 200;
const INVOCATIONS: u32 = 128;
const MAX: usize = 256;

/// All values come from buffers, so compilers can't remove any checks. The harness's bindings
/// are in group 0.
const SHADER: &str = "
    struct Op {
        corners: vec3<u32>,
        value: u32,
        phase: u32,
        invocation: u32,
        kind: u32,
        element: u32,
    }
    @group(1) @binding(0) var<storage, read> ops: array<Op>;

    struct V {
        @builtin(position) position: vec4<f32>,
        @location(0) @interpolate(flat, first) data: vec2<u32>,
    }
    struct P { @location(1) @interpolate(per_primitive) data: vec2<u32> }

    fn is_due(op: Op, phase: u32, lid: u32) -> bool {
        return op.phase == phase && op.invocation == lid;
    }
    fn run(op: Op) {
        switch op.kind {
            case 0: {
                // Spread out, so that also a few vertices make large triangles.
                let position = ring(op.element * 97 % 256, 256);
                setVertex(op.element, V(position, vec2(op.element, op.value)));
            }
            case 1: { setPrimitiveIndices(op.element, op.corners); }
            default: { setPrimitive(op.element, P(vec2(op.element, op.value))); }
        }
    }

    // `params` has the number of vertices, primitives and phases.
    @mesh(triangles) @vertices(256, V) @primitives(256, P) @workgroup_size(128)
    fn ms_main(@builtin(local_invocation_index) lid: u32) {
        setMeshOutputs(params.x, params.y);
        for (var phase = 0u; phase < params.z; phase++) {
            var i = 0u;
            loop {
                if i >= arrayLength(&ops) { break; }
                if ops[i].element % 2 == 0 && is_due(ops[i], phase, lid) { run(ops[i]); }
                continuing {
                    if ops[i].element % 2 == 1 && is_due(ops[i], phase, lid) { run(ops[i]); }
                    i++;
                }
            }
            workgroupBarrier();
        }
    }
    @fragment
    fn fs_main(v: V, p: P) -> @location(0) vec4<u32> {
        let i = p.data.x;
        atomicStore(&records[i][1], v.data.x);
        atomicStore(&records[i][2], v.data.y);
        atomicStore(&records[i][3], p.data.y);
        atomicAdd(&records[i][0], 1);
        return vec4(1);
    }";

#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Op {
    corners: [u32; 3],
    value: u32,
    phase: u32,
    invocation: u32,
    kind: u32,
    element: u32,
}

const VERTEX: u32 = 0;
const INDICES: u32 = 1;
const PRIMITIVE: u32 = 2;

struct Case {
    counts: [u32; 2],
    phases: u32,
    ops: Vec<Op>,
}

fn pick(random: &mut WyRand, values: &[u32]) -> u32 {
    values[random.generate_range(0..values.len())]
}

impl Case {
    fn new(seed: u64) -> Self {
        const EDGES: &[u32] = &[0, 1, 3, 32, 33, 255, 256, 257, 1000, u32::MAX];
        let random = &mut WyRand::new_seed(seed);
        let count = |random: &mut WyRand| match random.generate_range(0..4) {
            0 => pick(random, EDGES),
            1 => 256,
            _ => random.generate_range(3..=256),
        };
        let counts = [count(random), count(random)];
        let phases = random.generate_range(1..=3);

        // Two invocations can't write the same element in one phase.
        let mut writers = HashMap::new();
        let mut ops = Vec::new();
        let mut add = |random: &mut WyRand, phase, kind, element| {
            let writer = random.generate_range(0..INVOCATIONS);
            // Mostly valid
            let mut corner = || match random.generate_range(0..20) {
                0 => pick(random, EDGES),
                _ => random.generate_range(0..counts[0].clamp(1, 256)),
            };
            ops.push(Op {
                corners: [corner(), corner(), corner()],
                value: random.generate(),
                phase,
                invocation: *writers.entry((phase, kind, element)).or_insert(writer),
                kind,
                element,
            });
        };
        for element in 0..256 {
            // The number of a primitive comes from here, so none may lack it.
            add(random, 0, PRIMITIVE, element);
            for kind in [VERTEX, INDICES] {
                if random.generate_range(0..30) > 0 {
                    let phase = random.generate_range(0..phases);
                    add(random, phase, kind, element);
                }
            }
        }
        for _ in 0..random.generate_range(0..200) {
            let phase = random.generate_range(0..phases);
            let element = match random.generate_range(0..3) {
                0 => counts[random.generate_range(0..2)],
                1 => pick(random, EDGES),
                _ => random.generate_range(0..300),
            };
            let kind = random.generate_range(0..3);
            add(random, phase, kind, element);
        }
        Self {
            counts,
            phases,
            ops,
        }
    }

    /// Compare `records` with what this writes.
    ///
    /// Returns the number of triangles that must be visible.
    fn check(&self, records: &[Record]) -> usize {
        let mut counts = self.counts.map(|count| count.min(256));
        if counts.contains(&0) {
            counts = [0, 0];
        }
        let mut vertices = [None; MAX];
        let mut indices = [[0; 3]; MAX];
        let mut primitives = [0; MAX];
        let mut ops: Vec<_> = self.ops.iter().collect();
        ops.sort_by_key(|op| op.phase);
        for op in ops {
            let element = op.element as usize;
            let [vertex_count, primitive_count] = counts.map(|count| count as usize);
            match op.kind {
                VERTEX if element < vertex_count => vertices[element] = Some(op.value),
                INDICES if element < primitive_count => {
                    indices[element] = op.corners.map(|corner| corner.min(counts[0] - 1));
                }
                PRIMITIVE if element < primitive_count => primitives[element] = op.value,
                _ => {}
            }
        }

        let mut visible = 0;
        for (i, &[hits, ref words @ ..]) in records.iter().enumerate() {
            if i >= counts[1] as usize {
                assert_eq!(
                    (hits, words[0]),
                    (0, UNWRITTEN),
                    "primitive {i} doesn't exist"
                );
                continue;
            }
            let corners = indices[i];
            let first = corners[0];
            let is_visible = corners.iter().all(|&c| vertices[c as usize].is_some())
                && is_center_covered(corners);
            visible += usize::from(is_visible);
            assert!(!is_visible || hits > 0, "primitive {i} with {corners:?}");
            // A triangle without an area shouldn't be visible, but no API promises that.
            if hits > 0 {
                let vertex = vertices[first as usize].map_or([0, 0], |value| [first, value]);
                assert_eq!(
                    words[..4],
                    [vertex[0], vertex[1], primitives[i], UNWRITTEN],
                    "primitive {i} with {corners:?}"
                );
            }
        }
        visible
    }
}

/// Whether a triangle clearly covers the center of a pixel
fn is_center_covered(corners: [u32; 3]) -> bool {
    let size = SIZE as f32;
    let [a, b, c] = corners.map(|corner| {
        let angle = core::f32::consts::TAU * (corner * 97 % 256) as f32 / 256.0;
        [
            (angle.cos() + 1.0) * size / 2.0,
            (1.0 - angle.sin()) * size / 2.0,
        ]
    });
    // The distance from the line through `a` and `b`, with a sign that depends on the side
    let distance = |a: [f32; 2], b: [f32; 2], p: [f32; 2]| {
        let [x, y] = [b[0] - a[0], b[1] - a[1]];
        ((p[0] - a[0]) * y - (p[1] - a[1]) * x) / x.hypot(y)
    };
    let mut centers = (0..SIZE * SIZE).map(|i| [(i % SIZE) as f32 + 0.5, (i / SIZE) as f32 + 0.5]);
    centers.any(|p| {
        let distances = [distance(a, b, p), distance(b, c, p), distance(c, a, p)];
        distances.iter().all(|&d| d > 0.05) || distances.iter().all(|&d| d < -0.05)
    })
}

#[apply(gpu_test!)]
pub static MESH_RANDOM_OPERATIONS: GpuTestConfiguration = GpuTestConfiguration::new()
    .parameters(mesh_params())
    .run_async(random_operations);

async fn random_operations(ctx: TestingContext) {
    let device = &ctx.device;
    let format = wgpu::TextureFormat::Rgba32Uint;
    let module = &create_shader(
        device,
        &Program {
            source: SHADER,
            ..Default::default()
        },
    );
    let pipeline = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
        label: None,
        layout: None,
        task: None,
        mesh: wgpu::MeshState {
            module,
            entry_point: Some("ms_main"),
            compilation_options: Default::default(),
        },
        fragment: Some(wgpu::FragmentState {
            module,
            entry_point: Some("fs_main"),
            targets: &[Some(format.into())],
            compilation_options: Default::default(),
        }),
        primitive: Default::default(),
        depth_stencil: None,
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    let target = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&Default::default());

    let mut initial_records = [[UNWRITTEN; 16]; RECORDS];
    initial_records.iter_mut().for_each(|record| record[0] = 0);
    let size = size_of_val(&initial_records) as u64;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: size * CASES,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let cases: Vec<_> = (0..CASES).map(Case::new).collect();
    let mut encoder = device.create_command_encoder(&Default::default());
    for (case, i) in cases.iter().zip(0..) {
        let buffer = |contents, usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: None,
                contents,
                usage,
            })
        };
        let params = [case.counts[0], case.counts[1], case.phases, 0];
        let params = buffer(bytemuck::bytes_of(&params), wgpu::BufferUsages::UNIFORM);
        let records = buffer(
            bytemuck::cast_slice(initial_records.as_flattened()),
            wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
        );
        let ops = buffer(bytemuck::cast_slice(&case.ops), wgpu::BufferUsages::STORAGE);
        let bind_group = |group, buffers: &[&wgpu::Buffer]| {
            let entries: Vec<_> = buffers
                .iter()
                .zip(0..)
                .map(|(buffer, binding)| wgpu::BindGroupEntry {
                    binding,
                    resource: buffer.as_entire_binding(),
                })
                .collect();
            device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: None,
                layout: &pipeline.get_bind_group_layout(group),
                entries: &entries,
            })
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                depth_slice: None,
                ops: wgpu::Operations::default(),
            })],
            ..Default::default()
        });
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &bind_group(0, &[&params, &records]), &[]);
        pass.set_bind_group(1, &bind_group(1, &[&ops]), &[]);
        pass.draw_mesh_tasks(1, 1, 1);
        drop(pass);
        encoder.copy_buffer_to_buffer(&records, 0, &readback, size * i, size);
    }
    ctx.queue.submit([encoder.finish()]);

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, Result::unwrap);
    ctx.async_poll(wgpu::PollType::wait_indefinitely())
        .await
        .unwrap();
    let records: Vec<Record> = bytemuck::cast_slice(&slice.get_mapped_range().unwrap()).to_vec();
    let mut visible = 0;
    for (seed, (case, records)) in cases.iter().zip(records.chunks(RECORDS)).enumerate() {
        println!(
            "seed {seed}, counts {:?}, {} phases",
            case.counts, case.phases
        );
        visible += case.check(records);
    }
    // The test is worthless if nothing is visible.
    println!("{visible} visible triangles");
    assert!(visible > 1000);
}
