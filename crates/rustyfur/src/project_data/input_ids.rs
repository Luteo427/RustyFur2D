use super::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct InputGuid(pub [u8; 16]);
impl InputGuid {
    pub fn parse(text: &str) -> Option<Self> {
        let text = text
            .strip_prefix('{')
            .and_then(|s| s.strip_suffix('}'))
            .or_else(|| text.strip_prefix('(').and_then(|s| s.strip_suffix(')')))
            .unwrap_or(text);
        if text.len() != 32 && text.len() != 36 {
            return None;
        }
        let mut bytes = [0; 16];
        let mut count = 0;
        for (i, c) in text.bytes().enumerate() {
            if text.len() == 36 && matches!(i, 8 | 13 | 18 | 23) {
                if c != b'-' {
                    return None;
                }
                continue;
            }
            let n = (c as char).to_digit(16)? as u8;
            if count % 2 == 0 {
                bytes[count / 2] = n << 4;
            } else {
                bytes[count / 2] |= n;
            }
            count += 1;
        }
        Some(Self(bytes))
    }
    pub(super) fn legacy(map: &str, action: Option<&str>) -> Self {
        let mut h = Sha256::new();
        h.update(b"RustyFur2D input");
        h.update((map.len() as u64).to_le_bytes());
        h.update(map.as_bytes());
        if let Some(action) = action {
            h.update([1]);
            h.update(action.as_bytes());
        }
        let mut bytes: [u8; 16] = h.finalize()[..16].try_into().unwrap();
        bytes[6] = (bytes[6] & 15) | 0x80;
        bytes[8] = (bytes[8] & 63) | 128;
        Self(bytes)
    }
}
impl std::fmt::Display for InputGuid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, b) in self.0.iter().enumerate() {
            if matches!(i, 4 | 6 | 8 | 10) {
                write!(f, "-")?;
            }
            write!(f, "{b:02x}")?;
        }
        Ok(())
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct InputIds2D {
    #[serde(default)]
    pub maps: BTreeMap<String, InputGuid>,
    #[serde(default)]
    pub actions: BTreeMap<String, BTreeMap<String, InputGuid>>,
}
impl InputIds2D {
    pub(super) fn is_empty(&self) -> bool {
        self.maps.is_empty() && self.actions.is_empty()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct InputActionRef2D<'a> {
    pub map: &'a str,
    pub name: &'a str,
    pub id: InputGuid,
    pub keys: &'a [KeyCode],
}
pub(super) fn named(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b) || a.to_lowercase() == b.to_lowercase()
}
impl InputMaps {
    pub fn map_id(&self, map: &str) -> Option<InputGuid> {
        self.maps.contains_key(map).then(|| {
            self.ids
                .maps
                .get(map)
                .copied()
                .unwrap_or_else(|| InputGuid::legacy(map, None))
        })
    }
    pub fn action_id(&self, map: &str, action: &str) -> Option<InputGuid> {
        self.maps.get(map)?.0.contains_key(action).then(|| {
            self.ids
                .actions
                .get(map)
                .and_then(|m| m.get(action))
                .copied()
                .unwrap_or_else(|| InputGuid::legacy(map, Some(action)))
        })
    }
    pub(super) fn validate_ids(&self) -> Result<()> {
        let mut unique = BTreeSet::new();
        for (map, actions) in &self.maps {
            ensure!(
                unique.insert(self.map_id(map).unwrap()),
                "Duplicate input map ID"
            );
            for action in actions.0.keys() {
                ensure!(
                    unique.insert(self.action_id(map, action).unwrap()),
                    "Duplicate input action ID"
                );
            }
        }
        Ok(())
    }
    pub fn find_map_guid(&self, id: InputGuid) -> Option<(&str, &InputActions)> {
        self.maps
            .iter()
            .find(|(k, _)| self.map_id(k) == Some(id))
            .map(|(k, v)| (k.as_str(), v))
    }
    pub fn find_map(
        &self,
        name_or_id: &str,
        required: bool,
    ) -> Result<Option<(&str, &InputActions)>> {
        let result = InputGuid::parse(name_or_id)
            .and_then(|id| self.find_map_guid(id))
            .or_else(|| {
                self.maps
                    .iter()
                    .find(|(name, _)| named(name, name_or_id))
                    .map(|(k, v)| (k.as_str(), v))
            });
        ensure!(
            result.is_some() || !required,
            "Unknown input map {name_or_id}"
        );
        Ok(result)
    }
    fn action_matching<'a>(
        &'a self,
        map: &'a str,
        mut accept: impl FnMut(&str, InputGuid) -> bool,
    ) -> Option<InputActionRef2D<'a>> {
        self.maps.get(map)?.0.iter().find_map(|(name, keys)| {
            let id = self.action_id(map, name)?;
            accept(name, id).then_some(InputActionRef2D {
                map,
                name,
                id,
                keys,
            })
        })
    }
    pub fn find_action_guid(
        &self,
        map: Option<&str>,
        id: InputGuid,
    ) -> Option<InputActionRef2D<'_>> {
        self.maps
            .keys()
            .filter(|k| map.is_none_or(|m| named(m, k)))
            .find_map(|k| self.action_matching(k, |_, guid| guid == id))
    }
    pub fn find_action(
        &self,
        map: Option<&str>,
        name_or_id: &str,
        required: bool,
    ) -> Result<Option<InputActionRef2D<'_>>> {
        let mut hit = InputGuid::parse(name_or_id).and_then(|id| self.find_action_guid(map, id));
        if hit.is_none() && map.is_none() {
            if let Some((m, a)) = name_or_id.split_once('/') {
                ensure!(
                    !m.is_empty() && !a.is_empty(),
                    "Malformed input action path"
                );
                hit = self
                    .find_map(m, false)?
                    .and_then(|(k, _)| self.action_matching(k, |n, _| named(n, a)));
            }
        }
        if hit.is_none() {
            hit = std::iter::once(&self.active)
                .chain(self.maps.keys().filter(|m| *m != &self.active))
                .filter(|m| map.is_none_or(|k| named(k, m)))
                .find_map(|m| self.action_matching(m, |n, _| named(n, name_or_id)));
        }
        ensure!(
            hit.is_some() || !required,
            "Unknown input action {name_or_id}"
        );
        Ok(hit)
    }
}

impl InputMaps {
    /// Renames a map without changing the map GUID or any action GUID.
    pub fn rename_map(&mut self, old: &str, new: &str) -> Result<()> {
        ensure!(
            has_name(new) && !self.maps.keys().any(|m| named(m, new) && m != old),
            "Invalid or duplicate input map name"
        );
        let guid = self.map_id(old).context("Unknown map")?;
        let ids = self.maps[old]
            .0
            .keys()
            .map(|name| (name.clone(), self.action_id(old, name).unwrap()))
            .collect();
        let data = self.maps.remove(old).unwrap();
        self.maps.insert(new.to_owned(), data);
        self.ids.maps.remove(old);
        self.ids.maps.insert(new.to_owned(), guid);
        self.ids.actions.remove(old);
        self.ids.actions.insert(new.to_owned(), ids);
        if let Some(pads) = self.gamepads.remove(old) {
            self.gamepads.insert(new.to_owned(), pads);
        }
        if self.active == old {
            self.active = new.to_owned();
        }
        Ok(())
    }
    pub fn rename_action(&mut self, map: &str, old: &str, new: &str) -> Result<()> {
        let id = self.action_id(map, old).context("Unknown input action")?;
        let actions = &mut self.maps.get_mut(map).unwrap().0;
        ensure!(
            has_name(new) && !actions.keys().any(|name| named(name, new) && name != old),
            "Invalid or duplicate input action name"
        );
        let keys = actions.remove(old).unwrap();
        actions.insert(new.to_owned(), keys);
        let ids = self.ids.actions.entry(map.to_owned()).or_default();
        ids.remove(old);
        ids.insert(new.to_owned(), id);
        if let Some(pads) = self.gamepads.get_mut(map) {
            if let Some(action) = pads.remove(old) {
                pads.insert(new.to_owned(), action);
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guid_qualified_name_and_active_map_survive_renames_and_save() -> Result<()> {
        let mut maps = InputMaps::default();
        maps.maps.insert("UI".into(), InputActions::default());
        let action = maps.maps["UI"].0.keys().next().unwrap().clone();
        let id = maps.action_id("UI", &action).unwrap();
        let map_id = maps.map_id("UI").unwrap();
        maps.switch_map("ui")?;
        assert_eq!(maps.active, "UI");
        maps.switch_map("Gameplay")?;
        maps.switch_map(&format!("{{{map_id}}}"))?;
        assert!(maps.switch_map("unknown").is_err());
        assert_eq!(maps.find_action(None, &action, true)?.unwrap().id, id);
        assert_eq!(
            maps.find_action(None, &format!("ui/{action}"), true)?
                .unwrap()
                .id,
            id
        );
        maps.rename_action("UI", &action, "Confirm")?;
        maps.rename_map("UI", "Menu")?;
        let dir = tempfile::tempdir()?;
        save(dir.path(), &maps)?;
        let maps = InputMaps::load(dir.path())?;
        assert_eq!(
            maps.find_map(&format!("{{{map_id}}}"), true)?.unwrap().0,
            "Menu"
        );
        assert_eq!(
            maps.find_action(Some("Menu"), &id.to_string(), true)?
                .unwrap()
                .name,
            "Confirm"
        );
        assert!(maps
            .find_action(Some("Gameplay"), &id.to_string(), false)?
            .is_none());
        assert!(maps.find_action(None, "Menu/", false).is_err());
        Ok(())
    }
}
