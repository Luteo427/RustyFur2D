//! Cell coordinates for planar tile layers, including height-sorted isometric grids.
use super::{CellSwizzle, Grid2D, GridLayout2D};
use crate::components::Transform;
use glam::{IVec3, Vec3};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellLayout2D {
    Rectangle,
    Hexagon,
    Isometric,
    IsometricZAsY,
}
#[derive(Clone, Copy, Debug)]
pub struct GridCoordinates2D {
    pub layout: CellLayout2D,
    pub size: Vec3,
    pub gap: Vec3,
    pub swizzle: CellSwizzle,
}
// A one-ULP difference can change which cell owns a boundary. This table
// stores signed two-bit corrections to IEEE division for all f32 mantissas,
// independent of position, cell layout and rotation. See tools/GridReciprocal.cs.
fn grid_reciprocal(x: f32) -> f32 {
    static CORRECTIONS: &[u8; 1 << 21] = include_bytes!("grid_reciprocal.bin");
    if !x.is_finite() { return f32::NAN; }
    if x.abs() < 1e-9 { return 0.; }
    let base = x.recip();
    if !base.is_normal() { return 0.; }
    let mantissa = (x.to_bits() & 0x7f_ffff) as usize;
    let code = (CORRECTIONS[mantissa >> 2] >> ((mantissa & 3) * 2)) & 3;
    let delta = i32::from(code ^ 2) - 2;
    f32::from_bits(base.to_bits().wrapping_add_signed(delta))
}

#[test]
fn scale_rounding_preserves_native_grid_boundaries() {
    for (x, expected) in [(1.75, 0x3f124924), (1.625, 0x3f1d89d8), (1.25, 0x3f4ccccd), (0.75, 0x3faaaaab)] {
        assert_eq!(grid_reciprocal(x).to_bits(), expected);
        assert_eq!(grid_reciprocal(-x * 16.), -f32::from_bits(expected) / 16.);
    }
    assert_eq!(grid_reciprocal(1e-9), 1_000_000_064.);
    let grid = GridCoordinates2D {
        layout: CellLayout2D::Rectangle, size: Vec3::ONE, gap: Vec3::ZERO, swizzle: CellSwizzle::Xyz,
    };
    for x in [0., 1e-10, -9e-10, 1e38] {
        let transform = Transform { scale: Vec3::new(x, 1., 1.), ..Default::default() };
        assert_eq!(grid.world_to_cell(transform, Vec3::new(1.,2.,0.)), Some(IVec3::new(0,2,0)));
    }
}

impl Grid2D {
    /// Set the depth between tile layers separately from the footprint in XY.
    pub fn coordinates(self, layer_size: f32) -> GridCoordinates2D {
        GridCoordinates2D {
            layout: match self.layout {
                GridLayout2D::Rectangle => CellLayout2D::Rectangle,
                GridLayout2D::Hexagon => CellLayout2D::Hexagon,
                GridLayout2D::Isometric => CellLayout2D::Isometric,
            },
            size: self.cell_size.extend(layer_size),
            gap: Vec3::ZERO,
            swizzle: CellSwizzle::Xyz,
        }
    }
}
impl GridCoordinates2D {
    fn swizzle(self, v: Vec3) -> Vec3 {
        Vec3::from_array(self.swizzle.apply(v.to_array()))
    }
    fn units(self) -> Vec3 {
        if self.layout == CellLayout2D::Hexagon {
            self.size
        } else {
            (self.size + self.gap).max(Vec3::ZERO)
        }
    }
    pub fn layout_cell_center(self) -> Vec3 {
        if self.layout == CellLayout2D::Hexagon {
            Vec3::ZERO
        } else {
            Vec3::splat(0.5)
        }
    }
    pub fn cell_to_local(self, position: Vec3) -> Vec3 {
        let p = position;
        let v = match self.layout {
            CellLayout2D::Rectangle => p,
            CellLayout2D::Hexagon => {
                Vec3::new(p.x + 0.5 * (p.y.trunc().rem_euclid(2.)), p.y * 0.75, p.z)
            }
            CellLayout2D::Isometric | CellLayout2D::IsometricZAsY => {
                let lift = if self.layout == CellLayout2D::IsometricZAsY {
                    p.z * self.size.z
                } else {
                    0.
                };
                Vec3::new((p.x - p.y) * 0.5, (p.x + p.y + lift) * 0.5, p.z)
            }
        };
        self.swizzle(v * self.units())
    }
    pub fn local_to_cell_interpolated(self, local: Vec3) -> Vec3 {
        let unswizzled = Vec3::from_array(self.swizzle.inverse(local.to_array()));
        let units = self.units();
        let ratio = |v, d| if d == 0. { 0. } else { v / d };
        let p = Vec3::new(
            ratio(unswizzled.x, units.x),
            ratio(unswizzled.y, units.y),
            ratio(unswizzled.z, units.z),
        );
        match self.layout {
            CellLayout2D::Rectangle => p,
            CellLayout2D::Hexagon => {
                let row = ratio(unswizzled.y, units.y * 0.75);
                let offset = 0.5 * row.trunc().rem_euclid(2.) * units.x;
                Vec3::new(ratio(unswizzled.x - offset, units.x), row, p.z)
            }
            CellLayout2D::Isometric | CellLayout2D::IsometricZAsY => {
                let lift = if self.layout == CellLayout2D::IsometricZAsY {
                    0.5 * p.z * self.size.z
                } else {
                    0.
                };
                Vec3::new(p.y + p.x - lift, p.y - p.x - lift, p.z)
            }
        }
    }
    pub fn local_to_cell(self, local: Vec3) -> IVec3 {
        let p = self.local_to_cell_interpolated(local);
        if self.layout != CellLayout2D::Hexagon {
            return p.floor().as_ivec3();
        }
        // Convert offset rows to cube coordinates before selecting the containing hexagon.
        let row = p.y;
        // Subtract the odd-row offset before halving. On a shared edge,
        // rounding this difference first determines which neighbor owns the point.
        let q = p.x - (row - row.trunc().rem_euclid(2.)) * 0.5;
        let cube = Vec3::new(q, -q - row, row);
        let mut nearest = Vec3::from_array(cube.to_array().map(f32::round_ties_even));
        let e = (nearest - cube).abs();
        if e.x > e.y && e.x > e.z {
            nearest.x = -nearest.y - nearest.z;
        } else if e.z >= e.y {
            nearest.z = -nearest.x - nearest.y;
        }
        let row = nearest.z as i32;
        IVec3::new(
            (nearest.x as i32).saturating_add(row.div_euclid(2)),
            row,
            (p.z + 0.5).floor() as i32,
        )
    }
    pub fn local_to_world(self, transform: Transform, local: Vec3) -> Vec3 {
        transform.matrix().transform_point3(local)
    }
    pub fn world_to_local(self, transform: Transform, world: Vec3) -> Option<Vec3> {
        let inverse = glam::Vec2::new(grid_reciprocal(transform.scale.x), grid_reciprocal(transform.scale.y));
        transform.inverse_point_scaled(world.truncate(), inverse)
            .map(|xy| xy.extend(world.z - transform.position.z))
            .filter(|p| p.is_finite())
    }
    pub fn world_to_cell(self, transform: Transform, world: Vec3) -> Option<IVec3> {
        Some(self.local_to_cell(self.world_to_local(transform, world)?))
    }
    pub fn cell_to_world(self, transform: Transform, cell: IVec3) -> Vec3 {
        self.local_to_world(transform, self.cell_to_local(cell.as_vec3()))
    }
    /// Center and full size in local space, with the cell gap excluded.
    pub fn cell_center_local(self, cell: IVec3) -> Vec3 {
        self.cell_to_local(cell.as_vec3() + self.layout_cell_center() * self.anchor_ratio())
    }
    fn anchor_ratio(self) -> Vec3 {
        let units = self.units();
        let ratio = |n, d| if d == 0. { 0. } else { n / d };
        Vec3::new(
            ratio(self.size.x, units.x),
            ratio(self.size.y, units.y),
            ratio(self.size.z, units.z),
        )
    }
    /// Tilemap applies its anchor as a separate interpolated offset even on staggered hex rows.
    pub fn anchored_cell(self, cell: IVec3, anchor: Vec3) -> Vec3 {
        self.cell_to_local(cell.as_vec3()) + self.cell_to_local(anchor * self.anchor_ratio())
    }
    pub fn cell_center_world(self, transform: Transform, cell: IVec3) -> Vec3 {
        self.local_to_world(transform, self.cell_center_local(cell))
    }
    /// Center and full size in local space, with the cell gap excluded.
    pub fn cell_bounds(self, cell: IVec3) -> (Vec3, Vec3) {
        (self.cell_to_local(cell.as_vec3()), self.swizzle(self.size))
    }
    pub fn region_bounds(self, origin: Vec3, size: Vec3) -> (Vec3, Vec3) {
        if self.layout == CellLayout2D::Hexagon {
            let multiple_rows = size.y > 1.;
            let row_offset = if multiple_rows {
                0.
            } else {
                0.5 * origin.y.trunc().rem_euclid(2.)
            };
            let min =
                Vec3::new(origin.x + row_offset - 0.5, origin.y * 0.75 - 0.5, origin.z) * self.size;
            let extent = Vec3::new(
                size.x + if multiple_rows { 0.5 } else { 0. },
                if multiple_rows {
                    1. + (size.y - 1.) * 0.75
                } else {
                    size.y
                },
                size.z,
            ) * self.size;
            return (self.swizzle(min + extent * 0.5), self.swizzle(extent));
        }
        let mut center = self.cell_to_local(origin + size * 0.5);
        let extent = match self.layout {
            CellLayout2D::Rectangle => size,
            CellLayout2D::Isometric | CellLayout2D::IsometricZAsY => {
                let xy = (size.x + size.y) * 0.5;
                let lift = if self.layout == CellLayout2D::IsometricZAsY {
                    // Range height counts the distance between the first and last layer.
                    let extra = (size.z - 1.) * self.size.z;
                    center += self.swizzle(
                        Vec3::Y * (extra - size.z * self.size.z * 0.5) * self.units().y * 0.5,
                    );
                    extra
                } else {
                    0.
                };
                Vec3::new(xy, xy + lift, size.z)
            }
            CellLayout2D::Hexagon => unreachable!(),
        };
        (center, self.swizzle(extent * self.units()))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hex_midpoints_and_empty_or_reversed_bounds_match_editor_samples() {
        let g = GridCoordinates2D {
            layout: CellLayout2D::Hexagon,
            size: Vec3::ONE,
            gap: Vec3::ZERO,
            swizzle: CellSwizzle::Xyz,
        };
        for (x, y, col, row) in [
            (-3.5, -2.9375, -3, -4), (-3.5, -2.875, -4, -4),
            (-0.5, -2.75, 0, -4), (-3.625, -2.6875, -4, -4),
            (-2.875, -2.5625, -3, -3), (-3.0, -2.5, -4, -3),
        ] {
            let local = Vec3::new(x, y, 0.);
            let expected = IVec3::new(col, row, 0);
            assert_eq!(g.local_to_cell(local), expected);
            let translated = Transform::at(Vec3::new(4., -1., 3.));
            assert_eq!(g.world_to_cell(translated, g.local_to_world(translated, local)), Some(expected));
        }
        let transformed = Transform {
            position: Vec3::new(3., -2., 1.),
            rotation: glam::Quat::from_rotation_z(31_f32.to_radians()),
            scale: Vec3::new(1.25, 0.75, 1.),
        };
        for (world, expected) in [
            (Vec3::new(6.623653, -3.176761, 1.25), IVec3::new(2, -5, 0)),
            (Vec3::new(2.2090566, -5.5376596, 0.75), IVec3::new(-2, -4, 0)),
            (Vec3::new(0.75131893, -5.5385814, -0.25), IVec3::new(-4, -3, -1)),
        ] {
            assert_eq!(g.world_to_cell(transformed, world), Some(expected));
        }
        let narrow = GridCoordinates2D { size: Vec3::new(0.375, 1.3, 2.), ..g };
        assert_eq!(narrow.local_to_cell(Vec3::new(-1.5, -4.875, -1.)), IVec3::new(-5, -5, 0));
        assert_eq!(narrow.local_to_cell(Vec3::new(-0.75, -4.875, -0.5)), IVec3::new(-3, -5, 0));
        for (x, expected) in [(-2.5, -2), (-1.5, -2), (0.5, 0), (1.5, 2)] {
            assert_eq!(g.local_to_cell(Vec3::new(x, 0., 0.)).x, expected);
        }
        for (size, center, extent) in [
            (Vec3::ZERO, Vec3::new(-2., -2.75, -1.), Vec3::ZERO),
            (
                Vec3::splat(-1.),
                Vec3::new(-2.5, -3.25, -1.5),
                Vec3::splat(-1.),
            ),
            (
                Vec3::new(0., 1.1, 0.),
                Vec3::new(-2.25, -2.2125, -1.),
                Vec3::new(0.5, 1.075, 0.),
            ),
        ] {
            let (c, e) = g.region_bounds(Vec3::new(-2., -3., -1.), size);
            assert!(c.abs_diff_eq(center, 1e-6) && e.abs_diff_eq(extent, 1e-6));
        }
    }
    #[test]
    fn native_grid_centers_exclude_gaps_and_signed_ranges_keep_their_direction() {
        let g = GridCoordinates2D {
            layout: CellLayout2D::IsometricZAsY,
            size: Vec3::new(2., 3., 1.),
            gap: Vec3::new(0.3, 0.6, 1.2),
            swizzle: CellSwizzle::Xyz,
        };
        assert!(g
            .cell_center_local(IVec3::ZERO)
            .abs_diff_eq(Vec3::new(0.02083, 1.94170, 0.5), 0.00006));
        let (c, e) = g.region_bounds(Vec3::new(0.25, 0.75, 0.5), Vec3::new(-2., 0.4, 1.5));
        assert!(c.abs_diff_eq(Vec3::new(-1.955, 2.16, 2.75), 1e-5));
        assert!(e.abs_diff_eq(Vec3::new(-1.84, -1.08, 3.3), 1e-5));
    }
    #[test]
    fn native_grid_samples_match_gaps_axis_order_hex_rows_and_isometric_height() {
        let mut g = GridCoordinates2D {
            layout: CellLayout2D::Rectangle,
            size: Vec3::new(2., 3., 4.),
            gap: Vec3::new(0.2, 0.4, 0.6),
            swizzle: CellSwizzle::Xyz,
        };
        let p = Vec3::new(0.25, 0.75, 0.5);
        for (layout, local, center, extent) in [
            (
                CellLayout2D::Rectangle,
                Vec3::new(0.55, 2.55, 2.3),
                Vec3::new(2.75, 5.95, 6.9),
                Vec3::new(4.4, 6.8, 9.2),
            ),
            (
                CellLayout2D::Isometric,
                Vec3::new(-0.55, 1.7, 2.3),
                Vec3::new(-0.55, 5.1, 6.9),
                Vec3::new(4.4, 6.8, 9.2),
            ),
            (
                CellLayout2D::IsometricZAsY,
                Vec3::new(-0.55, 5.1, 2.3),
                Vec3::new(-0.55, 15.3, 6.9),
                Vec3::new(4.4, 20.4, 9.2),
            ),
            (
                CellLayout2D::Hexagon,
                Vec3::new(0.5, 1.6875, 2.),
                Vec3::new(2., 2.8125, 6.),
                Vec3::new(5., 5.25, 8.),
            ),
        ] {
            g.layout = layout;
            for swizzle in [CellSwizzle::Xyz, CellSwizzle::Yzx] {
                g.swizzle = swizzle;
                assert!(g.cell_to_local(p).abs_diff_eq(g.swizzle(local), 1e-5));
                assert!(g
                    .local_to_cell_interpolated(g.cell_to_local(p))
                    .abs_diff_eq(p, 1e-5));
                let (c, e) = g.region_bounds(p, Vec3::splat(2.));
                assert!(c.abs_diff_eq(g.swizzle(center), 1e-5));
                assert!(e.abs_diff_eq(g.swizzle(extent), 1e-5));
                if layout == CellLayout2D::Hexagon {
                    assert_eq!(g.local_to_cell(g.cell_to_local(p)), IVec3::new(0, 1, 1));
                }
            }
        }
    }
}
