use super::{Grid2D, Tilemap2D};
use crate::runtime_scenes::activity::{with_component, with_component_mut};
use crate::{
    assets::Assets,
    components::{SceneParent, Transform},
    prefab::PrefabAsset,
};
use anyhow::{Result, ensure};
use hecs::{Entity, World};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(super) fn valid_prefab(path: &str) -> bool {
    crate::assets::valid_asset_path(path)
        && Path::new(path)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("prefab"))
}
pub(super) fn rule_transform((degrees, mirror_x, mirror_y): (i32, bool, bool)) -> glam::Affine2 {
    let mirror = glam::Vec2::new(
        if mirror_x { -1. } else { 1. },
        if mirror_y { -1. } else { 1. },
    );
    glam::Affine2::from_scale_angle_translation(
        mirror,
        -(degrees as f32).to_radians(),
        glam::Vec2::ZERO,
    )
}

// RuleTile.StartUp uses LookRotation(forward, up) and the signed lossy scale.
fn rule_object_axes(orientation: glam::Mat2, matched: glam::Mat2) -> (glam::Quat, glam::Vec3) {
    let axes = orientation * matched;
    let up = axes.y_axis;
    let angle = if up.length() < 1e-5 {
        0.
    } else {
        (-up.x).atan2(up.y)
    };
    (
        glam::Quat::from_rotation_z(angle),
        glam::Vec3::new(
            if orientation.determinant() * matched.determinant() < 0. {
                -axes.x_axis.length()
            } else {
                axes.x_axis.length()
            },
            up.length(),
            1.,
        ),
    )
}
impl Tilemap2D {
    pub(super) fn rule_prefab_frame(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        parent: Transform,
        id: u16,
    ) -> Transform {
        let (_, pose) = self.matched_rule(grid, cell, id).unwrap_or_default();
        self.oriented_rule_frame(grid, cell, parent, rule_transform(pose))
    }

    fn oriented_rule_frame(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        parent: Transform,
        matched: glam::Affine2,
    ) -> Transform {
        let orientation = self.orientation_matrix.unwrap_or(glam::Affine2::IDENTITY);
        let (rotation, scale) = rule_object_axes(orientation.matrix2, matched.matrix2);
        Transform {
            position: parent.matrix().transform_point3(
                self.visual_center(grid, cell)
                    + orientation.transform_point2(matched.translation).extend(0.),
            ),
            rotation: parent.rotation * rotation,
            scale: parent.scale * scale,
        }
    }

    pub fn start_rule_tile(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        id: u16,
        object: Option<super::script::TileInstance2D<'_>>,
    ) -> bool {
        if let Some(object) = object {
            let (_, pose) = self.matched_rule(grid, cell, id).unwrap_or_default();
            self.place_rule_object(grid, cell, rule_transform(pose), object);
        }
        true
    }

    /// Run a scripted RuleMatches implementation over this rule asset's entries in order.
    pub fn start_rule_tile_with_matcher(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        id: u16,
        object: Option<super::script::TileInstance2D<'_>>,
        mut matches: impl FnMut(&super::TileRule2D, &mut glam::Affine2) -> bool,
    ) -> bool {
        if let Some(object) = object {
            let mut candidate = glam::Affine2::IDENTITY;
            let found = self
                .rules
                .get(&id)
                .is_some_and(|rules| rules.iter().any(|rule| matches(rule, &mut candidate)));
            let matched = if found {
                candidate
            } else {
                glam::Affine2::IDENTITY
            };
            self.place_rule_object(grid, cell, matched, object);
        }
        true
    }

    fn place_rule_object(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        matched: glam::Affine2,
        object: super::script::TileInstance2D<'_>,
    ) {
        use crate::runtime_scenes::activity::{with_component, with_component_mut};
        let world = object.world;
        let parent = with_component(world, object.entity, |p: &SceneParent| p.0);
        let parent_pose = parent
            .and_then(|e| with_component(world, e, |t: &Transform| *t))
            .unwrap_or_default();
        let next = self.oriented_rule_frame(grid, cell, parent_pose, matched);
        let Some(old) = object.with_component(|t: &Transform| *t) else {
            return;
        };
        if old == next {
            return;
        }
        if old.scale.x != 0. && old.scale.y != 0. {
            let delta = next.matrix() * old.matrix().inverse();
            for entity in
                crate::hierarchy::descendants_with::<Transform>(world, object.entity, true)
            {
                if entity != object.entity {
                    with_component_mut(world, entity, |t: &mut Transform| {
                        t.position = delta.transform_point3(t.position);
                        t.rotation = next.rotation * old.rotation.inverse() * t.rotation;
                        t.scale *= next.scale / old.scale;
                    });
                }
            }
        }
        object.with_component_mut(|t: &mut Transform| *t = next);
    }

    pub fn object_to_instantiate(&self, cell: [i32; 2]) -> Option<&str> {
        self.object_to_instantiate_on_grid(self.tile_scripts.rule_grid.unwrap_or_default(),cell)
    }

    pub fn object_to_instantiate_on_grid(&self, grid: Grid2D, cell: [i32; 2]) -> Option<&str> {
        let path = self.scripted_prefab(cell).unwrap_or_else(|| {
            let tile = self.get_tile(cell)?;
            let output = self.rule_output_asset(grid,cell,tile);
            self.tile_prefabs
                .get(&output.identity())
                .map(String::as_str)
        })?;
        Some(self.overrides.object(path))
    }
}
struct Instance {
    generation: Option<u64>,
    tile: super::identity::TileIdentity2D,
    keep: bool,
    path: String,
    frame: Transform,
    entities: Vec<Entity>,
}
struct TilePrefabOrigin(String);
#[derive(Default)]
pub struct TilePrefabInstances2D {
    retained: Vec<(Entity, Instance)>,
    instances: BTreeMap<(Entity, [i32; 2]), Instance>,
}
impl TilePrefabInstances2D {
    pub fn instantiated_object(
        &self,
        world: &World,
        map: Entity,
        cell: [i32; 2],
    ) -> Option<Entity> {
        let e = *self.instances.get(&(map, cell))?.entities.first()?;
        world.contains(e).then_some(e)
    }
    pub fn clear(&mut self, world: &mut World) {
        for (_, instance) in self.retained.drain(..) {
            instance.remove(world);
        }
        for (_, instance) in std::mem::take(&mut self.instances) {
            instance.remove(world);
        }
    }
    pub fn sync(
        &mut self,
        world: &mut World,
        root: &Path,
        assets: &mut Assets,
    ) -> BTreeSet<String> {
        self.sync_mode(world, root, assets, true)
    }
    pub fn sync_mode(
        &mut self,
        world: &mut World,
        root: &Path,
        assets: &mut Assets,
        playing: bool,
    ) -> BTreeSet<String> {
        self.sync_scope(world, root, assets, playing, None, &mut BTreeMap::new())
    }

    /// Edit a map in its world, with prefab callbacks completed before the edit returns.
    pub fn edit_map<'w>(
        &'w mut self,
        world: &'w mut World,
        owner: Entity,
        root: &'w Path,
        assets: &'w mut Assets,
        playing: bool,
    ) -> Result<LiveTilemap2D<'w>> {
        ensure!(
            with_component(world, owner, |_: &Tilemap2D| ()).is_some()
                && with_component(world, owner, |_: &Grid2D| ()).is_some()
                && world.entity(owner)?.has::<Transform>(),
            "Expected a tilemap with a grid and transform"
        );
        Ok(LiveTilemap2D {
            instances: self,
            world,
            owner,
            root,
            assets,
            playing,
        })
    }

    /// Bind signed layer indices to live tilemaps for synchronous block writes.
    pub fn edit_layers<'w>(
        &'w mut self,
        world: &'w mut World,
        owners: &'w BTreeMap<i32, Entity>,
        root: &'w Path,
        assets: &'w mut Assets,
        playing: bool,
    ) -> Result<LiveTilemapLayers2D<'w>> {
        let mut seen = BTreeSet::new();
        for &owner in owners.values() {
            ensure!(
                seen.insert(owner),
                "A tilemap cannot represent two layers in one edit"
            );
            ensure!(
                with_component(world, owner, |_: &Grid2D| ()).is_some()
                    && with_component(world, owner, |_: &Tilemap2D| ()).is_some()
                    && world.entity(owner)?.has::<Transform>(),
                "Expected a tilemap with a grid and transform"
            );
        }
        Ok(LiveTilemapLayers2D {
            instances: self,
            world,
            owners,
            root,
            assets,
            playing,
            cache: BTreeMap::new(),
            errors: BTreeSet::new(),
        })
    }

    fn sync_scope(
        &mut self,
        world: &mut World,
        root: &Path,
        assets: &mut Assets,
        playing: bool,
        scope: Option<(Entity, [i32; 2])>,
        cache: &mut BTreeMap<String, PrefabAsset>,
    ) -> BTreeSet<String> {
        if scope.is_none() {
            self.retained.retain(|(owner, instance)| {
                if playing && world.contains(*owner) && world.contains(instance.entities[0]) {
                    true
                } else {
                    instance.remove(world);
                    false
                }
            });
        }
        let mut wanted = BTreeMap::new();
        let mut edit_only_callbacks = Vec::new();
        let mut collect = |map, tiles: &Tilemap2D, grid: &Grid2D, transform: &Transform| {
            if tiles.tile_prefabs.is_empty() && !tiles.has_tile_scripts() {
                return;
            }
            use std::ops::Bound::{Included, Unbounded};
            let bound = scope.map_or(Unbounded, |(_, cell)| Included(cell));
            for (&cell, _) in tiles.cells.range((bound, bound)) {
                let Some(path) = tiles.object_to_instantiate_on_grid(*grid,cell) else {
                    continue;
                };
                let options = tiles.cell_options(cell);
                if options.flags.instantiate_runtime_only && !playing {
                    if tiles.awaits_prefab(cell) {
                        edit_only_callbacks.push((map, cell));
                    }
                    continue;
                }
                let tile = tiles.tile_entity_id(cell).expect("occupied tile");
                let scripted = tiles.script_transform(cell).is_some();
                let rule = tiles.get_tile(cell).and_then(|tile| tile.rule).filter(|_| !scripted);
                let frame = if let Some(id) = rule {
                    tiles.rule_prefab_frame(*grid, cell, *transform, id)
                } else if scripted {
                    Transform {
                        position: transform
                            .matrix()
                            .transform_point3(tiles.visual_center(*grid, cell)),
                        ..*transform
                    }
                } else {
                    Transform {
                        position: transform.matrix().transform_point3(
                            tiles.visual_center(*grid, cell) + options.offset.extend(0.),
                        ),
                        rotation: transform.rotation * glam::Quat::from_rotation_z(options.radians),
                        scale: transform.scale * options.scale.extend(1.),
                    }
                };
                wanted.insert(
                    (map, cell),
                    (
                        path.to_owned(),
                        frame,
                        tile,
                        options.flags.keep_game_object_runtime_only,
                        scripted,
                        rule.is_some(),
                        tiles.prefab_generation(cell),
                    ),
                );
            }
        };
        let collect_owner =
            |owner: Entity, collect: &mut dyn FnMut(Entity, &Tilemap2D, &Grid2D, &Transform)| {
                if let Ok(transform) = world.get::<&Transform>(owner) {
                    with_component(world, owner, |grid: &Grid2D| {
                        with_component(world, owner, |tiles: &Tilemap2D| {
                            collect(owner, tiles, grid, &transform)
                        })
                    });
                }
            };
        if let Some((owner, _)) = scope {
            collect_owner(owner, &mut collect);
        } else {
            for (owner, (map, grid, t)) in world.query::<(&Tilemap2D, &Grid2D, &Transform)>().iter()
            {
                collect(owner, map, grid, t);
            }
            for (owner, _) in world.query::<&crate::motion::InactiveSceneObject>().iter() {
                collect_owner(owner, &mut collect);
            }
        }
        let removed: Vec<_> = match scope {
            Some(key) => (self.instances.contains_key(&key) && !wanted.contains_key(&key))
                .then_some(key)
                .into_iter()
                .collect(),
            None => self
                .instances
                .keys()
                .filter(|key| !wanted.contains_key(key))
                .copied()
                .collect(),
        };
        for key in removed {
            let instance = self.instances.remove(&key).expect("listed tile");
            self.release(world, key.0, instance, playing);
        }
        for (owner, cell) in edit_only_callbacks {
            with_component(world, owner, |map: &Tilemap2D| {
                map.start_up_tile(cell, None)
            });
            with_component_mut(world, owner, |map: &mut Tilemap2D| {
                map.finish_prefab_animation(cell)
            });
        }
        let mut errors = BTreeSet::new();
        for (key, (path, frame, tile, keep, scripted, rule, generation)) in wanted {
            if !world.contains(key.0) {
                continue;
            }
            if let Some(old) = self.instances.get_mut(&key) {
                if old.path == path
                    && old.generation == generation
                    && (scripted || old.tile == tile)
                    && world.contains(old.entities[0])
                {
                    old.keep = keep;
                    old.move_to(world, frame);
                    continue;
                }
            }
            let result = (|| -> Result<Instance> {
                ensure!(valid_prefab(&path), "Invalid tile prefab path");
                let mut ancestor = Some(key.0);
                let mut seen = BTreeSet::new();
                while let Some(e) = ancestor {
                    ensure!(
                        seen.insert(e)
                            && !with_component(world, e, |tag: &TilePrefabOrigin| tag.0 == path)
                                .unwrap_or(false),
                        "Recursive tile prefab"
                    );
                    ancestor = world.get::<&SceneParent>(e).ok().map(|p| p.0);
                }
                if !cache.contains_key(&path) {
                    let base = root.canonicalize()?;
                    let file = base.join(&path).canonicalize()?;
                    ensure!(file.starts_with(&base), "Tile prefab outside asset root");
                    cache.insert(path.clone(), PrefabAsset::load(file)?);
                }
                let prefab = &cache[&path];
                let authored = prefab.source_scene().objects[0].transform;
                let spawn = Transform {
                    position: if scripted || rule {
                        frame.position
                    } else {
                        frame.position + glam::Vec3::Z * authored.position.z
                    },
                    rotation: if scripted || rule {
                        frame.rotation
                    } else {
                        frame.rotation * authored.rotation
                    },
                    scale: if rule { frame.scale } else { frame.scale * authored.scale },
                };
                let (entities, failures) = prefab
                    .instantiate_with_transform(spawn)
                    .spawn_with_textures(world, root, assets);
                if !failures.is_empty() {
                    for e in entities {
                        let _ = world.despawn(e);
                    }
                    anyhow::bail!("{}", failures.into_iter().collect::<Vec<_>>().join(", "));
                }
                world.insert(
                    entities[0],
                    (SceneParent(key.0), TilePrefabOrigin(path.clone())),
                )?;
                if let Ok(id) = world
                    .get::<&crate::runtime_scenes::SceneId>(key.0)
                    .map(|id| *id)
                {
                    for &e in &entities {
                        world.insert_one(e, id)?;
                    }
                }
                if world
                    .entity(key.0)?
                    .has::<crate::motion::InactiveSceneObject>()
                {
                    for &entity in &entities {
                        if !world
                            .entity(entity)?
                            .has::<crate::motion::InactiveSceneObject>()
                        {
                            crate::runtime_scenes::activity::suspend(world, entity)?;
                        }
                    }
                }
                Ok(Instance {
                    generation,
                    tile,
                    keep,
                    path: path.clone(),
                    frame,
                    entities,
                })
            })();
            match result {
                Ok(instance) => {
                    let spawned = instance.entities[0];
                    if let Some(old) = self.instances.insert(key, instance) {
                        self.release(world, key.0, old, playing);
                    }
                    with_component(world, key.0, |map: &Tilemap2D| {
                        map.start_up_tile(
                            key.1,
                            Some(super::script::TileInstance2D {
                                world,
                                entity: spawned,
                            }),
                        );
                    });
                    with_component_mut(world, key.0, |map: &mut Tilemap2D| {
                        map.finish_prefab_animation(key.1)
                    });
                }
                Err(error) => {
                    errors.insert(format!("{path}: {error:#}"));
                }
            }
        }
        errors
    }
    fn release(&mut self, world: &mut World, owner: Entity, instance: Instance, playing: bool) {
        if playing && instance.keep && world.contains(owner) {
            self.retained.push((owner, instance));
        } else {
            instance.remove(world);
        }
    }
}
pub struct LiveTilemapLayers2D<'w> {
    instances: &'w mut TilePrefabInstances2D,
    world: &'w mut World,
    owners: &'w BTreeMap<i32, Entity>,
    root: &'w Path,
    assets: &'w mut Assets,
    playing: bool,
    cache: BTreeMap<String, PrefabAsset>,
    errors: BTreeSet<String>,
}
impl LiveTilemapLayers2D<'_> {
    pub fn set_tile_property_arrays(
        &mut self,
        positions: &[[i32; 3]],
        tiles: &[Option<super::Tile2D>],
        colors: &[[f32; 4]],
        matrices: &[glam::Mat4],
        ignore_locks: bool,
    ) -> Result<bool> {
        self.write(|maps| {
            super::region::apply_layer_properties(
                maps,
                positions,
                tiles,
                colors,
                matrices,
                ignore_locks,
            )
        })
    }
    pub fn set_tile_positions(
        &mut self,
        positions: &[[i32; 3]],
        tiles: &[Option<super::Tile2D>],
    ) -> Result<bool> {
        self.write(|maps| {
            super::region::apply_layer_edits(
                maps,
                positions.iter().copied().zip(tiles.iter().copied()),
            )
        })
    }
    pub fn set_tile_arrays(
        &mut self,
        positions: &[[i32; 3]],
        tiles: &[Option<super::Tile2D>],
    ) -> Result<bool> {
        ensure!(
            positions.len() == tiles.len(),
            "Tile and position counts differ"
        );
        self.set_tile_positions(positions, tiles)
    }
    pub fn set_tiles_block(
        &mut self,
        origin: [i32; 3],
        size: [usize; 3],
        tiles: &[Option<super::Tile2D>],
    ) -> Result<bool> {
        self.write(|maps| super::region::apply_layer_block(maps, origin, size, tiles, false))
    }
    pub fn set_tile_array_block(
        &mut self,
        origin: [i32; 3],
        size: [usize; 3],
        tiles: &[Option<super::Tile2D>],
    ) -> Result<bool> {
        self.write(|maps| super::region::apply_layer_block(maps, origin, size, tiles, true))
    }
    fn write(&mut self, edit: impl FnOnce(&mut Self) -> Result<bool>) -> Result<bool> {
        self.cache.clear();
        self.errors.clear();
        let changed = edit(self)?;
        ensure!(
            self.errors.is_empty(),
            "{}",
            self.errors.iter().cloned().collect::<Vec<_>>().join(", ")
        );
        Ok(changed)
    }
}
impl super::region::LayerBlockAccess for LiveTilemapLayers2D<'_> {
    const LIVE: bool = true;
    fn inspect<R>(&self, z: i32, read: impl FnOnce(Option<&Tilemap2D>) -> Result<R>) -> Result<R> {
        let owner = self
            .owners
            .get(&z)
            .ok_or_else(|| anyhow::anyhow!("Missing live tilemap for layer {z}"))?;
        with_component(self.world, *owner, |m| read(Some(m)))
            .ok_or_else(|| anyhow::anyhow!("Missing tilemap"))?
    }
    fn edit<R>(&mut self, z: i32, write: impl FnOnce(&mut Tilemap2D) -> R) -> Result<R> {
        with_component_mut(self.world, self.owners[&z], write)
            .ok_or_else(|| anyhow::anyhow!("Missing tilemap"))
    }
    fn sync(&mut self, z: i32, cell: [i32; 2]) {
        self.errors.extend(self.instances.sync_scope(
            self.world,
            self.root,
            self.assets,
            self.playing,
            Some((self.owners[&z], cell)),
            &mut self.cache,
        ));
    }
}
pub struct LiveTilemap2D<'w> {
    instances: &'w mut TilePrefabInstances2D,
    world: &'w mut World,
    owner: Entity,
    root: &'w Path,
    assets: &'w mut Assets,
    playing: bool,
}
impl LiveTilemap2D<'_> {
    pub fn set_tile(&mut self, cell: [i32; 2], tile: Option<super::Tile2D>) -> Result<bool> {
        self.set_tiles(&[(cell, tile)])
    }
    pub fn set_tiles(&mut self, edits: &[([i32; 2], Option<super::Tile2D>)]) -> Result<bool> {
        let (changed, affected) =
            with_component_mut(self.world, self.owner, |map: &mut Tilemap2D| {
                map.stage_tiles(edits)
            })
            .ok_or_else(|| anyhow::anyhow!("Missing tilemap"))??;
        self.finish_tiles(changed, affected, edits)
    }
    pub fn set_tiles_block(
        &mut self,
        origin: [i32; 2],
        size: [usize; 2],
        tiles: &[Option<super::Tile2D>],
    ) -> Result<bool> {
        self.set_tiles(&Tilemap2D::block_edits(origin, size, tiles)?)
    }
    pub fn set_tile_array_block(
        &mut self,
        origin: [i32; 2],
        size: [usize; 2],
        tiles: &[Option<super::Tile2D>],
    ) -> Result<bool> {
        ensure!(
            size[0].checked_mul(size[1]) == Some(tiles.len()),
            "Tile count must match rectangle"
        );
        self.set_tiles_block(origin, size, tiles)
    }
    fn finish_tiles(
        &mut self,
        changed: bool,
        affected: Vec<[i32; 2]>,
        edits: &[([i32; 2], Option<super::Tile2D>)],
    ) -> Result<bool> {
        let refreshed: BTreeSet<_> = affected.iter().copied().collect();
        let other: BTreeSet<_> = edits
            .iter()
            .map(|&(cell, _)| cell)
            .filter(|p| !refreshed.contains(p))
            .collect();
        if affected.len() > 4 {
            let starts = with_component_mut(self.world, self.owner, |map: &mut Tilemap2D| {
                map.prepare_batch_refresh(&affected)
            })
            .ok_or_else(|| anyhow::anyhow!("Missing tilemap"))?;
            let mut starts = starts.into_iter().peekable();
            let mut cache = BTreeMap::new();
            let mut errors = BTreeSet::new();
            for cell in affected.into_iter().chain(other) {
                if starts.next_if_eq(&cell).is_some() {
                    with_component(self.world, self.owner, |map: &Tilemap2D| {
                        map.start_up_tile(cell, None)
                    });
                }
                errors.extend(self.instances.sync_scope(
                    self.world,
                    self.root,
                    self.assets,
                    self.playing,
                    Some((self.owner, cell)),
                    &mut cache,
                ));
            }
            ensure!(
                errors.is_empty(),
                "{}",
                errors.into_iter().collect::<Vec<_>>().join(", ")
            );
        } else {
            self.apply_refreshes(&affected, other)?;
        }
        Ok(changed)
    }
    pub fn insert_cells(&mut self, at: [i32; 2], count: [i32; 2]) -> Result<()> {
        self.shift_cells(at, count, false)
    }
    pub fn delete_cells(&mut self, at: [i32; 2], count: [i32; 2]) -> Result<()> {
        self.shift_cells(at, count, true)
    }
    fn shift_cells(&mut self, at: [i32; 2], count: [i32; 2], delete: bool) -> Result<()> {
        let mut keys: BTreeSet<_> = self
            .instances
            .instances
            .keys()
            .filter(|(owner, _)| *owner == self.owner)
            .map(|(_, cell)| (cell[1], cell[0]))
            .collect();
        with_component_mut(
            self.world,
            self.owner,
            |map: &mut Tilemap2D| -> Result<()> {
                map.shift_cells(at, count.map(i64::from), delete)?;
                keys.extend(
                    map.cells
                        .keys()
                        .filter(|&&p| map.object_to_instantiate(p).is_some())
                        .map(|&[x, y]| (y, x)),
                );
                Ok(())
            },
        )
        .ok_or_else(|| anyhow::anyhow!("Missing tilemap"))??;
        self.apply_refreshes(&[], keys.into_iter().map(|(y, x)| [x, y]))
    }
    pub fn flood_fill(&mut self, seed: [i32; 2], tile: Option<super::Tile2D>) -> Result<bool> {
        let (changed, affected, cells) =
            with_component_mut(self.world, self.owner, |map: &mut Tilemap2D| -> Result<_> {
                let (bounds, edits) = map.flood_edits(seed, tile)?;
                let resized = bounds != map.map_bounds();
                let (changed, affected) = map.stage_tiles(&edits)?;
                map.authored_bounds = Some(bounds);
                Ok((changed || resized, affected, edits))
            })
            .ok_or_else(|| anyhow::anyhow!("Missing tilemap"))??;
        self.finish_tiles(changed, affected, &cells)
    }
    pub fn refresh_tile(&mut self, cell: [i32; 2]) -> Result<()> {
        self.refresh_tiles(&[cell])
    }
    pub fn refresh_tiles(&mut self, cells: &[[i32; 2]]) -> Result<()> {
        self.apply_refreshes(cells, std::iter::empty())
    }
    pub fn refresh_all_tiles(&mut self) -> Result<()> {
        let cells = with_component(self.world, self.owner, Tilemap2D::refresh_all_positions)
            .ok_or_else(|| anyhow::anyhow!("Missing tilemap"))?;
        self.refresh_tiles(&cells)
    }
    pub fn instantiated_object(&self, cell: [i32; 2]) -> Option<Entity> {
        self.instances
            .instantiated_object(self.world, self.owner, cell)
    }
    fn apply_refreshes(
        &mut self,
        cells: &[[i32; 2]],
        other: impl IntoIterator<Item = [i32; 2]>,
    ) -> Result<()> {
        let mut cache = BTreeMap::new();
        let mut errors = BTreeSet::new();
        for (cell, refresh) in cells
            .iter()
            .copied()
            .map(|cell| (cell, true))
            .chain(other.into_iter().map(|cell| (cell, false)))
        {
            if refresh {
                with_component_mut(self.world, self.owner, |map: &mut Tilemap2D| {
                    map.refresh_tile(cell)
                })
                .ok_or_else(|| anyhow::anyhow!("Missing tilemap"))?;
            }
            errors.extend(self.instances.sync_scope(
                self.world,
                self.root,
                self.assets,
                self.playing,
                Some((self.owner, cell)),
                &mut cache,
            ));
        }
        ensure!(
            errors.is_empty(),
            "{}",
            errors.into_iter().collect::<Vec<_>>().join(", ")
        );
        Ok(())
    }
}
impl Instance {
    fn remove(&self, world: &mut World) {
        for &e in self.entities.iter().rev() {
            let _ = world.despawn(e);
        }
    }
    fn move_to(&mut self, world: &mut World, frame: Transform) {
        if self.frame == frame {
            return;
        }
        let previous = self.frame;
        if previous.scale.abs().min_element() > 1e-6 {
            let delta = frame.matrix() * previous.matrix().inverse();
            for &e in &self.entities {
                if let Ok(mut t) = world.get::<&mut Transform>(e) {
                    t.position = delta.transform_point3(t.position);
                    t.rotation = frame.rotation * previous.rotation.inverse() * t.rotation;
                    t.scale *= frame.scale / previous.scale;
                }
            }
        }
        self.frame = frame;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn refresh_all_matches_unity_order_across_chunks() -> Result<()> {
        use super::super::script::{ScriptedTileAsset2D, TileScript2D, TileVisualData2D};
        use std::sync::{Arc, Mutex};
        struct Probe(Arc<Mutex<Vec<[i32; 2]>>>);
        impl TileScript2D for Probe {
            fn get_tile_data(&self, _: &Tilemap2D, cell: [i32; 2], _: &mut TileVisualData2D) {
                self.0.lock().unwrap().push(cell);
            }
        }
        let calls = Arc::new(Mutex::new(Vec::new()));
        let tile = ScriptedTileAsset2D::load(Default::default(), Probe(calls.clone()))?;
        let mut map = Tilemap2D::default();
        map.bind_tile_script(&tile);
        let mut edits = Vec::new();
        for y in -2..=2 {
            for x in -2..=2 {
                for dx in 0..2 {
                    edits.push(([x * 32 + dx, y * 32 + (x + 10) % 3], Some(tile.tile())));
                }
            }
        }
        edits.reverse();
        map.set_tiles(&edits)?;
        calls.lock().unwrap().clear();
        let mut world = World::new();
        let owner = world.spawn((map, Grid2D::default(), Transform::default()));
        TilePrefabInstances2D::default()
            .edit_map(
                &mut world,
                owner,
                Path::new("."),
                &mut Assets::default(),
                true,
            )?
            .refresh_all_tiles()?;
        let actual: Vec<_> = calls
            .lock()
            .unwrap()
            .iter()
            .map(|[x, y]| format!("{x},{y}"))
            .collect();
        assert_eq!(
            actual,
            include_str!("testdata/unity_tile_refresh_all.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[test]
    fn tile_startup_matches_play_and_edit_mode_callback_order_and_instances() -> Result<()> {
        use crate::tiles::{
            TileSpriteBinding2D,
            script::{ScriptedTileAsset2D, TileInstance2D, TileScript2D, TileVisualData2D},
        };
        use std::sync::{
            Arc, Mutex,
            atomic::{AtomicBool, Ordering},
        };
        #[derive(Default)]
        struct Trace {
            events: Vec<String>,
            ids: Vec<Entity>,
        }
        impl Trace {
            fn id(&mut self, e: Option<Entity>) -> String {
                let Some(e) = e else { return "none".into() };
                if !self.ids.contains(&e) {
                    self.ids.push(e);
                }
                (self.ids.iter().position(|&id| id == e).unwrap() + 1).to_string()
            }
        }
        struct Plant {
            label: &'static str,
            sprite: bool,
            runtime_only: bool,
            prefab: Arc<AtomicBool>,
            trace: Arc<Mutex<Trace>>,
        }
        impl TileScript2D for Plant {
            fn get_tile_data(&self, _: &Tilemap2D, _: [i32; 2], d: &mut TileVisualData2D) {
                self.trace
                    .lock()
                    .unwrap()
                    .events
                    .push(format!("data {}", self.label));
                d.prefab = self
                    .prefab
                    .load(Ordering::Relaxed)
                    .then(|| "Plant.prefab".into());
                d.flags.instantiate_runtime_only = self.runtime_only;
                d.sprite_binding = if self.sprite {
                    TileSpriteBinding2D::Atlas
                } else {
                    TileSpriteBinding2D::None
                };
            }
            fn start_up(
                &self,
                _: &Tilemap2D,
                _: [i32; 2],
                object: Option<TileInstance2D<'_>>,
            ) -> bool {
                let mut trace = self.trace.lock().unwrap();
                let id = trace.id(object.map(|o| {
                    o.world.get::<&mut Transform>(o.entity).unwrap().position =
                        glam::Vec3::new(7., 8., 9.);
                    o.with_component_mut(|sprite: &mut crate::components::Sprite| {
                        sprite.tint[1] = 0.25
                    })
                    .unwrap();
                    o.entity
                }));
                trace.events.push(format!("startup {} {id}", self.label));
                self.label != "B"
            }
            fn get_tile_animation_data(
                &self,
                _: &Tilemap2D,
                _: [i32; 2],
            ) -> Option<crate::tiles::TileAnimation2D> {
                self.trace
                    .lock()
                    .unwrap()
                    .events
                    .push(format!("animation {}", self.label));
                None
            }
        }
        let dir = tempfile::tempdir()?;
        let scene: crate::scene::Scene = ron::from_str(
            r#"(objects:[(name:"Plant",transform:(position:(0,0,0),rotation:(0,0,0,1),scale:(1,1,1)),sprite:(size:(1,1),uv:(0,0,1,1),tint:(1,1,1,1),flip_x:false),collider:None)])"#,
        )?;
        PrefabAsset::capture(&scene, 0)?.save_new(dir.path().join("Plant.prefab"))?;
        let trace = Arc::new(Mutex::new(Trace::default()));
        for scenario in ["visible", "invisible", "editor", "list", "inactive"] {
            trace.lock().unwrap().ids.clear();
            trace.lock().unwrap().events.push(scenario.into());
            let prefab = Arc::new(AtomicBool::new(true));
            let asset = |label| {
                ScriptedTileAsset2D::load(
                    Default::default(),
                    Plant {
                        label,
                        sprite: matches!(scenario, "visible" | "editor" | "inactive"),
                        runtime_only: scenario == "editor",
                        prefab: prefab.clone(),
                        trace: trace.clone(),
                    },
                )
            };
            let a = asset(if scenario == "list" { "0" } else { "A" })?;
            let b = asset(if scenario == "list" { "1" } else { "B" })?;
            let mut map = Tilemap2D::default();
            map.bind_tile_script(&a);
            map.bind_tile_script(&b);
            let mut world = World::new();
            let owner = world.spawn((map, Grid2D::default(), Transform::default()));
            if scenario == "inactive" {
                crate::runtime_scenes::activity::suspend(&mut world, owner)?;
            }
            let mut instances = TilePrefabInstances2D::default();
            let mut assets = Assets::default();
            let cell = [0, 0];
            if scenario == "list" {
                let mut live =
                    instances.edit_map(&mut world, owner, dir.path(), &mut assets, true)?;
                live.set_tiles(&[([1, 0], Some(b.tile())), (cell, Some(a.tile()))])?;
                trace.lock().unwrap().events.push("refresh".into());
                live.refresh_tiles(&[[1, 0], [1, 0], cell])?;
                trace.lock().unwrap().events.push("single".into());
                live.refresh_tile(cell)?;
                let mut log = trace.lock().unwrap();
                let first = log.id(live.instantiated_object(cell));
                let second = log.id(live.instantiated_object([1, 0]));
                log.events.push(format!("objects {first} {second}"));
                continue;
            }
            for operation in [
                "paint",
                "refresh",
                "same",
                "replace",
                "drop prefab",
                "refresh empty",
                "restore prefab",
                "erase",
            ] {
                trace.lock().unwrap().events.push(operation.into());
                let mut live = instances.edit_map(
                    &mut world,
                    owner,
                    dir.path(),
                    &mut assets,
                    scenario != "editor",
                )?;
                match operation {
                    "paint" | "same" => {
                        live.set_tile(cell, Some(a.tile()))?;
                    }
                    "replace" => {
                        live.set_tile(cell, Some(b.tile()))?;
                    }
                    "erase" => {
                        live.set_tile(cell, None)?;
                    }
                    kind => {
                        if kind == "drop prefab" {
                            prefab.store(false, Ordering::Relaxed);
                        }
                        if kind == "restore prefab" {
                            prefab.store(true, Ordering::Relaxed);
                        }
                        live.refresh_tile(cell)?;
                    }
                }
                let mut trace = trace.lock().unwrap();
                let object = live.instantiated_object(cell);
                drop(live);
                if let Some(entity) = object {
                    assert_eq!(
                        with_component(&world, entity, |s: &crate::components::Sprite| s.tint[1]),
                        Some(0.25)
                    );
                    assert_eq!(
                        world
                            .entity(entity)?
                            .has::<crate::motion::InactiveSceneObject>(),
                        scenario == "inactive"
                    );
                    assert_eq!(
                        world.get::<&Transform>(entity)?.position,
                        glam::Vec3::new(7., 8., 9.)
                    );
                }
                let id = trace.id(object);
                trace.events.push(format!("instance {id}"));
            }
        }
        let expected = include_str!("testdata/unity_tile_startup.txt")
            .lines()
            .collect::<Vec<_>>();
        assert_eq!(trace.lock().unwrap().events, expected);
        Ok(())
    }

    #[test]
    fn scripted_tile_starts_with_its_live_prefab_or_without_an_object() -> Result<()> {
        use crate::tiles::script::{
            ScriptedTileAsset2D, TileInstance2D, TileScript2D, TileVisualData2D,
        };
        use std::sync::{Arc, Mutex};
        struct Plant(Arc<Mutex<Vec<([i32; 2], Option<Entity>)>>>);
        impl TileScript2D for Plant {
            fn get_tile_data(&self, _: &Tilemap2D, p: [i32; 2], data: &mut TileVisualData2D) {
                data.transform.w_axis = glam::Vec4::new(2., 0., 3., 1.);
                data.transform.y_axis.x = 0.5;
                data.prefab = (p[0] == 1).then(|| "Plant.prefab".to_owned());
            }
            fn start_up(
                &self,
                _: &Tilemap2D,
                p: [i32; 2],
                object: Option<TileInstance2D<'_>>,
            ) -> bool {
                let entity = object.map(|o| {
                    o.world.get::<&mut Transform>(o.entity).unwrap().rotation =
                        glam::Quat::from_rotation_z(1.);
                    o.entity
                });
                self.0.lock().unwrap().push((p, entity));
                true
            }
        }
        let dir = tempfile::tempdir()?;
        let scene: crate::scene::Scene = ron::from_str(
            r#"(objects:[(name:"Plant",transform:(position:(3,4,5),rotation:(0,0,0.38268343,0.9238795),scale:(2,3,4)),sprite:(size:(1,1),uv:(0,0,1,1),tint:(1,1,1,1),flip_x:false),collider:None)])"#,
        )?;
        PrefabAsset::capture(&scene, 0)?.save_new(dir.path().join("Plant.prefab"))?;
        let calls = Arc::new(Mutex::new(Vec::new()));
        let asset = ScriptedTileAsset2D::load(Default::default(), Plant(calls.clone()))?;
        let mut map = Tilemap2D::default();
        map.bind_tile_script(&asset);
        map.set_tiles(&[([0, 0], Some(asset.tile())), ([1, 0], Some(asset.tile()))])?;
        assert_eq!(*calls.lock().unwrap(), [([0, 0], None)]);
        let mut world = World::new();
        let owner = world.spawn((map, Grid2D::default(), Transform::default()));
        let mut instances = TilePrefabInstances2D::default();
        let mut assets = Assets::default();
        for _ in 0..2 {
            assert!(
                instances
                    .sync(&mut world, dir.path(), &mut assets)
                    .is_empty()
            );
            world.get::<&mut Tilemap2D>(owner)?.refresh_all_tiles();
        }
        let plant = instances
            .instantiated_object(&world, owner, [1, 0])
            .unwrap();
        assert_eq!(
            *calls.lock().unwrap(),
            [([0, 0], None), ([1, 0], Some(plant))]
        );
        assert_eq!(
            world.get::<&Transform>(plant)?.position,
            glam::Vec3::new(1.5, 0.5, 0.)
        );
        assert_eq!(
            world.get::<&Transform>(plant)?.scale.truncate(),
            glam::Vec2::new(2., 3.)
        );
        assert_eq!(
            world.get::<&Transform>(plant)?.rotation,
            glam::Quat::from_rotation_z(1.)
        );
        Ok(())
    }

    #[test]
    fn shifted_prefabs_reinstantiate_only_moved_cells_before_return() -> Result<()> {
        use super::super::{Tile2D, TileSpriteBinding2D};
        let root = tempfile::tempdir()?;
        let scene: crate::scene::Scene = ron::from_str(
            r#"(objects:[(name:"Plant",transform:(position:(0,0,0),rotation:(0,0,0,1),scale:(1,1,1)),sprite:(size:(1,1),uv:(0,0,1,1),tint:(1,1,1,1),flip_x:false),collider:None)])"#,
        )?;
        PrefabAsset::capture(&scene, 0)?.save_new(root.path().join("Plant.prefab"))?;
        for line in include_str!("testdata/unity_tile_shift_prefab.txt").lines() {
            let mut fields = line.split_whitespace();
            let tile = Tile2D {
                sprite_binding: if fields.next() == Some("True") {
                    TileSpriteBinding2D::Atlas
                } else {
                    TileSpriteBinding2D::None
                },
                ..Tile2D::new_tile_asset()?
            };
            let insert = fields.next() == Some("True");
            let mut map = Tilemap2D::default();
            map.tile_prefabs
                .insert(tile.identity(), "Plant.prefab".into());
            let mut w = World::new();
            let owner = w.spawn((map, Grid2D::default(), Transform::default()));
            let mut instances = TilePrefabInstances2D::default();
            let mut assets = Assets::default();
            let mut live = instances.edit_map(&mut w, owner, root.path(), &mut assets, false)?;
            let mut before = BTreeMap::new();
            for x in -1..=2 {
                live.set_tile([x, 0], Some(tile))?;
                before.insert(live.instantiated_object([x, 0]).unwrap(), x);
            }
            if insert {
                live.insert_cells([0, 0], [1, 0])?;
            } else {
                live.delete_cells([0, 0], [1, 0])?;
            }
            let after: Vec<_> = (-1..=3)
                .map(|x| {
                    live.instantiated_object([x, 0])
                        .map_or("-".to_owned(), |e| {
                            before.get(&e).map_or("new".to_owned(), i32::to_string)
                        })
                })
                .collect();
            assert_eq!(after, fields.collect::<Vec<_>>(), "{line}");
        }
        Ok(())
    }

    #[test]
    fn live_array_and_block_writes_match_unity_prefab_callback_traces() -> Result<()> {
        use super::super::{
            Tile2D, TileAnimation2D,
            script::{ScriptedTileAsset2D, TileInstance2D, TileScript2D, TileVisualData2D},
        };
        use std::sync::{Arc, Mutex};
        struct Probe(Arc<Mutex<Vec<String>>>);
        impl Probe {
            fn record(&self, event: String) {
                self.0.lock().unwrap().push(event);
            }
        }
        impl TileScript2D for Probe {
            fn refresh_tile(
                &self,
                _: &Tilemap2D,
                [x, y]: [i32; 2],
                mark: &mut dyn FnMut([i32; 2]),
            ) {
                self.record(format!("r{x},{y}"));
                mark([x, y]);
            }
            fn get_tile_data(&self, _: &Tilemap2D, [x, y]: [i32; 2], data: &mut TileVisualData2D) {
                self.record(format!("d{x},{y}"));
                data.prefab = Some("Plant.prefab".into());
            }
            fn get_tile_animation_data(
                &self,
                _: &Tilemap2D,
                [x, y]: [i32; 2],
            ) -> Option<TileAnimation2D> {
                self.record(format!("a{x},{y}"));
                None
            }
            fn start_up(
                &self,
                _: &Tilemap2D,
                [x, y]: [i32; 2],
                obj: Option<TileInstance2D<'_>>,
            ) -> bool {
                self.record(format!(
                    "s{x},{y}={}",
                    if obj.is_some() { "yes" } else { "no" }
                ));
                true
            }
        }
        let root = tempfile::tempdir()?;
        let scene: crate::scene::Scene = ron::from_str(
            r#"(objects:[(name:"Plant",transform:(position:(0,0,0),rotation:(0,0,0,1),scale:(1,1,1)),sprite:(size:(1,1),uv:(0,0,1,1),tint:(1,1,1,1),flip_x:false),collider:None)])"#,
        )?;
        PrefabAsset::capture(&scene, 0)?.save_new(root.path().join("Plant.prefab"))?;
        for line in include_str!("testdata/unity_tile_write_prefab_callbacks.txt").lines() {
            let mut fields = line.split_whitespace();
            let mode = fields.next().unwrap();
            let n: usize = fields.next().unwrap().parse()?;
            let log = Arc::new(Mutex::new(Vec::new()));
            let asset = ScriptedTileAsset2D::load(Tile2D::new_tile_asset()?, Probe(log.clone()))?;
            let mut m = Tilemap2D::default();
            m.bind_tile_script(&asset);
            let mut w = World::new();
            let owner = w.spawn((m, Grid2D::default(), Transform::default()));
            let mut inst = TilePrefabInstances2D::default();
            let mut resources = Assets::default();
            let mut live = inst.edit_map(&mut w, owner, root.path(), &mut resources, false)?;
            let vals = vec![Some(asset.tile()); n];
            if mode == "0" {
                live.set_tiles(
                    &(0..n)
                        .rev()
                        .map(|x| ([x as i32, 0], vals[x]))
                        .collect::<Vec<_>>(),
                )?;
            } else if mode == "1" {
                live.set_tiles_block([0, 0], [n, 1], &vals)?;
            } else {
                live.set_tile_array_block([0, 0], [n, 1], &vals)?;
            }
            assert_eq!(
                log.lock().unwrap().as_slice(),
                fields.collect::<Vec<_>>(),
                "{line}"
            );
        }
        Ok(())
    }

    #[test]
    fn rule_object_axes_match_unity_for_rotations_and_reflections() {
        let shear = glam::Mat2::from_cols(glam::Vec2::new(2., -0.4), glam::Vec2::new(0.6, 1.25));
        for (orientation, reference) in [
            (
                glam::Mat2::IDENTITY,
                include_str!("testdata/unity_rule_prefab_axes.txt"),
            ),
            (shear, include_str!("testdata/unity_rule_prefab_shear.txt")),
            (
                glam::Mat2::from_cols(glam::Vec2::new(2., -0.4), glam::Vec2::ZERO),
                include_str!("testdata/unity_rule_prefab_singular.txt"),
            ),
        ] {
            for line in reference.lines() {
                let v: Vec<f32> = line
                    .split_whitespace()
                    .map(|n| n.parse().unwrap())
                    .collect();
                let (rotation, scale) = rule_object_axes(
                    orientation,
                    rule_transform((v[0] as i32, v[1] < 0., v[2] < 0.)).matrix2,
                );
                assert!(
                    (rotation * glam::Vec3::X).abs_diff_eq(glam::Vec3::new(v[3], v[4], 0.), 1e-5),
                    "{line}"
                );
                assert!(
                    scale.abs_diff_eq(glam::Vec3::new(v[5], v[6], 1.), 1e-5),
                    "{line}"
                );
            }
        }
    }

    #[test]
    fn oriented_map_uses_the_same_anchor_after_asset_reload() -> Result<()> {
        use crate::tiles::{Tile2D, TileRule2D};
        let cell = [2, -3];
        let tile = Tile2D {
            rule: Some(1),
            ..Default::default()
        };
        let orientation = glam::Affine2::from_cols(
            glam::Vec2::new(2., -0.4),
            glam::Vec2::new(0.6, 1.25),
            glam::Vec2::new(0.7, -1.1),
        );
        let mut map = Tilemap2D {
            tile_anchor: Some(glam::Vec3::new(0.25, 0.75, 0.)),
            orientation_matrix: Some(orientation),
            ..Default::default()
        };
        map.set_tile(cell, Some(tile))?;
        let mut map: Tilemap2D = ron::from_str(&ron::to_string(&map)?)?;
        map.validate()?;
        let grid = Grid2D::default();
        for with_rule in [false, true] {
            if with_rule {
                map.rules.insert(
                    1,
                    vec![TileRule2D {
                        requires: 0,
                        excludes: 0,
                        variant: tile,
                    }],
                );
            }
            let frame = map.rule_prefab_frame(grid, cell, Transform::default(), 1);
            assert!(frame
                .position
                .abs_diff_eq(glam::Vec3::new(2.95, -3.35, 0.), 1e-5));
            assert!((frame.rotation * glam::Vec3::X)
                .abs_diff_eq(glam::Vec3::new(0.901523054, -0.4327311, 0.), 1e-5));
            assert!(frame
                .scale
                .abs_diff_eq(glam::Vec3::new(2.03960776, 1.38654244, 1.), 1e-5));
            assert!(map.start_up_tile(cell, None));
            let (sprite, _, matrix) = map.sprite_draws(grid, Transform::default()).next().unwrap();
            let matrix = matrix.unwrap();
            assert!(sprite.position.abs_diff_eq(frame.position, 1e-5));
            assert!(matrix
                .transform_vector3(glam::Vec3::Y)
                .abs_diff_eq(glam::Vec3::new(0.6, 1.25, 0.), 1e-5));
        }
        Ok(())
    }

    #[test]
    fn scripted_rule_matches_short_circuits_and_composes_with_map_orientation() {
        use crate::tiles::{script::TileInstance2D, TileRule2D};
        let mut map = Tilemap2D {
            tile_anchor: Some(glam::Vec3::new(0.25, 0.75, 0.)),
            orientation_matrix: Some(glam::Affine2::from_cols(
                glam::Vec2::new(2., -0.4),
                glam::Vec2::new(0.6, 1.25),
                glam::Vec2::new(0.7, -1.1),
            )),
            ..Default::default()
        };
        map.rules.insert(
            7,
            vec![
                TileRule2D {
                    requires: 0,
                    excludes: 0,
                    variant: Default::default()
                };
                3
            ],
        );
        let mut world = World::new();
        let entity = world.spawn((Transform::default(),));
        let object = || {
            Some(TileInstance2D {
                world: &world,
                entity,
            })
        };
        let mut calls = 0;
        let mut matches = |_: &TileRule2D, matrix: &mut glam::Affine2| {
            calls += 1;
            *matrix = glam::Affine2::from_scale_angle_translation(
                glam::Vec2::new(-2., 0.5),
                std::f32::consts::FRAC_PI_2,
                glam::Vec2::new(0.3, 0.6),
            );
            calls % 2 == 0
        };
        assert!(map.start_rule_tile_with_matcher(
            Default::default(),
            [2, -3],
            7,
            None,
            &mut matches
        ));
        assert!(map.start_rule_tile_with_matcher(
            Default::default(),
            [2, -3],
            7,
            object(),
            &mut matches
        ));
        assert_eq!(calls, 2);
        let frame = *world.get::<&Transform>(entity).unwrap();
        assert!(frame
            .position
            .abs_diff_eq(glam::Vec3::new(3.91, -2.72, 0.), 1e-5));
        assert!((frame.rotation * glam::Vec3::X)
            .abs_diff_eq(glam::Vec3::new(0.196116269, 0.9805807, 0.), 1e-5));
        assert!(frame
            .scale
            .abs_diff_eq(glam::Vec3::new(-2.77308488, 1.01980388, 1.), 1e-5));
        assert!(map.start_rule_tile_with_matcher(
            Default::default(),
            [2, -3],
            7,
            object(),
            |_, matrix| {
                *matrix = glam::Affine2::from_translation(glam::Vec2::ONE);
                false
            }
        ));
        assert!(world
            .get::<&Transform>(entity)
            .unwrap()
            .position
            .abs_diff_eq(glam::Vec3::new(2.95, -3.35, 0.), 1e-5));
    }

    #[test]
    fn rule_prefab_uses_the_matching_rule_and_discards_the_authored_root_pose() -> Result<()> {
        use crate::tiles::{
            neighborhood::{NeighborKind, RuleSymmetry, TileNeighborhood2D},
            Tile2D, TileRule2D,
        };
        let dir = tempfile::tempdir()?;
        let scene: crate::scene::Scene = ron::from_str(
            r#"(objects:[(name:"Plant",transform:(position:(3,4,5),rotation:(0,0,0.38268343,0.9238795),scale:(2,3,1)),sprite:(size:(1,1),uv:(0,0,1,1),tint:(1,1,1,1),flip_x:false),collider:None)])"#,
        )?;
        PrefabAsset::capture(&scene, 0)?.save_new(dir.path().join("Plant.prefab"))?;
        let tile = Tile2D {
            rule: Some(1),
            ..Default::default()
        }
        .with_new_asset_id()?;
        let mut map = Tilemap2D::default();
        map.set_tile([0, 0], Some(tile))?;
        map.set_tile([0, -2], Some(tile))?;
        map.rules.insert(
            1,
            vec![TileRule2D {
                requires: 0,
                excludes: 0,
                variant: tile,
            }],
        );
        map.neighborhoods.insert(
            (1, 0),
            TileNeighborhood2D {
                neighbors: vec![(glam::IVec3::X * 2, NeighborKind::This)],
                symmetry: RuleSymmetry::Rotated,
                ..Default::default()
            },
        );
        map.tile_prefabs
            .insert(tile.identity(), "Plant.prefab".into());
        map.tile_anchor = Some(glam::Vec3::new(0.25, 0.75, 0.));
        assert!(map.start_up_tile([0, 0], None));
        let mut world = World::new();
        let owner = world.spawn((map, Grid2D::default(), Transform::default()));
        let mut instances = TilePrefabInstances2D::default();
        assert!(instances
            .sync(&mut world, dir.path(), &mut Assets::default())
            .is_empty());
        for (cell, position, right) in [
            ([0, 0], glam::Vec3::new(0.25, 0.75, 0.), -glam::Vec3::Y),
            ([0, -2], glam::Vec3::new(0.25, -1.25, 0.), glam::Vec3::Y),
        ] {
            let object = instances.instantiated_object(&world, owner, cell).unwrap();
            let transform = world.get::<&Transform>(object)?;
            assert_eq!(transform.position, position);
            assert_eq!(transform.scale, glam::Vec3::ONE);
            assert!((transform.rotation * glam::Vec3::X).abs_diff_eq(right, 1e-5));
        }
        let entity = instances
            .instantiated_object(&world, owner, [0, 0])
            .unwrap();
        world.get::<&mut Transform>(entity)?.position = glam::Vec3::new(4., 1., 0.);
        let child = world.spawn((
            SceneParent(entity),
            Transform::at(glam::Vec3::new(4., 2., 0.)),
        ));
        let map = world.get::<&Tilemap2D>(owner)?;
        assert!(map.start_up_tile(
            [0, 0],
            Some(super::super::script::TileInstance2D {
                world: &world,
                entity
            })
        ));
        assert!(world
            .get::<&Transform>(child)?
            .position
            .abs_diff_eq(glam::Vec3::new(0.25, 1.75, 0.), 1e-5));
        Ok(())
    }

    #[test]
    fn tile_prefab_replacement_moves_and_cleans_up_real_instances() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let scene: crate::scene::Scene = ron::from_str(
            r#"(objects:[(name:"Plant",transform:(position:(0,0,0),rotation:(0,0,0,1),scale:(1,1,1)),sprite:(size:(1,1),uv:(0,0,1,1),tint:(1,1,1,1),flip_x:false),collider:None)])"#,
        )?;
        let prefab = PrefabAsset::capture(&scene, 0)?;
        prefab.save_new(dir.path().join("Plant.prefab"))?;
        prefab.save_new(dir.path().join("Other.prefab"))?;
        let mut world = World::new();
        let mut tiles = Tilemap2D::default();
        let tile = super::super::Tile2D::default();
        tiles.set_tile([1, 0], Some(tile))?;
        tiles
            .tile_prefabs
            .insert(tile.identity(), "Plant.prefab".into());
        let owner = world.spawn((tiles, Grid2D::default(), Transform::default()));
        let mut instances = TilePrefabInstances2D::default();
        let mut assets = Assets::default();
        assert!(
            instances
                .sync(&mut world, dir.path(), &mut assets)
                .is_empty()
        );
        let plant = instances
            .instantiated_object(&world, owner, [1, 0])
            .unwrap();
        assert_eq!(world.get::<&SceneParent>(plant)?.0, owner);
        world.get::<&mut Transform>(owner)?.position.x += 2.;
        let before = world.get::<&Transform>(plant)?.position;
        instances.sync(&mut world, dir.path(), &mut assets);
        assert_eq!(
            world.get::<&Transform>(plant)?.position,
            before + glam::Vec3::X * 2.
        );
        world
            .get::<&mut Tilemap2D>(owner)?
            .overrides
            .apply_object_overrides(&[("Plant.prefab".into(), Some("Missing.prefab".into()))])?;
        assert_eq!(instances.sync(&mut world, dir.path(), &mut assets).len(), 1);
        assert!(world.contains(plant));
        world
            .get::<&mut Tilemap2D>(owner)?
            .overrides
            .apply_object_overrides(&[("Plant.prefab".into(), Some("Other.prefab".into()))])?;
        assert!(
            instances
                .sync(&mut world, dir.path(), &mut assets)
                .is_empty()
        );
        assert!(!world.contains(plant));
        let updated = instances
            .instantiated_object(&world, owner, [1, 0])
            .unwrap();
        world.get::<&mut Tilemap2D>(owner)?.set_tile([1, 0], None)?;
        instances.sync(&mut world, dir.path(), &mut assets);
        assert!(!world.contains(updated));
        {
            let mut map = world.get::<&mut Tilemap2D>(owner)?;
            map.set_tile([1, 0], Some(tile))?;
            let mut options = map.cell_options([1, 0]);
            options.flags.instantiate_runtime_only = true;
            options.flags.keep_game_object_runtime_only = true;
            map.set_cell_options([1, 0], options)?;
        }
        instances.sync_mode(&mut world, dir.path(), &mut assets, false);
        assert!(
            instances
                .instantiated_object(&world, owner, [1, 0])
                .is_none()
        );
        instances.sync_mode(&mut world, dir.path(), &mut assets, true);
        let kept = instances
            .instantiated_object(&world, owner, [1, 0])
            .unwrap();
        world.get::<&mut Tilemap2D>(owner)?.set_tile([1, 0], None)?;
        instances.sync_mode(&mut world, dir.path(), &mut assets, true);
        assert!(world.contains(kept));
        assert!(
            instances
                .instantiated_object(&world, owner, [1, 0])
                .is_none()
        );
        instances.clear(&mut world);
        assert!(!world.contains(kept));
        Ok(())
    }
}
