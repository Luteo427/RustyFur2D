use super::*;

/// Position XY is expressed in normalized sprite space; Z and the direction deltas are sprite-local.
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct SpriteBlendDelta2D {
    pub index: u32,
    pub position: Vec3,
    pub normal: Vec3,
    pub tangent: Vec3,
}

impl SpriteBlendDelta2D {
    pub(super) fn validate(&self, count: usize) -> Result<()> {
        ensure!(
            (self.index as usize) < count
                && self.position.is_finite()
                && self.normal.is_finite()
                && self.tangent.is_finite(),
            "Invalid sprite blend vertex"
        );
        Ok(())
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct StoredBlendFrame2D {
    pub weight: f32,
    pub deltas: Vec<Vec2>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) entries: Option<Vec<SpriteBlendDelta2D>>,
    #[serde(skip)]
    pub(super) lookup: Vec<usize>,
}
impl StoredBlendFrame2D {
    pub fn vertex_count(&self) -> usize {
        self.entries.as_ref().map_or(self.deltas.len(), Vec::len)
    }

    pub fn vertices(&self) -> Vec<SpriteBlendDelta2D> {
        self.entries.clone().unwrap_or_else(|| {
            self.deltas
                .iter()
                .enumerate()
                .map(|(i, d)| SpriteBlendDelta2D {
                    index: i as u32,
                    position: d.extend(0.),
                    ..Default::default()
                })
                .collect()
        })
    }

    pub(super) fn sparse(
        weight: f32,
        count: usize,
        entries: Vec<SpriteBlendDelta2D>,
    ) -> Result<Self> {
        ensure!(
            weight.is_finite() && count <= usize::from(u16::MAX) + 1,
            "Invalid sprite blend frame"
        );
        let mut deltas = vec![Vec2::ZERO; count];
        for e in &entries {
            e.validate(count)?;
            deltas[e.index as usize] += e.position.truncate();
        }
        let mut lookup: Vec<_> = (0..entries.len()).collect();
        lookup.sort_by_key(|i| entries[*i].index);
        Ok(Self {
            lookup,
            weight,
            deltas,
            entries: Some(entries),
        })
    }
}
impl BlendShapes2D {
    pub fn append_sparse_frame(
        &mut self,
        shape: usize,
        weight: f32,
        vertex_count: usize,
        vertices: Vec<SpriteBlendDelta2D>,
    ) -> Result<usize> {
        ensure!(
            self.shapes.len().checked_sub(1) == Some(shape),
            "Frames can only be appended to the last shape"
        );
        let frame = StoredBlendFrame2D::sparse(weight, vertex_count, vertices)?;
        let frames = &mut self.shapes[shape].frames;
        ensure!(
            frames.last().is_none_or(|last| last.weight < weight),
            "Frame weights must increase"
        );
        let index = frames.len();
        frames.push(frame);
        Ok(index)
    }
    pub fn update_sparse_frame(
        &mut self,
        shape: usize,
        frame: usize,
        vertices: Vec<SpriteBlendDelta2D>,
    ) -> Result<()> {
        let f = self
            .shapes
            .get_mut(shape)
            .and_then(|s| s.frames.get_mut(frame))
            .context("Unknown blend frame")?;
        ensure!(
            f.vertex_count() == vertices.len(),
            "Blend frame vertex count changed"
        );
        *f = StoredBlendFrame2D::sparse(f.weight, f.deltas.len(), vertices)?;
        Ok(())
    }
    pub(crate) fn attribute_delta(
        &self,
        index: usize,
        attr: impl Fn(&SpriteBlendDelta2D) -> Vec3,
    ) -> Vec3 {
        self.sample(|f| {
            let Some(entries) = &f.entries else {
                return Vec3::ZERO;
            };
            let start = f
                .lookup
                .partition_point(|i| (entries[*i].index as usize) < index);
            f.lookup[start..]
                .iter()
                .map(|i| &entries[*i])
                .take_while(|v| v.index as usize == index)
                .map(&attr)
                .sum()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sparse_frames_keep_entry_order_signed_weights_and_direction_deltas() -> Result<()> {
        let mut shapes = BlendShapes2D::default();
        let shape = shapes.add("blink")?;
        let a = SpriteBlendDelta2D {
            index: 2,
            position: Vec3::new(1., 2., 3.),
            normal: Vec3::Z,
            tangent: Vec3::Y,
        };
        let b = SpriteBlendDelta2D { index: 0, ..a };
        for weight in [-10., 0., 50.] {
            shapes.append_sparse_frame(shape, weight, 3, vec![a, b])?;
        }
        assert!(shapes.append_sparse_frame(shape, 25., 3, vec![a]).is_err());
        assert!(shapes.update_sparse_frame(shape, 0, vec![a]).is_err());
        shapes.update_sparse_frame(shape, 0, vec![a, a])?;
        shapes.set_weight(shape, -10.)?;
        let encoded = ron::to_string(&shapes)?;
        let decoded: BlendShapes2D = ron::from_str(&encoded)?;
        decoded.validate()?;
        assert_eq!(decoded.frames(0).unwrap()[2].vertices(), vec![a, b]);
        assert_eq!(decoded.frames(0).unwrap()[0].vertex_count(), 2);
        assert_eq!(decoded.delta(2), Vec2::new(2., 4.));
        assert_eq!(decoded.attribute_delta(2, |v| v.normal), Vec3::Z * 2.);
        assert_eq!(decoded.attribute_delta(1, |v| v.tangent), Vec3::ZERO);
        Ok(())
    }
}
