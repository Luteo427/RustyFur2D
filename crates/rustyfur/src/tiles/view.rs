use super::{Grid2D, Tile2D, TileFlags2D, Tilemap2D, identity::TileIdentity2D};
use crate::components::Sprite;
use hecs::{Component, Entity, World};
/// Read a tilemap and its owning object's components from the same world as the game.
#[derive(Clone, Copy)]
pub struct TilemapView<'w> {
    world: &'w World,
    owner: Entity,
}
impl<'w> TryFrom<(&'w World, Entity)> for TilemapView<'w> {
    type Error = anyhow::Error;
    fn try_from((world, owner): (&'w World, Entity)) -> anyhow::Result<Self> {
        Self::new(world, owner)
    }
}
impl<'w> TilemapView<'w> {
    pub fn new(world: &'w World, owner: Entity) -> anyhow::Result<Self> {
        anyhow::ensure!(
            world.entity(owner)?.has::<Tilemap2D>(),
            "Owner has no tilemap"
        );
        Ok(Self { world, owner })
    }
    pub fn component<T: Component>(&self) -> Option<hecs::Ref<'w, T>> {
        self.world.get::<&T>(self.owner).ok()
    }
    fn map(&self) -> hecs::Ref<'w, Tilemap2D> {
        self.world
            .get::<&Tilemap2D>(self.owner)
            .expect("tilemap view borrows the world")
    }
    fn grid(&self) -> Grid2D {
        self.component::<Grid2D>()
            .map_or_else(Default::default, |g| *g)
    }
    pub fn refresh_tile(&self, cell: [i32; 2]) -> anyhow::Result<()> {
        self.world
            .get::<&mut Tilemap2D>(self.owner)?
            .refresh_tile(cell);
        Ok(())
    }
    pub fn refresh_tiles(&self, cells: &[[i32; 2]]) -> anyhow::Result<()> {
        self.world
            .get::<&mut Tilemap2D>(self.owner)?
            .refresh_tiles(cells);
        Ok(())
    }
    pub fn tile(&self, cell: [i32; 2]) -> Option<Tile2D> {
        self.map().get_tile(cell)
    }
    /// Keep a shared borrow of the map until the returned tile or script is dropped.
    pub fn get_tile_as<T: std::any::Any>(&self, cell: [i32; 2]) -> Option<hecs::Ref<'w, T>> {
        let map = self.map();
        map.get_tile_as::<T>(cell)?;
        Some(hecs::Ref::map(map, |map| {
            map.get_tile_as::<T>(cell).expect("tile is shared-borrowed")
        }))
    }
    /// Read a concrete tile or script while the view holds the world's component borrow.
    pub fn with_tile_as<T: std::any::Any, R>(
        &self,
        cell: [i32; 2],
        read: impl FnOnce(&T) -> R,
    ) -> Option<R> {
        self.map().get_tile_as(cell).map(read)
    }
    pub fn tile_id(&self, cell: [i32; 2]) -> Option<TileIdentity2D> {
        self.map().tile_entity_id(cell)
    }
    pub fn flags(&self, cell: [i32; 2]) -> TileFlags2D {
        self.map().tile_flags(cell)
    }
    pub fn color(&self, cell: [i32; 2]) -> [f32; 4] {
        self.map().cell_color(cell)
    }
    pub fn sprite_reference(&self, cell: [i32; 2]) -> Option<super::neighborhood::RuleSprite2D> {
        self.map().get_sprite(self.grid(), cell)
    }
    pub fn sprite(&self, cell: [i32; 2]) -> Option<Sprite> {
        let grid = self.grid();
        let tile = self.map().rendered_tile(grid, cell)?;
        Some(Sprite {
            uv: tile.uv,
            ..Sprite::solid(grid.cell_size, tile.tint)
        })
    }
    pub fn transform_matrix4(&self, cell: [i32; 2]) -> glam::Mat4 {
        self.map().cell_visual_matrix4(self.grid(), cell)
    }
    pub fn transform(&self, cell: [i32; 2]) -> glam::Affine2 {
        self.map().cell_visual_matrix(self.grid(), cell)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn typed_view_shares_script_and_releases_borrow_after_read() -> anyhow::Result<()> {
        use super::super::script::{ScriptedTileAsset2D, TileScript2D};
        struct Custom(u32);
        impl TileScript2D for Custom {}
        let mut world = World::new();
        let mut map = Tilemap2D::default();
        let asset = ScriptedTileAsset2D::load(Tile2D::default(), Custom(42))?;
        map.bind_tile_script(&asset);
        let (p, q) = ([-3, 1], [1, 2]);
        map.set_tiles(&[(p, Some(asset.tile())), (q, Some(asset.tile()))])?;
        let owner = world.spawn((map,));
        let view = TilemapView::new(&world, owner)?;
        assert!(view.get_tile_as::<Custom>([0, 0]).is_none());
        assert!(view.get_tile_as::<Tile2D>(p).is_none());
        {
            let a = view.get_tile_as::<Custom>(p).unwrap();
            let b = view.get_tile_as::<Custom>(q).unwrap();
            assert_eq!(a.0, 42);
            assert!(std::ptr::eq(&*a, &*b));
        }
        world
            .get::<&mut Tilemap2D>(owner)?
            .set_tile(p, Some(Tile2D::default()))?;
        assert!(view.get_tile_as::<Custom>(p).is_none());
        assert!(view.get_tile_as::<Tile2D>(p).is_some());
        Ok(())
    }
    #[test]
    fn view_reads_live_values_and_unpainted_cell_defaults() -> anyhow::Result<()> {
        let mut world = World::new();
        let owner = world.spawn((Grid2D::default(), Tilemap2D::default(), "Town".to_owned()));
        let view = TilemapView::try_from((&world, owner))?;
        let cell = [-2, 1];
        assert_eq!(
            view.component::<String>().as_deref().map(String::as_str),
            Some("Town")
        );
        assert_eq!(view.color(cell), [1.; 4]);
        assert_eq!(view.transform(cell), glam::Affine2::IDENTITY);
        assert!(view.sprite(cell).is_none());
        let tile = Tile2D::new_tile_asset()?;
        world
            .get::<&mut Tilemap2D>(owner)?
            .set_tile(cell, Some(tile))?;
        assert_eq!(view.tile_id(cell), Some(tile.identity()));
        assert!(view.flags(cell).lock_color);
        assert!(view.sprite(cell).is_none());
        let visible = Tile2D {
            sprite_binding: super::super::TileSpriteBinding2D::Atlas,
            ..tile
        }
        .with_new_asset_id()?;
        world
            .get::<&mut Tilemap2D>(owner)?
            .set_tile(cell, Some(visible))?;
        assert_eq!(view.sprite(cell).unwrap().uv, visible.uv);
        Ok(())
    }
}
