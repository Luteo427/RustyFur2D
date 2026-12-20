use super::{identity::TileIdentity2D, Tilemap2D};
use glam::{IVec3, Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum RuleGrid {
    #[default]
    Square,
    HexPointTop,
    HexFlatTop,
}
impl RuleGrid {
    /// Unit-spaced odd-row coordinates used by hexagonal rule assets.
    pub fn hex_world(cell: IVec3) -> Vec3 {
        Vec3::new(
            cell.x as f32 + 0.5 * (cell.y & 1) as f32,
            cell.y as f32 * 0.75_f32.sqrt(),
            0.,
        )
    }
    pub fn hex_cell(world: Vec3) -> IVec3 {
        let y = (world.y / 0.75_f32.sqrt()).round_ties_even() as i32;
        IVec3::new(
            (world.x - 0.5 * (y & 1) as f32).round_ties_even() as i32,
            y,
            0,
        )
    }
    pub fn offset(self, cell: IVec3, delta: IVec3) -> IVec3 {
        IVec3::new(
            cell.x.wrapping_add(delta.x).wrapping_add(i32::from(
                self != Self::Square && (cell.y & delta.y & 1) != 0,
            )),
            cell.y.wrapping_add(delta.y),
            cell.z.wrapping_add(delta.z),
        )
    }
    pub fn reverse_offset(self, cell: IVec3, delta: IVec3) -> IVec3 {
        let reversed = if self == Self::Square {
            IVec3::new(
                delta.x.wrapping_neg(),
                delta.y.wrapping_neg(),
                delta.z.wrapping_neg(),
            )
        } else {
            self.rotate(delta, 180).expect("half turn")
        };
        self.offset(cell, reversed)
    }
    pub fn rotate(self, p: IVec3, degrees: i32) -> Option<IVec3> {
        if self == Self::Square {
            return Some(match degrees {
                90 => IVec3::new(p.y, p.x.wrapping_neg(), 0),
                180 => IVec3::new(p.x.wrapping_neg(), p.y.wrapping_neg(), 0),
                270 => IVec3::new(p.y.wrapping_neg(), p.x, 0),
                _ => p,
            });
        }
        if degrees == 0 {
            return Some(p);
        }
        let index = degrees / 60;
        if !(0..6).contains(&index) {
            return None;
        }
        let sign = if self == Self::HexFlatTop { 1. } else { -1. };
        let rotation = Vec2::from_angle((index as f32 * 60. * sign).to_radians());
        Some(Self::hex_cell(
            rotation.rotate(Self::hex_world(p).truncate()).extend(0.),
        ))
    }
    pub fn mirror(self, p: IVec3, x: bool, y: bool) -> IVec3 {
        if !x && !y {
            return p;
        }
        if self == Self::Square {
            return IVec3::new(
                if x { p.x.wrapping_neg() } else { p.x },
                if y { p.y.wrapping_neg() } else { p.y },
                p.z,
            );
        }
        let (x, y) = if self == Self::HexFlatTop {
            (y, x)
        } else {
            (x, y)
        };
        let mut world = Self::hex_world(p);
        if x {
            world.x = -world.x;
        }
        if y {
            world.y = -world.y;
        }
        Self::hex_cell(world)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NeighborKind {
    Any,
    This,
    NotThis,
}
impl NeighborKind {
    pub fn matches(self, source: TileIdentity2D, other: Option<TileIdentity2D>) -> bool {
        match self {
            Self::Any => true,
            Self::This => other == Some(source),
            Self::NotThis => other != Some(source),
        }
    }
}
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleSymmetry {
    #[default]
    Fixed,
    Rotated,
    MirrorX,
    MirrorY,
    MirrorXY,
    RotatedMirror,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct RandomRuleTransform2D {
    pub symmetry: RuleSymmetry,
    pub scale: f32,
}
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct RuleSprite2D {
    pub uv: [f32; 4],
    #[serde(default)]
    pub binding: super::TileSpriteBinding2D,
}
impl RandomRuleTransform2D {
    fn pose(
        self,
        grid: RuleGrid,
        position: [i32; 3],
        original: (i32, bool, bool),
    ) -> (i32, bool, bool) {
        let value = Tilemap2D::perlin_value(position, self.scale, 200_000.);
        let (angle, x, y) = original;
        let flip = !(value < 0.5);
        match self.symmetry {
            RuleSymmetry::Fixed => original,
            RuleSymmetry::MirrorX => (angle, x ^ flip, y),
            RuleSymmetry::MirrorY => (angle, x, y ^ flip),
            RuleSymmetry::MirrorXY => (angle, x ^ !((value - 0.5).abs() > 0.25), y ^ flip),
            RuleSymmetry::Rotated | RuleSymmetry::RotatedMirror => {
                let count = if grid == RuleGrid::Square { 4 } else { 6 };
                let step = (value * count as f32).floor() as i32;
                (
                    step.clamp(0, count - 1) * (360 / count),
                    self.symmetry == RuleSymmetry::RotatedMirror && flip,
                    false,
                )
            }
        }
    }

    pub fn apply(
        self,
        grid: RuleGrid,
        position: [i32; 3],
        original: glam::Affine2,
    ) -> glam::Affine2 {
        let (angle, x, y) = self.pose(grid, position, (0, false, false));
        let matrix = glam::Affine2::from_scale_angle_translation(
            Vec2::new(if x { -1. } else { 1. }, if y { -1. } else { 1. }),
            -(angle as f32).to_radians(),
            Vec2::ZERO,
        );
        match self.symmetry {
            RuleSymmetry::Rotated | RuleSymmetry::RotatedMirror => matrix,
            _ => original * matrix,
        }
    }
}
/// Select a sprite from the authored list, including an explicitly empty list.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleSpriteMode2D { Single, Random }

#[derive(Clone, Default, Debug, PartialEq, Serialize, Deserialize)]
pub struct TileNeighborhood2D {
    /// Use the rule's compact neighbor masks with these output settings.
    #[serde(default)]
    pub use_rule_masks: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub random_sprites: Vec<RuleSprite2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite_mode: Option<RuleSpriteMode2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub animation: Option<super::RuleAnimation2D>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub random_transform: Option<RandomRuleTransform2D>,
    pub grid: RuleGrid,
    pub symmetry: RuleSymmetry,
    pub neighbors: Vec<(IVec3, NeighborKind)>,
}
impl TileNeighborhood2D {
    fn random_output(&self) -> bool {
        self.animation.is_none() && self.sprite_mode != Some(RuleSpriteMode2D::Single)
    }

    pub(super) fn authored_transform(&self) -> Option<RandomRuleTransform2D> {
        self.random_transform.filter(|_| self.random_output())
    }

    pub(super) fn output_tile(&self, cell: [i32; 2], mut tile: super::Tile2D) -> Option<super::Tile2D> {
        let sprite = if let Some(animation) = &self.animation {
            *animation.frames.first()?
        } else if self.sprite_mode.is_some() || !self.random_sprites.is_empty() {
            let index = if self.sprite_mode == Some(RuleSpriteMode2D::Single) { 0 } else {
                let scale = self.random_transform.map_or(0.5, |r| r.scale);
                let noise = Tilemap2D::perlin_value([cell[0], cell[1], 0], scale, 100_000.);
                let count = self.random_sprites.len();
                ((noise * count as f32).floor() as usize).min(count.saturating_sub(1))
            };
            Some(*self.random_sprites.get(index)?)
        } else {
            return Some(tile);
        };
        tile.sprite_binding = sprite.map_or(super::TileSpriteBinding2D::None, |s| s.binding);
        if let Some(sprite) = sprite { tile.uv = sprite.uv; }
        Some(tile)
    }
    pub(super) fn output_pose(
        &self,
        cell: [i32; 2],
        matched: (i32, bool, bool),
    ) -> (i32, bool, bool) {
        self.authored_transform().map_or(matched, |r| {
            r.pose(self.grid, [cell[0], cell[1], 0], matched)
        })
    }

    pub fn matches_pose(
        &self,
        map: &Tilemap2D,
        cell: [i32; 2],
        rotation: i32,
        mirror_x: bool,
        mirror_y: bool,
    ) -> bool {
        let Some(source) = map.rule_matching_identity(cell) else {
            return false;
        };
        self.matches_pose_for(map,cell,source,rotation,mirror_x,mirror_y)
    }

    fn matches_pose_for(&self, map: &Tilemap2D, cell:[i32;2],source:TileIdentity2D,rotation:i32,mirror_x:bool,mirror_y:bool) -> bool {
        self.neighbors.iter().all(|&(offset, kind)| {
            let Some(delta) = self
                .grid
                .rotate(self.grid.mirror(offset, mirror_x, mirror_y), rotation)
            else {
                return false;
            };
            let at = self.grid.offset(IVec3::new(cell[0], cell[1], 0), delta);
            kind.matches(
                source,
                if at.z == 0 {
                    map.rule_matching_identity([at.x, at.y])
                } else {
                    None
                },
            )
        })
    }
    /// Ordered positions in RuleTile's refresh cache. RotatedMirror adds its mirrored
    /// positions inside the rotation loop, starting at one rotation step.
    pub(super) fn append_refresh_offsets(&self, offsets: &mut indexmap::IndexSet<[i32;3]>) {
        let step=if self.grid == RuleGrid::Square {90} else {60};
        for &(position, _) in &self.neighbors {
            offsets.insert(position.to_array());
            match self.symmetry {
                RuleSymmetry::Rotated | RuleSymmetry::RotatedMirror => {
                    for angle in (step..360).step_by(step as usize) {
                        if let Some(p)=self.grid.rotate(position,angle) { offsets.insert(p.to_array()); }
                        if self.symmetry == RuleSymmetry::RotatedMirror {
                            let mirror=self.grid.mirror(position,true,false);
                            if let Some(p)=self.grid.rotate(mirror,angle) { offsets.insert(p.to_array()); }
                        }
                    }
                }
                RuleSymmetry::MirrorXY | RuleSymmetry::MirrorX | RuleSymmetry::MirrorY => {
                    for (_,x,y) in self.poses().skip(1) {
                        offsets.insert(self.grid.mirror(position,x,y).to_array());
                    }
                }
                RuleSymmetry::Fixed=>{}
            }
        }
    }

    pub fn neighbor_offsets(&self) -> std::collections::BTreeSet<[i32; 3]> {
        let mut offsets=indexmap::IndexSet::new();
        self.append_refresh_offsets(&mut offsets);
        offsets.into_iter().collect()
    }

    pub(super) fn matching_neighbor_offsets(&self) -> std::collections::BTreeSet<[i32;3]> {
        let mut offsets = std::collections::BTreeSet::new();
        for (rotation, x, y) in self.poses() {
            for &(offset, _) in &self.neighbors {
                if let Some(p) = self.grid.rotate(self.grid.mirror(offset, x, y), rotation) {
                    offsets.insert(p.to_array());
                }
            }
        }
        offsets
    }
    pub fn matching_pose(&self, map: &Tilemap2D, cell: [i32; 2]) -> Option<(i32, bool, bool)> {
        self.matching_pose_for(map,cell,map.rule_matching_identity(cell)?)
    }

    pub(super) fn matching_pose_for(&self, map:&Tilemap2D, cell:[i32;2], source:TileIdentity2D) -> Option<(i32,bool,bool)> {
        self.poses().find(|&(angle,x,y)| self.matches_pose_for(map,cell,source,angle,x,y))
    }
    fn poses(&self) -> impl Iterator<Item = (i32, bool, bool)> {
        let rotations = matches!(
            self.symmetry,
            RuleSymmetry::Rotated | RuleSymmetry::RotatedMirror
        );
        let step = if self.grid == RuleGrid::Square {
            90
        } else {
            60
        };
        let flips: &[(bool, bool)] = match self.symmetry {
            RuleSymmetry::MirrorX | RuleSymmetry::RotatedMirror => &[(false, false), (true, false)],
            RuleSymmetry::MirrorY => &[(false, false), (false, true)],
            RuleSymmetry::MirrorXY => &[(false, false), (true, true), (true, false), (false, true)],
            _ => &[(false, false)],
        };
        (0..if rotations { 360 } else { 1 })
            .step_by(step)
            .flat_map(move |angle| flips.iter().map(move |&(x, y)| (angle, x, y)))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn random_rule_mirrors_compose_with_the_match_and_rotations_replace_it() {
        let original = glam::Affine2::from_translation(Vec2::new(8., 3.));
        let cell = [-123, 34, 20];
        let r = |symmetry| RandomRuleTransform2D {symmetry, scale:0.};
        assert_eq!(Tilemap2D::perlin_value(cell,0.,200_000.), 0.46527308);
        assert_eq!(r(RuleSymmetry::MirrorXY).apply(RuleGrid::Square,cell,original),
            original * glam::Affine2::from_scale(Vec2::new(-1.,1.)));
        assert!(r(RuleSymmetry::Rotated).apply(RuleGrid::Square,cell,original)
            .transform_point2(Vec2::X).abs_diff_eq(-Vec2::Y,1e-6));
        assert!(r(RuleSymmetry::RotatedMirror).apply(RuleGrid::HexFlatTop,cell,original)
            .transform_point2(Vec2::X).abs_diff_eq(Vec2::from_angle(-120f32.to_radians()),1e-6));
    }
    #[test]
    fn hex_rule_lattice_roundtrips_and_rule_pose_selects_drawn_tile() -> anyhow::Result<()> {
        for grid in [RuleGrid::HexFlatTop, RuleGrid::HexPointTop] {
            for y in -4..4 {
                let p = IVec3::new(-3, y, 0);
                let offset = IVec3::new(-2, 1, 0);
                assert_eq!(RuleGrid::hex_cell(RuleGrid::hex_world(p)), p);
                assert_eq!(grid.reverse_offset(grid.offset(p, offset), offset), p);
                assert_eq!(grid.rotate(grid.rotate(p, 60).unwrap(), 300), Some(p));
                assert_eq!(grid.mirror(grid.mirror(p, true, false), true, false), p);
            }
        }
        let mut map = Tilemap2D::default();
        let tile = super::super::Tile2D {
            rule: Some(1),
            ..Default::default()
        }
        .with_new_asset_id()?;
        let variant = super::super::Tile2D {
            uv: [0., 0., 1., 1.],
            rule: None,
            ..tile
        };
        map.set_tile([0, 0], Some(tile))?;
        map.set_tile([0, -2], Some(tile))?;
        let rule = TileNeighborhood2D {
            neighbors: vec![(IVec3::X * 2, NeighborKind::This)],
            symmetry: RuleSymmetry::Rotated,
            ..Default::default()
        };
        assert_eq!(rule.matching_pose(&map, [0, 0]), Some((90, false, false)));
        map.neighborhoods.insert((1, 0), rule);
        map.rules.insert(
            1,
            vec![super::super::TileRule2D {
                requires: 0,
                excludes: 0,
                variant,
            }],
        );
        map.validate()?;
        assert!(map
            .cell_visual_matrix(Default::default(), [0, 0])
            .transform_vector2(Vec2::X)
            .abs_diff_eq(-Vec2::Y, 1e-5));
        assert_eq!(map.rendered_tile(Default::default(), [0, 0]), Some(variant));
        {
            let pattern = map.neighborhoods.get_mut(&(1,0)).unwrap();
            pattern.random_transform = Some(RandomRuleTransform2D {symmetry:RuleSymmetry::Fixed,scale:0.});
            pattern.random_sprites = (0..4).map(|i| RuleSprite2D {
                uv:[i as f32 * 0.25, 0., (i+1) as f32 * 0.25, 1.],
                binding:super::super::TileSpriteBinding2D::Atlas,
            }).collect();
        }
        assert_eq!(map.rendered_tile(Default::default(), [0, 0]).unwrap().uv,[0.25,0.,0.5,1.]);
        let saved:Tilemap2D=ron::from_str(&ron::to_string(&map)?)?;
        assert_eq!(saved.rendered_tile(Default::default(), [0, 0]),map.rendered_tile(Default::default(), [0, 0]));
        map.set_tile([0, -2], None)?;
        assert_eq!(map.rendered_tile(Default::default(), [0, 0]), Some(tile));
        Ok(())
    }
}
