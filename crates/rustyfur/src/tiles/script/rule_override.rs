pub(super) mod fields;
mod prefabs;
pub use prefabs::RulePrefabOverridePair2D;
mod sprites;
pub use sprites::RuleSpriteOverridePair2D;
use sprites::SpriteOverrides;

use super::*;
use crate::tiles::Grid2D;

#[derive(Clone, Debug)]
enum RuleInstance {
    Builtin {
        source: Tile2D,
        attached: bool,
        instance: Tile2D,
    },
    Script {
        source: Option<ScriptedTileAsset2D>,
        prepare: fields::Prepare,
        instance: ScriptedTileAsset2D,
    },
}

/// A tile override owns a distinct instance of the source rule. All cells using
/// this override share that instance, including its script state.
#[derive(Clone, Debug, Default)]
pub struct RuleOverrideTile2D {
    instance: Option<RuleInstance>,
    prefabs: Arc<std::sync::RwLock<prefabs::PrefabOverrides>>,
    sprites: Arc<std::sync::RwLock<SpriteOverrides>>,
}

impl RuleOverrideTile2D {
    pub fn from_rule(source: Tile2D) -> anyhow::Result<Self> {
        anyhow::ensure!(
            source.valid() && source.rule.is_some(),
            "Expected a rule tile"
        );
        Ok(Self {
            instance: Some(RuleInstance::Builtin {
                source,
                attached: true,
                instance: source.with_new_asset_id()?,
            }),
            ..Default::default()
        })
    }

    pub fn from_script<T: TileScript2D + Clone>(
        source: &ScriptedTileAsset2D,
    ) -> anyhow::Result<Self> {
        let script: &dyn std::any::Any = source.0.script.as_ref();
        let script = script
            .downcast_ref::<T>()
            .ok_or_else(|| anyhow::anyhow!("Source tile script type mismatch"))?;
        let instance =
            ScriptedTileAsset2D::load(source.tile().with_new_asset_id()?, script.clone())?;
        Ok(Self {
            instance: Some(RuleInstance::Script {
                source: Some(source.clone()),
                prepare: fields::prepare_script::<T>,
                instance,
            }),
            ..Default::default()
        })
    }

    pub fn into_asset(self) -> anyhow::Result<ScriptedTileAsset2D> {
        let tile = self.source_tile().unwrap_or_default().with_new_asset_id()?;
        ScriptedTileAsset2D::load(tile, self)
    }

    pub fn source_tile(&self) -> Option<Tile2D> {
        self.instance.as_ref().and_then(|asset| match asset {
            RuleInstance::Builtin {
                source, attached, ..
            } => attached.then_some(*source),
            RuleInstance::Script { source, .. } => source.as_ref().map(ScriptedTileAsset2D::tile),
        })
    }

    fn matching_identity(&self) -> Option<crate::tiles::identity::TileIdentity2D> {
        match self.instance.as_ref()? {
            RuleInstance::Builtin { instance, .. } => Some(instance.identity()),
            RuleInstance::Script { instance, .. } => Some(instance.tile().identity()),
        }
    }

    pub fn instance_tile(&self) -> Option<Tile2D> {
        let mut tile = self.instance.as_ref().map(|instance| match instance {
            RuleInstance::Builtin { instance: tile, .. } => *tile,
            RuleInstance::Script {
                instance: asset, ..
            } => asset.tile(),
        })?;
        self.apply_instance_sprite(&mut tile);
        Some(tile)
    }

    pub(super) fn query_builtin_animation_data(
        &self,
        map: &Tilemap2D,
        grid: Grid2D,
        cell: [i32; 2],
        data: &mut crate::tiles::RuleAnimationData2D,
    ) -> bool {
        let Some(RuleInstance::Builtin { instance, .. }) = &self.instance else {
            return false;
        };
        if !instance
            .rule
            .is_some_and(|id| map.rule_animation_data(grid, cell, id, data))
        {
            let Some(clip) = map.animations.get(&cell) else {
                return false;
            };
            clip.write_animation_data(data);
        }
        if let Some(frames) = &mut data.frames {
            for frame in frames {
                *frame = self.instance_sprite(*frame);
            }
        }
        true
    }

    /// Forward caller-owned data to the existing rule instance, even after its source is detached.
    pub fn query_visual_data(
        &self,
        map: &Tilemap2D,
        grid: Grid2D,
        cell: [i32; 2],
        data: &mut TileVisualData2D,
    ) -> anyhow::Result<()> {
        match &self.instance {
            Some(RuleInstance::Builtin { source, .. }) => {
                let result =
                    map.rule_visual_data_for(grid, cell, *source, self.matching_identity(), data);
                let sprite = self.instance_sprite(Some(crate::tiles::neighborhood::RuleSprite2D {
                    binding: data.sprite_binding,
                    uv: data.uv,
                }));
                data.sprite_binding = sprite.map_or(TileSpriteBinding2D::None, |s| s.binding);
                if let Some(sprite) = sprite {
                    data.uv = sprite.uv;
                }
                data.prefab = self.instance_prefab(data.prefab.take());
                result
            }
            Some(RuleInstance::Script { instance, .. }) => {
                instance.0.script.get_tile_data(map, cell, data);
                Ok(())
            }
            None => Ok(()),
        }
    }

    fn script(&self) -> Option<&dyn TileScript2D> {
        match self.instance.as_ref()? {
            RuleInstance::Builtin { .. } => None,
            RuleInstance::Script {
                instance: asset, ..
            } => Some(asset.0.script.as_ref()),
        }
    }
}

impl Tilemap2D {
    pub(in crate::tiles) fn rule_matching_identity(
        &self,
        cell: [i32; 2],
    ) -> Option<crate::tiles::identity::TileIdentity2D> {
        if let Some(wrapper) = self.get_tile_as::<RuleOverrideTile2D>(cell) {
            wrapper.matching_identity()
        } else {
            self.tile_entity_id(cell)
        }
    }

    pub(in crate::tiles) fn builtin_sprite_override(
        &self,
        cell: [i32; 2],
    ) -> Option<&RuleOverrideTile2D> {
        self.get_tile_as::<RuleOverrideTile2D>(cell)
            .filter(|rule| matches!(rule.instance, Some(RuleInstance::Builtin { .. })))
    }
}

impl TileScript2D for RuleOverrideTile2D {
    fn start_up(
        &self,
        map: &Tilemap2D,
        cell: [i32; 2],
        object: Option<TileInstance2D<'_>>,
    ) -> bool {
        let grid = object
            .as_ref()
            .and_then(TileInstance2D::parent_grid)
            .unwrap_or_default();
        self.start_up_on_grid(map, grid, cell, object)
    }

    fn start_up_on_grid(
        &self,
        map: &Tilemap2D,
        grid: Grid2D,
        cell: [i32; 2],
        object: Option<TileInstance2D<'_>>,
    ) -> bool {
        match &self.instance {
            Some(RuleInstance::Script {
                instance: asset, ..
            }) => asset.0.script.start_up_on_grid(map, grid, cell, object),
            Some(RuleInstance::Builtin { instance: tile, .. }) => tile
                .rule
                .is_none_or(|rule| map.start_rule_tile(grid, cell, rule, object)),
            None => true,
        }
    }

    fn get_tile_data(&self, map: &Tilemap2D, cell: [i32; 2], data: &mut TileVisualData2D) {
        if let Some(RuleInstance::Builtin { source, .. }) = &self.instance {
            let grid = map.tile_scripts.rule_grid.unwrap_or_default();
            let authored = map.rule_output_asset(grid, cell, *source);
            if data.prefab.is_none() {
                data.prefab =
                    self.instance_prefab(map.tile_prefabs.get(&authored.identity()).cloned());
            }
            data.collider = authored.collider_type.collision().clone();
            data.flags = TileFlags2D {
                lock_transform: true,
                ..Default::default()
            };
        } else if let Some(source) = self.source_tile() {
            if data.prefab.is_none() {
                data.prefab =
                    self.instance_prefab(map.tile_prefabs.get(&source.identity()).cloned());
            }
        }
        if let Some(script) = self.script() {
            if let Some(tile) = self.instance_tile() {
                data.uv = tile.uv;
                data.sprite_binding = tile.sprite_binding;
            }
            script.get_tile_data(map, cell, data);
        }
    }

    fn get_tile_animation_data(&self, map: &Tilemap2D, cell: [i32; 2]) -> Option<TileAnimation2D> {
        match &self.instance {
            Some(RuleInstance::Script {
                instance: asset, ..
            }) => asset.0.script.get_tile_animation_data(map, cell),
            Some(RuleInstance::Builtin { instance, .. }) => {
                let grid = map.tile_scripts.rule_grid.unwrap_or_default();
                if let Some((_, rule)) = instance
                    .rule
                    .and_then(|id| map.selected_animation(grid, cell, id))
                {
                    TileAnimation2D::from_sprites(rule.frames.clone(), rule.sample_speed()).ok()
                } else {
                    map.animations.get(&cell).cloned()
                }
            }
            None => None,
        }
    }

    fn query_animation_data(
        &self,
        map: &Tilemap2D,
        cell: [i32; 2],
        data: &mut crate::tiles::RuleAnimationData2D,
    ) -> anyhow::Result<bool> {
        if let Some(script) = self.script() {
            return script.query_animation_data(map, cell, data);
        }
        Ok(self.query_builtin_animation_data(
            map,
            map.tile_scripts.rule_grid.unwrap_or_default(),
            cell,
            data,
        ))
    }

    fn refresh_tile(&self, map: &Tilemap2D, cell: [i32; 2], refresh: &mut dyn FnMut([i32; 2])) {
        if let Some(script) = self.script() {
            script.refresh_tile(map, cell, refresh);
        } else if let Some(RuleInstance::Builtin { instance, .. }) = &self.instance {
            map.refresh_rule_tile(
                map.tile_scripts.rule_grid.unwrap_or_default(),
                cell,
                *instance,
                refresh,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, OnceLock};

    #[derive(Default)]
    struct Probe {
        calls: Arc<Mutex<Vec<([u8; 16], [i32; 2], Option<hecs::Entity>)>>>,
        identity: OnceLock<[u8; 16]>,
    }

    impl Clone for Probe {
        fn clone(&self) -> Self {
            Self {
                calls: self.calls.clone(),
                identity: OnceLock::new(),
            }
        }
    }

    impl TileScript2D for Probe {
        fn on_enable(&self, id: [u8; 16]) {
            self.identity.set(id).unwrap();
        }

        fn start_up(
            &self,
            _: &Tilemap2D,
            cell: [i32; 2],
            object: Option<TileInstance2D<'_>>,
        ) -> bool {
            let entity = object.map(|o| o.entity);
            self.calls
                .lock()
                .unwrap()
                .push((*self.identity.get().unwrap(), cell, entity));
            entity.is_some()
        }
    }

    #[test]
    fn overridden_refresh_uses_the_same_map_and_instance_after_detach() -> anyhow::Result<()> {
        #[derive(Default)]
        struct RefreshProbe(Mutex<(usize, [i32; 2], usize)>);
        impl Clone for RefreshProbe {
            fn clone(&self) -> Self {
                Self::default()
            }
        }
        impl TileScript2D for RefreshProbe {
            fn refresh_tile(&self, map: &Tilemap2D, cell: [i32; 2], _: &mut dyn FnMut([i32; 2])) {
                let mut state = self.0.lock().unwrap();
                state.0 += 1;
                state.1 = cell;
                state.2 = std::ptr::from_ref(map) as usize;
            }
        }
        let map = Tilemap2D::default();
        let source = ScriptedTileAsset2D::load(Tile2D::default(), RefreshProbe::default())?;
        let mut wrapper = RuleOverrideTile2D::default();
        let state = |script: &dyn TileScript2D| {
            *(script as &dyn std::any::Any)
                .downcast_ref::<RefreshProbe>()
                .unwrap()
                .0
                .lock()
                .unwrap()
        };
        let mut rows = vec![];
        for i in 0..3 {
            if i == 1 {
                wrapper = RuleOverrideTile2D::from_script::<RefreshProbe>(&source)?;
            }
            if i == 2 {
                wrapper.clear_source();
            }
            wrapper.refresh_tile(&map, [i, -3], &mut |_| {
                panic!("probe never requested a refresh")
            });
            let (n, [x, y], addr) = wrapper.script().map_or((0, [0, 0], 0), state);
            rows.push(format!(
                "{}/{} {},{} {}",
                state(source.0.script.as_ref()).0,
                n,
                x,
                y,
                if addr == std::ptr::from_ref(&map) as usize {
                    "True"
                } else {
                    "False"
                }
            ));
        }
        assert_eq!(
            rows,
            include_str!("../testdata/unity_rule_wrapper_refresh.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[test]
    fn wrapper_passes_the_callers_visual_data_to_its_retained_instance() -> anyhow::Result<()> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        #[derive(Default)]
        struct VisualProbe(AtomicUsize);
        impl Clone for VisualProbe {
            fn clone(&self) -> Self {
                Self::default()
            }
        }
        impl TileScript2D for VisualProbe {
            fn get_tile_data(&self, _: &Tilemap2D, [x, y]: [i32; 2], d: &mut TileVisualData2D) {
                self.0.fetch_add(1, Ordering::Relaxed);
                d.transform.w_axis.x += x as f32;
                d.transform.w_axis.y += y as f32;
                d.tint = [0., 0., 1., 1.];
                d.flags = TileFlags2D {
                    lock_color: true,
                    ..Default::default()
                };
            }
        }
        let source = ScriptedTileAsset2D::load(Tile2D::default(), VisualProbe::default())?;
        let calls = |script: &dyn TileScript2D| {
            (script as &dyn std::any::Any)
                .downcast_ref::<VisualProbe>()
                .unwrap()
                .0
                .load(Ordering::Relaxed)
        };
        let mut wrapper = RuleOverrideTile2D::default();
        let mut rows = vec![];
        for i in 0..3 {
            if i == 1 {
                wrapper = RuleOverrideTile2D::from_script::<VisualProbe>(&source)?;
            }
            if i == 2 {
                wrapper.clear_source();
            }
            let mut d = TileVisualData2D {
                prefab: None,
                sprite_binding: TileSpriteBinding2D::None,
                uv: [0.; 4],
                collider: crate::tiles::TileCollision2D::Grid,
                transform: glam::Mat4::from_translation(glam::Vec3::new(7., 8., 0.)),
                tint: [0., 1., 0., 1.],
                flags: TileFlags2D {
                    lock_transform: true,
                    ..Default::default()
                },
            };
            wrapper.query_visual_data(&Tilemap2D::default(), Grid2D::default(), [3, -2], &mut d)?;
            rows.push(format!(
                "{} {} blue={} flags={} collider={} calls={}/{}",
                d.transform.w_axis.x,
                d.transform.w_axis.y,
                if d.tint == [0., 0., 1., 1.] {
                    "True"
                } else {
                    "False"
                },
                u8::from(d.flags.lock_color) + 2 * u8::from(d.flags.lock_transform),
                if d.collider == crate::tiles::TileCollision2D::Grid {
                    2
                } else {
                    0
                },
                calls(source.0.script.as_ref()),
                wrapper.script().map_or(0, calls)
            ));
        }
        assert_eq!(
            rows,
            include_str!("../testdata/unity_rule_wrapper_visual.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[test]
    fn override_delegates_ref_animation_data_even_on_false_and_after_detach() -> anyhow::Result<()>
    {
        use crate::tiles::{RuleAnimationData2D, TileAnimationFlags};
        use std::sync::atomic::{AtomicUsize, Ordering};

        #[derive(Default)]
        struct QueryProbe(AtomicUsize);
        impl Clone for QueryProbe {
            fn clone(&self) -> Self {
                Self::default()
            }
        }
        impl TileScript2D for QueryProbe {
            fn animation_query(&self) -> Option<&dyn TileAnimationQuery2D> {
                Some(self)
            }
        }
        impl TileAnimationQuery2D for QueryProbe {
            fn write_animation_data(
                &self,
                _: &Tilemap2D,
                cell: [i32; 2],
                data: &mut RuleAnimationData2D,
            ) -> anyhow::Result<bool> {
                self.0.fetch_add(1, Ordering::Relaxed);
                data.frames = Some(vec![]);
                data.speed = cell[0] as f32;
                data.start_time = cell[1] as f32;
                Ok(cell[0] > 0)
            }
        }
        let source = ScriptedTileAsset2D::load(Tile2D::default(), QueryProbe::default())?;
        let mut wrapper = RuleOverrideTile2D::default();
        let map = Tilemap2D::default();
        let calls = |script: &dyn TileScript2D| {
            (script as &dyn std::any::Any)
                .downcast_ref::<QueryProbe>()
                .unwrap()
                .0
                .load(Ordering::Relaxed)
        };
        let mut rows = vec![];
        for (i, x) in [5, 5, -3, 9].into_iter().enumerate() {
            if i == 1 {
                wrapper = RuleOverrideTile2D::from_script::<QueryProbe>(&source)?;
            }
            if i == 3 {
                wrapper.clear_source();
            }
            let mut data = RuleAnimationData2D {
                speed: 7.,
                start_time: 3.,
                flags: TileAnimationFlags::LOOP_ONCE,
                ..Default::default()
            };
            let found = wrapper.query_animation_data(&map, [x, -2], &mut data)?;
            rows.push(format!(
                "{} speed={} start={} flags={} frames={} calls={}/{}",
                if found { "True" } else { "False" },
                data.speed,
                data.start_time,
                u8::from(data.flags.contains(TileAnimationFlags::LOOP_ONCE)),
                data.frames
                    .map(|v| v.len().to_string())
                    .unwrap_or_else(|| "unset".into()),
                calls(source.0.script.as_ref()),
                wrapper.script().map_or(0, calls)
            ));
        }
        assert_eq!(
            rows,
            include_str!("../testdata/unity_rule_wrapper_animation.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[test]
    fn builtin_override_uses_the_source_grid_for_a_detached_object() -> anyhow::Result<()> {
        use crate::components::Transform;
        let source = Tile2D {
            rule: Some(3),
            ..Default::default()
        }
        .with_new_asset_id()?;
        let behavior = RuleOverrideTile2D::from_rule(source)?;
        let instance = behavior.instance_tile().unwrap();
        let asset = behavior.into_asset()?;
        assert_ne!(asset.id(), instance.asset_id.unwrap());
        assert_ne!(asset.id(), source.asset_id.unwrap());
        let mut map = Tilemap2D {
            tile_anchor: Some(glam::Vec3::new(0.25, 0.75, 0.)),
            orientation_matrix: Some(glam::Affine2::from_translation(glam::Vec2::new(0.7, -1.1))),
            ..Default::default()
        };
        map.tile_prefabs
            .insert(source.identity(), "Plant.prefab".into());
        map.bind_tile_script(&asset);
        let cell = [2, -3];
        map.set_tile(cell, Some(asset.tile()))?;
        assert_eq!(map.object_to_instantiate(cell), Some("Plant.prefab"));
        let mut world = hecs::World::new();
        let entity = world.spawn((Transform::default(),));
        let grid = Grid2D {
            cell_size: glam::Vec2::new(2., 3.),
            ..Default::default()
        };
        assert!(map.start_up_tile_on_grid(
            grid,
            cell,
            Some(TileInstance2D {
                world: &world,
                entity
            })
        ));
        assert!(world
            .get::<&Transform>(entity)?
            .position
            .abs_diff_eq(glam::Vec3::new(5.2, -7.85, 0.), 1e-5));
        Ok(())
    }

    #[test]
    fn override_starts_the_instance_with_the_original_arguments() -> anyhow::Result<()> {
        let probe = Probe::default();
        let calls = probe.calls.clone();
        let source = ScriptedTileAsset2D::load(Tile2D::default(), probe)?;
        let behavior = RuleOverrideTile2D::from_script::<Probe>(&source)?;
        let instance = behavior.instance_tile().unwrap().asset_id.unwrap();
        assert_ne!(instance, source.id());
        let next = RuleOverrideTile2D::from_script::<Probe>(&source)?;
        assert_ne!(next.instance_tile().unwrap().asset_id, Some(instance));
        let asset = behavior.into_asset()?;
        let mut map = Tilemap2D::default();
        map.bind_tile_script(&asset);
        let cell = [3, -2];
        map.set_tile(cell, Some(asset.tile()))?;
        calls.lock().unwrap().clear();
        let mut world = hecs::World::new();
        let entity = world.spawn(());
        assert!(map.start_up_tile(
            cell,
            Some(TileInstance2D {
                world: &world,
                entity
            })
        ));
        map.bind_tile_script(&asset);
        assert!(!map.start_up_tile(cell, None));
        assert_eq!(
            *calls.lock().unwrap(),
            [(instance, cell, Some(entity)), (instance, cell, None)]
        );
        let empty = ScriptedTileAsset2D::load(Tile2D::default(), RuleOverrideTile2D::default())?;
        map.bind_tile_script(&empty);
        map.set_tile(cell, Some(empty.tile()))?;
        assert!(map.start_up_tile(cell, None));
        Ok(())
    }
}
