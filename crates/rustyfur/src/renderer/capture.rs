use super::GpuPassTimes;
use crate::assets::editable_texture::{EditablePixelFormat, EditableTexture2D};
use anyhow::{ensure, Context, Result};
use std::{path::PathBuf, sync::mpsc};

type ReadResult = mpsc::Receiver<Result<(), wgpu::BufferAsyncError>>;

fn map(buffer: &wgpu::Buffer) -> ReadResult {
    let (result, receiver) = mpsc::channel();
    buffer
        .slice(..)
        .map_async(wgpu::MapMode::Read, move |status| {
            let _ = result.send(status);
        });
    receiver
}

pub(super) struct Timing {
    query: wgpu::QuerySet,
    resolve: wgpu::Buffer,
    readback: wgpu::Buffer,
    read: Option<(ReadResult, bool)>,
    period: f32,
    latest: Option<GpuPassTimes>,
}

impl Timing {
    pub(super) fn new(device: &wgpu::Device, period: f32) -> Self {
        let query = device.create_query_set(&wgpu::QuerySetDescriptor {
            label: Some("GPU pass timestamps"),
            ty: wgpu::QueryType::Timestamp,
            count: 6,
        });
        let buffer = |usage| {
            device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("GPU timestamp buffer"),
                size: 6 * 8,
                usage,
                mapped_at_creation: false,
            })
        };
        Self {
            query,
            resolve: buffer(wgpu::BufferUsages::QUERY_RESOLVE | wgpu::BufferUsages::COPY_SRC),
            readback: buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST),
            read: None,
            period,
            latest: None,
        }
    }

    pub(super) fn pending(&self) -> bool {
        self.read.is_some()
    }
    pub(super) fn latest(&self) -> Option<GpuPassTimes> {
        self.latest
    }

    pub(super) fn pass(&self, offset: u32) -> wgpu::RenderPassTimestampWrites<'_> {
        wgpu::RenderPassTimestampWrites {
            query_set: &self.query,
            beginning_of_pass_write_index: Some(offset),
            end_of_pass_write_index: Some(offset + 1),
        }
    }

    pub(super) fn resolve(&self, encoder: &mut wgpu::CommandEncoder, preview: bool) {
        let count = if preview { 6 } else { 4 };
        encoder.resolve_query_set(&self.query, 0..count, &self.resolve, 0);
        encoder.copy_buffer_to_buffer(&self.resolve, 0, &self.readback, 0, u64::from(count) * 8);
    }

    pub(super) fn read(&mut self, preview: bool) {
        self.read = Some((map(&self.readback), preview));
    }

    pub(super) fn poll(&mut self) {
        let Some((receiver, preview)) = &self.read else {
            return;
        };
        match receiver.try_recv() {
            Ok(Ok(())) => {
                let bytes = self.readback.slice(..).get_mapped_range();
                let samples: Vec<_> = bytes
                    .as_chunks::<8>()
                    .0
                    .iter()
                    .map(|value| u64::from_le_bytes(*value))
                    .collect();
                let milliseconds = |index: usize| {
                    samples[index + 1].saturating_sub(samples[index]) as f32 * self.period
                        / 1_000_000.0
                };
                self.latest = Some(if *preview {
                    GpuPassTimes {
                        game_ms: Some(milliseconds(0)),
                        scene_ms: milliseconds(2),
                        ui_ms: milliseconds(4),
                    }
                } else {
                    GpuPassTimes {
                        game_ms: None,
                        scene_ms: milliseconds(0),
                        ui_ms: milliseconds(2),
                    }
                });
                drop(bytes);
                self.readback.unmap();
                self.read = None;
            }
            Ok(Err(_)) | Err(mpsc::TryRecvError::Disconnected) => {
                self.read = None;
            }
            Err(mpsc::TryRecvError::Empty) => {}
        }
    }
}

pub(super) enum CaptureDestination {
    File(PathBuf),
    Pixels(mpsc::Sender<crate::assets::TextureAsset>),
    Linear(mpsc::Sender<EditableTexture2D>),
}
pub(super) struct ImageReadback {
    readback: wgpu::Buffer,
    read: Option<ReadResult>,
    size: [u32; 2],
    stride: usize,
    bgra: bool,
    destination: CaptureDestination,
}

impl ImageReadback {
    pub(super) fn start(
        device: &wgpu::Device,
        encoder: &mut wgpu::CommandEncoder,
        texture: &wgpu::Texture,
        destination: CaptureDestination,
    ) -> Result<Self> {
        let format = texture.format();
        let rgba = matches!(
            format,
            wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb
        );
        let bgra = matches!(
            format,
            wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb
        );
        let pixel_size = match destination {
            CaptureDestination::Linear(_) if format == wgpu::TextureFormat::Rgba16Float => 8,
            CaptureDestination::Pixels(_) | CaptureDestination::File(_) if rgba || bgra => 4,
            _ => anyhow::bail!("Unsupported capture format {format:?}"),
        };
        let [width, height] = [texture.width(), texture.height()];
        let stride = (width * pixel_size).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let bytes = u64::from(stride) * u64::from(height);
        ensure!(
            bytes <= device.limits().max_buffer_size,
            "Capture is too big for this GPU"
        );
        let readback = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Frame capture pixels"),
            size: bytes,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(stride),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
        );
        Ok(Self {
            readback,
            read: None,
            size: [width, height],
            stride: stride as usize,
            bgra,
            destination,
        })
    }

    pub(super) fn read(&mut self) {
        if self.read.is_none() {
            self.read = Some(map(&self.readback));
        }
    }

    pub(super) fn complete(&mut self) -> bool {
        match self
            .read
            .as_ref()
            .expect("Capture was submitted")
            .try_recv()
        {
            Ok(Ok(())) => {
                let bytes = self.readback.slice(..).get_mapped_range();
                if let CaptureDestination::Linear(output) = &self.destination {
                    let [width, height] = self.size;
                    let frame =
                        EditableTexture2D::new(width, height, EditablePixelFormat::RgbaHalf, false)
                            .and_then(|mut frame| {
                                let row_bytes = width as usize * 8;
                                let dst =
                                    frame.pixel_data_mut::<u8>(0)?.chunks_exact_mut(row_bytes);
                                for (row, mapped) in dst.zip(bytes.chunks_exact(self.stride).rev())
                                {
                                    row.copy_from_slice(&mapped[..row_bytes]);
                                }
                                Ok(frame)
                            });
                    drop(bytes);
                    self.readback.unmap();
                    match frame {
                        Ok(frame) => {
                            let _ = output.send(frame);
                        }
                        Err(error) => log::error!("HDR frame capture: {error:#}"),
                    }
                    return true;
                }
                let mut pixels =
                    Vec::with_capacity(self.size[0] as usize * self.size[1] as usize * 4);
                for row in bytes.chunks_exact(self.stride) {
                    pixels.extend_from_slice(&row[..self.size[0] as usize * 4]);
                }
                drop(bytes);
                self.readback.unmap();
                let [width, height] = self.size;
                if self.bgra {
                    for pixel in pixels.as_chunks_mut::<4>().0 {
                        pixel.swap(0, 2);
                    }
                }
                let path = match &self.destination {
                    CaptureDestination::Pixels(output) => {
                        let _ = output.send(crate::assets::TextureAsset {
                            width,
                            height,
                            rgba: pixels,
                        });
                        return true;
                    }
                    CaptureDestination::File(path) => path.clone(),
                    CaptureDestination::Linear(_) => unreachable!(),
                };
                std::thread::spawn(move || {
                    let save = || -> Result<()> {
                        use image::ImageEncoder;
                        let parent = path.parent().context("Missing capture directory")?;
                        std::fs::create_dir_all(parent)?;
                        let mut file = tempfile::NamedTempFile::new_in(parent)?;
                        image::codecs::png::PngEncoder::new(file.as_file_mut()).write_image(
                            &pixels,
                            width,
                            height,
                            image::ExtendedColorType::Rgba8,
                        )?;
                        file.persist_noclobber(&path)?;
                        Ok(())
                    };
                    match save() {
                        Ok(()) => log::info!("Saved GPU frame to {}", path.display()),
                        Err(error) => log::error!("Saving GPU frame: {error:#}"),
                    }
                });
                true
            }
            Ok(Err(error)) => {
                log::warn!("Frame capture readback: {error}");
                true
            }
            Err(mpsc::TryRecvError::Disconnected) => true,
            Err(mpsc::TryRecvError::Empty) => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::ViewportTarget;
    use super::*;

    #[test]
    #[ignore = "requires a GPU adapter"]
    fn linear_capture_preserves_hdr_rows_crop_and_mip_policy() -> Result<()> {
        use glam::{IVec2, Vec4};
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
            .context("GPU adapter unavailable")?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Default::default(), None))?;
        let target = super::super::hdr::texture(&device, [3, 2]);
        let view = target.create_view(&Default::default());
        let mut encoder = device.create_command_encoder(&Default::default());
        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("HDR capture test"),
            source: wgpu::ShaderSource::Wgsl(
                r#"
                @vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
                    let p = array<vec2f,3>(vec2f(-1,-1),vec2f(3,-1),vec2f(-1,3));
                    return vec4f(p[i],0,1);
                }
                @fragment fn fs(@builtin(position) p: vec4f) -> @location(0) vec4f {
                    return vec4f(2*p.x,-p.y,32.125,0.25);
                }
            "#
                .into(),
            ),
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: None,
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs"),
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs"),
                compilation_options: Default::default(),
                targets: &[Some(target.format().into())],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: Default::default(),
                })],
                ..Default::default()
            });
            pass.set_pipeline(&pipeline);
            pass.draw(0..3, 0..1);
        }
        let (tx, rx) = mpsc::channel();
        let mut capture = ImageReadback::start(
            &device,
            &mut encoder,
            &target,
            CaptureDestination::Linear(tx),
        )?;
        queue.submit([encoder.finish()]);
        capture.read();
        let _ = device.poll(wgpu::Maintain::Wait);
        assert!(capture.complete());
        let frame = rx.try_recv()?;
        let mut dst = EditableTexture2D::new(4, 2, EditablePixelFormat::RgbaFloat, true)?;
        dst.read_pixels_from_texture(&frame, [1, 0], [2, 2], [1, 0], false)?;
        assert_eq!(dst.get_pixel(0, IVec2::ZERO)?, Vec4::ZERO);
        assert_eq!(
            dst.get_pixel(0, IVec2::X)?,
            Vec4::new(3., -1.5, 32.125, 0.25)
        );
        assert_eq!(
            dst.get_pixel(0, IVec2::new(2, 1))?,
            Vec4::new(5., -0.5, 32.125, 0.25)
        );
        assert_eq!(dst.get_pixel(1, IVec2::ZERO)?, Vec4::ZERO);
        dst.read_pixels_from_texture(&frame, [1, 0], [2, 2], [1, 0], true)?;
        assert_eq!(
            dst.get_pixel(1, IVec2::ZERO)?,
            Vec4::new(1.5, -0.5, 16.0625, 0.125)
        );
        let before = dst.all_pixels(0)?;
        assert!(dst
            .read_pixels_from_texture(&frame, [2, 0], [2, 2], [1, 0], true)
            .is_err());
        assert_eq!(dst.all_pixels(0)?, before);
        Ok(())
    }

    #[test]
    #[ignore = "requires a GPU adapter with timestamp queries"]
    fn capture_saves_gpu_pixels_and_reads_pass_timestamps() -> Result<()> {
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::default());
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .context("GPU adapter unavailable")?;
        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor {
                required_features: wgpu::Features::TIMESTAMP_QUERY,
                ..Default::default()
            },
            None,
        ))?;
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let extent = wgpu::Extent3d {
            width: 16,
            height: 8,
            depth_or_array_layers: 1,
        };
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let target = ViewportTarget {
            view: view.clone(),
            sample_view: view.clone(),
            depth: view,
            texture,
            size: [extent.width, extent.height],
            id: egui::TextureId::User(0),
        };
        let mut timing = Timing::new(&device, queue.get_timestamp_period());
        let mut encoder = device.create_command_encoder(&Default::default());
        for offset in [0, 2] {
            let _pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &target.view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::RED),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                timestamp_writes: Some(timing.pass(offset)),
                ..Default::default()
            });
        }
        timing.resolve(&mut encoder, false);
        let folder = tempfile::tempdir()?;
        let path = folder.path().join("frame.png");
        let mut image = ImageReadback::start(
            &device,
            &mut encoder,
            &target.texture,
            CaptureDestination::File(path.clone()),
        )?;
        let (send, recv) = mpsc::channel();
        let mut memory = ImageReadback::start(
            &device,
            &mut encoder,
            &target.texture,
            CaptureDestination::Pixels(send),
        )?;
        queue.submit([encoder.finish()]);
        memory.read();
        timing.read(false);
        image.read();
        let _ = device.poll(wgpu::Maintain::Wait);
        timing.poll();
        assert!(timing
            .latest()
            .is_some_and(|time| time.scene_ms.is_finite() && time.ui_ms.is_finite()));
        assert!(image.complete());
        assert!(memory.complete());
        assert_eq!(recv.try_recv()?.get_pixel(0, 0), Some([255, 0, 0, 255]));
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while !path.is_file() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let pixels = image::open(path)?.to_rgba8();
        assert_eq!(pixels.get_pixel(0, 0).0, [255, 0, 0, 255]);
        Ok(())
    }
}
