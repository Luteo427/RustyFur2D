use super::*;
use anyhow::ensure;
use glam::{Vec3, Vec4};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum SkinAttribute2D {
    Position,
    Normal,
    Tangent,
    Color,
    TexCoord(u8),
    BlendWeight,
}
#[derive(Clone, Debug, PartialEq)]
pub enum SkinChannel2D {
    Vectors3(Vec<Vec3>),
    Vectors4(Vec<Vec4>),
    Colors(Vec<[u8; 4]>),
    TexCoords(Vec<Vec2>),
    Weights(Vec<([u16; 4], [f32; 4])>),
}
impl SkinMesh2D {
    pub fn has_attribute(&self, attr: SkinAttribute2D) -> bool {
        use SkinAttribute2D::*;
        (match attr {
            Position | BlendWeight | TexCoord(0) => true,
            Normal => !self.normals.is_empty(),
            Tangent => !self.tangents.is_empty(),
            Color => !self.colors.is_empty(),
            TexCoord(i) => self.extra_uv.contains_key(&i),
        }) || (self.vertices.is_empty() && self.empty_channels.contains(&attr))
    }
    pub fn attribute(&self, attr: SkinAttribute2D) -> Option<SkinChannel2D> {
        use SkinAttribute2D::*;
        if !self.has_attribute(attr) {
            return None;
        }
        Some(match attr {
            Position => SkinChannel2D::Vectors3(
                self.vertices
                    .iter()
                    .enumerate()
                    .map(|(i, v)| {
                        v.position
                            .extend(self.depth.get(i).copied().unwrap_or_default())
                    })
                    .collect(),
            ),
            Normal => SkinChannel2D::Vectors3(self.normals.clone()),
            Tangent => SkinChannel2D::Vectors4(self.tangents.clone()),
            Color => SkinChannel2D::Colors(self.colors.clone()),
            TexCoord(0) => SkinChannel2D::TexCoords(self.vertices.iter().map(|v| v.uv).collect()),
            TexCoord(i) => SkinChannel2D::TexCoords(self.extra_uv.get(&i)?.clone()),
            BlendWeight => {
                SkinChannel2D::Weights(self.vertices.iter().map(|v| (v.bones, v.weights)).collect())
            }
        })
    }

    pub fn set_attribute(&mut self, attr: SkinAttribute2D, channel: SkinChannel2D) -> Result<()> {
        use SkinAttribute2D::*;
        use SkinChannel2D::*;
        let n = self.vertices.len();
        match (attr, channel) {
            (Position, Vectors3(data)) if data.len() == n && data.iter().all(|v| v.is_finite()) => {
                self.depth = data.iter().map(|p| p.z).collect();
                for (v, p) in self.vertices.iter_mut().zip(data) {
                    v.position = p.truncate();
                }
            }
            (Normal, Vectors3(data)) if data.len() == n && data.iter().all(|v| v.is_finite()) => {
                self.normals = data
            }
            (Tangent, Vectors4(data)) if data.len() == n && data.iter().all(|v| v.is_finite()) => {
                self.tangents = data
            }
            (Color, Colors(data)) if data.len() == n => self.colors = data,
            (TexCoord(i), TexCoords(data))
                if i <= 7 && data.len() == n && data.iter().all(|v| v.is_finite()) =>
            {
                if i == 0 {
                    for (v, uv) in self.vertices.iter_mut().zip(data) {
                        v.uv = uv;
                    }
                } else {
                    self.extra_uv.insert(i, data);
                }
            }
            (BlendWeight, Weights(data)) if data.len() == n => {
                ensure!(
                    data.iter()
                        .all(|(_, w)| w.iter().all(|v| v.is_finite() && *v >= 0.)
                            && w.iter().sum::<f32>() > 0.),
                    "Invalid sprite weights"
                );
                for (v, (indices, weights)) in self.vertices.iter_mut().zip(data) {
                    v.bones = indices;
                    v.weights = weights;
                }
            }
            _ => anyhow::bail!("Invalid sprite vertex channel, element type or length"),
        }
        if n == 0
            && matches!(attr, Normal | Tangent | Color)
            && !self.empty_channels.contains(&attr)
        {
            self.empty_channels.push(attr);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn streams_preserve_layout_at_zero_and_reject_mismatched_updates() -> Result<()> {
        use SkinAttribute2D::*;
        use SkinChannel2D::*;
        let mut mesh = SkinMesh2D::default();
        mesh.set_vertex_count(2)?;
        mesh.set_attribute(Position, Vectors3(vec![Vec3::Z, Vec3::ONE]))?;
        mesh.set_attribute(Color, Colors(vec![[15; 4]; 2]))?;
        mesh.set_attribute(TexCoord(7), TexCoords(vec![Vec2::Y; 2]))?;
        assert_eq!(
            mesh.attribute(Position),
            Some(Vectors3(vec![Vec3::Z, Vec3::ONE]))
        );
        assert!(mesh.set_attribute(TexCoord(7), Vectors3(vec![])).is_err());
        assert_eq!(
            mesh.attribute(TexCoord(7)),
            Some(TexCoords(vec![Vec2::Y; 2]))
        );
        mesh.set_vertex_count(0)?;
        assert!(mesh.has_attribute(Color));
        mesh.set_vertex_count(4)?;
        assert_eq!(mesh.colors, [[0; 4]; 4]);
        assert_eq!(
            mesh.attribute(TexCoord(7)),
            Some(TexCoords(vec![Vec2::ZERO; 4]))
        );
        Ok(())
    }
}
