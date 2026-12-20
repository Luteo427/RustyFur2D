use super::{key_from_name, NamedPhase};
use crate::{input::Input, KeyCode};
use anyhow::{ensure, Result};
use std::collections::{HashMap, HashSet};
use winit::event::ElementState;

/// Track layout-dependent punctuation by physical key until release, even
/// when a modifier is released before the key itself.
#[derive(Default)]
pub(crate) struct Symbols {
    held: HashMap<KeyCode, char>,
    pressed: HashSet<char>,
    released: HashSet<char>,
}

fn symbol(text: &str) -> Option<char> {
    let c = text.chars().next()?;
    (text.len() == 1 && c.is_ascii_punctuation() && key_from_name(text).is_none()).then_some(c)
}

impl Symbols {
    pub(crate) fn finish(&mut self) {
        self.pressed.clear();
        self.released.clear();
    }
    pub(crate) fn release(&mut self, key: KeyCode) {
        if let Some(c) = self.held.remove(&key) {
            if !self.held.values().any(|other| *other == c) {
                self.released.insert(c);
            }
        }
    }
}

fn number(text: &str, limit: usize) -> bool {
    !text.is_empty()
        && text.bytes().all(|v| v.is_ascii_digit())
        && (text.len() == 1 || !text.starts_with('0'))
        && text.parse::<usize>().is_ok_and(|x| x <= limit)
}

/// Names accepted by the legacy string API, independent of whether the
/// corresponding controller is currently connected.
pub fn is_legacy_key_name(name: &str) -> bool {
    if name.trim() != name || name.bytes().any(|c| c.is_ascii_uppercase()) {
        return false;
    }
    if let Some(n) = name.strip_prefix("mouse ") {
        return number(n, 6);
    }
    if let Some(rest) = name.strip_prefix("joystick ") {
        let button = if let Some(b) = rest.strip_prefix("button ") {
            b
        } else if let Some((slot, b)) = rest.split_once(" button ") {
            if slot == "0" || !number(slot, 16) {
                return false;
            }
            b
        } else {
            return false;
        };
        return number(button, 19);
    }
    if let Some(n) = name.strip_prefix('f') {
        if !n.is_empty() {
            return number(n, 24) && n != "0";
        }
    }
    if matches!(
        name,
        "left control"
            | "right control"
            | "left command"
            | "right command"
            | "left windows"
            | "right windows"
            | "num lock"
            | "[enter]"
            | "[=]"
    ) {
        return false;
    }
    key_from_name(name).is_some() || symbol(name).is_some()
}

impl Input {
    /// Record a physical event together with its logical text in the active layout.
    pub fn key_with_text(&mut self, key: KeyCode, state: ElementState, text: Option<&str>) {
        if state == ElementState::Pressed
            && self.keyboard_access.receives()
            && !self.held.contains(&key)
        {
            if let Some(c) = text.and_then(symbol) {
                if !self.symbols.held.values().any(|other| *other == c) {
                    self.symbols.pressed.insert(c);
                }
                self.symbols.held.insert(key, c);
            }
        }
        self.key(key, state);
    }
    pub(super) fn named_symbol(&self, name: &str, phase: NamedPhase) -> bool {
        if self.keyboard_access.disabled {
            return false;
        }
        let Some(c) = symbol(name) else {
            return false;
        };
        match phase {
            NamedPhase::Held => self.symbols.held.values().any(|other| *other == c),
            NamedPhase::Pressed => self.symbols.pressed.contains(&c),
            NamedPhase::Released => self.symbols.released.contains(&c),
        }
    }
    fn checked_key(&self, name: &str, phase: NamedPhase) -> Result<bool> {
        ensure!(is_legacy_key_name(name), "Unknown legacy key name {name:?}");
        Ok(self.named_button(name, phase))
    }
    pub fn get_key(&self, name: &str) -> Result<bool> {
        self.checked_key(name, NamedPhase::Held)
    }
    pub fn get_key_down(&self, name: &str) -> Result<bool> {
        self.checked_key(name, NamedPhase::Pressed)
    }
    pub fn get_key_up(&self, name: &str) -> Result<bool> {
        self.checked_key(name, NamedPhase::Released)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_names_match_all_three_queries() {
        let input = Input::default();
        let data = include_str!("../unity_key_names.txt");
        assert_eq!(data.lines().count(), 796);
        for row in data.lines() {
            let (flags, name) = row.split_once(' ').unwrap();
            let name = name.strip_suffix('|').unwrap();
            for (actual, flag) in [
                input.get_key(name),
                input.get_key_down(name),
                input.get_key_up(name),
            ]
            .into_iter()
            .zip(flags.bytes())
            {
                assert_eq!(actual.is_ok(), flag == b'Y', "{name:?}");
                if let Ok(held) = actual {
                    assert!(!held);
                }
            }
        }
    }
    #[test]
    fn each_accepted_name_reports_frame_transitions() {
        use winit::event::MouseButton::*;
        let mut checked = 0;
        for row in include_str!("../unity_key_names.txt").lines() {
            let Some(name) = row.strip_prefix("YYY ").and_then(|s| s.strip_suffix('|')) else {
                continue;
            };
            let mut input = Input::default();
            let change = |input: &mut Input, pressed: bool| {
                if let Some(n) = name.strip_prefix("mouse ") {
                    let button = [Left, Right, Middle, Back, Forward, Other(5), Other(6)]
                        [n.parse::<usize>().unwrap()];
                    if pressed {
                        input.mouse_held.insert(button);
                        input.mouse_pressed.insert(button);
                    } else {
                        input.mouse_held.remove(&button);
                        input.mouse_released.insert(button);
                    }
                } else if let Some(s) = name.strip_prefix("joystick ") {
                    let (id, n) = s.split_once("button ").unwrap();
                    let slot = id.trim().parse::<usize>().unwrap_or(1) - 1;
                    input.update_legacy_buttons(
                        slot,
                        u32::from(pressed) << n.parse::<usize>().unwrap(),
                    );
                } else {
                    let key = key_from_name(name).unwrap_or(KeyCode::Digit1);
                    let state = if pressed {
                        ElementState::Pressed
                    } else {
                        ElementState::Released
                    };
                    input.key_with_text(key, state, Some(name));
                }
            };
            let query = |input: &Input| {
                [
                    input.get_key(name).unwrap(),
                    input.get_key_down(name).unwrap(),
                    input.get_key_up(name).unwrap(),
                ]
            };
            change(&mut input, true);
            assert_eq!(query(&input), [true, true, false], "{name}");
            input.end_frame();
            assert_eq!(query(&input), [true, false, false], "{name}");
            change(&mut input, false);
            assert_eq!(query(&input), [false, false, true], "{name}");
            input.end_frame();
            assert_eq!(query(&input), [false, false, false], "{name}");
            checked += 1;
        }
        assert_eq!(checked, 491);
    }
    #[test]
    fn logical_punctuation_releases_with_original_key() {
        let mut input = Input::default();
        input.key_with_text(KeyCode::Digit1, ElementState::Pressed, Some("!"));
        assert!(input.get_key("!").unwrap() && input.get_key_down("!").unwrap());
        input.end_frame();
        input.key_with_text(KeyCode::Digit1, ElementState::Pressed, Some("1"));
        assert!(!input.get_key_down("!").unwrap());
        input.key_with_text(KeyCode::Digit1, ElementState::Released, Some("1"));
        assert!(input.get_key_up("!").unwrap());
        assert!(!input.get_key("!").unwrap());
        input.end_frame();
        assert!(!input.get_key_up("!").unwrap());
    }
}
