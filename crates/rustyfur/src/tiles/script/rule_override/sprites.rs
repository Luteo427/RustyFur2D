use super::{RuleInstance, RuleOverrideTile2D, Tile2D, Tilemap2D};
use crate::tiles::{neighborhood::RuleSprite2D, TileSpriteBinding2D};

pub type RuleSpriteOverridePair2D = (Option<RuleSprite2D>, Option<RuleSprite2D>);

#[derive(Debug, Default)]
pub(super) struct SpriteOverrides {
    pending: Vec<RuleSpriteOverridePair2D>,
    pub(super) applied: Vec<RuleSpriteOverridePair2D>,
}

fn present(sprite: Option<RuleSprite2D>) -> Option<RuleSprite2D> {
    sprite.filter(|s| s.binding != TileSpriteBinding2D::None)
}

fn same(a: Option<RuleSprite2D>, b: Option<RuleSprite2D>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => {
            a.binding == b.binding && (a.binding != TileSpriteBinding2D::Atlas || a.uv == b.uv)
        }
        (None, None) => true,
        _ => false,
    }
}

fn lookup(pairs: &[RuleSpriteOverridePair2D], key: Option<RuleSprite2D>) -> Option<RuleSprite2D> {
    pairs
        .iter()
        .find(|(source, _)| same(*source, key))
        .and_then(|(_, replacement)| present(*replacement))
}

pub(crate) fn tile_sprite(tile: Tile2D) -> Option<RuleSprite2D> {
    present(Some(RuleSprite2D {
        binding: tile.sprite_binding,
        uv: tile.uv,
    }))
}

fn validate_pairs(edits: &[RuleSpriteOverridePair2D]) -> anyhow::Result<()> {
    for &(from, to) in edits {
        for sprite in [present(from), present(to)].into_iter().flatten() {
            anyhow::ensure!(
                Tile2D {
                    uv: sprite.uv,
                    ..Default::default()
                }
                .valid(),
                "Invalid sprite rectangle"
            );
        }
    }
    Ok(())
}

impl RuleOverrideTile2D {
    /// Update the ordered replacement list. Replacing a key keeps its position.
    pub fn apply_sprite_overrides(&self, edits: &[RuleSpriteOverridePair2D]) -> anyhow::Result<()> {
        validate_pairs(edits)?;
        let mut state = self.sprites.write().unwrap();
        for &(from, to) in edits {
            let from = present(from);
            let existing = state.pending.iter().position(|(key, _)| same(*key, from));
            match (existing, present(to)) {
                (Some(i), Some(sprite)) => state.pending[i].1 = Some(sprite),
                (None, Some(sprite)) => state.pending.push((from, Some(sprite))),
                (Some(_), None) => {
                    state.pending.retain(|(key, _)| !same(*key, from));
                }
                (None, None) => {}
            }
        }
        Ok(())
    }

    /// Authored entries in insertion order, suitable for saving and restoring on reload.
    pub fn authored_sprite_overrides(&self) -> Vec<RuleSpriteOverridePair2D> {
        self.sprites.read().unwrap().pending.clone()
    }

    /// Replace the serialized list verbatim, retaining duplicate keys and null values.
    /// Indexer-style edits and lookups subsequently use the first matching entry.
    pub fn set_authored_sprite_overrides(
        &self,
        pairs: &[RuleSpriteOverridePair2D],
    ) -> anyhow::Result<()> {
        validate_pairs(pairs)?;
        let pairs = pairs
            .iter()
            .map(|&(key, value)| (present(key), present(value)))
            .collect();
        self.sprites.write().unwrap().pending = pairs;
        Ok(())
    }

    /// The prefix contains referenced source sprites in declaration order.
    /// Unreferenced keys follow in the order they were assigned.
    pub fn get_sprite_overrides(
        &self,
        map: &Tilemap2D,
        output: &mut Vec<RuleSpriteOverridePair2D>,
    ) -> usize {
        output.clear();
        let state = self.sprites.read().unwrap();
        let mut add = |sprite| {
            if let Some(key) = present(sprite) {
                if !output.iter().any(|(s, _)| same(*s, Some(key))) {
                    output.push((Some(key), lookup(&state.pending, Some(key))));
                }
            }
        };
        if let Some(source) = self.source_tile() {
            add(tile_sprite(source));
            if let Some((id, rules)) = source
                .rule
                .and_then(|id| map.rules.get(&id).map(|rules| (id, rules)))
            {
                for (i, rule) in rules.iter().enumerate() {
                    if let Some(animation) = map.neighborhoods.get(&(id, i)).and_then(|n| n.animation.as_ref()) {
                        for &frame in &animation.frames { add(frame); }
                        continue;
                    }
                    let sprites = map
                        .neighborhoods
                        .get(&(id, i))
                        .map(|n| n.random_sprites.as_slice())
                        .unwrap_or_default();
                    if sprites.is_empty() && map.neighborhoods.get(&(id, i)).is_none_or(|n| n.sprite_mode.is_none()) {
                        add(tile_sprite(rule.variant));
                    } else {
                        for &sprite in sprites {
                            add(Some(sprite));
                        }
                    }
                }
            }
        }
        let valid_count = output.len();
        for &(key, target) in &state.pending {
            if !output.iter().any(|(s, _)| same(*s, key)) {
                output.push((key, target));
            }
        }
        valid_count
    }

    /// Apply the pending replacements to the shared instance, as RuleOverrideTile.Override does.
    pub fn commit_sprite_overrides(&self) {
        if self.source_tile().is_some() {
            let mut state = self.sprites.write().unwrap();
            state.applied = state.pending.clone();
        }
    }

    pub fn clear_source(&mut self) {
        match &mut self.instance {
            Some(RuleInstance::Builtin { attached, .. }) => *attached = false,
            Some(RuleInstance::Script { source, .. }) => *source = None,
            None => {}
        }
    }

    pub(crate) fn instance_sprite(&self, sprite: Option<RuleSprite2D>) -> Option<RuleSprite2D> {
        let source = present(sprite);
        lookup(&self.sprites.read().unwrap().applied, source).or(source)
    }

    pub(crate) fn apply_instance_sprite(&self, tile: &mut Tile2D) {
        if let Some(sprite) = self.instance_sprite(tile_sprite(*tile)) {
            tile.sprite_binding = sprite.binding;
            tile.uv = sprite.uv;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::{neighborhood::TileNeighborhood2D, TileAnimation2D, TileRule2D};

    fn sprite(label: u8) -> RuleSprite2D {
        RuleSprite2D {
            binding: TileSpriteBinding2D::Asset([label; 16]),
            uv: [0., 0., 1., 1.],
        }
    }

    fn label(s: Option<RuleSprite2D>) -> String {
        match s.map(|s| s.binding) {
            Some(TileSpriteBinding2D::Asset(id)) => char::from(id[0]).to_string(),
            _ => "null".into(),
        }
    }

    #[test]
    fn override_list_preserves_unity_sprite_identity_order_and_commit_timing() -> anyhow::Result<()>
    {
        let [a, b, c, d, e] = [b'A', b'B', b'C', b'D', b'E'].map(|id| Some(sprite(id)));
        let source = Tile2D {
            rule: Some(1),
            sprite_binding: sprite(b'C').binding,
            ..Default::default()
        }
        .with_new_asset_id()?;
        let mut rule = RuleOverrideTile2D::from_rule(source)?;
        let mut map = Tilemap2D::default();
        map.rules.insert(
            1,
            vec![TileRule2D {
                requires: 0,
                excludes: 0,
                variant: source,
            }],
        );
        let missing = RuleSprite2D {
            binding: TileSpriteBinding2D::None,
            uv: [0.; 4],
        };
        map.neighborhoods.insert(
            (1, 0),
            TileNeighborhood2D {
                random_sprites: vec![sprite(b'B'), missing, sprite(b'C'), sprite(b'A')],
                ..Default::default()
            },
        );
        let mut out = vec![(e, e)];
        let mut lines = vec![];
        let mut dump = |rule: &RuleOverrideTile2D| {
            let count = rule.get_sprite_overrides(&map, &mut out);
            let pairs = out
                .iter()
                .map(|(key, value)| format!("{}={}", label(*key), label(*value)))
                .collect::<Vec<_>>()
                .join(",");
            lines.push(format!(
                "{count} {pairs} instance={}",
                label(tile_sprite(rule.instance_tile().unwrap()))
            ));
        };
        dump(&rule);
        rule.apply_sprite_overrides(&[(e, a), (None, c), (c, b), (e, d), (d, e)])?;
        dump(&rule);
        rule.commit_sprite_overrides();
        dump(&rule);
        rule.apply_sprite_overrides(&[(e, None), (e, b), (None, None)])?;
        dump(&rule);
        rule.clear_source();
        dump(&rule);
        let reference = include_str!("../../testdata/unity_rule_sprite_override_list.txt");
        assert_eq!(lines, reference.lines().take(5).collect::<Vec<_>>());
        Ok(())
    }

    #[test]
    fn serialized_sprite_pairs_preserve_duplicate_keys_and_null_targets() -> anyhow::Result<()> {
        let [a, b, c] = [b'A', b'B', b'C'].map(|name| Some(sprite(name)));
        let rule = RuleOverrideTile2D::default();
        let input = [(a, None), (a, b), (None, c)];
        rule.set_authored_sprite_overrides(&input)?;
        let saved = ron::to_string(&rule.authored_sprite_overrides())?;
        let restored: Vec<RuleSpriteOverridePair2D> = ron::from_str(&saved)?;
        assert_eq!(restored, input);
        let snapshot = || {
            rule.authored_sprite_overrides()
                .into_iter()
                .map(|(key, target)| format!("{}={}", label(key), label(target)))
                .collect::<Vec<_>>()
                .join(",")
        };
        let mut snapshots = vec![snapshot()];
        let mut out = vec![];
        assert_eq!(
            rule.get_sprite_overrides(&Tilemap2D::default(), &mut out),
            0
        );
        assert_eq!(out, [(a, None), (None, c)]);
        rule.apply_sprite_overrides(&[(a, c)])?;
        assert_eq!(
            rule.authored_sprite_overrides(),
            [(a, c), (a, b), (None, c)]
        );
        snapshots.push(snapshot());
        rule.apply_sprite_overrides(&[(a, None)])?;
        snapshots.push(snapshot());
        assert_eq!(
            snapshots,
            include_str!("../../testdata/unity_rule_sprite_raw_list.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[test]
    fn script_generated_sprites_are_independent_of_authored_overrides() -> anyhow::Result<()> {
        use crate::tiles::script::{ScriptedTileAsset2D, TileScript2D, TileVisualData2D};

        #[derive(Clone)]
        struct EmitSprite(RuleSprite2D);
        impl TileScript2D for EmitSprite {
            fn get_tile_data(&self, _: &Tilemap2D, _: [i32; 2], data: &mut TileVisualData2D) {
                data.uv = self.0.uv;
                data.sprite_binding = self.0.binding;
            }
        }

        let [a, b, e] = [b'A', b'B', b'E'].map(sprite);
        let tile = Tile2D {
            uv: a.uv,
            sprite_binding: a.binding,
            ..Default::default()
        };
        let source = ScriptedTileAsset2D::load(tile, EmitSprite(e))?;
        let rule = RuleOverrideTile2D::from_script::<EmitSprite>(&source)?;
        rule.apply_sprite_overrides(&[(Some(a), Some(b)), (Some(e), Some(b))])?;
        rule.commit_sprite_overrides();
        assert_eq!(rule.instance_tile().unwrap().sprite_binding, b.binding);
        let asset = rule.into_asset()?;
        let mut map = Tilemap2D::default();
        map.bind_tile_script(&asset);
        map.set_tile([1, 2], Some(asset.tile()))?;
        assert_eq!(map.get_sprite(Default::default(), [1, 2]), Some(e));
        Ok(())
    }

    #[test]
    fn committed_sprite_pairs_are_scoped_to_the_instance_and_sampled_once() -> anyhow::Result<()> {
        let [a, b, c] = [b'A', b'B', b'C'].map(sprite);
        let source = Tile2D {
            rule: Some(1),
            sprite_binding: a.binding,
            uv: a.uv,
            ..Default::default()
        }
        .with_new_asset_id()?;
        let rule = RuleOverrideTile2D::from_rule(source)?;
        let asset = rule.clone().into_asset()?;
        let mut map = Tilemap2D::default();
        map.bind_tile_script(&asset);
        map.set_tile([0, 0], Some(asset.tile()))?;
        map.set_tile([1, 0], Some(source))?;
        rule.apply_sprite_overrides(&[(Some(a), Some(b)), (Some(b), Some(c)), (None, Some(a))])?;
        assert_eq!(map.get_sprite(Default::default(), [0, 0]), Some(a));
        rule.commit_sprite_overrides();
        assert_eq!(map.get_sprite(Default::default(), [0, 0]), Some(b));
        assert_eq!(map.get_sprite(Default::default(), [1, 0]), Some(a));
        map.animations.insert(
            [0, 0],
            TileAnimation2D::from_sprites(vec![Some(a), Some(b), None], 3.)?,
        );
        map.refresh_tile([0, 0]);
        let clip = map.rendered_animation([0, 0]).unwrap();
        assert_eq!(
            (0..3).map(|i| clip.frame_sprite(i)).collect::<Vec<_>>(),
            [Some(b), Some(c), Some(a)]
        );
        use crate::components::PolygonCollider2D;
        use crate::tiles::TileAnimationFlags;
        let shape = PolygonCollider2D {
            points: vec![glam::Vec2::ZERO, glam::Vec2::X, glam::Vec2::Y],
            ..Default::default()
        };
        map.set_sprite_physics(c, vec![shape.clone()])?;
        let playing = map.cell_animation_mut([0, 0]).unwrap();
        playing.flags = TileAnimationFlags::UPDATE_PHYSICS;
        playing.set_frame(1)?;
        assert_eq!(map.get_sprite(Default::default(), [0, 0]), Some(c));
        assert_eq!(
            map.sprite_collider_paths(Default::default(), [0, 0])
                .as_ref(),
            &[shape]
        );
        map.cell_animation_mut([0, 0]).unwrap().set_frame(2)?;
        assert_eq!(map.get_sprite(Default::default(), [0, 0]), Some(a));
        let saved = ron::to_string(&rule.authored_sprite_overrides())?;
        let restored = RuleOverrideTile2D::from_rule(source)?;
        let edits: Vec<RuleSpriteOverridePair2D> = ron::from_str(&saved)?;
        restored.apply_sprite_overrides(&edits)?;
        assert_eq!(
            restored.authored_sprite_overrides(),
            rule.authored_sprite_overrides()
        );
        let mut moved_a = a;
        moved_a.uv = [0.25, 0., 0.75, 1.];
        rule.apply_sprite_overrides(&[(Some(moved_a), None)])?;
        rule.commit_sprite_overrides();
        assert_eq!(rule.instance_sprite(Some(moved_a)), Some(moved_a));
        Ok(())
    }
}
