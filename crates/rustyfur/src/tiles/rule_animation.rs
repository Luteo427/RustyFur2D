use super::{
    neighborhood::RuleSprite2D, Grid2D, Tile2D, TileAnimation2D, TileAnimationFlags, Tilemap2D,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RuleAnimation2D {
    pub frames: Vec<Option<RuleSprite2D>>,
    pub min_speed: f32,
    pub max_speed: f32,
}

/// Fields supplied by the caller survive a query unless the matched rule writes them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RuleAnimationData2D {
    pub frames: Option<Vec<Option<RuleSprite2D>>>,
    pub speed: f32,
    pub start_time: f32,
    pub flags: TileAnimationFlags,
}

impl RuleAnimation2D {
    pub(super) fn valid(&self) -> bool {
        self.min_speed.is_finite()
            && self.max_speed.is_finite()
            && self.frames.len() <= 65536
            && self.frames.iter().flatten().all(|s| {
                Tile2D {
                    uv: s.uv,
                    ..Default::default()
                }
                .valid()
            })
    }

    fn write_data(&self, data: &mut RuleAnimationData2D) {
        data.frames = Some(self.frames.clone());
        data.speed = self.sample_speed();
    }

    pub(super) fn sample_speed(&self) -> f32 {
        sample_speed(self.min_speed, self.max_speed)
    }
}

/// Shared random sequence for tile animations. Saving the four words permits exact replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TileAnimationRandom2D {
    pub words: [u32; 4],
}

impl TileAnimationRandom2D {
    pub fn from_seed(seed: i32) -> Self {
        let mut words = [seed as u32; 4];
        for i in 1..4 {
            words[i] = words[i - 1].wrapping_mul(1_812_433_253).wrapping_add(1);
        }
        Self { words }
    }

    pub fn range(&mut self, min: f32, max: f32) -> f32 {
        let [x, y, z, w] = self.words;
        let t = x ^ (x << 11);
        let next = w ^ (w >> 19) ^ t ^ (t >> 8);
        self.words = [y, z, w, next];
        let weight = (next & 0x7f_ffff) as f32 / 8_388_607.;
        min * weight + max * (1. - weight)
    }

    pub fn replace_shared(self) -> Self {
        std::mem::replace(&mut *shared_random().lock().unwrap(), self)
    }

    pub fn shared_state() -> Self {
        *shared_random().lock().unwrap()
    }
}

fn shared_random() -> &'static std::sync::Mutex<TileAnimationRandom2D> {
    static RNG: std::sync::OnceLock<std::sync::Mutex<TileAnimationRandom2D>> =
        std::sync::OnceLock::new();
    RNG.get_or_init(|| {
        use std::hash::BuildHasher;
        let seed = std::collections::hash_map::RandomState::new().hash_one("tile animation") as i32;
        std::sync::Mutex::new(TileAnimationRandom2D::from_seed(seed))
    })
}

pub(super) fn sample_speed(min: f32, max: f32) -> f32 {
    shared_random().lock().unwrap().range(min, max)
}

impl Tilemap2D {
    pub(super) fn selected_animation(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        id: u16,
    ) -> Option<(usize, &RuleAnimation2D)> {
        let animation = |index| {
            self.neighborhoods
                .get(&(id, index))
                .and_then(|n| n.animation.as_ref())
        };
        let (index, _) = self.matched_rule_where(grid, cell, id, |i| animation(i).is_some())?;
        Some((index, animation(index)?))
    }

    pub fn rule_animation_data(
        &self,
        grid: Grid2D,
        cell: [i32; 2],
        id: u16,
        data: &mut RuleAnimationData2D,
    ) -> bool {
        let Some((_, rule)) = self.selected_animation(grid, cell, id) else {
            return false;
        };
        rule.write_data(data);
        true
    }

    /// Override RuleMatches while retaining the native order and shared transform argument.
    pub fn rule_animation_data_with_matcher(
        &self,
        id: u16,
        data: &mut RuleAnimationData2D,
        mut matches: impl FnMut(&super::TileRule2D, &mut glam::Affine2) -> bool,
    ) -> bool {
        let Some(rules) = self.rules.get(&id) else {
            return false;
        };
        let mut transform = glam::Affine2::IDENTITY;
        for (index, rule) in rules.iter().enumerate() {
            if let Some(animation) = self
                .neighborhoods
                .get(&(id, index))
                .and_then(|n| n.animation.as_ref())
            {
                if matches(rule, &mut transform) {
                    animation.write_data(data);
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn refresh_rule_animation(&mut self, cell: [i32; 2], force: bool) {
        if self
            .get_tile(cell)
            .is_some_and(|tile| self.has_script_for(tile))
        {
            self.tile_scripts.selected_animations.remove(&cell);
            return;
        }
        let grid = self.tile_scripts.rule_grid.unwrap_or_default();
        let choice = self
            .get_tile(cell)
            .and_then(|tile| tile.rule)
            .and_then(|id| {
                self.selected_animation(grid, cell, id)
                    .map(|(i, rule)| ((id, i), rule))
            });
        if let Some((key, rule)) = choice {
            if !force && self.tile_scripts.selected_animations.get(&cell) == Some(&key) {
                return;
            }
            let clip = TileAnimation2D::from_sprites(rule.frames.clone(), rule.sample_speed());
            self.tile_scripts.selected_animations.insert(cell, key);
            if let Ok(mut clip) = clip {
                clip.begin_script_playback(self.animation_frame_rate, self.animation_clock);
                self.tile_scripts.animations.insert(cell, clip);
            } else {
                self.tile_scripts.animations.remove(&cell);
            }
        } else if self
            .tile_scripts
            .selected_animations
            .remove(&cell)
            .is_some()
        {
            self.tile_scripts.animations.remove(&cell);
        }
    }

    /// Limit refreshes to rules that read the edited cell under an allowed symmetry.
    pub(super) fn notify_rule_animation_neighbors(
        &self,
        cell: [i32; 2],
        mark: &mut dyn FnMut([i32; 2]),
    ) {
        use std::collections::BTreeSet;
        let grid = self.tile_scripts.rule_grid.unwrap_or_default();
        let mut candidates = BTreeSet::new();
        for (&(id, _), pattern) in &self.neighborhoods {
            if pattern.animation.is_none() {
                continue;
            }
            if pattern.use_rule_masks {
                for &[x, y] in grid.rule_mask_offsets() {
                    candidates.insert((id, [cell[0].wrapping_sub(x), cell[1].wrapping_sub(y)]));
                }
            } else {
                let pos = glam::IVec3::new(cell[0], cell[1], 0);
                for delta in pattern.matching_neighbor_offsets() {
                    let offset = glam::IVec3::from_array(delta);
                    // Solve offset(origin, delta) == pos, including odd hex rows.
                    let y = pos.y.wrapping_sub(offset.y);
                    let parity = i32::from(
                        pattern.grid != super::neighborhood::RuleGrid::Square
                            && (y & offset.y & 1) != 0,
                    );
                    if offset.z == 0 {
                        candidates
                            .insert((id, [pos.x.wrapping_sub(offset.x).wrapping_sub(parity), y]));
                    }
                }
            }
        }
        for (id, other) in candidates {
            let Some(tile) = self.get_tile(other).filter(|tile| tile.rule == Some(id)) else {
                continue;
            };
            if self.has_script_for(tile) && self.builtin_sprite_override(other).is_none() {
                continue;
            }
            let selected = self
                .selected_animation(grid, other, id)
                .map(|(index, _)| (id, index));
            if selected != self.tile_scripts.selected_animations.get(&other).copied() {
                mark(other);
            }
        }
    }
    pub(super) fn refresh_rule_animation_neighbors(&mut self) {
        let cells: Vec<_> = self
            .cells
            .iter()
            .filter(|(_, t)| t.rule.is_some())
            .map(|(&cell, _)| cell)
            .collect();
        for cell in cells {
            self.refresh_rule_animation(cell, false);
        }
    }

    pub(super) fn bind_rule_animation_grid(&mut self, grid: Grid2D) {
        if self.tile_scripts.rule_grid == Some(grid) {
            return;
        }
        self.tile_scripts.rule_grid = Some(grid);
        if self.neighborhoods.values().any(|n| n.animation.is_some()) {
            self.refresh_rule_animation_neighbors();
            let wrappers: Vec<_> = self
                .cells
                .keys()
                .copied()
                .filter(|&p| self.builtin_sprite_override(p).is_some())
                .collect();
            self.refresh_tiles(&wrappers);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::{neighborhood::TileNeighborhood2D, TileRule2D, TileSpriteBinding2D};
    fn assert_five_fps(speed: f32) {
        // Both float encodings occurred in Unity for Random.Range(5f, 5f).
        assert!(matches!(speed.to_bits(), 0x40a00000 | 0x40a00001), "{speed}");
    }

    #[test]
    fn animation_speed_and_random_state_match_unity_for_128_seeds() {
        for row in include_str!("testdata/unity_rule_animation_speed_bits.txt").lines() {
            let mut fields = row.split_whitespace();
            let seed = fields.next().unwrap().parse().unwrap();
            let mut random = TileAnimationRandom2D::from_seed(seed);
            for (min, max) in [(-2., 3.), (3., -2.), (2., 2.), (-1., 4.)] {
                let speed = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
                let state = u32::from_str_radix(fields.next().unwrap(), 16).unwrap();
                assert_eq!(random.range(min, max).to_bits(), speed, "seed {seed}");
                assert_eq!(random.words[3], state, "seed {seed}");
            }
            assert!(fields.next().is_none());
        }
    }

    fn rule_map() -> Tilemap2D {
        let mut map = Tilemap2D::default();
        let sprite = RuleSprite2D {
            uv: [0., 0., 1., 1.],
            binding: TileSpriteBinding2D::Asset([1; 16]),
        };
        for i in 0..4 {
            map.rules.entry(1).or_default().push(TileRule2D {
                variant: Tile2D::default(),
                requires: if i == 1 { 1 } else { 0 },
                excludes: 0,
            });
            if i != 0 {
                map.neighborhoods.insert(
                    (1, i),
                    TileNeighborhood2D {
                        use_rule_masks: true,
                        animation: Some(RuleAnimation2D {
                            frames: vec![Some(sprite), None, Some(sprite)],
                            min_speed: 2.,
                            max_speed: 2.,
                        }),
                        ..Default::default()
                    },
                );
            }
        }
        map
    }
    #[test]
    fn native_animation_query_visits_only_animation_candidates_and_preserves_fields() {
        let mut map = rule_map();
        let mut lines = vec![];
        for case in 0..3 {
            if case == 2 {
                map.neighborhoods
                    .get_mut(&(1, 2))
                    .unwrap()
                    .animation
                    .as_mut()
                    .unwrap()
                    .frames
                    .clear();
            }
            let mut out = RuleAnimationData2D {
                speed: 7.,
                start_time: 3.,
                flags: TileAnimationFlags::PAUSE,
                ..Default::default()
            };
            let mut visited = vec![];
            let found = map.rule_animation_data_with_matcher(1, &mut out, |rule, matrix| {
                let i = map.rules[&1]
                    .iter()
                    .position(|r| std::ptr::eq(r, rule))
                    .unwrap();
                assert_eq!(matrix.translation.x, visited.len() as f32);
                matrix.translation.x += 1.;
                visited.push(i.to_string());
                case != 1 && i == 2
            });
            let frames = out
                .frames
                .as_ref()
                .map(|frames| {
                    frames
                        .iter()
                        .map(|f| if f.is_some() { "A" } else { "null" })
                        .collect::<Vec<_>>()
                        .join(",")
                })
                .unwrap_or_else(|| "unset".to_owned());
            assert_eq!(out.flags, TileAnimationFlags::PAUSE);
            lines.push(format!(
                "{} [{}] [{}] speed={} start={}",
                if found { "True" } else { "False" },
                visited.join(","),
                frames,
                out.speed,
                out.start_time
            ));
        }
        assert_eq!(
            lines,
            include_str!("testdata/unity_rule_animation_query.txt")
                .lines()
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn animated_hex_rule_refreshes_an_offset_cell_across_the_chunk_boundary() -> anyhow::Result<()>
    {
        use super::super::neighborhood::{NeighborKind, RuleGrid};
        let mut map = rule_map();
        let source = Tile2D {
            rule: Some(1),
            ..Default::default()
        }
        .with_new_asset_id()?;
        let grid = Grid2D {
            layout: super::super::GridLayout2D::Hexagon,
            ..Default::default()
        };
        let candidate = [-1, -1];
        let offset = glam::IVec3::new(35, 3, 0);
        let other = RuleGrid::HexPointTop.offset(glam::IVec3::new(-1, -1, 0), offset);
        let neighbor = [other.x, other.y];
        let pattern = map.neighborhoods.get_mut(&(1, 1)).unwrap();
        pattern.grid = RuleGrid::HexPointTop;
        pattern.use_rule_masks = false;
        pattern.neighbors = vec![(offset, NeighborKind::This)];
        let clip = pattern.animation.as_mut().unwrap();
        clip.min_speed = 5.;
        clip.max_speed = 5.;
        map.bind_rule_animation_grid(grid);
        map.set_tile(candidate, Some(source))?;
        assert_eq!(
            map.cell_animation(candidate).unwrap().frames_per_second(),
            2.
        );
        map.set_tile(neighbor, Some(source))?;
        assert_five_fps(map.cell_animation(candidate).unwrap().frames_per_second());
        map.set_tile(neighbor, None)?;
        assert_eq!(
            map.cell_animation(candidate).unwrap().frames_per_second(),
            2.
        );
        Ok(())
    }

    #[test]
    fn static_rule_cells_and_override_instances_play_the_selected_animation() -> anyhow::Result<()>
    {
        use crate::tiles::script::RuleOverrideTile2D;
        let mut map = rule_map();
        let source = Tile2D {
            rule: Some(1),
            ..Default::default()
        }
        .with_new_asset_id()?;
        let instance = RuleOverrideTile2D::from_rule(source)?.into_asset()?;
        for (i, speed) in [(1, 5.), (2, 2.)] {
            let rule = map
                .neighborhoods
                .get_mut(&(1, i))
                .unwrap()
                .animation
                .as_mut()
                .unwrap();
            rule.min_speed = speed;
            rule.max_speed = speed;
        }
        map.bind_tile_script(&instance);
        map.set_tile([3, 1], Some(instance.tile()))?;
        map.set_tile([0, 0], Some(source))?;
        assert_eq!(map.cell_animation([0, 0]).unwrap().frames_per_second(), 2.);
        map.set_tile([1, 0], Some(source))?;
        assert_five_fps(map.cell_animation([0, 0]).unwrap().frames_per_second());
        assert_eq!(map.cell_animation([3, 1]).unwrap().frames_per_second(), 2.);
        map.set_tile([4, 1], Some(source))?;
        assert_five_fps(map.cell_animation([3, 1]).unwrap().frames_per_second());
        map.set_tile([4, 1], None)?;
        assert_eq!(map.cell_animation([3, 1]).unwrap().frames_per_second(), 2.);
        map.set_tile([1, 0], None)?;
        assert_eq!(map.cell_animation([0, 0]).unwrap().frames_per_second(), 2.);
        let saved = ron::to_string(&map)?;
        let restored: Tilemap2D = ron::from_str(&saved)?;
        let mut world = hecs::World::new();
        let entity = world.spawn((restored, Grid2D::default()));
        super::super::update_tile_animations(&mut world, 0.6);
        assert!(
            world
                .get::<&Tilemap2D>(entity)?
                .cell_animation([0, 0])
                .unwrap()
                .time()
                > 0.5
        );
        Ok(())
    }
}
