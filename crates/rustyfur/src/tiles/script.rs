mod rule_override;
pub use rule_override::fields::{RuleField2D,custom_rule_fields};
pub use rule_override::{RuleOverrideTile2D, RulePrefabOverridePair2D, RuleSpriteOverridePair2D};

use super::TileAnimation2D;
use super::{Tile2D, TileFlags2D, TileSpriteBinding2D, Tilemap2D};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// Script-provided visual properties of one cell. The asset identity remains with the tile.
#[derive(Clone, Debug, PartialEq)]
pub struct TileVisualData2D {
    pub prefab: Option<String>,
    pub collider: super::TileCollision2D,
    pub transform: glam::Mat4,
    pub sprite_binding: TileSpriteBinding2D,
    pub uv: [f32; 4],
    pub tint: [f32; 4],
    pub flags: TileFlags2D,
}

/// Live root object created for a tile. Components can be edited in the startup callback.
pub struct TileInstance2D<'w> {
    pub world: &'w hecs::World,
    pub entity: hecs::Entity,
}

impl TileInstance2D<'_> {
    fn parent_grid(&self) -> Option<super::Grid2D> {
        let parent = self.with_component(|p: &crate::components::SceneParent| p.0)?;
        crate::runtime_scenes::activity::with_component(
            self.world,
            parent,
            |grid: &super::Grid2D| *grid,
        )
    }

    /// Includes components of a prefab whose parent map is inactive.
    pub fn with_component<T: hecs::Component, R>(&self, read: impl FnOnce(&T) -> R) -> Option<R> {
        crate::runtime_scenes::activity::with_component(self.world, self.entity, read)
    }
    pub fn with_component_mut<T: hecs::Component, R>(
        &self,
        write: impl FnOnce(&mut T) -> R,
    ) -> Option<R> {
        crate::runtime_scenes::activity::with_component_mut(self.world, self.entity, write)
    }
}

/// Callback for both runtime playback and caller-owned animation data.
pub trait TileAnimationQuery2D {
    fn write_animation_data(&self, map: &Tilemap2D, cell: [i32; 2], data: &mut super::RuleAnimationData2D) -> anyhow::Result<bool>;
}

/// Runtime behavior shared by all maps that use a loaded tile asset.
pub trait TileScript2D: Send + Sync + std::any::Any {
    /// Rust scripts explicitly register their fields instead of using runtime reflection.
    fn rule_fields() -> &'static [RuleField2D<Self>] where Self: Sized { &[] }
    fn on_enable(&self, _asset_id: [u8; 16]) {}
    fn on_disable(&self, _asset_id: [u8; 16]) {}

    fn start_up(
        &self,
        _map: &Tilemap2D,
        _cell: [i32; 2],
        _object: Option<TileInstance2D<'_>>,
    ) -> bool {
        false
    }

    fn start_up_on_grid(
        &self,
        map: &Tilemap2D,
        _grid: super::Grid2D,
        cell: [i32; 2],
        object: Option<TileInstance2D<'_>>,
    ) -> bool {
        self.start_up(map, cell, object)
    }

    /// Select cells to recompute after placement, replacement or removal.
    fn refresh_tile(&self, _map: &Tilemap2D, cell: [i32; 2], refresh: &mut dyn FnMut([i32; 2])) {
        refresh(cell);
    }
    /// Implement this for scripts that return Unity-style animation fields and a success flag.
    fn animation_query(&self) -> Option<&dyn TileAnimationQuery2D> { None }

    fn get_tile_animation_data(&self, map: &Tilemap2D, cell: [i32; 2]) -> Option<TileAnimation2D> {
        let mut data = super::RuleAnimationData2D::default();
        if !self.animation_query()?.write_animation_data(map, cell, &mut data).ok()? {
            return None;
        }
        let mut clip = TileAnimation2D::from_sprites(data.frames?, data.speed).ok()?;
        clip.set_animation_phase(f64::from(data.start_time)).ok()?;
        clip.flags = data.flags;
        Some(clip)
    }

    /// Write properties into caller-owned data, retaining fields left untouched by the script.
    fn query_animation_data(&self, map: &Tilemap2D, cell: [i32; 2], data: &mut super::RuleAnimationData2D) -> anyhow::Result<bool> {
        if let Some(query) = self.animation_query() {
            return query.write_animation_data(map, cell, data);
        }
        let Some(clip) = self.get_tile_animation_data(map, cell) else { return Ok(false) };
        clip.write_animation_data(data);
        Ok(true)
    }

    /// Reads authored cells through Tilemap2D::get_tile, including neighboring cells.
    fn get_tile_data(&self, _map: &Tilemap2D, _cell: [i32; 2], _data: &mut TileVisualData2D) {}
}

struct LoadedTile {
    tile: Tile2D,
    id: [u8; 16],
    script: Box<dyn TileScript2D>,
}
impl Drop for LoadedTile {
    fn drop(&mut self) {
        self.script.on_disable(self.id);
    }
}

/// Clones share a single enable/disable lifetime, including references held by maps.
#[derive(Clone)]
pub struct ScriptedTileAsset2D(Arc<LoadedTile>);

impl ScriptedTileAsset2D {
    pub fn load(mut tile: Tile2D, script: impl TileScript2D) -> anyhow::Result<Self> {
        anyhow::ensure!(tile.valid(), "Invalid scripted tile");
        if tile.asset_id.is_none() {
            tile = tile.with_new_asset_id()?;
        }
        let id = tile.asset_id.expect("assigned tile asset ID");
        script.on_enable(id);
        Ok(Self(Arc::new(LoadedTile {
            tile,
            id,
            script: Box::new(script),
        })))
    }

    pub fn tile(&self) -> Tile2D {
        self.0.tile
    }
    pub fn id(&self) -> [u8; 16] {
        self.0.id
    }
}
impl PartialEq for ScriptedTileAsset2D {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl std::fmt::Debug for ScriptedTileAsset2D {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("ScriptedTileAsset2D")
            .field(&self.id())
            .finish()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct ScriptedPrefab {
    asset: [u8; 16],
    generation: u64,
    awaiting_instance: bool,
    batch_animation_ready: bool,
}

pub(super) struct BatchTileData {
    pub cell: [i32; 2],
    pub asset: ScriptedTileAsset2D,
    pub start_without_object: bool,
    data: TileVisualData2D,
}

/// Runtime bindings and derived cell data. Rebind scripts after loading a serialized map.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TileScripts2D {
    pub(super) rule_refresh:super::rule_refresh::RuleRefreshCache,
    pub(super) rule_grid: Option<super::Grid2D>,
    pub(super) selected_animations: BTreeMap<[i32; 2], (u16, usize)>,
    pub(super) visible_chunks: BTreeSet<[i32; 2]>,
    shifted_static_prefabs: BTreeMap<[i32; 2], u64>,
    next_generation: u64,
    prefabs: BTreeMap<[i32; 2], ScriptedPrefab>,
    assets: BTreeMap<[u8; 16], ScriptedTileAsset2D>,
    visuals: BTreeMap<[i32; 2], TileVisualData2D>,
    pub(super) animations: BTreeMap<[i32; 2], TileAnimation2D>,
}
impl Tilemap2D {
    /// Retrieve a tile by its concrete Rust type. Static tiles use Tile2D. A scripted
    /// cell supports its script type and its shared ScriptedTileAsset2D handle.
    pub fn get_tile_as<T: std::any::Any>(&self, cell: [i32; 2]) -> Option<&T> {
        use std::any::Any;
        let tile = self.cells.get(&cell)?;
        if let Some(asset) = tile
            .asset_id
            .and_then(|id| self.tile_scripts.assets.get(&id))
        {
            (asset as &dyn Any).downcast_ref().or_else(|| {
                let script: &dyn Any = asset.0.script.as_ref();
                script.downcast_ref()
            })
        } else {
            (tile as &dyn Any).downcast_ref()
        }
    }

    pub(super) fn script_transform(&self, cell: [i32; 2]) -> Option<glam::Mat4> {
        self.tile_scripts
            .visuals
            .get(&cell)
            .map(|data| data.transform)
    }
    pub(super) fn script_collider(&self, cell: [i32; 2]) -> Option<&super::TileCollision2D> {
        self.tile_scripts
            .visuals
            .get(&cell)
            .map(|data| &data.collider)
    }
    pub fn bind_tile_script(&mut self, asset: &ScriptedTileAsset2D) {
        if self.tile_scripts.assets.get(&asset.id()) == Some(asset) {
            return;
        }
        self.tile_scripts.rule_refresh.invalidate_inventory();
        self.tile_scripts.assets.insert(asset.id(), asset.clone());
        self.refresh_script_asset(asset.id());
    }
    pub fn unbind_tile_script(&mut self, id: [u8; 16]) {
        self.tile_scripts.rule_refresh.invalidate_inventory();
        self.tile_scripts.assets.remove(&id);
        self.refresh_script_asset(id);
    }
    fn refresh_script_asset(&mut self, id: [u8; 16]) {
        let cells: Vec<_> = self
            .cells
            .iter()
            .filter_map(|(&p, t)| (t.asset_id == Some(id)).then_some(p))
            .collect();
        for p in cells {
            self.refresh_tile(p);
        }
    }
    /// Recompute one cell immediately without recursively notifying neighbors.
    pub fn refresh_tile(&mut self, p: [i32; 2]) {
        self.refresh_tile_with_callbacks(p, None);
    }

    /// During a large structural move Unity loads all cell data, evaluates animations,
    /// and then runs startup callbacks for tiles without a pending prefab.
    pub(super) fn refresh_shifted_tiles(&mut self, positions: &[[i32; 2]], moved_count: usize) {
        if moved_count <= 4 {
            self.refresh_tiles(positions);
            return;
        }
        let starts = self.prepare_batch_refresh(positions);
        for p in starts {
            self.start_up_tile(p, None);
        }
    }

    pub(super) fn prepare_batch_refresh(&mut self, positions: &[[i32; 2]]) -> Vec<[i32; 2]> {
        let mut callbacks = Vec::new();
        for &p in positions {
            self.refresh_tile_with_callbacks(p, Some(&mut callbacks));
        }
        let mut starts = Vec::new();
        for update in &callbacks {
            self.refresh_batch_animation(update.cell, &update.asset);
        }
        for update in callbacks {
            if update.start_without_object {
                starts.push(update.cell);
            }
            self.publish_tile_data(update.cell, update.data);
        }
        starts
    }

    pub(super) fn refresh_batch_animation(&mut self, p: [i32; 2], asset: &ScriptedTileAsset2D) {
        self.refresh_script_animation(p, asset);
        if let Some(state) = self.tile_scripts.prefabs.get_mut(&p) {
            state.batch_animation_ready = state.awaiting_instance;
        }
    }
    pub(super) fn publish_batch_cell(&mut self, update: BatchTileData) {
        self.publish_tile_data(update.cell, update.data);
    }
    fn publish_tile_data(&mut self, p: [i32; 2], data: TileVisualData2D) {
        if let Some(options) = self.options.get_mut(&p) {
            options.tint_override = None;
            options.set_matrix4(data.transform);
            options.collider = data.collider.clone();
            options.flags = data.flags;
        }
        self.tile_scripts.visuals.insert(p, data);
    }
    pub(super) fn refresh_tile_with_callbacks(
        &mut self,
        p: [i32; 2],
        batch: Option<&mut Vec<BatchTileData>>,
    ) {
        let source = self.get_tile(p);
        if let Some(options) = self.options.get_mut(&p) {
            options.collider_override = None;
        }
        if let Some((tile, asset)) = source
            .and_then(|tile| Some((tile, self.tile_scripts.assets.get(&tile.asset_id?)?.clone())))
        {
            let selected = self.builtin_sprite_override(p).and_then(|_| {
                let id = tile.rule?;
                self.selected_animation(self.tile_scripts.rule_grid.unwrap_or_default(), p, id)
                    .map(|(index, _)| (id,index))
            });
            if let Some(choice) = selected {
                self.tile_scripts.selected_animations.insert(p,choice);
            } else {
                self.tile_scripts.selected_animations.remove(&p);
            }
            let mut data = TileVisualData2D {
                prefab: self.tile_prefabs.get(&tile.identity()).cloned(),
                collider: tile.collider_type.collision().clone(),
                transform: glam::Mat4::IDENTITY,
                sprite_binding: tile.sprite_binding,
                uv: tile.uv,
                tint: tile.tint,
                flags: tile.flags,
            };
            asset.0.script.get_tile_data(self, p, &mut data);
            if let Some(previous) = self
                .tile_scripts
                .visuals
                .get(&p)
                .filter(|previous| previous.sprite_binding != TileSpriteBinding2D::None)
            {
                if !data.flags.lock_color {
                    data.tint = previous.tint;
                }
                if !data.flags.lock_transform {
                    data.transform = self
                        .options
                        .get(&p)
                        .map_or(previous.transform, |o| o.matrix4());
                }
            }
            let previous = self.tile_scripts.visuals.get(&p);
            let had_sprite =
                previous.is_some_and(|old| old.sprite_binding != TileSpriteBinding2D::None);
            let same_prefab = previous.is_some_and(|old| old.prefab == data.prefab);
            let old_instance = self.tile_scripts.prefabs.get(&p).copied();
            let reuse = same_prefab
                && old_instance.is_some_and(|old| had_sprite || old.asset == asset.id());
            let mut start_without_object = !had_sprite || !same_prefab;
            let awaiting = if data.prefab.is_some() {
                let state = if reuse {
                    let mut state = old_instance.unwrap();
                    state.asset = asset.id();
                    state
                } else {
                    self.tile_scripts.next_generation += 1;
                    ScriptedPrefab {
                        asset: asset.id(),
                        generation: self.tile_scripts.next_generation,
                        awaiting_instance: true,
                        batch_animation_ready: false,
                    }
                };
                self.tile_scripts.prefabs.insert(p, state);
                start_without_object &= reuse && !state.awaiting_instance;
                state.awaiting_instance
            } else {
                self.tile_scripts.prefabs.remove(&p);
                false
            };
            if let Some(callbacks) = batch {
                if awaiting {
                    self.tile_scripts.animations.remove(&p);
                }
                callbacks.push(BatchTileData {
                    cell: p,
                    asset,
                    start_without_object,
                    data,
                });
                return;
            }
            self.publish_tile_data(p, data);
            if start_without_object {
                asset.0.script.start_up(self, p, None);
            }
            if !awaiting {
                self.refresh_script_animation(p, &asset);
                return;
            }
        } else {
            self.tile_scripts.prefabs.remove(&p);
            let flags = source.map(|tile|self.default_tile_flags(tile)).unwrap_or_default();
            if let (Some(tile), Some(options)) = (source, self.options.get_mut(&p)) {
                if tile.flags.lock_color || tile.sprite_binding == TileSpriteBinding2D::None {
                    options.tint_override = None;
                }
                options.flags = flags;
            }
            if self.tile_scripts.visuals.remove(&p).is_some() {
                if let Some(options) = self.options.get_mut(&p) {
                    options.set_matrix4(glam::Mat4::IDENTITY);
                    options.collider = source.map_or(super::TileCollision2D::None, |t| {
                        t.collider_type.collision().clone()
                    });
                    options.flags = flags;
                    if *options
                        == (super::TileCellOptions2D {
                            flags: options.flags,
                            ..Default::default()
                        })
                    {
                        self.options.remove(&p);
                    }
                }
            }
            self.tile_scripts.animations.remove(&p);
            self.refresh_rule_animation(p, true);
            return;
        }
        self.tile_scripts.animations.remove(&p);
    }
    pub(super) fn prefab_generation(&self, cell: [i32; 2]) -> Option<u64> {
        self.tile_scripts
            .prefabs
            .get(&cell)
            .map(|state| state.generation)
            .or_else(|| self.tile_scripts.shifted_static_prefabs.get(&cell).copied())
    }
    pub(super) fn reinstance_shifted_static_prefabs(
        &mut self,
        placed: &[([i32; 2], Option<Tile2D>, Option<Tile2D>)],
    ) {
        self.tile_scripts
            .shifted_static_prefabs
            .retain(|p, _| self.cells.contains_key(p));
        for &(p, _, tile) in placed {
            if tile.is_some_and(|t| {
                !self.has_script_for(t) && self.tile_prefabs.contains_key(&t.identity())
            }) {
                self.tile_scripts.next_generation += 1;
                self.tile_scripts
                    .shifted_static_prefabs
                    .insert(p, self.tile_scripts.next_generation);
            }
        }
    }
    pub(super) fn awaits_prefab(&self, cell: [i32; 2]) -> bool {
        self.tile_scripts
            .prefabs
            .get(&cell)
            .is_some_and(|s| s.awaiting_instance)
    }
    pub(super) fn finish_prefab_animation(&mut self, cell: [i32; 2]) {
        let Some(state) = self.tile_scripts.prefabs.get_mut(&cell) else {
            return;
        };
        if !std::mem::take(&mut state.awaiting_instance)
            || std::mem::take(&mut state.batch_animation_ready)
        {
            return;
        }
        if let Some(asset) = self.tile_scripts.assets.get(&state.asset).cloned() {
            self.refresh_script_animation(cell, &asset);
        }
    }
    fn refresh_script_animation(&mut self, cell: [i32; 2], asset: &ScriptedTileAsset2D) {
        if let Some(mut clip) = asset.0.script.get_tile_animation_data(self, cell) {
            clip.begin_script_playback(self.animation_frame_rate, self.animation_clock);
            self.tile_scripts.animations.insert(cell, clip);
        } else {
            self.tile_scripts.animations.remove(&cell);
        }
    }
    /// Explicit refreshes preserve the caller's order, including repeated positions.
    pub fn refresh_tiles(&mut self, positions: &[[i32; 2]]) {
        for &p in positions {
            self.refresh_tile(p);
        }
    }
    pub fn refresh_all_tiles(&mut self) {
        let positions = self.refresh_all_positions();
        self.refresh_tiles(&positions);
    }
    pub(super) fn refresh_all_positions(&self) -> Vec<[i32; 2]> {
        let mut positions: Vec<_> = self.cells.keys().copied().collect();
        positions.sort_unstable_by_key(|&[x, y]| (y, x));
        positions
    }

    pub(super) fn refresh_changed_scripts(&mut self, edits: &[([i32; 2], Option<Tile2D>)]) {
        if !self.needs_tile_refresh() {
            return;
        }
        let transitions: Vec<_> = edits
            .iter()
            .map(|&(cell, old)| (cell, old, self.get_tile(cell)))
            .collect();
        let positions = self.script_refresh_positions(&transitions);
        self.refresh_tiles(&positions);
    }
    pub(super) fn script_refresh_positions(
        &mut self,
        edits: &[([i32; 2], Option<Tile2D>, Option<Tile2D>)],
    ) -> Vec<[i32; 2]> {
        let mut affected = BTreeSet::new();
        for &(cell, old, new) in edits {
            self.notify_tile_change(cell, old, new, &mut |[x, y]| {
                affected.insert((y, x));
            });
        }
        affected.into_iter().map(|(y, x)| [x, y]).collect()
    }
    pub(super) fn notify_tile_change(
        &mut self,
        cell: [i32; 2],
        old: Option<Tile2D>,
        new: Option<Tile2D>,
        mark: &mut dyn FnMut([i32; 2]),
    ) {
        if old == new {
            return;
        }
        if self
            .get_tile(cell)
            .and_then(|tile| tile.asset_id)
            .is_none_or(|id| !self.tile_scripts.assets.contains_key(&id))
        {
            self.tile_scripts.prefabs.remove(&cell);
            self.tile_scripts.visuals.remove(&cell);
            self.tile_scripts.animations.remove(&cell);
        }
        self.notify_rule_animation_neighbors(cell, mark);
        for tile in [old, new].into_iter().flatten() {
            if let Some(asset) = tile
                .asset_id
                .and_then(|id| self.tile_scripts.assets.get(&id))
            {
                asset.0.script.refresh_tile(self, cell, mark);
            } else if tile.rule.is_some() {
                self.refresh_rule_tile(self.tile_scripts.rule_grid.unwrap_or_default(),cell,tile,&mut *mark);
            } else {
                mark(cell);
            }
        }
    }
    pub(super) fn authored_rule_source(&self, tile: Tile2D) -> Option<Tile2D> {
        if let Some(asset) = tile.asset_id.and_then(|id| self.tile_scripts.assets.get(&id)) {
            let script: &dyn std::any::Any = asset.0.script.as_ref();
            if let Some(wrapper)=script.downcast_ref::<RuleOverrideTile2D>() {return wrapper.source_tile().filter(|t|t.rule.is_some());}
        }
        tile.rule.map(|_|tile)
    }

    pub(super) fn has_script_for(&self, tile: Tile2D) -> bool {
        tile.asset_id
            .is_some_and(|id| self.tile_scripts.assets.contains_key(&id))
    }
    pub(super) fn has_tile_scripts(&self) -> bool {
        !self.tile_scripts.assets.is_empty()
    }

    pub(super) fn needs_tile_refresh(&self) -> bool {
        self.has_tile_scripts() || !self.tile_scripts.selected_animations.is_empty()
            || self.neighborhoods.values().any(|n| n.animation.is_some())
    }
    pub(super) fn clear_script_cells(&mut self) {
        self.tile_scripts.shifted_static_prefabs.clear();
        self.tile_scripts.prefabs.clear();
        self.tile_scripts.visuals.clear();
        self.tile_scripts.animations.clear();
        self.tile_scripts.selected_animations.clear();
        self.tile_scripts.rule_grid = None;
        self.tile_scripts.rule_refresh.invalidate_inventory();
    }
    pub(super) fn set_script_tint(&mut self, cell: [i32; 2], tint: [f32; 4]) {
        if let Some(data) = self.tile_scripts.visuals.get_mut(&cell) {
            data.tint = tint;
        }
    }
    pub(super) fn replace_loaded_cells(&mut self, next: BTreeMap<[i32; 2], Tile2D>) {
        let old = std::mem::replace(&mut self.cells, next);
        self.asset_slots.residency_changed();
        if !self.needs_tile_refresh() {
            return;
        }
        let mut edits: Vec<_> = old
            .iter()
            .filter(|(p, t)| self.cells.get(*p) != Some(*t))
            .map(|(&p, &t)| (p, Some(t)))
            .collect();
        edits.extend(
            self.cells
                .keys()
                .filter(|p| !old.contains_key(*p))
                .map(|&p| (p, None)),
        );
        self.refresh_changed_scripts(&edits);
    }
    pub(super) fn scripted_prefab(&self, cell: [i32; 2]) -> Option<Option<&str>> {
        self.tile_scripts
            .visuals
            .get(&cell)
            .map(|d| d.prefab.as_deref())
    }
    pub fn start_up_tile(&self, cell: [i32; 2], object: Option<TileInstance2D<'_>>) -> bool {
        let grid = object
            .as_ref()
            .and_then(TileInstance2D::parent_grid)
            .unwrap_or_default();
        self.start_up_tile_on_grid(grid, cell, object)
    }

    /// Start a tile on its source grid, including when the supplied object has a different parent.
    pub fn start_up_tile_on_grid(
        &self,
        grid: super::Grid2D,
        cell: [i32; 2],
        object: Option<TileInstance2D<'_>>,
    ) -> bool {
        let Some(tile) = self.get_tile(cell) else {
            return false;
        };
        if let Some(script) = tile
            .asset_id
            .and_then(|id| self.tile_scripts.assets.get(&id))
        {
            return script.0.script.start_up_on_grid(self, grid, cell, object);
        }
        let Some(id) = tile.rule else {
            return false;
        };
        self.start_rule_tile(grid, cell, id, object)
    }
    fn has_script_at(&self, cell: [i32; 2]) -> bool {
        self.get_tile(cell)
            .and_then(|tile| tile.asset_id)
            .is_some_and(|id| self.tile_scripts.assets.contains_key(&id))
    }
    /// Read the source tile's data before applying cell-specific colour or transform changes.
    pub fn query_tile_visual_data(&self, grid: super::Grid2D, cell: [i32;2], data: &mut TileVisualData2D) -> anyhow::Result<()> {
        let Some(tile) = self.get_tile(cell) else { return Ok(()); };
        if let Some(rule) = self.get_tile_as::<RuleOverrideTile2D>(cell) {
            return rule.query_visual_data(self,grid,cell,data);
        }
        if let Some(asset) = tile.asset_id.and_then(|id| self.tile_scripts.assets.get(&id)) {
            asset.0.script.get_tile_data(self,cell,data);
        } else if tile.rule.is_some() {
            self.rule_visual_data(grid,cell,tile,data)?;
        } else {
            data.sprite_binding=tile.sprite_binding;
            data.uv=tile.uv;
            data.collider=tile.collider_type.collision().clone();
            data.prefab=self.tile_prefabs.get(&tile.identity()).cloned();
            data.flags=tile.flags;
            data.tint=tile.tint;
            data.transform=glam::Mat4::IDENTITY;
        }
        Ok(())
    }

    pub fn query_tile_animation_data(&self, grid: super::Grid2D, cell: [i32; 2], data: &mut super::RuleAnimationData2D) -> anyhow::Result<bool> {
        let Some(tile) = self.get_tile(cell) else { return Ok(false); };
        if let Some(instance) = self.builtin_sprite_override(cell) {
            return Ok(instance.query_builtin_animation_data(self, grid, cell, data));
        }
        if let Some(asset) = tile.asset_id.and_then(|id| self.tile_scripts.assets.get(&id)) {
            return asset.0.script.query_animation_data(self, cell, data);
        }
        if tile.rule.is_some_and(|id| self.rule_animation_data(grid,cell,id,data)) { return Ok(true); }
        if let Some(clip) = self.animations.get(&cell) {
            clip.write_animation_data(data);
            return Ok(true);
        }
        Ok(false)
    }

    pub fn cell_animation(&self, cell: [i32; 2]) -> Option<&TileAnimation2D> {
        if self.has_script_at(cell) || self.tile_scripts.selected_animations.contains_key(&cell) {
            self.tile_scripts.animations.get(&cell)
        } else {
            self.animations.get(&cell)
        }
    }
    pub fn cell_animation_mut(&mut self, cell: [i32; 2]) -> Option<&mut TileAnimation2D> {
        if self.has_script_at(cell) || self.tile_scripts.selected_animations.contains_key(&cell) {
            self.tile_scripts.animations.get_mut(&cell)
        } else {
            self.animations.get_mut(&cell)
        }
    }
    pub(super) fn scripted_visual(
        &self,
        cell: [i32; 2],
        source: Tile2D,
        mut output: Tile2D,
    ) -> Tile2D {
        if let Some(data) = self.tile_scripts.visuals.get(&cell) {
            if source.uv != data.uv {
                output.uv = data.uv;
            }
            if source.tint != data.tint {
                output.tint = data.tint;
            }
            if source.flags != data.flags {
                output.flags = data.flags;
            }
            if source.sprite_binding != data.sprite_binding {
                output.sprite_binding = data.sprite_binding;
            }
        }
        if !self.tile_scripts.visuals.contains_key(&cell)
            && source
                .asset_id
                .is_some_and(|id| self.tile_scripts.assets.contains_key(&id))
        {
            output.sprite_binding = TileSpriteBinding2D::None;
            output.tint = [1.; 4];
        }
        if let Some(color) = self.options.get(&cell).and_then(|o| o.tint_override) {
            output.tint = color;
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    struct Example(Arc<Mutex<Vec<(&'static str, [u8; 16])>>>);
    impl TileScript2D for Example {
        fn on_enable(&self, id: [u8; 16]) {
            self.0.lock().unwrap().push(("enable", id));
        }
        fn on_disable(&self, id: [u8; 16]) {
            self.0.lock().unwrap().push(("disable", id));
        }
        fn get_tile_data(&self, map: &Tilemap2D, cell: [i32; 2], data: &mut TileVisualData2D) {
            assert!(map.get_tile(cell).is_some());
            data.tint = if cell[0] == 2 {
                [1., 0., 0., 1.]
            } else {
                [0., 1., 0., 1.]
            };
            data.flags.lock_color = true;
        }
    }

    #[test]
    fn scripted_shear_matches_unity_render_corners_and_physics_shapes() -> anyhow::Result<()> {
        use super::super::{Grid2D, TileCollision2D};
        use glam::{Affine2, Vec2};
        struct Shape(TileCollision2D);
        impl TileScript2D for Shape {
            fn get_tile_data(&self, _: &Tilemap2D, _: [i32; 2], data: &mut TileVisualData2D) {
                data.collider = self.0.clone();
                data.transform = super::super::cell_options::embed(Affine2::from_cols(
                    Vec2::X,
                    Vec2::new(0.5, 1.),
                    Vec2::new(2., 0.),
                ));
            }
        }
        let grid = Grid2D::default();
        let corners = [
            -Vec2::ONE,
            Vec2::new(1., -1.),
            Vec2::ONE,
            Vec2::new(-1., 1.),
        ]
        .map(|p| p * 0.5);
        let polygon = crate::components::PolygonCollider2D {
            points: corners.to_vec(),
            ..Default::default()
        };
        // TilemapCollider2D.GetShapes in Unity 6000.5.11f1, starting at bottom left.
        let expected = [
            Vec2::new(1.75, 0.),
            Vec2::new(2.75, 0.),
            Vec2::new(3.25, 1.),
            Vec2::new(2.25, 1.),
        ];
        for collision in [
            TileCollision2D::Grid,
            TileCollision2D::Sprite(vec![polygon]),
        ] {
            let asset = ScriptedTileAsset2D::load(Tile2D::default(), Shape(collision))?;
            let mut map = Tilemap2D {
                collider: true,
                ..Default::default()
            };
            map.bind_tile_script(&asset);
            map.set_tile([0, 0], Some(asset.tile()))?;
            assert_eq!(map.obstacles(grid, Default::default()).count(), 0);
            let shapes: Vec<_> = map.cell_contours(grid).collect();
            assert_eq!(shapes.len(), 1);
            assert_eq!(shapes[0].points, expected);
            let (_, _, matrix) = map.sprite_draws(grid, Default::default()).next().unwrap();
            let matrix = matrix.unwrap();
            assert_eq!(
                corners.map(|p| matrix.transform_point3(p.extend(0.)).truncate()),
                expected
            );
        }
        Ok(())
    }

    #[test]
    fn script_refresh_uses_previous_sprite_and_new_locks_for_color_and_matrix() -> anyhow::Result<()>
    {
        use glam::{Affine2, Vec2};
        use std::sync::atomic::{AtomicBool, Ordering};
        struct Script(Arc<AtomicBool>);
        impl TileScript2D for Script {
            fn get_tile_data(&self, _: &Tilemap2D, [x, _]: [i32; 2], d: &mut TileVisualData2D) {
                let changed = self.0.load(Ordering::Relaxed);
                d.flags.lock_color = changed && x == 3;
                d.flags.lock_transform = d.flags.lock_color;
                d.sprite_binding = if (x != 0 && x != 1) != (changed && x == 2) {
                    TileSpriteBinding2D::Atlas
                } else {
                    TileSpriteBinding2D::None
                };
                d.transform = super::super::cell_options::embed(Affine2::from_cols(
                    Vec2::X,
                    Vec2::new(if changed { 1.25 } else { 0.25 }, 1.),
                    Vec2::X,
                ));
                d.tint = if changed {
                    [0., 1., 0., 1.]
                } else {
                    [1., 0., 0., 1.]
                };
            }
        }
        let state = Arc::new(AtomicBool::new(false));
        let asset = ScriptedTileAsset2D::load(Tile2D::default(), Script(state.clone()))?;
        let mut map = Tilemap2D::default();
        map.bind_tile_script(&asset);
        for x in 0..4 {
            map.set_tile([x, 0], Some(asset.tile()))?;
            assert!(map.set_tile_transform([x, 0], Vec2::new(9., 8.), 0., Vec2::ONE)?);
            map.set_color([x, 0], [0., 0., 1., 1.])?;
        }
        state.store(true, Ordering::Relaxed);
        for x in 0..4 {
            map.refresh_tile([x, 0]);
            let m = map.cell_visual_matrix(Default::default(), [x, 0]);
            assert_eq!(m.matrix2.y_axis.x, if x == 2 { 0. } else { 1.25 });
            assert_eq!(
                map.get_color([x, 0]).unwrap(),
                if x == 2 {
                    [0., 0., 1., 1.]
                } else {
                    [0., 1., 0., 1.]
                }
            );
        }
        map.refresh_tile([2, 0]);
        assert_eq!(
            map.cell_visual_matrix(Default::default(), [2, 0])
                .matrix2
                .y_axis
                .x,
            1.25
        );
        Ok(())
    }

    #[test]
    fn typed_lookup_matches_unity_shared_identity_and_subtype_filter() -> anyhow::Result<()> {
        struct Custom;
        impl TileScript2D for Custom {}
        let a = Tile2D::new_tile_asset()?;
        let b = ScriptedTileAsset2D::load(Tile2D::default(), Custom)?;
        let p = [-2, 3];
        let q = [-1, 3];
        let mut map = Tilemap2D::default();
        map.bind_tile_script(&b);
        let mut trace = Vec::new();
        let mut record = |m: &Tilemap2D, label: &str| {
            let at = m.tile_entity_id(p);
            let name = if at == Some(a.identity()) {
                "A"
            } else if at == Some(b.tile().identity()) {
                "B"
            } else {
                "-"
            };
            let typed = if m.get_tile_as::<Tile2D>(p).is_some() {
                "A"
            } else {
                "-"
            };
            let script = if m.get_tile_as::<Custom>(p).is_some() {
                "B"
            } else {
                "-"
            };
            let same = if at.is_some() && at == m.tile_entity_id(q) {
                "same"
            } else {
                "-"
            };
            trace.push(format!("{label} {name} {typed} {script} {same}"));
        };
        record(&map, "empty");
        map.set_tiles(&[(p, Some(a)), (q, Some(a))])?;
        record(&map, "static");
        map.set_tile(p, Some(b.tile()))?;
        record(&map, "script");
        map.set_tile(q, Some(b.tile()))?;
        record(&map, "shared");
        assert!(std::ptr::eq(
            map.get_tile_as::<Custom>(p).unwrap(),
            map.get_tile_as::<Custom>(q).unwrap()
        ));
        assert_eq!(map.get_tile_as::<ScriptedTileAsset2D>(p), Some(&b));
        map.set_tile(p, None)?;
        record(&map, "clear");
        assert_eq!(
            trace,
            include_str!("testdata/unity_tile_typed.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[test]
    fn queried_sprite_identity_matches_unity_script_refresh_and_frame_changes() -> anyhow::Result<()>
    {
        use super::super::neighborhood::RuleSprite2D;
        use std::sync::atomic::{AtomicU8, Ordering};
        struct Sprites(Arc<AtomicU8>);
        let state = Arc::new(AtomicU8::new(1));
        impl TileScript2D for Sprites {
            fn get_tile_data(&self, _: &Tilemap2D, _: [i32; 2], data: &mut TileVisualData2D) {
                let id = self.0.load(Ordering::Relaxed);
                data.sprite_binding = if id == 0 {
                    TileSpriteBinding2D::None
                } else {
                    TileSpriteBinding2D::Asset([id; 16])
                };
            }
            fn get_tile_animation_data(
                &self,
                _: &Tilemap2D,
                _: [i32; 2],
            ) -> Option<TileAnimation2D> {
                if self.0.load(Ordering::Relaxed) == 2 {
                    return None;
                }
                let frames = [2, 3].map(|id| {
                    Some(RuleSprite2D {
                        binding: TileSpriteBinding2D::Asset([id; 16]),
                        uv: [0., 0., 1., 1.],
                    })
                });
                Some(TileAnimation2D::from_sprites(frames.to_vec(), 1.).unwrap())
            }
        }
        let p = [-2, 3];
        let mut map = Tilemap2D::default();
        let tile = ScriptedTileAsset2D::load(Tile2D::default(), Sprites(state.clone()))?;
        map.bind_tile_script(&tile);
        let read = |m: &Tilemap2D| match m.get_sprite(Default::default(), p).map(|s| s.binding) {
            Some(TileSpriteBinding2D::Asset(id)) => char::from(b'A' + id[0] - 1),
            None => '-',
            _ => panic!("expected sprite asset identity"),
        };
        let mut trace = vec![read(&map)];
        map.set_tile(p, Some(tile.tile()))?;
        trace.push(read(&map));
        map.cell_animation_mut(p).unwrap().set_frame(1)?;
        trace.push(read(&map));
        state.store(3, Ordering::Relaxed);
        trace.push(read(&map));
        map.refresh_tile(p);
        trace.push(read(&map));
        state.store(0, Ordering::Relaxed);
        map.refresh_tile(p);
        trace.push(read(&map));
        map.cell_animation_mut(p).unwrap().set_frame(1)?;
        trace.push(read(&map));
        state.store(2, Ordering::Relaxed);
        map.refresh_tile(p);
        trace.push(read(&map));
        map.set_tile(p, None)?;
        trace.push(read(&map));
        let expected: Vec<_> = include_str!("testdata/unity_tile_sprite_query.txt")
            .lines()
            .map(|line| line.chars().last().unwrap())
            .collect();
        assert_eq!(trace, expected);
        Ok(())
    }

    #[test]
    fn scripted_collider_changes_refresh_queries_and_generated_geometry() -> anyhow::Result<()> {
        struct Shape;
        impl TileScript2D for Shape {
            fn get_tile_data(&self, map: &Tilemap2D, cell: [i32; 2], data: &mut TileVisualData2D) {
                use super::super::TileCollision2D;
                data.collider = if map.get_tile([cell[0] + 1, cell[1]]).is_some() {
                    TileCollision2D::Sprite(vec![crate::components::PolygonCollider2D {
                        points: vec![glam::Vec2::ZERO, glam::Vec2::X, glam::Vec2::Y],
                        ..Default::default()
                    }])
                } else {
                    TileCollision2D::None
                };
            }
        }
        let asset = ScriptedTileAsset2D::load(Tile2D::default(), Shape)?;
        let mut map = Tilemap2D {
            collider: true,
            ..Default::default()
        };
        let cell = [0, 0];
        map.bind_tile_script(&asset);
        map.set_tile(cell, Some(asset.tile()))?;
        assert_eq!(
            map.cell_options(cell).collider,
            super::super::TileCollision2D::None
        );
        assert_eq!(
            map.obstacles(Default::default(), Default::default())
                .count(),
            0
        );
        assert_eq!(map.cell_contours(Default::default()).count(), 0);
        let mut override_options = map.cell_options(cell);
        override_options.collider = super::super::TileCollision2D::Grid;
        map.set_cell_options(cell, override_options)?;
        map.set_tile([1, 0], Some(Tile2D::default()))?;
        map.refresh_tile(cell);
        assert_eq!(
            map.cell_contours(Default::default())
                .next()
                .unwrap()
                .points
                .len(),
            3
        );
        assert_eq!(
            map.obstacles(Default::default(), Default::default())
                .count(),
            1
        );
        map.unbind_tile_script(asset.id());
        assert_eq!(
            map.obstacles(Default::default(), Default::default())
                .count(),
            2
        );
        Ok(())
    }

    #[test]
    fn loaded_script_shares_lifetime_across_maps_and_resolves_cell_visuals() -> anyhow::Result<()> {
        let events = Arc::new(Mutex::new(Vec::new()));
        let asset = ScriptedTileAsset2D::load(Tile2D::default(), Example(events.clone()))?;
        let id = asset.id();
        let mut first = Tilemap2D::default();
        first.bind_tile_script(&asset);
        first.set_tile([2, 0], Some(asset.tile()))?;
        let mut second: Tilemap2D = ron::from_str(&ron::to_string(&first)?)?;
        second.bind_tile_script(&asset);
        second.set_tile([0, 0], Some(asset.tile()))?;
        drop(asset);
        assert_eq!(first.get_color([2, 0]), Some([1., 0., 0., 1.]));
        assert!(!first.set_color([2, 0], [1.; 4])?);
        assert_eq!(
            second
                .rendered_tile(Default::default(), [0, 0])
                .unwrap()
                .tint,
            [0., 1., 0., 1.]
        );
        first.clear_all_tiles();
        drop(first);
        assert_eq!(*events.lock().unwrap(), [("enable", id)]);
        second.unbind_tile_script(id);
        assert_eq!(*events.lock().unwrap(), [("enable", id), ("disable", id)]);
        assert_eq!(second.get_color([0, 0]), Some([1.; 4]));
        Ok(())
    }
    #[test]
    fn scripted_neighbors_refresh_only_requested_cells_and_drive_animation() -> anyhow::Result<()> {
        struct Neighbor {
            refresh_self: bool,
            calls: Arc<Mutex<Vec<([i32; 2], bool)>>>,
        }
        impl TileScript2D for Neighbor {
            fn refresh_tile(&self, _map: &Tilemap2D, p: [i32; 2], mark: &mut dyn FnMut([i32; 2])) {
                self.calls.lock().unwrap().push((p, true));
                if self.refresh_self {
                    mark(p);
                }
                mark([p[0] - 1, p[1]]);
            }
            fn get_tile_data(&self, map: &Tilemap2D, p: [i32; 2], data: &mut TileVisualData2D) {
                self.calls.lock().unwrap().push((p, false));
                data.tint = if map.get_tile([p[0] + 1, p[1]]).is_some() {
                    [1., 0., 0., 1.]
                } else {
                    [0., 1., 0., 1.]
                };
            }
            fn get_tile_animation_data(
                &self,
                map: &Tilemap2D,
                p: [i32; 2],
            ) -> Option<TileAnimation2D> {
                map.get_tile([p[0] + 1, p[1]])?;
                TileAnimation2D::new(vec![[0., 0., 0.5, 1.], [0.5, 0., 1., 1.]], 2.).ok()
            }
        }
        for refresh_self in [false, true] {
            let calls = Arc::new(Mutex::new(Vec::new()));
            let script = ScriptedTileAsset2D::load(
                Tile2D::default(),
                Neighbor {
                    refresh_self,
                    calls: calls.clone(),
                },
            )?;
            let mut map = Tilemap2D::default();
            map.bind_tile_script(&script);
            map.set_tile([0, 0], Some(script.tile()))?;
            assert_eq!(
                map.rendered_tile(Default::default(), [0, 0]).is_some(),
                refresh_self
            );
            map.set_tile([1, 0], Some(script.tile()))?;
            let initial = if refresh_self {
                [0., 1., 0., 1.]
            } else {
                [1., 0., 0., 1.]
            };
            assert_eq!(map.get_color([0, 0]), Some(initial));
            assert_eq!(map.rendered_animation([0, 0]).unwrap().frame_count(), 2);
            let mut world = hecs::World::new();
            map.update_animation_visibility(
                Default::default(),
                glam::Mat4::IDENTITY,
                &[glam::Mat4::IDENTITY],
            );
            let e = world.spawn((map,));
            super::super::update_tile_animations(&mut world, 0.5);
            let mut map = world.get::<&mut Tilemap2D>(e)?;
            assert_eq!(
                map.rendered_tile(Default::default(), [0, 0]).unwrap().uv,
                [0.5, 0., 1., 1.]
            );
            calls.lock().unwrap().clear();
            map.set_tile([1, 0], Some(script.tile()))?;
            assert!(calls.lock().unwrap().is_empty());
            map.set_tile([1, 0], None)?;
            assert!(map.cell_animation([0, 0]).is_none());
            assert_eq!(map.get_color([0, 0]), Some(initial));
            let other = ScriptedTileAsset2D::load(
                Tile2D::default(),
                Neighbor {
                    refresh_self,
                    calls: calls.clone(),
                },
            )?;
            map.bind_tile_script(&other);
            calls.lock().unwrap().clear();
            map.set_tiles(&[([0, 0], Some(other.tile())), ([0, 0], Some(script.tile()))])?;
            let callbacks = calls.lock().unwrap().clone();
            calls.lock().unwrap().clear();
            let duplicates = [other.tile(), script.tile()].map(|tile| super::super::TileChange2D {
                cell: [0, 0],
                tile: Some(tile),
                color: [0., 0., 1., 1.],
                transform: glam::Mat4::IDENTITY,
            });
            map.apply_matrix_changes(&duplicates, false)?;
            assert_eq!(calls.lock().unwrap().clone(), callbacks);

            assert_eq!(callbacks.iter().filter(|(_, refresh)| *refresh).count(), 4);
            assert_eq!(
                callbacks.iter().filter(|(_, refresh)| !*refresh).count(),
                usize::from(refresh_self)
            );
            calls.lock().unwrap().clear();
            map.clear_all_tiles();
            assert!(calls.lock().unwrap().is_empty());
        }
        Ok(())
    }
    #[test]
    fn refresh_requests_are_deduplicated_in_row_order_across_chunks() -> anyhow::Result<()> {
        struct Scatter(Arc<Mutex<Vec<[i32; 2]>>>);
        const CELLS: [[i32; 2]; 7] = [
            [0, 1],
            [1, 0],
            [-12, -90],
            [0, 0],
            [0, -1],
            [-1, 0],
            [77, -90],
        ];
        impl TileScript2D for Scatter {
            fn refresh_tile(
                &self,
                _map: &Tilemap2D,
                _cell: [i32; 2],
                mark: &mut dyn FnMut([i32; 2]),
            ) {
                for p in CELLS {
                    mark(p);
                    mark(p);
                }
            }
            fn get_tile_data(
                &self,
                _map: &Tilemap2D,
                cell: [i32; 2],
                _data: &mut TileVisualData2D,
            ) {
                self.0.lock().unwrap().push(cell);
            }
        }
        let log = Arc::new(Mutex::new(Vec::new()));
        let a = ScriptedTileAsset2D::load(Tile2D::default(), Scatter(log.clone()))?;
        let b = ScriptedTileAsset2D::load(Tile2D::default(), Scatter(log.clone()))?;
        let mut map = Tilemap2D::default();
        map.bind_tile_script(&a);
        map.bind_tile_script(&b);
        map.set_tiles(&CELLS.map(|p| (p, Some(a.tile()))))?;
        log.lock().unwrap().clear();
        map.set_tile([0, 0], Some(b.tile()))?;
        assert_eq!(
            *log.lock().unwrap(),
            [
                [-12, -90],
                [77, -90],
                [0, -1],
                [-1, 0],
                [0, 0],
                [1, 0],
                [0, 1]
            ]
        );
        let mut world = hecs::World::new();
        let owner = world.spawn((map,));
        let view = super::super::view::TilemapView::new(&world, owner)?;
        log.lock().unwrap().clear();
        view.refresh_tile([0, 0])?;
        let listed = [[0, 1], [-1, 0], [0, 1], [0, 0]];
        view.refresh_tiles(&listed)?;
        assert_eq!(
            *log.lock().unwrap(),
            [[0, 0], [0, 1], [-1, 0], [0, 1], [0, 0]]
        );
        log.lock().unwrap().clear();
        world.get::<&mut Tilemap2D>(owner)?.refresh_all_tiles();
        assert_eq!(
            *log.lock().unwrap(),
            [
                [-12, -90],
                [77, -90],
                [0, -1],
                [-1, 0],
                [0, 0],
                [1, 0],
                [0, 1]
            ]
        );
        Ok(())
    }
}
