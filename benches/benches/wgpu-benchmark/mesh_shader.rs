use std::{
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
    time::{Duration, Instant},
};

use nanorand::{Rng, WyRand};
use wgpu::util::DeviceExt;
use wgpu_benchmark::{iter_many, BenchmarkContext, SubBenchResult};

use crate::DeviceState;

const MESHLET_VERTICES: u32 = 64;
const MESHLET_TRIANGLES: u32 = 124;
const WORKGROUP_SIZES: [u32; 2] = [64, 128];
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
/// Pixels per meshlet and dimension when the images are compared. With this size and the tilt of
/// `meshlet`, each triangle covers at least one pixel.
const CHECK_CELL: u32 = 40;
const WARM_UP: Duration = Duration::from_secs(1);

struct Scene {
    name: &'static str,
    visible: bool,
    /// Each meshlet reads its own copy of the vertices and triangles, instead of all the same.
    own_data: bool,
}

/// The first only leaves the work of the mesh stage. The second adds memory traffic, and the last
/// also rasterization and fragment shading.
const SCENES: [Scene; 3] = [
    Scene {
        name: "culled",
        visible: false,
        own_data: false,
    },
    Scene {
        name: "culled, own data",
        visible: false,
        own_data: true,
    },
    Scene {
        name: "visible, own data",
        visible: true,
        own_data: true,
    },
];

struct Variant {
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
fn meshlet() -> (Vec<Vertex>, Vec<[u32; 3]>) {
    const RING: u32 = (MESHLET_VERTICES - 2) / 2;

    let vertex = |x: f32, y: f32, z: f32| {
        let length = (x * x + y * y + z * z).sqrt();
        // Tilted, so that no triangle is seen exactly from the side. See also `CHECK_CELL`.
        let (sin, cos) = 0.6_f32.sin_cos();
        let (y, z) = (y * cos - z * sin, y * sin + z * cos);
        let (x, z) = (x * cos - z * sin, x * sin + z * cos);
        Vertex {
            position: [x, y, z * 0.4 + 0.5, 1.0],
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
    draws: u32,
    variants: Vec<Variant>,
    bind_groups: Vec<wgpu::BindGroup>,
    index_buffer: wgpu::Buffer,
    query_set: wgpu::QuerySet,
    resolve_buffer: wgpu::Buffer,
    timestamp_buffer: wgpu::Buffer,
}

struct Sample {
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

        let (grid, draws) = if is_test { ([8, 8], 1) } else { ([128, 64], 8) };
        let meshlets = grid[0] * grid[1];

        let (vertices, triangles) = meshlet();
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
        let vertices = vertices.repeat(meshlets as usize);
        let vertex_buffer = buffer(
            "vertices",
            bytemuck::cast_slice(&vertices),
            wgpu::BufferUsages::STORAGE,
        );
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
        let bind_groups = SCENES
            .iter()
            .map(|scene| {
                let params = buffer(
                    scene.name,
                    bytemuck::bytes_of(&Params {
                        scale: grid.map(|cells| 1.0 / cells as f32),
                        grid_width_log2: grid[0].ilog2(),
                        vertex_count: MESHLET_VERTICES,
                        triangle_count: MESHLET_TRIANGLES,
                        offset: if scene.visible { 0.0 } else { 4.0 },
                        data_mask: if scene.own_data { u32::MAX } else { 0 },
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
            draws,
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
        let [x, y] = self.grid;
        pass.set_pipeline(&variant.pipeline);
        pass.set_bind_group(0, &self.bind_groups[case.scene], &[]);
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
        let writes = wgpu::RenderPassTimestampWrites {
            query_set: &self.query_set,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: Some(1),
        };
        let commands = self.encode(case, self.draws, target, Some(writes)).finish();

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
            timestamps,
            gpu: Duration::from_nanos(gpu as u64),
            wall,
        }
    }

    fn render(&self, case: &Case) -> Vec<u8> {
        let size = self.grid.map(|cells| cells * CHECK_CELL);
        let target = self.create_target(size);
        let mut encoder = self.encode(case, 1, &target, None);
        let bytes_per_row = size[0] * 8;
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

    /// Checks that all variants draw the same image, in which every triangle adds to the pixels
    /// that it covers, and that culled scenes draw nothing.
    fn check(&self, output: Option<&PathBuf>) {
        let mut expected: Option<Vec<u8>> = None;
        for case in self.cases() {
            let image = self.render(&case);
            let scene = &SCENES[case.scene];
            let name = &self.variants[case.variant].name;
            if !scene.visible {
                assert!(
                    image.iter().all(|&byte| byte == 0),
                    "{name} draws something in the scene \"{}\"",
                    scene.name
                );
                continue;
            }
            let expected = expected.get_or_insert_with(|| {
                assert!(image.iter().any(|&byte| byte != 0), "{name} draws nothing");
                if let Some(directory) = output {
                    std::fs::write(directory.join("image.rgba16f"), &image).unwrap();
                }
                image.clone()
            });
            let different = image
                .chunks(8)
                .zip(expected.chunks(8))
                .filter(|(a, b)| a != b)
                .count();
            assert_eq!(different, 0, "{name} draws {different} pixels differently");
        }
        println!(
            "  All {} pipelines draw the same image",
            self.variants.len()
        );
    }

    fn cases(&self) -> Vec<Case> {
        (0..SCENES.len())
            .flat_map(|scene| (0..self.variants.len()).map(move |variant| Case { scene, variant }))
            .collect()
    }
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
    ] {
        // SAFETY: `ms_main` writes every vertex, triangle and index below its counts, which
        // `Params` keeps within the declared maximums, and `meshlet` only has indices below 64.
        let module = unsafe {
            device.create_shader_module_trusted(wgpu::include_wgsl!("mesh_shader.wgsl"), checks)
        };
        for size in WORKGROUP_SIZES {
            let name = format!("{name}, {size}");
            let pipeline = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
                label: Some(&name),
                layout: Some(&layout),
                task: None,
                mesh: wgpu::MeshState {
                    module: &module,
                    entry_point: Some("ms_main"),
                    compilation_options: wgpu::PipelineCompilationOptions {
                        constants: &[("workgroup_size", f64::from(size))],
                        ..Default::default()
                    },
                },
                fragment: Some(wgpu::FragmentState {
                    module: &module,
                    entry_point: Some("fs_mesh"),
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
                name,
                pipeline,
                is_mesh: true,
            });
        }
    }

    let module = device.create_shader_module(wgpu::include_wgsl!("mesh_shader.wgsl"));
    variants.push(Variant {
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

pub fn run_bench(ctx: BenchmarkContext) -> anyhow::Result<Vec<SubBenchResult>> {
    let state = State::new(ctx.is_test())?;
    let output = std::env::var_os("WGPU_MESH_BENCH_DIR").map(PathBuf::from);
    state.check(output.as_ref());

    let cases = state.cases();
    let targets: Vec<_> = SCENES
        .iter()
        .map(|scene| state.create_target(if scene.visible { [1024, 512] } else { [16, 16] }))
        .collect();
    let mut order: Vec<usize> = (0..cases.len()).collect();
    let mut random = WyRand::new_seed(0x8BADF00D);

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
            "round;position;scene;variant;draws;begin;end;gpu_ns;wall_ns"
        )
        .unwrap();
        file
    });
    let names = cases
        .iter()
        .map(|case| {
            let scene = SCENES[case.scene].name;
            format!("{scene}: {}", state.variants[case.variant].name)
        })
        .collect();
    let triangles = state.grid[0] * state.grid[1] * MESHLET_TRIANGLES * state.draws;
    let mut round = 0;
    let results = iter_many(&ctx, names, "triangles", triangles, || {
        let mut durations = vec![Duration::ZERO; cases.len()];
        random.shuffle(&mut order);
        for (position, &i) in order.iter().enumerate() {
            let case = &cases[i];
            let sample = state.measure(case, &targets[case.scene]);
            durations[i] = sample.gpu;
            if let Some(file) = &mut samples {
                writeln!(
                    file,
                    "{round};{position};{};{};{};{};{};{};{}",
                    SCENES[case.scene].name,
                    state.variants[case.variant].name,
                    state.draws,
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
