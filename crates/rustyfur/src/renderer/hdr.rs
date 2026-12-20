use super::{bloom::Bloom, sprite_pipeline};
use crate::render_components::CameraRenderSettings2D;

pub(super) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// Created lazily for linear captures. The display surface may be only 8-bit.
pub(super) struct Target {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub pipeline: wgpu::RenderPipeline,
    pub bloom: Bloom,
}

pub(super) fn texture(device: &wgpu::Device, [width, height]: [u32; 2]) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("Linear viewport capture"),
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
    })
}

impl Target {
    pub fn new(device: &wgpu::Device, layout: &wgpu::PipelineLayout, size: [u32; 2]) -> Self {
        let shader = device.create_shader_module(wgpu::include_wgsl!("../shader.wgsl"));
        let texture = texture(device, size);
        Self {
            view: texture.create_view(&Default::default()),
            texture,
            pipeline: sprite_pipeline(device, layout, FORMAT, &shader),
            bloom: Bloom::new(device, FORMAT),
        }
    }

    pub fn prepare(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        size: [u32; 2],
        settings: CameraRenderSettings2D,
    ) {
        if [self.texture.width(), self.texture.height()] != size {
            self.texture = texture(device, size);
            self.view = self.texture.create_view(&Default::default());
        }
        self.bloom.prepare(device, FORMAT, queue, 0, size, settings);
    }
}
