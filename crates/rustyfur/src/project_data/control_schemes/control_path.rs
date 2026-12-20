use super::*;
use std::sync::OnceLock;

use crate::input::InputControlDescription2D;

fn controls() -> &'static std::collections::HashMap<&'static str, Vec<InputControlDescription2D>> {
    static CONTROLS: OnceLock<
        std::collections::HashMap<&'static str, Vec<InputControlDescription2D>>,
    > = OnceLock::new();
    CONTROLS.get_or_init(|| {
        let mut by_device = std::collections::HashMap::<_, Vec<_>>::new();
        for line in include_str!("unity_device_controls.tsv").lines() {
            let mut fields = line.splitn(6, '\t');
            let name = fields.next().unwrap();
            let strings = |s: &str| {
                s.split('|')
                    .filter(|v| !v.is_empty())
                    .map(str::to_owned)
                    .collect()
            };
            by_device
                .entry(name)
                .or_default()
                .push(InputControlDescription2D {
                    path: fields.next().unwrap().into(),
                    layout: fields.next().unwrap().into(),
                    aliases: strings(fields.next().unwrap()),
                    usages: strings(fields.next().unwrap()),
                    display_name: fields.next().unwrap().into(),
                    ..Default::default()
                });
        }
        by_device
    })
}

/// Ignore escaped terminators and slashes inside a layout, usage or display name.
pub(super) fn split_step(path: &str) -> (&str, &str) {
    let mut end = None;
    let mut chars = path.char_indices();
    while let Some((i, c)) = chars.next() {
        if c == '\\' {
            chars.next();
            continue;
        }
        if let Some(close) = end {
            if c == close {
                end = None;
            }
        } else {
            match c {
                '<' => end = Some('>'),
                '{' => end = Some('}'),
                '(' if path[..i].ends_with('#') => end = Some(')'),
                '/' => return (&path[..i], &path[i + 1..]),
                _ => {}
            }
        }
    }
    (path, "")
}

pub(super) fn split_selector(value: &str, close: char) -> Option<(&str, &str)> {
    let mut chars = value.char_indices();
    while let Some((i, c)) = chars.next() {
        if c == '\\' {
            chars.next();
        } else if c == close {
            return Some((&value[..i], &value[i + c.len_utf8()..]));
        }
    }
    None
}

// Asterisks in one name do not cross a control hierarchy separator.
pub(super) fn name_matches(pattern: &str, name: &str) -> bool {
    if pattern.is_ascii() && name.is_ascii() && !pattern.contains(['*', '\\']) {
        return pattern.eq_ignore_ascii_case(name);
    }
    use crate::project_data::binding_lookup::lower;
    let mut tokens = Vec::new();
    let mut source = pattern.encode_utf16();
    while let Some(c) = source.next() {
        tokens.push(if c == u16::from(b'*') {
            None
        } else if c == u16::from(b'\\') {
            Some(lower(source.next().unwrap_or(c)))
        } else {
            Some(lower(c))
        });
    }
    let text: Vec<_> = name.encode_utf16().map(lower).collect();
    let (mut i, mut j) = (0, 0);
    let mut wildcard = None;
    while j < text.len() {
        match tokens.get(i) {
            Some(Some(c)) if *c == text[j] => {
                i += 1;
                j += 1;
            }
            Some(None) => {
                i += 1;
                wildcard = Some((i, j));
            }
            _ => {
                if let Some((resume, matched)) = wildcard {
                    j = matched + 1;
                    i = resume;
                    wildcard = Some((i, j));
                } else {
                    return false;
                }
            }
        }
    }
    tokens[i..].iter().all(Option::is_none)
}

// Unity leaves a terminal wildcard unconsumed before a selector delimiter.
pub(super) fn selector_matches(pattern: &str, value: &str) -> bool {
    if let Some(prefix) = pattern.strip_suffix('*') {
        if prefix.chars().rev().take_while(|c| *c == '\\').count() % 2 == 0 {
            return false;
        }
    }
    name_matches(pattern, value)
}

fn layout_matches(pattern: &str, layout: &str) -> bool {
    selector_matches(pattern, layout)
        || include_str!("unity_control_layout_bases.tsv")
            .lines()
            .filter_map(|line| line.split_once('\t'))
            .find(|(name, _)| *name == layout)
            .is_some_and(|(_, parents)| {
                parents
                    .split('|')
                    .any(|p| !p.is_empty() && selector_matches(pattern, p))
            })
}

impl InputControlDescription2D {
    fn matches(&self, mut part: &str) -> bool {
        if let Some(after) = part.strip_prefix('<') {
            let Some((layout, rest)) = split_selector(after, '>') else {
                return false;
            };
            if !layout_matches(layout, &self.layout)
                && !self
                    .base_layouts
                    .iter()
                    .any(|p| selector_matches(layout, p))
            {
                return false;
            }
            part = rest;
        }
        while let Some(after) = part.strip_prefix('{') {
            let Some((usage, rest)) = split_selector(after, '}') else {
                return false;
            };
            if !self
                .usages
                .iter()
                .any(|u| !u.is_empty() && name_matches(usage, u))
            {
                return false;
            }
            part = rest;
        }
        if let Some(after) = part.strip_prefix("#(") {
            let Some((display, rest)) = split_selector(after, ')') else {
                return false;
            };
            if !selector_matches(display, &self.display_name) {
                return false;
            }
            part = rest;
        }
        let name = self.path.rsplit('/').next().unwrap();
        part.is_empty()
            || name_matches(part, name)
            || self
                .aliases
                .iter()
                .any(|alias| !alias.is_empty() && name_matches(part, alias))
    }
}

fn search<'a>(
    nodes: &'a [InputControlDescription2D],
    parent: &str,
    path: &str,
    visit: &mut impl FnMut(usize, &'a str) -> bool,
) -> bool {
    let (part, rest) = split_step(path);
    if part.is_empty() {
        return false;
    }
    let selector = part
        .strip_prefix('{')
        .and_then(|spec| split_selector(spec, '}'));
    for (index, c) in nodes.iter().enumerate() {
        let terminal = if let Some((usage, suffix)) = selector {
            if !c
                .usages
                .iter()
                .any(|name| !name.is_empty() && name_matches(usage, name))
            {
                continue;
            }
            !suffix.is_empty() || path.len() == part.len()
        } else {
            let owner = c.path.rsplit_once('/').map_or("", |(parent, _)| parent);
            if owner != parent || !c.matches(part) {
                continue;
            }
            rest.is_empty()
        };
        let done = if terminal {
            visit(index, &c.path)
        } else {
            search(nodes, &c.path, rest, visit)
        };
        if done {
            return true;
        }
    }
    false
}

fn builtin_nodes(
    device: InputDevice2D,
    input: Option<&Input>,
) -> Option<&'static [InputControlDescription2D]> {
    let name = match device {
        InputDevice2D::Keyboard => "Keyboard",
        InputDevice2D::Mouse => "Mouse",
        InputDevice2D::Touchscreen => "Touchscreen",
        InputDevice2D::Gamepad(_) => "Gamepad",
        InputDevice2D::External(_) => return None,
    };
    let catalog = controls();
    let nodes = input
        .and_then(|state| {
            state
                .device_layout_prefix(device)
                .iter()
                .find_map(|ancestor| {
                    catalog
                        .iter()
                        .find(|(key, _)| key.eq_ignore_ascii_case(ancestor))
                        .map(|(_, nodes)| nodes)
                })
        })
        .or_else(|| catalog.get(name))?;
    Some(nodes)
}

pub(super) fn visit_matches<'a>(
    device: InputDevice2D,
    path: &str,
    input: Option<&'a Input>,
    mut visit: impl FnMut(usize, &'a str) -> bool,
) {
    let nodes = match device {
        InputDevice2D::External(id) => input.and_then(|state| state.external_controls(id)),
        _ => builtin_nodes(device, input),
    };
    let Some(nodes) = nodes else { return };
    if path.is_empty() {
        visit(usize::MAX, "");
    } else {
        search(nodes, "", path, &mut visit);
    }
}
