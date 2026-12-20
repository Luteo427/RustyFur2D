use super::*;

/// A tile replacement together with its cell tint and transform.
#[derive(Clone, Copy, Debug)]
pub struct TileChange2D<M = glam::Affine2> {
    pub cell: [i32; 2],
    pub tile: Option<Tile2D>,
    pub color: [f32; 4],
    pub transform: M,
}

impl<M> TileChange2D<M> {
    /// Preserve the supplied matrix, including shear and singular axes.
    /// A missing tile requests removal when the edit is applied.
    pub fn new(cell: [i32; 2], tile: Option<Tile2D>, color: [f32; 4], transform: M) -> Self {
        Self {
            cell,
            tile,
            color,
            transform,
        }
    }
}

pub(super) struct PreparedTileProperties {
    pub tiles: Vec<([i32; 2], Option<Tile2D>)>,
    cells: BTreeMap<
        [i32; 2],
        (
            Option<Tile2D>,
            TileCellOptions2D,
            bool,
            Option<([f32; 4], glam::Mat4)>,
        ),
    >,
}

impl Tilemap2D {
    /// Stage only affected cells. Invalid edits leave tiles, animations, and options intact.
    pub fn apply_changes(
        &mut self,
        changes: &[TileChange2D],
        ignore_locks: bool,
    ) -> anyhow::Result<bool> {
        self.apply_transformed_changes(
            changes.iter().copied(),
            ignore_locks,
            super::cell_options::embed,
        )
    }
    pub fn apply_matrix_changes(
        &mut self,
        changes: &[TileChange2D<glam::Mat4>],
        ignore_locks: bool,
    ) -> anyhow::Result<bool> {
        self.apply_transformed_changes(changes.iter().copied(), ignore_locks, |m| m)
    }
    pub fn set_tile_positions(
        &mut self,
        positions: &[[i32; 2]],
        tiles: &[Option<Tile2D>],
    ) -> anyhow::Result<bool> {
        let edits: Vec<_> = positions
            .iter()
            .copied()
            .zip(tiles.iter().copied())
            .collect();
        self.set_tiles(&edits)
    }
    pub fn set_tile_arrays(
        &mut self,
        positions: &[[i32; 2]],
        tiles: &[Option<Tile2D>],
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(
            positions.len() == tiles.len(),
            "Tile and position counts differ"
        );
        self.set_tile_positions(positions, tiles)
    }
    pub fn set_tile_property_arrays(
        &mut self,
        positions: &[[i32; 2]],
        tiles: &[Option<Tile2D>],
        colors: &[[f32; 4]],
        matrices: &[glam::Mat4],
        ignore_locks: bool,
    ) -> anyhow::Result<bool> {
        let n = positions.len();
        anyhow::ensure!(
            [tiles.len(), colors.len(), matrices.len()]
                .into_iter()
                .all(|len| len == n),
            "Tile property and position counts differ"
        );
        let edits = (0..n).map(|i| TileChange2D {
            cell: positions[i],
            tile: tiles[i],
            color: colors[i],
            transform: matrices[i],
        });
        self.apply_transformed_changes(edits, ignore_locks, |m| m)
    }
    fn apply_transformed_changes<M: Copy>(
        &mut self,
        changes: impl ExactSizeIterator<Item = TileChange2D<M>>,
        ignore_locks: bool,
        matrix: impl Fn(M) -> glam::Mat4,
    ) -> anyhow::Result<bool> {
        let plan = self.prepare_properties(changes, ignore_locks, matrix)?;
        let changed = self.set_tiles(&plan.tiles)?;
        Ok(self.publish_properties(plan, ignore_locks)? || changed)
    }

    pub(super) fn prepare_properties<M: Copy>(
        &self,
        changes: impl ExactSizeIterator<Item = TileChange2D<M>>,
        ignore_locks: bool,
        matrix: impl Fn(M) -> glam::Mat4,
    ) -> anyhow::Result<PreparedTileProperties> {
        anyhow::ensure!(self.chunks.is_empty(), "Embed tile chunks before editing");
        let mut staged = BTreeMap::new();
        let mut tiles = Vec::with_capacity(changes.len());
        for change in changes {
            let cell = change.cell;
            Self::validate_edit(cell, change.tile)?;
            let (tile, options, reset_animation, requested) = staged
                .entry(cell)
                .or_insert_with(|| (self.get_tile(cell), self.cell_options(cell), false, None));
            if let Some(mut value) = change.tile {
                let scripted = self.has_script_for(value);
                if scripted {
                    let transform = matrix(change.transform);
                    anyhow::ensure!(
                        transform.is_finite() && change.color.iter().all(|c| c.is_finite()),
                        "Invalid scripted tile change"
                    );
                    let mut validated = TileCellOptions2D::default();
                    validated.set_matrix4(transform);
                    validated.validate()?;
                    *requested = Some((change.color, transform));
                    *tile = Some(value);
                    tiles.push((cell, *tile));
                    continue;
                }
                *requested = None;
                let different_tile = tile.is_none_or(|old| old.identity() != value.identity());
                if different_tile {
                    options.collider = value.collider_type.collision().clone();
                    options.collider_override = None;
                    options.tint_override = None;
                }
                let replacing_asset = value.asset_id.is_some() && different_tile;
                if replacing_asset {
                    options.flags = value.flags;
                    if options.flags.lock_transform {
                        options.set_matrix4(glam::Mat4::IDENTITY);
                    }
                }
                if ignore_locks || !options.flags.lock_color {
                    if value.asset_id.is_some() {
                        anyhow::ensure!(
                            change.color.iter().all(|v| v.is_finite()),
                            "Invalid tile color"
                        );
                        options.tint_override = Some(change.color);
                    } else {
                        options.tint_override = None;
                        value.tint = change.color;
                    }
                } else if let Some(old) = tile.as_ref().filter(|_| !replacing_asset) {
                    value.tint = old.tint;
                }
                Self::validate_edit(cell, Some(value))?;
                if ignore_locks || !options.flags.lock_transform {
                    options.set_matrix4(matrix(change.transform));
                    options.validate()?;
                }
                *tile = Some(value);
            } else {
                *requested = None;
                *tile = None;
                *options = Default::default();
                *reset_animation = true;
            }
            tiles.push((cell, *tile));
        }
        Ok(PreparedTileProperties {
            tiles,
            cells: staged,
        })
    }
    pub(super) fn publish_properties(
        &mut self,
        plan: PreparedTileProperties,
        ignore_locks: bool,
    ) -> anyhow::Result<bool> {
        let mut changed = false;
        for (cell, (tile, options, reset_animation, requested)) in plan.cells {
            if reset_animation {
                changed |= self.animations.remove(&cell).is_some();
            }
            if let Some((color, matrix)) = requested {
                let mut effective = self.cell_options(cell);
                if ignore_locks || !effective.flags.lock_color {
                    changed |= self.get_color(cell) != Some(color);
                    self.set_script_tint(cell, color);
                    effective.tint_override = Some(color);
                }
                if ignore_locks || !effective.flags.lock_transform {
                    changed |= effective.matrix4() != matrix;
                    effective.set_matrix4(matrix);
                }
                self.set_cell_options(cell, effective)?;
            } else if tile.is_some() && self.cell_options(cell) != options {
                self.set_cell_options(cell, options)?;
                changed = true;
            }
        }
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_tile_array_overloads_match_lock_duplicate_and_erase_trace() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let a = Tile2D::default().with_new_asset_id()?;
        let mut b = Tile2D::new_tile_asset()?;
        b.flags.lock_transform = true;
        b.tint = [1., 0., 0., 1.];
        let blue = [0., 0., 1., 1.];
        let mut positions = [[0, 0], [1, 0], [2, 0]];
        let mut tiles = [Some(a), Some(b), Some(a)];
        let matrices = [1., 2., 3.].map(|x| {
            let mut m = glam::Mat4::from_translation(glam::Vec3::X * x);
            m.x_axis.w = 0.25;
            m
        });
        map.set_tile_arrays(&positions, &tiles)?;
        for phase in 0..4 {
            if phase == 3 {
                positions[1] = positions[0];
                tiles[2] = None;
            }
            if phase != 0 {
                map.set_tile_property_arrays(
                    &positions,
                    &tiles,
                    &[blue; 3],
                    &matrices,
                    phase >= 2,
                )?;
            }
            for x in 0..3 {
                let p = [x as i32, 0];
                if phase == 3 && x == 2 {
                    assert!(map.get_tile(p).is_none());
                    continue;
                }
                let index = if phase == 3 && x == 0 { 1 } else { x };
                let locked = index == 1 && phase < 2;
                let asset = if index == 1 { b } else { a };
                assert_eq!(map.get_tile(p).unwrap().asset_id, asset.asset_id);
                assert_eq!(
                    map.get_color(p),
                    Some(if locked || phase == 0 {
                        asset.tint
                    } else {
                        blue
                    })
                );
                assert_eq!(
                    map.cell_visual_matrix4(Default::default(), p),
                    if locked || phase == 0 {
                        glam::Mat4::IDENTITY
                    } else {
                        matrices[index]
                    }
                );
            }
        }
        let before = map.clone();
        assert!(
            map.set_tile_property_arrays(&positions, &tiles, &[blue; 2], &matrices, false)
                .is_err()
        );
        assert_eq!(before, map);
        Ok(())
    }

    #[test]
    fn replacement_and_repeated_changes_respect_the_incoming_asset_locks() -> anyhow::Result<()> {
        let open = Tile2D::default().with_new_asset_id()?;
        let mut locked = Tile2D::new_tile_asset()?;
        locked.tint = [1., 0., 0., 1.];
        locked.flags.lock_transform = true;
        let mut map = Tilemap2D::default();
        for (i, tile) in [open, locked, locked, locked, open].into_iter().enumerate() {
            let paint = TileChange2D {
                cell: [0, 0],
                tile: Some(tile),
                color: [0., 0., 1., 1.],
                transform: glam::Mat4::from_translation(glam::Vec3::new(9., 8., 7.)),
            };
            map.apply_matrix_changes(&[paint], i == 2)?;
            assert_eq!(
                map.get_color(paint.cell),
                Some(if i == 1 { locked.tint } else { paint.color })
            );
            assert_eq!(
                map.cell_visual_matrix4(Default::default(), paint.cell),
                if i == 1 {
                    glam::Mat4::IDENTITY
                } else {
                    paint.transform
                }
            );
        }
        Ok(())
    }

    #[test]
    fn matrix_changes_apply_color_and_transform_after_script_locks() -> anyhow::Result<()> {
        use super::super::script::{ScriptedTileAsset2D, TileScript2D, TileVisualData2D};
        struct Locks;
        impl TileScript2D for Locks {
            fn get_tile_data(&self, _: &Tilemap2D, [x, _]: [i32; 2], d: &mut TileVisualData2D) {
                d.flags.lock_color = x % 2 != 0;
                d.flags.lock_transform = d.flags.lock_color;
                d.tint = [1., 0., 0., 1.];
                d.transform.y_axis.x = 0.25;
                d.transform.w_axis.x = (x + 1) as f32;
            }
        }
        let asset = ScriptedTileAsset2D::load(Tile2D::default(), Locks)?;
        let mut map = Tilemap2D::default();
        map.bind_tile_script(&asset);
        for stage in 0..3 {
            let mut matrix =
                glam::Mat4::from_translation(glam::Vec3::new(9. + stage as f32, 8., 7.));
            matrix.x_axis.w = 0.25;
            let color = if stage == 0 {
                [0., 0., 1., 1.]
            } else {
                [1., 1., 0., 1.]
            };
            let edits: Vec<_> = (0..4)
                .map(|x| TileChange2D {
                    cell: [x, 0],
                    tile: Some(asset.tile()),
                    color,
                    transform: matrix,
                })
                .collect();
            for entry in &edits[..2] {
                map.apply_matrix_changes(std::slice::from_ref(entry), stage == 2)?;
            }
            map.apply_matrix_changes(&edits[2..], stage == 2)?;
            for edit in edits {
                let locked = edit.cell[0] % 2 != 0 && stage < 2;
                let actual = map.cell_visual_matrix4(Default::default(), edit.cell);
                if locked {
                    assert_eq!(actual.y_axis.x, 0.25);
                } else {
                    assert_eq!(actual, matrix);
                }
                assert_eq!(
                    map.get_color(edit.cell),
                    Some(if locked { [1., 0., 0., 1.] } else { color })
                );
            }
        }
        Ok(())
    }

    #[test]
    fn matrix_change_constructor_preserves_all_columns_and_removal() -> anyhow::Result<()> {
        let cell = [-7, 3];
        let tile = Tile2D::new_tile_asset()?;
        let color = [0.25, 0.5, 1., 0.75];
        let mut matrix = glam::Mat4::IDENTITY;
        matrix.y_axis.x = 0.75;
        matrix.z_axis.y = -0.5;
        matrix.w_axis.z = 3.;
        let change = TileChange2D::new(cell, Some(tile), color, matrix);
        let mut map = Tilemap2D::default();
        map.apply_matrix_changes(&[change], true)?;
        let mut saved: Tilemap2D = ron::from_str(&ron::to_string(&map)?)?;
        assert_eq!(saved.cell_visual_matrix4(Default::default(), cell), matrix);
        assert_eq!(saved.cell_color(cell), color);
        assert_eq!(saved.tile_entity_id(cell), Some(tile.identity()));
        saved.apply_matrix_changes(&[TileChange2D::new(cell, None, color, matrix)], true)?;
        assert!(saved.get_tile(cell).is_none());
        Ok(())
    }

    #[test]
    fn tile_changes_roundtrip_shear_and_collapsed_axes() -> anyhow::Result<()> {
        let mut map = Tilemap2D {
            collider: true,
            ..Default::default()
        };
        let matrices = [
            glam::Affine2::from_cols(Vec2::X, Vec2::new(0.5, 1.), Vec2::new(2., 0.)),
            glam::Affine2::from_scale(Vec2::X),
            glam::Affine2::from_scale(Vec2::ZERO),
        ];
        let edits: Vec<_> = matrices
            .iter()
            .enumerate()
            .map(|(i, &transform)| TileChange2D {
                cell: [i as i32, 0],
                tile: Some(Tile2D::default()),
                color: [1.; 4],
                transform,
            })
            .collect();
        map.apply_changes(&edits, false)?;
        let saved: Tilemap2D = ron::from_str(&ron::to_string(&map)?)?;
        assert_eq!(saved.cell_contours(Default::default()).count(), 1);
        for edit in edits {
            assert_eq!(
                saved.cell_visual_matrix(Default::default(), edit.cell),
                edit.transform
            );
        }
        Ok(())
    }

    #[test]
    fn tile_changes_preserve_locks_and_reject_invalid_batches_atomically() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let c = TileChange2D {
            cell: [0, 0],
            tile: Some(Default::default()),
            color: [0.2; 4],
            transform: glam::Affine2::from_scale_angle_translation(
                Vec2::new(1., -2.),
                0.3,
                Vec2::X,
            ),
        };
        map.apply_changes(&[c], true)?;
        assert_eq!(map.get_color(c.cell), Some(c.color));
        let mut options = map.cell_options(c.cell);
        assert!(options.matrix().abs_diff_eq(c.transform, 1e-5));
        options.flags.lock_color = true;
        map.set_cell_options(c.cell, options)?;
        let replacement = TileChange2D {
            color: [1.; 4],
            ..c
        };
        map.apply_changes(&[replacement], false)?;
        assert_eq!(map.get_color(c.cell), Some(c.color));
        let before = map.clone();
        let invalid = TileChange2D {
            cell: [1, 1],
            transform: glam::Affine2::from_translation(Vec2::splat(f32::NAN)),
            ..c
        };
        assert!(map.apply_changes(&[replacement, invalid], true).is_err());
        assert_eq!(map, before);
        Ok(())
    }
}
