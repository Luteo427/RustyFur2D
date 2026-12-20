//! Ordered RuleTile assets. Output IDs survive movement in the source list.
use super::{
    neighborhood::{RandomRuleTransform2D, RuleSprite2D, RuleSpriteMode2D, TileNeighborhood2D},
    *,
};
use anyhow::{Result, ensure};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TilingRuleOutput2D {
    pub id: i32,
    pub tile: Tile2D,
    pub prefab: Option<String>,
    pub sprites: Vec<RuleSprite2D>,
    pub mode: Option<RuleSpriteMode2D>,
    pub animation: Option<RuleAnimation2D>,
    pub random_transform: Option<RandomRuleTransform2D>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TilingRule2D {
    pub requires: u8,
    pub excludes: u8,
    pub neighborhood: TileNeighborhood2D,
    pub output: TilingRuleOutput2D,
}
impl TilingRule2D {
    pub fn new(id: i32) -> Self {
        Self {
            requires: 0,
            excludes: 0,
            neighborhood: TileNeighborhood2D {
                use_rule_masks: true,
                ..Default::default()
            },
            output: TilingRuleOutput2D {
                id,
                ..Default::default()
            },
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RuleTileAsset2D {
    pub default_tile: Tile2D,
    pub default_prefab: Option<String>,
    pub rules: Vec<TilingRule2D>,
}
impl RuleTileAsset2D {
    /// IDs are authored separately from the map's positional rule indices.
    pub fn from_map(map: &Tilemap2D, source: Tile2D, ids: &[i32]) -> Result<Self> {
        let id = source
            .rule
            .ok_or_else(|| anyhow::anyhow!("Expected a rule tile"))?;
        let rules = map.rules.get(&id).map(Vec::as_slice).unwrap_or_default();
        ensure!(rules.len() == ids.len(), "Expected one ID per source rule");
        let mut asset = Self {
            default_tile: source,
            default_prefab: map.tile_prefabs.get(&source.identity()).cloned(),
            rules: Vec::new(),
        };
        for (i, (rule, &key)) in rules.iter().zip(ids).enumerate() {
            let mut n =
                map.neighborhoods
                    .get(&(id, i))
                    .cloned()
                    .unwrap_or_else(|| TileNeighborhood2D {
                        use_rule_masks: true,
                        ..Default::default()
                    });
            let output = TilingRuleOutput2D {
                id: key,
                tile: rule.variant,
                prefab: map.tile_prefabs.get(&rule.variant.identity()).cloned(),
                sprites: std::mem::take(&mut n.random_sprites),
                mode: n.sprite_mode.take(),
                animation: n.animation.take(),
                random_transform: n.random_transform.take(),
            };
            asset.rules.push(TilingRule2D {
                requires: rule.requires,
                excludes: rule.excludes,
                neighborhood: n,
                output,
            });
        }
        Ok(asset)
    }
    /// Install under a fresh rule number. The new tile and all output assets are independent.
    pub fn install(&self, map: &mut Tilemap2D, id: u16) -> Result<Tile2D> {
        ensure!(
            id != 0
                && !map.rules.contains_key(&id)
                && !map.neighborhoods.keys().any(|k| k.0 == id)
                && !map.overrides.rules().any(|((k, _), _)| k == id)
                && !map.cells.values().any(|t| t.rule == Some(id)),
            "Rule number already in use or invalid"
        );
        let mut draft = Tilemap2D::default();
        let mut tile = self.default_tile.with_new_asset_id()?;
        tile.rule = Some(id);
        ensure!(tile.valid(), "Invalid rule default");
        if let Some(path) = &self.default_prefab {
            draft.tile_prefabs.insert(tile.identity(), path.clone());
        }
        let mut rules = Vec::new();
        for (i, rule) in self.rules.iter().enumerate() {
            let o = &rule.output;
            let variant = o.tile.with_new_asset_id()?;
            if let Some(path) = &o.prefab {
                draft.tile_prefabs.insert(variant.identity(), path.clone());
            }
            rules.push(TileRule2D {
                requires: rule.requires,
                excludes: rule.excludes,
                variant,
            });
            let n = TileNeighborhood2D {
                random_sprites: o.sprites.clone(),
                sprite_mode: o.mode,
                animation: o.animation.clone(),
                random_transform: o.random_transform,
                ..rule.neighborhood.clone()
            };
            draft.neighborhoods.insert((id, i), n);
        }
        draft.rules.insert(id, rules);
        draft.validate()?;
        map.rules.extend(draft.rules);
        map.tile_prefabs.extend(draft.tile_prefabs);
        map.neighborhoods.extend(draft.neighborhoods);
        Ok(tile)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdvancedRuleOverrideTile2D {
    pub source: Option<RuleTileAsset2D>,
    pub default_tile: Tile2D,
    pub default_prefab: Option<String>,
    pub overrides: Vec<TilingRuleOutput2D>,
    pub instance: Option<RuleTileAsset2D>,
}
impl AdvancedRuleOverrideTile2D {
    pub fn new(source: RuleTileAsset2D) -> Self {
        Self {
            default_tile: source.default_tile,
            default_prefab: source.default_prefab.clone(),
            instance: Some(source.clone()),
            source: Some(source),
            overrides: Vec::new(),
        }
    }
    pub fn get(&self, id: i32) -> Option<&TilingRuleOutput2D> {
        self.overrides.iter().find(|r| r.id == id)
    }
    /// As in Tilemap Extras 8.0.3 the last matching entry is removed, whereas
    /// lookup uses the first match. A replacement keeps its own serialized ID.
    pub fn apply_overrides(&mut self, edits: &[(TilingRule2D, Option<TilingRuleOutput2D>)]) {
        for (rule, value) in edits {
            if let Some(i) = self.overrides.iter().rposition(|r| r.id == rule.output.id) {
                self.overrides.remove(i);
            }
            if let Some(v) = value {
                self.overrides.push(v.clone());
            }
        }
    }
    pub fn get_overrides(
        &self,
        out: &mut Vec<(TilingRule2D, Option<TilingRuleOutput2D>)>,
    ) -> usize {
        out.clear();
        if let Some(source) = &self.source {
            for rule in &source.rules {
                out.push((rule.clone(), self.get(rule.output.id).cloned()));
            }
        }
        let valid = out.len();
        for value in &self.overrides {
            if !out.iter().any(|(rule, _)| rule.output.id == value.id) {
                out.push((TilingRule2D::new(value.id), Some(value.clone())));
            }
        }
        valid
    }
    pub fn override_tile(&mut self) -> bool {
        let (Some(source), Some(instance)) = (&self.source, &mut self.instance) else {
            return false;
        };
        instance.clone_from(source);
        instance.default_tile.sprite_binding = self.default_tile.sprite_binding;
        instance.default_tile.uv = self.default_tile.uv;
        instance.default_tile.collider_type = self.default_tile.collider_type;
        instance.default_prefab.clone_from(&self.default_prefab);
        for rule in &mut instance.rules {
            if let Some(output) = self.overrides.iter().find(|o| o.id == rule.output.id) {
                rule.output.clone_from(output);
            }
        }
        true
    }
}

impl script::RuleOverrideTile2D {
    /// Materialize an independent snapshot for installation or use as another override's source.
    pub fn override_asset(&mut self, source: &RuleTileAsset2D) -> Result<Option<RuleTileAsset2D>> {
        if !self.override_tile()? {
            return Ok(None);
        }
        let mut asset = source.clone();
        self.apply_instance_sprite(&mut asset.default_tile);
        asset.default_prefab = self.instance_prefab(asset.default_prefab);
        for rule in &mut asset.rules {
            let o = &mut rule.output;
            self.apply_instance_sprite(&mut o.tile);
            o.prefab = self.instance_prefab(o.prefab.take());
            for sprite in &mut o.sprites {
                if let Some(new) = self.instance_sprite(Some(*sprite)) {
                    *sprite = new;
                }
            }
            if let Some(animation) = &mut o.animation {
                for frame in &mut animation.frames {
                    *frame = self.instance_sprite(*frame);
                }
            }
        }
        Ok(Some(asset))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sprite(i: u8) -> RuleSprite2D {
        RuleSprite2D {
            binding: TileSpriteBinding2D::Asset([i; 16]),
            uv: [0., 0., 1., 1.],
        }
    }
    #[test]
    fn authored_ids_survive_duplicate_edits_and_reordering() -> Result<()> {
        let a = TilingRule2D::new(9);
        let b = TilingRule2D::new(-1);
        let mut adv = AdvancedRuleOverrideTile2D::new(RuleTileAsset2D {
            rules: vec![a.clone(), b.clone()],
            ..Default::default()
        });
        let mut value = a.output.clone();
        value.sprites = vec![sprite(1)];
        adv.overrides.push(value.clone());
        value.sprites = vec![sprite(2)];
        adv.overrides.push(value.clone());
        assert_eq!(adv.get(9).unwrap().sprites, [sprite(1)]);
        adv.apply_overrides(&[(a.clone(), None)]);
        assert_eq!(adv.overrides.len(), 1);
        adv.apply_overrides(&[
            (a.clone(), Some(value.clone())),
            (b.clone(), Some(TilingRule2D::new(72).output)),
        ]);
        value.sprites.clear();
        adv.source.as_mut().unwrap().rules.reverse();
        let mut pairs = Vec::new();
        assert_eq!(adv.get_overrides(&mut pairs), 2);
        assert_eq!(
            pairs.iter().map(|p| p.0.output.id).collect::<Vec<_>>(),
            [-1, 9, 72]
        );
        assert_eq!(pairs[1].1.as_ref().unwrap().sprites, [sprite(2)]);
        assert!(pairs[0].1.is_none());
        assert!(adv.override_tile());
        assert_eq!(
            adv.instance.as_ref().unwrap().rules[1].output.sprites,
            [sprite(2)]
        );
        assert!(
            adv.source.as_ref().unwrap().rules[1]
                .output
                .sprites
                .is_empty()
        );
        adv.source = None;
        assert!(!adv.override_tile());
        assert_eq!(adv.get_overrides(&mut pairs), 0);
        assert_eq!(pairs.len(), 2);
        Ok(())
    }
    #[test]
    fn installed_rule_asset_uses_independent_animation_collider_and_prefab() -> Result<()> {
        let mut map = Tilemap2D::default();
        let mut first = TilingRule2D::new(13);
        first.requires = 1;
        let second = TilingRule2D::new(22);
        let asset = RuleTileAsset2D {
            rules: vec![first, second.clone()],
            ..Default::default()
        };
        let original = asset.install(&mut map, 1)?;
        let source = RuleTileAsset2D::from_map(&map, original, &[13, 22])?;
        let mut adv = AdvancedRuleOverrideTile2D::new(source);
        let mut output = second.output.clone();
        output.animation = Some(RuleAnimation2D {
            frames: vec![Some(sprite(2)), Some(sprite(3))],
            min_speed: 1.,
            max_speed: 1.,
        });
        output.prefab = Some("test.prefab".into());
        output.tile.collider_type = TileColliderType2D::None;
        adv.apply_overrides(&[(second, Some(output))]);
        assert!(adv.override_tile());
        let edited = adv.instance.as_ref().unwrap();
        let tile = edited.install(&mut map, 2)?;
        assert_ne!(tile.asset_id, original.asset_id);
        assert!(edited.install(&mut map, 2).is_err());
        map.set_tile([0, 0], Some(tile))?;
        let mut visual = script::TileVisualData2D {
            prefab: None,
            collider: TileCollision2D::None,
            transform: glam::Mat4::IDENTITY,
            sprite_binding: TileSpriteBinding2D::None,
            uv: [0.; 4],
            tint: [1.; 4],
            flags: Default::default(),
        };
        map.rule_visual_data(Default::default(), [0, 0], tile, &mut visual)?;
        assert_eq!(visual.sprite_binding, sprite(2).binding);
        assert_eq!(visual.prefab.as_deref(), Some("test.prefab"));
        assert_eq!(
            map.rules[&2][1].variant.collider_type,
            TileColliderType2D::None
        );
        assert_eq!(
            map.rules[&1][1].variant.collider_type,
            TileColliderType2D::Grid
        );
        let mut wrapper = script::RuleOverrideTile2D::from_rule(tile)?;
        wrapper.apply_sprite_overrides(&[(Some(sprite(2)), Some(sprite(4)))])?;
        let next = wrapper.override_asset(edited)?.unwrap();
        assert_eq!(
            next.rules[1].output.animation.as_ref().unwrap().frames[0],
            Some(sprite(4))
        );
        assert_eq!(
            edited.rules[1].output.animation.as_ref().unwrap().frames[0],
            Some(sprite(2))
        );
        let mut invalid = next;
        invalid.rules[0].excludes = 1;
        assert!(invalid.install(&mut map, 3).is_err());
        assert!(!map.rules.contains_key(&3));
        Ok(())
    }
}
