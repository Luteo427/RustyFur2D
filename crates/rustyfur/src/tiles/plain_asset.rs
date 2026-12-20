use super::{
    script::{ScriptedTileAsset2D, TileScript2D, TileVisualData2D},
    Tile2D, Tilemap2D,
};
use anyhow::{ensure, Result};
use glam::Mat4;
use serde::{Deserialize, Serialize};

/// A plain authored tile. References are stable sprite asset keys and prefab
/// paths; no process-local object pointers are serialized.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TileAsset2D {
    pub tile: Tile2D,
    pub prefab: Option<String>,
    pub transform: Mat4,
}

impl TileAsset2D {
    pub fn new() -> Result<Self> {
        Ok(Self {
            tile: Tile2D::new_tile_asset()?,
            prefab: None,
            transform: Mat4::IDENTITY,
        })
    }

    pub fn get_tile_data(&self) -> TileVisualData2D {
        TileVisualData2D {
            sprite_binding: self.tile.sprite_binding,
            uv: self.tile.uv,
            tint: self.tile.tint,
            collider: self.tile.collider_type.collision().clone(),
            flags: self.tile.flags,
            transform: self.transform,
            prefab: self.prefab.clone(),
        }
    }

    /// Build a shared runtime snapshot before publishing it to any maps.
    pub fn on_enable(&self) -> Result<ScriptedTileAsset2D> {
        ensure!(self.tile.asset_id.is_some(), "Missing tile asset ID");
        ensure!(
            self.tile.rule.is_none(),
            "Use a rule tile for neighbor selection"
        );
        ensure!(self.transform.is_finite(), "Invalid tile transform");
        ScriptedTileAsset2D::load(self.tile, self.get_tile_data())
    }

    /// Refresh the cached sprite and prefab together, including explicit nulls.
    /// The caller supplies every map using this asset in the editing session.
    pub fn on_validate<'a>(
        &self,
        maps: impl IntoIterator<Item = &'a mut Tilemap2D>,
    ) -> Result<ScriptedTileAsset2D> {
        let snapshot = self.on_enable()?;
        for map in maps {
            map.bind_tile_script(&snapshot);
        }
        Ok(snapshot)
    }
}

impl TileScript2D for TileVisualData2D {
    fn get_tile_data(&self, _: &Tilemap2D, _: [i32; 2], data: &mut TileVisualData2D) {
        data.clone_from(self);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::{TileColliderType2D, TileSpriteBinding2D};

    #[test]
    fn tile_validation_replaces_both_references_on_resident_maps() -> Result<()> {
        let mut asset = TileAsset2D::new()?;
        let mut data = asset.get_tile_data();
        asset.tile.sprite_binding = TileSpriteBinding2D::new_asset()?;
        asset.tile.tint = [0.2, 0.3, 0.4, 0.5];
        asset.tile.flags.lock_transform = true;
        asset.tile.collider_type = TileColliderType2D::Grid;
        asset.transform = Mat4::from_rotation_z(0.7);
        asset.prefab = Some("FX/Spark".into());
        let serialized = serde_json::to_string(&asset)?;
        let mut loaded: TileAsset2D = serde_json::from_str(&serialized)?;
        let snapshot = loaded.on_enable()?;
        let mut maps = [Tilemap2D::default(), Tilemap2D::default()];
        for map in &mut maps {
            map.bind_tile_script(&snapshot);
            map.set_tile([1, 2], Some(snapshot.tile()))?;
            map.query_tile_visual_data(Default::default(), [1, 2], &mut data)?;
            assert_eq!(data, asset.get_tile_data());
        }
        loaded.tile.sprite_binding = TileSpriteBinding2D::None;
        loaded.prefab = None;
        loaded.transform = Mat4::NAN;
        assert!(loaded.on_validate(&mut maps).is_err());
        for map in &maps {
            map.query_tile_visual_data(Default::default(), [1, 2], &mut data)?;
            assert_eq!(data, asset.get_tile_data());
        }
        loaded.transform = Mat4::IDENTITY;
        let replacement = loaded.on_validate(&mut maps)?;
        assert_eq!(replacement.id(), snapshot.id());
        for map in &maps {
            map.query_tile_visual_data(Default::default(), [1, 2], &mut data)?;
            assert_eq!(data, loaded.get_tile_data());
        }
        Ok(())
    }
}
