use super::{identity::TileIdentity2D, Tile2D, Tilemap2D};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Physical asset slots persist when the last referencing cell is removed.
/// Old maps rebuild their initial table from resident cells on the first edit.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TileAssetSlots2D {
    slots: Vec<TileIdentity2D>,
    #[serde(skip)]
    indices: BTreeMap<TileIdentity2D, usize>,
    #[serde(skip)]
    counts: Vec<usize>,
    #[serde(skip)]
    free: BTreeSet<usize>,
    #[serde(skip)]
    resident: usize,
    #[serde(skip)]
    pub(super) revision: u64,
}

impl PartialEq for TileAssetSlots2D {
    fn eq(&self, other: &Self) -> bool {
        self.slots == other.slots
    }
}
impl TileAssetSlots2D {
    pub(super) fn is_empty(&self) -> bool {
        self.slots.is_empty()
    }

    /// Loading or evicting chunks affects residency, not the asset table saved with the map.
    pub(super) fn residency_changed(&mut self) {
        self.indices.clear();
        self.counts.clear();
        self.free.clear();
        self.resident=0;
        self.revision=self.revision.wrapping_add(1);
    }

    fn acquire(&mut self, id: TileIdentity2D, count: usize) {
        let slot = if let Some(&slot) = self.indices.get(&id) {
            self.free.remove(&slot);
            slot
        } else if let Some(slot) = self.free.pop_last() {
            self.indices.remove(&self.slots[slot]);
            self.slots[slot] = id;
            self.indices.insert(id, slot);
            slot
        } else {
            let slot = self.slots.len();
            self.slots.push(id);
            self.counts.push(0);
            self.indices.insert(id, slot);
            slot
        };
        if self.counts[slot] == 0 {
            self.revision = self.revision.wrapping_add(1);
        }
        self.counts[slot] += count;
        self.resident += count;
    }

    pub(super) fn change(&mut self, old: Option<TileIdentity2D>, new: Option<TileIdentity2D>) {
        if old == new {
            return;
        }
        if let Some(slot) = old.and_then(|id| self.indices.get(&id).copied()) {
            if self.counts[slot] > 0 {
                self.counts[slot] -= 1;
                self.resident -= 1;
                if self.counts[slot] == 0 {
                    self.free.insert(slot);
                    self.revision = self.revision.wrapping_add(1);
                }
            }
        }
        if let Some(id) = new {
            self.acquire(id, 1);
        }
    }

    pub(super) fn rebuild(&mut self, cells: &BTreeMap<[i32; 2], Tile2D>) {
        let mut actual = indexmap::IndexMap::<_, usize>::new();
        for tile in cells.values() {
            *actual.entry(tile.identity()).or_default() += 1;
        }
        self.revision = self.revision.wrapping_add(1);
        self.indices.clear();
        self.counts.clear();
        self.free.clear();
        self.resident = 0;
        for (i, &id) in self.slots.iter().enumerate() {
            let count = actual.get_mut(&id).map(std::mem::take).unwrap_or(0);
            self.indices.insert(id, i);
            self.counts.push(count);
            self.resident += count;
            if count == 0 {
                self.free.insert(i);
            }
        }
        for (id, count) in actual {
            if count > 0 {
                self.acquire(id, count);
            }
        }
    }
}

impl Tilemap2D {
    pub(super) fn prepare_asset_slots(&mut self) {
        if self.asset_slots.resident != self.cells.len()
            || self.asset_slots.indices.len() != self.asset_slots.slots.len()
        {
            self.asset_slots.rebuild(&self.cells);
        }
    }

    pub fn ordered_used_tile_assets(&self) -> Vec<Tile2D> {
        let mut actual = indexmap::IndexMap::new();
        for tile in self.cells.values() {
            actual.entry(tile.identity()).or_insert(Some(*tile));
        }
        let mut result = Vec::with_capacity(actual.len());
        for id in &self.asset_slots.slots {
            if let Some(tile) = actual.get_mut(id).and_then(Option::take) {
                result.push(tile);
            }
        }
        result.extend(actual.into_values().flatten());
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn asset(name: u8) -> Tile2D {
        Tile2D {
            asset_id: Some([name; 16]),
            ..Default::default()
        }
    }
    fn order(map: &Tilemap2D) -> String {
        map.ordered_used_tile_assets()
            .into_iter()
            .map(|t| t.asset_id.unwrap()[0] as char)
            .collect()
    }

    #[test]
    fn asset_slots_match_256_native_edits_with_a_save_and_load_midway() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        for (i, row) in include_str!("testdata/unity_tile_asset_order.txt")
            .lines()
            .enumerate()
        {
            let mut fields = row.split(' ');
            let x = fields.next().unwrap().parse()?;
            let id = fields.next().unwrap().as_bytes()[0];
            if i == 128 {
                map = ron::from_str(&ron::to_string(&map)?)?;
            }
            map.set_tile([x, 0], (id != b'-').then(|| asset(id)))?;
            let expected = fields.next().unwrap();
            assert_eq!(order(&map), expected, "edit {i}");
            let usage = map.usage(Default::default());
            assert_eq!(
                usage
                    .used_tiles()
                    .iter()
                    .map(|t| t.asset_id.unwrap()[0] as char)
                    .collect::<String>(),
                expected
            );
        }
        Ok(())
    }

    #[test]
    fn retired_slots_and_duplicate_batch_positions_follow_unity_order() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let mut rows = vec![];
        for holes in [[1, 3], [3, 1]] {
            map.clear_all_tiles();
            for i in 0..6 {
                map.set_tile([i, 0], Some(asset(b'A' + i as u8)))?;
            }
            rows.push(order(&map));
            for x in holes {
                map.set_tile([x, 0], None)?;
            }
            rows.push(order(&map));
            map.set_tile([9, 0], Some(asset(b'G')))?;
            rows.push(order(&map));
            map.set_tile([4, 0], Some(asset(b'H')))?;
            rows.push(order(&map));
        }
        map.clear_all_tiles();
        map.set_tiles(&[
            ([6, 0], Some(asset(b'C'))),
            ([1, 0], Some(asset(b'B'))),
            ([6, 0], Some(asset(b'A'))),
            ([4, 0], Some(asset(b'D'))),
        ])?;
        rows.push(order(&map));
        assert_eq!(
            rows,
            include_str!("testdata/unity_tile_asset_order_batch.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        Ok(())
    }
}
