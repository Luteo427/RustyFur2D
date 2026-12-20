use super::{SkinnedSprite2D, GRID};
use anyhow::{ensure, Context, Result};
use glam::{Vec2, Vec3};
mod sparse;
use serde::{Deserialize, Serialize};
pub use sparse::{SpriteBlendDelta2D, StoredBlendFrame2D};
pub mod gpu;

/// Deltas use normalized sprite coordinates, with Y increasing towards the texture bottom.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BlendFrame2D<T = [Vec2; GRID * GRID]> {
    pub weight: f32,
    pub deltas: T,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Shape {
    name: String,
    weight: f32,
    #[serde(deserialize_with = "read_frames")]
    frames: Vec<StoredBlendFrame2D>,
}
fn read_frames<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> std::result::Result<Vec<StoredBlendFrame2D>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Deltas {
        Mesh(Vec<Vec2>),
        Grid([Vec2; GRID * GRID]),
    }
    #[derive(Deserialize)]
    struct Frame {
        weight: f32,
        deltas: Deltas,
        #[serde(default)]
        entries: Option<Vec<SpriteBlendDelta2D>>,
    }
    Vec::<Frame>::deserialize(input)?
        .into_iter()
        .map(|f| {
            let deltas = match f.deltas {
                Deltas::Mesh(v) => v,
                Deltas::Grid(v) => v.to_vec(),
            };
            if let Some(entries) = f.entries {
                StoredBlendFrame2D::sparse(f.weight, deltas.len(), entries)
                    .map_err(serde::de::Error::custom)
            } else {
                Ok(StoredBlendFrame2D {
                    weight: f.weight,
                    deltas,
                    entries: None,
                    lookup: vec![],
                })
            }
        })
        .collect()
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct BlendShapes2D {
    shapes: Vec<Shape>,
}

impl BlendShapes2D {
    pub fn len(&self) -> usize {
        self.shapes.len()
    }
    pub fn is_empty(&self) -> bool {
        self.shapes.is_empty()
    }
    pub fn clear(&mut self) {
        self.shapes.clear();
    }
    pub fn index(&self, name: &str) -> Option<usize> {
        self.shapes.iter().position(|s| s.name == name)
    }
    pub fn name(&self, i: usize) -> Option<&str> {
        self.shapes.get(i).map(|s| s.name.as_str())
    }
    pub fn add(&mut self, name: impl Into<String>) -> Result<usize> {
        let name = name.into();
        ensure!(
            !name.is_empty() && self.index(&name).is_none(),
            "Blend shape name must be unique"
        );
        self.shapes.push(Shape {
            name,
            weight: 0.,
            frames: vec![],
        });
        Ok(self.shapes.len() - 1)
    }
    pub fn frames(&self, i: usize) -> Option<&[StoredBlendFrame2D]> {
        self.shapes.get(i).map(|s| s.frames.as_slice())
    }
    pub fn set_weight(&mut self, i: usize, weight: f32) -> Result<()> {
        ensure!(weight.is_finite(), "Invalid blend weight");
        self.shapes
            .get_mut(i)
            .context("Unknown blend shape")?
            .weight = weight;
        Ok(())
    }
    pub fn add_frame<T: Into<Vec<Vec2>>>(
        &mut self,
        i: usize,
        frame: BlendFrame2D<T>,
    ) -> Result<usize> {
        let frame = StoredBlendFrame2D {
            entries: None,
            lookup: vec![],
            weight: frame.weight,
            deltas: frame.deltas.into(),
        };
        let shape = self.shapes.get_mut(i).context("Unknown blend shape")?;
        Self::validate_frame(&frame)?;
        let at = shape.frames.partition_point(|f| f.weight < frame.weight);
        ensure!(
            shape
                .frames
                .get(at)
                .is_none_or(|f| f.weight != frame.weight),
            "Duplicate frame weight"
        );
        shape.frames.insert(at, frame);
        Ok(at)
    }
    pub fn update_frame<T: Into<Vec<Vec2>>>(
        &mut self,
        i: usize,
        frame_index: usize,
        frame: BlendFrame2D<T>,
    ) -> Result<()> {
        let frame = StoredBlendFrame2D {
            entries: None,
            lookup: vec![],
            weight: frame.weight,
            deltas: frame.deltas.into(),
        };
        Self::validate_frame(&frame)?;
        let shape = self.shapes.get_mut(i).context("Unknown blend shape")?;
        ensure!(
            frame_index < shape.frames.len()
                && shape
                    .frames
                    .iter()
                    .enumerate()
                    .all(|(j, f)| j == frame_index || f.weight != frame.weight),
            "Invalid blend frame index or weight"
        );
        shape.frames[frame_index] = frame;
        shape.frames.sort_by(|a, b| a.weight.total_cmp(&b.weight));
        Ok(())
    }
    fn validate_frame(f: &StoredBlendFrame2D) -> Result<()> {
        ensure!(
            f.weight.is_finite() && f.deltas.iter().all(|v| v.is_finite()),
            "Invalid blend frame"
        );
        if let Some(entries) = &f.entries {
            for e in entries {
                e.validate(f.deltas.len())?;
            }
        }
        Ok(())
    }
    pub(super) fn validate_vertex_count(&self, count: usize) -> Result<()> {
        ensure!(
            self.shapes
                .iter()
                .flat_map(|s| &s.frames)
                .all(|f| f.deltas.len() == count),
            "Blend frame does not match the sprite vertex count"
        );
        Ok(())
    }
    pub(super) fn validate(&self) -> Result<()> {
        let mut names = std::collections::HashSet::new();
        for s in &self.shapes {
            ensure!(
                !s.name.is_empty() && names.insert(&s.name) && s.weight.is_finite(),
                "Invalid blend shape"
            );
            let mut last = f32::NEG_INFINITY;
            for f in &s.frames {
                Self::validate_frame(f)?;
                ensure!(f.weight > last, "Unordered blend frames");
                last = f.weight;
            }
        }
        Ok(())
    }
    pub(super) fn delta(&self, vertex: usize) -> Vec2 {
        self.sample(|frame| frame.deltas[vertex].extend(0.))
            .truncate()
    }

    fn sample(&self, value: impl Fn(&StoredBlendFrame2D) -> Vec3) -> Vec3 {
        self.shapes
            .iter()
            .map(|shape| {
                let at = shape.frames.partition_point(|f| f.weight < shape.weight);
                let mut lower = at
                    .checked_sub(1)
                    .map(|i| (shape.frames[i].weight, value(&shape.frames[i])));
                let mut upper = shape.frames.get(at).map(|f| (f.weight, value(f)));
                if let Some((w, v)) = upper {
                    if w == shape.weight {
                        return v;
                    }
                }
                // The undeformed pose supplies a zero-weight sample unless explicitly authored.
                if shape.weight >= 0. && lower.is_none_or(|(w, _)| w < 0.) {
                    lower = Some((0., Vec3::ZERO));
                }
                if shape.weight <= 0. && upper.is_none_or(|(w, _)| w > 0.) {
                    upper = Some((0., Vec3::ZERO));
                }
                match (lower, upper) {
                    (Some((a, x)), Some((b, y))) if b > a => {
                        x.lerp(y, (shape.weight - a) / (b - a))
                    }
                    (Some((_, v)), _) | (_, Some((_, v))) => v,
                    _ => Vec3::ZERO,
                }
            })
            .sum()
    }
}

/// Edits all poses together, so animation transitions and IK retain the sprite's blend shapes.
pub fn edit_blend_shapes<T>(
    world: &mut hecs::World,
    entity: hecs::Entity,
    edit: impl FnOnce(&mut BlendShapes2D) -> Result<T>,
) -> Result<T> {
    let mut skin = world.get::<&mut SkinnedSprite2D>(entity)?;
    let mut shapes = skin.base.blend_shapes.clone();
    let result = edit(&mut shapes)?;
    shapes.validate()?;
    shapes.validate_vertex_count(skin.base.vertex_count())?;
    skin.pose.blend_shapes.clone_from(&shapes);
    if let Some(animated) = &mut skin.animated {
        animated.blend_shapes.clone_from(&shapes);
    }
    skin.base.blend_shapes = shapes;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weighted_shapes_deform_vertices_before_skinning() -> Result<()> {
        let mut rig = super::super::Rig::default();
        let id = rig.blend_shapes.add("Blink")?;
        rig.blend_shapes.add_frame(
            id,
            BlendFrame2D {
                weight: 100.,
                deltas: [Vec2::Y; GRID * GRID],
            },
        )?;
        rig.blend_shapes.set_weight(id, 25.)?;
        assert_eq!(rig.vertex(0, &rig.transforms()), Vec2::Y * 0.25);
        assert!(rig
            .blend_shapes
            .add_frame(
                id,
                BlendFrame2D {
                    weight: 100.,
                    deltas: [Vec2::ZERO; GRID * GRID]
                }
            )
            .is_err());
        Ok(())
    }
}
