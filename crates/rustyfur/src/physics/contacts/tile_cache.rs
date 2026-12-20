use super::*;
use crate::tiles::{Tile2D, TileCellOptions2D, TileColliderType2D};
type Cell = [i32; 2];

/// The incremental tilemap collider can retain the previous Grid primitive
/// when repainting a sprite-less asset produces no collider dirty event.
/// Keep this per query. A full rebuild always uses the authored map.
#[derive(Default)]
pub(super) struct TileCache(HashMap<Entity, HashMap<Cell, (Tile2D, TileCellOptions2D, bool)>>);
impl TileCache {
    pub(super) fn snapshot(world: &World) -> Self {
        let mut cache = Self::default();
        for (e, _) in world.query::<&Tilemap2D>().iter() {
            cache.process(world, e);
        }
        cache
    }
    pub(super) fn process(&mut self, world: &World, owner: Entity) -> Option<Tilemap2D> {
        let mut held = self.0.remove(&owner).unwrap_or_default();
        let grid = *world.get::<&Grid2D>(owner).ok()?;
        let map = world.get::<&Tilemap2D>(owner).ok()?;
        if !map.collider {
            return None;
        }
        let mut projected = None;
        held.retain(|&cell, (old, options, stale)| {
            let kind = map.get_collider_type(cell);
            if kind == TileColliderType2D::Grid || map.get_sprite(grid, cell).is_some() {
                return false;
            }
            if !*stale
                && (map.get_tile(cell).is_none()
                    || map
                        .options
                        .get(&cell)
                        .is_some_and(|o| o.collider_override.is_some()))
            {
                return false;
            }
            *stale = true;
            let copy = projected.get_or_insert_with(|| (*map).clone());
            copy.cells.insert(cell, *old);
            copy.options.insert(cell, options.clone());
            true
        });
        for (&cell, options) in &map.options {
            if options.collider_override == Some(TileColliderType2D::Grid)
                && map.get_sprite(grid, cell).is_none()
            {
                if let Some(tile) = map.get_tile(cell) {
                    held.insert(cell, (tile, options.clone(), false));
                }
            }
        }
        if !held.is_empty() {
            self.0.insert(owner, held);
        }
        projected
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invisible_tile_refresh_and_explicit_edits_have_distinct_physics_lifetimes()
    -> anyhow::Result<()> {
        use TileColliderType2D::{Grid, None as Empty, Sprite};
        let grid = Grid2D::default();
        let p = [0, 0];
        for action in 0..7 {
            let mut world = World::new();
            let mut map = Tilemap2D {
                collider: true,
                ..Default::default()
            };
            let t = Tile2D::new_tile_asset()?;
            map.set_tile(p, Some(t))?;
            let e = world.spawn((Transform::default(), grid, map));
            let mut q = PhysicsQuery2D::new(&world);
            let hit = |q: &PhysicsQuery2D| {
                q.overlap_point(grid.center(p), PhysicsFilter2D::default())
                    .contains(&e)
            };
            assert!(!hit(&q));
            world.get::<&mut Tilemap2D>(e)?.set_collider_type(p, Grid)?;
            q.process_tilemap_changes(&world, e);
            assert!(hit(&q));
            {
                let mut map = world.get::<&mut Tilemap2D>(e)?;
                match action {
                    0 => {
                        map.set_collider_type(p, Empty)?;
                    }
                    1 => {
                        map.set_collider_type(p, Sprite)?;
                    }
                    2 => {
                        map.set_tile(p, None)?;
                    }
                    3 => map.refresh_tile(p),
                    4 => {
                        map.set_tile(
                            p,
                            Some(Tile2D {
                                collider_type: Empty,
                                ..Tile2D::new_tile_asset()?
                            }),
                        )?;
                    }
                    5 => map.clear_all_tiles(),
                    _ => {
                        map.set_tile(p, Some(t))?;
                    }
                }
            }
            q.process_tilemap_changes(&world, e);
            assert_eq!(hit(&q), matches!(action, 3 | 4 | 6), "action {action}");
            world.get::<&mut Tilemap2D>(e)?.set_tile(p, None)?;
            q.process_tilemap_changes(&world, e);
            assert_eq!(hit(&q), matches!(action, 3 | 4), "after clear {action}");
            q.sync_transforms(&world);
            assert!(!hit(&q));
        }
        Ok(())
    }
}
