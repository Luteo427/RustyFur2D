use crate::render_components::CameraRenderSettings2D;
use wgpu::util::DeviceExt;

pub(super) struct Bloom {
    pipeline: wgpu::RenderPipeline,
    sampler: wgpu::Sampler,
    targets: [Option<Target>; 2],
}

struct Target {
    view: wgpu::TextureView,
    buffer: wgpu::Buffer,
    bindings: wgpu::BindGroup,
    size: [u32; 2],
}

impl Bloom {
    pub(super) fn new(device: &wgpu::Device, format: wgpu::TextureFormat) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("bloom.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Bloom composite"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("fullscreen"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("composite"),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..Default::default()
        });
        Self {
            pipeline,
            sampler,
            targets: [None, None],
        }
    }

    pub(super) fn prepare(
        &mut self,
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        queue: &wgpu::Queue,
        index: usize,
        size: [u32; 2],
        settings: CameraRenderSettings2D,
    ) {
        if settings.bloom <= 0.0 || !settings.valid() {
            self.targets[index] = None;
            return;
        }
        let target = &mut self.targets[index];
        if target.as_ref().is_none_or(|target| target.size != size) {
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Unprocessed scene color"),
                size: wgpu::Extent3d {
                    width: size[0],
                    height: size[1],
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING
                    | wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            });
            let view = texture.create_view(&Default::default());
            let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
                label: Some("Bloom parameters"),
                contents: &[0; 16],
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::UNIFORM,
            });
            let bindings = device.create_bind_group(&wgpu::BindGroupDescriptor {
                label: Some("Bloom source"),
                layout: &self.pipeline.get_bind_group_layout(0),
                entries: &[
                    wgpu::BindGroupEntry {
                        binding: 0,
                        resource: wgpu::BindingResource::TextureView(&view),
                    },
                    wgpu::BindGroupEntry {
                        binding: 1,
                        resource: wgpu::BindingResource::Sampler(&self.sampler),
                    },
                    wgpu::BindGroupEntry {
                        binding: 2,
                        resource: buffer.as_entire_binding(),
                    },
                ],
            });
            *target = Some(Target {
                view,
                buffer,
                bindings,
                size,
            });
        }
        if let Some(target) = target {
            queue.write_buffer(
                &target.buffer,
                0,
                bytemuck::bytes_of(&[
                    settings.bloom,
                    settings.bloom_threshold,
                    settings.bloom_radius,
                    0.0,
                ]),
            );
        }
    }

    pub(super) fn input(&self, index: usize) -> Option<&wgpu::TextureView> {
        self.targets[index].as_ref().map(|target| &target.view)
    }

    pub(super) fn composite(
        &self,
        encoder: &mut wgpu::CommandEncoder,
        index: usize,
        output: &wgpu::TextureView,
    ) {
        let Some(target) = &self.targets[index] else {
            return;
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("Bloom composite"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: output,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &target.bindings, &[]);
        pass.draw(0..3, 0..1);
    }
}
