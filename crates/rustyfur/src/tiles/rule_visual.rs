use super::{
    cell_options::embed, prefab_instances::rule_transform, script::TileVisualData2D, Grid2D,
    Tile2D, TileFlags2D, TileRule2D, Tilemap2D,
};
use glam::Mat4;

impl Tilemap2D {
    pub(super) fn rule_output(&self, cell: [i32; 2], id: u16, index: usize) -> Option<Tile2D> {
        let variant = self.rules[&id][index].variant;
        if let Some(replacement) = self.overrides.rule(id, index) {
            return Some(replacement);
        }
        self.neighborhoods
            .get(&(id, index))
            .map_or(Some(variant), |p| p.output_tile(cell, variant))
    }

    pub(super) fn rule_output_asset(&self, grid: Grid2D, cell: [i32; 2], source: Tile2D) -> Tile2D {
        let Some((id, index)) = source
            .rule
            .and_then(|id| self.matched_rule(grid, cell, id).map(|(i, _)| (id, i)))
        else {
            return source;
        };
        if self.rule_output(cell, id, index).is_none() {
            return source;
        }
        self.overrides
            .rule(id, index)
            .unwrap_or(self.rules[&id][index].variant)
    }

    fn default_rule_visual(&self, source: Tile2D, data: &mut TileVisualData2D) {
        data.sprite_binding = source.sprite_binding;
        data.uv = source.uv;
        data.collider = source.collider_type.collision().clone();
        data.prefab = self.tile_prefabs.get(&source.identity()).cloned();
        data.flags = TileFlags2D {
            lock_transform: true,
            ..Default::default()
        };
        data.transform = Mat4::IDENTITY;
    }

    fn matched_rule_visual(
        &self,
        cell: [i32; 2],
        id: u16,
        index: usize,
        mut matrix: Mat4,
        data: &mut TileVisualData2D,
    ) -> anyhow::Result<()> {
        let result = self
            .rule_output(cell, id, index)
            .ok_or_else(|| anyhow::anyhow!("Matched rule has no sprite at the selected index"))?;
        if let Some(pattern) = self.neighborhoods.get(&(id, index)) {
            if let Some(transform) = pattern.authored_transform() {
                let random = embed(transform.apply(
                    pattern.grid,
                    [cell[0], cell[1], 0],
                    glam::Affine2::IDENTITY,
                ));
                matrix = match transform.symmetry {
                    super::neighborhood::RuleSymmetry::Rotated
                    | super::neighborhood::RuleSymmetry::RotatedMirror => random,
                    _ => matrix * random,
                };
            }
        }
        data.transform = matrix;
        data.sprite_binding = result.sprite_binding;
        data.uv = result.uv;
        data.collider = result.collider_type.collision().clone();
        let authored = self
            .overrides
            .rule(id, index)
            .unwrap_or(self.rules[&id][index].variant);
        data.prefab = self.tile_prefabs.get(&authored.identity()).cloned();
        Ok(())
    }

    /// Evaluate a RuleTile at a grid position using the map's mask or neighbourhood matcher.
    pub fn rule_visual_data(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        source: Tile2D,
        data: &mut TileVisualData2D,
    ) -> anyhow::Result<()> {
        self.rule_visual_data_for(grid, cell, source, Some(source.identity()), data)
    }

    pub(super) fn rule_visual_data_for(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        source: Tile2D,
        identity: Option<super::identity::TileIdentity2D>,
        data: &mut TileVisualData2D,
    ) -> anyhow::Result<()> {
        self.default_rule_visual(source, data);
        if let Some(id) = source.rule {
            if let Some((index, pose)) = self.matched_rule_for(grid, cell, id, identity, |_| true) {
                self.matched_rule_visual(cell, id, index, embed(rule_transform(pose)), data)?;
            }
        }
        Ok(())
    }

    /// Each candidate receives the same mutable matrix, including changes made by a rejected candidate.
    pub fn rule_visual_data_with_matcher(
        &self,
        cell: [i32; 2],
        source: Tile2D,
        data: &mut TileVisualData2D,
        mut matches: impl FnMut(&TileRule2D, &mut Mat4) -> bool,
    ) -> anyhow::Result<()> {
        self.default_rule_visual(source, data);
        let Some(id) = source.rule else { return Ok(()) };
        let Some(rules) = self.rules.get(&id) else {
            return Ok(());
        };
        let mut transform = Mat4::IDENTITY;
        if let Some(index) = rules.iter().position(|rule| matches(rule, &mut transform)) {
            self.matched_rule_visual(cell, id, index, transform, data)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::{
        neighborhood::{
            RandomRuleTransform2D, RuleSprite2D, RuleSpriteMode2D, RuleSymmetry, TileNeighborhood2D,
        },
        RuleAnimation2D, TileColliderType2D, TileCollision2D, TileSpriteBinding2D,
    };
    fn sprite(c: u8) -> RuleSprite2D {
        RuleSprite2D {
            binding: TileSpriteBinding2D::Asset([c; 16]),
            uv: [0., 0., 1., 1.],
        }
    }
    fn input() -> TileVisualData2D {
        TileVisualData2D {
            prefab: Some("old".into()),
            sprite_binding: TileSpriteBinding2D::None,
            uv: [0.; 4],
            tint: [0., 1., 0., 1.],
            flags: TileFlags2D {
                lock_color: true,
                lock_transform: true,
                ..Default::default()
            },
            collider: TileCollision2D::None,
            transform: Mat4::ZERO,
        }
    }

    #[test]
    fn visual_rule_selection_matches_five_native_queries() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let base = Tile2D {
            rule: Some(2),
            sprite_binding: sprite(b'A').binding,
            ..Default::default()
        }
        .with_new_asset_id()?;
        let variant = Tile2D {
            sprite_binding: sprite(b'B').binding,
            collider_type: TileColliderType2D::Sprite,
            ..Default::default()
        }
        .with_new_asset_id()?;
        map.tile_prefabs.insert(base.identity(), "default".into());
        map.rules.insert(
            2,
            vec![
                TileRule2D {
                    variant,
                    requires: 0,
                    excludes: 0
                };
                3
            ],
        );
        let frames = vec![sprite(b'B'), sprite(b'C')];
        map.neighborhoods.insert(
            (2, 0),
            TileNeighborhood2D {
                sprite_mode: Some(RuleSpriteMode2D::Single),
                random_sprites: frames.clone(),
                ..Default::default()
            },
        );
        map.neighborhoods.insert(
            (2, 1),
            TileNeighborhood2D {
                animation: Some(RuleAnimation2D {
                    frames: frames.iter().copied().map(Some).collect(),
                    min_speed: 1.,
                    max_speed: 1.,
                }),
                ..Default::default()
            },
        );
        map.neighborhoods.insert(
            (2, 2),
            TileNeighborhood2D {
                sprite_mode: Some(RuleSpriteMode2D::Random),
                random_sprites: frames,
                random_transform: Some(RandomRuleTransform2D {
                    scale: 0.,
                    symmetry: RuleSymmetry::Fixed,
                }),
                ..Default::default()
            },
        );
        let mut rows = vec![];
        for (i, winner) in [None, Some(0), Some(1), Some(2), Some(1)]
            .into_iter()
            .enumerate()
        {
            if i == 4 {
                map.neighborhoods
                    .get_mut(&(2, 1))
                    .unwrap()
                    .animation
                    .as_mut()
                    .unwrap()
                    .frames
                    .clear();
            }
            let mut data = input();
            let mut visited = vec![];
            let result = map.rule_visual_data_with_matcher([0, 0], base, &mut data, |rule, m| {
                let idx = map.rules[&2]
                    .iter()
                    .position(|r| std::ptr::eq(r, rule))
                    .unwrap();
                visited.push(idx.to_string());
                m.w_axis.x += 2.;
                m.w_axis.y -= 3.;
                Some(idx) == winner
            });
            let TileSpriteBinding2D::Asset(id) = data.sprite_binding else {
                panic!("missing sprite")
            };
            let collider = match data.collider {
                TileCollision2D::SpriteAsset => 1,
                TileCollision2D::Grid => 2,
                _ => 0,
            };
            rows.push(format!(
                "{} [{}] {} {} {} {} {} {} {}",
                if result.is_ok() {
                    "ok"
                } else {
                    "IndexOutOfRangeException"
                },
                visited.join(","),
                char::from(id[0]),
                data.prefab.as_deref().unwrap_or("null"),
                collider,
                u8::from(data.flags.lock_color) + 2 * u8::from(data.flags.lock_transform),
                data.transform.w_axis.x,
                data.transform.w_axis.y,
                if data.tint == [0., 1., 0., 1.] {
                    "True"
                } else {
                    "False"
                }
            ));
        }
        assert_eq!(
            rows,
            include_str!("testdata/unity_rule_visual_data.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[test]
    fn direct_queries_use_the_requested_rule_identity_even_at_an_empty_cell() -> anyhow::Result<()>
    {
        use crate::tiles::neighborhood::{NeighborKind, RuleSymmetry};
        let source = Tile2D {
            rule: Some(1),
            sprite_binding: sprite(b'A').binding,
            ..Default::default()
        }
        .with_new_asset_id()?;
        let other = source.with_new_asset_id()?;
        let output = Tile2D {
            sprite_binding: sprite(b'B').binding,
            ..Default::default()
        };
        let mut map = Tilemap2D::default();
        map.rules.insert(
            1,
            vec![TileRule2D {
                variant: output,
                requires: 0,
                excludes: 0,
            }],
        );
        map.neighborhoods.insert(
            (1, 0),
            TileNeighborhood2D {
                neighbors: vec![(glam::IVec3::new(2, 1, 0), NeighborKind::This)],
                symmetry: RuleSymmetry::MirrorXY,
                ..Default::default()
            },
        );
        map.set_tile([-2, 1], Some(source))?;
        let mut data = input();
        map.rule_visual_data(Default::default(), [0, 0], source, &mut data)?;
        assert_eq!(data.sprite_binding, output.sprite_binding);
        assert_eq!(
            data.transform,
            Mat4::from_scale(glam::Vec3::new(-1., 1., 1.))
        );
        map.rule_visual_data(Default::default(), [0, 0], other, &mut data)?;
        assert_eq!(data.sprite_binding, source.sprite_binding);
        assert_eq!(data.transform, Mat4::IDENTITY);
        Ok(())
    }

    #[test]
    fn normal_cell_queries_use_matching_assets_for_sprites_colliders_and_prefabs(
    ) -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let base = Tile2D {
            rule: Some(1),
            sprite_binding: sprite(b'A').binding,
            ..Default::default()
        }
        .with_new_asset_id()?;
        let variant = Tile2D {
            sprite_binding: sprite(b'B').binding,
            collider_type: TileColliderType2D::None,
            ..Default::default()
        }
        .with_new_asset_id()?;
        map.tile_prefabs.insert(base.identity(), "A.prefab".into());
        map.tile_prefabs
            .insert(variant.identity(), "B.prefab".into());
        map.rules.insert(
            1,
            vec![TileRule2D {
                variant,
                requires: 1,
                excludes: 0,
            }],
        );
        map.set_tile([0, 0], Some(base))?;
        for (neighbor, expected, path, kind) in [
            (None, b'A', "A.prefab", TileColliderType2D::Grid),
            (Some(base), b'B', "B.prefab", TileColliderType2D::None),
        ] {
            map.set_tile([1, 0], neighbor)?;
            let mut data = input();
            map.query_tile_visual_data(Default::default(), [0, 0], &mut data)?;
            assert_eq!(data.sprite_binding, sprite(expected).binding);
            assert_eq!(data.prefab.as_deref(), Some(path));
            assert_eq!(map.object_to_instantiate([0, 0]), Some(path));
            assert_eq!(map.get_collider_type([0, 0]), kind);
            assert_eq!(
                map.get_sprite(Default::default(), [0, 0]).unwrap().binding,
                sprite(expected).binding
            );
        }
        Ok(())
    }
}
