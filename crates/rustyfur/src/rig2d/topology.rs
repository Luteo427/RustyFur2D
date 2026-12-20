use super::*;
use anyhow::ensure;
use glam::{Vec3, Vec4};

/// Mesh and UV coordinates have their origin at the top left of the untrimmed sprite.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SkinVertex2D {
    pub position: Vec2,
    pub uv: Vec2,
    pub bones: [u16; 4],
    pub weights: [f32; 4],
}

impl SkinVertex2D {
    pub(super) fn blend(&self, mut transform: impl FnMut(usize) -> Vec2) -> Vec2 {
        let total: f32 = self.weights.iter().sum();
        self.weights
            .iter()
            .zip(self.bones)
            .filter(|(weight, _)| **weight > 0.)
            .map(|(weight, bone)| transform(usize::from(bone)) * (*weight / total))
            .sum()
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct SkinMesh2D {
    pub vertices: Vec<SkinVertex2D>,
    pub indices: Vec<u16>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tangents: Vec<Vec4>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub normals: Vec<Vec3>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub colors: Vec<[u8; 4]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub depth: Vec<f32>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub extra_uv: std::collections::BTreeMap<u8, Vec<Vec2>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub empty_channels: Vec<SkinAttribute2D>,
}

impl SkinMesh2D {
    /// Reallocates the active vertex channels, retaining the triangle index buffer.
    /// Use set_skin_mesh after rebuilding any indices invalidated by a shrink.
    pub fn set_vertex_count(&mut self, count: usize) -> Result<()> {
        ensure!(
            count <= usize::from(u16::MAX) + 1,
            "Invalid skin vertex count"
        );
        let optional = [
            SkinAttribute2D::Normal,
            SkinAttribute2D::Tangent,
            SkinAttribute2D::Color,
        ]
        .into_iter()
        .filter(|a| self.has_attribute(*a))
        .collect::<Vec<_>>();
        self.empty_channels = if count == 0 { optional.clone() } else { vec![] };
        for uv in self.extra_uv.values_mut() {
            *uv = vec![Vec2::ZERO; count];
        }
        self.depth.clear();
        if optional.contains(&SkinAttribute2D::Color) {
            self.colors = vec![[0; 4]; count];
        }
        self.vertices = vec![
            SkinVertex2D {
                position: Vec2::ZERO,
                uv: Vec2::ZERO,
                bones: [0; 4],
                weights: [1., 0., 0., 0.],
            };
            count
        ];
        if optional.contains(&SkinAttribute2D::Normal) {
            self.normals = vec![Vec3::ZERO; count];
        }
        if optional.contains(&SkinAttribute2D::Tangent) {
            self.tangents = vec![Vec4::ZERO; count];
        }
        Ok(())
    }

    pub fn validate(&self, bones: usize) -> Result<()> {
        ensure!(
            self.vertices.len() <= usize::from(u16::MAX) + 1,
            "Invalid skin vertex count"
        );
        ensure!(
            self.indices.len() % 3 == 0
                && self
                    .indices
                    .iter()
                    .all(|i| usize::from(*i) < self.vertices.len()),
            "Invalid skin triangles"
        );
        ensure!(
            self.tangents.is_empty()
                || self.tangents.len() == self.vertices.len()
                    && self.tangents.iter().all(|t| t.is_finite()),
            "Invalid skin tangents"
        );
        ensure!(
            self.normals.is_empty()
                || self.normals.len() == self.vertices.len()
                    && self.normals.iter().all(|n| n.is_finite()),
            "Invalid skin normals"
        );
        let count = self.vertices.len();
        ensure!(
            (self.depth.is_empty()
                || self.depth.len() == count && self.depth.iter().all(|d| d.is_finite()))
                && (self.colors.is_empty() || self.colors.len() == count),
            "Invalid sprite depth or color stream"
        );
        ensure!(
            self.extra_uv.iter().all(|(k, uv)| (1..=7).contains(k)
                && uv.len() == count
                && uv.iter().all(|v| v.is_finite())),
            "Invalid extra sprite UV stream"
        );
        for v in &self.vertices {
            let sum: f32 = v.weights.iter().sum();
            ensure!(
                v.position.is_finite()
                    && v.uv.is_finite()
                    && sum.is_finite()
                    && sum > 0.
                    && v.weights
                        .iter()
                        .zip(v.bones)
                        .all(|(w, b)| *w >= 0. && (*w == 0. || usize::from(b) < bones)),
                "Invalid skin vertex"
            );
        }
        Ok(())
    }
}

impl Rig {
    pub(crate) fn vertex_count(&self) -> usize {
        self.mesh.as_ref().map_or(GRID * GRID, |m| m.vertices.len())
    }
    pub(crate) fn vertex_uv(&self, i: usize) -> Vec2 {
        self.mesh
            .as_ref()
            .map_or_else(|| uv(i), |m| m.vertices[i].uv)
    }
    pub(crate) fn for_each_triangle(&self, mut visit: impl FnMut([usize; 3])) {
        if let Some(mesh) = &self.mesh {
            for t in mesh.indices.chunks_exact(3) {
                visit([t[0], t[1], t[2]].map(usize::from));
            }
        } else {
            for y in 0..GRID - 1 {
                for x in 0..GRID - 1 {
                    let a = y * GRID + x;
                    let b = a + GRID;
                    visit([b, b + 1, a + 1]);
                    visit([b, a + 1, a]);
                }
            }
        }
    }
}

/// Updates the asset-derived pose, animation pose, and displayed pose together.
pub fn set_skin_mesh(
    world: &mut hecs::World,
    entity: hecs::Entity,
    mesh: SkinMesh2D,
) -> Result<()> {
    let mut skin = world.get::<&mut SkinnedSprite2D>(entity)?;
    mesh.validate(skin.base.bones.len())?;
    skin.base
        .blend_shapes
        .validate_vertex_count(mesh.vertices.len())?;
    skin.base.mesh = Some(mesh.clone());
    if let Some(animated) = &mut skin.animated {
        animated.mesh = Some(mesh.clone());
    }
    skin.pose.mesh = Some(mesh);
    Ok(())
}

pub fn skin_mesh(world: &hecs::World, entity: hecs::Entity) -> Result<SkinMesh2D> {
    let skin = world.get::<&SkinnedSprite2D>(entity)?;
    let rig = &skin.base;
    if let Some(mesh) = &rig.mesh {
        return Ok(mesh.clone());
    }
    let vertices = rig
        .weights
        .iter()
        .enumerate()
        .map(|(i, w)| SkinVertex2D {
            position: uv(i),
            uv: uv(i),
            bones: [w.first as u16, w.second as u16, 0, 0],
            weights: [1. - w.blend, w.blend, 0., 0.],
        })
        .collect();
    let mut indices = Vec::new();
    rig.for_each_triangle(|t| indices.extend(t.map(|i| i as u16)));
    Ok(SkinMesh2D {
        vertices,
        indices,
        tangents: Vec::new(),
        ..Default::default()
    })
}

/// Sprite-local vertices after blend shapes, animation layers and inverse kinematics.
pub fn deformed_skin_positions(world: &hecs::World, entity: hecs::Entity) -> Result<Vec<Vec3>> {
    let skin = world.get::<&SkinnedSprite2D>(entity)?;
    let sprite = world.get::<&Sprite>(entity)?;
    let matrices = super::external::current_skin_matrices(world, entity, &skin.pose, *sprite)?;
    Ok((0..skin.pose.vertex_count())
        .map(|i| {
            let p = skin.pose.vertex(i, &matrices);
            Vec3::new(
                (p.x - sprite.pivot.x) * sprite.size.x,
                (1. - sprite.pivot.y - p.y) * sprite.size.y,
                skin.pose.blend_depth(i),
            )
        })
        .collect())
}

/// Tangents use sprite-local axes. The fourth component retains the authored handedness.
pub fn deformed_skin_tangents(world: &hecs::World, entity: hecs::Entity) -> Result<Vec<Vec4>> {
    let skin = world.get::<&SkinnedSprite2D>(entity)?;
    let mesh = skin
        .pose
        .mesh
        .as_ref()
        .filter(|m| !m.tangents.is_empty())
        .context("Sprite has no tangent stream")?;
    let sprite = world.get::<&Sprite>(entity)?;
    ensure!(
        sprite.size.x != 0. && sprite.size.y != 0.,
        "Degenerate sprite axes"
    );
    let scale = Vec2::new(sprite.size.x, -sprite.size.y);
    let matrices = super::external::current_skin_matrices(world, entity, &skin.pose, *sprite)?;
    Ok(mesh
        .vertices
        .iter()
        .zip(&mesh.tangents)
        .enumerate()
        .map(|(i, (v, authored))| {
            let t = authored.truncate() + skin.pose.blend_shapes.attribute_delta(i, |e| e.tangent);
            let d = v.blend(|b| matrices[b].transform_vector2(Vec2::new(t.x, t.y) / scale)) * scale;
            d.extend(t.z).normalize_or_zero().extend(authored.w)
        })
        .collect())
}

pub fn deformed_skin_normals(world: &hecs::World, entity: hecs::Entity) -> Result<Vec<Vec3>> {
    let skin = world.get::<&SkinnedSprite2D>(entity)?;
    let mesh = skin
        .pose
        .mesh
        .as_ref()
        .filter(|m| !m.normals.is_empty())
        .context("Sprite has no normal stream")?;
    let sprite = world.get::<&Sprite>(entity)?;
    ensure!(
        sprite.size.x != 0. && sprite.size.y != 0.,
        "Degenerate sprite axes"
    );
    let scale = Vec2::new(sprite.size.x, -sprite.size.y);
    let matrices = super::external::current_skin_matrices(world, entity, &skin.pose, *sprite)?;
    Ok(mesh
        .vertices
        .iter()
        .zip(&mesh.normals)
        .enumerate()
        .map(|(i, (v, base))| {
            let n = *base + skin.pose.blend_shapes.attribute_delta(i, |e| e.normal);
            let d = v.blend(|b| {
                let m = matrices[b].matrix2;
                if m.determinant().abs() <= f32::EPSILON {
                    return Vec2::ZERO;
                }
                m.inverse().transpose() * (n.truncate() * scale) / scale
            });
            d.extend(n.z).normalize_or_zero()
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn custom_triangle_roundtrips_deforms_and_rejects_an_invalid_replacement() -> Result<()> {
        let mut rig = Rig::default();
        for n in 1..4 {
            let mut bone = rig.bones[0].clone();
            bone.translation = Vec2::X * n as f32;
            rig.bones.push(bone);
        }
        let vertex = SkinVertex2D {
            position: Vec2::splat(0.5),
            uv: Vec2::ZERO,
            bones: [0, 1, 2, 3],
            weights: [1.; 4],
        };
        let mesh = SkinMesh2D {
            vertices: vec![
                vertex.clone(),
                SkinVertex2D {
                    position: Vec2::ZERO,
                    ..vertex.clone()
                },
                SkinVertex2D {
                    position: Vec2::Y,
                    ..vertex
                },
            ],
            indices: vec![0, 2, 1],
            normals: vec![Vec3::Z; 3],
            tangents: vec![Vec4::new(1., 0., 0., -1.); 3],
            ..Default::default()
        };
        rig.mesh = Some(mesh.clone());
        let index = rig.blend_shapes.add("Move")?;
        rig.blend_shapes.add_frame(
            index,
            BlendFrame2D {
                weight: 1.,
                deltas: vec![Vec2::Y; 3],
            },
        )?;
        rig.blend_shapes.set_weight(index, 0.5)?;
        let dir = tempfile::tempdir()?;
        crate::project_data::save(dir.path(), &rig)?;
        let rig: Rig = crate::project_data::load(dir.path())?;
        let mut world = hecs::World::new();
        let entity = world.spawn((
            Sprite::solid(Vec2::splat(2.), [1.; 4]),
            SkinnedSprite2D {
                pose: rig.clone(),
                base: rig,
                animated: None,
                rules: vec![],
            },
        ));
        assert_eq!(skin_mesh(&world, entity)?, mesh);
        assert_eq!(
            deformed_skin_positions(&world, entity)?[0],
            Vec3::new(3., -1., 0.)
        );
        assert_eq!(deformed_skin_tangents(&world, entity)?[0], mesh.tangents[0]);
        let mut binds = skin_bind_poses(&world, entity)?;
        for matrix in &mut binds {
            *matrix *= Affine2::from_translation(Vec2::X);
        }
        set_skin_bind_poses(&mut world, entity, binds)?;
        assert_eq!(
            deformed_skin_positions(&world, entity)?[0],
            Vec3::new(5., -1., 0.)
        );
        let bones = skin_bones(&world, entity)?;
        assert!(set_skin_bones(&mut world, entity, bones[..1].to_vec()).is_err());
        assert_eq!(skin_bones(&world, entity)?, bones);
        let mut resized = mesh.clone();
        resized.set_vertex_count(2)?;
        assert_eq!(resized.vertices.len(), 2);
        assert_eq!(resized.vertices[0].position, Vec2::ZERO);
        assert_eq!(resized.indices, mesh.indices);
        assert!(resized.validate(4).is_err());
        resized.indices.clear();
        resized.set_vertex_count(0)?;
        resized.validate(4)?;
        let mut invalid = mesh.clone();
        invalid.indices[1] = 7;
        assert!(set_skin_mesh(&mut world, entity, invalid).is_err());
        assert_eq!(skin_mesh(&world, entity)?, mesh);
        Ok(())
    }

    #[test]
    fn legacy_tuple_blend_frames_deserialize() -> Result<()> {
        let legacy = BlendFrame2D {
            weight: 1.,
            deltas: [Vec2::ONE; GRID * GRID],
        };
        let encoded = format!(
            "(shapes:[(name:\"A\",weight:1.0,frames:[{}])])",
            ron::to_string(&legacy)?
        );
        let shapes: BlendShapes2D = ron::from_str(&encoded)?;
        shapes.validate_vertex_count(16)?;
        assert_eq!(shapes.delta(15), Vec2::ONE);
        Ok(())
    }
}

impl Rig {
    pub(super) fn bind_poses(&self) -> Vec<Affine2> {
        if self.inverse_bind.is_empty() {
            self.bones
                .iter()
                .map(|b| Affine2::from_translation(-b.rest))
                .collect()
        } else {
            self.inverse_bind.clone()
        }
    }

    pub(crate) fn skin_matrices(&self) -> Vec<Affine2> {
        let mut matrices = self.transforms();
        for ((m, bind), bone) in matrices.iter_mut().zip(&self.inverse_bind).zip(&self.bones) {
            *m = *m * Affine2::from_translation(bone.rest) * *bind;
        }
        matrices
    }
}

pub fn skin_bind_poses(world: &hecs::World, entity: hecs::Entity) -> Result<Vec<Affine2>> {
    Ok(world.get::<&SkinnedSprite2D>(entity)?.base.bind_poses())
}

pub fn set_skin_bind_poses(
    world: &mut hecs::World,
    entity: hecs::Entity,
    poses: Vec<Affine2>,
) -> Result<()> {
    let mut skin = world.get::<&mut SkinnedSprite2D>(entity)?;
    ensure!(
        poses.len() == skin.base.bones.len() && poses.iter().all(|p| p.is_finite()),
        "Invalid skin bind poses"
    );
    skin.base.inverse_bind.clone_from(&poses);
    if let Some(animated) = &mut skin.animated {
        animated.inverse_bind.clone_from(&poses);
    }
    skin.pose.inverse_bind = poses;
    Ok(())
}

pub fn skin_bones(world: &hecs::World, entity: hecs::Entity) -> Result<Vec<Bone>> {
    Ok(world.get::<&SkinnedSprite2D>(entity)?.base.bones.clone())
}

/// Replaces the skeleton in topological order. Invalid vertex references leave all poses intact.
pub fn set_skin_bones(
    world: &mut hecs::World,
    entity: hecs::Entity,
    bones: Vec<Bone>,
) -> Result<()> {
    let mut skin = world.get::<&mut SkinnedSprite2D>(entity)?;
    let mut rig = skin.base.clone();
    if rig.bones.len() != bones.len() {
        rig.inverse_bind.clear();
    }
    rig.bones = bones;
    rig.validate()?;
    skin.pose = rig.clone();
    skin.base = rig;
    skin.animated = None;
    Ok(())
}

pub fn reset_skin_bind_pose(world: &mut hecs::World, entity: hecs::Entity) -> Result<()> {
    super::external::reset_external_bones(world, entity)?;
    let mut skin = world.get::<&mut SkinnedSprite2D>(entity)?;
    for i in 0..skin.base.bones.len() {
        if skin.base.bones[i].parent.is_some() {
            skin.pose.bones[i].translation = Vec2::ZERO;
            skin.pose.bones[i].rotation = 0.;
        }
    }
    let bones = skin.pose.bones.clone();
    skin.base.bones.clone_from(&bones);
    if let Some(animated) = &mut skin.animated {
        animated.bones = bones;
    }
    Ok(())
}
