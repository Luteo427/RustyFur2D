use super::{RuleOverrideTile2D, Tilemap2D};
use crate::tiles::prefab_instances::valid_prefab;

/// Prefab references use project-relative asset paths. None represents a null reference.
pub type RulePrefabOverridePair2D = (Option<String>, Option<String>);

#[derive(Debug, Default)]
pub(super) struct PrefabOverrides {
    pending: Vec<(Option<String>, String)>,
    pub(super) applied: Vec<(Option<String>, String)>,
}

impl RuleOverrideTile2D {
    pub fn apply_prefab_overrides(&self, edits: &[RulePrefabOverridePair2D]) -> anyhow::Result<()> {
        for (key, target) in edits {
            anyhow::ensure!(
                key.as_deref().is_none_or(valid_prefab)
                    && target.as_deref().is_none_or(valid_prefab),
                "Invalid prefab reference"
            );
        }
        let mut state = self.prefabs.write().unwrap();
        for (key, target) in edits {
            let index = state.pending.iter().position(|(source, _)| source == key);
            match (index, target) {
                (Some(i), Some(target)) => state.pending[i].1.clone_from(target),
                (None, Some(target)) => state.pending.push((key.clone(), target.clone())),
                (Some(i), None) => {
                    state.pending.remove(i);
                }
                (None, None) => {}
            }
        }
        Ok(())
    }

    pub fn get_prefab_overrides(
        &self,
        map: &Tilemap2D,
        output: &mut Vec<RulePrefabOverridePair2D>,
    ) -> usize {
        output.clear();
        let state = self.prefabs.read().unwrap();
        let mut add = |tile: crate::tiles::Tile2D| {
            if let Some(path) = map.tile_prefabs.get(&tile.identity()) {
                if !output.iter().any(|(key, _)| key.as_ref() == Some(path)) {
                    let target = state
                        .pending
                        .iter()
                        .find(|(key, _)| key.as_ref() == Some(path))
                        .map(|(_, value)| value.clone());
                    output.push((Some(path.clone()), target));
                }
            }
        };
        if let Some(source) = self.source_tile() {
            add(source);
            if let Some(rules) = source.rule.and_then(|id| map.rules.get(&id)) {
                for rule in rules {
                    add(rule.variant);
                }
            }
        }
        let valid = output.len();
        for (key, target) in &state.pending {
            if !output[..valid].iter().any(|(source, _)| source == key) {
                output.push((key.clone(), Some(target.clone())));
            }
        }
        valid
    }

    pub fn commit_prefab_overrides(&self) {
        if self.source_tile().is_some() {
            let mut state = self.prefabs.write().unwrap();
            state.applied = state.pending.clone();
        }
    }

    pub(in crate::tiles) fn instance_prefab(&self, source: Option<String>) -> Option<String> {
        self.prefabs
            .read()
            .unwrap()
            .applied
            .iter()
            .find(|(key, _)| key == &source)
            .map(|(_, target)| target.clone())
            .or(source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::{Tile2D, TileRule2D};

    fn path(name: char) -> Option<String> {
        Some(format!("{name}.prefab"))
    }
    fn label(path: &Option<String>) -> &str {
        path.as_deref()
            .and_then(|s| s.strip_suffix(".prefab"))
            .unwrap_or("null")
    }

    #[test]
    fn prefab_override_list_matches_unity_and_is_used_by_cells() -> anyhow::Result<()> {
        let mut map = Tilemap2D::default();
        let source = Tile2D {
            rule: Some(1),
            ..Default::default()
        }
        .with_new_asset_id()?;
        map.tile_prefabs
            .insert(source.identity(), path('C').unwrap());
        for name in [Some('B'), None, Some('C'), Some('A')] {
            let variant = Tile2D::default().with_new_asset_id()?;
            if let Some(name) = name {
                map.tile_prefabs
                    .insert(variant.identity(), path(name).unwrap());
            }
            map.rules.entry(1).or_default().push(TileRule2D {
                requires: 0,
                excludes: 0,
                variant,
            });
        }
        let mut rule = RuleOverrideTile2D::from_rule(source)?;
        let mut out = vec![(path('E'), path('E'))];
        let mut lines = vec![];
        let mut dump = |rule: &RuleOverrideTile2D| {
            let valid = rule.get_prefab_overrides(&map, &mut out);
            let pairs = out
                .iter()
                .map(|(k, v)| format!("{}={}", label(k), label(v)))
                .collect::<Vec<_>>()
                .join(",");
            lines.push(format!(
                "{valid} {pairs} instance={}",
                label(&rule.instance_prefab(path('C')))
            ));
        };
        dump(&rule);
        rule.apply_prefab_overrides(&[
            (path('E'), path('A')),
            (None, path('C')),
            (path('C'), path('B')),
            (path('E'), path('D')),
            (path('D'), path('E')),
        ])?;
        dump(&rule);
        rule.commit_prefab_overrides();
        dump(&rule);
        rule.apply_prefab_overrides(&[(path('E'), None), (path('E'), path('B')), (None, None)])?;
        dump(&rule);
        let asset = rule.clone().into_asset()?;
        rule.clear_source();
        dump(&rule);
        assert_eq!(
            lines,
            include_str!("../../testdata/unity_rule_prefab_override_list.txt")
                .lines()
                .take(5)
                .collect::<Vec<_>>()
        );
        map.bind_tile_script(&asset);
        map.rules.get_mut(&1).unwrap().remove(0);
        map.set_tile([0, 0], Some(asset.tile()))?;
        // The first matching rule has no prefab. Its applied null-key override supplies C.
        assert_eq!(map.object_to_instantiate([0, 0]), Some("C.prefab"));
        Ok(())
    }
}
