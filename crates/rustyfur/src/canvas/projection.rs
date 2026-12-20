//! Projection and picking on transformed 2D canvas rectangles.
use super::RectTransform2D;
use crate::{camera::Camera, rect::Rect2D};
use glam::{Mat4, Vec2, Vec3, Vec4};

/// Projection used for overlay canvases or a particular camera render target.
/// Screen coordinates are measured from the lower-left corner.
#[derive(Clone, Copy, Default)]
pub enum CanvasProjection<'a> {
    #[default]
    Overlay,
    Camera(&'a Camera, [u32; 2]),
}
impl CanvasProjection<'_> {
    pub fn world_to_screen(self, point: Vec3) -> Option<Vec2> {
        match self {
            Self::Overlay => Some(point.truncate()).filter(|p| p.is_finite()),
            Self::Camera(camera, size) => {
                Some(camera.world_to_screen_point(point, size)?.truncate())
            }
        }
    }
    fn ray(self, screen: Vec2) -> Option<(Vec3, Vec3)> {
        match self {
            Self::Overlay => Some((screen.extend(-100.), Vec3::Z)),
            Self::Camera(camera, size) => {
                let origin = camera.screen_to_world_point(screen.extend(0.1), size)?;
                let far = camera.screen_to_world_point(screen.extend(1.1), size)?;
                Some((origin, (far - origin).try_normalize()?))
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RectAxis2D {
    Horizontal,
    Vertical,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RectEdge2D {
    Left,
    Right,
    Top,
    Bottom,
}

impl RectTransform2D {
    pub fn resolved_size(&self, parent_size: Vec2) -> Vec2 {
        self.size + parent_size * (self.anchor_max.unwrap_or(self.anchor) - self.anchor)
    }

    pub fn pivot_anchor(&self) -> Vec2 {
        self.anchor + self.pivot * (self.anchor_max.unwrap_or(self.anchor) - self.anchor)
    }

    pub fn set_size_with_current_anchors(
        &mut self,
        axis: RectAxis2D,
        parent_size: Vec2,
        size: f32,
    ) {
        let i = usize::from(axis == RectAxis2D::Vertical);
        self.size[i] =
            size - parent_size[i] * (self.anchor_max.unwrap_or(self.anchor)[i] - self.anchor[i]);
    }

    /// Canvas coordinates increase rightward and downward from the top left.
    pub fn set_inset_and_size_from_parent_edge(&mut self, edge: RectEdge2D, inset: f32, size: f32) {
        let i = usize::from(matches!(edge, RectEdge2D::Top | RectEdge2D::Bottom));
        let far = matches!(edge, RectEdge2D::Right | RectEdge2D::Bottom);
        let anchor = if far { 1. } else { 0. };
        self.anchor[i] = anchor;
        if let Some(max) = &mut self.anchor_max {
            max[i] = anchor;
        }
        self.size[i] = size;
        self.offset[i] = if far {
            -inset - size * (1. - self.pivot[i])
        } else {
            inset + size * self.pivot[i]
        };
    }

    pub fn local_rect(&self) -> Rect2D {
        Rect2D::new(-self.pivot * self.size, self.size)
    }
    /// Plane hit relative to the pivot, including hits outside the rectangle.
    pub fn screen_to_local(
        &self,
        local_to_world: Mat4,
        projection: CanvasProjection<'_>,
        point: Vec2,
    ) -> Option<Vec2> {
        let (origin, dir) = projection.ray(point)?;
        let inverse = local_to_world.inverse();
        if !inverse.is_finite() {
            return None;
        }
        let start = inverse.transform_point3(origin);
        let direction = inverse.transform_vector3(dir);
        let time = if start.z == 0. {
            0.
        } else {
            -start.z / direction.z
        };
        if !time.is_finite() || time < 0. {
            return None;
        }
        Some((start + time * direction).truncate()).filter(|v| v.is_finite())
    }
    /// Positive left, bottom, right and top padding shrinks the interactive rectangle.
    pub fn contains_screen(
        &self,
        matrix: Mat4,
        projection: CanvasProjection<'_>,
        point: Vec2,
        padding: Vec4,
    ) -> bool {
        let Some(local) = self.screen_to_local(matrix, projection, point) else {
            return false;
        };
        let rect = self.local_rect();
        local
            .cmpge(rect.position + Vec2::new(padding.x, padding.y))
            .all()
            && local
                .cmple(rect.end() - Vec2::new(padding.z, padding.w))
                .all()
    }
    /// Snap in physical canvas pixels, then return to the rectangle's local coordinates.
    pub fn pixel_adjust_point(&self, local_to_pixels: glam::Affine2, point: Vec2) -> Option<Vec2> {
        let pixel = local_to_pixels.transform_point2(point);
        let snapped = (pixel + Vec2::splat(0.5)).floor();
        let local = local_to_pixels.inverse().transform_point2(snapped);
        local.is_finite().then_some(local)
    }
    /// Each edge is snapped at its midpoint, which also handles rotated canvases.
    pub fn pixel_adjust_rect(&self, local_to_pixels: glam::Affine2) -> Option<Rect2D> {
        let rect = self.local_rect();
        let lo = rect.position;
        let hi = rect.end();
        let center = (lo + hi) * 0.5;
        let snap = |x, y| self.pixel_adjust_point(local_to_pixels, Vec2::new(x, y));
        let min = Vec2::new(snap(lo.x, center.y)?.x, snap(center.x, lo.y)?.y);
        let max = Vec2::new(snap(hi.x, center.y)?.x, snap(center.x, hi.y)?.y);
        Some(Rect2D::from_min_max(min, max))
    }
    pub fn corners(&self, matrix: Mat4) -> [Vec3; 4] {
        let r = self.local_rect();
        let a = r.position;
        let b = r.end();
        [a, Vec2::new(a.x, b.y), b, Vec2::new(b.x, a.y)]
            .map(|p| matrix.transform_point3(p.extend(0.)))
    }
}
/// Bounds of resolved descendant rectangles in the specified root's coordinate system.
pub fn relative_bounds<'a>(
    root: Mat4,
    descendants: impl IntoIterator<Item = (&'a RectTransform2D, Mat4)>,
) -> Option<(Vec3, Vec3)> {
    let inverse = root.inverse();
    if !inverse.is_finite() {
        return None;
    }
    let mut bounds: Option<(Vec3, Vec3)> = None;
    for (rect, world) in descendants {
        for p in rect.corners(inverse * world) {
            if !p.is_finite() {
                return None;
            }
            bounds = Some(bounds.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p))));
        }
    }
    Some(bounds.unwrap_or_default())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stretched_size_and_edge_insets_survive_parent_resizing() {
        let parent = Vec2::new(200., 100.);
        let mut r = RectTransform2D {
            anchor: Vec2::new(0.25, 0.),
            anchor_max: Some(Vec2::new(0.75, 1.)),
            pivot: Vec2::new(0.25, 0.75),
            ..Default::default()
        };
        r.set_size_with_current_anchors(RectAxis2D::Horizontal, parent, 40.);
        assert_eq!(r.size.x, -60.);
        assert_eq!(r.resolved_size(parent).x, 40.);
        assert_eq!(r.resolved_size(parent * 2.).x, 140.);
        for (edge, expected_top) in [(RectEdge2D::Top, 7.), (RectEdge2D::Bottom, 73.)] {
            r.set_inset_and_size_from_parent_edge(edge, 7., 20.);
            let top =
                r.pivot_anchor().y * parent.y + r.offset.y - r.pivot.y * r.resolved_size(parent).y;
            assert_eq!(top, expected_top);
            assert_eq!(r.resolved_size(parent).x, 40.);
        }
    }
    #[test]
    fn rotated_pixel_edges_match_the_reference_canvas_at_one_and_two_pixels_per_unit() {
        let rect = RectTransform2D {
            size: Vec2::new(10.3, 20.7),
            pivot: Vec2::new(0.3, 0.6),
            ..Default::default()
        };
        for (scale, translation, min, size) in [
            (
                1.,
                Vec2::new(3.2, 5.1),
                Vec2::new(-2.5892, -12.6469),
                Vec2::new(9.4282, 20.5885),
            ),
            (
                2.,
                Vec2::new(-313.6, -229.8),
                Vec2::new(-3.0222, -12.2138),
                Vec2::new(10.2942, 20.5885),
            ),
        ] {
            let matrix = glam::Affine2::from_scale_angle_translation(
                Vec2::splat(scale),
                30_f32.to_radians(),
                translation,
            );
            let result = rect.pixel_adjust_rect(matrix).unwrap();
            assert!(result.position.abs_diff_eq(min, 0.0002), "{result:?}");
            assert!(result.size.abs_diff_eq(size, 0.0002), "{result:?}");
        }
    }
    #[test]
    fn overlay_inclusive_edges_and_camera_hits_use_the_rect_plane() {
        let rect = RectTransform2D {
            pivot: Vec2::ZERO,
            size: Vec2::new(10., 20.),
            ..Default::default()
        };
        let transform = Mat4::from_translation(Vec3::new(3., 5., 0.));
        let p = CanvasProjection::Overlay;
        assert!(rect.contains_screen(transform, p, Vec2::new(13., 25.), Vec4::ZERO));
        assert!(!rect.contains_screen(
            transform,
            p,
            Vec2::new(12., 10.),
            Vec4::new(1., 2., 3., 4.)
        ));
        assert!(rect.contains_screen(transform, p, Vec2::new(4., 8.), Vec4::new(1., 2., 3., 4.)));
        let camera = Camera::default();
        let p = CanvasProjection::Camera(&camera, [640, 480]);
        let matrix = transform * Mat4::from_rotation_x(0.4);
        let local = Vec2::new(14., 21.);
        let screen = p
            .world_to_screen(matrix.transform_point3(local.extend(0.)))
            .unwrap();
        assert!(rect
            .screen_to_local(matrix, p, screen)
            .unwrap()
            .abs_diff_eq(local, 0.001));
        assert_eq!(
            relative_bounds(transform, [(&rect, transform)]),
            Some((Vec3::ZERO, Vec3::new(10., 20., 0.)))
        );
    }
}
