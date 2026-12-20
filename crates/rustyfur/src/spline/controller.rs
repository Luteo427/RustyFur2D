//! Deferred sprite shape baking. The controller tracks parameters separately
//! from the last successful geometry so a refresh cannot be lost.
use super::{Spline2D, SpriteShapeStyle2D, mesh::SpriteShapeMesh2D};
use crate::{assets::SpriteTexture, components::Transform};
use anyhow::{Result, ensure};
use glam::Mat4;
use hecs::{Entity, World};
use std::sync::Arc;

#[derive(Clone, Default)]
pub struct SpriteShapeProfile2D {
    pub ranges: Vec<super::profile::SpriteAngleRange2D>,
    pub fill_texture: Option<SpriteTexture>,
    pub sprites: Vec<SpriteTexture>,
    pub fill_offset: f32,
    pub use_sprite_borders: bool,
    /// Left and right non-repeating caps in source pixels, indexed by edge sprite.
    pub edge_borders: Vec<glam::Vec2>,
    pub corner_sprites: Vec<SpriteTexture>,
}
#[derive(Clone)]
pub struct SpriteShapeSettings2D {
    pub profile: Option<SpriteShapeProfile2D>,
    pub adaptive_uv: bool,
    pub stretch_uv: bool,
    pub world_space_uv: bool,
    pub fill_pixels_per_unit: f32,
    pub stretch_tiling: f32,
    pub spline_detail: u32,
    pub corner_angle_threshold: f32,
}
impl Default for SpriteShapeSettings2D {
    fn default() -> Self {
        Self {
            profile: None,
            adaptive_uv: true,
            stretch_uv: false,
            world_space_uv: false,
            fill_pixels_per_unit: 100.,
            stretch_tiling: 1.,
            spline_detail: 16,
            corner_angle_threshold: 30.,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct SpriteShapeParameters2D {
    pub adaptive_uv: bool,
    pub stretch_uv: bool,
    pub angle_threshold: f32,
    pub border_pivot: f32,
    pub carpet: bool,
    pub fill_scale: u32,
    pub smart_sprite: bool,
    pub spline_detail: u32,
    pub sprite_borders: bool,
    pub transform: Mat4,
    fill_id: Option<usize>,
}
fn image_id(t: &SpriteTexture) -> usize {
    t.image_arc().map_or(0, |x| Arc::as_ptr(x) as usize)
}
impl SpriteShapeSettings2D {
    pub(super) fn resolve(
        &self,
        spline: &Spline2D,
        transform: Transform,
    ) -> SpriteShapeParameters2D {
        let profile = self.profile.as_ref();
        let angle = self.corner_angle_threshold;
        SpriteShapeParameters2D {
            adaptive_uv: self.adaptive_uv,
            stretch_uv: self.stretch_uv,
            angle_threshold: if (0.0..90.).contains(&angle) {
                angle
            } else {
                89.9999
            },
            border_pivot: profile.map_or(0., |p| p.fill_offset),
            carpet: spline.closed,
            fill_scale: if profile.is_none() {
                0
            } else if self.stretch_uv {
                self.stretch_tiling as u32
            } else {
                self.fill_pixels_per_unit as u32
            },
            smart_sprite: profile.is_none_or(|p| p.corner_sprites.is_empty()),
            spline_detail: self.spline_detail,
            sprite_borders: profile.is_some_and(|p| p.use_sprite_borders),
            transform: if self.world_space_uv && profile.is_some() {
                transform.matrix()
            } else {
                Mat4::IDENTITY
            },
            fill_id: profile.and_then(|p| p.fill_texture.as_ref()).map(image_id),
        }
    }
}
#[derive(Clone, PartialEq)]
struct Signature {
    spline: Spline2D,
    style: SpriteShapeStyle2D,
    params: SpriteShapeParameters2D,
    images: Vec<usize>,
    ranges: Vec<super::profile::SpriteAngleRange2D>,
    edge_borders: Vec<glam::Vec2>,
    edge_count: usize,
}
#[derive(Default)]
pub struct SpriteShapeController2D {
    pub settings: SpriteShapeSettings2D,
    active: Option<SpriteShapeParameters2D>,
    fill: Option<SpriteTexture>,
    last: Option<(Entity, Signature)>,
    generation: u64,
}
pub struct SpriteShapeJob2D {
    owner: Entity,
    generation: u64,
    signature: Signature,
    work: std::thread::JoinHandle<Result<SpriteShapeMesh2D>>,
}
impl SpriteShapeController2D {
    pub fn active_parameters(&self) -> Option<&SpriteShapeParameters2D> {
        self.active.as_ref()
    }
    pub fn update_sprite_shape_parameters(&mut self, spline: &Spline2D, t: Transform) -> bool {
        let next = self.settings.resolve(spline, t);
        let changed = self.active.as_ref() != Some(&next);
        self.fill = self
            .settings
            .profile
            .as_ref()
            .and_then(|p| p.fill_texture.clone());
        self.active = Some(next);
        changed
    }
    pub fn refresh_sprite_shape(&mut self) {
        self.last = None;
        self.generation = self.generation.wrapping_add(1);
    }
    fn signature(&self, world: &World, owner: Entity) -> Result<Signature> {
        let spline = (*world.get::<&Spline2D>(owner)?).clone();
        let style = *world.get::<&SpriteShapeStyle2D>(owner)?;
        let t = *world.get::<&Transform>(owner)?;
        let params = self.settings.resolve(&spline, t);
        let images = self
            .settings
            .profile
            .iter()
            .flat_map(|p| p.sprites.iter().chain(&p.corner_sprites))
            .map(image_id)
            .collect();
        Ok(Signature {
            spline,
            style,
            params,
            images,
            ranges: self
                .settings
                .profile
                .as_ref()
                .map_or_else(Vec::new, |p| p.ranges.clone()),
            edge_borders: self.settings.profile.as_ref().map_or_else(Vec::new,|p|p.edge_borders.clone()),
            edge_count: self
                .settings
                .profile
                .as_ref()
                .map_or(0, |p| p.sprites.len()),
        })
    }
    pub fn bake_mesh(&mut self, world: &World, owner: Entity) -> Result<Option<SpriteShapeJob2D>> {
        let signature = self.signature(world, owner)?;
        let spline = &signature.spline;
        if spline.point_count() < 2
            || spline.points.windows(2).enumerate().any(|(i, p)| {
                p[0].distance_squared(p[1])
                    + (spline.node(i).unwrap().depth - spline.node(i + 1).unwrap().depth).powi(2)
                    < 0.001
            })
        {
            return Ok(None);
        }
        self.update_sprite_shape_parameters(spline, *world.get::<&Transform>(owner)?);
        if self
            .last
            .as_ref()
            .is_some_and(|(e, s)| *e == owner && s == &signature)
            && world.entity(owner)?.has::<SpriteShapeMesh2D>()
        {
            return Ok(None);
        }
        self.generation = self.generation.wrapping_add(1);
        let detail = signature.params.spline_detail.max(1) as usize;
        ensure!(
            spline.point_count().saturating_mul(detail) <= 1_048_576,
            "Sprite shape sample budget exceeded"
        );
        let source = spline.clone();
        let settings = self.settings.clone();
        let t = *world.get::<&Transform>(owner)?;
        let style = signature.style;
        let work = std::thread::Builder::new()
            .name("sprite-shape".into())
            .spawn(move || settings.generate(&source, style, t))?;
        Ok(Some(SpriteShapeJob2D {
            owner,
            generation: self.generation,
            signature,

            work,
        }))
    }
    pub fn complete(&mut self, world: &mut World, job: SpriteShapeJob2D) -> Result<bool> {
        let mesh = job
            .work
            .join()
            .map_err(|_| anyhow::anyhow!("Sprite shape worker failed"))??;
        if self.generation != job.generation
            || !world.contains(job.owner)
            || self.signature(world, job.owner)? != job.signature
        {
            return Ok(false);
        }

        mesh.prepare(world, job.owner)?;
        self.last = Some((job.owner, job.signature));
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parameter_changes_follow_active_profile_and_uv_mode() {
        let mut controller = SpriteShapeController2D::default();
        let mut path = Spline2D::default();
        let mut t = Transform::default();
        assert!(controller.update_sprite_shape_parameters(&path, t));
        assert!(!controller.update_sprite_shape_parameters(&path, t));
        controller.settings.world_space_uv = true;
        t.position.x = 2.;
        assert!(!controller.update_sprite_shape_parameters(&path, t));
        controller.settings.profile = Some(Default::default());
        assert!(controller.update_sprite_shape_parameters(&path, t));
        assert_eq!(controller.active_parameters().unwrap().fill_scale, 100);
        controller.settings.stretch_tiling = 2.75;
        assert!(!controller.update_sprite_shape_parameters(&path, t));
        controller.settings.stretch_uv = true;
        assert!(controller.update_sprite_shape_parameters(&path, t));
        assert_eq!(controller.active_parameters().unwrap().fill_scale, 2);
        controller.settings.corner_angle_threshold = 95.;
        assert!(controller.update_sprite_shape_parameters(&path, t));
        controller.settings.corner_angle_threshold = -1.;
        assert!(!controller.update_sprite_shape_parameters(&path, t));
        path.closed = true;
        controller
            .settings
            .profile
            .as_mut()
            .unwrap()
            .corner_sprites
            .push(SpriteTexture::Missing);
        assert!(controller.update_sprite_shape_parameters(&path, t));
        let parameters = controller.active_parameters().unwrap();
        assert!(parameters.carpet && !parameters.smart_sprite);
    }
    #[test]
    fn refresh_invalidates_pending_bake_and_next_bake_uses_new_detail() -> Result<()> {
        let mut w = World::new();
        let e = w.spawn((
            Spline2D::default(),
            SpriteShapeStyle2D::default(),
            Transform::default(),
        ));
        let mut c = SpriteShapeController2D::default();
        c.settings.spline_detail = 4;
        let job = c.bake_mesh(&w, e)?.unwrap();
        assert!(c.complete(&mut w, job)?);
        let low = w.get::<&SpriteShapeMesh2D>(e)?.count;
        assert!(c.bake_mesh(&w, e)?.is_none());
        c.refresh_sprite_shape();
        let stale = c.bake_mesh(&w, e)?.unwrap();
        c.refresh_sprite_shape();
        assert!(!c.complete(&mut w, stale)?);
        c.settings.spline_detail = 16;
        let job = c.bake_mesh(&w, e)?.unwrap();
        assert!(c.complete(&mut w, job)?);
        assert!(w.get::<&SpriteShapeMesh2D>(e)?.count > low);
        c.refresh_sprite_shape();
        let stale = c.bake_mesh(&w, e)?.unwrap();
        w.get::<&mut Spline2D>(e)?.points[1].y = 5.;
        assert!(!c.complete(&mut w, stale)?);
        Ok(())
    }
}
