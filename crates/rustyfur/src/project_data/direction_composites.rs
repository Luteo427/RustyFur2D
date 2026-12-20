use super::{ActionControlId, ActionValue2D, BindingSample, InputGuid, InputMaps};
use anyhow::{Result, ensure};
use glam::Vec2;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DirectionMode2D {
    #[default]
    DigitalNormalized,
    Digital,
    Analog,
}

/// The IDs in each direction refer to ordinary bindings on the same action.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DirectionComposite2D {
    pub id: InputGuid,
    pub action: InputGuid,
    #[serde(default)]
    pub mode: DirectionMode2D,
    #[serde(default)]
    pub up: Vec<InputGuid>,
    #[serde(default)]
    pub down: Vec<InputGuid>,
    #[serde(default)]
    pub left: Vec<InputGuid>,
    #[serde(default)]
    pub right: Vec<InputGuid>,
}
impl DirectionComposite2D {
    pub(crate) fn parts(&self) -> [&[InputGuid]; 4] {
        [&self.up, &self.down, &self.left, &self.right]
    }
}

pub(super) struct Directions<'a> {
    pub name: &'a str,
    pub config: &'a DirectionComposite2D,
    values: [Option<(f32, f32)>; 4],
}
impl<'a> Directions<'a> {
    pub fn new(name: &'a str, config: &'a DirectionComposite2D) -> Self {
        Self {
            name,
            config,
            values: [None; 4],
        }
    }
    pub fn accept(
        &mut self,
        binding: InputGuid,
        sample: BindingSample,
        default_press: f32,
    ) -> bool {
        let Some(index) = self
            .config
            .parts()
            .iter()
            .position(|part| part.contains(&binding))
        else {
            return false;
        };
        if let ActionValue2D::Scalar(v) = sample.value {
            let value = match self.config.mode {
                DirectionMode2D::Analog => v,
                _ => f32::from(v >= sample.control_threshold.unwrap_or(default_press)),
            };
            let prior = &mut self.values[index];
            if prior.is_none_or(|(raw, _)| v > raw) {
                *prior = Some((v, value));
            }
        }
        true
    }
    pub fn sample(&self, press: f32) -> BindingSample {
        let [up, down, left, right] = self.values.map(|part| part.map_or(0., |(_, value)| value));
        let mut vector = Vec2::new(right - left, up - down);
        if self.config.mode == DirectionMode2D::DigitalNormalized {
            vector = vector.normalize_or_zero();
        }
        BindingSample {
            actuation:None,
            key: (ActionControlId::Composite(self.config.id), None),
            value: ActionValue2D::Vector(vector),
            press,
            explicit: false,
            control_threshold: None,
        }
    }
}

impl InputMaps {
    pub(super) fn validate_direction_composites(&self) -> Result<()> {
        if self.modifier_composites.is_empty() && self.direction_composites.is_empty() && self.axis_composites.is_empty() {
            return Ok(());
        }
        let mut bindings = std::collections::BTreeMap::new();
        self.scan_bindings(None, |hit, _| {
            bindings.insert(hit.id(), self.action_id(hit.map, hit.action));
            Ok(false)
        })?;
        let mut used = BTreeSet::new();
        let mut ids = BTreeSet::new();
        for chord in &self.modifier_composites {
            ensure!((1..=2).contains(&chord.modifiers.len()), "Expected one or two modifiers");
            ensure!(self.find_action_guid(None, chord.action).is_some()
                && ids.insert(chord.id) && !bindings.contains_key(&chord.id), "Invalid modifier composite");
            for part in chord.modifiers.iter().flatten().chain(&chord.binding) {
                ensure!(bindings.get(part) == Some(&Some(chord.action)) && used.insert(part),
                    "Invalid or reused modifier binding");
            }
        }
        for axis in &self.axis_composites{
            ensure!(axis.min.is_finite()&&axis.max.is_finite()&&axis.min<axis.max,"Invalid composite axis endpoints");
            ensure!(self.find_action_guid(None,axis.action).is_some()&&ids.insert(axis.id)&&!bindings.contains_key(&axis.id),"Invalid composite axis");
            for binding in axis.negative.iter().chain(&axis.positive){
                ensure!(bindings.get(binding)==Some(&Some(axis.action))&&used.insert(binding),"Invalid or reused axis part");
            }
        }
        for config in &self.direction_composites {
            ensure!(
                self.find_action_guid(None, config.action).is_some(),
                "Unknown composite action"
            );
            ensure!(
                ids.insert(config.id) && !bindings.contains_key(&config.id),
                "Duplicate composite binding ID"
            );
            for binding in config.parts().into_iter().flatten() {
                ensure!(
                    bindings.get(binding) == Some(&Some(config.action)) && used.insert(binding),
                    "Invalid or reused composite part"
                );
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strongest_part_uses_its_own_device_threshold() {
        let [a, b, group, action] = [1, 2, 3, 4].map(|id| InputGuid([id; 16]));
        let config = DirectionComposite2D {
            id: group,
            action,
            mode: DirectionMode2D::Digital,
            left: vec![a, b],
            right: vec![],
            up: vec![],
            down: vec![],
        };
        let sample = |binding, value, threshold| BindingSample {
            actuation:None,
            key: (ActionControlId::Binding(binding), None),
            value: ActionValue2D::Scalar(value),
            press: 0.1,
            explicit: true,
            control_threshold: Some(threshold),
        };
        for (first, second, expected) in [(0.6, 0.7, 0.0), (0.6, 0.6, -1.0), (0.1, 0.2, 0.0)] {
            let mut directions = Directions::new("Move", &config);
            directions.accept(a, sample(a, first, 0.5), 0.5);
            directions.accept(b, sample(b, second, 0.9), 0.5);
            assert_eq!(
                directions.sample(0.5).value,
                ActionValue2D::Vector(Vec2::new(expected, 0.0))
            );
        }
    }
}
