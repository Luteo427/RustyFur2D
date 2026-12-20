use super::*;

/// Optional ordering and searchable metadata for the bindings authored in a map.
/// The action GUID survives renames. The occurrence distinguishes duplicate controls.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapBindingLayout2D {
    pub map: InputGuid,
    pub bindings: Vec<BindingDescriptor2D>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BindingDescriptor2D {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub press_point: Option<f32>,
    pub action: InputGuid,
    /// The literal ID spelling when the source binding names its action by GUID.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action_reference: Option<String>,
    pub control: BindingControl2D,
    #[serde(default)]
    pub occurrence: usize,
    pub id: InputGuid,
    pub path: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub groups: String,
}

#[derive(Default, Clone, Copy, Debug)]
pub struct InputBindingMask2D<'a> {
    pub name: Option<&'a str>,
    pub path: Option<&'a str>,
    pub action: Option<&'a str>,
    pub groups: Option<&'a str>,
    pub id: Option<InputGuid>,
}

// Input System advances by UTF-16 code unit. After skipping a final empty
// element it can attempt to read one past the end when the other item has length 1.
fn mask_items(mut value: &[u16]) -> impl Iterator<Item = Option<&[u16]>> {
    std::iter::from_fn(move || {
        if value.is_empty() {
            return None;
        }
        if value[0] == u16::from(b';') {
            value = &value[1..];
        }
        if value.is_empty() {
            return Some(None);
        }
        let end = value[1..]
            .iter()
            .position(|&c| c == u16::from(b';'))
            .map_or(value.len(), |i| i + 1);
        let item = &value[..end];
        value = value.get(end + 1..).unwrap_or_default();
        Some(Some(item))
    })
}

// Sorted (input, lowercase) pairs measured across all 65536 Char values with
// Char.ToLowerInvariant in Unity 6000.5.11f1. Surrogate halves are unchanged.
pub(super) fn lower(unit: u16) -> u16 {
    if unit < 128 {
        return u16::from((unit as u8).to_ascii_lowercase());
    }
    static TABLE: std::sync::OnceLock<Vec<(u16, u16)>> = std::sync::OnceLock::new();
    let pairs = TABLE.get_or_init(|| {
        include_bytes!("unity_invariant_lower.bin")
            .chunks_exact(4)
            .map(|p| {
                (
                    u16::from_le_bytes([p[0], p[1]]),
                    u16::from_le_bytes([p[2], p[3]]),
                )
            })
            .collect()
    });
    pairs
        .binary_search_by_key(&unit, |p| p.0)
        .map_or(unit, |i| pairs[i].1)
}

pub(super) fn shares_item(mask: &str, value: &str) -> Result<bool> {
    let mask: Vec<_> = mask.encode_utf16().collect();
    let value: Vec<_> = value.encode_utf16().collect();
    for a in mask_items(&mask) {
        for b in mask_items(&value) {
            if a.map_or(1, <[u16]>::len) != b.map_or(1, <[u16]>::len) {
                continue;
            }
            let a = a.context("Input binding mask index out of range")?;
            let b = b.context("Input binding list index out of range")?;
            if a.iter().zip(b).all(|(&x, &y)| lower(x) == lower(y)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

impl InputBindingMask2D<'_> {
    fn matches(
        self,
        name: &str,
        path: &str,
        action: &str,
        groups: &str,
        id: Option<InputGuid>,
    ) -> Result<bool> {
        for (mask, field) in [
            (self.name.filter(|n| !n.is_empty()), name),
            (self.path, path),
            (self.action, action),
            (self.groups, groups),
        ] {
            if let Some(mask) = mask {
                if !shares_item(mask, field)? {
                    return Ok(false);
                }
            }
        }
        Ok(self.id.is_none_or(|wanted| Some(wanted) == id))
    }
}

impl BindingControl2D {
    pub(super) fn input_path(self) -> String {
        match self {
            Self::Path => String::new(),
            Self::Key(key) => {
                let name = format!("{key:?}");
                let code = match key {
                    KeyCode::ArrowLeft => "leftArrow",
                    KeyCode::ArrowRight => "rightArrow",
                    KeyCode::ArrowUp => "upArrow",
                    KeyCode::ArrowDown => "downArrow",
                    KeyCode::ControlLeft => "leftCtrl",
                    KeyCode::ControlRight => "rightCtrl",
                    KeyCode::ShiftLeft => "leftShift",
                    KeyCode::ShiftRight => "rightShift",
                    KeyCode::AltLeft => "leftAlt",
                    KeyCode::AltRight => "rightAlt",
                    KeyCode::SuperLeft => "leftMeta",
                    KeyCode::SuperRight => "rightMeta",
                    _ => name
                        .strip_prefix("Key")
                        .or_else(|| name.strip_prefix("Digit"))
                        .unwrap_or(&name),
                };
                format!("<Keyboard>/{code}")
            }
            Self::Gamepad(pad) => {
                use GamepadControl::*;
                let path = match pad {
                    DpadUp => "dpad/up",
                    DpadDown => "dpad/down",
                    DpadLeft => "dpad/left",
                    DpadRight => "dpad/right",
                    Start => "start",
                    Back => "select",
                    LeftStickClick => "leftStickPress",
                    RightStickClick => "rightStickPress",
                    LeftShoulder => "leftShoulder",
                    RightShoulder => "rightShoulder",
                    A => "buttonSouth",
                    B => "buttonEast",
                    X => "buttonWest",
                    Y => "buttonNorth",
                    LeftTrigger => "leftTrigger",
                    RightTrigger => "rightTrigger",
                    LeftStickLeft => "leftStick/left",
                    LeftStickRight => "leftStick/right",
                    LeftStickDown => "leftStick/down",
                    LeftStickUp => "leftStick/up",
                    RightStickLeft => "rightStick/left",
                    RightStickRight => "rightStick/right",
                    RightStickDown => "rightStick/down",
                    RightStickUp => "rightStick/up",
                };
                format!("<Gamepad>/{path}")
            }
        }
    }
}

impl BindingMatch2D<'_> {
    /// Legacy projects derive a repeatable ID from the action GUID, control and duplicate index.
    pub fn id(&self) -> InputGuid {
        self.authored_id.unwrap_or_else(|| {
            InputGuid::legacy(
                &self.action_id.to_string(),
                Some(&format!("binding/{:?}/{}", self.control, self.occurrence)),
            )
        })
    }
}

impl InputMaps {
    /// Preserve map and binding insertion order across edits and project serialization.
    /// Older projects begin with their existing keyboard-then-gamepad order.
    pub fn capture_binding_order(&mut self) {
        let mut records = std::collections::BTreeMap::<InputGuid, Vec<BindingDescriptor2D>>::new();
        let _ = self
            .scan_bindings(None, |hit, desc| {
                let map = self.map_id(hit.map).expect("Enumerated map exists");
                let desc = desc.cloned().unwrap_or_else(|| BindingDescriptor2D {
                    press_point: None,
                    action: hit.action_id,
                    action_reference: None,
                    control: hit.control,
                    occurrence: hit.occurrence,
                    id: hit.id(),
                    path: hit.control.input_path(),
                    name: String::new(),
                    groups: String::new(),
                });
                records.entry(map).or_default().push(desc);
                Ok(false)
            })
            .expect("Recording bindings is infallible");
        let mut seen = std::collections::BTreeSet::new();
        let ordered = self
            .binding_layout
            .iter()
            .map(|layout| layout.map)
            .chain(self.maps.keys().filter_map(|name| self.map_id(name)));
        self.binding_layout = ordered
            .filter(|id| self.find_map_guid(*id).is_some() && seen.insert(*id))
            .map(|map| MapBindingLayout2D {
                map,
                bindings: records.remove(&map).unwrap_or_default(),
            })
            .collect();
        let live: std::collections::BTreeSet<_> = self.binding_layout.iter()
            .flat_map(|layout| layout.bindings.iter().map(|binding| binding.id)).collect();
        for chord in &mut self.modifier_composites {
            for part in chord.modifiers.iter_mut().chain(std::iter::once(&mut chord.binding)) {
                part.retain(|id| live.contains(id));
            }
        }
        for axis in &mut self.axis_composites {
            axis.negative.retain(|id|live.contains(id));
            axis.positive.retain(|id|live.contains(id));
        }
        for group in &mut self.direction_composites {
            for part in [&mut group.up, &mut group.down, &mut group.left, &mut group.right] {
                part.retain(|id| live.contains(id));
            }
        }
    }

    pub(super) fn validate_binding_layout(&self) -> Result<()> {
        let mut maps = std::collections::BTreeSet::new();
        let mut ids = std::collections::BTreeSet::new();
        for layout in &self.binding_layout {
            ensure!(maps.insert(layout.map), "Duplicate input binding layout");
            let mut controls = std::collections::HashSet::new();
            for binding in &layout.bindings {
                ensure!(
                    binding.press_point.is_none_or(|v| v.is_finite() && v > 0.),
                    "Invalid binding press threshold"
                );
                ensure!(ids.insert(binding.id), "Duplicate input binding ID");
                ensure!(
                    binding.control == BindingControl2D::Path
                        || controls.insert((binding.action, binding.control, binding.occurrence)),
                    "Duplicate metadata for a control"
                );
                if let Some(raw) = binding.action_reference.as_deref() {
                    ensure!(
                        InputGuid::parse(raw) == Some(binding.action),
                        "Binding action reference does not match the action ID"
                    );
                }
            }
        }
        Ok(())
    }

    /// Search an individual map, or the whole asset in its authored map and binding order.
    /// Controls added to a legacy project without descriptors remain discoverable.
    pub fn find_binding_by_mask(
        &self,
        map_filter: Option<&str>,
        mask: InputBindingMask2D<'_>,
    ) -> Result<Option<BindingMatch2D<'_>>> {
        self.scan_bindings(map_filter, |candidate, desc| {
            if let Some(desc) = desc {
                return mask.matches(
                    &desc.name,
                    &desc.path,
                    desc.action_reference.as_deref().unwrap_or(candidate.action),
                    &desc.groups,
                    Some(desc.id),
                );
            }
            let path = mask
                .path
                .map(|_| candidate.control.input_path())
                .unwrap_or_default();
            mask.matches(
                "",
                &path,
                candidate.action,
                "",
                mask.id.map(|_| candidate.id()),
            )
        })
    }

    pub(super) fn scan_bindings(
        &self,
        map_filter: Option<&str>,
        mut select: impl FnMut(&BindingMatch2D<'_>, Option<&BindingDescriptor2D>) -> Result<bool>,
    ) -> Result<Option<BindingMatch2D<'_>>> {
        let mut visited = std::collections::BTreeSet::new();
        let ordered = self
            .binding_layout
            .iter()
            .filter_map(|layout| self.find_map_guid(layout.map).map(|(name, _)| name));
        for map in ordered.chain(self.maps.keys().map(String::as_str)) {
            if !visited.insert(map)
                || map_filter.is_some_and(|filter| !map.eq_ignore_ascii_case(filter))
            {
                continue;
            }
            let mut candidates = Vec::new();
            let mut action_names = std::collections::BTreeMap::new();
            let mut positions = std::collections::HashMap::<_, Vec<usize>>::new();
            for (action, keys) in &self.maps[map].0 {
                let action_id = self.action_id(map, action).expect("Existing action");
                action_names.insert(action_id, action.as_str());
                let pads = self
                    .gamepads
                    .get(map)
                    .and_then(|actions| actions.get(action))
                    .into_iter()
                    .flatten();
                let controls = keys
                    .iter()
                    .copied()
                    .map(BindingControl2D::Key)
                    .chain(pads.copied().map(BindingControl2D::Gamepad));
                for (action_index, control) in controls.enumerate() {
                    let slots = positions.entry((action_id, control)).or_default();
                    let occurrence = slots.len();
                    slots.push(candidates.len());
                    candidates.push(BindingMatch2D {
                        action_id,
                        occurrence,
                        authored_id: None,
                        map,
                        action,
                        action_index,
                        control,
                    });
                }
            }
            let mut used = std::collections::BTreeSet::new();
            let mut action_indices = std::collections::BTreeMap::new();
            let map_id = self.map_id(map);
            if let Some(layout) = self
                .binding_layout
                .iter()
                .find(|layout| Some(layout.map) == map_id)
            {
                for desc in &layout.bindings {
                    let candidate = if desc.control == BindingControl2D::Path {
                        let Some(&action) = action_names.get(&desc.action) else {
                            continue;
                        };
                        BindingMatch2D {
                            action_id: desc.action,
                            occurrence: desc.occurrence,
                            authored_id: Some(desc.id),
                            map,
                            action,
                            action_index: 0,
                            control: desc.control,
                        }
                    } else {
                        let Some(&index) = positions
                            .get(&(desc.action, desc.control))
                            .and_then(|indices| indices.get(desc.occurrence))
                        else {
                            continue;
                        };
                        if !used.insert(index) {
                            continue;
                        }
                        BindingMatch2D {
                            authored_id: Some(desc.id),
                            ..candidates[index]
                        }
                    };
                    let next = action_indices.entry(candidate.action).or_insert(0);
                    if select(&candidate, Some(desc))? {
                        return Ok(Some(BindingMatch2D {
                            action_index: *next,
                            ..candidate
                        }));
                    }
                    *next += 1;
                }
            }
            for (index, candidate) in candidates.into_iter().enumerate() {
                if used.contains(&index) {
                    continue;
                }
                let next = action_indices.entry(candidate.action).or_insert(0);
                if select(&candidate, None)? {
                    return Ok(Some(BindingMatch2D {
                        action_index: *next,
                        ..candidate
                    }));
                }
                *next += 1;
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asset_and_map_masks_match_the_input_system_fixture() -> Result<()> {
        assert!(shares_item(";", "a").is_err());
        assert!(!shares_item(";", "ab")?);
        assert!(!shares_item("İ", "i")?);
        assert!(!shares_item("𐐀", "𐐨")?);
        assert!(shares_item("Ä", "ä")?);
        let mut maps = InputMaps::default();
        maps.active = "Zed".into();
        maps.maps = BTreeMap::from([
            (
                "Zed".into(),
                InputActions(BTreeMap::from([
                    ("Jump".into(), vec![KeyCode::Space]),
                    ("Aim".into(), vec![]),
                ])),
            ),
            (
                "Alpha".into(),
                InputActions(BTreeMap::from([("Jump".into(), vec![KeyCode::Space])])),
            ),
        ]);
        maps.gamepads.insert(
            "Zed".into(),
            BTreeMap::from([("Jump".into(), vec![GamepadControl::A])]),
        );
        let jump = maps.action_id("Zed", "Jump").unwrap();
        let aim = maps.action_id("Zed", "Aim").unwrap();
        let south = InputGuid([3; 16]);
        let desc =
            |action, control, id, path: &str, name: &str, groups: &str| BindingDescriptor2D {
                press_point: None,
                action,
                control,
                occurrence: 0,
                action_reference: None,
                id,
                path: path.into(),
                name: name.into(),
                groups: groups.into(),
            };
        maps.binding_layout.push(MapBindingLayout2D {
            map: maps.map_id("Zed").unwrap(),
            bindings: vec![
                desc(
                    jump,
                    BindingControl2D::Key(KeyCode::Space),
                    InputGuid([1; 16]),
                    "<Keyboard>/space",
                    "Primary",
                    "Desk;Dual",
                ),
                desc(
                    aim,
                    BindingControl2D::Path,
                    InputGuid([2; 16]),
                    "<Mouse>/leftButton",
                    "",
                    "Desk",
                ),
                desc(
                    jump,
                    BindingControl2D::Gamepad(GamepadControl::A),
                    south,
                    "<Gamepad>/buttonSouth",
                    "South",
                    "Pad;Dual",
                ),
            ],
        });
        let mut maps: InputMaps = ron::from_str(&ron::to_string(&maps)?)?;
        let any = InputBindingMask2D::default();
        let mut rows = Vec::new();
        for (label, scope, mask) in [
            ("all", None, any),
            (
                "case",
                None,
                InputBindingMask2D {
                    path: Some("<keyboard>/SPACE"),
                    ..any
                },
            ),
            (
                "pathList",
                None,
                InputBindingMask2D {
                    path: Some("<Keyboard>/a;<GAMEPAD>/buttonSOUTH"),
                    ..any
                },
            ),
            (
                "wildcard",
                None,
                InputBindingMask2D {
                    path: Some("<Keyboard>/*"),
                    ..any
                },
            ),
            (
                "actionList",
                None,
                InputBindingMask2D {
                    action: Some("None;Aim"),
                    ..any
                },
            ),
            (
                "name",
                None,
                InputBindingMask2D {
                    name: Some("South"),
                    ..any
                },
            ),
            (
                "groups",
                None,
                InputBindingMask2D {
                    groups: Some("unused;Pad"),
                    ..any
                },
            ),
            (
                "emptyGroups",
                None,
                InputBindingMask2D {
                    groups: Some(""),
                    ..any
                },
            ),
            (
                "emptyName",
                None,
                InputBindingMask2D {
                    name: Some(""),
                    ..any
                },
            ),
            (
                "emptyPath",
                None,
                InputBindingMask2D {
                    path: Some(""),
                    ..any
                },
            ),
            (
                "doubleSeparator",
                None,
                InputBindingMask2D {
                    groups: Some("Desk;;Pad"),
                    ..any
                },
            ),
            (
                "leadingEmpty",
                None,
                InputBindingMask2D {
                    groups: Some(";;Pad"),
                    ..any
                },
            ),
            (
                "trailingEmpty",
                None,
                InputBindingMask2D {
                    groups: Some("Other;"),
                    ..any
                },
            ),
            (
                "space",
                None,
                InputBindingMask2D {
                    groups: Some(" Pad"),
                    ..any
                },
            ),
            (
                "combined",
                None,
                InputBindingMask2D {
                    name: Some("South"),
                    groups: Some("Desk"),
                    ..any
                },
            ),
            (
                "id",
                None,
                InputBindingMask2D {
                    id: Some(south),
                    ..any
                },
            ),
            (
                "map",
                Some("Alpha"),
                InputBindingMask2D {
                    action: Some("Jump"),
                    ..any
                },
            ),
        ] {
            let result = maps.find_binding_by_mask(scope, mask)?.map_or_else(
                || "-1 null".to_owned(),
                |hit| format!("{} {}/{}", hit.action_index, hit.map, hit.action),
            );
            rows.push(format!("{label} {result}"));
        }
        assert_eq!(
            rows,
            include_str!("testdata/unity_binding_mask.txt")
                .lines()
                .collect::<Vec<_>>()
        );
        let legacy = maps.find_binding_by_mask(Some("Alpha"), any)?.unwrap();
        assert_eq!(
            maps.find_binding_by_mask(
                None,
                InputBindingMask2D {
                    id: Some(legacy.id()),
                    ..any
                }
            )?,
            Some(legacy)
        );
        let legacy_id = legacy.id();
        maps.binding_layout[0].bindings[2].action_reference = Some(format!("{{{jump}}}"));
        let raw = format!("{{{jump}}}");
        let by_raw = maps
            .find_binding_by_mask(
                None,
                InputBindingMask2D {
                    action: Some(&raw),
                    ..any
                },
            )?
            .unwrap();
        assert_eq!(by_raw.id(), south);
        maps.capture_binding_order();
        assert_eq!(
            maps.find_binding_by_mask(
                None,
                InputBindingMask2D {
                    id: Some(legacy_id),
                    ..any
                }
            )?
            .unwrap()
            .id(),
            legacy_id
        );
        maps.validate()?;
        maps.rename_map("Zed", "Player")?;
        maps.rename_action("Player", "Jump", "Hop")?;
        let hit = maps
            .find_binding_by_mask(
                None,
                InputBindingMask2D {
                    id: Some(south),
                    ..any
                },
            )?
            .unwrap();
        assert_eq!(
            (hit.map, hit.action, hit.action_index),
            ("Player", "Hop", 1)
        );
        Ok(())
    }
}
