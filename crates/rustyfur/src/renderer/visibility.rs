use super::{Mat4, Vertex};
use hecs::Entity;
use std::collections::HashSet;

/// Keep an owner visible while any of its renderer bounds intersect any camera.
/// Vertices have already been skinned or expanded to the rendered line width.
pub(super) fn record(
    owners: &mut HashSet<Entity>,
    owner: Entity,
    cameras: &[Mat4],
    vertices: &[Vertex],
) {
    if owners.contains(&owner) || vertices.is_empty() {
        return;
    }
    if cameras.iter().any(|camera| {
        let mut outside = 0b11_1111;
        for v in vertices {
            let p = glam::Vec3::from_array(v.position);
            if !p.is_finite() {
                continue;
            }
            let clip = *camera * p.extend(1.);
            if !clip.is_finite() {
                continue;
            }
            outside &= plane_mask(clip);
            if outside == 0 {
                return true;
            }
        }
        false
    }) {
        owners.insert(owner);
    }
}

pub(super) fn plane_mask(clip: glam::Vec4) -> u8 {
    let padding = clip.w.abs().max(1.0) * 1e-5;
    let [left, right, bottom, top, near, far] = [
        clip.x + clip.w,
        clip.w - clip.x,
        clip.y + clip.w,
        clip.w - clip.y,
        clip.z,
        clip.w - clip.z,
    ]
    .map(|distance| u8::from(distance < -padding));
    left | (right << 1) | (bottom << 2) | (top << 3) | (near << 4) | (far << 5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::Transform;
    use glam::{Vec2, Vec3};

    #[test]
    fn visibility_tracks_emitted_bounds_across_renderers_and_cameras() {
        let mut world = hecs::World::new();
        let a = world.spawn(());
        let b = world.spawn(());
        let mut visible = HashSet::new();
        let main = [Mat4::IDENTITY];
        let both = [main[0], Mat4::from_translation(-4. * Vec3::X)];
        let mut vertices = Vec::new();
        super::super::solid_segment(&mut vertices, -2. * Vec3::X, 2. * Vec3::X, 0.1, [1.; 4]);
        record(&mut visible, a, &main, &vertices);
        assert!(visible.contains(&a));
        vertices.clear();
        super::super::solid_quad(
            &mut vertices,
            Transform::at(4. * Vec3::X),
            Vec2::ONE,
            [1.; 4],
        );
        record(&mut visible, a, &main, &vertices);
        record(&mut visible, b, &main, &vertices);
        assert_eq!(visible, HashSet::from([a]));
        record(&mut visible, b, &both, &vertices);
        assert_eq!(visible, HashSet::from([a, b]));
        visible.clear();
        for v in &mut vertices {
            v.position[2] = 2.;
        }
        record(&mut visible, b, &both, &vertices);
        record(&mut visible, a, &both, &[]);
        assert!(visible.is_empty());
    }
    #[test]
    fn skinning_splines_and_masks_change_the_emitted_bounds() {
        let mut world = hecs::World::new();
        let owner = world.spawn(());
        let mut visible = HashSet::new();
        let mut vertices = Vec::new();
        let cameras = [Mat4::IDENTITY];
        let rig = crate::rig2d::Rig::default();
        for offset in [4., 0.] {
            vertices.clear();
            super::super::skinned_sprite(
                &mut vertices,
                Transform::default(),
                crate::components::Sprite::solid(Vec2::ONE, [1.; 4]),
                &rig,
                &[glam::Affine2::from_translation(Vec2::X * offset)],
            );
            record(&mut visible, owner, &cameras, &vertices);
            assert_eq!(visible.contains(&owner), offset == 0.);
        }
        let mut clipped = Vec::new();
        super::super::clipped_triangles(
            &mut clipped,
            &vertices,
            &[(Mat4::from_translation(Vec3::X * 5.), Vec2::ONE)],
        );
        visible.clear();
        record(&mut visible, owner, &cameras, &clipped);
        assert!(visible.is_empty());
        for offset in [8., 0.] {
            vertices.clear();
            super::super::append_spline(
                &mut vertices,
                &Default::default(),
                Transform::at(Vec3::X * offset),
                Default::default(),
                crate::spline::Spline2D::SAMPLES_PER_SEGMENT,
                0.,
                |_, _, _, _| {},
            );
            record(&mut visible, owner, &cameras, &vertices);
            assert_eq!(visible.contains(&owner), offset == 0.);
        }
    }
}
