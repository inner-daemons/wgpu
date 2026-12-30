use wgpu::*;
use wgpu_test::fail;

fn check_visibility_requires_mesh_shader_feature(visibility: ShaderStages) {
    let (device, _queue) = wgpu::Device::noop(&DeviceDescriptor::default());

    fail(
        &device,
        || {
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("mesh shader visibility"),
                entries: &[BindGroupLayoutEntry {
                    binding: 0,
                    visibility,
                    ty: BindingType::Buffer {
                        ty: BufferBindingType::Storage { read_only: true },
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                }],
            })
        },
        Some("EXPERIMENTAL_MESH_SHADER"),
    );
}

#[test]
fn task_visibility_requires_mesh_shader_feature() {
    check_visibility_requires_mesh_shader_feature(ShaderStages::TASK);
}

#[test]
fn mesh_visibility_requires_mesh_shader_feature() {
    check_visibility_requires_mesh_shader_feature(ShaderStages::MESH);
}

/// Every limit for mesh shaders can be raised up to what the adapter has, and lowered.
#[test]
fn request_mesh_shader_limits() {
    let baseline = Limits::defaults().using_recommended_minimum_mesh_shader_values();
    let supported = Limits {
        max_mesh_workgroup_total_count: 1 << 22,
        max_task_payload_size: 16384,
        max_task_workgroup_storage_size: 65536,
        max_mesh_workgroup_storage_size: 28672,
        max_mesh_output_locations: MAX_MESH_OUTPUT_LOCATIONS,
        max_mesh_multiview_view_count: 4,
        ..baseline.clone()
    };
    let instance = Instance::new(InstanceDescriptor {
        backends: Backends::NOOP,
        backend_options: BackendOptions {
            noop: NoopBackendOptions {
                enable: true,
                limits: Some(supported.clone()),
                ..Default::default()
            },
            ..Default::default()
        },
        ..InstanceDescriptor::new_without_display_handle()
    });
    let adapter =
        pollster::block_on(instance.request_adapter(&RequestAdapterOptions::default())).unwrap();
    assert_eq!(adapter.limits(), supported);

    let request = |limits: &Limits| {
        pollster::block_on(adapter.request_device(&DeviceDescriptor {
            required_features: Features::EXPERIMENTAL_MESH_SHADER,
            required_limits: limits.clone(),
            // SAFETY: the noop backend does not execute anything.
            experimental_features: unsafe { ExperimentalFeatures::enabled() },
            ..Default::default()
        }))
        .map(|(device, _)| device.limits())
    };
    assert_eq!(request(&baseline).unwrap(), baseline);
    assert_eq!(request(&supported).unwrap(), supported);

    type LimitField = fn(&mut Limits) -> &mut u32;
    let limits: [(&str, LimitField); 6] = [
        ("max_mesh_workgroup_total_count", |limits| {
            &mut limits.max_mesh_workgroup_total_count
        }),
        ("max_task_payload_size", |limits| {
            &mut limits.max_task_payload_size
        }),
        ("max_task_workgroup_storage_size", |limits| {
            &mut limits.max_task_workgroup_storage_size
        }),
        ("max_mesh_workgroup_storage_size", |limits| {
            &mut limits.max_mesh_workgroup_storage_size
        }),
        ("max_mesh_output_locations", |limits| {
            &mut limits.max_mesh_output_locations
        }),
        ("max_mesh_multiview_view_count", |limits| {
            &mut limits.max_mesh_multiview_view_count
        }),
    ];
    for (name, limit) in limits {
        let mut requested = baseline.clone();
        *limit(&mut requested) = *limit(&mut supported.clone());
        assert_eq!(request(&requested).unwrap(), requested, "{name}");

        *limit(&mut requested) += 1;
        let error = request(&requested).unwrap_err().to_string();
        assert!(error.contains(name), "{error}");

        *limit(&mut requested) = limit(&mut baseline.clone()).saturating_sub(1);
        assert_eq!(request(&requested).unwrap(), requested, "{name}");
    }
}

#[test]
fn device_without_mesh_shaders() {
    let (device, _queue) = Device::noop(&DeviceDescriptor::default());

    let limits = device.limits();
    assert_eq!(limits.max_mesh_workgroup_total_count, 0);
    assert_eq!(limits.max_task_payload_size, 0);
    assert_eq!(limits.max_task_workgroup_storage_size, 0);
    assert_eq!(limits.max_mesh_workgroup_storage_size, 0);
    assert_eq!(limits.max_mesh_output_locations, 0);
    assert_eq!(limits.max_mesh_multiview_view_count, 0);

    let shader = device.create_shader_module(ShaderModuleDescriptor {
        label: None,
        source: ShaderSource::Wgsl(
            "
            @vertex fn vs_main() -> @builtin(position) vec4f { return vec4f(); }
            @fragment fn fs_main() -> @location(0) vec4f { return vec4f(); }
            "
            .into(),
        ),
    });
    let fragment = Some(FragmentState {
        module: &shader,
        entry_point: None,
        compilation_options: Default::default(),
        targets: &[Some(TextureFormat::Rgba8Unorm.into())],
    });
    fail(
        &device,
        || {
            device.create_mesh_pipeline(&MeshPipelineDescriptor {
                label: None,
                layout: None,
                task: None,
                mesh: MeshState {
                    module: &shader,
                    entry_point: None,
                    compilation_options: Default::default(),
                },
                fragment: fragment.clone(),
                primitive: PrimitiveState::default(),
                depth_stencil: None,
                multisample: MultisampleState::default(),
                multiview_mask: None,
                cache: None,
            })
        },
        Some("EXPERIMENTAL_MESH_SHADER"),
    );

    let target = device.create_texture(&TextureDescriptor {
        label: None,
        size: Extent3d::default(),
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8Unorm,
        usage: TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    let view = target.create_view(&TextureViewDescriptor::default());
    let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
        label: None,
        layout: None,
        vertex: VertexState {
            module: &shader,
            entry_point: None,
            compilation_options: Default::default(),
            buffers: &[],
        },
        primitive: PrimitiveState::default(),
        depth_stencil: None,
        multisample: MultisampleState::default(),
        fragment: fragment.clone(),
        multiview_mask: None,
        cache: None,
    });
    for (pipeline, message) in [
        (None, "Render pipeline must be set"),
        (Some(&pipeline), "Wrong pipeline type"),
    ] {
        let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: Operations::default(),
                })],
                ..Default::default()
            });
            if let Some(pipeline) = pipeline {
                pass.set_pipeline(pipeline);
            }
            pass.draw_mesh_tasks(1, 1, 1);
        }
        fail(&device, || encoder.finish(), Some(message));
    }
}
