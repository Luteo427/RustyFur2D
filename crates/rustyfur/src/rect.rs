//! Axis-aligned rectangles with directed sizes in world or grid coordinates.
use crate::math2d::{inverse_lerp, lerp};
use glam::{IVec2, Vec2};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rect2D {
    pub position: Vec2,
    pub size: Vec2,
}

impl Rect2D {
    pub const fn new(position: Vec2, size: Vec2) -> Self {
        Self { position, size }
    }
    pub const fn from_xywh(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self::new(Vec2::new(x, y), Vec2::new(width, height))
    }
    pub fn from_min_max(start: Vec2, end: Vec2) -> Self {
        Self::new(start, end - start)
    }
    pub fn end(self) -> Vec2 {
        self.position + self.size
    }
    /// The starting edge is included even when an axis is reversed.
    pub fn contains(self, point: Vec2, allow_inverse: bool) -> bool {
        fn axis(point: f32, start: f32, size: f32, allow_inverse: bool) -> bool {
            let end = start + size;
            if allow_inverse && size < 0.0 {
                point <= start && point > end
            } else {
                point >= start && point < end
            }
        }
        axis(point.x, self.position.x, self.size.x, allow_inverse)
            && axis(point.y, self.position.y, self.size.y, allow_inverse)
    }
    pub fn overlaps(self, other: Self, allow_inverse: bool) -> bool {
        fn bounds(r: Rect2D, unordered: bool) -> (Vec2, Vec2) {
            let mut start = r.position;
            let mut end = r.end();
            if unordered && start.x > end.x {
                std::mem::swap(&mut start.x, &mut end.x);
            }
            if unordered && start.y > end.y {
                std::mem::swap(&mut start.y, &mut end.y);
            }
            (start, end)
        }
        let (a, b) = bounds(self, allow_inverse);
        let (c, d) = bounds(other, allow_inverse);
        a.cmplt(d).all() && c.cmplt(b).all()
    }
    pub fn normalized_to_point(self, uv: Vec2) -> Vec2 {
        let end = self.end();
        Vec2::new(
            lerp(self.position.x, end.x, uv.x),
            lerp(self.position.y, end.y, uv.y),
        )
    }
    pub fn point_to_normalized(self, point: Vec2) -> Vec2 {
        let end = self.end();
        Vec2::new(
            inverse_lerp(self.position.x, end.x, point.x),
            inverse_lerp(self.position.y, end.y, point.y),
        )
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GridRect2D {
    pub position: IVec2,
    pub size: IVec2,
}

impl GridRect2D {
    pub const fn new(position: IVec2, size: IVec2) -> Self {
        Self { position, size }
    }
    pub const fn from_xywh(x: i32, y: i32, width: i32, height: i32) -> Self {
        Self::new(IVec2::new(x, y), IVec2::new(width, height))
    }
    pub fn set_min_max(&mut self, start: IVec2, end: IVec2) {
        self.position = start;
        self.size = IVec2::new(end.x.wrapping_sub(start.x), end.y.wrapping_sub(start.y));
    }
    pub fn bounds(self) -> (IVec2, IVec2) {
        let end = IVec2::new(
            self.position.x.wrapping_add(self.size.x),
            self.position.y.wrapping_add(self.size.y),
        );
        (self.position.min(end), self.position.max(end))
    }
    pub fn contains(self, point: IVec2) -> bool {
        let (min, max) = self.bounds();
        point.cmpge(min).all() && point.cmplt(max).all()
    }
    pub fn overlaps(self, other: Self) -> bool {
        let (a, b) = self.bounds();
        let (c, d) = other.bounds();
        a.cmplt(d).all() && c.cmplt(b).all()
    }
    pub fn clamp_to_bounds(&mut self, container: Self) {
        let (min, max) = container.bounds();
        self.position = self.position.clamp(min, max);
        let room = IVec2::new(
            max.x.wrapping_sub(self.position.x),
            max.y.wrapping_sub(self.position.y),
        );
        self.size = self.size.min(room);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn directed_edges_and_normalization() {
        let r = Rect2D::from_xywh(4., 2., -4., 2.);
        assert!(r.contains(r.position, true));
        assert!(!r.contains(r.position, false));
        assert!(!r.contains(Vec2::new(0., 3.), true));
        let p = r.normalized_to_point(Vec2::new(0.25, 2.));
        assert_eq!(p, Vec2::new(3., 4.));
        assert_eq!(r.point_to_normalized(p), Vec2::new(0.25, 1.));
        let inner = Rect2D::from_xywh(1., 2., 1., 1.);
        assert!(r.overlaps(inner, true));
        assert!(!r.overlaps(inner, false));
        assert!(!inner.overlaps(Rect2D::from_xywh(2., 2., 1., 1.), true));
        assert_eq!(Rect2D::default().point_to_normalized(Vec2::ONE), Vec2::ZERO);
    }
    #[test]
    fn integer_bounds_and_repositioning() {
        let bounds = GridRect2D::from_xywh(5, 5, -5, -5);
        assert!(bounds.contains(IVec2::ZERO));
        assert!(!bounds.contains(IVec2::splat(5)));
        let mut r = GridRect2D::from_xywh(-2, 3, 3, 4);
        r.clamp_to_bounds(bounds);
        assert_eq!(r, GridRect2D::from_xywh(0, 3, 3, 2));
        assert!(r.overlaps(bounds));
        r.set_min_max(IVec2::splat(i32::MAX), IVec2::splat(i32::MIN));
        assert_eq!(r.size, IVec2::ONE);
    }
}
