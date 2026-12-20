use super::*;
use crate::components::PolygonCollider2D;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TileFlags2D {
    pub lock_color: bool,
    pub lock_transform: bool,
    pub instantiate_runtime_only: bool,
    pub keep_game_object_runtime_only: bool,
}
impl TileFlags2D {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
    pub fn add(&mut self, other: Self) {
        self.lock_color |= other.lock_color;
        self.lock_transform |= other.lock_transform;
        self.instantiate_runtime_only |= other.instantiate_runtime_only;
        self.keep_game_object_runtime_only |= other.keep_game_object_runtime_only;
    }
    pub fn remove(&mut self, other: Self) {
        self.lock_color &= !other.lock_color;
        self.lock_transform &= !other.lock_transform;
        self.instantiate_runtime_only &= !other.instantiate_runtime_only;
        self.keep_game_object_runtime_only &= !other.keep_game_object_runtime_only;
    }
}
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
pub enum TileColliderType2D {
    None,
    Sprite,
    #[default]
    Grid,
}
impl TileColliderType2D {
    pub(super) fn is_grid(&self) -> bool {
        *self == Self::Grid
    }
    pub(super) fn collision(self) -> &'static TileCollision2D {
        match self {
            Self::None => &TileCollision2D::None,
            Self::Grid => &TileCollision2D::Grid,
            Self::Sprite => &TileCollision2D::SpriteAsset,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum TileCollision2D {
    None,
    #[default]
    Grid,
    Sprite(Vec<PolygonCollider2D>),
    SpriteAsset,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TileCellOptions2D {
    pub flags: TileFlags2D,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tint_override: Option<[f32; 4]>,
    pub offset: Vec2,
    pub radians: f32,
    pub scale: Vec2,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_matrix: Option<glam::Mat4>,
    pub collider: TileCollision2D,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collider_override: Option<TileColliderType2D>,
}
impl Default for TileCellOptions2D {
    fn default() -> Self {
        Self {
            flags: Default::default(),
            tint_override: None,
            offset: Vec2::ZERO,
            radians: 0.,
            scale: Vec2::ONE,
            full_matrix: None,
            collider: Default::default(),
            collider_override: None,
        }
    }
}
pub(super) fn embed(matrix: glam::Affine2) -> glam::Mat4 {
    glam::Mat4::from_cols(
        matrix.matrix2.x_axis.extend(0.).extend(0.),
        matrix.matrix2.y_axis.extend(0.).extend(0.),
        glam::Vec4::Z,
        matrix.translation.extend(0.).extend(1.),
    )
}
pub(super) fn planar(matrix: glam::Mat4) -> glam::Affine2 {
    glam::Affine2::from_cols(
        matrix.x_axis.truncate().truncate(),
        matrix.y_axis.truncate().truncate(),
        matrix.w_axis.truncate().truncate(),
    )
}
impl TileCellOptions2D {
    pub fn matrix(&self) -> glam::Affine2 {
        self.full_matrix.map_or_else(
            || glam::Affine2::from_scale_angle_translation(self.scale, self.radians, self.offset),
            planar,
        )
    }
    pub fn matrix4(&self) -> glam::Mat4 {
        self.full_matrix.unwrap_or_else(|| embed(self.matrix()))
    }
    pub(super) fn set_matrix4(&mut self, value: glam::Mat4) {
        let local = planar(value);
        let x = local.matrix2.x_axis;
        let y = local.matrix2.y_axis;
        self.offset = local.translation;
        self.radians = x.y.atan2(x.x);
        self.scale = Vec2::new(x.length(), y.length().copysign(x.perp_dot(y)));
        self.full_matrix = (value != glam::Mat4::IDENTITY).then_some(value);
    }
    pub(super) fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.tint_override
                .is_none_or(|c| c.iter().all(|v| v.is_finite()))
                && self.offset.is_finite()
                && self.radians.is_finite()
                && self.scale.is_finite()
                && self.full_matrix.map_or_else(
                    || self.scale.abs().min_element() > 1e-6,
                    |basis| basis.is_finite()
                ),
            "Invalid cell transform"
        );
        if let TileCollision2D::Sprite(paths) = &self.collider {
            for p in paths {
                p.validate()?;
            }
        }
        Ok(())
    }
}
fn sprite_physics_key(sprite: neighborhood::RuleSprite2D) -> Option<(Option<[u8; 16]>, [u32; 4])> {
    match sprite.binding {
        TileSpriteBinding2D::None => None,
        TileSpriteBinding2D::Asset(id) => Some((Some(id), [0; 4])),
        TileSpriteBinding2D::Atlas => Some((
            None,
            sprite.uv.map(|v| if v == 0. { 0 } else { v.to_bits() }),
        )),
    }
}
impl Tilemap2D {
    /// Bind an authored sprite's local physics outlines to its tile sprite reference.
    pub fn set_sprite_physics(
        &mut self,
        sprite: neighborhood::RuleSprite2D,
        paths: Vec<PolygonCollider2D>,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            Tile2D {
                uv: sprite.uv,
                ..Default::default()
            }
            .valid(),
            "Invalid sprite UV rectangle"
        );
        let key =
            sprite_physics_key(sprite).ok_or_else(|| anyhow::anyhow!("Expected a tile sprite"))?;
        for path in &paths {
            path.validate()?;
        }
        if paths.is_empty() {
            self.sprite_physics.remove(&key);
        } else {
            self.sprite_physics.insert(key, paths);
        }
        Ok(())
    }
    pub fn bind_runtime_sprite_physics(
        &mut self,
        sprite: neighborhood::RuleSprite2D,
        asset: &crate::assets::runtime_sprite::RuntimeSprite2D,
    ) -> anyhow::Result<()> {
        let mut paths: Vec<_> = (0..asset.physics_shape_count())
            .filter_map(|i| asset.physics_shape(i))
            .map(|points| PolygonCollider2D {
                points: points.to_vec(),
                ..Default::default()
            })
            .collect();
        if paths.is_empty() {
            if let Some(mesh) = &asset.geometry {
                paths.extend(mesh.iter().map(|piece| {
                    PolygonCollider2D {
                        points: piece
                            .iter()
                            .map(|point| (*point - asset.sprite.pivot) * asset.sprite.size)
                            .collect(),
                        ..Default::default()
                    }
                }));
            } else {
                let (min, max) = asset.sprite.local_bounds();
                paths.push(PolygonCollider2D {
                    points: vec![min, Vec2::new(max.x, min.y), max, Vec2::new(min.x, max.y)],
                    ..Default::default()
                });
            }
        }
        self.set_sprite_physics(sprite, paths)
    }
    pub(super) fn sprite_collider_paths(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
    ) -> std::borrow::Cow<'_, [PolygonCollider2D]> {
        use std::borrow::Cow;
        let Some(tile) = self.get_tile(cell) else {
            return Cow::Borrowed(&[]);
        };
        let base = self.scripted_visual(cell, tile, self.tile_variant(grid, cell, tile).0);
        let animation = self.cell_animation(cell).filter(|clip| clip.flags.contains(TileAnimationFlags::UPDATE_PHYSICS));
        let sampled = self.sample_rule_sprite(cell, base, animation);
        let sprite = neighborhood::RuleSprite2D { binding: sampled.sprite_binding, uv: sampled.uv };
        let Some(key) = sprite_physics_key(sprite) else {
            return Cow::Borrowed(&[]);
        };
        if let Some(paths) = self.sprite_physics.get(&key) {
            return Cow::Borrowed(paths);
        }
        let half = grid.cell_size * 0.5;
        Cow::Owned(vec![PolygonCollider2D {
            points: vec![
                -half,
                Vec2::new(half.x, -half.y),
                half,
                Vec2::new(-half.x, half.y),
            ],
            ..Default::default()
        }])
    }
    pub(super) fn default_tile_flags(&self, tile:Tile2D) -> TileFlags2D {
        if tile.rule.is_some() && !self.has_script_for(tile) {
            TileFlags2D {lock_transform:true,..Default::default()}
        } else { tile.flags }
    }

    pub(super) fn authored_collider(&self, cell: [i32; 2]) -> &TileCollision2D {
        self.authored_collider_on_grid(self.tile_scripts.rule_grid.unwrap_or_default(),cell)
    }
    fn authored_collider_on_grid(&self,grid:Grid2D,cell:[i32;2]) -> &TileCollision2D {
        self.script_collider(cell).unwrap_or_else(|| {
            self.get_tile(cell).map_or(&TileCollision2D::None, |tile| {
                self.rule_output_asset(grid,cell,tile).collider_type.collision()
            })
        })
    }
    pub(super) fn effective_collider(&self, cell: [i32; 2]) -> &TileCollision2D {
        self.effective_collider_on_grid(self.tile_scripts.rule_grid.unwrap_or_default(),cell)
    }
    pub(super) fn effective_collider_on_grid(&self,grid:Grid2D,cell:[i32;2]) -> &TileCollision2D {
        self.options.get(&cell).map_or_else(
            || self.authored_collider_on_grid(grid,cell),
            |o| {
                o.collider_override.map_or(&o.collider, |kind| {
                    if kind == TileColliderType2D::Sprite
                        && matches!(o.collider, TileCollision2D::Sprite(_))
                    {
                        &o.collider
                    } else {
                        kind.collision()
                    }
                })
            },
        )
    }
    pub fn get_collider_type(&self, cell: [i32; 2]) -> TileColliderType2D {
        if self.get_tile(cell).is_none() {
            return TileColliderType2D::None;
        }
        match self.effective_collider(cell) {
            TileCollision2D::None => TileColliderType2D::None,
            TileCollision2D::Grid => TileColliderType2D::Grid,
            TileCollision2D::SpriteAsset | TileCollision2D::Sprite(_) => TileColliderType2D::Sprite,
        }
    }
    pub fn set_collider_type(
        &mut self,
        cell: [i32; 2],
        kind: TileColliderType2D,
    ) -> anyhow::Result<bool> {
        if self.get_tile(cell).is_none() || self.get_collider_type(cell) == kind {
            return Ok(false);
        }
        let mut options = self.cell_options(cell);
        options.collider_override = Some(kind);
        self.set_cell_options(cell, options)?;
        Ok(true)
    }
    pub fn cell_options(&self, cell: [i32; 2]) -> TileCellOptions2D {
        self.options
            .get(&cell)
            .cloned()
            .unwrap_or_else(|| self.authored_options(cell))
    }
    pub(super) fn authored_options(&self, cell: [i32; 2]) -> TileCellOptions2D {
        let mut options = TileCellOptions2D {
            flags: self
                .get_tile(cell)
                .map(|mut t| { t.flags=self.default_tile_flags(t); self.scripted_visual(cell,t,t).flags })
                .unwrap_or_default(),
            collider: self.authored_collider(cell).clone(),
            ..Default::default()
        };
        if let Some(matrix) = self.script_transform(cell) {
            options.set_matrix4(matrix);
        }
        options
    }
    pub fn tile_flags(&self, cell: [i32; 2]) -> TileFlags2D {
        self.options
            .get(&cell)
            .map(|o| o.flags)
            .or_else(|| {
                self.get_tile(cell)
                    .map(|mut t| { t.flags=self.default_tile_flags(t); self.scripted_visual(cell,t,t).flags })
            })
            .unwrap_or_default()
    }
    pub fn set_tile_flags(&mut self, cell: [i32; 2], flags: TileFlags2D) -> anyhow::Result<()> {
        if self.get_tile(cell).is_some() {
            let mut options = self.cell_options(cell);
            options.flags = flags;
            self.set_cell_options(cell, options)?;
        }
        Ok(())
    }
    pub fn add_tile_flags(&mut self, cell: [i32; 2], flags: TileFlags2D) -> anyhow::Result<()> {
        let mut current = self.tile_flags(cell);
        current.add(flags);
        self.set_tile_flags(cell, current)
    }
    pub fn remove_tile_flags(&mut self, cell: [i32; 2], flags: TileFlags2D) -> anyhow::Result<()> {
        let mut current = self.tile_flags(cell);
        current.remove(flags);
        self.set_tile_flags(cell, current)
    }
    pub fn set_cell_options(
        &mut self,
        cell: [i32; 2],
        options: TileCellOptions2D,
    ) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.chunks.is_empty() && self.cells.contains_key(&cell),
            "Expected an embedded tile"
        );
        options.validate()?;
        if options == self.authored_options(cell) {
            self.options.remove(&cell);
        } else {
            self.options.insert(cell, options);
        }
        Ok(())
    }
    pub fn set_tile_matrix(
        &mut self,
        cell: [i32; 2],
        matrix: glam::Affine2,
    ) -> anyhow::Result<bool> {
        self.set_tile_matrix4(cell, embed(matrix))
    }
    pub fn set_tile_matrix4(&mut self, cell: [i32; 2], matrix: glam::Mat4) -> anyhow::Result<bool> {
        if self.get_tile(cell).is_none() || self.tile_flags(cell).lock_transform {
            return Ok(false);
        }
        let mut options = self.cell_options(cell);
        options.set_matrix4(matrix);
        self.set_cell_options(cell, options)?;
        Ok(true)
    }
    pub fn set_tile_transform(
        &mut self,
        cell: [i32; 2],
        offset: Vec2,
        radians: f32,
        scale: Vec2,
    ) -> anyhow::Result<bool> {
        let mut options = self.cell_options(cell);
        if options.flags.lock_transform {
            return Ok(false);
        }
        options.full_matrix = None;
        options.offset = offset;
        options.radians = radians;
        options.scale = scale;
        self.set_cell_options(cell, options)?;
        Ok(true)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn collider_kind_matches_unity_repaint_refresh_replace_trace() -> anyhow::Result<()> {
        use TileColliderType2D::{Grid, None as Empty, Sprite};
        let mut map = Tilemap2D::default();
        let p = [-3, 5];
        let mut trace = vec![map.get_collider_type(p)];
        map.set_collider_type(p, Grid)?;
        trace.push(map.get_collider_type(p));
        let tile = Tile2D::new_tile_asset()?;
        map.set_tile(p, Some(tile))?;
        trace.push(map.get_collider_type(p));
        map.set_collider_type(p, Grid)?;
        trace.push(map.get_collider_type(p));
        map = ron::from_str(&ron::to_string(&map)?)?;
        map.set_tile(p, Some(tile))?;
        trace.push(map.get_collider_type(p));
        map.refresh_tile(p);
        trace.push(map.get_collider_type(p));
        let replacement = Tile2D {
            collider_type: Empty,
            ..Tile2D::new_tile_asset()?
        };
        map.set_tile(p, Some(replacement))?;
        trace.push(map.get_collider_type(p));
        map.set_collider_type(p, Sprite)?;
        trace.push(map.get_collider_type(p));
        map.set_tile(p, None)?;
        trace.push(map.get_collider_type(p));
        assert_eq!(
            trace,
            [
                Empty, Empty, Sprite, Grid, Grid, Sprite, Empty, Sprite, Empty
            ]
        );
        Ok(())
    }

    #[test]
    fn sprite_collider_uses_bound_sprite_pivot_size_and_asset_identity() -> anyhow::Result<()> {
        use crate::assets::{
            TextureAsset,
            runtime_sprite::{RuntimeSprite2D, SpriteCreate2D},
        };
        let texture = std::sync::Arc::new(TextureAsset {
            width: 4,
            height: 2,
            rgba: vec![255; 32],
        });
        let mut settings = SpriteCreate2D::new([0, 0, 4, 2], Vec2::new(0.25, 0.5));
        settings.pixels_per_unit = 2.;
        let mut asset = RuntimeSprite2D::create(texture, settings)?;
        let mut map = Tilemap2D {
            collider: true,
            ..Default::default()
        };
        let grid = Grid2D::default();
        for index in 0..2 {
            let tile = Tile2D {
                sprite_binding: TileSpriteBinding2D::Asset([index; 16]),
                ..Tile2D::new_tile_asset()?
            };
            let cell = [index as i32, 0];
            map.set_tile(cell, Some(tile))?;
            if index == 1 {
                asset.override_physics_shapes(vec![vec![Vec2::ZERO, Vec2::X, Vec2::Y]])?;
            }
            map.bind_runtime_sprite_physics(
                neighborhood::RuleSprite2D {
                    binding: tile.sprite_binding,
                    uv: tile.uv,
                },
                &asset,
            )?;
        }
        let restored: Tilemap2D = ron::from_str(&ron::to_string(&map)?)?;
        let shapes: Vec<_> = restored.cell_contours(grid).collect();
        assert_eq!(shapes.len(), 2);
        let offset = restored.visual_center(grid, [0, 0]).truncate();
        assert_eq!(shapes[0].points[0], offset + Vec2::splat(-0.5));
        assert_eq!(shapes[0].points[2], offset + Vec2::new(1.5, 0.5));
        assert_eq!(shapes[1].points.len(), 3);
        Ok(())
    }

    #[test]
    fn tile_color_matches_unity_hdr_lock_and_refresh_trace() -> anyhow::Result<()> {
        let p = [-3, 2];
        let mut map = Tilemap2D::default();
        let mut trace = vec![map.cell_color(p)];
        let hdr = [-0.2, 0.123456, 2.4, 0.57];
        map.set_color(p, hdr)?;
        trace.push(map.cell_color(p));
        let a = Tile2D {
            tint: [0.21, 0.31, 0.41, 0.51],
            ..Tile2D::new_tile_asset()?
        };
        map.set_tile(p, Some(a))?;
        trace.push(map.cell_color(p));
        map.set_color(p, hdr)?;
        trace.push(map.cell_color(p));
        map.set_tile_flags(p, Default::default())?;
        map.set_color(p, hdr)?;
        trace.push(map.cell_color(p));
        map = ron::from_str(&ron::to_string(&map)?)?;
        map.set_tile(p, Some(a))?;
        trace.push(map.cell_color(p));
        map.refresh_tile(p);
        trace.push(map.cell_color(p));
        let mut b = Tile2D {
            flags: Default::default(),
            tint: [0.11, 0.22, 0.33, 0.44],
            ..Tile2D::new_tile_asset()?
        };
        map.set_tile(p, Some(b))?;
        trace.push(map.cell_color(p));
        map.set_color(p, hdr)?;
        trace.push(map.cell_color(p));
        map.refresh_all_tiles();
        trace.push(map.cell_color(p));
        b.sprite_binding = TileSpriteBinding2D::Atlas;
        map.set_tile(p, Some(b))?;
        map.refresh_tile(p);
        trace.push(map.cell_color(p));
        map.set_color(p, hdr)?;
        trace.push(map.cell_color(p));
        map.refresh_tile(p);
        trace.push(map.cell_color(p));
        map.set_tile(p, None)?;
        trace.push(map.cell_color(p));
        let expected: Vec<[f32; 4]> = include_str!("testdata/unity_tile_color.txt")
            .lines()
            .map(|line| {
                let mut fields = line.split_whitespace().skip(1);
                std::array::from_fn(|_| fields.next().unwrap().parse().unwrap())
            })
            .collect();
        assert_eq!(trace, expected);
        let authored = Tile2D { tint: hdr, ..a };
        map.set_tile(p, Some(authored))?;
        map.validate()?;
        assert_eq!(map.cell_color(p), hdr);
        Ok(())
    }

    #[test]
    fn tile_replacement_color_matches_all_unity_sprite_and_lock_combinations() -> anyhow::Result<()>
    {
        for line in include_str!("testdata/unity_tile_color_swap.txt").lines() {
            let mut fields = line.split_whitespace();
            let mut flags = fields
                .next()
                .unwrap()
                .split('_')
                .skip(1)
                .map(|s| s == "True");
            let mut binding = || {
                if flags.next().unwrap() {
                    TileSpriteBinding2D::Atlas
                } else {
                    TileSpriteBinding2D::None
                }
            };
            let a = Tile2D {
                sprite_binding: binding(),
                tint: [1., 0., 0., 1.],
                flags: Default::default(),
                ..Tile2D::new_tile_asset()?
            };
            let b = Tile2D {
                sprite_binding: binding(),
                tint: [0., 1., 0., 1.],
                flags: TileFlags2D {
                    lock_color: flags.next().unwrap(),
                    ..Default::default()
                },
                ..Tile2D::new_tile_asset()?
            };
            let mut map = Tilemap2D::default();
            let p = [0, 0];
            map.set_tile(p, Some(a))?;
            map.set_color(p, [0., 0., 1., 1.])?;
            map.set_tile(p, Some(b))?;
            let expected: [f32; 4] =
                std::array::from_fn(|_| fields.next().unwrap().parse().unwrap());
            assert_eq!(map.cell_color(p), expected, "{line}");
        }
        Ok(())
    }

    #[test]
    fn full_matrix_respects_empty_cells_locks_and_scene_roundtrip() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let cell = [0, 0];
        let mut transform = glam::Mat4::IDENTITY;
        transform.w_axis.z = 7.;
        transform.x_axis.w = 0.25;
        assert!(!map.set_tile_matrix4(cell, transform)?);
        let mut tile = Tile2D::new_tile_asset()?;
        tile.flags.lock_transform = true;
        map.set_tile(cell, Some(tile))?;
        assert!(!map.set_tile_matrix4(cell, transform)?);
        map.set_tile_flags(cell, Default::default())?;
        assert!(map.set_tile_matrix4(cell, transform)?);
        let mut saved: Tilemap2D = ron::from_str(&ron::to_string(&map)?)?;
        assert_eq!(
            saved.cell_visual_matrix4(Default::default(), cell),
            transform
        );
        saved.set_tile(cell, None)?;
        assert_eq!(
            saved.cell_visual_matrix4(Default::default(), cell),
            glam::Mat4::IDENTITY
        );
        saved.set_tile(cell, Some(tile))?;
        assert_eq!(
            saved.cell_visual_matrix4(Default::default(), cell),
            glam::Mat4::IDENTITY
        );
        Ok(())
    }

    #[test]
    fn tile_flags_inherit_asset_defaults_and_empty_cells_ignore_writes() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let c = [3, 4];
        let keep = TileFlags2D {
            keep_game_object_runtime_only: true,
            ..Default::default()
        };
        map.set_tile_flags(c, keep)?;
        assert!(map.tile_flags(c).is_empty());
        map.set_tile(c, Some(Tile2D::new_tile_asset()?))?;
        assert!(map.tile_flags(c).lock_color);
        assert!(!map.set_color(c, [0.; 4])?);
        map.add_tile_flags(c, keep)?;
        assert!(map.tile_flags(c).lock_color && map.tile_flags(c).keep_game_object_runtime_only);
        map.remove_tile_flags(c, keep)?;
        assert!(map.tile_flags(c).lock_color && !map.tile_flags(c).keep_game_object_runtime_only);
        map.set_tile_flags(c, Default::default())?;
        assert!(map.set_color(c, [0.; 4])?);
        let painted = map.get_tile(c).unwrap();
        map.set_tile(c, Some(painted))?;
        assert!(map.tile_flags(c).is_empty());
        map.set_tile(c, Some(Tile2D::new_tile_asset()?))?;
        assert!(map.tile_flags(c).lock_color);
        map.set_tile(c, None)?;
        assert!(map.tile_flags(c).is_empty());
        Ok(())
    }
    #[test]
    fn cell_transform_updates_draw_and_collision_and_respects_locks() -> anyhow::Result<()> {
        let mut m = Tilemap2D {
            collider: true,
            ..Default::default()
        };
        let c = [0, 0];
        let grid = Grid2D::default();
        m.set_tile(c, Some(Default::default()))?;
        m.set_tile_transform(c, Vec2::X, 0., Vec2::splat(2.))?;
        let (t, _) = m.sprites(grid, Default::default()).next().unwrap();
        assert_eq!(t.position.truncate(), grid.center(c) + Vec2::X);
        assert_eq!(m.obstacles(grid, Default::default()).count(), 0);
        let contour = m.cell_contours(grid).next().unwrap();
        assert_eq!(contour.points[0], grid.center(c) + Vec2::X - Vec2::ONE);
        let mut options = m.cell_options(c);
        let triangle = vec![Vec2::ZERO, Vec2::X, Vec2::Y];
        let other: Vec<_> = triangle.iter().map(|p| *p + Vec2::splat(2.)).collect();
        options.collider = TileCollision2D::Sprite(vec![PolygonCollider2D {
            points: triangle,
            extra_paths: vec![other],
            no_paths: false,
        }]);
        m.set_cell_options(c, options.clone())?;
        let shape = m.cell_contours(grid).next().unwrap();
        assert_eq!(
            shape.extra_paths[0][0],
            grid.center(c) + Vec2::X + Vec2::splat(4.)
        );
        options.flags = TileFlags2D {
            lock_transform: true,
            lock_color: true,
            ..Default::default()
        };
        options.collider = TileCollision2D::None;
        m.set_cell_options(c, options)?;
        assert!(!m.set_tile_transform(c, Vec2::ZERO, 0., Vec2::ONE)?);
        assert!(!m.set_color(c, [0.; 4])?);
        assert_eq!(m.cell_contours(grid).count(), 0);
        Ok(())
    }
}
