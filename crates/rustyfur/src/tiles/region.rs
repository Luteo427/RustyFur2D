use super::{TILE_COORD_LIMIT, Tile2D, Tilemap2D};
use crate::rect::GridRect2D;
use allocator_api2::{alloc::Allocator, vec::Vec as AllocVec};
use anyhow::{Result, ensure};
use glam::IVec2;

pub(super) fn validate_bounds(rect: GridRect2D) -> Result<()> {
    for (p, n) in rect
        .position
        .to_array()
        .into_iter()
        .zip(rect.size.to_array())
    {
        ensure!(
            n >= 0
                && p >= -TILE_COORD_LIMIT
                && p <= TILE_COORD_LIMIT + 1
                && i64::from(p) + i64::from(n) <= i64::from(TILE_COORD_LIMIT) + 1,
            "Tile bounds outside the supported grid"
        );
    }
    Ok(())
}
fn include(rect: GridRect2D, cell: [i32; 2]) -> GridRect2D {
    let point = IVec2::from_array(cell);
    let low = rect.position.min(point);
    let high = (rect.position + rect.size).max(point + IVec2::ONE);
    GridRect2D::new(low, high - low)
}
/// Read a block of resident 2D layers. The caller supplies its map at each signed Z index.
/// Native block order advances Z first, then X, then Y.
pub fn read_tile_block_into<'a>(
    origin: [i32; 3],
    size: [usize; 3],
    out: &mut [Option<Tile2D>],
    mut layer_at: impl FnMut(i32) -> Option<&'a Tilemap2D>,
) -> usize {
    let [width, height, depth] = size;
    let n = width
        .saturating_mul(height)
        .saturating_mul(depth)
        .min(out.len());
    let coord = |base: i32, offset: usize| i32::try_from(i128::from(base) + offset as i128).ok();
    for (i, slot) in out[..n].iter_mut().enumerate() {
        let xy = i / depth;
        *slot = coord(origin[2], i % depth)
            .and_then(&mut layer_at)
            .and_then(|layer| {
                layer.get_tile([coord(origin[0], xy % width)?, coord(origin[1], xy / width)?])
            });
    }
    n
}

fn block_len(size: [usize; 3]) -> Result<usize> {
    if size.contains(&0) {
        return Ok(0);
    }
    size.into_iter()
        .try_fold(1usize, usize::checked_mul)
        .filter(|&n| n <= i32::MAX as usize)
        .ok_or_else(|| anyhow::anyhow!("Tile block exceeds cell limit"))
}

pub fn read_tile_block<'a>(
    origin: [i32; 3],
    size: [usize; 3],
    layer_at: impl FnMut(i32) -> Option<&'a Tilemap2D>,
) -> Result<Vec<Option<Tile2D>>> {
    let count = block_len(size)?;
    let mut out = Vec::new();
    out.try_reserve_exact(count)?;
    out.resize(count, None);
    read_tile_block_into(origin, size, &mut out, layer_at);
    Ok(out)
}

pub fn read_tile_block_in<'a, A: Allocator>(
    origin: [i32; 3],
    size: [usize; 3],
    layer_at: impl FnMut(i32) -> Option<&'a Tilemap2D>,
    allocator: A,
) -> Result<AllocVec<Option<Tile2D>, A>> {
    let mut out = tile_array_in(block_len(size)?, allocator)?;
    read_tile_block_into(origin, size, &mut out, layer_at);
    Ok(out)
}

pub(super) trait LayerBlockAccess {
    const LIVE: bool;
    fn inspect<R>(&self, z: i32, read: impl FnOnce(Option<&Tilemap2D>) -> Result<R>) -> Result<R>;
    fn edit<R>(&mut self, z: i32, write: impl FnOnce(&mut Tilemap2D) -> R) -> Result<R>;
    fn sync(&mut self, z: i32, cell: [i32; 2]);
}
impl LayerBlockAccess for std::collections::BTreeMap<i32, Tilemap2D> {
    const LIVE: bool = false;
    fn inspect<R>(&self, z: i32, read: impl FnOnce(Option<&Tilemap2D>) -> Result<R>) -> Result<R> {
        read(self.get(&z))
    }
    fn edit<R>(&mut self, z: i32, write: impl FnOnce(&mut Tilemap2D) -> R) -> Result<R> {
        Ok(write(self.entry(z).or_default()))
    }
    fn sync(&mut self, _: i32, _: [i32; 2]) {}
}

/// Write a block across 2D layers. Check every plane before the first mutation.
pub fn write_tile_block(
    layers: &mut std::collections::BTreeMap<i32, Tilemap2D>,
    origin: [i32; 3],
    size: [usize; 3],
    tiles: &[Option<Tile2D>],
) -> Result<bool> {
    apply_layer_block(layers, origin, size, tiles, false)
}
pub(super) fn apply_layer_block<L: LayerBlockAccess>(
    layers: &mut L,
    origin: [i32; 3],
    size: [usize; 3],
    tiles: &[Option<Tile2D>],
    exact: bool,
) -> Result<bool> {
    let len = block_len(size)?;
    ensure!(
        !exact || tiles.len() == len,
        "Tile count must match the block"
    );
    ensure!(tiles.len() >= len, "Tile buffer is smaller than the block");
    if len == 0 {
        return Ok(false);
    }
    let [w, h, depth] = size;
    let cells = Tilemap2D::block_cells([origin[0], origin[1]], [w, h])?;
    i32::try_from(i128::from(origin[2]) + depth as i128 - 1)?;
    let positions = cells.flat_map(|[x, y]| {
        (0..depth).map(move |dz| [x, y, (i64::from(origin[2]) + dz as i64) as i32])
    });
    apply_layer_edits(layers, positions.zip(tiles.iter().copied()))
}

/// Managed arrays pair positions and tiles up to the shorter length.
pub fn write_tile_positions(
    layers: &mut std::collections::BTreeMap<i32, Tilemap2D>,
    positions: &[[i32; 3]],
    tiles: &[Option<Tile2D>],
) -> Result<bool> {
    apply_layer_edits(layers, positions.iter().copied().zip(tiles.iter().copied()))
}
/// Native position and tile arrays must have the same length.
pub fn write_tile_arrays(
    layers: &mut std::collections::BTreeMap<i32, Tilemap2D>,
    positions: &[[i32; 3]],
    tiles: &[Option<Tile2D>],
) -> Result<bool> {
    ensure!(
        positions.len() == tiles.len(),
        "Tile and position counts differ"
    );
    write_tile_positions(layers, positions, tiles)
}

pub fn write_tile_property_arrays(
    layers: &mut std::collections::BTreeMap<i32, Tilemap2D>,
    positions: &[[i32; 3]],
    tiles: &[Option<Tile2D>],
    colors: &[[f32; 4]],
    matrices: &[glam::Mat4],
    ignore_locks: bool,
) -> Result<bool> {
    apply_layer_properties(layers, positions, tiles, colors, matrices, ignore_locks)
}
pub(super) fn apply_layer_properties<L: LayerBlockAccess>(
    layers: &mut L,
    positions: &[[i32; 3]],
    tiles: &[Option<Tile2D>],
    colors: &[[f32; 4]],
    matrices: &[glam::Mat4],
    ignore_locks: bool,
) -> Result<bool> {
    let n = positions.len();
    ensure!(
        [tiles.len(), colors.len(), matrices.len()]
            .into_iter()
            .all(|k| k == n),
        "Tile property and position counts differ"
    );
    let mut groups = std::collections::BTreeMap::new();
    for (index, &[x, y, z]) in positions.iter().enumerate() {
        groups.entry(z).or_insert_with(Vec::new).push((
            index,
            super::changes::TileChange2D {
                cell: [x, y],
                tile: tiles[index],
                color: colors[index],
                transform: matrices[index],
            },
        ));
    }
    let mut values = tiles.to_vec();
    let mut plans = Vec::new();
    for (z, group) in groups {
        layers.inspect(z, |m| {
            if m.is_none() && group.iter().all(|(_, v)| v.tile.is_none()) {
                return Ok(());
            }
            let prepare = |map: &Tilemap2D| {
                map.prepare_properties(group.iter().map(|(_, v)| *v), ignore_locks, |v| v)
            };
            let mut plan = match m {
                Some(map) => prepare(map)?,
                None => prepare(&Tilemap2D::default())?,
            };
            for ((index, _), (_, tile)) in group.into_iter().zip(plan.tiles.drain(..)) {
                values[index] = tile;
            }
            plans.push((z, plan));
            Ok(())
        })?;
    }
    let mut changed = apply_layer_edits(layers, positions.iter().copied().zip(values))?;
    for (z, plan) in plans {
        changed |= layers.edit(z, |map| map.publish_properties(plan, ignore_locks))??;
    }
    if L::LIVE {
        let mut seen = std::collections::BTreeSet::new();
        for &[x, y, z] in positions {
            if seen.insert((z, x, y)) {
                layers.sync(z, [x, y]);
            }
        }
    }
    Ok(changed)
}
pub(super) fn apply_layer_edits<L: LayerBlockAccess>(
    layers: &mut L,
    edits: impl IntoIterator<Item = ([i32; 3], Option<Tile2D>)>,
) -> Result<bool> {
    let mut groups = std::collections::BTreeMap::new();
    for (index, ([x, y, z], tile)) in edits.into_iter().enumerate() {
        groups
            .entry(z)
            .or_insert_with(Vec::new)
            .push((index, ([x, y], tile)));
    }
    let mut pending = Vec::new();
    let mut notifications = Vec::new();
    for (z, group) in groups {
        layers.inspect(z, |m| {
            let (cells, transitions, asset_changes) = Tilemap2D::prepare_tile_edits(m, group)?;
            if m.is_some() || cells.values().any(Option::is_some) {
                pending.push((z, cells,asset_changes));
            }
            notifications.extend(transitions.into_iter().map(|(i, t)| (i, z, t)));
            Ok(())
        })?;
    }
    let mut instance_cells = std::collections::BTreeSet::new();
    let mut changed = false;
    for (z, cells,asset_changes) in pending {
        if L::LIVE {
            instance_cells.extend(cells.keys().map(|[x, y]| (*y, *x, z)));
        }
        changed |= layers.edit(z, |m| m.commit_tile_edits(cells,asset_changes))?;
    }
    notifications.sort_unstable_by_key(|entry| entry.0);
    let mut affected = std::collections::BTreeSet::new();
    for (_, z, (cell, old, new)) in notifications {
        layers.edit(z, |m| {
            m.notify_tile_change(cell, old, new, &mut |[x, y]| {
                affected.insert((y, x, z));
            })
        })?;
    }
    if L::LIVE {
        instance_cells.retain(|pos| !affected.contains(pos));
    }
    if affected.len() <= 4 {
        for (y, x, z) in affected {
            layers.edit(z, |m| m.refresh_tile([x, y]))?;
            layers.sync(z, [x, y]);
        }
    } else {
        let mut scheduled = Vec::new();
        let mut events = Vec::new();
        for &(y, x, z) in &affected {
            layers.edit(z, |m| {
                m.refresh_tile_with_callbacks([x, y], Some(&mut events))
            })?;
            scheduled.extend(events.drain(..).map(|event| (z, event)));
        }
        let mut starts = std::collections::BTreeSet::new();
        for (z, update) in &scheduled {
            layers.edit(*z, |m| {
                m.refresh_batch_animation(update.cell, &update.asset)
            })?;
        }
        for (z, update) in scheduled {
            if update.start_without_object {
                starts.insert((update.cell[1], update.cell[0], z));
            }
            layers.edit(z, |m| m.publish_batch_cell(update))?;
        }
        for (y, x, z) in affected {
            if starts.contains(&(y, x, z)) {
                layers.edit(z, |m| m.start_up_tile([x, y], None))?;
            }
            layers.sync(z, [x, y]);
        }
    }
    for (y, x, z) in instance_cells {
        layers.sync(z, [x, y]);
    }
    Ok(changed)
}

/// The native TileArray overload requires exactly one element for each position.
pub fn write_tile_array_block(
    layers: &mut std::collections::BTreeMap<i32, Tilemap2D>,
    origin: [i32; 3],
    size: [usize; 3],
    tiles: &[Option<Tile2D>],
) -> Result<bool> {
    apply_layer_block(layers, origin, size, tiles, true)
}

/// Read occupied positions and their resources in Y, X, Z order. Without clipping,
/// Unity includes both bounds endpoints in that ordering, even for an empty extent.
pub fn read_tile_region_in<'a, A: Allocator + Clone>(
    origin: [i32; 3],
    size: [usize; 3],
    layers: impl IntoIterator<Item = (i32, &'a Tilemap2D)>,
    within_bounds: bool,
    allocator: A,
) -> Result<(AllocVec<[i32; 3], A>, AllocVec<Tile2D, A>)> {
    let mut entries = AllocVec::new_in(allocator.clone());
    let lo = origin.map(i128::from);
    let hi: [i128; 3] = std::array::from_fn(|i| lo[i] + size[i] as i128);
    let key = |[x, y, z]: [i128; 3]| (y, x, z);
    for (z, map) in layers {
        for (&[x, y], &tile) in &map.cells {
            let at = [x, y, z];
            let coord = at.map(i128::from);
            let included = if within_bounds {
                (0..3).all(|i| (lo[i]..hi[i]).contains(&coord[i]))
            } else {
                (key(lo)..=key(hi)).contains(&key(coord))
            };
            if included {
                entries.try_reserve(1)?;
                entries.push((at, tile));
            }
        }
    }
    entries.sort_unstable_by_key(|([x, y, z], _)| (*y, *x, *z));
    let mut positions = AllocVec::new_in(allocator.clone());
    let mut tiles = AllocVec::new_in(allocator);
    positions.try_reserve_exact(entries.len())?;
    tiles.try_reserve_exact(entries.len())?;
    for (p, t) in entries {
        positions.push(p);
        tiles.push(t);
    }
    Ok((positions, tiles))
}

impl Tilemap2D {
    pub fn cell_center_local(
        &self,
        grid: super::grid_coordinates::GridCoordinates2D,
        cell: glam::IVec3,
    ) -> glam::Vec3 {
        grid.anchored_cell(
            cell,
            self.tile_anchor.unwrap_or(glam::Vec3::new(0.5, 0.5, 0.)),
        )
    }
    pub fn cell_center_world(
        &self,
        grid: super::grid_coordinates::GridCoordinates2D,
        transform: crate::components::Transform,
        cell: glam::IVec3,
    ) -> glam::Vec3 {
        grid.local_to_world(transform, self.cell_center_local(grid, cell))
    }
    pub(super) fn visual_center(&self, grid: super::Grid2D, cell: [i32; 2]) -> glam::Vec3 {
        match self.tile_anchor {
            Some(anchor) => grid
                .coordinates(1.)
                .anchored_cell(glam::IVec3::new(cell[0], cell[1], 0), anchor),
            None => grid.center(cell).extend(0.),
        }
    }
    /// Grow the map to include the seed and fill within its inclusive box and current bounds.
    pub fn box_fill_from(
        &mut self,
        seed: [i32; 2],
        tile: Option<Tile2D>,
        lo: [i32; 2],
        hi: [i32; 2],
    ) -> Result<bool> {
        ensure!(self.chunks.is_empty(), "Embed tile chunks before editing");
        Self::validate_edit(seed, tile)?;
        let old = self.map_bounds();
        let bounds = include(old, seed);
        if (0..2).any(|i| seed[i] < lo[i] || seed[i] > hi[i]) {
            self.authored_bounds = Some(bounds);
            return Ok(old != bounds);
        }
        let start = IVec2::from_array(lo).max(bounds.position);
        let end = IVec2::from_array(hi).min(bounds.position + bounds.size - IVec2::ONE);
        let size = end - start + IVec2::ONE;
        let changed = self.box_fill(start.to_array(), [size.x as usize, size.y as usize], tile)?;
        self.authored_bounds = Some(bounds);
        Ok(changed || old != bounds)
    }
    /// Fill the connected region on the seed's plane, growing the retained bounds to include it.
    pub fn flood_fill_from(&mut self, seed: [i32; 2], tile: Option<Tile2D>) -> Result<bool> {
        let (bounds, edits) = self.flood_edits(seed, tile)?;
        let resized = self.map_bounds() != bounds;
        let changed = self.set_tiles(&edits)?;
        self.authored_bounds = Some(bounds);
        Ok(changed || resized)
    }
    pub(super) fn flood_edits(
        &self,
        seed: [i32; 2],
        tile: Option<Tile2D>,
    ) -> Result<(GridRect2D, Vec<([i32; 2], Option<Tile2D>)>)> {
        ensure!(self.chunks.is_empty(), "Embed tile chunks before editing");
        Self::validate_edit(seed, tile)?;
        let bounds = include(self.map_bounds(), seed);
        // Unity visits right, left, up, then down in its depth-first walk.
        let edits = self.connected_fill(
            seed,
            bounds.position.to_array(),
            bounds.size.to_array().map(|n| n as usize),
            tile,
            &[[0, -1], [0, 1], [-1, 0], [1, 0]],
        )?;
        Ok((bounds, edits))
    }

    /// Authored bounds retain empty space after deletion. Legacy maps infer their original extent.
    pub fn map_bounds(&self) -> GridRect2D {
        let extent = self.authored_bounds.unwrap_or_default();
        self.cell_bounds()
            .map_or(extent, |(min, max)| include(include(extent, min), max))
    }
    pub(super) fn remember_extent(&mut self, new: Option<[i32; 2]>) {
        let extent = self.authored_bounds.unwrap_or_else(|| self.map_bounds());
        self.authored_bounds = Some(new.map_or(extent, |cell| include(extent, cell)));
    }
    pub fn compress_bounds(&mut self) -> Result<GridRect2D> {
        ensure!(
            self.chunks.is_empty(),
            "Embed tile chunks before compressing tile bounds"
        );
        let extent = self
            .cell_bounds()
            .map_or_else(GridRect2D::default, |(a, b)| {
                let lo = IVec2::from_array(a);
                GridRect2D::new(lo, IVec2::from_array(b) - lo + IVec2::ONE)
            });
        self.authored_bounds = Some(extent);
        Ok(extent)
    }
    pub fn resize_bounds(&mut self, extent: GridRect2D) -> Result<()> {
        ensure!(
            self.chunks.is_empty(),
            "Embed tile chunks before resizing tile bounds"
        );
        validate_bounds(extent)?;
        let in_bounds = |p: &[i32; 2]| {
            let p = IVec2::from_array(*p);
            p.cmpge(extent.position).all() && p.cmplt(extent.position + extent.size).all()
        };
        let removed: Vec<_> = if self.needs_tile_refresh() {
            self.cells
                .iter()
                .filter(|(p, _)| !in_bounds(p))
                .map(|(&p, &tile)| (p, Some(tile)))
                .collect()
        } else {
            Vec::new()
        };
        self.cells.retain(|p, _| in_bounds(p));
        self.asset_slots.rebuild(&self.cells);
        self.options.retain(|p, _| in_bounds(p));
        self.animations.retain(|p, _| in_bounds(p));
        self.authored_bounds = Some(extent);
        self.refresh_changed_scripts(&removed);
        Ok(())
    }
    pub fn get_tiles_block_into(
        &self,
        origin: [i32; 2],
        size: [usize; 2],
        out: &mut [Option<Tile2D>],
    ) -> Result<usize> {
        Ok(read_tile_block_into(
            [origin[0], origin[1], 0],
            [size[0], size[1], 1],
            out,
            |_| Some(self),
        ))
    }
    pub fn get_tiles_block_in<A: Allocator>(
        &self,
        origin: [i32; 2],
        size: [usize; 2],
        allocator: A,
    ) -> Result<AllocVec<Option<Tile2D>, A>> {
        read_tile_block_in(
            [origin[0], origin[1], 0],
            [size[0], size[1], 1],
            |_| Some(self),
            allocator,
        )
    }
    /// Sparse X-fast order. When within_bounds is false the endpoints describe a linear range.
    pub fn tiles_region_in<A: Allocator + Clone>(
        &self,
        extent: GridRect2D,
        within_bounds: bool,
        allocator: A,
    ) -> Result<(AllocVec<[i32; 2], A>, AllocVec<Tile2D, A>)> {
        validate_bounds(extent)?;
        let [x, y] = extent.position.to_array();
        let [w, h] = extent.size.to_array();
        let (positions, tiles) = read_tile_region_in(
            [x, y, 0],
            [w as usize, h as usize, 1],
            [(0, self)],
            within_bounds,
            allocator.clone(),
        )?;
        let mut xy = AllocVec::new_in(allocator);
        xy.try_reserve_exact(positions.len())?;
        xy.extend(positions.into_iter().map(|[x, y, _]| [x, y]));
        Ok((xy, tiles))
    }
}
pub fn tile_array_in<A: Allocator>(
    len: usize,
    allocator: A,
) -> Result<AllocVec<Option<Tile2D>, A>> {
    let mut out = AllocVec::new_in(allocator);
    out.try_reserve_exact(len)?;
    out.resize(len, None);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_flood_regions_include_the_seed_and_preserve_tile_identity() -> Result<()> {
        let cases = include_str!("testdata/unity_flood_xy.txt");
        let a = Tile2D::default().with_new_asset_id()?;
        let b = Tile2D::default().with_new_asset_id()?;
        for (case, expected) in cases.lines().enumerate() {
            let mut map = Tilemap2D::default();
            let mut p = [0, (case % 2) as i32];
            match case {
                0 => {}
                1..=4 => {
                    map.set_tiles(&[([-2, -2], Some(a)), ([2, 2], Some(a))])?;
                    if case == 2 {
                        p = [4, -3];
                    }
                    if case == 3 {
                        map.set_tile([2, 2], None)?;
                    }
                    if case == 4 {
                        map.compress_bounds()?;
                    }
                }
                5..=10 => {
                    let neighbor = [
                        p[0] + if case < 7 { 1 } else { -1 },
                        p[1] + if case % 3 == 0 { -1 } else { 1 },
                    ];
                    map.set_tiles(&[(p, Some(a)), (neighbor, Some(a))])?;
                }
                _ => {
                    map.set_tiles(&[(p, Some(a)), ([1, p[1]], Some(a))])?;
                }
            }
            map.flood_fill_from(
                p,
                match case {
                    11 => None,
                    12 => Some(a),
                    _ => Some(b),
                },
            )?;
            let bounds = map.map_bounds();
            let mut occupied: Vec<_> = map.cells.iter().collect();
            occupied.sort_by_key(|(p, _)| (p[1], p[0]));
            let contents = occupied
                .iter()
                .map(|(p, t)| {
                    format!(
                        "{},{}={}",
                        p[0],
                        p[1],
                        if t.asset_id == a.asset_id { "A" } else { "B" }
                    )
                })
                .collect::<Vec<_>>()
                .join(" ");
            assert_eq!(
                format!(
                    "{} {} {} {}|{}",
                    bounds.position.x, bounds.position.y, bounds.size.x, bounds.size.y, contents
                ),
                expected,
                "case {case}"
            );
        }

        let mut sparse = Tilemap2D::default();
        sparse.set_tiles(&[([-4000, -4000], Some(a)), ([4000, 4000], Some(b))])?;
        assert!(sparse.flood_fill_from([-4000, -4000], Some(b))?);
        let before = sparse.clone();
        assert!(sparse.flood_fill_from([0, 0], Some(b)).is_err());
        assert_eq!(sparse, before);
        Ok(())
    }

    #[test]
    fn live_flood_matches_unity_script_notifications_and_empty_fill_bounds() -> Result<()> {
        use super::super::{
            Grid2D,
            prefab_instances::TilePrefabInstances2D,
            script::{ScriptedTileAsset2D, TileScript2D, TileVisualData2D},
        };
        use std::{
            path::Path,
            sync::{Arc, Mutex},
        };
        struct Paint(u8, Arc<Mutex<Vec<String>>>);
        impl TileScript2D for Paint {
            fn refresh_tile(
                &self,
                _: &Tilemap2D,
                [x, y]: [i32; 2],
                mark: &mut dyn FnMut([i32; 2]),
            ) {
                self.1.lock().unwrap().push(format!("r{} {x},{y}", self.0));
                mark([x, y]);
            }
            fn get_tile_data(&self, _: &Tilemap2D, [x, y]: [i32; 2], _: &mut TileVisualData2D) {
                self.1.lock().unwrap().push(format!("d{} {x},{y}", self.0));
            }
        }
        let log = Arc::new(Mutex::new(Vec::new()));
        let mut map = Tilemap2D::default();
        let a = ScriptedTileAsset2D::load(Default::default(), Paint(1, log.clone()))?;
        let b = ScriptedTileAsset2D::load(Default::default(), Paint(2, log.clone()))?;
        map.bind_tile_script(&a);
        map.bind_tile_script(&b);
        for y in 0..4 {
            for x in 0..5 {
                map.set_tile(
                    [x, y],
                    Some(if x == 2 && y > 0 { b.tile() } else { a.tile() }),
                )?;
            }
        }
        log.lock().unwrap().clear();
        let mut world = hecs::World::new();
        let owner = world.spawn((
            map,
            Grid2D::default(),
            crate::components::Transform::default(),
        ));
        let mut instances = TilePrefabInstances2D::default();
        let mut assets = crate::assets::Assets::default();
        let mut live = instances.edit_map(&mut world, owner, Path::new("."), &mut assets, true)?;
        assert!(live.flood_fill([3, 2], Some(b.tile()))?);
        assert!(!live.flood_fill([3, 2], Some(b.tile()))?);
        assert!(live.flood_fill([-2, -3], None)?);
        assert_eq!(
            log.lock().unwrap().as_slice(),
            include_str!("testdata/unity_flood_order.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        assert_eq!(
            world.get::<&Tilemap2D>(owner)?.map_bounds(),
            GridRect2D::new(IVec2::new(-2, -3), IVec2::new(7, 7))
        );
        Ok(())
    }

    #[test]
    fn tile_anchor_converts_separately_and_box_fill_clips_at_retained_edges() -> Result<()> {
        use super::super::grid_coordinates::{CellLayout2D, GridCoordinates2D};
        let mut m = Tilemap2D {
            tile_anchor: Some(glam::Vec3::new(0.3, 1.3, 0.7)),
            ..Default::default()
        };
        let grid = GridCoordinates2D {
            layout: CellLayout2D::Hexagon,
            size: glam::Vec3::new(2., 3., 4.),
            gap: glam::Vec3::new(0.3, 0.6, 0.8),
            swizzle: super::super::CellSwizzle::Xyz,
        };
        assert!(
            m.cell_center_local(grid, glam::IVec3::new(1, 3, 2))
                .abs_diff_eq(glam::Vec3::new(4.6, 9.675, 10.8), 0.0001)
        );
        let iso = GridCoordinates2D {
            layout: CellLayout2D::IsometricZAsY,
            ..grid
        };
        assert!(
            m.cell_center_local(iso, glam::IVec3::new(1, 3, 2))
                .abs_diff_eq(glam::Vec3::new(-3.2458, 28.2196, 12.4), 0.0001)
        );
        let tile = Tile2D::default().with_new_asset_id()?;
        m.box_fill_from([1, 1], Some(tile), [0, 0], [2, 2])?;
        assert_eq!(m.cells.len(), 4);
        let edited = Tile2D {
            tint: [0.5; 4],
            ..tile
        };
        assert!(m.contains_tile(edited));
        m.swap_tile(edited, None)?;
        assert!(m.cells.is_empty());
        Ok(())
    }
    #[test]
    fn resident_block_read_matches_unity_buffer_and_empty_extent_results() -> Result<()> {
        let mut m = Tilemap2D::default();
        let a = Tile2D::new_tile_asset()?;
        let b = Tile2D::new_tile_asset()?;
        let marker = Tile2D::new_tile_asset()?;
        m.set_tile([-2, -1], Some(a))?;
        m.set_tile([0, 0], Some(b))?;
        let labels = |tiles: &[Option<Tile2D>]| {
            tiles
                .iter()
                .map(|t| {
                    if *t == Some(a) {
                        'A'
                    } else if *t == Some(b) {
                        'B'
                    } else if *t == Some(marker) {
                        '*'
                    } else {
                        '.'
                    }
                })
                .collect::<String>()
        };
        for line in include_str!("testdata/unity_tile_block_read.txt").lines() {
            let mut fields = line.split_whitespace();
            let size = [
                fields.next().unwrap().parse()?,
                fields.next().unwrap().parse()?,
            ];
            if fields.next() != Some("1") {
                continue;
            }
            let n = fields.next().unwrap();
            if n == "dense" {
                assert_eq!(
                    labels(&m.get_tiles_block([-2, -1], size)?),
                    fields.next().unwrap_or("")
                );
            } else {
                let mut buf = vec![Some(marker); n.parse()?];
                let expected: usize = fields.next().unwrap().parse()?;
                assert_eq!(m.get_tiles_block_into([-2, -1], size, &mut buf)?, expected);
                assert_eq!(labels(&buf), fields.next().unwrap_or(""));
            }
        }
        let large = m.get_tiles_block([-2, -1], [257, 257])?;
        assert_eq!(large.len(), 66049);
        assert_eq!(large[0], Some(a));
        assert_eq!(large[259], Some(b));
        let mut tiny = [Some(marker); 2];
        assert_eq!(
            m.get_tiles_block_into([-2, -1], [usize::MAX, usize::MAX], &mut tiny)?,
            2
        );
        assert_eq!(tiny, [Some(a), None]);
        Ok(())
    }

    #[test]
    fn layered_block_order_matches_unity_at_every_buffer_length() -> Result<()> {
        let mut maps = std::array::from_fn::<_, 3, _>(|_| Tilemap2D::default());
        let mut assets = Vec::new();
        for (z, map) in maps.iter_mut().enumerate() {
            for y in 0..2 {
                for x in 0..4 {
                    let t = Tile2D::new_tile_asset()?;
                    assets.push(t);
                    map.set_tile([x - 2, y - 1], Some(t))?;
                }
            }
            assert_eq!(assets.len(), (z + 1) * 8);
        }
        let marker = Tile2D::new_tile_asset()?;
        let labels = |tiles: &[Option<Tile2D>]| {
            tiles
                .iter()
                .map(|t| {
                    if *t == Some(marker) {
                        '*'
                    } else {
                        assets
                            .iter()
                            .position(|v| Some(*v) == *t)
                            .map_or('.', |i| (b'A' + i as u8) as char)
                    }
                })
                .collect::<String>()
        };
        for line in include_str!("testdata/unity_tile_block_order.txt").lines() {
            let mut fields = line.split_whitespace();
            let size = [
                fields.next().unwrap().parse()?,
                fields.next().unwrap().parse()?,
                fields.next().unwrap().parse()?,
            ];
            let origin = [-2, -1, if size[2] == 3 { -1 } else { 0 }];
            let layer_at = |z: i32| maps.get((z + 1) as usize);
            let mode = fields.next().unwrap();
            if mode == "dense" {
                assert_eq!(
                    labels(&read_tile_block(origin, size, layer_at)?),
                    fields.next().unwrap_or("")
                );
            } else {
                let mut out = vec![Some(marker); mode.parse()?];
                let written = read_tile_block_into(origin, size, &mut out, layer_at);
                assert_eq!(written, fields.next().unwrap().parse::<usize>()?);
                assert_eq!(labels(&out), fields.next().unwrap_or(""));
            }
        }
        Ok(())
    }

    #[test]
    fn labelled_tile_arrays_match_unity_rectangle_and_inclusive_range_endpoints() -> Result<()> {
        use std::collections::BTreeMap;
        let coords = [
            [-2, -1, -1],
            [0, 0, 1],
            [-1, -1, 0],
            [0, -1, 1],
            [-2, 0, 0],
            [4, -1, 1],
            [-4, 0, -1],
            [-2, 0, 3],
            [-2, 0, -3],
            [1, 0, 0],
            [1, 0, 1],
            [1, 0, 2],
            [1, 1, 0],
            [1, 1, 1],
            [1, 1, 2],
            [-2, -1, 0],
        ];
        let mut maps = BTreeMap::<i32, Tilemap2D>::new();
        let mut names = BTreeMap::new();
        for (i, [x, y, z]) in coords.into_iter().enumerate() {
            let tile = Tile2D::new_tile_asset()?;
            names.insert(tile.identity(), char::from(b'A' + i as u8));
            maps.entry(z).or_default().set_tile([x, y], Some(tile))?;
        }
        let label = crate::memory::MemoryLabel::new("tile region read");
        for line in include_str!("testdata/unity_tile_array_ranges.txt").lines() {
            let mut fields = line.split_whitespace();
            let size = [
                fields.next().unwrap().parse()?,
                fields.next().unwrap().parse()?,
                fields.next().unwrap().parse()?,
            ];
            let origin = [-2, -1, if size[2] == 3 { -1 } else { 0 }];
            let mode = fields.next().unwrap();
            if mode == "dense" {
                let out = read_tile_block_in(origin, size, |z| maps.get(&z), label.clone())?;
                assert_eq!(
                    out.iter()
                        .map(|t| t.map_or('.', |v| names[&v.identity()]))
                        .collect::<String>(),
                    fields.next().unwrap_or("")
                );
                assert_eq!(
                    label.reserved_bytes(),
                    out.capacity() * std::mem::size_of::<Option<Tile2D>>()
                );
            } else {
                let (pos, tiles) = read_tile_region_in(
                    origin,
                    size,
                    maps.iter().map(|(&z, m)| (z, m)),
                    mode == "True",
                    label.clone(),
                )?;
                let entries: Vec<_> = pos
                    .iter()
                    .zip(&tiles)
                    .map(|([x, y, z], t)| format!("{x},{y},{z}={}", names[&t.identity()]))
                    .collect();
                assert_eq!(entries, fields.collect::<Vec<_>>(), "{line}");
            }
            assert_eq!(label.reserved_bytes(), 0);
        }
        Ok(())
    }

    #[test]
    fn signed_row_and_column_shifts_match_unity_xy_positions_and_extents() -> Result<()> {
        for line in include_str!("testdata/unity_tile_shift_xy.txt").lines() {
            let mut fields = line.split_whitespace();
            let insert = fields.next() == Some("True");
            let _z = fields.next();
            let count = [
                fields.next().unwrap().parse()?,
                fields.next().unwrap().parse()?,
            ];
            let bounds = fields.next().unwrap();
            let mut m = Tilemap2D::default();
            let mut names = std::collections::BTreeMap::new();
            for y in -2..=2 {
                for x in -2..=2 {
                    let t = Tile2D::new_tile_asset()?;
                    names.insert(t.identity(), char::from(b'A' + ((y + 2) * 5 + x + 2) as u8));
                    m.set_tile([x, y], Some(t))?;
                }
            }
            if insert {
                m.insert_cells_signed([0, 0], count)?;
            } else {
                m.delete_cells_signed([0, 0], count)?;
            }
            let r = m.map_bounds();
            assert_eq!(
                format!(
                    "{},{},{},{}",
                    r.position.x, r.position.y, r.size.x, r.size.y
                ),
                bounds
            );
            let mut positions = Vec::new();
            for y in -4..=5 {
                for x in -4..=5 {
                    if let Some(tile) = m.get_tile([x, y]) {
                        positions.push(format!("{x},{y}={}", names[&tile.identity()]));
                    }
                }
            }
            assert_eq!(positions, fields.collect::<Vec<_>>(), "{line}");
        }
        Ok(())
    }

    #[test]
    fn insertions_match_unity_beyond_retained_and_empty_bounds() -> Result<()> {
        let t = Tile2D::default();
        for line in include_str!("testdata/unity_tile_shift_bounds.txt").lines() {
            let mut fields = line.split_whitespace();
            let mode = fields.next().unwrap();
            if fields.next() != Some("True") {
                continue;
            }
            let at = fields.next().unwrap().parse()?;
            let n = fields.next().unwrap().parse()?;
            let mut m = Tilemap2D::default();
            if mode != "0" {
                m.set_tile([-2, 0], Some(t))?;
                m.set_tile([2, 0], Some(t))?;
                if mode == "2" {
                    m.set_tile([2, 0], None)?;
                }
            }
            m.insert_cells_signed([at, 0], [n, 0])?;
            let b = m.map_bounds();
            assert_eq!(
                b.position.x,
                fields.next().unwrap().parse::<i32>()?,
                "{line}"
            );
            assert_eq!(b.size.x, fields.next().unwrap().parse::<i32>()?, "{line}");
            assert_eq!(
                m.cells.keys().map(|p| p[0].to_string()).collect::<Vec<_>>(),
                fields.collect::<Vec<_>>(),
                "{line}"
            );
        }
        Ok(())
    }

    #[test]
    fn shifted_cell_keeps_color_and_transform_and_recovers_authored_flags_and_collider()
    -> Result<()> {
        use super::super::{TileColliderType2D, TileFlags2D, TileSpriteBinding2D};
        for insert in [false, true] {
            for visible in [false, true] {
                for locked in [false, true] {
                    let t = Tile2D {
                        flags: TileFlags2D {
                            lock_color: locked,
                            lock_transform: locked,
                            ..Default::default()
                        },
                        collider_type: TileColliderType2D::None,
                        sprite_binding: if visible {
                            TileSpriteBinding2D::Atlas
                        } else {
                            TileSpriteBinding2D::None
                        },
                        ..Tile2D::new_tile_asset()?
                    };
                    let mut m = Tilemap2D::default();
                    for p in [[-1, 0], [1, 0]] {
                        m.set_tile(p, Some(t))?;
                        m.set_tile_flags(p, Default::default())?;
                        m.set_color(p, [0., 0., 1., 1.])?;
                        m.set_tile_matrix(p, glam::Affine2::from_translation(glam::Vec2::X * 3.))?;
                        m.set_collider_type(p, TileColliderType2D::Grid)?;
                        m.set_tile_flags(
                            p,
                            TileFlags2D {
                                lock_color: true,
                                ..Default::default()
                            },
                        )?;
                    }
                    if insert {
                        m.insert_cells([0, 0], [1, 0])?;
                    } else {
                        m.delete_cells([0, 0], [1, 0])?;
                    }
                    let end = [if insert { 2 } else { 0 }, 0];
                    assert_eq!(m.cell_color(end), [0., 0., 1., 1.]);
                    assert_eq!(
                        m.cell_visual_matrix(Default::default(), end).translation.x,
                        3.
                    );
                    assert_eq!(m.tile_flags(end), t.flags);
                    assert_eq!(m.get_collider_type(end), TileColliderType2D::None);
                    assert_eq!(m.get_collider_type([-1, 0]), TileColliderType2D::Grid);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn shift_notifications_observe_two_native_snapshots_even_for_identical_resources() -> Result<()>
    {
        use super::super::script::{ScriptedTileAsset2D, TileScript2D};
        use std::sync::{Arc, Mutex};
        struct Probe(Arc<Mutex<Vec<String>>>);
        impl TileScript2D for Probe {
            fn refresh_tile(&self, map: &Tilemap2D, p: [i32; 2], mark: &mut dyn FnMut([i32; 2])) {
                let snapshot: String = (-3..=3)
                    .map(|x| {
                        if map.get_tile([x, 0]).is_some() {
                            '1'
                        } else {
                            '0'
                        }
                    })
                    .collect();
                self.0
                    .lock()
                    .unwrap()
                    .push(format!("r{},{}:{snapshot}", p[0], p[1]));
                mark(p);
            }
        }
        let log = Arc::new(Mutex::new(Vec::new()));
        let tile = ScriptedTileAsset2D::load(Tile2D::default(), Probe(log.clone()))?;
        for line in include_str!("testdata/unity_tile_shift_snapshots.txt").lines() {
            let mut fields = line.split_whitespace();
            let insert = fields.next() == Some("True");
            let n = fields.next().unwrap().parse()?;
            let mut map = Tilemap2D::default();
            map.bind_tile_script(&tile);
            for y in 0..2 {
                for x in -2..=2 {
                    map.set_tile([x, y], Some(tile.tile()))?;
                }
            }
            log.lock().unwrap().clear();
            if insert {
                map.insert_cells_signed([0, 0], [n, 0])?;
            } else {
                map.delete_cells_signed([0, 0], [n, 0])?;
            }
            assert_eq!(
                log.lock().unwrap().as_slice(),
                fields
                    .filter(|event| event.starts_with('r'))
                    .collect::<Vec<_>>(),
                "{line}"
            );
        }
        Ok(())
    }

    #[test]
    fn native_shift_callback_order_changes_at_five_moved_cells() -> Result<()> {
        use super::super::script::{
            ScriptedTileAsset2D, TileInstance2D, TileScript2D, TileVisualData2D,
        };
        use std::sync::{Arc, Mutex};
        struct Probe(Arc<Mutex<Vec<String>>>);
        impl Probe {
            fn event(&self, kind: char, [x, y]: [i32; 2]) {
                self.0.lock().unwrap().push(format!("{kind}{x},{y}"));
            }
        }
        impl TileScript2D for Probe {
            fn get_tile_data(&self, _: &Tilemap2D, p: [i32; 2], _: &mut TileVisualData2D) {
                self.event('d', p);
            }
            fn get_tile_animation_data(
                &self,
                _: &Tilemap2D,
                p: [i32; 2],
            ) -> Option<super::super::TileAnimation2D> {
                self.event('a', p);
                None
            }
            fn start_up(&self, _: &Tilemap2D, p: [i32; 2], _: Option<TileInstance2D<'_>>) -> bool {
                self.event('s', p);
                true
            }
        }
        let log = Arc::new(Mutex::new(Vec::new()));
        let tile = ScriptedTileAsset2D::load(Tile2D::new_tile_asset()?, Probe(log.clone()))?;
        for line in include_str!("testdata/unity_tile_shift_batch_count.txt").lines() {
            let mut fields = line.split_whitespace();
            let cols: i32 = fields.next().unwrap().parse()?;
            let n = fields.next().unwrap().parse()?;
            let mut map = Tilemap2D::default();
            map.bind_tile_script(&tile);
            for x in -cols..cols {
                map.set_tile([x, 0], Some(tile.tile()))?;
            }
            log.lock().unwrap().clear();
            map.insert_cells_signed([0, 0], [n, 0])?;
            assert_eq!(
                log.lock().unwrap().as_slice(),
                fields.collect::<Vec<_>>(),
                "{line}"
            );
        }
        Ok(())
    }

    #[test]
    fn block_writes_ignore_surplus_tiles_and_reject_short_buffers_before_editing() -> Result<()> {
        let mut values = Vec::new();
        for _ in 0..24 {
            values.push(Some(Tile2D::new_tile_asset()?));
        }
        for line in include_str!("testdata/unity_tile_block_write.txt").lines() {
            let mut fields = line.split_whitespace();
            let size = [
                fields.next().unwrap().parse()?,
                fields.next().unwrap().parse()?,
            ];
            if fields.next() != Some("1") {
                continue;
            }
            let n: usize = fields.next().unwrap().parse()?;
            let _ = fields.next();
            let mut m = Tilemap2D::default();
            assert_eq!(
                m.set_tiles_block([-2, -1], size, &values[..n]).is_err(),
                n < size[0] * size[1]
            );
            let dense = m.get_tiles_block([-2, -1], size)?;
            let letters: String = dense
                .iter()
                .map(|tile| {
                    values
                        .iter()
                        .position(|v| tile == v)
                        .map_or('.', |i| char::from(b'A' + i as u8))
                })
                .collect();
            assert_eq!(letters, fields.next().unwrap_or(""), "{line}");
        }
        Ok(())
    }

    #[test]
    fn native_block_write_overloads_match_buffer_lengths_and_preserve_layers_on_error() -> Result<()>
    {
        let values = (0..24)
            .map(|_| Tile2D::new_tile_asset().map(Some))
            .collect::<Result<Vec<_>>>()?;
        for (exact, fixture) in [
            (false, include_str!("testdata/unity_tile_block_write.txt")),
            (
                true,
                include_str!("testdata/unity_tile_array_block_write.txt"),
            ),
        ] {
            for line in fixture.lines() {
                let mut fields = line.split_whitespace();
                let size = [
                    fields.next().unwrap().parse()?,
                    fields.next().unwrap().parse()?,
                    fields.next().unwrap().parse()?,
                ];
                let origin = [-2, -1, if size[2] == 3 { -1 } else { 0 }];
                let n: usize = fields.next().unwrap().parse()?;
                let status = fields.next().unwrap();
                let mut maps = std::collections::BTreeMap::new();
                if exact {
                    assert_eq!(
                        write_tile_array_block(&mut maps, origin, size, &values[..n]).is_err(),
                        status != "ok"
                    );
                } else {
                    assert_eq!(
                        write_tile_block(&mut maps, origin, size, &values[..n]).is_err(),
                        n < size.iter().product::<usize>()
                    );
                }
                let read = read_tile_block(origin, size, |z| maps.get(&z))?;
                let letters: String = read
                    .iter()
                    .map(|tile| {
                        values
                            .iter()
                            .position(|v| v == tile)
                            .map_or('.', |i| char::from(b'A' + i as u8))
                    })
                    .collect();
                assert_eq!(letters, fields.next().unwrap_or(""), "{line}");
            }
        }
        let mut maps = std::collections::BTreeMap::new();
        let bad = Tile2D {
            uv: [f32::NAN; 4],
            ..Tile2D::default()
        };
        assert!(write_tile_block(&mut maps, [0; 3], [1, 1, 2], &[values[0], Some(bad)]).is_err());
        assert!(maps.is_empty());
        Ok(())
    }

    #[test]
    fn layered_writes_match_unity_notification_and_lifecycle_order() -> Result<()> {
        use super::super::script::{
            ScriptedTileAsset2D, TileInstance2D, TileScript2D, TileVisualData2D,
        };
        use std::sync::{Arc, Mutex};
        struct Probe(i32, Arc<Mutex<Vec<String>>>, bool);
        impl Probe {
            fn record(&self, kind: char, [x, y]: [i32; 2]) {
                self.1
                    .lock()
                    .unwrap()
                    .push(format!("{kind}{x},{y},{}", self.0));
            }
        }
        impl TileScript2D for Probe {
            fn refresh_tile(&self, _: &Tilemap2D, p: [i32; 2], mark: &mut dyn FnMut([i32; 2])) {
                self.record('r', p);
                mark(p);
            }
            fn get_tile_data(&self, _: &Tilemap2D, p: [i32; 2], data: &mut TileVisualData2D) {
                data.prefab = self.2.then(|| "Plant.prefab".into());
                self.record('d', p);
            }
            fn get_tile_animation_data(
                &self,
                _: &Tilemap2D,
                p: [i32; 2],
            ) -> Option<super::super::TileAnimation2D> {
                self.record('a', p);
                None
            }
            fn start_up(
                &self,
                _: &Tilemap2D,
                p: [i32; 2],
                object: Option<TileInstance2D<'_>>,
            ) -> bool {
                if self.2 {
                    self.1.lock().unwrap().push(format!(
                        "s{},{},{}={}",
                        p[0],
                        p[1],
                        self.0,
                        if object.is_some() { "yes" } else { "no" }
                    ));
                } else {
                    self.record('s', p);
                }
                true
            }
        }
        let root = tempfile::tempdir()?;
        let scene: crate::scene::Scene = ron::from_str(
            r#"(objects:[(name:"Plant",transform:(position:(0,0,0),rotation:(0,0,0,1),scale:(1,1,1)),sprite:(size:(1,1),uv:(0,0,1,1),tint:(1,1,1,1),flip_x:false),collider:None)])"#,
        )?;
        crate::prefab::PrefabAsset::capture(&scene, 0)?
            .save_new(root.path().join("Plant.prefab"))?;
        for (live, fixture) in [
            (
                false,
                include_str!("testdata/unity_layer_block_callbacks.txt"),
            ),
            (
                true,
                include_str!("testdata/unity_layer_prefab_callbacks.txt"),
            ),
        ] {
            for line in fixture.lines() {
                let mut words = line.split_whitespace();
                let w: usize = words.next().unwrap().parse()?;
                let h: usize = words.next().unwrap().parse()?;
                for exact in [false, true] {
                    let log = Arc::new(Mutex::new(Vec::new()));
                    let mut layers = std::collections::BTreeMap::new();
                    let mut pair = Vec::new();
                    for z in [-1, 0] {
                        let asset = ScriptedTileAsset2D::load(
                            Tile2D::new_tile_asset()?,
                            Probe(z, log.clone(), live),
                        )?;
                        let mut map = Tilemap2D::default();
                        map.bind_tile_script(&asset);
                        layers.insert(z, map);
                        pair.push(Some(asset.tile()));
                    }
                    let input = pair.repeat(w * h);
                    if live {
                        let mut world = hecs::World::new();
                        let owners = layers
                            .into_iter()
                            .map(|(z, m)| {
                                (
                                    z,
                                    world.spawn((
                                        m,
                                        super::super::Grid2D::default(),
                                        crate::components::Transform::default(),
                                    )),
                                )
                            })
                            .collect();
                        let mut instances =
                            super::super::prefab_instances::TilePrefabInstances2D::default();
                        let mut assets = crate::assets::Assets::default();
                        let mut maps = instances.edit_layers(
                            &mut world,
                            &owners,
                            root.path(),
                            &mut assets,
                            false,
                        )?;
                        if exact {
                            maps.set_tile_array_block([-1, 0, -1], [w, h, 2], &input)?;
                        } else {
                            maps.set_tiles_block([-1, 0, -1], [w, h, 2], &input)?;
                        }
                        for (&z, &owner) in &owners {
                            for y in 0..h {
                                for x in 0..w {
                                    assert!(
                                        instances
                                            .instantiated_object(
                                                &world,
                                                owner,
                                                [x as i32 - 1, y as i32]
                                            )
                                            .is_some(),
                                        "layer {z}"
                                    );
                                }
                            }
                        }
                    } else if exact {
                        write_tile_array_block(&mut layers, [-1, 0, -1], [w, h, 2], &input)?;
                    } else {
                        write_tile_block(&mut layers, [-1, 0, -1], [w, h, 2], &input)?;
                    }
                    assert_eq!(
                        log.lock().unwrap().as_slice(),
                        words.clone().collect::<Vec<_>>(),
                        "{line}"
                    );
                }
            }
        }
        let coords = [
            [1, 0, 0],
            [0, 1, -1],
            [1, 0, 0],
            [-1, 0, -1],
            [0, -1, 0],
            [0, 1, 0],
            [1, 0, -1],
            [1, 0, 0],
        ];
        for line in include_str!("testdata/unity_position_callbacks.txt").lines() {
            let mut words = line.split_whitespace();
            let exact = words.next() == Some("True");
            let count: usize = words.next().unwrap().parse()?;
            let log = Arc::new(Mutex::new(Vec::new()));
            let mut world = hecs::World::new();
            let mut owners = std::collections::BTreeMap::new();
            let mut values = std::collections::BTreeMap::new();
            for z in [-1, 0] {
                let mut map = Tilemap2D::default();
                for kind in 0..2 {
                    let t = ScriptedTileAsset2D::load(
                        Tile2D::new_tile_asset()?,
                        Probe(z, log.clone(), true),
                    )?;
                    map.bind_tile_script(&t);
                    values.insert((z, kind), t.tile());
                }
                owners.insert(
                    z,
                    world.spawn((
                        map,
                        super::super::Grid2D::default(),
                        crate::components::Transform::default(),
                    )),
                );
            }
            let tiles: Vec<_> = coords[..count]
                .iter()
                .enumerate()
                .map(|(i, p)| (i != 7).then_some(values[&(p[2], usize::from(i == 2))]))
                .collect();
            let mut instances = super::super::prefab_instances::TilePrefabInstances2D::default();
            let mut assets = crate::assets::Assets::default();
            let mut live =
                instances.edit_layers(&mut world, &owners, root.path(), &mut assets, false)?;
            if exact {
                live.set_tile_arrays(&coords[..count], &tiles)?;
            } else {
                live.set_tile_positions(&coords[..count], &tiles)?;
            }
            assert_eq!(
                log.lock().unwrap().as_slice(),
                words.collect::<Vec<_>>(),
                "{line}"
            );
        }
        Ok(())
    }

    #[test]
    fn native_and_managed_position_array_lengths_match_unity() -> Result<()> {
        let coords = [
            [0, 0, 0],
            [-1, 0, -1],
            [0, 0, 0],
            [0, 1, -1],
            [0, 0, -1],
            [0, -1, 0],
        ];
        let a = Tile2D::new_tile_asset()?;
        let b = Tile2D::new_tile_asset()?;
        for line in include_str!("testdata/unity_position_array_lengths.txt").lines() {
            let mut words = line.split_whitespace();
            let exact = words.next() == Some("True");
            let n: usize = words.next().unwrap().parse()?;
            let k: usize = words.next().unwrap().parse()?;
            let tiles: Vec<_> = (0..k).map(|i| Some(if i == 2 { b } else { a })).collect();
            let mut layers = std::collections::BTreeMap::new();
            let result = if exact {
                write_tile_arrays(&mut layers, &coords[..n], &tiles)
            } else {
                write_tile_positions(&mut layers, &coords[..n], &tiles)
            };
            assert_eq!(result.is_ok(), words.next() == Some("ok"), "{line}");
            let state: String = coords
                .iter()
                .map(
                    |&[x, y, z]| match layers.get(&z).and_then(|m| m.get_tile([x, y])) {
                        Some(t) if t == a => 'A',
                        Some(t) if t == b => 'B',
                        None => '.',
                        _ => unreachable!(),
                    },
                )
                .collect();
            assert_eq!(state, words.next().unwrap(), "{line}");
        }
        Ok(())
    }

    #[test]
    fn property_array_callbacks_read_native_color_and_matrix_before_final_overrides() -> Result<()>
    {
        use super::super::script::{
            ScriptedTileAsset2D, TileInstance2D, TileScript2D, TileVisualData2D,
        };
        use std::sync::{Arc, Mutex};
        struct Probe(i32, Arc<Mutex<Vec<String>>>);
        fn snapshot(m: &Tilemap2D, p: [i32; 2], z: i32, label: &str) -> String {
            let c = m.cell_color(p);
            let tx = m.cell_visual_matrix4(Default::default(), p).w_axis.x;
            format!("{label} {} {z} {} {} {tx}", p[0], c[0], c[2])
        }
        impl TileScript2D for Probe {
            fn get_tile_data(&self, _: &Tilemap2D, p: [i32; 2], d: &mut TileVisualData2D) {
                d.flags.lock_color = p[0] == 1;
                d.flags.lock_transform = p[0] == 1;
                d.tint = [1., 0., 0., 1.];
                d.transform = glam::Mat4::from_translation(glam::Vec3::X * 7.);
            }
            fn get_tile_animation_data(
                &self,
                m: &Tilemap2D,
                p: [i32; 2],
            ) -> Option<super::super::TileAnimation2D> {
                self.1
                    .lock()
                    .unwrap()
                    .push(snapshot(m, p, self.0, "animation"));
                None
            }
            fn start_up(&self, m: &Tilemap2D, p: [i32; 2], _: Option<TileInstance2D<'_>>) -> bool {
                self.1.lock().unwrap().push(snapshot(m, p, self.0, "start"));
                true
            }
        }
        let log = Arc::new(Mutex::new(Vec::new()));
        for n in [2, 6] {
            for ignore in [false, true] {
                log.lock().unwrap().push(format!(
                    "case {n} {}",
                    if ignore { "True" } else { "False" }
                ));
                let mut maps = std::collections::BTreeMap::new();
                let mut assets = std::collections::BTreeMap::new();
                for z in [-1, 0] {
                    let mut m = Tilemap2D::default();
                    let asset = ScriptedTileAsset2D::load(
                        Tile2D::new_tile_asset()?,
                        Probe(z, log.clone()),
                    )?;
                    m.bind_tile_script(&asset);
                    maps.insert(z, m);
                    assets.insert(z, asset.tile());
                }
                let mut positions = Vec::new();
                let mut values = Vec::new();
                let mut colors = Vec::new();
                let mut transforms = Vec::new();
                for i in 0..n {
                    let z = i % 2 - 1;
                    positions.push([i % 3, 0, z]);
                    values.push(Some(assets[&z]));
                    colors.push([-0.25, 0., (i + 1) as f32, 1.]);
                    transforms.push(glam::Mat4::from_translation(
                        glam::Vec3::X * (20 + i) as f32,
                    ));
                }
                write_tile_property_arrays(
                    &mut maps,
                    &positions,
                    &values,
                    &colors,
                    &transforms,
                    ignore,
                )?;
                for [x, y, z] in positions {
                    log.lock()
                        .unwrap()
                        .push(snapshot(&maps[&z], [x, y], z, "after"));
                }
            }
        }
        assert_eq!(
            log.lock().unwrap().as_slice(),
            include_str!("testdata/unity_layer_property_callbacks.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[test]
    fn retained_bounds_dense_holes_and_linear_ranges_match_tilemap() -> Result<()> {
        let mut m = Tilemap2D::default();
        for p in [[0, 0], [8, 0], [-2, 1], [1, 1], [5, 2]] {
            m.set_tile(p, Some(Tile2D::default()))?;
        }
        let rect = GridRect2D::from_xywh(0, 0, 3, 2);
        let global = allocator_api2::alloc::Global;
        assert_eq!(
            &*m.tiles_region_in(rect, true, global)?.0,
            &[[0, 0], [1, 1]]
        );
        assert_eq!(
            &*m.tiles_region_in(rect, false, global)?.0,
            &[[0, 0], [8, 0], [-2, 1], [1, 1]]
        );
        let mut dense = [None; 4];
        assert_eq!(m.get_tiles_block_into([0, 0], [3, 2], &mut dense)?, 4);
        assert!(dense[0].is_some() && dense[1..].iter().all(Option::is_none));
        m.set_tile([8, 0], None)?;
        assert_eq!(m.map_bounds(), GridRect2D::from_xywh(-2, 0, 11, 3));
        assert_eq!(m.compress_bounds()?, GridRect2D::from_xywh(-2, 0, 8, 3));
        m.resize_bounds(GridRect2D::from_xywh(1, 1, 1, 1))?;
        assert_eq!(m.cells.len(), 1);
        assert_eq!(m.map_bounds(), GridRect2D::from_xywh(1, 1, 1, 1));
        Ok(())
    }
}
