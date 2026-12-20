use super::*;
use wgpu::util::DeviceExt;
mod packed;
pub use packed::SpriteBlendShapeBuffer2D;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BlendBufferLayout2D {
    #[default]
    PerShape,
    PerVertex,
}
/// GPU storage record. Delta uses normalized sprite coordinates.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct BlendVertex2D {
    pub shape: u32,
    pub frame: u32,
    pub vertex: u32,
    pub frame_weight: f32,
    pub delta: [f32; 2],
    pub delta_z: f32,
    pub entry: u32,
    pub normal: [f32; 3],
    pub tangent: [f32; 3],
}
pub struct BlendShapeBuffer2D {
    pub buffer: wgpu::Buffer,
    layout: BlendBufferLayout2D,
    names: Vec<String>,
}
impl BlendShapes2D {
    fn records(&self, layout: BlendBufferLayout2D) -> Vec<BlendVertex2D> {
        let mut records = Vec::new();
        for (s, shape) in self.shapes.iter().enumerate() {
            for (f, frame) in shape.frames.iter().enumerate() {
                records.extend(frame.vertices().into_iter().enumerate().map(|(entry, v)| {
                    BlendVertex2D {
                        shape: s as u32,
                        frame: f as u32,
                        vertex: v.index,
                        frame_weight: frame.weight,
                        entry: entry as u32,
                        delta: v.position.truncate().to_array(),
                        delta_z: v.position.z,
                        normal: v.normal.to_array(),
                        tangent: v.tangent.to_array(),
                    }
                }));
            }
        }
        if layout == BlendBufferLayout2D::PerVertex {
            records.sort_unstable_by_key(|r| (r.vertex, r.shape, r.frame));
        }
        records
    }
    pub fn graphics_buffer(
        &self,
        device: &wgpu::Device,
        layout: BlendBufferLayout2D,
    ) -> Option<BlendShapeBuffer2D> {
        let records = self.records(layout);
        if records.is_empty() {
            return None;
        }
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Sprite blend shape vertices"),
            contents: bytemuck::cast_slice(&records),
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
        });
        Some(BlendShapeBuffer2D {
            buffer,
            layout,
            names: self.shapes.iter().map(|s| s.name.clone()).collect(),
        })
    }
}
impl BlendShapeBuffer2D {
    pub fn from_sprite(
        device: &wgpu::Device,
        world: &hecs::World,
        entity: hecs::Entity,
        layout: BlendBufferLayout2D,
    ) -> Result<Option<Self>> {
        Ok(world
            .get::<&SkinnedSprite2D>(entity)?
            .base
            .blend_shapes
            .graphics_buffer(device, layout))
    }
    /// Synchronize GPU edits into the poses used by the CPU sprite deformer.
    pub fn apply(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        shapes: &mut BlendShapes2D,
    ) -> Result<()> {
        ensure!(
            shapes.shapes.iter().map(|s| &s.name).eq(&self.names),
            "Blend shape set changed"
        );
        let expected = shapes.records(self.layout);
        ensure!(
            std::mem::size_of_val(expected.as_slice()) as u64 == self.buffer.size(),
            "Blend shape layout changed"
        );
        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Sprite blend readback"),
            size: self.buffer.size(),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(&self.buffer, 0, &staging, 0, self.buffer.size());
        queue.submit([encoder.finish()]);
        let (send, recv) = std::sync::mpsc::channel();
        staging.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = send.send(r);
        });
        let _ = device.poll(wgpu::Maintain::Wait);
        recv.recv()??;
        let mapped = staging.slice(..).get_mapped_range();
        let received: &[BlendVertex2D] = bytemuck::cast_slice(&mapped);
        ensure!(
            received
                .iter()
                .zip(&expected)
                .all(|(a, b)| a.shape == b.shape
                    && a.frame == b.frame
                    && a.vertex == b.vertex
                    && a.entry == b.entry
                    && a.frame_weight == b.frame_weight
                    && a.delta_z.is_finite()
                    && Vec3::from(a.normal).is_finite()
                    && Vec3::from(a.tangent).is_finite()
                    && Vec2::from(a.delta).is_finite()),
            "Invalid blend shape buffer edit"
        );
        let mut frames: Vec<Vec<_>> = shapes
            .shapes
            .iter()
            .map(|s| {
                s.frames
                    .iter()
                    .map(|f| vec![SpriteBlendDelta2D::default(); f.vertex_count()])
                    .collect()
            })
            .collect();
        for r in received {
            frames[r.shape as usize][r.frame as usize][r.entry as usize] = SpriteBlendDelta2D {
                index: r.vertex,
                position: Vec2::from(r.delta).extend(r.delta_z),
                normal: r.normal.into(),
                tangent: r.tangent.into(),
            };
        }
        for (shape, edits) in shapes.shapes.iter_mut().zip(frames) {
            for (frame, entries) in shape.frames.iter_mut().zip(edits) {
                *frame = StoredBlendFrame2D::sparse(frame.weight, frame.deltas.len(), entries)?;
            }
        }
        drop(mapped);
        staging.unmap();
        Ok(())
    }
    pub fn apply_to_sprite(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        world: &mut hecs::World,
        entity: hecs::Entity,
    ) -> Result<()> {
        edit_blend_shapes(world, entity, |shapes| self.apply(device, queue, shapes))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires a GPU adapter"]
    fn both_storage_layouts_roundtrip_edits_into_sprite_deformation() -> Result<()> {
        let instance = wgpu::Instance::new(&Default::default());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
            .context("GPU adapter unavailable")?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Default::default(), None))?;
        let mut shapes = BlendShapes2D::default();
        assert!(shapes
            .graphics_buffer(&device, Default::default())
            .is_none());
        for name in ["blink", "smile"] {
            let id = shapes.add(name)?;
            shapes.add_frame(
                id,
                BlendFrame2D {
                    weight: 100.,
                    deltas: [Vec2::ZERO; GRID * GRID],
                },
            )?;
            shapes.set_weight(id, 100.)?;
        }
        for layout in [
            BlendBufferLayout2D::PerShape,
            BlendBufferLayout2D::PerVertex,
        ] {
            let gpu = shapes.graphics_buffer(&device, layout).unwrap();
            let mut rows = shapes.records(layout);
            let r = &mut rows[1];
            assert_eq!(
                (r.vertex, r.shape),
                if layout == BlendBufferLayout2D::PerShape {
                    (1, 0)
                } else {
                    (0, 1)
                }
            );
            r.delta = [1., 2.];
            let vertex = r.vertex as usize;
            queue.write_buffer(&gpu.buffer, 0, bytemuck::cast_slice(&rows));
            gpu.apply(&device, &queue, &mut shapes)?;
            assert_eq!(shapes.delta(vertex), Vec2::new(1., 2.));
        }
        Ok(())
    }
}
