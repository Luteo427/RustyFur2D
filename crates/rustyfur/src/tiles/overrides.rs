use super::Tile2D;
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Reusable rendering overrides; source tiles and neighbouring rule conditions stay intact.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TileRuleOverrides2D {
    #[serde(default,skip_serializing_if="BTreeMap::is_empty")]
    objects:BTreeMap<String,String>,
    #[serde(default)]
    rules: BTreeMap<(u16, usize), Tile2D>,
    #[serde(default)]
    sprites: BTreeMap<[u32; 4], [f32; 4]>,
}

fn uv_key(uv: [f32; 4]) -> [u32; 4] {
    uv.map(|v| if v == 0. { 0 } else { v.to_bits() })
}
fn valid_uv(uv: [f32; 4]) -> bool {
    Tile2D {
        uv,
        ..Default::default()
    }
    .valid()
}
impl super::Tilemap2D {
    pub fn rendered_animation(&self, cell: [i32; 2]) -> Option<super::TileAnimation2D> {
        self.cell_animation(cell)
            .map(|clip| clip.with_overrides(&self.overrides, self.builtin_sprite_override(cell)))
    }

    /// Valid source rules appear first. Retired entries follow so editors can recover them.
    pub fn rule_override_list(&self, output: &mut Vec<((u16, usize), Option<Tile2D>)>) -> usize {
        output.clear();
        for (&id, rules) in &self.rules {
            output.extend((0..rules.len()).map(|i| ((id, i), self.overrides.rule(id, i))));
        }
        let valid_count = output.len();
        output.extend(
            self.overrides
                .rules()
                .filter(|((id, i), _)| !self.rules.get(id).is_some_and(|rules| *i < rules.len()))
                .map(|(key, v)| (key, Some(v))),
        );
        valid_count
    }
    pub fn sprite_override_list(&self, output: &mut Vec<([f32; 4], Option<[f32; 4]>)>) -> usize {
        use std::collections::BTreeSet;
        let active: BTreeSet<_> = self
            .cells
            .values()
            .map(|t| t.uv)
            .chain(self.rules.values().flatten().map(|r| r.variant.uv))
            .chain(
                self.animations
                    .values().chain(self.tile_scripts.animations.values())
                    .flat_map(|clip| (0..clip.frame_count()).filter_map(|i| clip.frame_sprite(i).map(|sprite| sprite.uv))),
            )
            .map(uv_key)
            .collect();
        output.clear();
        output.extend(active.iter().map(|k| {
            (
                k.map(f32::from_bits),
                self.overrides.sprites.get(k).copied(),
            )
        }));
        let valid_count = output.len();
        output.extend(
            self.overrides
                .sprites
                .iter()
                .filter(|(k, _)| !active.contains(*k))
                .map(|(k, &v)| (k.map(f32::from_bits), Some(v))),
        );
        valid_count
    }
}
impl TileRuleOverrides2D {
    pub fn apply_object_overrides(&mut self, values:&[(String,Option<String>)])->Result<()> {
        ensure!(values.iter().all(|(source,target)|super::prefab_instances::valid_prefab(source) && target.as_deref().is_none_or(super::prefab_instances::valid_prefab)),"Invalid tile prefab override");
        for (src,dst) in values {
            if let Some(dst)=dst {self.objects.insert(src.clone(),dst.clone());}
            else { self.objects.remove(src); }
        }
        Ok(())
    }
    pub fn object<'a>(&'a self,source:&'a str)->&'a str {self.objects.get(source).map_or(source,String::as_str)}
    pub fn object_override_list(&self,map:&super::Tilemap2D,out:&mut Vec<(String,Option<String>)>)->usize{
        let active:std::collections::BTreeSet<_>=map.tile_prefabs.values().collect();
        out.clear();
        out.extend(active.iter().map(|&s|(s.clone(),self.objects.get(s).cloned())));
        let valid=out.len();
        out.extend(self.objects.iter().filter(|(s,_)|!active.contains(s)).map(|(s,v)|(s.clone(),Some(v.clone()))));
        valid
    }
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty() && self.sprites.is_empty() && self.objects.is_empty()
    }
    pub fn apply_rules(&mut self, edits: &[((u16, usize), Option<Tile2D>)]) -> Result<()> {
        ensure!(
            edits
                .iter()
                .all(|((id, _), v)| *id > 0 && v.is_none_or(|t| t.valid() && t.rule.is_none())),
            "Invalid tile rule override"
        );
        for &(key, value) in edits {
            if let Some(output) = value {
                self.rules.insert(key, output);
            } else {
                self.rules.remove(&key);
            }
        }
        Ok(())
    }
    pub fn apply_sprites(&mut self, edits: &[([f32; 4], Option<[f32; 4]>)]) -> Result<()> {
        ensure!(
            edits
                .iter()
                .all(|(source, v)| valid_uv(*source) && v.is_none_or(valid_uv)),
            "Invalid tile sprite override"
        );
        for &(key, value) in edits {
            if let Some(uv) = value {
                self.sprites.insert(uv_key(key), uv);
            } else {
                self.sprites.remove(&uv_key(key));
            }
        }
        Ok(())
    }
    pub fn rules(&self) -> impl ExactSizeIterator<Item = ((u16, usize), Tile2D)> + '_ {
        self.rules.iter().map(|(&k, &v)| (k, v))
    }
    pub fn sprites(&self) -> impl ExactSizeIterator<Item = ([f32; 4], [f32; 4])> + '_ {
        self.sprites
            .iter()
            .map(|(k, &v)| (k.map(f32::from_bits), v))
    }
    pub fn rule(&self, id: u16, index: usize) -> Option<Tile2D> {
        self.rules.get(&(id, index)).copied()
    }
    pub(crate) fn remove_rule_slot(&mut self, id: u16, index: usize) {
        let shifted: Vec<_> = self
            .rules
            .range((id, index)..=(id, usize::MAX))
            .map(|(&key, &value)| (key, value))
            .collect();
        for ((_, old), value) in shifted {
            self.rules.remove(&(id, old));
            if old > index {
                self.rules.insert((id, old - 1), value);
            }
        }
    }
    pub(super) fn sprite(&self, uv: [f32; 4]) -> [f32; 4] {
        self.sprites.get(&uv_key(uv)).copied().unwrap_or(uv)
    }
    pub(super) fn validate(&self) -> Result<()> {
        ensure!(self.objects.iter().all(|(s,t)|super::prefab_instances::valid_prefab(s) && super::prefab_instances::valid_prefab(t)), "Invalid tile prefab override");
        ensure!(
            self.rules()
                .all(|((id, _), v)| id > 0 && v.valid() && v.rule.is_none())
                && self.sprites().all(|(a, b)| valid_uv(a) && valid_uv(b)),
            "Invalid tile rule overrides"
        );
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::{TileRule2D, Tilemap2D};
    #[test]
    fn overrides_round_trip_and_reach_renderer_without_mutating_authored_tiles() -> Result<()> {
        let mut map = Tilemap2D::default();
        let authored = Tile2D {
            rule: Some(1),
            ..Default::default()
        };
        let replacement = Tile2D {
            uv: [0., 0., 0.5, 1.],
            tint: [0.5; 4],
            ..Default::default()
        };
        map.rules.insert(
            1,
            vec![TileRule2D {
                requires: 0,
                excludes: 0,
                variant: Default::default(),
            }],
        );
        map.set_tile([0, 0], Some(authored))?;
        map.overrides.apply_rules(&[((1, 0), Some(replacement))])?;
        let uv = [0.5, 0., 1., 1.];
        map.overrides.apply_sprites(&[(replacement.uv, Some(uv))])?;
        let restored: Tilemap2D = ron::from_str(&ron::to_string(&map)?)?;
        restored.validate()?;
        let sprite = restored
            .sprites(Default::default(), Default::default())
            .next()
            .unwrap()
            .1;
        assert_eq!((sprite.uv, sprite.tint), (uv, replacement.tint));
        assert_eq!(restored.get_tile([0, 0]), Some(authored));
        Ok(())
    }
}
