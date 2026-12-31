//! Mesh outputs can't be read back, so fragment shaders write what they receive to
//! a storage buffer, or to the color target.

use core::num::NonZeroU32;

use wgpu::util::DeviceExt;
use wgpu_test::{image::ReadbackBuffers, FailureCase, TestParameters, TestingContext};

/// The width and height of the color target
pub const SIZE: u32 = 16;
/// How many records there are
pub const RECORDS: usize = 256;
/// What records contain before the draws, except for the first word, which is zero.
pub const UNWRITTEN: u32 = 0xDEAD_BEEF;

/// The first word counts how often the fragment shader ran for the record.
pub type Record = [u32; 16];

const PRELUDE: &str = "
@group(0) @binding(0) var<uniform> params: vec4<u32>;
@group(0) @binding(1) var<storage, read_write> records: array<array<atomic<u32>, 16>, 256>;

// A triangle that covers the whole target.
fn fullscreen(corner: u32) -> vec4<f32> {
    return vec4(f32(corner & 1) * 4.0 - 1.0, f32(corner >> 1) * 4.0 - 1.0, 0.5, 1.0);
}

// With these corners, triangle `i` only covers the center of pixel `(i % 16, i / 16)`.
fn pixel(i: u32, offset: vec2<f32>) -> vec4<f32> {
    let position = vec2(f32(i % 16), f32(i / 16)) + 0.5 + offset;
    return vec4(position.x / 8.0 - 1.0, 1.0 - position.y / 8.0, 0.5, 1.0);
}
fn pixel_corner(i: u32, corner: u32) -> vec4<f32> {
    switch corner {
        case 0: { return pixel(i, vec2(0.0, -0.4)); }
        case 1: { return pixel(i, vec2(-0.4, 0.4)); }
        default: { return pixel(i, vec2(0.4, 0.4)); }
    }
}

// On a circle, so a triangle of vertices that are a third of it apart covers many pixels.
fn ring(i: u32, count: u32) -> vec4<f32> {
    let angle = 6.2831853 * f32(i) / f32(count);
    return vec4(cos(angle), sin(angle), 0.5, 1.0);
}
fn ring_corner(primitive: u32, corner: u32, count: u32) -> u32 {
    return (primitive + corner * count / 3) % count;
}

// For [`Output::assert_runs`]
fn log_run(index: u32) {
    let record = index / 480;
    atomicAdd(&records[record][0], 1);
    atomicXor(&records[record][1 + index % 480 / 32], 1u << (index % 32));
}
";

pub fn mesh_params() -> TestParameters {
    TestParameters::default()
        .features(wgpu::Features::EXPERIMENTAL_MESH_SHADER)
        .downlevel_flags(wgpu::DownlevelFlags::FRAGMENT_WRITABLE_STORAGE)
        .limits(wgpu::Limits::default().using_recommended_minimum_mesh_shader_values())
        // Untested: version 1.4.363 of the SDK's driver doesn't have `VK_EXT_mesh_shader`.
        .skip(FailureCase::kosmic_krisp())
}

pub struct Program<'a> {
    /// `enable` directives other than the one for mesh shaders
    pub enables: &'a str,
    pub source: &'a str,
    pub checks: wgpu::ShaderRuntimeChecks,
    pub topology: wgpu::PrimitiveTopology,
    pub cull_mode: Option<wgpu::Face>,
    pub zero_initialize_workgroup_memory: bool,
    /// A depth format makes this a depth-only pass. [`Output::pixels`] then has the depth in the
    /// first component.
    pub format: wgpu::TextureFormat,
    /// The number of layers of the color target. More than one makes it a multiview pass.
    pub views: u32,
    /// Bind group 1
    pub resources: Option<(&'a wgpu::BindGroupLayout, &'a wgpu::BindGroup)>,
}

impl Default for Program<'_> {
    fn default() -> Self {
        Self {
            enables: "",
            source: "",
            checks: wgpu::ShaderRuntimeChecks::checked(),
            topology: wgpu::PrimitiveTopology::TriangleList,
            cull_mode: None,
            zero_initialize_workgroup_memory: true,
            format: wgpu::TextureFormat::Rgba32Uint,
            views: 1,
            resources: None,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Geometry<'a> {
    Mesh {
        task: Option<&'a str>,
        mesh: &'a str,
        grid: [u32; 3],
    },
    Vertices {
        entry_point: &'a str,
        count: u32,
    },
    /// The indices are 0 to `count`, in reverse.
    Indexed {
        entry_point: &'a str,
        count: u32,
    },
}

impl<'a> Geometry<'a> {
    /// One workgroup without a task shader
    pub fn mesh(mesh: &'a str) -> Self {
        Self::Mesh {
            task: None,
            mesh,
            grid: [1; 3],
        }
    }
}

#[derive(Clone, Copy)]
pub struct Draw<'a> {
    pub geometry: Geometry<'a>,
    /// Empty for no fragment shader
    pub fragment: &'a str,
    pub params: [u32; 4],
    /// Values of overrides
    pub constants: &'a [(&'a str, f64)],
    /// How often to draw a [`Geometry::Mesh`]
    pub times: u32,
}

impl<'a> Draw<'a> {
    pub fn new(geometry: Geometry<'a>, fragment: &'a str) -> Self {
        Self {
            geometry,
            fragment,
            params: [0; 4],
            constants: &[],
            times: 1,
        }
    }
}

pub struct Output {
    pub records: Vec<Record>,
    /// The color target, layer by layer and row by row. Pixels start as zero.
    pub pixels: Vec<[u32; 4]>,
}

impl Output {
    /// Compare the words of a record after the hit count.
    #[track_caller]
    pub fn assert_record(&self, index: usize, words: &[u32]) {
        let record = &self.records[index];
        assert!(record[0] > 0, "record {index} wasn't hit");
        assert_eq!(&record[1..=words.len()], words, "record {index}");
    }

    #[track_caller]
    pub fn assert_no_record(&self, index: usize) {
        let mut empty = [UNWRITTEN; 16];
        empty[0] = 0;
        assert_eq!(self.records[index], empty, "record {index}");
    }

    #[track_caller]
    pub fn assert_no_records_from(&self, start: usize) {
        for index in start..RECORDS {
            self.assert_no_record(index);
        }
    }

    /// Check that `log_run` was called exactly once for each of `indices`, and not for any others.
    #[track_caller]
    pub fn assert_runs(&self, indices: impl IntoIterator<Item = u32>) {
        let mut expected = vec![[UNWRITTEN; 16]; RECORDS];
        expected.iter_mut().for_each(|record| record[0] = 0);
        for index in indices {
            let record = &mut expected[index as usize / 480];
            record[0] += 1;
            record[1 + index as usize % 480 / 32] ^= 1 << (index % 32);
        }
        for (i, (record, expected)) in self.records.iter().zip(&expected).enumerate() {
            assert_eq!(record, expected, "runs from {}", i * 480);
        }
    }

    #[track_caller]
    pub fn assert_pixels(&self, expected: impl Fn(u32, u32) -> [u32; 4]) {
        self.assert_layer(0, expected);
    }

    #[track_caller]
    pub fn assert_layer(&self, layer: u32, expected: impl Fn(u32, u32) -> [u32; 4]) {
        for y in 0..SIZE {
            for x in 0..SIZE {
                let pixel = self.pixels[((layer * SIZE + y) * SIZE + x) as usize];
                assert_eq!(pixel, expected(x, y), "pixel ({x}, {y}) of layer {layer}");
            }
        }
    }
}

/// Create another device, with the limits that `raise` changes. Its second argument has those of
/// the adapter.
pub async fn with_limits(
    ctx: &TestingContext,
    raise: impl FnOnce(&mut wgpu::Limits, wgpu::Limits),
) -> TestingContext {
    let mut limits = ctx.device_limits.clone();
    raise(&mut limits, ctx.adapter.limits());
    let (device, queue) =
        wgpu_test::initialize_device(&ctx.adapter, ctx.device_features, limits.clone()).await;
    TestingContext {
        instance: ctx.instance.clone(),
        adapter: ctx.adapter.clone(),
        adapter_info: ctx.adapter_info.clone(),
        adapter_downlevel_capabilities: ctx.adapter_downlevel_capabilities.clone(),
        device,
        device_features: ctx.device_features,
        device_limits: limits,
        queue,
    }
}

/// A bind group for [`Program::resources`] with a uniform buffer
pub fn uniforms(
    device: &wgpu::Device,
    visibility: wgpu::ShaderStages,
    contents: &[u8],
) -> (wgpu::BindGroupLayout, wgpu::BindGroup) {
    let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents,
        usage: wgpu::BufferUsages::UNIFORM,
    });
    let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[wgpu::BindGroupLayoutEntry {
            binding: 0,
            visibility,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        }],
    });
    let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &layout,
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: buffer.as_entire_binding(),
        }],
    });
    (layout, bind_group)
}

pub fn create_shader(device: &wgpu::Device, program: &Program<'_>) -> wgpu::ShaderModule {
    let source = format!(
        "enable wgpu_mesh_shader;\n{}\n{PRELUDE}\n{}",
        program.enables, program.source
    );
    // SAFETY: Tests only turn off checks that their shaders don't depend on.
    unsafe {
        device.create_shader_module_trusted(
            wgpu::ShaderModuleDescriptor {
                label: None,
                source: wgpu::ShaderSource::Wgsl(source.into()),
            },
            program.checks,
        )
    }
}

/// Run all draws in one render pass.
pub async fn render(ctx: &TestingContext, program: &Program<'_>, draws: &[Draw<'_>]) -> Output {
    let device = &ctx.device;
    let shader = create_shader(device, program);

    let mut initial_records = [[UNWRITTEN; 16]; RECORDS];
    initial_records.iter_mut().for_each(|record| record[0] = 0);
    let records = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
        label: None,
        contents: bytemuck::cast_slice(initial_records.as_flattened()),
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
    });
    let records_readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: records.size(),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: program.views,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: program.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = texture.create_view(&Default::default());
    let multiview_mask = match program.views {
        1 => None,
        views => NonZeroU32::new((1 << views) - 1),
    };
    let texture_readback = ReadbackBuffers::new(device, &texture);

    let buffer_entry = |binding, visibility, ty| wgpu::BindGroupLayoutEntry {
        binding,
        visibility,
        ty: wgpu::BindingType::Buffer {
            ty,
            has_dynamic_offset: false,
            min_binding_size: None,
        },
        count: None,
    };
    let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            buffer_entry(
                0,
                wgpu::ShaderStages::TASK
                    | wgpu::ShaderStages::MESH
                    | wgpu::ShaderStages::VERTEX_FRAGMENT,
                wgpu::BufferBindingType::Uniform,
            ),
            buffer_entry(
                1,
                wgpu::ShaderStages::TASK | wgpu::ShaderStages::MESH | wgpu::ShaderStages::FRAGMENT,
                wgpu::BufferBindingType::Storage { read_only: false },
            ),
        ],
    });
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
        label: None,
        bind_group_layouts: &[
            Some(&bind_group_layout),
            program.resources.map(|(layout, _)| layout),
        ],
        immediate_size: 0,
    });

    let is_depth = program.format.has_depth_aspect();
    let color_attachment = wgpu::RenderPassColorAttachment {
        view: &view,
        resolve_target: None,
        depth_slice: None,
        ops: wgpu::Operations {
            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
            store: wgpu::StoreOp::Store,
        },
    };
    let depth_attachment = wgpu::RenderPassDepthStencilAttachment {
        view: &view,
        depth_ops: Some(wgpu::Operations {
            load: wgpu::LoadOp::Clear(1.0),
            store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
    };
    let depth_stencil = is_depth.then(|| wgpu::DepthStencilState {
        format: program.format,
        depth_write_enabled: Some(true),
        depth_compare: Some(wgpu::CompareFunction::Less),
        stencil: Default::default(),
        bias: Default::default(),
    });

    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let color_attachments = [Some(color_attachment)];
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: if is_depth { &[] } else { &color_attachments },
            depth_stencil_attachment: is_depth.then_some(depth_attachment),
            multiview_mask,
            ..Default::default()
        });
        if let Some((_, resources)) = program.resources {
            pass.set_bind_group(1, resources, &[]);
        }
        let mut bound_params = None;
        for draw in draws {
            // Otherwise, the bind group has to survive the change of the pipeline.
            if bound_params != Some(draw.params) {
                bound_params = Some(draw.params);
                let params = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                    label: None,
                    contents: bytemuck::bytes_of(&draw.params),
                    usage: wgpu::BufferUsages::UNIFORM,
                });
                let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: None,
                    layout: &bind_group_layout,
                    entries: &[
                        wgpu::BindGroupEntry {
                            binding: 0,
                            resource: params.as_entire_binding(),
                        },
                        wgpu::BindGroupEntry {
                            binding: 1,
                            resource: records.as_entire_binding(),
                        },
                    ],
                });
                pass.set_bind_group(0, &bind_group, &[]);
            }
            let compilation_options = wgpu::PipelineCompilationOptions {
                constants: draw.constants,
                zero_initialize_workgroup_memory: program.zero_initialize_workgroup_memory,
            };
            let color_targets = [Some(program.format.into())];
            let targets = if is_depth { &[] } else { &color_targets[..] };
            let fragment = (!draw.fragment.is_empty()).then(|| wgpu::FragmentState {
                module: &shader,
                entry_point: Some(draw.fragment),
                targets,
                compilation_options: compilation_options.clone(),
            });
            let primitive = wgpu::PrimitiveState {
                topology: program.topology,
                cull_mode: program.cull_mode,
                ..Default::default()
            };
            match draw.geometry {
                Geometry::Mesh { task, mesh, grid } => {
                    let pipeline = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
                        label: None,
                        layout: Some(&layout),
                        task: task.map(|entry_point| wgpu::TaskState {
                            module: &shader,
                            entry_point: Some(entry_point),
                            compilation_options: compilation_options.clone(),
                        }),
                        mesh: wgpu::MeshState {
                            module: &shader,
                            entry_point: Some(mesh),
                            compilation_options: compilation_options.clone(),
                        },
                        fragment,
                        primitive,
                        depth_stencil: depth_stencil.clone(),
                        multisample: Default::default(),
                        multiview_mask,
                        cache: None,
                    });
                    pass.set_pipeline(&pipeline);
                    for _ in 0..draw.times {
                        pass.draw_mesh_tasks(grid[0], grid[1], grid[2]);
                    }
                }
                Geometry::Vertices { entry_point, count }
                | Geometry::Indexed { entry_point, count } => {
                    let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                        label: None,
                        layout: Some(&layout),
                        vertex: wgpu::VertexState {
                            module: &shader,
                            entry_point: Some(entry_point),
                            compilation_options: compilation_options.clone(),
                            buffers: &[],
                        },
                        fragment,
                        primitive,
                        depth_stencil: depth_stencil.clone(),
                        multisample: Default::default(),
                        multiview_mask,
                        cache: None,
                    });
                    pass.set_pipeline(&pipeline);
                    if let Geometry::Indexed { .. } = draw.geometry {
                        let indices: Vec<u32> = (0..count).rev().collect();
                        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                            label: None,
                            contents: bytemuck::cast_slice(&indices),
                            usage: wgpu::BufferUsages::INDEX,
                        });
                        pass.set_index_buffer(buffer.slice(..), wgpu::IndexFormat::Uint32);
                        pass.draw_indexed(0..count, 0, 0..1);
                    } else {
                        pass.draw(0..count, 0..1);
                    }
                }
            }
        }
    }
    texture_readback.copy_from(device, &mut encoder, &texture);
    encoder.copy_buffer_to_buffer(&records, 0, &records_readback, 0, records.size());
    ctx.queue.submit([encoder.finish()]);

    let slice = records_readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, Result::unwrap);
    ctx.async_poll(wgpu::PollType::wait_indefinitely())
        .await
        .unwrap();
    let records: Vec<Record> = bytemuck::cast_slice(&slice.get_mapped_range().unwrap()).to_vec();
    // The readback buffer stays zero if the GPU doesn't finish the commands, which wgpu doesn't
    // report on Metal.
    assert!(
        records.as_flattened().contains(&UNWRITTEN),
        "the submission failed"
    );
    let pixels = texture_readback
        .retrieve(ctx, wgpu::TextureAspect::All)
        .await;
    let pixels = match is_depth {
        true => bytemuck::pod_collect_to_vec::<_, u32>(pixels.all())
            .into_iter()
            .map(|depth| [depth, 0, 0, 0])
            .collect(),
        false => bytemuck::pod_collect_to_vec(pixels.all()),
    };
    Output { records, pixels }
}
