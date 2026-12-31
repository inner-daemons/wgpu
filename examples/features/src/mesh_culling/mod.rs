//! Draws many instances of a mesh that is split into meshlets. The task shader
//! skips the meshlets that the camera can't see.

mod meshlet;

use std::f32::consts;

use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3, Vec4};
use wgpu::util::DeviceExt;
use winit::{
    event::{ElementState, KeyEvent, WindowEvent},
    keyboard::{Key, NamedKey},
};

use meshlet::Meshlets;

// Must match the constants in `shader.wgsl`.
const INSTANCES_PER_ROW: u32 = 8;
const MESHLETS_PER_TASK: u32 = 32;

const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const START_ANGLE: f32 = 0.5;

/// The `Scene` uniform of the shader.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Scene {
    view_proj: Mat4,
    planes: [Vec4; 6],
    eye: Vec3,
    culling: u32,
    lods: [[u32; 4]; 3],
}

#[derive(Clone, Copy)]
struct Camera {
    eye: Vec3,
    view_proj: Mat4,
}

impl Camera {
    /// A camera that looks at the middle of the scene, at an angle around it.
    fn orbit(angle: f32, distance: f32, aspect: f32) -> Self {
        let eye = distance * Vec3::new(angle.sin(), 0.45, angle.cos());
        let projection =
            glam::camera::rh::proj::directx::perspective(consts::FRAC_PI_4, aspect, 0.5, 100.0);
        let view = glam::camera::rh::view::look_at_mat4(eye, Vec3::ZERO, Vec3::Y);
        Self {
            eye,
            view_proj: projection * view,
        }
    }

    /// The planes of the view frustum. A point `p` is inside if
    /// `dot(plane, (p, 1)) >= 0` for all of them.
    fn frustum_planes(&self) -> [Vec4; 6] {
        let [x, y, z, w] = [0, 1, 2, 3].map(|i| self.view_proj.row(i));
        // Normalized, so that the dot product is a distance.
        [w + x, w - x, w + y, w - y, z, w - z].map(|plane| plane / plane.truncate().length())
    }
}

struct Example {
    pipeline: wgpu::RenderPipeline,
    bind_group: wgpu::BindGroup,
    scene_buffer: wgpu::Buffer,
    depth_view: wgpu::TextureView,
    lods: [[u32; 4]; 3],
    aspect: f32,
    angle: f32,
    distance: f32,
    culling: bool,
    /// For the test: draw only what culling would leave out.
    only_culled: bool,
    /// The camera that culling uses, if it doesn't follow the one that draws.
    frozen: Option<Camera>,
}

fn create_depth_view(
    config: &wgpu::SurfaceConfiguration,
    device: &wgpu::Device,
) -> wgpu::TextureView {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("depth"),
        size: wgpu::Extent3d {
            width: config.width,
            height: config.height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: DEPTH_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
        texture_binding_view_dimension: None,
    });
    texture.create_view(&Default::default())
}

impl Example {
    fn camera(&self) -> Camera {
        Camera::orbit(self.angle, self.distance, self.aspect)
    }
}

impl crate::framework::Example for Example {
    fn required_features() -> wgpu::Features {
        wgpu::Features::EXPERIMENTAL_MESH_SHADER
    }

    fn required_limits() -> wgpu::Limits {
        wgpu::Limits::defaults().using_recommended_minimum_mesh_shader_values()
    }

    fn init(
        config: &wgpu::SurfaceConfiguration,
        _adapter: &wgpu::Adapter,
        device: &wgpu::Device,
        _queue: &wgpu::Queue,
    ) -> Self {
        // Three levels of detail of the same torus, from fine to coarse.
        let mut meshlets = Meshlets::default();
        let lods = [(16, 8), (8, 4), (4, 2)].map(|(major, minor)| {
            let [first, count] = meshlets.add_torus(major, minor);
            [first, count, 0, 0]
        });

        let shader = device.create_shader_module(wgpu::include_wgsl!("shader.wgsl"));
        let pipeline = device.create_mesh_pipeline(&wgpu::MeshPipelineDescriptor {
            label: None,
            layout: None,
            task: Some(wgpu::TaskState {
                module: &shader,
                entry_point: Some("ts_main"),
                compilation_options: Default::default(),
            }),
            mesh: wgpu::MeshState {
                module: &shader,
                entry_point: Some("ms_main"),
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(config.view_formats[0].into())],
            }),
            primitive: wgpu::PrimitiveState {
                cull_mode: Some(wgpu::Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Less),
                stencil: Default::default(),
                bias: Default::default(),
            }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        });

        let scene_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scene"),
            size: size_of::<Scene>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let storage_buffer = |label, contents: &[u8]| {
            device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some(label),
                contents,
                usage: wgpu::BufferUsages::STORAGE,
            })
        };
        let buffers = [
            storage_buffer("meshlets", bytemuck::cast_slice(&meshlets.meshlets)),
            storage_buffer("vertices", bytemuck::cast_slice(&meshlets.vertices)),
            storage_buffer(
                "meshlet vertices",
                bytemuck::cast_slice(&meshlets.meshlet_vertices),
            ),
            storage_buffer(
                "meshlet triangles",
                bytemuck::cast_slice(&meshlets.meshlet_triangles),
            ),
        ];
        let entries: Vec<_> = std::iter::once(&scene_buffer)
            .chain(&buffers)
            .zip(0..)
            .map(|(buffer, binding)| wgpu::BindGroupEntry {
                binding,
                resource: buffer.as_entire_binding(),
            })
            .collect();
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &entries,
        });

        Self {
            pipeline,
            bind_group,
            scene_buffer,
            depth_view: create_depth_view(config, device),
            lods,
            aspect: config.width as f32 / config.height as f32,
            angle: START_ANGLE,
            distance: 14.0,
            culling: true,
            only_culled: false,
            frozen: None,
        }
    }

    fn resize(
        &mut self,
        config: &wgpu::SurfaceConfiguration,
        device: &wgpu::Device,
        _queue: &wgpu::Queue,
    ) {
        self.aspect = config.width as f32 / config.height as f32;
        self.depth_view = create_depth_view(config, device);
    }

    fn update(&mut self, event: WindowEvent) {
        let WindowEvent::KeyboardInput {
            event:
                KeyEvent {
                    logical_key,
                    state: ElementState::Pressed,
                    ..
                },
            ..
        } = event
        else {
            return;
        };
        match logical_key {
            Key::Character(c) if c == "c" => {
                self.culling = !self.culling;
                log::info!("Culling: {}", self.culling);
            }
            Key::Character(c) if c == "f" => {
                self.frozen = match self.frozen {
                    Some(_) => None,
                    None => Some(self.camera()),
                };
                log::info!("Culling camera frozen: {}", self.frozen.is_some());
            }
            Key::Named(NamedKey::ArrowUp) => self.distance = (self.distance - 1.0).max(4.0),
            Key::Named(NamedKey::ArrowDown) => self.distance = (self.distance + 1.0).min(60.0),
            _ => {}
        }
    }

    fn render(&mut self, view: &wgpu::TextureView, device: &wgpu::Device, queue: &wgpu::Queue) {
        let camera = self.camera();
        let cull_camera = self.frozen.unwrap_or(camera);
        let scene = Scene {
            view_proj: camera.view_proj,
            planes: cull_camera.frustum_planes(),
            eye: cull_camera.eye,
            culling: match (self.culling, self.only_culled) {
                (false, _) => 0,
                (true, false) => 1,
                (true, true) => 2,
            },
            lods: self.lods,
        };
        queue.write_buffer(&self.scene_buffer, 0, bytemuck::bytes_of(&scene));

        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.02,
                            g: 0.02,
                            b: 0.03,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            rpass.set_pipeline(&self.pipeline);
            rpass.set_bind_group(0, &self.bind_group, &[]);
            // For each instance, enough task workgroups for the finest level of detail.
            let groups = self.lods[0][1].div_ceil(MESHLETS_PER_TASK);
            rpass.draw_mesh_tasks(groups, INSTANCES_PER_ROW * INSTANCES_PER_ROW, 1);
        }
        queue.submit(Some(encoder.finish()));

        self.angle += 0.003;
    }
}

pub fn main() {
    crate::framework::run::<Example>("mesh_culling");
}

#[cfg(test)]
#[wgpu_test::apply(wgpu_test::gpu_test!)]
pub static TEST: crate::framework::ExampleTestParams = crate::framework::ExampleTestParams {
    name: "mesh_culling",
    image_path: "/examples/features/src/mesh_culling/screenshot.png",
    width: 1024,
    height: 768,
    optional_features: wgpu::Features::default(),
    base_test_parameters: wgpu_test::TestParameters::default()
        .instance_flags(wgpu::InstanceFlags::advanced_debugging()),
    comparisons: &[wgpu_test::ComparisonType::Mean(0.01)],
    _phantom: std::marker::PhantomData::<Example>,
};

/// Renders one frame and returns its pixels.
#[cfg(test)]
async fn render_image(
    example: &mut Example,
    ctx: &wgpu_test::TestingContext,
    texture: &wgpu::Texture,
    readback: &wgpu_test::image::ReadbackBuffers,
) -> Vec<u8> {
    use crate::framework::Example as _;

    let view = texture.create_view(&Default::default());
    example.render(&view, &ctx.device, &ctx.queue);
    let mut encoder = ctx.device.create_command_encoder(&Default::default());
    readback.copy_from(&ctx.device, &mut encoder, texture);
    ctx.queue.submit([encoder.finish()]);
    let image = readback.retrieve(ctx, wgpu::TextureAspect::All).await;
    image.all().to_vec()
}

/// Culling must leave things out, but must not change the picture.
#[cfg(test)]
#[wgpu_test::apply(wgpu_test::gpu_test!)]
pub static TEST_CULLING: wgpu_test::GpuTestConfiguration = wgpu_test::GpuTestConfiguration::new()
    .parameters(
        wgpu_test::TestParameters::default()
            .features(wgpu::Features::EXPERIMENTAL_MESH_SHADER)
            .limits(wgpu::Limits::defaults().using_recommended_minimum_mesh_shader_values())
            .instance_flags(wgpu::InstanceFlags::advanced_debugging()),
    )
    .run_async(|ctx| async move {
        use crate::framework::Example as _;

        let (width, height) = (1024, 768);
        let format = wgpu::TextureFormat::Rgba8UnormSrgb;
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            color_space: wgpu::SurfaceColorSpace::Auto,
            width,
            height,
            desired_maximum_frame_latency: 2,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![format],
        };
        let mut example = Example::init(&config, &ctx.adapter, &ctx.device, &ctx.queue);
        let texture = ctx.device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let readback = wgpu_test::image::ReadbackBuffers::new(&ctx.device, &texture);

        // From close up, so that part of the scene is outside the frustum.
        for (angle, distance) in [(START_ANGLE, 14.0), (2.0, 7.0)] {
            // Culling for the camera that draws, and for one on the other side.
            let other = Camera::orbit(angle + consts::PI, distance, example.aspect);
            let mut images = Vec::new();
            for frozen in [None, Some(other)] {
                for culling in [false, true] {
                    (example.angle, example.distance) = (angle, distance);
                    (example.culling, example.frozen) = (culling, frozen);
                    images.push(render_image(&mut example, &ctx, &texture, &readback).await);
                }
            }
            assert!(images[0] == images[1], "culling changed the picture");
            // Both have the levels of detail of the other camera, so only culling
            // can make them differ.
            assert!(images[2] != images[3], "nothing was culled");
        }

        // Drawn alone, with nothing in front of them, the culled meshlets must not
        // show a single pixel.
        (example.culling, example.only_culled, example.frozen) = (true, true, None);
        // The cone test is only wrong by slivers when it is slightly wrong. The first
        // views were picked because they show such mistakes.
        let views = [
            (3.3, 3.5),
            (2.8, 4.0),
            (3.0, 4.0),
            (3.9, 6.0),
            (0.0, 5.0),
            (1.6, 5.0),
            (0.8, 15.0),
            (4.7, 15.0),
        ];
        for (angle, distance) in views {
            (example.angle, example.distance) = (angle, distance);
            let image = render_image(&mut example, &ctx, &texture, &readback).await;
            assert!(
                image.chunks_exact(4).all(|pixel| pixel == &image[..4]),
                "a visible meshlet was culled at angle {angle}, distance {distance}"
            );
        }
    });
