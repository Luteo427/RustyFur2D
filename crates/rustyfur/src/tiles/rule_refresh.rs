use super::{neighborhood::RuleGrid, Grid2D, Tile2D, Tilemap2D};
use indexmap::IndexSet;
use std::collections::BTreeMap;

use std::sync::{Arc, Mutex};
type Offsets = IndexSet<[i32; 3]>;

#[derive(Debug, Default)]
pub(super) struct RuleRefreshCache(Mutex<RefreshState>);

#[derive(Debug, Default)]
struct RefreshState {
    rules: BTreeMap<(bool, u16), Arc<Offsets>>,
    inventory: Option<((bool, u64, usize), Arc<RefreshTable>)>,
}
#[derive(Debug, Default)]
struct RefreshTable {
    rules: BTreeMap<u16, Arc<Offsets>>,
    union: Offsets,
}

impl Clone for RuleRefreshCache {
    fn clone(&self) -> Self {
        Self::default()
    }
}
impl PartialEq for RuleRefreshCache {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl RuleRefreshCache {
    pub(super) fn invalidate_inventory(&mut self) {
        self.0.get_mut().unwrap().inventory = None;
    }
}

impl Tilemap2D {
    fn rule_refresh_offsets(&self, grid: Grid2D, id: u16) -> IndexSet<[i32; 3]> {
        let mut offsets = IndexSet::new();
        if let Some(rules) = self.rules.get(&id) {
            for (i, rule) in rules.iter().enumerate() {
                if let Some(pattern) = self
                    .neighborhoods
                    .get(&(id, i))
                    .filter(|p| !p.use_rule_masks)
                {
                    pattern.append_refresh_offsets(&mut offsets);
                } else {
                    for (bit, &[x, y]) in grid.rule_mask_offsets().iter().enumerate() {
                        if (rule.requires | rule.excludes) & (1 << bit) != 0 {
                            offsets.insert([x, y, 0]);
                        }
                    }
                }
            }
        }
        offsets
    }

    /// Rebuild one rule's dependency offsets after editing its neighbour definitions.
    pub fn update_rule_neighbor_positions(&self, id: u16) {
        let mut cache = self.tile_scripts.rule_refresh.0.lock().unwrap();
        for (hex, layout) in [
            (false, super::GridLayout2D::Rectangle),
            (true, super::GridLayout2D::Hexagon),
        ] {
            let grid = Grid2D {
                layout,
                ..Default::default()
            };
            cache
                .rules
                .insert((hex, id), Arc::new(self.rule_refresh_offsets(grid, id)));
        }
        cache.inventory = None;
    }

    fn build_refresh_table(
        &self,
        grid: Grid2D,
        used: &[Tile2D],
        state: &mut RefreshState,
    ) -> RefreshTable {
        let mut table = RefreshTable::default();
        for tile in used {
            let Some(id) = self.authored_rule_source(*tile).and_then(|t| t.rule) else {
                continue;
            };
            if table.rules.contains_key(&id) {
                continue;
            }
            let key = (grid.layout == super::GridLayout2D::Hexagon, id);
            let offsets = state.rules.entry(key).or_default();
            if offsets.is_empty() {
                *offsets = Arc::new(self.rule_refresh_offsets(grid, id));
            }
            table.union.extend(offsets.iter().copied());
            table.rules.insert(id, offsets.clone());
        }
        table
    }

    pub fn refresh_rule_tile(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        source: Tile2D,
        mut refresh: impl FnMut([i32; 2]),
    ) {
        refresh(cell);
        let key = (
            grid.layout == super::GridLayout2D::Hexagon,
            self.asset_slots.revision,
            self.cells.len(),
        );
        let table = {
            let mut state = self.tile_scripts.rule_refresh.0.lock().unwrap();
            if let Some((_, table)) = state
                .inventory
                .as_ref()
                .filter(|(cached, _)| *cached == key)
            {
                table.clone()
            } else {
                let assets = self.ordered_used_tile_assets();
                let table = Arc::new(self.build_refresh_table(grid, &assets, &mut state));
                state.inventory = Some((key, table.clone()));
                table
            }
        };
        self.notify_rule_dependents(grid, cell, source, &table, refresh);
    }

    /// Compute direct notifications using the caller's ordered map asset inventory.
    /// Each offset is visited once, in the order it first appears across the used rules.
    pub fn refresh_rule_with_assets(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        source: Tile2D,
        used: &[Tile2D],
        mut refresh: impl FnMut([i32; 2]),
    ) {
        refresh(cell);
        let table = self.build_refresh_table(
            grid,
            used,
            &mut self.tile_scripts.rule_refresh.0.lock().unwrap(),
        );
        self.notify_rule_dependents(grid, cell, source, &table, refresh);
    }

    fn notify_rule_dependents(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        source: Tile2D,
        table: &RefreshTable,
        mut refresh: impl FnMut([i32; 2]),
    ) {
        let geometry = source
            .rule
            .and_then(|id| {
                self.neighborhoods
                    .range((id, 0)..=(id, usize::MAX))
                    .find_map(|(_, p)| (!p.use_rule_masks).then_some(p.grid))
            })
            .unwrap_or(if grid.layout == super::GridLayout2D::Hexagon {
                RuleGrid::HexPointTop
            } else {
                RuleGrid::Square
            });
        for &offset in &table.union {
            let at = geometry.reverse_offset(
                glam::IVec3::new(cell[0], cell[1], 0),
                glam::IVec3::from_array(offset),
            );
            let pos = [at.x, at.y];
            if at.z != 0 {
                continue;
            }
            if let Some(other) = self
                .get_tile(pos)
                .and_then(|t| self.authored_rule_source(t))
            {
                if other.identity() == source.identity()
                    || other
                        .rule
                        .and_then(|id| table.rules.get(&id))
                        .is_some_and(|set| set.contains(&offset))
                {
                    refresh(pos);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::{
        neighborhood::{NeighborKind, TileNeighborhood2D},
        script::{RuleOverrideTile2D, TileScript2D},
        TileRule2D,
    };

    #[test]
    fn direct_refresh_matches_unity_for_shared_foreign_and_detached_rules() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let mut make = |id, delta| -> anyhow::Result<Tile2D> {
            let tile = Tile2D {
                rule: Some(id),
                ..Default::default()
            }
            .with_new_asset_id()?;
            map.rules.insert(
                id,
                vec![TileRule2D {
                    variant: tile,
                    requires: 0,
                    excludes: 0,
                }],
            );
            map.neighborhoods.insert(
                (id, 0),
                TileNeighborhood2D {
                    neighbors: vec![(delta, NeighborKind::This)],
                    ..Default::default()
                },
            );
            Ok(tile)
        };
        let a = make(1, glam::IVec3::new(2, 0, 0))?;
        let b = make(2, glam::IVec3::new(0, 3, 0))?;
        let c = make(3, glam::IVec3::new(4, 0, 0))?;
        let wrapper = RuleOverrideTile2D::from_rule(a)?;
        let instance = wrapper.instance_tile().unwrap();
        let asset = wrapper.into_asset()?;
        let w = asset.tile();
        map.bind_tile_script(&asset);
        for (p, t) in [
            ([0, 0], a),
            ([-2, 0], w),
            ([0, -3], b),
            ([-4, 0], a),
            ([9, 8], c),
        ] {
            map.set_tile(p, Some(t))?;
        }
        let run = |map: &Tilemap2D, source, used: &[Tile2D]| {
            let mut out = vec![];
            map.refresh_rule_with_assets(Default::default(), [0, 0], source, used, |[x, y]| {
                out.push(format!("{x},{y}"))
            });
            out.join(" ")
        };
        let mut empty = vec![];
        RuleOverrideTile2D::default().refresh_tile(&map, [0, 0], &mut |p| empty.push(p));
        assert!(empty.is_empty());
        let direct = |map: &Tilemap2D, source| {
            let mut out = vec![];
            map.refresh_rule_tile(Default::default(), [0, 0], source, |[x, y]| {
                out.push(format!("{x},{y}"))
            });
            out.join(" ")
        };
        let forward_expected = include_str!("testdata/unity_rule_refresh_cells.txt")
            .lines()
            .collect::<Vec<_>>();
        assert_eq!(direct(&map, a), forward_expected[0]);
        let mut wrapper_calls = vec![];
        map.get_tile_as::<RuleOverrideTile2D>([-2, 0])
            .unwrap()
            .refresh_tile(&map, [0, 0], &mut |[x, y]| {
                wrapper_calls.push(format!("{x},{y}"))
            });
        assert_eq!(wrapper_calls.join(" "), forward_expected[1]);
        let mut invalidation_map = map.clone();
        invalidation_map.set_tile([-3, 0], Some(a))?;
        let mut invalidation_rows = vec![direct(&invalidation_map, a)];
        invalidation_map
            .neighborhoods
            .get_mut(&(1, 0))
            .unwrap()
            .neighbors[0]
            .0
            .x = 3;
        invalidation_rows.push(direct(&invalidation_map, a));
        invalidation_map.update_rule_neighbor_positions(2);
        invalidation_rows.push(direct(&invalidation_map, a));
        invalidation_map.update_rule_neighbor_positions(1);
        invalidation_rows.push(direct(&invalidation_map, a));
        assert_eq!(
            invalidation_rows,
            include_str!("testdata/unity_rule_refresh_invalidation.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        let forward = [a, w, b, c];
        let reverse = [c, b, w, a];
        let mut rows = vec![
            run(&map, a, &forward),
            run(&map, instance, &forward),
            String::new(),
        ];
        let reverse_rows = [run(&map, a, &reverse), run(&map, instance, &reverse)];
        map.set_tile([9, 8], None)?;
        rows.push(run(&map, a, &[a, w, b]));
        let removed = run(&map, a, &[b, w, a]);
        map.set_tile([0, -3], Some(c))?;
        rows.push(run(&map, a, &[a, w, c]));
        let replaced = run(&map, a, &[c, w, a]);
        assert_eq!(
            rows,
            include_str!("testdata/unity_rule_refresh_cells.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        let reference = include_str!("testdata/unity_rule_refresh_order.txt")
            .lines()
            .collect::<Vec<_>>();
        assert_eq!(
            [
                reverse_rows[0].as_str(),
                reverse_rows[1].as_str(),
                removed.as_str(),
                replaced.as_str()
            ],
            [reference[3], reference[5], reference[9], reference[11]]
        );
        map.clear_all_tiles();
        for (p, t) in [
            ([9, 8], c),
            ([0, -3], b),
            ([-2, 0], w),
            ([0, 0], a),
            ([-4, 0], a),
        ] {
            map.set_tile(p, Some(t))?;
        }
        assert_eq!(direct(&map, a), reference[3]);
        assert_eq!(direct(&map, instance), reference[5]);
        map.set_tile([9, 8], None)?;
        assert_eq!(direct(&map, a), reference[9]);
        map.set_tile([0, -3], Some(c))?;
        assert_eq!(direct(&map, a), reference[11]);
        Ok(())
    }
}
