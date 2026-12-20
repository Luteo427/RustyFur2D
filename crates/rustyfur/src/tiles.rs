pub mod script;
pub mod view;
pub mod neighborhood;
use crate::components::{Collider2D, Sprite, Transform};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

mod cell_options;
mod overrides;
pub mod advanced_rules;
pub mod usage;
pub mod identity;
pub mod prefab_instances;
pub use cell_options::{TileCellOptions2D, TileColliderType2D, TileCollision2D, TileFlags2D};
pub use overrides::TileRuleOverrides2D;
mod animation;
mod animated_tile;
pub use animated_tile::AnimatedTile2D;
mod rule_animation;
mod rule_visual;
mod rule_refresh;
mod asset_slots;
pub use asset_slots::TileAssetSlots2D;
pub use rule_animation::{RuleAnimation2D, RuleAnimationData2D, TileAnimationRandom2D};
pub use animation::{TileAnimationClock2D,TileAnimation2D, TileAnimationFlags, update_tile_animations};
pub mod grid_coordinates;
mod grid_information;
/// A tilemap caches its layout even when it has no Grid component of its own.
#[derive(Clone, Copy)]
pub(crate) struct InheritedTileGrid;

pub use grid_information::{CellProperty, CellSwizzle, GridInformation, GridObjectProperty, GridSceneObject, UnsupportedGenericGridProperty};
mod streaming;
pub use streaming::TileStreaming2D;
pub const TILE_COORD_LIMIT: i32 = 4096;
pub const TILE_LIMIT: usize = 65536;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grid2D {
    pub cell_size: Vec2,
    #[serde(default)]
    pub layout: GridLayout2D,
}

impl Grid2D {
    fn rule_mask_offsets(self) -> &'static [[i32; 2]] {
        if self.layout == GridLayout2D::Hexagon {
            &[[1,0],[0,1],[-1,1],[-1,0],[0,-1],[1,-1]]
        } else {
            &[[1,0],[0,1],[-1,0],[0,-1]]
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum GridLayout2D {
    #[default]
    Rectangle,
    Isometric,
    Hexagon,
}

impl GridLayout2D {
    pub const ALL: [Self; 3] = [Self::Rectangle, Self::Isometric, Self::Hexagon];

    pub(crate) fn footprint(self) -> &'static [Vec2] {
        const RECT: [Vec2; 4] = [
            Vec2::new(-0.5, -0.5),
            Vec2::new(0.5, -0.5),
            Vec2::new(0.5, 0.5),
            Vec2::new(-0.5, 0.5),
        ];
        const ISO: [Vec2; 4] = [
            Vec2::new(0.0, -0.5),
            Vec2::new(0.5, 0.0),
            Vec2::new(0.0, 0.5),
            Vec2::new(-0.5, 0.0),
        ];
        const HEX: [Vec2; 6] = [
            Vec2::new(0.0, -0.5),
            Vec2::new(0.5, -0.25),
            Vec2::new(0.5, 0.25),
            Vec2::new(0.0, 0.5),
            Vec2::new(-0.5, 0.25),
            Vec2::new(-0.5, -0.25),
        ];
        match self {
            Self::Rectangle => &RECT,
            Self::Isometric => &ISO,
            Self::Hexagon => &HEX,
        }
    }
}

impl Default for Grid2D {
    fn default() -> Self {
        Self {
            cell_size: Vec2::ONE,
            layout: GridLayout2D::Rectangle,
        }
    }
}

impl Grid2D {
    pub fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.cell_size.is_finite()
                && self.cell_size.min_element() >= 0.01
                && self.cell_size.max_element() <= 100.0,
            "Grid cell size must be between 0.01 and 100"
        );
        Ok(())
    }

    pub fn world_to_cell(self, transform: Transform, world: glam::Vec3) -> Option<[i32; 2]> {
        let local = self.coordinates(1.).world_to_local(transform, world)?;
        self.cell_at(local.truncate())
    }

    pub fn cell_to_world(self, transform: Transform, cell: [i32; 2]) -> glam::Vec3 {
        transform
            .matrix()
            .transform_point3(self.origin(cell).extend(0.0))
    }

    pub fn cell_center_world(self, transform: Transform, cell: [i32; 2]) -> glam::Vec3 {
        transform
            .matrix()
            .transform_point3(self.center(cell).extend(0.0))
    }

    pub fn cell_at(self, local: Vec2) -> Option<[i32; 2]> {
        let normalized = local / self.cell_size;
        if !normalized.is_finite() {
            return None;
        }
        let center_relative = normalized - Vec2::splat(0.5);
        let cell = match self.layout {
            GridLayout2D::Rectangle => normalized.floor(),
            GridLayout2D::Isometric => Vec2::new(
                center_relative.x + center_relative.y,
                center_relative.y - center_relative.x,
            ).round(),
            GridLayout2D::Hexagon => {
                // Authored maps use axial coordinates and place the origin cell half a cell in.
                let centered = local - self.cell_size * 0.5;
                let offset = self.coordinates(1.).local_to_cell(centered.extend(0.));
                Vec2::new(offset.x.saturating_sub(offset.y.div_euclid(2)) as f32, offset.y as f32)
            }
        };
        if !cell.is_finite() || cell.abs().max_element() > TILE_COORD_LIMIT as f32 {
            return None;
        }
        Some(cell.as_ivec2().to_array())
    }

    pub fn origin(self, cell: [i32; 2]) -> Vec2 {
        self.center(cell) - self.cell_size * 0.5
    }

    pub fn center(self, [x, y]: [i32; 2]) -> Vec2 {
        let [x, y] = [x as f32, y as f32];
        let offset = match self.layout {
            GridLayout2D::Rectangle => Vec2::new(x, y),
            GridLayout2D::Isometric => Vec2::new((x - y) * 0.5, (x + y) * 0.5),
            GridLayout2D::Hexagon => Vec2::new(x + y * 0.5, y * 0.75),
        };
        (offset + Vec2::splat(0.5)) * self.cell_size
    }

    pub fn cell_vertices(self, cell: [i32; 2]) -> impl Iterator<Item = Vec2> {
        let center = self.center(cell);
        self.layout
            .footprint()
            .iter()
            .map(move |&vertex| center + vertex * self.cell_size)
    }
}

/// Distinct sprite assets can use the same atlas rectangle. Embedded tiles use their UV as identity.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TileSpriteBinding2D {
    #[default]
    Atlas,
    Asset([u8; 16]),
    None,
}
impl TileSpriteBinding2D {
    fn is_atlas(&self) -> bool { *self == Self::Atlas }
    pub fn new_asset() -> anyhow::Result<Self> {
        let mut id = [0;16];
        getrandom::fill(&mut id).map_err(|e| anyhow::anyhow!("Generating tile sprite ID: {e}"))?;
        Ok(Self::Asset(id))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tile2D {
    #[serde(default,skip_serializing_if="TileColliderType2D::is_grid")]
    pub collider_type: TileColliderType2D,
    #[serde(default,skip_serializing_if="TileSpriteBinding2D::is_atlas")]
    pub sprite_binding: TileSpriteBinding2D,
    #[serde(default,skip_serializing_if="TileFlags2D::is_empty")]
    pub flags:TileFlags2D,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub asset_id: Option<[u8;16]>,
    pub uv: [f32; 4],
    pub tint: [f32; 4],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rule: Option<u16>,
}

impl Default for Tile2D {
    fn default() -> Self {
        Self {
            collider_type: TileColliderType2D::Grid,
            sprite_binding: Default::default(),
            flags: Default::default(),
            asset_id: None,
            uv: [0.75, 0.25, 0.75, 0.25],
            tint: [1.0; 4],
            rule: None,
        }
    }
}

impl Tile2D {
    pub fn new_tile_asset() -> anyhow::Result<Self> {
        Self {
            collider_type: TileColliderType2D::Sprite,
            sprite_binding: TileSpriteBinding2D::None,
            flags: TileFlags2D { lock_color: true, ..Default::default() },
            ..Default::default()
        }.with_new_asset_id()
    }
    fn valid(self) -> bool {
        self.uv
            .iter()
            .all(|v| (0.0..=1.0).contains(v))
            && self.tint.iter().all(|v| v.is_finite())
            && self.uv[0] <= self.uv[2]
            && self.uv[1] <= self.uv[3]
            && self.rule.is_none_or(|id| id > 0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TileRule2D {
    pub requires: u8,
    pub excludes: u8,
    pub variant: Tile2D,
}

#[derive(Default, Serialize, Deserialize)]
pub struct TilePalette2D(pub Vec<Tile2D>);

impl crate::project_data::ProjectAsset for TilePalette2D {
    const FILE_NAME: &'static str = "tile_palette.rfpalette";
    fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.0.iter().all(|tile| tile.valid()),
            "Invalid entry in tile palette"
        );
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Tilemap2D {
    #[serde(default,skip_serializing_if="TileAssetSlots2D::is_empty")]
    pub asset_slots:TileAssetSlots2D,
    #[serde(skip)]
    pub tile_scripts: script::TileScripts2D,
    #[serde(skip)]
    pub animation_clock:TileAnimationClock2D,
    #[serde(default = "default_animation_rate")]
    pub animation_frame_rate: f32,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    pub neighborhoods:BTreeMap<(u16,usize),neighborhood::TileNeighborhood2D>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub authored_bounds: Option<crate::rect::GridRect2D>,
    #[serde(default, skip_serializing_if="Option::is_none")]
    pub tile_anchor: Option<glam::Vec3>,
    /// Local orientation of tile artwork and rule objects relative to the cell anchor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation_matrix: Option<glam::Affine2>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    pub sprite_physics: BTreeMap<(Option<[u8;16]>, [u32;4]), Vec<crate::components::PolygonCollider2D>>,
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    pub tile_prefabs:BTreeMap<identity::TileIdentity2D,String>,
    #[serde(default, skip_serializing_if = "TileRuleOverrides2D::is_empty")]
    pub overrides: TileRuleOverrides2D,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub options: BTreeMap<[i32; 2], TileCellOptions2D>,
    #[serde(default)]
    pub shader_user_value: u32,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub animations: BTreeMap<[i32; 2], TileAnimation2D>,
    #[serde(default, skip_serializing_if = "GridInformation::is_empty")]
    pub information: GridInformation,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub chunks: BTreeMap<[i32; 2], String>,
    pub cells: BTreeMap<[i32; 2], Tile2D>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub rules: BTreeMap<u16, Vec<TileRule2D>>,
    pub collider: bool,
    #[serde(default = "tilemap_renderer_default")]
    pub renderer_enabled: bool,
}

pub(super) fn default_animation_rate() -> f32 { 1. }

fn tilemap_renderer_default() -> bool {
    true
}

impl Default for Tilemap2D {
    fn default() -> Self {
        Self {
            asset_slots:Default::default(),
            tile_scripts: Default::default(),
            animation_clock: Default::default(),
            animation_frame_rate: default_animation_rate(),
            neighborhoods:Default::default(),
            authored_bounds: None,
            tile_anchor: None,
            orientation_matrix: None,
            sprite_physics: Default::default(),
            tile_prefabs:Default::default(),
            options: BTreeMap::new(),
            overrides: Default::default(),
            shader_user_value: 0,
            animations: BTreeMap::new(),
            information: GridInformation::default(),
            chunks: BTreeMap::new(),
            cells: BTreeMap::new(),
            rules: BTreeMap::new(),
            collider: false,
            renderer_enabled: tilemap_renderer_default(),
        }
    }
}

impl Tilemap2D {
    /// Deterministic RuleTile variation in cell coordinates. The layer coordinate does not affect the value.
    pub fn perlin_value(position: [i32; 3], scale: f32, offset: f32) -> f32 {
        crate::math2d::perlin_noise(
            (position[0] as f32 + offset) * scale,
            (position[1] as f32 + offset) * scale,
        )
    }
    /// Reads an authored cell (before applying neighbouring tile rules).
    pub fn get_tile(&self, cell: [i32; 2]) -> Option<Tile2D> {
        self.cells.get(&cell).copied()
    }

    /// Edit an embedded map. Embed external chunks before editing them.
    pub fn set_tile(&mut self, cell: [i32; 2], tile: Option<Tile2D>) -> anyhow::Result<bool> {
        anyhow::ensure!(self.chunks.is_empty(), "Embed tile chunks before editing");
        Self::validate_edit(cell, tile)?;
        let old = self.get_tile(cell);
        if tile.is_some() {
            anyhow::ensure!(
                self.cells.len() < TILE_LIMIT || self.cells.contains_key(&cell),
                "Too many tiles in one Tilemap"
            );
        }
        self.prepare_asset_slots();
        self.asset_slots.change(old.map(Tile2D::identity),tile.map(Tile2D::identity));
        let changed = if let Some(t) = tile {
            self.remember_extent(Some(cell));
            self.replace_cell(cell,t)
        } else {
            self.remember_extent(None);
            self.options.remove(&cell);
            self.animations.remove(&cell);
            self.cells.remove(&cell).is_some()
        };
        self.refresh_changed_scripts(&[(cell, old)]);
        Ok(changed)
    }

    fn replace_cell(&mut self, cell:[i32;2], tile:Tile2D)->bool {
        let old = self.get_tile(cell);
        let replacing = old.is_some_and(|old| old.identity() != tile.identity());
        let retained_tint = old.filter(|previous| replacing && tile.asset_id.is_some()
            && !self.has_script_for(tile) && !tile.flags.lock_color
            && self.scripted_visual(cell, *previous, *previous).sprite_binding != TileSpriteBinding2D::None)
            .and_then(|_| self.get_color(cell)).filter(|tint| *tint != tile.tint);
        self.cells.insert(cell, tile);
        if replacing {
            let flags=self.default_tile_flags(tile);
            let authored=self.rule_output_asset(self.tile_scripts.rule_grid.unwrap_or_default(),cell,tile);
            if let Some(options) = self.options.get_mut(&cell) {
                options.flags = flags;
                options.tint_override = retained_tint;
                options.collider_override = None;
                options.collider = authored.collider_type.collision().clone();
            } else if let Some(tint) = retained_tint {
                let mut options = self.authored_options(cell);
                options.tint_override = Some(tint);
                self.options.insert(cell, options);
            }
        }
        old!=Some(tile)
    }

    fn validate_edit(cell: [i32; 2], tile: Option<Tile2D>) -> anyhow::Result<()> {
        anyhow::ensure!(
            cell.iter()
                .all(|n| (-TILE_COORD_LIMIT..=TILE_COORD_LIMIT).contains(n))
                && tile.is_none_or(Tile2D::valid),
            "Invalid tile at {cell:?}"
        );
        Ok(())
    }

    /// Validates the whole edit before updating cells. Last write wins for duplicates.
    pub fn set_tiles(&mut self, edits: &[([i32; 2], Option<Tile2D>)]) -> anyhow::Result<bool> {
        let (changed, affected) = self.stage_tiles(edits)?;
        self.refresh_shifted_tiles(&affected, affected.len());
        Ok(changed)
    }
    fn stage_tiles(
        &mut self,
        edits: &[([i32; 2], Option<Tile2D>)],
    ) -> anyhow::Result<(bool, Vec<[i32; 2]>)> {
        let (final_edits, indexed, asset_changes) =
            Self::prepare_tile_edits(Some(self), edits.iter().copied().enumerate())?;
        let changed = self.commit_tile_edits(final_edits,asset_changes);
        let transitions = indexed
            .into_iter()
            .map(|(_, transition)| transition)
            .collect::<Vec<_>>();
        Ok((changed, self.script_refresh_positions(&transitions)))
    }

    fn prepare_tile_edits(
        map: Option<&Self>,
        edits: impl IntoIterator<Item = (usize, ([i32; 2], Option<Tile2D>))>,
    ) -> anyhow::Result<(
        BTreeMap<[i32; 2], Option<Tile2D>>,
        Vec<(usize, ([i32; 2], Option<Tile2D>, Option<Tile2D>))>,
        Vec<(Option<identity::TileIdentity2D>,Option<identity::TileIdentity2D>)>,
    )> {
        anyhow::ensure!(
            map.is_none_or(|m| m.chunks.is_empty()),
            "Embed tile chunks before editing"
        );
        let mut final_edits = BTreeMap::new();
        let mut asset_changes=Vec::new();
        let mut transitions = Vec::new();
        let map_to_refresh = map.filter(|m| m.needs_tile_refresh());
        for (index, (cell, tile)) in edits {
            Self::validate_edit(cell, tile)?;
            let previous = final_edits.insert(cell, tile);
            let old=previous.unwrap_or_else(||map.and_then(|m|m.get_tile(cell)));
            let change=(old.map(Tile2D::identity),tile.map(Tile2D::identity));
            if change.0!=change.1 {asset_changes.push(change);}
            if map_to_refresh.is_some() {
                if old != tile {
                    transitions.push((index, (cell, old, tile)));
                }
            }
        }
        let mut count = map.map_or(0, |m| m.cells.len());
        for (p, tile) in &final_edits {
            count -= usize::from(map.is_some_and(|m| m.cells.contains_key(p)));
            count += usize::from(tile.is_some());
        }
        anyhow::ensure!(count <= TILE_LIMIT, "Too many tiles in one Tilemap");
        Ok((final_edits, transitions, asset_changes))
    }

    fn commit_tile_edits(&mut self, final_edits: BTreeMap<[i32; 2], Option<Tile2D>>, asset_changes:Vec<(Option<identity::TileIdentity2D>,Option<identity::TileIdentity2D>)>) -> bool {
        self.prepare_asset_slots();
        for (old,new) in asset_changes { self.asset_slots.change(old,new); }
        let mut changed = false;
        for (cell, tile) in final_edits {
            self.remember_extent(tile.map(|_| cell));
            changed |= match tile {
                Some(t) => self.replace_cell(cell, t),
                None => {
                    self.options.remove(&cell);
                    self.animations.remove(&cell);
                    self.cells.remove(&cell).is_some()
                }
            };
        }
        changed
    }

    /// Reads resident cells, including loaded chunks, with X increasing first.
    pub fn get_tiles_block(
        &self,
        origin: [i32; 2],
        size: [usize; 2],
    ) -> anyhow::Result<Vec<Option<Tile2D>>> {
        region::read_tile_block([origin[0], origin[1], 0], [size[0], size[1], 1], |_| {
            Some(self)
        })
    }

    pub fn set_tiles_block(
        &mut self,
        origin: [i32; 2],
        size: [usize; 2],
        tiles: &[Option<Tile2D>],
    ) -> anyhow::Result<bool> {
        self.set_tiles(&Self::block_edits(origin, size, tiles)?)
    }

    pub fn set_tile_array_block(
        &mut self,
        origin: [i32; 2],
        size: [usize; 2],
        tiles: &[Option<Tile2D>],
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(
            size[0].checked_mul(size[1]) == Some(tiles.len()),
            "Tile count must match rectangle"
        );
        self.set_tiles_block(origin, size, tiles)
    }

    fn block_edits(
        origin: [i32; 2],
        size: [usize; 2],
        tiles: &[Option<Tile2D>],
    ) -> anyhow::Result<Vec<([i32; 2], Option<Tile2D>)>> {
        let cells = Self::block_cells(origin, size)?;
        anyhow::ensure!(
            tiles.len() >= cells.len(),
            "Tile buffer is smaller than the rectangle"
        );
        Ok(cells.zip(tiles.iter().copied()).collect())
    }

    fn block_cells(
        origin: [i32; 2],
        size: [usize; 2],
    ) -> anyhow::Result<impl ExactSizeIterator<Item = [i32; 2]>> {
        let count = size[0]
            .checked_mul(size[1])
            .filter(|count| *count <= TILE_LIMIT)
            .ok_or_else(|| anyhow::anyhow!("Tile block exceeds cell limit"))?;
        if count > 0 {
            for axis in 0..2 {
                let far = i64::from(origin[axis]) + size[axis] as i64 - 1;
                anyhow::ensure!(
                    origin[axis] >= -TILE_COORD_LIMIT && far <= i64::from(TILE_COORD_LIMIT),
                    "Tile block outside grid bounds"
                );
            }
        }
        Ok((0..count).map(move |i| {
            [
                origin[0] + (i % size[0]) as i32,
                origin[1] + (i / size[0]) as i32,
            ]
        }))
    }

    pub fn contains_tile(&self, tile: Tile2D) -> bool {
        self.cells.values().any(|&value| value.identity() == tile.identity())
    }

    /// Inclusive bounds of the cells currently resident in memory.
    pub fn cell_bounds(&self) -> Option<([i32; 2], [i32; 2])> {
        let mut cells = self.cells.keys();
        let first = *cells.next()?;
        Some(cells.fold((first, first), |(mut low, mut high), cell| {
            for axis in 0..2 {
                low[axis] = low[axis].min(cell[axis]);
                high[axis] = high[axis].max(cell[axis]);
            }
            (low, high)
        }))
    }

    pub fn swap_tile(&mut self, old: Tile2D, new: Option<Tile2D>) -> anyhow::Result<bool> {
        let edits = self
            .cells
            .iter()
            .filter(|(_, t)| t.identity() == old.identity())
            .map(|(&cell, _)| (cell, new))
            .collect::<Vec<_>>();
        self.set_tiles(&edits)
    }

    pub fn box_fill(
        &mut self,
        origin: [i32; 2],
        size: [usize; 2],
        tile: Option<Tile2D>,
    ) -> anyhow::Result<bool> {
        let edits = Self::block_cells(origin, size)?
            .map(|cell| (cell, tile))
            .collect::<Vec<_>>();
        self.set_tiles(&edits)
    }

    /// Floods matching neighbours inside an explicit rectangle, including empty cells.
    pub fn flood_fill(
        &mut self,
        grid: Grid2D,
        seed: [i32; 2],
        origin: [i32; 2],
        size: [usize; 2],
        tile: Option<Tile2D>,
    ) -> anyhow::Result<bool> {
        anyhow::ensure!(self.chunks.is_empty(), "Embed tile chunks before editing");
        let count = Self::block_cells(origin, size)?.len();
        if count == 0 {
            return Ok(false);
        }
        let offsets: &[[i32; 2]] = if grid.layout == GridLayout2D::Hexagon {
            &[[1, 0], [0, 1], [-1, 1], [-1, 0], [0, -1], [1, -1]]
        } else {
            &[[1, 0], [0, 1], [-1, 0], [0, -1]]
        };
        let edits = self.connected_fill(seed, origin, size, tile, offsets)?;
        self.set_tiles(&edits)
    }
    fn connected_fill(&self, seed: [i32; 2], origin: [i32; 2], size: [usize; 2], tile: Option<Tile2D>, offsets: &[[i32; 2]])
        -> anyhow::Result<Vec<([i32; 2], Option<Tile2D>)>> {
        let contains = |cell: [i32; 2]| {
            (0..2).all(|a| cell[a] >= origin[a] && cell[a] < origin[a] + size[a] as i32)
        };
        if !contains(seed) {
            return Ok(Vec::new());
        }
        let original = self.tile_entity_id(seed);
        if original == tile.map(Tile2D::identity) {
            return Ok(Vec::new());
        }
        let mut seen = std::collections::BTreeSet::new();
        let mut stack = vec![seed];
        let mut edits = Vec::new();
        while let Some(cell) = stack.pop() {
            if !seen.insert(cell) || self.tile_entity_id(cell) != original {
                continue;
            }
            anyhow::ensure!(edits.len() < TILE_LIMIT, "Flood fill exceeds tile capacity");
            edits.push((cell, tile));
            for d in offsets {
                let next = [cell[0] + d[0], cell[1] + d[1]];
                if contains(next) {
                    stack.push(next);
                }
            }
        }
        Ok(edits)
    }

    pub fn get_tiles(&self, cells: &[[i32; 2]]) -> Vec<Option<Tile2D>> {
        cells.iter().map(|&c| self.get_tile(c)).collect()
    }
    pub fn get_color(&self, cell: [i32; 2]) -> Option<[f32; 4]> {
        self.get_tile(cell).map(|t| self.scripted_visual(cell, t, t).tint)
    }
    /// An empty position has the default white tile color.
    pub fn cell_color(&self, cell: [i32; 2]) -> [f32; 4] {
        self.get_color(cell).unwrap_or([1.; 4])
    }
    pub fn set_color(&mut self, cell: [i32; 2], color: [f32; 4]) -> anyhow::Result<bool> {
        if self.tile_flags(cell).lock_color {
            return Ok(false);
        }
        let Some(current) = self.get_color(cell) else { return Ok(false); };
        anyhow::ensure!(self.chunks.is_empty(), "Embed tile chunks before editing");
        anyhow::ensure!(color.iter().all(|v| v.is_finite()), "Invalid tile color");
        let mut options = self.cell_options(cell);
        options.tint_override = Some(color);
        self.set_cell_options(cell, options)?;
        self.set_script_tint(cell, color);
        Ok(current != color)
    }

    /// Insert empty columns or rows before the supplied coordinates.
    pub fn insert_cells(&mut self, at: [i32; 2], count: [u32; 2]) -> anyhow::Result<()> {
        self.shift_cells(at, count.map(i64::from), false)
    }
    /// Negative counts insert space on the lower side of the supplied position.
    pub fn insert_cells_signed(&mut self, at: [i32; 2], count: [i32; 2]) -> anyhow::Result<()> {
        self.shift_cells(at, count.map(i64::from), false)
    }
    /// Remove the selected columns and rows, closing the gaps in the remaining map.
    pub fn delete_cells(&mut self, at: [i32; 2], count: [u32; 2]) -> anyhow::Result<()> {
        self.shift_cells(at, count.map(i64::from), true)
    }
    pub fn delete_cells_signed(&mut self, at: [i32; 2], count: [i32; 2]) -> anyhow::Result<()> {
        self.shift_cells(at, count.map(i64::from), true)
    }
    fn shift_cells(&mut self, at: [i32; 2], count: [i64; 2], delete: bool) -> anyhow::Result<()> {
        self.shift_cells_reported(at, count, delete).map(|_| ())
    }

    /// Return the original signed bounds separately from the safe storage extent.
    pub fn delete_cells_reported(&mut self, at: [i32; 2], count: [i32; 2]) -> anyhow::Result<crate::rect::GridRect2D> {
        self.shift_cells_reported(at, count.map(i64::from), true)
    }

    fn shift_cells_reported(
        &mut self,
        at: [i32; 2],
        mut count: [i64; 2],
        delete: bool,
    ) -> anyhow::Result<crate::rect::GridRect2D> {
        anyhow::ensure!(self.chunks.is_empty(), "Embed tile chunks before editing");
        let mut bounds = self.map_bounds();
        let mut pivot = at.map(i64::from);
        for axis in 0..2 {
            let lo = i64::from(bounds.position[axis]);
            let hi = lo + i64::from(bounds.size[axis]);
            let p = pivot[axis];
            let n = count[axis];
            let (low, high) = if delete {
                let span = layer_shift::deletion_span(lo, hi, p, n);
                let (left, right) = (span.start, span.end);
                count[axis] = (right - left) * n.signum();
                if n < 0 {
                    pivot[axis] = right;
                    (lo + right - left, hi)
                } else {
                    pivot[axis] = left;
                    (lo, hi - right + left)
                }
            } else if n > 0 && p < hi {
                (lo, hi + n)
            } else if n < 0 && p >= lo {
                (lo + n, hi)
            } else {
                (lo, hi)
            };
            anyhow::ensure!(
                low >= i64::from(-TILE_COORD_LIMIT) && high <= i64::from(TILE_COORD_LIMIT) + 1
                    && i32::try_from(low).is_ok() && i32::try_from(high - low).is_ok(),
                "Shift exceeds tile bounds"
            );
            bounds.position[axis] = low as i32;
            bounds.size[axis] = (high - low) as i32;
        }
        let mut stored = bounds;
        stored.size = stored.size.max(glam::IVec2::ZERO);
        region::validate_bounds(stored)?;
        let scripted = self.needs_tile_refresh();
        let mut removed = Vec::new();
        let mut placed = Vec::new();
        let mut next = BTreeMap::new();
        let mut animations = BTreeMap::new();
        let mut options = BTreeMap::new();
        'cells: for (&cell, &tile) in &self.cells {
            let mut dest = cell;
            for a in 0..2 {
                let offset = count[a];
                let pos = i64::from(cell[a]);
                let pivot = pivot[a];
                if offset == 0 || (offset > 0 && pos < pivot) || (offset < 0 && pos >= pivot) {
                    continue;
                }
                let value = if delete {
                    if (pivot.min(pivot + offset)..pivot.max(pivot + offset)).contains(&pos) {
                        if scripted {
                            removed.push((cell, Some(tile), None));
                        }
                        continue 'cells;
                    }
                    pos - offset
                } else {
                    pos + offset
                };
                anyhow::ensure!(
                    value.abs() <= i64::from(TILE_COORD_LIMIT),
                    "Shift exceeds tile bounds"
                );
                dest[a] = value as i32;
            }
            if dest != cell {
                if scripted { removed.push((cell, Some(tile), None)); }
                if scripted || !self.tile_prefabs.is_empty() { placed.push((dest, None, Some(tile))); }
            }
            if let Some(clip) = self.animations.get(&cell) {
                animations.insert(dest, clip.clone());
            }
            if let Some(previous) = self.options.get(&cell) {
                let mut moved = previous.clone();
                if dest != cell {
                    moved.flags = self.scripted_visual(cell, tile, tile).flags;
                    moved.collider_override = None;
                    moved.collider = self.authored_collider(cell).clone();
                }
                options.insert(dest, moved);
            }
            next.insert(dest, tile);
        }
        if scripted {
            removed.sort_unstable_by_key(|([x, y], _, _)| (*y, *x));
            for (p, _, _) in &removed {
                self.cells.remove(p);
                self.options.remove(p);
                self.animations.remove(p);
            }
            let affected = self.script_refresh_positions(&removed);
            self.refresh_tiles(&affected);
        }
        self.authored_bounds = Some(stored);
        self.options = options;
        self.animations = animations;
        self.cells = next;
        self.asset_slots.rebuild(&self.cells);
        self.reinstance_shifted_static_prefabs(&placed);
        if scripted {
            placed.sort_unstable_by_key(|([x, y], _, _)| (*y, *x));
            let affected = self.script_refresh_positions(&placed);
            self.refresh_shifted_tiles(&affected, placed.len());
        }
        Ok(bounds)
    }

    /// Clear loaded cells and references to streamed chunks. Chunk files may be shared.
    pub fn clear_all_tiles(&mut self) {
        self.authored_bounds = None;
        self.options.clear();
        self.animations.clear();
        self.chunks.clear();
        self.cells.clear();
        self.asset_slots=Default::default();
        self.clear_script_cells();
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(self.animation_frame_rate.is_finite(), "Invalid map animation frame rate");
        if let Some(bounds)=self.authored_bounds { region::validate_bounds(bounds)?; }
        anyhow::ensure!(self.tile_anchor.is_none_or(|a| a.is_finite()), "Invalid tile anchor");
        anyhow::ensure!(self.orientation_matrix.is_none_or(|m| m.is_finite()), "Invalid tilemap orientation");
        self.overrides.validate()?;
        for paths in self.sprite_physics.values() { for path in paths { path.validate()?; } }
        anyhow::ensure!(self.neighborhoods.values().all(|pattern|
            pattern.animation.as_ref().is_none_or(RuleAnimation2D::valid)
            && pattern.random_transform.is_none_or(|r| r.scale.is_finite())
            && pattern.random_sprites.iter().all(|s| Tile2D {uv:s.uv, ..Default::default()}.valid())),
            "Invalid random tile rule output");
        anyhow::ensure!(self.tile_prefabs.values().all(|p| prefab_instances::valid_prefab(p)), "Invalid tile prefab path");
        anyhow::ensure!(
            self.cells.len() <= TILE_LIMIT,
            "Too many tiles in one Tilemap"
        );
        anyhow::ensure!(
            self.chunks
                .iter()
                .all(|(key, path)| key.iter().all(|k| (-128..=128).contains(k))
                    && crate::assets::valid_asset_path(path)),
            "Invalid tile chunk reference"
        );
        for (cell, options) in &self.options {
            anyhow::ensure!(
                self.cells.contains_key(cell) || !self.chunks.is_empty(),
                "Missing tile with options"
            );
            options.validate()?;
        }
        for (cell, clip) in &self.animations {
            anyhow::ensure!(
                self.cells.contains_key(cell) || !self.chunks.is_empty(),
                "Missing animated tile"
            );
            clip.validate()?;
        }
        for (coord, tile) in &self.cells {
            anyhow::ensure!(
                coord
                    .iter()
                    .all(|&n| (-TILE_COORD_LIMIT..=TILE_COORD_LIMIT).contains(&n))
                    && tile.valid(),
                "Invalid tile at {coord:?}"
            );
        }
        anyhow::ensure!(
            self.rules.iter().all(|(&id, rules)| id > 0
                && rules.iter().all(|rule| rule.requires <= 63
                    && rule.excludes <= 63
                    && rule.requires & rule.excludes == 0
                    && rule.variant.valid()
                    && rule.variant.rule.is_none())),
            "Invalid tile rule settings"
        );
        Ok(())
    }

    pub fn rendered_tile(&self, grid: Grid2D, cell: [i32; 2]) -> Option<Tile2D> {
        let tile = self.visible_tile(grid, cell, *self.cells.get(&cell)?).0;
        (tile.sprite_binding != TileSpriteBinding2D::None).then_some(tile)
    }

    /// The displayed sprite reference, including its asset identity or atlas rectangle.
    pub fn get_sprite(&self, grid: Grid2D, cell: [i32; 2]) -> Option<neighborhood::RuleSprite2D> {
        self.rendered_tile(grid, cell).map(|t| neighborhood::RuleSprite2D {binding:t.sprite_binding, uv:t.uv})
    }

    fn visible_tile(&self, grid: Grid2D, cell: [i32; 2], tile: Tile2D) -> (Tile2D,(i32,bool,bool)) {
        let (variant,pose) = self.tile_variant(grid, cell, tile);
        let base = self.scripted_visual(cell, tile, variant);
        let mut tile = self.sample_rule_sprite(cell, base, self.cell_animation(cell));
        let uv = self.overrides.sprite(tile.uv);
        if uv != tile.uv && tile.sprite_binding != TileSpriteBinding2D::None {
            tile.sprite_binding = TileSpriteBinding2D::Atlas;
            tile.uv = uv;
        }
        (tile,pose)
    }
    fn sample_rule_sprite(&self, cell: [i32; 2], mut tile: Tile2D, animation: Option<&TileAnimation2D>) -> Tile2D {
        let instance = self.builtin_sprite_override(cell);
        if let Some(instance) = instance { instance.apply_instance_sprite(&mut tile); }
        if let Some((clip, index)) = animation.and_then(|clip| clip.displayed_frame().map(|index| (clip, index))) {
            let frame = clip.frame_sprite(index);
            if let Some(sprite) = instance.map_or(frame, |rule| rule.instance_sprite(frame)) {
                tile.uv = sprite.uv;
                tile.sprite_binding = sprite.binding;
            }
        }
        tile
    }
    fn tile_variant(&self, grid: Grid2D, cell: [i32; 2], tile: Tile2D) -> (Tile2D,(i32,bool,bool)) {
        let Some(id) = tile.rule else { return (tile, (0, false, false)); };
        let Some((index, pose)) = self.matched_rule(grid, cell, id) else {
            return (tile, (0, false, false));
        };
        let Some(output) = self.rule_output(cell,id,index) else {
            return (tile, (0,false,false));
        };
        let pattern = self.neighborhoods.get(&(id,index));
        (output, pattern.map_or(pose, |p| p.output_pose(cell, pose)))
    }

    fn matched_rule(&self, grid: Grid2D, cell: [i32; 2], id: u16) -> Option<(usize, (i32, bool, bool))> {
        self.matched_rule_where(grid, cell, id, |_| true)
    }

    fn matched_rule_where(&self, grid: Grid2D, cell: [i32; 2], id: u16, include: impl FnMut(usize) -> bool) -> Option<(usize, (i32, bool, bool))> {
        self.matched_rule_for(grid,cell,id,self.rule_matching_identity(cell),include)
    }

    fn matched_rule_for(&self, grid:Grid2D, cell:[i32;2], id:u16, source:Option<identity::TileIdentity2D>, mut include:impl FnMut(usize)->bool) -> Option<(usize,(i32,bool,bool))> {
        let rules = self.rules.get(&id)?;
        let neighbors = grid.rule_mask_offsets()
            .iter()
            .enumerate()
            .fold(0_u8, |mask, (index, offset)| {
                let at = [cell[0].wrapping_add(offset[0]), cell[1].wrapping_add(offset[1])];
                if self
                    .cells
                    .get(&at)
                    .is_some_and(|neighbor| neighbor.rule == Some(id))
                {
                    mask | (1 << index)
                } else {
                    mask
                }
            });
        for (index,rule) in rules.iter().enumerate().filter(|(i, _)| include(*i)) {
            let pattern = self.neighborhoods.get(&(id,index));
            let pose = if let Some(pattern)=pattern.filter(|p| !p.use_rule_masks) {
                source.and_then(|s| pattern.matching_pose_for(self,cell,s))
            } else {
                (neighbors & rule.requires == rule.requires && neighbors & rule.excludes == 0).then_some((0,false,false))
            };
            if let Some(pose)=pose {
                return Some((index, pose));
            }
        }
        None
    }

    pub fn cell_visual_matrix(&self,grid:Grid2D,cell:[i32;2])->glam::Affine2 {
        cell_options::planar(self.cell_visual_matrix4(grid, cell))
    }

    pub fn cell_visual_matrix4(&self, grid: Grid2D, cell: [i32; 2]) -> glam::Mat4 {
        let options = self.cell_options(cell);
        let (rotation, x, y) = self.get_tile(cell).map(|t| self.tile_variant(grid, cell, t).1).unwrap_or_default();
        let rule = glam::Affine2::from_scale_angle_translation(
            Vec2::new(if x {-1.} else {1.}, if y {-1.} else {1.}),
            -(rotation as f32).to_radians(), Vec2::ZERO);
        options.matrix4() * cell_options::embed(rule)
    }

    pub fn sprites(
        &self,
        grid: Grid2D,
        transform: Transform,
    ) -> impl Iterator<Item = (Transform, Sprite)> + '_ {
        self.sprite_draws(grid, transform).map(|(pose, sprite, _)| (pose, sprite))
    }

    pub(crate) fn sprite_draws(
        &self, grid: Grid2D, transform: Transform,
    ) -> impl Iterator<Item = (Transform, Sprite, Option<glam::Mat4>)> + '_ {
        let matrix = transform.matrix();
        self.cells
            .iter()
            .filter(move |_| self.renderer_enabled)
            .filter_map(move |(&cell, tile)| {
                let (tile,(degrees,mirror_x,mirror_y)) = self.visible_tile(grid, cell, *tile);
                if tile.sprite_binding == TileSpriteBinding2D::None { return None; }
                let center = self.visual_center(grid, cell);
                let mut pose = Transform { position: matrix.transform_point3(center), ..transform };
                let script = self.script_transform(cell);
                let mut derived = TileCellOptions2D::default();
                let options = self.options.get(&cell).or_else(|| {
                    script.map(|local| {
                        derived.set_matrix4(local);
                        &derived
                    })
                });
                if let Some(o) = options {
                    pose.position = matrix.transform_point3(center + o.offset.extend(0.));
                    pose.rotation *= glam::Quat::from_rotation_z(o.radians);
                    pose.scale *= o.scale.extend(1.);
                }
                let radians = -(degrees as f32).to_radians();
                if degrees != 0 { pose.rotation *= glam::Quat::from_rotation_z(radians); }
                if mirror_x { pose.scale.x = -pose.scale.x; }
                if mirror_y { pose.scale.y = -pose.scale.y; }
                let exact = (self.orientation_matrix.is_some() || options.is_some_and(|o| o.full_matrix.is_some())).then(|| {
                    let mirrors = Vec2::new(if mirror_x { -1. } else { 1. }, if mirror_y { -1. } else { 1. });
                    // Unity retains the homogeneous row in GetTransformMatrix but transforms
                    // tile vertices as affine points, without perspective division.
                    let mut local = options.map_or(glam::Mat4::IDENTITY, |o| o.matrix4());
                    local.x_axis.w = 0.;
                    local.y_axis.w = 0.;
                    local.z_axis.w = 0.;
                    local.w_axis.w = 1.;
                    matrix * glam::Mat4::from_translation(center) * cell_options::embed(self.orientation_matrix.unwrap_or(glam::Affine2::IDENTITY)) * local *
                        cell_options::embed(glam::Affine2::from_scale_angle_translation(mirrors, radians, Vec2::ZERO))

                });
                if let Some(exact) = exact {
                    pose.position = exact.w_axis.truncate();
                    if self.orientation_matrix.is_some() {
                        let axes = cell_options::planar(exact).matrix2;
                        pose.rotation = glam::Quat::from_rotation_z(axes.x_axis.y.atan2(axes.x_axis.x));
                        pose.scale.x = axes.x_axis.length();
                        pose.scale.y = axes.y_axis.length().copysign(axes.determinant());
                    }
                }
                Some((
                    pose,
                    Sprite {
                        uv: tile.uv,
                        ..Sprite::solid(grid.cell_size, tile.tint)
                    },
                    exact,
                ))
            })
    }

    pub fn obstacles(
        &self,
        grid: Grid2D,
        transform: Transform,
    ) -> impl Iterator<Item = (Vec2, Collider2D)> + '_ {
        let matrix = transform.matrix();
        let half = grid.cell_size * 0.5;
        let half_extents = matrix.x_axis.truncate().truncate().abs() * half.x
            + matrix.y_axis.truncate().truncate().abs() * half.y;
        self.cells
            .keys()
            .filter(move |cell| {
                self.collider
                    && grid.layout == GridLayout2D::Rectangle
                    && !self.options.contains_key(*cell)
                    && self.script_transform(**cell).is_none_or(|m| cell_options::planar(m) == glam::Affine2::IDENTITY)
                    && matches!(self.effective_collider_on_grid(grid,**cell), TileCollision2D::Grid)
                    && self.cell_animation(**cell).and_then(|a|a.active_collider()).is_none()
            })
            .map(move |&cell| {
                let center = self.visual_center(grid,cell).truncate();
                (
                    matrix.transform_point3(center.extend(0.)).truncate(),
                    Collider2D { half_extents },
                )
            })
    }

    pub(crate) fn cell_contours(
        &self,
        grid: Grid2D,
    ) -> impl Iterator<Item = crate::components::PolygonCollider2D> + '_ {
        self.cells
            .keys()
            .filter(move |_| self.collider)
            .flat_map(move |&cell| {
                let center = self.visual_center(grid,cell).truncate();
                let physics=self.cell_animation(cell).and_then(|a|a.active_collider());
                let script_matrix = self.script_transform(cell).map(cell_options::planar).filter(|m| *m != glam::Affine2::IDENTITY);
                let options = self.options.get(&cell);
                let collision = physics.unwrap_or_else(|| self.effective_collider_on_grid(grid,cell));
                if physics.is_none() && options.is_none() && script_matrix.is_none() && *collision == TileCollision2D::Grid {
                    return if grid.layout != GridLayout2D::Rectangle {
                        vec![crate::components::PolygonCollider2D {
                            extra_paths: Vec::new(),
                            no_paths: false,
                            points: grid.cell_vertices(cell).map(|p|p+center-grid.center(cell)).collect(),
                        }]
                    } else {
                        Vec::new()
                    };
                };
                let transform = options.map(|o| o.matrix()).or(script_matrix).unwrap_or_default();
                // A collapsed tile has no area and produces no TilemapCollider2D shapes.
                if transform.matrix2.determinant() == 0. {
                    return Vec::new();
                }
                let make = |points: Vec<Vec2>| crate::components::PolygonCollider2D {
                    extra_paths: Vec::new(),
                    no_paths: false,
                    points: points
                        .into_iter()
                        .map(|p| center + transform.transform_point2(p))
                        .collect(),
                };
                match collision {
                    TileCollision2D::None => Vec::new(),
                    TileCollision2D::Grid => {
                        vec![make(grid.cell_vertices(cell).map(|p| p - grid.center(cell)).collect())]
                    }
                    TileCollision2D::Sprite(_) | TileCollision2D::SpriteAsset => {
                        let paths = match collision {
                            TileCollision2D::Sprite(paths) => std::borrow::Cow::Borrowed(paths.as_slice()),
                            _ => self.sprite_collider_paths(grid, cell),
                        };
                        let transform = self.orientation_matrix.unwrap_or(glam::Affine2::IDENTITY) * self.cell_visual_matrix(grid,cell);
                        let transform_path = |points: &[Vec2]| points.iter()
                            .map(|&point| center + transform.transform_point2(point)).collect();
                        paths.iter().map(|p| crate::components::PolygonCollider2D {
                            points: transform_path(&p.points),
                            extra_paths: p.extra_paths.iter().map(|path| transform_path(path)).collect(),
                            no_paths: p.no_paths,
                        }).collect()
                    }
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounded_flood_and_column_shift_preserve_other_tiles() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let wall = Some(Tile2D::default());
        let paint = Some(Tile2D {
            tint: [0.5; 4],
            ..Default::default()
        });
        map.box_fill([0, 0], [1, 3], wall)?;
        map.flood_fill(Grid2D::default(), [-1, 0], [-1, 0], [3, 3], paint)?;
        assert_eq!(map.get_tile([-1, 2]), paint);
        assert_eq!(map.get_tile([1, 1]), None);
        let before = map.clone();
        map.insert_cells([0, 0], [2, 0])?;
        assert_eq!(map.get_tile([2, 0]), wall);
        map.delete_cells([0, 0], [2, 0])?;
        assert_eq!(map, before);
        assert!(map.insert_cells([0, 0], [u32::MAX, 0]).is_err());
        assert_eq!(map, before);
        Ok(())
    }

    #[test]
    fn tile_edits_are_atomic_and_blocks_are_row_major() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let tile = Some(Tile2D::default());
        let cells = [None, tile, tile, None];
        map.set_tiles_block([-2, -1], [2, 2], &cells)?;
        assert_eq!(map.get_tile([-1, -1]), tile);
        assert_eq!(map.get_tiles_block([-2, -1], [2, 2])?, cells);
        let before = map.clone();
        assert!(
            map.set_tiles(&[([-1, -1], None), ([TILE_COORD_LIMIT + 1, 0], tile)])
                .is_err()
        );
        assert!(map.set_tiles_block([0, 0], [2, 2], &cells[..2]).is_err());
        assert_eq!(map, before);
        assert!(!map.set_tiles(&[([-1, -1], None), ([-1, -1], tile)])?);
        map.clear_all_tiles();
        assert!(map.cells.is_empty());
        Ok(())
    }

    #[test]
    fn centers_and_shapes_round_trip_on_each_grid_and_rule_tiles_react_to_neighbors() {
        for layout in GridLayout2D::ALL {
            let grid = Grid2D {
                layout,
                cell_size: Vec2::new(2.0, 1.0),
            };
            for cell in [[0, 0], [4, -5], [-7, 3], [-4, -9]] {
                assert_eq!(grid.cell_at(grid.center(cell)), Some(cell));
                let shape = grid.cell_vertices(cell).collect::<Vec<_>>();
                assert_eq!(
                    shape.len(),
                    if layout == GridLayout2D::Hexagon {
                        6
                    } else {
                        4
                    }
                );
            }
            let mut map = Tilemap2D::default();
            let brush = Tile2D {
                rule: Some(1),
                ..Default::default()
            };
            let variant = Tile2D {
                tint: [0.0, 0.5, 1.0, 1.0],
                ..Default::default()
            };
            map.rules.insert(
                1,
                vec![TileRule2D {
                    requires: 1,
                    excludes: 0,
                    variant,
                }],
            );
            map.cells.insert([0, 0], brush);
            assert_eq!(map.rendered_tile(grid, [0, 0]), Some(brush));
            map.cells.insert([1, 0], brush);
            assert_eq!(map.rendered_tile(grid, [0, 0]), Some(variant));
            assert!(map.validate().is_ok());
        }
    }
}

mod changes;
pub use changes::TileChange2D;

pub mod region;
pub mod layer_shift;
mod plain_asset;
pub use plain_asset::TileAsset2D;
