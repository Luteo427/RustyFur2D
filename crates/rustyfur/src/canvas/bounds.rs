use crate::rect::Rect2D;
use glam::{Affine2, Mat2, Vec2};

/// A local transform in a UI hierarchy. A plain transform has no rectangle.
/// Position denotes the pivot in parent units. Rotation is in radians.
#[derive(Clone, Copy, Debug)]
pub struct RectBoundsNode2D {
    pub parent: Option<usize>,
    pub active: bool,
    pub position: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
    pub rect: Option<Rect2D>,
}

impl Default for RectBoundsNode2D {
    fn default() -> Self {
        Self {
            parent: None,
            active: true,
            position: Vec2::ZERO,
            rotation: 0.,
            scale: Vec2::ONE,
            rect: None,
        }
    }
}

impl RectBoundsNode2D {
    fn local(self) -> Affine2 {
        Affine2::from_scale_angle_translation(self.scale, self.rotation, self.position)
    }

    fn inverse_local(self) -> Affine2 {
        // Inverting TRS one level at a time preserves the other coordinate
        // when a scale axis has collapsed.
        let reciprocal = self.scale.map(|x| if x == 0. { 0. } else { x.recip() });
        let linear = Mat2::from_diagonal(reciprocal) * Mat2::from_angle(-self.rotation);
        Affine2::from_mat2_translation(linear, linear * -self.position)
    }
}

/// Bounds in the root's local coordinates. With no child, include the root
/// and its active descendants. A selected inactive object is included itself.
/// The child may also belong to another tree in the same coordinate space.
pub fn calculate_relative_rect_transform_bounds(
    nodes: &[RectBoundsNode2D],
    root: usize,
    child: Option<usize>,
) -> Option<Rect2D> {
    let child = child.unwrap_or(root);
    let mut to_root = Affine2::IDENTITY;
    let mut world = Affine2::IDENTITY;
    for (start, inverse) in [(root, true), (child, false)] {
        let mut next = Some(start);
        let mut remaining = nodes.len();
        while let Some(i) = next {
            remaining = remaining.checked_sub(1)?;
            let node = *nodes.get(i)?;
            if inverse {
                to_root *= node.inverse_local();
            } else {
                world = node.local() * world;
            }
            next = node.parent;
        }
    }
    let mut children = vec![Vec::new(); nodes.len()];
    for (i, node) in nodes.iter().enumerate() {
        if let Some(parent) = node.parent.filter(|_| node.active) {
            children.get_mut(parent)?.push(i);
        }
    }
    let mut pending = vec![(child, world)];
    let mut min = Vec2::splat(f32::INFINITY);
    let mut max = Vec2::splat(f32::NEG_INFINITY);
    while let Some((i, world)) = pending.pop() {
        if let Some(rect) = nodes[i].rect {
            let a = rect.position;
            let b = rect.end();
            for p in [a, Vec2::new(a.x, b.y), b, Vec2::new(b.x, a.y)] {
                let v = to_root.transform_point2(world.transform_point2(p));
                if !v.is_finite() {
                    return None;
                }
                min = min.min(v);
                max = max.max(v);
            }
        }
        for &child in &children[i] {
            pending.push((child, world * nodes[child].local()));
        }
    }
    Some(if min.x.is_infinite() {
        Rect2D::default()
    } else {
        Rect2D::from_min_max(min, max)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_bounds_match_unity_subtrees() {
        let mut nodes = Vec::new();
        let mut counts = [0; 2];
        for line in include_str!("unity_rect_bounds.txt").lines() {
            let mut parts = line.split_whitespace();
            let kind = parts.next().unwrap();
            let f: Vec<f32> = parts.map(|s| s.parse().unwrap()).collect();
            let j = f[1] as usize;
            let index = |x: f32| (x >= 0.).then_some(x as usize);
            let v = |i: usize| Vec2::new(f[i], f[i + 1]);
            if kind == "NODE" {
                if j == 0 {
                    nodes.clear();
                }
                assert_eq!(nodes.len(), j);
                nodes.push(RectBoundsNode2D {
                    parent: index(f[2]),
                    active: f[3] != 0.,
                    rect: (f[4] != 0.).then_some(Rect2D::new(v(5), v(7))),
                    position: v(9),
                    rotation: 2. * f[11].atan2(f[12]),
                    scale: v(13),
                });
            } else {
                let child = index(f[2]);
                let rect = calculate_relative_rect_transform_bounds(&nodes, j, child).unwrap();
                counts[usize::from(child.is_some())] += 1;
                assert!(
                    rect.position.abs_diff_eq(v(3), 0.001) && rect.size.abs_diff_eq(v(5), 0.001),
                    "{line} -> {rect:?}"
                );
            }
        }
        assert_eq!(counts, [450, 4050]);
    }
    #[test]
    fn invalid_hierarchies_return_none() {
        let node = RectBoundsNode2D {
            parent: Some(0),
            ..Default::default()
        };
        assert!(calculate_relative_rect_transform_bounds(&[node], 0, None).is_none());
        assert!(calculate_relative_rect_transform_bounds(&[], 0, Some(1)).is_none());
    }
}
