//! Tests of the checks when a mesh shader draw is recorded.

use core::num::NonZeroU32;

use wgpu::*;
use wgpu_test::{fail, valid};

use super::mesh_pipeline::{device_with, mesh_limits, Pipeline};

const SHADER: &str = "
enable wgpu_mesh_shader;

struct V { @builtin(position) position: vec4<f32> }
var<task_payload> payload: u32;

@task @payload(payload) @workgroup_size(1)
fn ts_main() { emitMeshTasks(1, 1, 1); }
@mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(1)
fn ms_main() { setMeshOutputs(0, 0); }
";

const FEATURES: Features = Features::EXPERIMENTAL_MESH_SHADER
    .union(Features::MULTI_DRAW_INDIRECT_COUNT)
    .union(Features::PIPELINE_STATISTICS_QUERY)
    .union(Features::IMMEDIATES);

fn mesh_pipeline(device: &Device, task: bool) -> RenderPipeline {
    let without_task = SHADER.replace("@primitives(1) @payload(payload)", "@primitives(1)");
    Pipeline {
        source: if task { SHADER } else { &without_task },
        task,
        ..Default::default()
    }
    .create(device)
}

fn vertex_pipeline(device: &Device) -> RenderPipeline {
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: ShaderSource::Wgsl(
            "@vertex fn vs() -> @builtin(position) vec4f { return vec4f(); }".into(),
        ),
    });
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: VertexState {
            module: &module,
            entry_point: None,
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: PrimitiveState::default(),
        depth_stencil: Some(DepthStencilState {
            format: TextureFormat::Depth32Float,
            depth_write_enabled: Some(true),
            depth_compare: Some(CompareFunction::Always),
            stencil: StencilState::default(),
            bias: DepthBiasState::default(),
        }),
        multisample: MultisampleState::default(),
        fragment: None,
        multiview_mask: None,
        cache: None,
    })
}

/// Records a render pass, and checks that it's valid or has the expected error.
#[track_caller]
fn record(
    device: &Device,
    multiview_mask: Option<NonZeroU32>,
    expected: Option<&str>,
    f: impl FnOnce(&mut RenderPass),
) {
    let depth = device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: multiview_mask.map_or(1, |mask| 32 - mask.leading_zeros()),
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Depth32Float,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = depth.create_view(&TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
    f(&mut encoder.begin_render_pass(&RenderPassDescriptor {
        depth_stencil_attachment: Some(RenderPassDepthStencilAttachment {
            view: &view,
            depth_ops: Some(Operations {
                load: LoadOp::Clear(1.0),
                store: StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        multiview_mask,
        ..Default::default()
    }));
    match expected {
        None => {
            valid(device, || encoder.finish());
        }
        Some(expected) => {
            fail(device, || encoder.finish(), Some(expected));
        }
    }
}

/// C30 and C31, with the grids of section 10.1 of `docs/mesh-shader-rework-tests.md`.
#[test]
fn grids() {
    // Whether the grid is valid for a total of 2^20 - 1, and of 2^22.
    let mut grids = vec![
        ([0, 0, 0], true, true),
        ([0, 5, 5], true, true),
        ([5, 0, 5], true, true),
        ([5, 5, 0], true, true),
        ([0, 65536, 1], false, false),
        ([65536, 1, 0], false, false),
        ([65535, 16, 1], true, true),
        ([1025, 1023, 1], true, true),
        ([1024, 1024, 1], false, true),
        ([65535, 17, 1], false, true),
        ([2049, 2047, 1], false, true),
        ([65535, 64, 1], false, true),
        ([2048, 2048, 1], false, true),
        ([65535, 65, 1], false, false),
        ([2048, 2048, 1024], false, false),
        ([32768, 32768, 4], false, false),
        ([65535; 3], false, false),
        ([u32::MAX; 3], false, false),
    ];
    for i in 0..3 {
        for (length, is_valid) in [(65535, true), (65536, false)] {
            let mut grid = [1; 3];
            grid[i] = length;
            grids.push((grid, is_valid, is_valid));
        }
    }

    for (total, mesh_fits) in [
        ((1 << 20) - 1, (|small, _| small) as fn(bool, bool) -> bool),
        (1 << 22, |_, large| large),
    ] {
        let (device, _queue) = device_with(
            FEATURES,
            Limits {
                max_mesh_workgroup_total_count: total,
                ..mesh_limits()
            },
        );
        let mesh = mesh_pipeline(&device, false);
        let task = mesh_pipeline(&device, true);
        for &([x, y, z], small, large) in &grids {
            // The limit for the total number of mesh workgroups doesn't apply to task shaders.
            for (pipeline, is_valid) in [(&mesh, mesh_fits(small, large)), (&task, large)] {
                let expected = (!is_valid).then_some("Workgroup size");
                record(&device, None, expected, |pass| {
                    pass.set_pipeline(pipeline);
                    pass.draw_mesh_tasks(x, y, z);
                });
            }
        }
    }

    // The error names the limit that applies.
    let (device, _queue) = device_with(FEATURES, mesh_limits());
    for (task, grid, expected) in [
        (false, [1, 65536, 1], "MAX_MESH_WORKGROUPS_PER_DIMENSION"),
        (false, [1024, 1024, 1], "max_mesh_workgroup_total_count"),
        (true, [1, 65536, 1], "MAX_TASK_WORKGROUPS_PER_DIMENSION"),
        (true, [65535, 65, 1], "MAX_TASK_WORKGROUP_TOTAL_COUNT"),
    ] {
        let pipeline = mesh_pipeline(&device, task);
        record(&device, None, Some(expected), |pass| {
            pass.set_pipeline(&pipeline);
            pass.draw_mesh_tasks(grid[0], grid[1], grid[2]);
        });
    }
}

struct Draws {
    device: Device,
    _queue: Queue,
    indirect: Buffer,
}

type Draw = fn(&mut RenderPass, &Buffer);

impl Draws {
    const MESH: [Draw; 5] = [
        |pass, _| pass.draw_mesh_tasks(1, 1, 1),
        |pass, _| pass.draw_mesh_tasks(0, 1, 1),
        |pass, buffer| pass.draw_mesh_tasks_indirect(buffer, 0),
        |pass, buffer| pass.multi_draw_mesh_tasks_indirect(buffer, 0, 2),
        |pass, buffer| pass.multi_draw_mesh_tasks_indirect_count(buffer, 0, buffer, 128, 2),
    ];
    const VERTEX: [Draw; 4] = [
        |pass, _| pass.draw(0..3, 0..1),
        |pass, buffer| pass.draw_indirect(buffer, 0),
        |pass, buffer| pass.multi_draw_indirect(buffer, 0, 2),
        |pass, buffer| pass.multi_draw_indirect_count(buffer, 0, buffer, 128, 2),
    ];
    const INDEXED: [Draw; 4] = [
        |pass, _| pass.draw_indexed(0..3, 0, 0..1),
        |pass, buffer| pass.draw_indexed_indirect(buffer, 0),
        |pass, buffer| pass.multi_draw_indexed_indirect(buffer, 0, 2),
        |pass, buffer| pass.multi_draw_indexed_indirect_count(buffer, 0, buffer, 128, 2),
    ];

    fn new() -> Self {
        let (device, _queue) = device_with(FEATURES, mesh_limits());
        let indirect = device.create_buffer(&BufferDescriptor {
            label: None,
            size: 256,
            usage: BufferUsages::INDIRECT | BufferUsages::INDEX,
            mapped_at_creation: false,
        });
        Self {
            device,
            _queue,
            indirect,
        }
    }
}

#[test]
fn pipeline_kinds() {
    let draws = Draws::new();
    let Draws {
        device, indirect, ..
    } = &draws;
    let mesh = mesh_pipeline(device, false);
    let task = mesh_pipeline(device, true);
    let vertex = vertex_pipeline(device);
    let wrong = Some("Wrong pipeline type");
    for (pipeline, mesh_error, vertex_error) in [
        (Some(&mesh), None, wrong),
        (Some(&task), None, wrong),
        (Some(&vertex), wrong, None),
        (
            None,
            Some("Render pipeline must be set"),
            Some("Render pipeline must be set"),
        ),
    ] {
        for (list, expected) in [
            (&Draws::MESH[..], mesh_error),
            (&Draws::VERTEX[..], vertex_error),
            (&Draws::INDEXED[..], vertex_error),
        ] {
            for draw in list {
                record(device, None, expected, |pass| {
                    pass.set_index_buffer(indirect.slice(..), IndexFormat::Uint32);
                    if let Some(pipeline) = pipeline {
                        pass.set_pipeline(pipeline);
                    }
                    draw(pass, indirect);
                });
            }
        }
    }
}

/// The tests of wgpu-core have mesh shader draws in render bundles.
#[test]
fn vertex_draws_in_render_bundles() {
    let draws = Draws::new();
    let Draws {
        device, indirect, ..
    } = &draws;
    for (pipeline, expected) in [
        (mesh_pipeline(device, false), Some("Wrong pipeline type")),
        (mesh_pipeline(device, true), Some("Wrong pipeline type")),
        (vertex_pipeline(device), None),
    ] {
        type BundleDraw = fn(&mut RenderBundleEncoder, &Buffer);
        let draws: [BundleDraw; 4] = [
            |bundle, _| bundle.draw(0..3, 0..1),
            |bundle, _| bundle.draw_indexed(0..3, 0, 0..1),
            |bundle, buffer| bundle.draw_indirect(buffer, 0),
            |bundle, buffer| bundle.draw_indexed_indirect(buffer, 0),
        ];
        for draw in draws {
            let finish = || {
                let mut encoder =
                    device.create_render_bundle_encoder(&RenderBundleEncoderDescriptor {
                        label: None,
                        color_formats: &[],
                        depth_stencil: Some(RenderBundleDepthStencil {
                            format: TextureFormat::Depth32Float,
                            depth_read_only: false,
                            stencil_read_only: true,
                        }),
                        sample_count: 1,
                        multiview_mask: None,
                    });
                encoder.set_pipeline(&pipeline);
                encoder.set_index_buffer(indirect.slice(..), IndexFormat::Uint32);
                draw(&mut encoder, indirect);
                encoder.finish(&RenderBundleDescriptor::default())
            };
            match expected {
                None => {
                    valid(device, finish);
                }
                Some(expected) => {
                    fail(device, finish, Some(expected));
                }
            }
        }
    }
}

/// O31. The tests of wgpu-core do the same for render bundles.
#[test]
fn pipeline_statistics_queries() {
    let draws = Draws::new();
    let Draws {
        device, indirect, ..
    } = &draws;
    let mesh = mesh_pipeline(device, false);
    let task = mesh_pipeline(device, true);
    let vertex = vertex_pipeline(device);
    let forbidden = PipelineStatisticsTypes::VERTEX_SHADER_INVOCATIONS
        | PipelineStatisticsTypes::CLIPPER_INVOCATIONS
        | PipelineStatisticsTypes::CLIPPER_PRIMITIVES_OUT;
    for types in PipelineStatisticsTypes::all()
        .iter()
        .chain([PipelineStatisticsTypes::all()])
    {
        let query_set = device.create_query_set(&QuerySetDescriptor {
            label: None,
            ty: QueryType::PipelineStatistics(types),
            count: 1,
        });
        let expected = types
            .intersects(forbidden)
            .then_some("while a pipeline statistics query");
        for draw in Draws::MESH {
            for pipeline in [&mesh, &task] {
                record(device, None, expected, |pass| {
                    pass.set_pipeline(pipeline);
                    pass.begin_pipeline_statistics_query(&query_set, 0);
                    draw(pass, indirect);
                    pass.end_pipeline_statistics_query();
                });
                record(device, None, None, |pass| {
                    pass.set_pipeline(pipeline);
                    draw(pass, indirect);
                    pass.begin_pipeline_statistics_query(&query_set, 0);
                    pass.end_pipeline_statistics_query();
                    draw(pass, indirect);
                });
            }
        }
        for draw in Draws::VERTEX {
            record(device, None, None, |pass| {
                pass.set_pipeline(&vertex);
                pass.begin_pipeline_statistics_query(&query_set, 0);
                draw(pass, indirect);
                pass.end_pipeline_statistics_query();
            });
        }
    }
}

/// V11: the limits are checked for the pipeline. The mask of the pass must be the same.
#[test]
fn multiview_masks() {
    let (device, _queue) = device_with(
        FEATURES
            | Features::MULTIVIEW
            | Features::SELECTIVE_MULTIVIEW
            | Features::EXPERIMENTAL_MESH_SHADER_MULTIVIEW,
        Limits {
            max_multiview_view_count: 4,
            max_mesh_multiview_view_count: 2,
            ..mesh_limits()
        },
    );
    let pipeline = |multiview_mask| {
        Pipeline {
            source: SHADER,
            task: true,
            multiview_mask,
            ..Default::default()
        }
        .create(&device)
    };
    for (pipeline_mask, pass_mask, is_valid) in [
        (0b11, 0b11, true),
        (0b10, 0b10, true),
        (0b11, 0b111, false),
        (0b11, 0b10, false),
        (0b11, 0, false),
        (0, 0b11, false),
    ] {
        let pipeline = pipeline(pipeline_mask);
        let expected = (!is_valid).then_some("multiview");
        record(&device, NonZeroU32::new(pass_mask), expected, |pass| {
            pass.set_pipeline(&pipeline);
            pass.draw_mesh_tasks(1, 1, 1);
        });
    }
}

const RESOURCES: &str = "
enable wgpu_mesh_shader;

struct V { @builtin(position) position: vec4<f32> }
struct Data { a: vec4<u32>, b: array<u32> }
var<task_payload> payload: u32;
@group(0) @binding(0) var<storage, read_write> output: vec4<u32>;
@group(0) @binding(1) var<storage, read> input: Data;
var<immediate> data: u32;

@task @payload(payload) @workgroup_size(1)
fn ts_main() { TASK emitMeshTasks(1, 1, 1); }
@mesh(triangles) @vertices(3, V) @primitives(1) @payload(payload) @workgroup_size(1)
fn ms_main() { MESH setMeshOutputs(0, 0); }
";

fn source(task: &str, mesh: &str) -> String {
    RESOURCES.replace("TASK", task).replace("MESH", mesh)
}

/// Buffers that only the task shader or only the mesh shader uses are checked at each draw.
#[test]
fn buffers() {
    let (device, _queue) = device_with(
        FEATURES,
        Limits {
            max_immediate_size: 16,
            ..mesh_limits()
        },
    );
    let write = "output.x = 1u;";
    let read = "_ = input.b[0];";
    let buffer = |size| {
        device.create_buffer(&BufferDescriptor {
            label: None,
            size,
            usage: BufferUsages::STORAGE | BufferUsages::INDIRECT,
            mapped_at_creation: false,
        })
    };
    let [a, b, small] = [32, 32, 16].map(buffer);

    for (task, mesh) in [(write, read), (read, write), (write, write), (read, read)] {
        let source = source(task, mesh);
        let writes = task == write || mesh == write;
        let reads = task == read || mesh == read;
        // Without a minimum size, so that it's checked at the draw.
        let entry = |binding, read_only| BindGroupLayoutEntry {
            binding,
            visibility: ShaderStages::TASK | ShaderStages::MESH,
            ty: BindingType::Buffer {
                ty: BufferBindingType::Storage { read_only },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let mut layout_entries = vec![];
        if writes {
            layout_entries.push(entry(0, false));
        }
        if reads {
            layout_entries.push(entry(1, true));
        }
        let group_layout = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: None,
            entries: &layout_entries,
        });
        let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&group_layout)],
            immediate_size: 0,
        });
        let pipeline = Pipeline {
            source: &source,
            task: true,
            layout: Some(&layout),
            ..Default::default()
        }
        .create(&device);
        for (written, read, indirect, expected) in [
            (&a, &b, false, None),
            (
                &a,
                &a,
                false,
                (writes && reads).then_some("conflicting usages"),
            ),
            (&a, &b, true, writes.then_some("conflicting usages")),
            (
                &a,
                &small,
                false,
                reads.then_some("where the shader expects"),
            ),
        ] {
            let mut entries = vec![];
            if writes {
                entries.push(BindGroupEntry {
                    binding: 0,
                    resource: written.as_entire_binding(),
                });
            }
            if reads {
                entries.push(BindGroupEntry {
                    binding: 1,
                    resource: read.as_entire_binding(),
                });
            }
            let group = device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &group_layout,
                entries: &entries,
            });
            record(&device, None, expected, |pass| {
                pass.set_pipeline(&pipeline);
                pass.set_bind_group(0, &group, &[]);
                if indirect {
                    pass.draw_mesh_tasks_indirect(&a, 0);
                } else {
                    pass.draw_mesh_tasks(1, 1, 1);
                }
            });
        }
        record(&device, None, Some("expects a BindGroup"), |pass| {
            pass.set_pipeline(&pipeline);
            pass.draw_mesh_tasks(1, 1, 1);
        });
    }

    let use_immediate = "_ = data + 1u;";
    for (task, mesh) in [(use_immediate, ""), ("", use_immediate)] {
        let source = source(task, mesh);
        let pipeline = Pipeline {
            source: &source,
            task: true,
            ..Default::default()
        }
        .create(&device);
        for is_set in [false, true] {
            let expected = (!is_set).then_some("Not all immediate data");
            record(&device, None, expected, |pass| {
                pass.set_pipeline(&pipeline);
                if is_set {
                    pass.set_immediates(0, &[0; 4]);
                }
                pass.draw_mesh_tasks(1, 1, 1);
            });
        }
    }
}
