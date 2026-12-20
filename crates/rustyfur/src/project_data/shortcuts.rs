use super::*;
use std::collections::HashMap;

/// Selection rule when multiple keyboard actions share a key across enabled maps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShortcutMode2D {
    #[default]
    Independent,
    Complexity,
    Priority,
}

/// Keep ownership until key-up. Releasing a modifier cannot synthesize a fresh
/// press of the plain binding on an already held key.
#[derive(Clone, Default)]
pub(crate) struct ShortcutState {
    owners: HashMap<KeyCode, u32>,
}
impl ShortcutState {
    pub fn merge(&mut self, other: Self) {
        for (key, rank) in other.owners {
            let current = self.owners.entry(key).or_default();
            *current = (*current).max(rank);
        }
    }

    pub fn filter(
        &mut self,
        maps: &InputMaps,
        map: &str,
        chords: &BTreeMap<InputGuid, super::modifiers::ChordState>,
        samples: &mut [(String, BindingSample)],
    ) -> Result<()> {
        let mut keys = BTreeMap::new();
        maps.scan_bindings(Some(map), |hit, _| {
            if let BindingControl2D::Key(key) = hit.control {
                keys.insert(hit.id(), key);
            }
            Ok(false)
        })?;
        let mut held = HashMap::<KeyCode, u32>::new();
        let mut entries = Vec::new();
        for (index, (name, sample)) in samples.iter().enumerate() {
            let (key, complexity) = match sample.key.0 {
                ActionControlId::Key(k) => (k, 1),
                ActionControlId::Binding(id) | ActionControlId::Resolved(id,_) => {
                    let Some(&key) = keys.get(&id) else { continue };
                    (key, 1)
                }
                ActionControlId::Composite(id) => {
                    let Some(chord) = maps.modifier_composites.iter().find(|c| c.id == id) else {
                        continue;
                    };
                    let Some(key) = chords
                        .get(&id)
                        .and_then(|state| state.primary)
                        .and_then(|id| keys.get(&id).copied())
                    else {
                        continue;
                    };
                    (key, 1 + chord.modifiers.len() as u32)
                }
                _ => continue,
            };
            if sample.magnitude() == 0. {
                continue;
            }
            let Some(action) = maps.action_id(map, name) else {
                continue;
            };
            let rank = match maps.shortcut_mode {
                ShortcutMode2D::Independent => return Ok(()),
                ShortcutMode2D::Complexity => complexity,
                ShortcutMode2D::Priority => {
                    maps.action_priorities.get(&action).copied().unwrap_or(0)
                }
            };
            entries.push((index, key, rank));
            let winner = held.entry(key).or_default();
            // Only a performed action consumes the current device event.
            // A timer that fires later cannot retroactively consume a key press.
            let immediate = |v: &ActionInteraction2D| {
                matches!(
                    v.kind,
                    InteractionKind2D::PressOnly | InteractionKind2D::PressAndRelease
                ) && sample.magnitude()
                    >= v.press_point.unwrap_or(maps.button_thresholds.press_point)
            };
            let consumes = if let Some(settings) = maps.interactions.get(&action) {
                immediate(settings)
            } else if let Some(steps) = maps.interaction_chains.get(&action) {
                matches!(steps.first(),Some(InteractionStep2D::Timed(v)) if immediate(v))
            } else {
                !maps.multi_taps.iter().any(|tap| tap.action == action)
                    && sample.magnitude() >= sample.press
            };
            if consumes {
                *winner = (*winner).max(rank);
            }
        }
        self.owners.retain(|key, _| held.contains_key(key));
        for (index, key, rank) in entries {
            if rank < *self.owners.entry(key).or_insert(held[&key]) {
                let sample = &mut samples[index].1;
                sample.value = sample.value.zero();
                sample.actuation = None;
            }
        }
        Ok(())
    }
}
