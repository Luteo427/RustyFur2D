use glam::Vec2;
use serde::{Deserialize, Serialize};

/// One active layout component can supply any subset of the four size properties.
/// A negative value leaves that property to another component.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiLayoutSource2D {
    pub enabled: bool,
    pub priority: i32,
    pub minimum: Vec2,
    pub preferred: Vec2,
}
impl Default for UiLayoutSource2D {
    fn default() -> Self {
        Self {
            enabled: true,
            priority: 1,
            minimum: Vec2::splat(-1.),
            preferred: Vec2::splat(-1.),
        }
    }
}
impl UiLayoutSource2D {
    pub(crate) fn valid(self) -> bool {
        [self.minimum, self.preferred]
            .iter()
            .all(|v| v.is_finite() && v.max_element() <= 16384.)
    }
}

/// Keeps the legacy authored size fields in place for existing RON scenes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiLayoutElement2D {
    pub minimum: Vec2,
    pub preferred: Vec2,
    pub enabled: bool,
    pub priority: i32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub additional_sources: Vec<UiLayoutSource2D>,
}
impl Default for UiLayoutElement2D {
    fn default() -> Self {
        Self {
            minimum: Vec2::ZERO,
            preferred: Vec2::new(180., 32.),
            enabled: true,
            priority: 1,
            additional_sources: Vec::new(),
        }
    }
}
impl UiLayoutElement2D {
    pub fn sources(&self) -> impl Iterator<Item = UiLayoutSource2D> + '_ {
        std::iter::once(UiLayoutSource2D {
            minimum: self.minimum,
            preferred: self.preferred,
            enabled: self.enabled,
            priority: self.priority,
        })
        .chain(self.additional_sources.iter().copied())
    }
    pub fn preferred_size(&self) -> Vec2 {
        UiLayoutMeasurement2D::resolve(self.sources()).preferred
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UiLayoutMeasurement2D {
    pub minimum: Vec2,
    pub preferred: Vec2,
}
impl UiLayoutMeasurement2D {
    pub fn get_min_size(self, axis: i32) -> f32 {
        if axis == 0 {
            self.minimum.x
        } else {
            self.minimum.y
        }
    }

    pub fn get_preferred_size(self, axis: i32) -> f32 {
        if axis == 0 {
            self.preferred.x
        } else {
            self.preferred.y
        }
    }

    pub fn resolve(sources: impl IntoIterator<Item = UiLayoutSource2D>) -> Self {
        let mut values = [0.; 4];
        let mut priorities = [i32::MIN; 4];
        for source in sources.into_iter().filter(|s| s.enabled) {
            let properties = [
                source.minimum.x,
                source.minimum.y,
                source.preferred.x,
                source.preferred.y,
            ];
            for (i, value) in properties.into_iter().enumerate() {
                if value >= 0.
                    && (source.priority > priorities[i]
                        || source.priority == priorities[i] && value > values[i])
                {
                    priorities[i] = source.priority;
                    values[i] = value;
                }
            }
        }
        let minimum = Vec2::new(values[0], values[1]);
        Self {
            minimum,
            preferred: minimum.max(Vec2::new(values[2], values[3])),
        }
    }
}

#[test]
fn preferred_axes_match_unity_layout_utility() {
    let mut count = 0;
    for row in include_str!("unity_preferred_axes.txt").lines() {
        let fields: Vec<i32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
        let i = fields[0];
        let a = UiLayoutSource2D {
            enabled: i & 129 == 0,
            priority: 0,
            minimum: Vec2::new(7., 12.),
            preferred: Vec2::new(9., 10.),
        };
        let b = UiLayoutSource2D {
            enabled: i & 130 == 0,
            priority: ((i >> 2) % 3) - 1,
            minimum: Vec2::new(
                if i & 16 == 0 { 1. } else { 20. },
                if i & 32 == 0 { -1. } else { 15. },
            ),
            preferred: Vec2::new(if i & 64 == 0 { 13. } else { -1. }, 18.),
        };
        for sources in [[a, b], [b, a]] {
            let m = UiLayoutMeasurement2D::resolve(sources);
            for (axis, want) in [0, -1, 1].into_iter().zip(&fields[1..]) {
                assert_eq!(
                    m.get_preferred_size(axis),
                    *want as f32,
                    "{row} axis {axis}"
                );
            }
        }
        count += 1;
    }
    assert_eq!(count, 256);
}
