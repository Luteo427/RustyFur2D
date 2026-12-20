use super::{Tile2D, Tilemap2D};
use anyhow::{ensure, Result};

/// Legacy value tiles keep their exact authored identity without assigning IDs during reads.
#[derive(
    Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, serde::Serialize, serde::Deserialize,
)]
pub enum TileIdentity2D {
    Asset([u8; 16]),
    Embedded {
        #[serde(default, skip_serializing_if="super::TileColliderType2D::is_grid")]
        collider: super::TileColliderType2D,
        #[serde(default, skip_serializing_if = "super::TileSpriteBinding2D::is_atlas")]
        sprite: super::TileSpriteBinding2D,
        rule: Option<u16>,
        uv: [u32; 4],
        tint: [u32; 4],
    },
}
impl Tile2D {
    pub fn with_new_asset_id(mut self) -> Result<Self> {
        let mut id = [0; 16];
        getrandom::fill(&mut id).map_err(|e| anyhow::anyhow!("Generating tile ID: {e}"))?;
        self.asset_id = Some(id);
        Ok(self)
    }
    pub fn identity(self) -> TileIdentity2D {
        let bits = |f: f32| if f == 0. { 0 } else { f.to_bits() };
        self.asset_id.map_or_else(
            || TileIdentity2D::Embedded {
                collider: self.collider_type,
                sprite: self.sprite_binding,
                rule: self.rule,
                uv: self.uv.map(bits),
                tint: self.tint.map(bits),
            },
            TileIdentity2D::Asset,
        )
    }
}
impl Tilemap2D {
    pub fn tile_entity_id(&self, cell: [i32; 2]) -> Option<TileIdentity2D> {
        self.get_tile(cell).map(Tile2D::identity)
    }
    pub fn tile_ids_from_offsets(
        &self,
        origin: [i32; 2],
        offsets: &[[i32; 2]],
        dest: &mut [Option<TileIdentity2D>],
    ) -> Result<usize> {
        ensure!(dest.len() >= offsets.len(), "Tile ID buffer is too small");
        for (&offset, slot) in offsets.iter().zip(dest) {
            *slot = origin[0]
                .checked_add(offset[0])
                .zip(origin[1].checked_add(offset[1]))
                .and_then(|(x, y)| self.tile_entity_id([x, y]));
        }
        Ok(offsets.len())
    }
    pub fn tile_ids_from_block(
        &self,
        origin: [i32; 2],
        offset: [i32; 2],
        size: [usize; 2],
        dest: &mut [Option<TileIdentity2D>],
    ) -> Result<usize> {
        let count = size[0]
            .checked_mul(size[1])
            .ok_or_else(|| anyhow::anyhow!("Invalid tile ID block"))?;
        ensure!(dest.len() >= count, "Tile ID buffer is too small");
        for (i, slot) in dest[..count].iter_mut().enumerate() {
            let x = i128::from(origin[0]) + i128::from(offset[0]) + (i % size[0]) as i128;
            let y = i128::from(origin[1]) + i128::from(offset[1]) + (i / size[0]) as i128;
            *slot = i32::try_from(x)
                .ok()
                .zip(i32::try_from(y).ok())
                .and_then(|(x, y)| self.tile_entity_id([x, y]));
        }
        Ok(count)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_looking_assets_preserve_ids_and_block_order_after_reload() -> Result<()> {
        let a = Tile2D::default().with_new_asset_id()?;
        let b = Tile2D::default().with_new_asset_id()?;
        let mut map = Tilemap2D::default();
        for (p, t) in [([-1, 1], a), ([0, 2], b), ([3, 5], a)] {
            map.set_tile(p, Some(t))?;
        }
        let map: Tilemap2D = ron::from_str(&ron::to_string(&map)?)?;
        let mut out = [Some(a.identity()); 5];
        map.tile_ids_from_block([0, 1], [-1, 0], [2, 2], &mut out)?;
        assert_eq!(
            out,
            [
                Some(a.identity()),
                None,
                None,
                Some(b.identity()),
                Some(a.identity())
            ]
        );
        assert_eq!(map.usage(Default::default()).used_tiles().len(), 2);
        map.tile_ids_from_offsets([0, 0], &[[3, 5], [-1, 1], [0, 2]], &mut out)?;
        assert_eq!(
            out[..3],
            [Some(a.identity()), Some(a.identity()), Some(b.identity())]
        );
        let before = out;
        assert!(map
            .tile_ids_from_block([0, 0], [0, 0], [3, 2], &mut out)
            .is_err());
        assert_eq!(out, before);
        Ok(())
    }
}
