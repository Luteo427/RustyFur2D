use super::*;

/// Storage buffer using the sprite blend-shape ABI. Each resource is an
/// independent GPU snapshot; dropping it releases the caller's handle.
pub struct SpriteBlendShapeBuffer2D {
    pub buffer: wgpu::Buffer,
    pub layout: BlendBufferLayout2D,
    pub count: u32,
    pub stride: u32,
}

impl BlendShapes2D {
    /// Default layout is PerShape.
    pub fn get_blend_shape_buffer(
        &self,
        device: &wgpu::Device,
    ) -> Result<SpriteBlendShapeBuffer2D> {
        self.get_blend_shape_buffer_with_layout(device, BlendBufferLayout2D::PerShape)
    }

    pub fn get_blend_shape_buffer_with_layout(
        &self,
        device: &wgpu::Device,
        layout: BlendBufferLayout2D,
    ) -> Result<SpriteBlendShapeBuffer2D> {
        let words = self.packed_blend_words(layout)?;
        let stride = match layout {
            BlendBufferLayout2D::PerShape => 40,
            BlendBufferLayout2D::PerVertex => 4,
        };
        let count = u32::try_from(words.len() / (stride as usize / 4))?;
        ensure!(
            words.len() as u64 * 4 <= device.limits().max_buffer_size,
            "Blend shape buffer exceeds the device limit"
        );
        let buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Packed sprite blend shape data"),
            contents: bytemuck::cast_slice(&words),
            usage: wgpu::BufferUsages::STORAGE
                | wgpu::BufferUsages::COPY_SRC
                | wgpu::BufferUsages::COPY_DST,
        });
        Ok(SpriteBlendShapeBuffer2D {
            buffer,
            layout,
            count,
            stride,
        })
    }

    fn packed_blend_words(&self, layout: BlendBufferLayout2D) -> Result<Vec<u32>> {
        let frames = || self.shapes.iter().flat_map(|shape| shape.frames.iter());
        let vertices = frames()
            .next()
            .context("No sprite blend shape frames")?
            .deltas
            .len();
        let mut entries = 0usize;
        for frame in frames() {
            ensure!(
                frame.deltas.len() == vertices,
                "Blend frames describe different meshes"
            );
            entries = entries
                .checked_add(frame.vertex_count())
                .context("Too many blend shape entries")?;
        }
        ensure!(entries > 0, "Empty sprite blend shape buffer");
        let per_vertex = layout == BlendBufferLayout2D::PerVertex;
        let header = if per_vertex { vertices + 1 } else { 0 };
        let len = entries
            .checked_mul(10)
            .and_then(|n| n.checked_add(header))
            .context("Blend shape buffer overflow")?;
        ensure!(
            len <= u32::MAX as usize,
            "Blend shape offsets exceed 32 bits"
        );
        let mut words = vec![0u32; len];
        // Offsets are absolute 32-bit word positions, including a final sentinel.
        if per_vertex {
            words[0] = header as u32;
            for frame in frames() {
                if let Some(sparse) = &frame.entries {
                    for entry in sparse {
                        ensure!((entry.index as usize) < vertices, "Invalid blend vertex");
                        words[entry.index as usize + 1] += 10;
                    }
                } else {
                    for count in &mut words[1..header] {
                        *count += 10;
                    }
                }
            }
            for i in 1..header {
                words[i] += words[i - 1];
            }
        }
        let mut offsets = words[..header].to_vec();
        let mut cursor = 0;
        for (frame_id, frame) in frames().enumerate() {
            for vertex in frame.vertices() {
                let (start, index) = if per_vertex {
                    let slot = &mut offsets[vertex.index as usize];
                    let start = *slot as usize;
                    *slot += 10;
                    (start, frame_id as u32)
                } else {
                    let start = cursor;
                    cursor += 10;
                    (start, vertex.index)
                };
                let record = &mut words[start..start + 10];
                record[0] = index;
                for (out, value) in record[1..].chunks_exact_mut(3).zip([
                    vertex.position,
                    vertex.normal,
                    vertex.tangent,
                ]) {
                    out.copy_from_slice(&value.to_array().map(f32::to_bits));
                }
            }
        }
        Ok(words)
    }
}

impl SpriteBlendShapeBuffer2D {
    pub fn from_sprite(
        device: &wgpu::Device,
        world: &hecs::World,
        entity: hecs::Entity,
        layout: BlendBufferLayout2D,
    ) -> Result<Self> {
        world
            .get::<&SkinnedSprite2D>(entity)?
            .base
            .blend_shapes
            .get_blend_shape_buffer_with_layout(device, layout)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(device: &wgpu::Device, queue: &wgpu::Queue, src: &wgpu::Buffer) -> Result<Vec<u32>> {
        let staging = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: src.size(),
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.copy_buffer_to_buffer(src, 0, &staging, 0, src.size());
        queue.submit([encoder.finish()]);
        let (tx, rx) = std::sync::mpsc::channel();
        staging.slice(..).map_async(wgpu::MapMode::Read, move |r| {
            let _ = tx.send(r);
        });
        let _ = device.poll(wgpu::Maintain::Wait);
        rx.recv()??;
        let words = bytemuck::cast_slice(&staging.slice(..).get_mapped_range()).to_vec();
        staging.unmap();
        Ok(words)
    }

    #[test]
    #[ignore = "requires a GPU adapter"]
    fn packed_buffers_match_native_gpu_readback() -> Result<()> {
        let instance = wgpu::Instance::new(&Default::default());
        let adapter = pollster::block_on(instance.request_adapter(&Default::default()))
            .context("GPU adapter unavailable")?;
        let (device, queue) =
            pollster::block_on(adapter.request_device(&Default::default(), None))?;
        let mut rows = include_str!("unity_blend_buffers.txt").lines();
        for (vertices, offset, groups) in [
            (4, 0, [vec![3, 1, 2, 1], vec![2, 0], vec![1, 2, 0]]),
            (5, -25, [vec![4, 3, 0], vec![0, 1], vec![4, 0]]),
        ] {
            let mut shapes = BlendShapes2D::default();
            assert!(shapes.get_blend_shape_buffer(&device).is_err());
            let mut shape = shapes.add("a")?;
            for (i, indices) in groups.into_iter().enumerate() {
                if i == 2 {
                    shape = shapes.add("b")?;
                }
                let entries = indices
                    .into_iter()
                    .enumerate()
                    .map(|(j, index)| {
                        let h = offset + [0, 20, 50][i] + 10 * j as i32;
                        let vector = |k: i32| {
                            Vec3::new((h + k) as f32, (h + k + 1) as f32, (h + k + 2) as f32)
                        };
                        SpriteBlendDelta2D {
                            index,
                            position: vector(1),
                            normal: vector(4),
                            tangent: vector(7),
                        }
                    })
                    .collect();
                shapes.append_sparse_frame(
                    shape,
                    if i == 0 { 50. } else { 100. },
                    vertices,
                    entries,
                )?;
                for mode in 0..3 {
                    let row = rows
                        .next()
                        .unwrap()
                        .split_whitespace()
                        .map(|v| v.parse::<u32>().unwrap())
                        .collect::<Vec<_>>();
                    let gpu = match mode {
                        0 => shapes.get_blend_shape_buffer(&device)?,
                        1 => shapes.get_blend_shape_buffer_with_layout(
                            &device,
                            BlendBufferLayout2D::PerShape,
                        )?,
                        _ => shapes.get_blend_shape_buffer_with_layout(
                            &device,
                            BlendBufferLayout2D::PerVertex,
                        )?,
                    };
                    assert_eq!(&row[..4], &[i as u32 + 1, mode, gpu.count, gpu.stride]);
                    assert_eq!(read(&device, &queue, &gpu.buffer)?, &row[4..]);
                }
            }
        }
        assert!(rows.next().is_none());
        Ok(())
    }
}
