use std::{
    collections::BTreeSet,
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
    time::{Duration, Instant},
};

use anyhow::Context as _;
use nanorand::{Rng, WyRand};
use wgpu::util::DeviceExt;
use wgpu_benchmark::{iter_many, BenchmarkContext, SubBenchResult};

use crate::DeviceState;

const MESHLET_VERTICES: u32 = 64;
const MESHLET_TRIANGLES: u32 = 124;
const WORKGROUP_SIZES: [u32; 2] = [64, 128];
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// The meshlets that are drawn when the images are compared.
const CHECK_GRID: [u32; 2] = [4, 2];
/// Pixels per meshlet and dimension when the images are compared.
const CHECK_CELL: u32 = 256;
/// Images count as different if all pixels in a square of this many pixels per side are. Rounding
/// can only change pixels whose center is almost on an edge.
const CHECK_BLOCK: usize = 3;
/// The size of the target if everything is culled.
const SMALL_TARGET: [u32; 2] = [16, 16];
const WARM_UP: Duration = Duration::from_secs(1);

/// A kind of mesh shader, and how much each of its workgroups outputs.
struct Form {
    name: &'static str,
    mesh: &'static str,
    fragment: &'static str,
    vertices: u32,
    triangles: u32,
    /// A small calculation is repeated this often for each vertex or primitive. The first of
    /// `BUSY_STEPS` should make the shader the slowest part of the draw, so that the checks show
    /// their full cost. If it does, each step up to the second takes as long as those before.
    steps: &'static [u32],
}

const BUSY_STEPS: [u32; 2] = [64, 128];

const MESHLET: usize = 0;

const FORMS: [Form; 4] = [
    Form {
        name: "meshlet",
        mesh: "ms_main",
        fragment: "fs_mesh",
        vertices: MESHLET_VERTICES,
        triangles: MESHLET_TRIANGLES,
        steps: &[0],
    },
    Form {
        name: "typical",
        mesh: "ms_typical",
        fragment: "fs_typical",
        vertices: 64,
        triangles: 124,
        steps: &BUSY_STEPS,
    },
    Form {
        name: "many vertices",
        mesh: "ms_vertices",
        fragment: "fs_vertices",
        vertices: 256,
        triangles: 16,
        steps: &[0, BUSY_STEPS[0], BUSY_STEPS[1]],
    },
    Form {
        name: "many primitives",
        mesh: "ms_primitives",
        fragment: "fs_primitives",
        vertices: 64,
        triangles: 256,
        steps: &[0, BUSY_STEPS[0], BUSY_STEPS[1]],
    },
];

struct Scene {
    name: String,
    form: usize,
    steps: u32,
    draws: u32,
    visible: bool,
    /// Each meshlet reads its own copy of the vertices and triangles, instead of all the same.
    own_data: bool,
}

fn scenes() -> Vec<Scene> {
    // The first only leaves the work of the mesh stage. The second adds memory traffic, and the
    // third also rasterization and fragment shading. On an M3, the number of triangles limits the
    // speed of these.
    let mut scenes: Vec<_> = [
        ("culled", false, false),
        ("culled, own data", false, true),
        ("visible, own data", true, true),
    ]
    .map(|(name, visible, own_data)| Scene {
        name: name.to_string(),
        form: MESHLET,
        steps: 0,
        draws: 8,
        visible,
        own_data,
    })
    .into();
    for (form, desc) in FORMS.iter().enumerate().skip(MESHLET + 1) {
        scenes.extend(desc.steps.iter().map(|&steps| Scene {
            name: format!("{}, {steps} steps", desc.name),
            form,
            steps,
            draws: 2,
            visible: false,
            own_data: false,
        }));
    }
    scenes
}

struct Variant {
    form: usize,
    steps: u32,
    name: String,
    pipeline: wgpu::RenderPipeline,
    is_mesh: bool,
}

struct Case {
    scene: usize,
    variant: usize,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Params {
    scale: [f32; 2],
    grid_width_log2: u32,
    vertex_count: u32,
    triangle_count: u32,
    offset: f32,
    data_mask: u32,
    one: u32,
    zero: u32,
    padding: u32,
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Vertex {
    position: [f32; 4],
    normal: [f32; 4],
    color: [f32; 4],
}

/// A closed drum of two rings and two poles, which has exactly 64 vertices and 124 triangles.
///
/// If it is `spread`, one ring is inside of the other, so that no triangle is too narrow for
/// `CHECK_BLOCK`.
fn meshlet(spread: bool) -> (Vec<Vertex>, Vec<[u32; 3]>) {
    const RING: u32 = (MESHLET_VERTICES - 2) / 2;

    let vertex = |x: f32, y: f32, z: f32| {
        let length = (x * x + y * y + z * z).sqrt();
        let spread_position = [x * (0.8 - z * 0.7), y * (0.8 - z * 0.7), 0.5, 1.0];
        // Tilted, so that no triangle is seen exactly from the side.
        let (sin, cos) = 0.6_f32.sin_cos();
        let (y, z) = (y * cos - z * sin, y * sin + z * cos);
        let (x, z) = (x * cos - z * sin, x * sin + z * cos);
        Vertex {
            position: if spread {
                spread_position
            } else {
                [x, y, z * 0.4 + 0.5, 1.0]
            },
            normal: [x / length, y / length, z / length, 0.0],
            color: [x * 0.5 + 0.5, y * 0.5 + 0.5, z * 0.5 + 0.5, 1.0],
        }
    };
    let mut vertices = vec![vertex(0.0, 0.0, 0.9)];
    for z in [0.5, -0.5] {
        vertices.extend((0..RING).map(|i| {
            let (sin, cos) = (i as f32 / RING as f32 * std::f32::consts::TAU).sin_cos();
            vertex(cos * 0.75, sin * 0.75, z)
        }));
    }
    vertices.push(vertex(0.0, 0.0, -0.9));

    let mut triangles = Vec::new();
    for i in 0..RING {
        let next = (i + 1) % RING;
        let [a, b] = [1 + i, 1 + next];
        let [c, d] = [a + RING, b + RING];
        triangles.extend([
            [0, a, b],
            [a, c, b],
            [b, c, d],
            [MESHLET_VERTICES - 1, d, c],
        ]);
    }
    assert_eq!(vertices.len(), MESHLET_VERTICES as usize);
    assert_eq!(triangles.len(), MESHLET_TRIANGLES as usize);
    (vertices, triangles)
}

struct State {
    device_state: DeviceState,
    grid: [u32; 2],
    scenes: Vec<Scene>,
    variants: Vec<Variant>,
    /// For each scene, as it is and for comparing the images.
    bind_groups: Vec<[wgpu::BindGroup; 2]>,
    index_buffer: wgpu::Buffer,
    query_set: wgpu::QuerySet,
    resolve_buffer: wgpu::Buffer,
    timestamp_buffer: wgpu::Buffer,
}

struct Sample {
    meshlets: u32,
    /// In ticks.
    timestamps: [u64; 2],
    gpu: Duration,
    /// From before the submission until the CPU sees that it is done.
    wall: Duration,
}

impl State {
    fn new(is_test: bool) -> anyhow::Result<Self> {
        let required = wgpu::Features::EXPERIMENTAL_MESH_SHADER
            | wgpu::Features::PRIMITIVE_INDEX
            | wgpu::Features::TIMESTAMP_QUERY;
        let device_state = DeviceState::with_features(required);
        let device = &device_state.device;
        let missing = required - device.features();
        if !missing.is_empty() {
            anyhow::bail!("Device does not support required features {missing}");
        }

        let grid = if is_test { [8, 8] } else { [128, 64] };
        let meshlets = grid[0] * grid[1];
        check_limits(&device.limits(), meshlets)?;

        let (vertices, triangles) = meshlet(false);
        let packed: Vec<u32> = triangles
            .iter()
            .map(|[a, b, c]| a | b << 8 | c << 16)
            .collect();
        let indices: Vec<u32> = (0..meshlets)
            .flat_map(|m| {
                let triangles = triangles.iter().flatten();
                triangles.map(move |i| m * MESHLET_VERTICES + i)
            })
            .collect();
        let buffer = |label, contents: &[u8], usage| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage,
            })
        };
        let vertex_buffer = |label, vertices: &[Vertex], [x, y]: [u32; 2]| {
            let vertices = vertices.repeat((x * y) as usize);
            let contents = bytemuck::cast_slice(&vertices);
            buffer(label, contents, wgpu::BufferUsages::STORAGE)
        };
        let vertex_buffers = [
            vertex_buffer("vertices", &vertices, grid),
            vertex_buffer("spread vertices", &meshlet(true).0, CHECK_GRID),
        ];
        let triangle_buffer = buffer(
            "triangles",
            bytemuck::cast_slice(&packed.repeat(meshlets as usize)),
            wgpu::BufferUsages::STORAGE,
        );
        let index_buffer = buffer(
            "indices",
            bytemuck::cast_slice(&indices),
            wgpu::BufferUsages::INDEX,
        );

        let visibility = wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::MESH;
        let entry = |binding, ty| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let storage = wgpu::BufferBindingType::Storage { read_only: true };
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                entry(0, wgpu::BufferBindingType::Uniform),
                entry(1, storage),
                entry(2, storage),
            ],
        });
        let scenes = scenes();
        let bind_groups = scenes
            .iter()
            .map(|scene| {
                let views = [
                    (grid, scene.visible, &vertex_buffers[0]),
                    (CHECK_GRID, true, &vertex_buffers[1]),
                ];
                views.map(|(grid, visible, vertex_buffer)| {
                    let params = buffer(
                        &scene.name,
                        bytemuck::bytes_of(&Params {
                            scale: grid.map(|cells| 1.0 / cells as f32),
                            grid_width_log2: grid[0].ilog2(),
                            vertex_count: FORMS[scene.form].vertices,
                            triangle_count: FORMS[scene.form].triangles,
                            offset: if visible { 0.0 } else { 4.0 },
                            data_mask: if scene.own_data { u32::MAX } else { 0 },
                            one: 1,
                            zero: 0,
                            padding: 0,
                        }),
                        wgpu::BufferUsages::UNIFORM,
                    );
                    device.create_bind_group(&wgpu::BindGroupDescriptor {
                        label: None,
                        layout: &bind_group_layout,
                        entries: &[
                            wgpu::BindGroupEntry {
                                binding: 0,
                                resource: params.as_entire_binding(),
                            },
                            wgpu::BindGroupEntry {
                                binding: 1,
                                resource: vertex_buffer.as_entire_binding(),
                            },
                            wgpu::BindGroupEntry {
                                binding: 2,
                                resource: triangle_buffer.as_entire_binding(),
                            },
                        ],
                    })
                })
            })
            .collect();

        let variants = create_variants(device, &bind_group_layout);

        let query_set = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: None,
            ty: wgpu::QueryType::Timestamp,
            count: 2,
        });
        let query_buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: 16,
                usage,
                mapped_at_creation: false,
            })
        };
        let resolve_buffer =
            query_buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC);
        let timestamp_buffer =
            query_buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);

        Ok(Self {
            device_state,
            grid,
            scenes,
            variants,
            bind_groups,
            index_buffer,
            query_set,
            resolve_buffer,
            timestamp_buffer,
        })
    }

    fn create_target(&self, [width, height]: [u32; 2]) -> wgpu::Texture {
        let device = &self.device_state.device;
        device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
    }

    fn encode(
        &self,
        case: &Case,
        bind_group: &wgpu::BindGroup,
        [x, y]: [u32; 2],
        draws: u32,
        target: &wgpu::Texture,
        timestamp_writes: Option<wgpu::RenderPassTimestampWrites<'_>>,
    ) -> wgpu::CommandEncoder {
        let mut encoder = self
            .device_state
            .device
            .create_command_encoder(&Default::default());
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &target.create_view(&Default::default()),
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                    store: wgpu::StoreOp::Store,
                },
            })],
            timestamp_writes,
            ..Default::default()
        });
        let variant = &self.variants[case.variant];
        pass.set_pipeline(&variant.pipeline);
        pass.set_bind_group(0, bind_group, &[]);
        pass.set_index_buffer(self.index_buffer.slice(..), wgpu::IndexFormat::Uint32);
        for _ in 0..draws {
            if variant.is_mesh {
                pass.draw_mesh_tasks(x, y, 1);
            } else {
                pass.draw_indexed(0..x * y * MESHLET_TRIANGLES * 3, 0, 0..1);
            }
        }
        drop(pass);
        encoder
    }

    fn wait(&self) {
        self.device_state
            .device
            .poll(wgpu::PollType::wait_indefinitely())
            .unwrap();
    }

    fn measure(&self, case: &Case, target: &wgpu::Texture) -> Sample {
        let draws = self.scenes[case.scene].draws;
        let writes = wgpu::RenderPassTimestampWrites {
            query_set: &self.query_set,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: Some(1),
        };
        let commands = self
            .encode(
                case,
                &self.bind_groups[case.scene][0],
                self.grid,
                draws,
                target,
                Some(writes),
            )
            .finish();

        let DeviceState { device, queue, .. } = &self.device_state;
        let start = Instant::now();
        queue.submit([commands]);
        self.wait();
        let wall = start.elapsed();

        // On Metal, resolving in the same submission can read the end of the previous pass,
        // because nothing makes it wait for the end of the fragment stage.
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.resolve_query_set(&self.query_set, 0..2, &self.resolve_buffer, 0);
        encoder.copy_buffer_to_buffer(&self.resolve_buffer, 0, &self.timestamp_buffer, 0, 16);
        queue.submit([encoder.finish()]);
        self.timestamp_buffer
            .map_async(wgpu::MapMode::Read, .., Result::unwrap);
        self.wait();

        let mut timestamps = [0_u64; 2];
        bytemuck::bytes_of_mut(&mut timestamps)
            .copy_from_slice(&self.timestamp_buffer.get_mapped_range(..).unwrap());
        self.timestamp_buffer.unmap();

        let ticks = timestamps[1].saturating_sub(timestamps[0]);
        let gpu = ticks as f64 * f64::from(queue.get_timestamp_period());
        Sample {
            meshlets: self.grid[0] * self.grid[1] * draws,
            timestamps,
            gpu: Duration::from_nanos(gpu as u64),
            wall,
        }
    }

    fn render(
        &self,
        case: &Case,
        bind_group: &wgpu::BindGroup,
        grid: [u32; 2],
        size: [u32; 2],
    ) -> Vec<u8> {
        let target = self.create_target(size);
        let mut encoder = self.encode(case, bind_group, grid, 1, &target, None);
        let bytes_per_row = (size[0] * 8).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buffer = self
            .device_state
            .device
            .create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: u64::from(bytes_per_row * size[1]),
                usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        encoder.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(bytes_per_row),
                    rows_per_image: None,
                },
            },
            target.size(),
        );
        self.device_state.queue.submit([encoder.finish()]);
        buffer.map_async(wgpu::MapMode::Read, .., Result::unwrap);
        self.wait();
        buffer.get_mapped_range(..).unwrap().to_vec()
    }

    /// Checks that all variants of a form draw the same image except for rounding, in which every
    /// triangle adds to the pixels that it covers, and that culled scenes draw nothing.
    fn check(&self, output: Option<&PathBuf>) {
        let mut expected: [Option<Vec<u8>>; FORMS.len()] = Default::default();
        let mut checked = BTreeSet::new();
        for case in self.cases() {
            let scene = &self.scenes[case.scene];
            let name = &self.variants[case.variant].name;
            let [bind_group, check] = &self.bind_groups[case.scene];
            if !scene.visible {
                let image = self.render(&case, bind_group, self.grid, SMALL_TARGET);
                assert!(
                    image.iter().all(|&byte| byte == 0),
                    "{name} draws something in the scene \"{}\"",
                    scene.name
                );
            }

            // Whether the scene is visible makes no difference here.
            if !checked.insert((case.variant, scene.own_data)) {
                continue;
            }
            let size = CHECK_GRID.map(|cells| cells * CHECK_CELL);
            let image = self.render(&case, check, CHECK_GRID, size);
            let Some(expected) = &expected[scene.form] else {
                assert!(image.iter().any(|&byte| byte != 0), "{name} draws nothing");
                if let Some(directory) = output {
                    let file = format!("{}.rgba16f", FORMS[scene.form].name);
                    std::fs::write(directory.join(file), &image).unwrap();
                }
                expected[scene.form] = Some(image);
                continue;
            };
            if image == *expected {
                continue;
            }
            if let Some([x, y]) = find_difference(&image, expected) {
                panic!(
                    "{name} draws something else at ({x}, {y}) in the scene \"{}\"",
                    scene.name
                );
            }
        }
        println!("  All variants of each form draw the same image");
    }

    fn cases(&self) -> Vec<Case> {
        let mut cases = Vec::new();
        for (scene, s) in self.scenes.iter().enumerate() {
            for (variant, v) in self.variants.iter().enumerate() {
                if (v.form, v.steps) == (s.form, s.steps) {
                    cases.push(Case { scene, variant });
                }
            }
        }
        cases
    }
}

fn check_limits(limits: &wgpu::Limits, meshlets: u32) -> anyhow::Result<()> {
    // Every device with mesh shaders supports these.
    const {
        assert!(WORKGROUP_SIZES[1] <= wgpu::MAX_MESH_INVOCATIONS_PER_WORKGROUP);
        let mut i = 0;
        while i < FORMS.len() {
            assert!(FORMS[i].vertices <= wgpu::MAX_MESH_OUTPUT_VERTICES);
            assert!(FORMS[i].triangles <= wgpu::MAX_MESH_OUTPUT_PRIMITIVES);
            i += 1;
        }
    }

    let vertices = u64::from(meshlets * MESHLET_VERTICES) * size_of::<Vertex>() as u64;
    let required = wgpu::Limits {
        max_mesh_workgroup_total_count: meshlets,
        // The position and 6 user-defined locations.
        max_mesh_output_locations: 7,
        max_storage_buffers_per_shader_stage: 2,
        max_storage_buffers_in_vertex_stage: 2,
        max_storage_buffer_binding_size: vertices,
        max_buffer_size: vertices,
        ..wgpu::Limits::downlevel_webgl2_defaults()
    };
    let mut missing = Vec::new();
    required.check_limits_with_fail_fn(limits, false, |name, required, limit| {
        missing.push(format!("{name} is {limit}, but {required} is needed"));
    });
    if !missing.is_empty() {
        anyhow::bail!("Device limits are too low: {}", missing.join(", "));
    }
    Ok(())
}

/// Finds a block of `CHECK_BLOCK` in which all pixels differ by more than rounding.
fn find_difference(a: &[u8], b: &[u8]) -> Option<[usize; 2]> {
    let [width, height] = CHECK_GRID.map(|cells| (cells * CHECK_CELL) as usize);
    let pixel = |bytes: &[u8]| {
        let pixel: [half::f16; 4] = bytemuck::pod_read_unaligned(bytes);
        pixel.map(f32::from)
    };
    let different: Vec<bool> = std::iter::zip(a.chunks_exact(8), b.chunks_exact(8))
        .map(|(a, b)| {
            a != b
                && std::iter::zip(pixel(a), pixel(b))
                    .any(|(a, b)| (a - b).abs() > 0.02 + 0.02 * a.abs().max(b.abs()))
        })
        .collect();
    (0..=height - CHECK_BLOCK)
        .flat_map(|y| (0..=width - CHECK_BLOCK).map(move |x| [x, y]))
        .find(|[x, y]| {
            (0..CHECK_BLOCK).all(|row| {
                let start = (y + row) * width + x;
                different[start..start + CHECK_BLOCK].iter().all(|&d| d)
            })
        })
}

fn create_variants(
    device: &wgpu::Device,
    bind_group_layout: &wgpu::BindGroupLayout,
) -> Vec<Variant> {
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[Some(bind_group_layout)],
        immediate_size: 0,
    });
    let targets = [Some(wgpu::ColorTargetState {
        format: FORMAT,
        blend: Some(wgpu::BlendState {
            color: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
            alpha: wgpu::BlendComponent {
                src_factor: wgpu::BlendFactor::One,
                dst_factor: wgpu::BlendFactor::One,
                operation: wgpu::BlendOperation::Add,
            },
        }),
        write_mask: wgpu::ColorWrites::ALL,
    })];

    let checks = wgpu::ShaderRuntimeChecks::checked();
    let mut variants = Vec::new();
    for (name, checks) in [
        ("all checks", checks),
        (
            "no output checks",
            wgpu::ShaderRuntimeChecks {
                mesh_shader_output_checks: false,
                ..checks
            },
        ),
        (
            "no zero init",
            wgpu::ShaderRuntimeChecks {
                mesh_shader_output_zero_init: false,
                ..checks
            },
        ),
        (
            "neither",
            wgpu::ShaderRuntimeChecks {
                mesh_shader_output_checks: false,
                mesh_shader_output_zero_init: false,
                ..checks
            },
        ),
        ("everything off", wgpu::ShaderRuntimeChecks::unchecked()),
    ] {
        // SAFETY: The mesh shaders write every vertex, triangle and index below their counts, which
        // `Params` keeps within the declared maximums. `meshlet` only has indices below 64, and the
        // other shaders use indices modulo their number of vertices.
        // All loops end, nothing is divided by zero, and the buffers have data for every meshlet. Only
        // `setMeshOutputs` needs uniformity, and gets it from `Params`.
        let [meshlet, heavy] = [
            wgpu::include_wgsl!("mesh_shader.wgsl"),
            wgpu::include_wgsl!("mesh_shader_heavy.wgsl"),
        ]
        .map(|source| unsafe { device.create_shader_module_trusted(source, checks) });
        let is_last = name == "neither";
        for (form, desc) in FORMS.iter().enumerate() {
            for size in WORKGROUP_SIZES {
                for &steps in desc.steps {
                    if steps == BUSY_STEPS[1] && !is_last {
                        continue;
                    }
                    let label = format!("{name}, {size}");
                    let mut constants = vec![("workgroup_size", f64::from(size))];
                    if form != MESHLET {
                        constants.push(("extra_steps", f64::from(steps)));
                    }
                    let module = if form == MESHLET { &meshlet } else { &heavy };
                    let pipeline = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
                        label: Some(&label),
                        layout: Some(&layout),
                        task: None,
                        mesh: wgpu::MeshState {
                            module,
                            entry_point: Some(desc.mesh),
                            compilation_options: wgpu::PipelineCompilationOptions {
                                constants: &constants,
                                zero_initialize_workgroup_memory: name != "everything off",
                            },
                        },
                        fragment: Some(wgpu::FragmentState {
                            module,
                            entry_point: Some(desc.fragment),
                            compilation_options: Default::default(),
                            targets: &targets,
                        }),
                        primitive: Default::default(),
                        depth_stencil: None,
                        multisample: Default::default(),
                        multiview_mask: None,
                        cache: None,
                    });
                    variants.push(Variant {
                        form,
                        steps,
                        name: label,
                        pipeline,
                        is_mesh: true,
                    });
                }
            }
        }
    }

    let module = device.create_shader_module(wgpu::include_wgsl!("mesh_shader.wgsl"));
    variants.push(Variant {
        form: MESHLET,
        steps: 0,
        name: "vertex shader".to_string(),
        pipeline: device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("vertex shader"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_vertex"),
                compilation_options: Default::default(),
                targets: &targets,
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        }),
        is_mesh: false,
    });
    variants
}

/// The seed for the order of the variants, which should differ between processes.
fn seed() -> anyhow::Result<u64> {
    if let Some(seed) = std::env::var_os("WGPU_MESH_BENCH_SEED") {
        let seed = seed.to_str().and_then(|seed| seed.parse().ok());
        return seed.context("WGPU_MESH_BENCH_SEED isn't a number");
    }
    let time = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
    Ok(time.as_nanos() as u64)
}

pub fn run_bench(ctx: BenchmarkContext) -> anyhow::Result<Vec<SubBenchResult>> {
    let seed = seed()?;
    let state = State::new(ctx.is_test())?;
    println!("  WGPU_MESH_BENCH_SEED={seed}");
    let output = std::env::var_os("WGPU_MESH_BENCH_DIR").map(PathBuf::from);
    if std::env::var_os("WGPU_MESH_BENCH_SKIP_CHECK").is_none() {
        state.check(output.as_ref());
    }

    let mut cases = state.cases();
    if let Ok(skipped) = std::env::var("WGPU_MESH_BENCH_SKIP_VARIANTS") {
        let skipped: Vec<_> = skipped.split(';').collect();
        cases.retain(|case| {
            let name = &state.variants[case.variant].name;
            !skipped.iter().any(|skipped| name.starts_with(skipped))
        });
    }
    let targets: Vec<_> = state
        .scenes
        .iter()
        .map(|scene| {
            state.create_target(if scene.visible {
                [1024, 512]
            } else {
                SMALL_TARGET
            })
        })
        .collect();
    let mut order: Vec<usize> = (0..cases.len()).collect();
    let mut random = WyRand::new_seed(seed);

    if !ctx.is_test() {
        let start = Instant::now();
        while start.elapsed() < WARM_UP {
            for case in &cases {
                state.measure(case, &targets[case.scene]);
            }
        }
    }

    let mut samples = output.map(|directory| {
        let mut file = BufWriter::new(File::create(directory.join("samples.csv")).unwrap());
        writeln!(
            file,
            "round;position;scene;variant;meshlets;begin;end;gpu_ns;wall_ns"
        )
        .unwrap();
        file
    });
    let names = cases
        .iter()
        .map(|case| {
            let scene = &state.scenes[case.scene].name;
            format!("{scene}: {}", state.variants[case.variant].name)
        })
        .collect();
    let meshlets = state.grid[0] * state.grid[1];
    let mut round = 0;
    let results = iter_many(&ctx, names, "meshlets", meshlets, || {
        let mut durations = vec![Duration::ZERO; cases.len()];
        random.shuffle(&mut order);
        for (position, &i) in order.iter().enumerate() {
            let case = &cases[i];
            let sample = state.measure(case, &targets[case.scene]);
            durations[i] = sample.gpu / state.scenes[case.scene].draws;
            if let Some(file) = &mut samples {
                writeln!(
                    file,
                    "{round};{position};{};{};{};{};{};{};{}",
                    state.scenes[case.scene].name,
                    state.variants[case.variant].name,
                    sample.meshlets,
                    sample.timestamps[0],
                    sample.timestamps[1],
                    sample.gpu.as_nanos(),
                    sample.wall.as_nanos(),
                )
                .unwrap();
            }
        }
        round += 1;
        durations
    });
    Ok(results)
}
