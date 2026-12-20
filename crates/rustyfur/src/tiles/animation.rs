use super::{Tile2D, TileSpriteBinding2D, Tilemap2D, neighborhood::RuleSprite2D};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileAnimationFlags(u8);
impl TileAnimationFlags {
    pub const NONE: Self = Self(0);
    pub const LOOP_ONCE: Self = Self(1);
    pub const PAUSE: Self = Self(2);
    pub const UPDATE_PHYSICS: Self = Self(4);
    pub const UNSCALED_TIME: Self = Self(8);
    pub const SYNC_ANIMATION: Self = Self(16);
    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
    pub fn add(&mut self, other: Self) {
        self.0 |= other.0;
    }
    pub fn remove(&mut self, other: Self) {
        self.0 &= !other.0;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum ScriptFrame {
    #[default]
    Authored,
    Waiting,
    Selected(usize),
    Finished(usize),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TileAnimation2D {
    frames: Vec<[f32; 4]>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    frame_bindings: std::collections::BTreeMap<usize, TileSpriteBinding2D>,
    #[serde(skip)]
    displayed: ScriptFrame,
    #[serde(skip, default = "super::default_animation_rate")]
    map_rate: f32,
    fps: f32,
    time: f64,
    #[serde(default)]
    start_phase: f64,
    pub flags: TileAnimationFlags,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub frame_colliders: std::collections::BTreeMap<usize, super::TileCollision2D>,
}

impl TileAnimation2D {
    pub fn new(frames: Vec<[f32; 4]>, fps: f32) -> Result<Self> {
        let clip = Self {
            frames,
            frame_bindings: Default::default(),
            displayed: ScriptFrame::Authored,
            map_rate: 1.,
            fps,
            time: 0.,
            start_phase: 0.,
            flags: TileAnimationFlags::default(),
            frame_colliders: Default::default(),
        };
        clip.validate()?;
        Ok(clip)
    }
    /// Each entry is an independent sprite reference. A missing sprite uses the cell's base sprite.
    pub fn from_sprites(frames: Vec<Option<RuleSprite2D>>, fps: f32) -> Result<Self> {
        let bindings = frames
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let binding = f.map_or(TileSpriteBinding2D::None, |sprite| sprite.binding);
                (binding != TileSpriteBinding2D::Atlas).then_some((i, binding))
            })
            .collect();
        let mut clip = Self::new(
            frames
                .into_iter()
                .map(|f| f.map_or([0.; 4], |sprite| sprite.uv))
                .collect(),
            fps,
        )?;
        clip.frame_bindings = bindings;
        Ok(clip)
    }
    pub fn frame_sprite(&self, index: usize) -> Option<RuleSprite2D> {
        let uv = *self.frames.get(index)?;
        let binding = self
            .frame_bindings
            .get(&index)
            .copied()
            .unwrap_or(TileSpriteBinding2D::Atlas);
        (binding != TileSpriteBinding2D::None).then_some(RuleSprite2D { uv, binding })
    }
    pub(super) fn begin_script_playback(&mut self, map_rate: f32, clock: TileAnimationClock2D) {
        self.displayed = ScriptFrame::Waiting;
        self.map_rate = map_rate;
        if self.flags.contains(TileAnimationFlags::PAUSE) {
            self.start_phase = 0.;
            self.time = 0.;
        } else if self.flags.contains(TileAnimationFlags::SYNC_ANIMATION) {
            self.time = if self.flags.contains(TileAnimationFlags::UNSCALED_TIME) {
                clock.unscaled
            } else {
                clock.scaled
            };
        }
    }
    pub(super) fn validate(&self) -> Result<()> {
        ensure!(
            !self.frames.is_empty()
                && self.frames.len() <= 65536
                && self.frame_bindings.keys().all(|i| *i < self.frames.len())
                && self.fps.is_finite()
                && self.start_phase.is_finite()
                && self.animation_phase().is_finite()
                && self.time.is_finite()
                && self.time >= 0.
                && self.flags.0 & !31 == 0
                && self.frames.iter().all(|&uv| Tile2D {
                    uv,
                    ..Default::default()
                }
                .valid()),
            "Invalid tile animation"
        );
        for (&frame, collider) in &self.frame_colliders {
            ensure!(
                frame < self.frames.len(),
                "Collider key outside tile animation"
            );
            if let super::TileCollision2D::Sprite(paths) = collider {
                for path in paths {
                    path.validate()?;
                }
            }
        }
        Ok(())
    }
    pub(super) fn active_collider(&self) -> Option<&super::TileCollision2D> {
        if self.flags.contains(TileAnimationFlags::UPDATE_PHYSICS) {
            self.displayed_frame()
                .and_then(|i| self.frame_colliders.get(&i))
        } else {
            None
        }
    }
    pub fn frame_count(&self) -> usize {
        self.frames.len()
    }
    pub fn frames(&self) -> &[[f32; 4]] {
        &self.frames
    }

    pub(super) fn with_overrides(&self, overrides: &super::TileRuleOverrides2D, instance: Option<&super::script::RuleOverrideTile2D>) -> Self {
        let mut clip = self.clone();
        for i in 0..clip.frames.len() {
            let original = self.frame_sprite(i);
            if let Some(sprite) = instance.map_or(original, |rule| rule.instance_sprite(original)) {
                clip.frames[i] = overrides.sprite(sprite.uv);
                if sprite.binding == TileSpriteBinding2D::Atlas {
                    clip.frame_bindings.remove(&i);
                } else {
                    clip.frame_bindings.insert(i, sprite.binding);
                }
            }
        }
        clip
    }
    pub fn displayed_frame(&self) -> Option<usize> {
        match self.displayed {
            ScriptFrame::Authored => Some(self.frame()),
            ScriptFrame::Waiting => None,
            ScriptFrame::Selected(i) | ScriptFrame::Finished(i) => Some(i),
        }
    }
    pub fn frame(&self) -> usize {
        if self.frames.is_empty() {
            return 0;
        }
        let current = (self.animation_phase() * f64::from(self.map_rate)).floor();
        if self.flags.contains(TileAnimationFlags::LOOP_ONCE) {
            (current as usize).min(self.frames.len() - 1)
        } else {
            current.rem_euclid(self.frames.len() as f64) as usize
        }
    }
    pub fn set_frame(&mut self, index: usize) -> Result<()> {
        ensure!(index < self.frames.len(), "Invalid tile animation frame");
        let phase = if self.map_rate > 0. {
            index as f64 / f64::from(self.map_rate)
        } else {
            0.
        };
        if self.displayed == ScriptFrame::Authored && self.fps > 0. && self.start_phase == 0. {
            self.time = (phase / f64::from(self.fps)).next_up();
        } else {
            self.set_animation_phase(phase)?;
        }
        if self.displayed != ScriptFrame::Authored {
            self.displayed = ScriptFrame::Selected(index);
        }
        Ok(())
    }
    /// Position on the animation timeline. The map frame rate converts it to a sprite index.
    pub fn animation_phase(&self) -> f64 {
        self.start_phase + self.time * f64::from(self.fps)
    }
    pub fn set_animation_phase(&mut self, phase: f64) -> Result<()> {
        let start = phase - self.time * f64::from(self.fps);
        ensure!(
            phase.is_finite() && start.is_finite(),
            "Invalid tile animation phase"
        );
        self.start_phase = start;
        if let ScriptFrame::Finished(i) = self.displayed {
            self.displayed = ScriptFrame::Selected(i);
        }
        Ok(())
    }
    pub(super) fn write_animation_data(&self, data: &mut super::RuleAnimationData2D) {
        data.frames = Some((0..self.frame_count()).map(|i| self.frame_sprite(i)).collect());
        data.speed = self.fps;
        data.start_time = self.start_phase as f32;
        data.flags = self.flags;
    }

    pub fn frames_per_second(&self) -> f32 { self.fps }

    pub fn time(&self) -> f64 {
        self.time
    }
    pub fn set_time(&mut self, time: f64) -> Result<()> {
        ensure!(
            time.is_finite()
                && time >= 0.
                && (self.start_phase + time * f64::from(self.fps)).is_finite(),
            "Invalid tile animation time"
        );
        self.time = time;
        Ok(())
    }
    fn update_display(&mut self) {
        if self.fps <= 0. || self.map_rate <= 0. || self.displayed == ScriptFrame::Authored {
            return;
        }
        let phase = self.animation_phase();
        let frame_position = phase * f64::from(self.map_rate);
        let whole = frame_position.trunc() as i32;
        // The native renderer converts the signed frame to an unsigned index.
        // Its initial -1 sentinel leaves the base sprite visible until a frame is selected.
        if whole == -1 && self.displayed == ScriptFrame::Waiting {
            return;
        }
        let n = self.frames.len();
        if self.flags.contains(TileAnimationFlags::LOOP_ONCE)
            && whole >= n as i32
            && self.displayed == ScriptFrame::Selected(n - 1)
        {
            self.start_phase = -self.time * f64::from(self.fps);
            self.displayed = ScriptFrame::Finished(n - 1);
            return;
        }
        let index = (whole as u32 as usize) % n;
        if whole < 0 || whole >= n as i32 {
            let duration = n as f64 / f64::from(self.map_rate);
            self.start_phase += phase.rem_euclid(duration) - phase;
        }
        self.displayed = ScriptFrame::Selected(index);
    }
}

/// Absolute game and wall clocks let late-loaded synced animations join the current frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TileAnimationClock2D {
    pub scaled: f64,
    pub unscaled: f64,
}
impl TileAnimationClock2D {
    pub fn advance(&mut self, world: &mut hecs::World, scaled_dt: f32, unscaled_dt: f32) {
        if [scaled_dt, unscaled_dt]
            .into_iter()
            .any(|d| !d.is_finite() || d < 0.)
        {
            return;
        }
        self.scaled += f64::from(scaled_dt);
        self.unscaled += f64::from(unscaled_dt);
        for (_, (map, grid)) in world
            .query_mut::<(&mut Tilemap2D, Option<&super::Grid2D>)>()
            .without::<&crate::motion::InactiveSceneObject>()
        {
            map.bind_rule_animation_grid(grid.copied().unwrap_or_default());
            map.animation_clock = *self;
            map.advance_animations(scaled_dt, unscaled_dt);
        }
    }
}
impl Tilemap2D {
    /// Record chunks seen by any render camera for the next animation update.
    /// The clock continues to run when the renderer cannot see a chunk.
    pub fn update_animation_visibility(
        &mut self,
        grid: super::Grid2D,
        transform: glam::Mat4,
        cameras: &[glam::Mat4],
    ) {
        self.bind_rule_animation_grid(grid);
        let visible = &mut self.tile_scripts.visible_chunks;
        visible.clear();
        if !self.renderer_enabled || cameras.is_empty() {
            return;
        }
        let chunks: std::collections::BTreeSet<_> = self
            .tile_scripts
            .animations
            .keys()
            .copied()
            .map(super::streaming::chunk)
            .collect();
        for chunk in chunks {
            let origin = chunk.map(|v| v * super::streaming::WIDTH);
            let edge = super::streaming::WIDTH - 1;
            let mut min = glam::Vec2::splat(f32::INFINITY);
            let mut max = glam::Vec2::splat(f32::NEG_INFINITY);
            for [dx, dy] in [[0, 0], [edge, 0], [0, edge], [edge, edge]] {
                for vertex in grid.cell_vertices([origin[0] + dx, origin[1] + dy]) {
                    min = min.min(vertex);
                    max = max.max(vertex);
                }
            }
            if cameras
                .iter()
                .any(|camera| crate::renderer::intersects_clip_rect(*camera * transform, min, max))
            {
                visible.insert(chunk);
            }
        }
    }
    fn advance_animations(&mut self, scaled_dt: f32, unscaled_dt: f32) {
        let visible_chunks = &self.tile_scripts.visible_chunks;
        let clips = self.animations.values_mut().map(|clip| (clip, true)).chain(
            self.tile_scripts
                .animations
                .iter_mut()
                .map(|(&cell, clip)| {
                    (
                        clip,
                        visible_chunks.contains(&super::streaming::chunk(cell)),
                    )
                }),
        );
        for (clip, visible) in clips {
            clip.map_rate = self.animation_frame_rate;
            if clip.flags.contains(TileAnimationFlags::PAUSE)
                || matches!(clip.displayed, ScriptFrame::Finished(_))
            {
                continue;
            }
            let unscaled = clip.flags.contains(TileAnimationFlags::UNSCALED_TIME);
            let time = if clip.flags.contains(TileAnimationFlags::SYNC_ANIMATION) {
                if unscaled {
                    self.animation_clock.unscaled
                } else {
                    self.animation_clock.scaled
                }
            } else {
                clip.time + f64::from(if unscaled { unscaled_dt } else { scaled_dt })
            };
            if clip.set_time(time).is_ok() && visible {
                clip.update_display();
            }
        }
    }
}
pub fn update_tile_animations(world: &mut hecs::World, dt: f32) {
    if !dt.is_finite() || dt <= 0. {
        return;
    }
    for (_, (map, grid)) in world
        .query_mut::<(&mut Tilemap2D, Option<&super::Grid2D>)>()
        .without::<&crate::motion::InactiveSceneObject>()
    {
        map.bind_rule_animation_grid(grid.copied().unwrap_or_default());
        map.animation_clock.scaled += f64::from(dt);
        map.animation_clock.unscaled += f64::from(dt);
        map.advance_animations(dt, dt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn missing_frame_uses_the_base_sprite_and_none_disables_an_authored_clip() -> Result<()> {
        struct Animated(Option<TileAnimation2D>);
        impl super::super::script::TileScript2D for Animated {
            fn get_tile_animation_data(
                &self,
                _: &Tilemap2D,
                _: [i32; 2],
            ) -> Option<TileAnimation2D> {
                self.0.clone()
            }
        }
        let uv = [0., 0., 1., 1.];
        let reference = RuleSprite2D {
            uv,
            binding: TileSpriteBinding2D::Asset([9; 16]),
        };
        let clip = TileAnimation2D::from_sprites(vec![None, Some(reference)], 2.)?;
        let base = Tile2D {
            sprite_binding: TileSpriteBinding2D::None,
            ..Default::default()
        };
        let enabled =
            super::super::script::ScriptedTileAsset2D::load(base, Animated(Some(clip.clone())))?;
        let disabled = super::super::script::ScriptedTileAsset2D::load(base, Animated(None))?;
        let mut map = Tilemap2D::default();
        for (i, asset) in [&enabled, &disabled].into_iter().enumerate() {
            map.bind_tile_script(asset);
            map.set_tile([i as i32, 0], Some(asset.tile()))?;
        }
        map.animations.insert([1, 0], clip);
        map.update_animation_visibility(
            Default::default(),
            glam::Mat4::IDENTITY,
            &[glam::Mat4::IDENTITY],
        );
        assert!(map.rendered_tile(Default::default(), [0, 0]).is_none());
        map.advance_animations(0.25, 0.25);
        assert!(map.rendered_tile(Default::default(), [0, 0]).is_none());
        map.advance_animations(0.25, 0.25);
        assert_eq!(
            map.rendered_tile(Default::default(), [0, 0])
                .unwrap()
                .sprite_binding,
            reference.binding
        );
        assert!(map.cell_animation([1, 0]).is_none());
        map.unbind_tile_script(disabled.id());
        assert_eq!(map.cell_animation([1, 0]).unwrap().frame_count(), 2);
        Ok(())
    }
    #[test]
    fn scripted_animation_visibility_matches_moving_unity_camera() -> Result<()> {
        let mut reference = include_bytes!("testdata/unity_tile_visibility.bin").chunks_exact(2);
        struct Animated;
        impl super::super::script::TileScript2D for Animated {
            fn get_tile_animation_data(
                &self,
                _: &Tilemap2D,
                _: [i32; 2],
            ) -> Option<TileAnimation2D> {
                Some(TileAnimation2D::new(vec![[0., 0., 1., 1.]; 3], 2.).unwrap())
            }
        }
        let layouts = [
            (
                [0, 5, 15, 16, 24, 31, 32, 63, 64, 127, 128, 512],
                [6., 129., 513.],
            ),
            (
                [-65, -64, -33, -32, -1, 31, 63, 95, 127, 159, 191, 511],
                [6., 38., -26.],
            ),
        ];
        for (positions, centers) in layouts {
            let mut map = Tilemap2D::default();
            let asset =
                super::super::script::ScriptedTileAsset2D::load(Tile2D::default(), Animated)?;
            map.bind_tile_script(&asset);
            map.set_tiles(&positions.map(|x| ([x, 0], Some(asset.tile()))))?;
            let grid = super::super::Grid2D {
                cell_size: glam::Vec2::ONE,
                ..Default::default()
            };
            for step in 0..18 {
                if step > 0 {
                    map.advance_animations(0.25, 0.25);
                }
                for x in positions {
                    let row = reference.next().unwrap();
                    let clip = map.cell_animation([x, 0]).unwrap();
                    assert_eq!(
                        (
                            clip.displayed_frame().map_or(-1, |i| i as i8),
                            clip.animation_phase()
                        ),
                        (row[0] as i8, f64::from(row[1] as i8) * 0.5),
                        "step {step}, x={x}"
                    );
                }
                let center = centers[step / 6];
                let camera =
                    glam::Mat4::orthographic_rh(center - 6., center + 6., 0., 1., -10., 10.);
                map.update_animation_visibility(grid, glam::Mat4::IDENTITY, &[camera]);
            }
        }
        assert!(reference.next().is_none());
        Ok(())
    }

    #[test]
    fn scripted_animation_matches_camera_readback_and_phase_in_unity() -> Result<()> {
        // Unity 6000.5.11f1, Direct3D 11. Each tick starts with scaled and unscaled
        // delta seconds (f32 LE), followed by 12 (i8 index, f32 time, u8 color) cells.
        let reference = include_bytes!("testdata/unity_tile_animation.bin");
        let uvs = [[0., 0., 0.25, 1.], [0.25, 0., 0.5, 1.], [0.5, 0., 0.75, 1.]];
        struct Animated(TileAnimation2D);
        impl super::super::script::TileScript2D for Animated {
            fn get_tile_animation_data(
                &self,
                _: &Tilemap2D,
                _: [i32; 2],
            ) -> Option<TileAnimation2D> {
                Some(self.0.clone())
            }
        }
        let mut records = reference.chunks_exact(80);
        for scenario in 0..7 {
            let mut map = Tilemap2D::default();
            if matches!(scenario, 3 | 4 | 6) {
                map.animation_frame_rate = 3.;
            }
            for cell in 0..12 {
                let rate = if scenario == 5 {
                    [4., 8., 12., 16., 20., 40.][cell / 2]
                } else if matches!(scenario, 3 | 4 | 6) {
                    [1., 4.][cell % 2]
                } else if scenario == 1 {
                    2.
                } else {
                    [-2., 2., 0.][cell / 4]
                };
                let phase = if scenario == 5 {
                    0.
                } else if matches!(scenario, 3 | 4 | 6) {
                    0.25
                } else if scenario == 1 {
                    [-3.75, -1.75, -0.75, 0.5, 3.75, 9.25][cell / 2]
                } else {
                    [2.5, -0.5, 1.][cell / 4]
                };
                let mut clip = TileAnimation2D::from_sprites(
                    [
                        Some(uvs[0]),
                        (cell % 2 != 0).then_some(uvs[1]),
                        Some(uvs[2]),
                    ]
                    .map(|uv| {
                        uv.map(|uv| RuleSprite2D {
                            uv,
                            binding: TileSpriteBinding2D::Asset([cell as u8; 16]),
                        })
                    })
                    .to_vec(),
                    rate,
                )?;
                clip.set_animation_phase(phase)?;
                if matches!(scenario, 3 | 4 | 6) {
                    clip.flags = TileAnimationFlags([0, 1, 2, 4, 8, 16][cell / 2]);
                } else if (scenario == 5 && cell % 2 == 1) || (scenario != 5 && cell % 4 >= 2) {
                    clip.flags.add(TileAnimationFlags::LOOP_ONCE);
                }
                let asset = super::super::script::ScriptedTileAsset2D::load(
                    Tile2D {
                        uv: uvs[1],
                        ..Default::default()
                    },
                    Animated(clip),
                )?;
                map.bind_tile_script(&asset);
                map.set_tile([cell as i32, 0], Some(asset.tile()))?;
            }
            map.update_animation_visibility(
                Default::default(),
                glam::Mat4::IDENTITY,
                &[glam::Mat4::IDENTITY],
            );
            let mut world = hecs::World::new();
            let owner = world.spawn((map,));
            let mut clock = TileAnimationClock2D::default();
            for step in 0..18 {
                let tick = records.next().unwrap();
                if step > 0 {
                    clock.advance(
                        &mut world,
                        f32::from_le_bytes(tick[0..4].try_into().unwrap()),
                        f32::from_le_bytes(tick[4..8].try_into().unwrap()),
                    );
                }
                let mut map = world.get::<&mut Tilemap2D>(owner)?;
                if scenario == 4 {
                    map.animation_frame_rate = [-3., 0., 0.5, 3.][(step / 4).min(3)];
                }
                for cell in 0..12 {
                    let p = [cell, 0];
                    if scenario == 6 && matches!(step, 5 | 9) {
                        map.refresh_tile(p);
                    }
                    if scenario == 2 && step == 10 {
                        map.cell_animation_mut(p).unwrap().set_frame(2)?;
                    }
                    let row = &tick[8 + cell as usize * 6..];
                    let clip = map.cell_animation(p).unwrap();
                    let frame = clip.displayed_frame().map_or(-1, |i| i as i8);
                    let uv = map.rendered_tile(Default::default(), p).unwrap().uv;
                    let phase = f64::from(f32::from_le_bytes(row[1..5].try_into().unwrap()));
                    assert_eq!(
                        (frame, uv),
                        (row[0] as i8, uvs[row[5] as usize]),
                        "scenario {scenario}, step {step}, cell {cell}"
                    );
                    assert!(
                        (clip.animation_phase() - phase).abs() < 2e-6,
                        "scenario {scenario}, step {step}, cell {cell}: expected {phase}, got {}",
                        clip.animation_phase()
                    );
                }
            }
        }
        assert!(records.next().is_none());
        Ok(())
    }

    #[test]
    fn signed_animation_speeds_preserve_initial_phase_during_gameplay() -> Result<()> {
        let frames = vec![[0., 0., 0.25, 1.], [0.25, 0., 0.5, 1.], [0.5, 0., 0.75, 1.]];
        let mut world = hecs::World::new();
        let mut map = Tilemap2D::default();
        for (index, rate) in [-2., 0., 0.5, 2.].into_iter().enumerate() {
            for (j, phase) in [-0.5, 0., 0.5].into_iter().enumerate() {
                let mut clip = TileAnimation2D::new(frames.clone(), rate)?;
                clip.set_animation_phase(phase)?;
                map.animations.insert([index as i32, j as i32], clip);
            }
        }
        let owner = world.spawn((map,));
        for step in 0..32 {
            for (index, rate) in [-2., 0., 0.5, 2.].into_iter().enumerate() {
                for (j, phase) in [-0.5, 0., 0.5].into_iter().enumerate() {
                    let tiles = world.get::<&Tilemap2D>(owner)?;
                    let clip = tiles.cell_animation([index as i32, j as i32]).unwrap();
                    assert_eq!(
                        clip.animation_phase(),
                        phase + f64::from(step) * 0.25 * rate
                    );
                }
            }
            update_tile_animations(&mut world, 0.25);
        }
        Ok(())
    }
    #[test]
    fn synced_tiles_join_wall_time_and_update_the_collision_frame() -> Result<()> {
        let mut clock = TileAnimationClock2D::default();
        let mut w = hecs::World::new();
        clock.advance(&mut w, 0., 0.5);
        let mut map = Tilemap2D {
            collider: true,
            ..Default::default()
        };
        map.set_tile([0, 0], Some(Tile2D::default()))?;
        let mut anim = TileAnimation2D::new(vec![[0., 0., 0.5, 1.], [0.5, 0., 1., 1.]], 2.)?;
        for flag in [
            TileAnimationFlags::SYNC_ANIMATION,
            TileAnimationFlags::UNSCALED_TIME,
            TileAnimationFlags::UPDATE_PHYSICS,
        ] {
            anim.flags.add(flag);
        }
        anim.frame_colliders
            .insert(1, super::super::TileCollision2D::None);
        map.animations.insert([0, 0], anim);
        let e = w.spawn((map,));
        clock.advance(&mut w, 0., 0.25);
        let m = w.get::<&Tilemap2D>(e)?;
        assert_eq!(m.animations[&[0, 0]].frame(), 1);
        assert_eq!(
            m.obstacles(Default::default(), Default::default()).count(),
            0
        );
        assert_eq!(m.cell_contours(Default::default()).count(), 0);
        Ok(())
    }
    #[test]
    fn tile_frames_reach_renderer_and_follow_row_edits() -> Result<()> {
        let mut map = Tilemap2D::default();
        map.set_tile([0, 0], Some(Tile2D::default()))?;
        let uv = [[0., 0., 0.5, 1.], [0.5, 0., 1., 1.]];
        map.animations
            .insert([0, 0], TileAnimation2D::new(uv.to_vec(), 4.)?);
        map.insert_cells([0, 0], [1, 0])?;
        let mut w = hecs::World::new();
        let e = w.spawn((map,));
        update_tile_animations(&mut w, 0.25);
        let mut map = w.get::<&mut Tilemap2D>(e)?;
        assert_eq!(
            map.sprites(Default::default(), Default::default())
                .next()
                .unwrap()
                .1
                .uv,
            uv[1]
        );
        let clip = map.animations.get_mut(&[1, 0]).unwrap();
        clip.flags.add(TileAnimationFlags::LOOP_ONCE);
        clip.set_time(5.)?;
        assert_eq!(clip.frame(), 1);
        map.set_tile([1, 0], None)?;
        assert!(map.animations.is_empty());
        Ok(())
    }
}
