use super::{Grid2D, Tile2D, TileSpriteBinding2D, Tilemap2D};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UsedTileSprite2D {
    pub asset_id: Option<[u8; 16]>,
    pub uv: [f32; 4],
}
use std::collections::BTreeSet;

/// Owned tiles, positions and atlas regions from the currently resident map.
/// Build one snapshot and reuse it for count, range and caller-buffer queries.
pub struct TileUsage2D {
    cells: Vec<([i32; 2], Tile2D)>,
    tiles: Vec<Tile2D>,
    sprites: Vec<[f32; 4]>,
    sprite_assets: Vec<UsedTileSprite2D>,
}

fn key(v: [f32; 4]) -> [u32; 4] {
    v.map(|x| if x == 0. { 0 } else { x.to_bits() })
}
fn row([x, y]: [i32; 2]) -> (i32, i32) {
    (y, x)
}
fn copy_into<T: Copy>(source: &[T], out: &mut [T]) -> usize {
    let count = source.len().min(out.len());
    out[..count].copy_from_slice(&source[..count]);
    count
}
impl Tilemap2D {
    pub fn usage(&self, grid: Grid2D) -> TileUsage2D {
        let mut cells: Vec<_> = self.cells.iter().map(|(&p, &tile)| (p, tile)).collect();
        cells.sort_unstable_by_key(|(p, _)| row(*p));
        let tiles = self.ordered_used_tile_assets();
        let mut sprite_assets = Vec::new();
        let mut seen_sprites = BTreeSet::new();
        for &(p, tile) in &cells {
            let variant = self.tile_variant(grid, p, tile).0;
            let mut variant = self.scripted_visual(p, tile, variant);
            if let Some(instance) = self.builtin_sprite_override(p) {
                instance.apply_instance_sprite(&mut variant);
            }
            if variant.sprite_binding == TileSpriteBinding2D::None {
                continue;
            }
            let uv = self.overrides.sprite(variant.uv);
            let asset_id = match variant.sprite_binding {
                TileSpriteBinding2D::Asset(id) if uv == variant.uv => Some(id),
                _ => None,
            };
            let identity = (asset_id, if asset_id.is_some() { [0; 4] } else { key(uv) });
            if seen_sprites.insert(identity) {
                sprite_assets.push(UsedTileSprite2D { asset_id, uv });
            }
        }
        TileUsage2D {
            cells,
            tiles,
            sprites: sprite_assets.iter().map(|s| s.uv).collect(),
            sprite_assets,
        }
    }
}
impl TileUsage2D {
    pub fn used_tiles(&self) -> &[Tile2D] {
        &self.tiles
    }
    pub fn used_tiles_in<A: allocator_api2::alloc::Allocator>(
        &self,
        allocator: A,
    ) -> anyhow::Result<allocator_api2::vec::Vec<Tile2D, A>> {
        let mut tiles = allocator_api2::vec::Vec::new_in(allocator);
        tiles.try_reserve_exact(self.tiles.len())?;
        tiles.extend_from_slice(&self.tiles);
        Ok(tiles)
    }
    pub fn used_sprite_assets(&self) -> &[UsedTileSprite2D] {
        &self.sprite_assets
    }
    pub fn used_sprite_assets_into(&self, out: &mut [UsedTileSprite2D]) -> usize {
        copy_into(&self.sprite_assets, out)
    }
    pub fn used_sprite_assets_in<A: allocator_api2::alloc::Allocator>(
        &self,
        allocator: A,
    ) -> anyhow::Result<allocator_api2::vec::Vec<UsedTileSprite2D, A>> {
        let mut out = allocator_api2::vec::Vec::new_in(allocator);
        out.try_reserve_exact(self.sprite_assets.len())?;
        out.extend_from_slice(&self.sprite_assets);
        Ok(out)
    }
    pub fn used_sprites(&self) -> &[[f32; 4]] {
        &self.sprites
    }
    pub fn used_tiles_into(&self, out: &mut [Tile2D]) -> usize {
        copy_into(&self.tiles, out)
    }
    pub fn used_sprites_into(&self, out: &mut [[f32; 4]]) -> usize {
        copy_into(&self.sprites, out)
    }
    pub fn positions(&self) -> impl ExactSizeIterator<Item = [i32; 2]> + '_ {
        self.cells.iter().map(|(p, _)| *p)
    }
    pub fn range(&self, start: [i32; 2], end: [i32; 2]) -> &[([i32; 2], Tile2D)] {
        let start = self.cells.partition_point(|(p, _)| row(*p) < row(start));
        let end = self.cells.partition_point(|(p, _)| row(*p) <= row(end));
        &self.cells[start..end.max(start)]
    }
    pub fn range_into(
        &self,
        start: [i32; 2],
        end: [i32; 2],
        positions: &mut [[i32; 2]],
        tiles: &mut [Tile2D],
    ) -> usize {
        let values = self.range(start, end);
        let count = values.len().min(positions.len()).min(tiles.len());
        for (i, &(p, v)) in values[..count].iter().enumerate() {
            positions[i] = p;
            tiles[i] = v;
        }
        count
    }
}

/// Empty tile references for bulk reads and writes; the slice owns its allocation.
pub fn tile_array(size: usize) -> anyhow::Result<Box<[Option<Tile2D>]>> {
    let mut result = Vec::new();
    result.try_reserve_exact(size)?;
    result.resize(size, None);
    Ok(result.into_boxed_slice())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_sprite_assets_independently_of_tiles_and_animation_frames() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let a = Tile2D {
            sprite_binding: TileSpriteBinding2D::Asset([1; 16]),
            ..Tile2D::new_tile_asset()?
        };
        let b = Tile2D {
            sprite_binding: TileSpriteBinding2D::Asset([2; 16]),
            ..Tile2D::new_tile_asset()?
        };
        let missing = Tile2D {
            sprite_binding: TileSpriteBinding2D::None,
            ..Tile2D::new_tile_asset()?
        };
        for (x, tile) in [a, b, missing, a].into_iter().enumerate() {
            map.set_tile([x as i32, 0], Some(tile))?;
        }
        map.animations.insert(
            [0, 0],
            super::super::TileAnimation2D::new(vec![[0., 0., 1., 1.]], 1.)?,
        );
        let map: Tilemap2D = ron::from_str(&ron::to_string(&map)?)?;
        let usage = map.usage(Default::default());
        assert_eq!(usage.used_tiles().len(), 3);
        let refs = usage.used_sprite_assets_in(allocator_api2::alloc::Global)?;
        assert_eq!(
            refs.iter().map(|s| s.asset_id).collect::<Vec<_>>(),
            [Some([1; 16]), Some([2; 16])]
        );
        assert_eq!(refs[0].uv, refs[1].uv);
        assert!(map.rendered_tile(Default::default(), [2, 0]).is_none());
        assert_eq!(
            map.sprites(Default::default(), Default::default()).count(),
            3
        );
        Ok(())
    }
    #[test]
    fn sparse_ranges_are_row_major_and_used_tiles_are_unique() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        for p in [[9, 0], [-8, 1], [1, 1], [-3, 0]] {
            map.set_tile(p, Some(Tile2D::default()))?;
        }
        let usage = map.usage(Default::default());
        let mut positions = [[7; 2]; 3];
        let mut tiles = [Tile2D::default(); 2];
        assert_eq!(
            usage.range_into([9, 0], [1, 1], &mut positions, &mut tiles),
            2
        );
        assert_eq!(positions, [[9, 0], [-8, 1], [7, 7]]);
        assert_eq!(usage.used_tiles().len(), 1);
        assert_eq!(usage.used_sprites().len(), 1);
        assert!(usage.range([1, 1], [-1, 0]).is_empty());
        assert_eq!(tile_array(3)?.len(), 3);
        Ok(())
    }
}
