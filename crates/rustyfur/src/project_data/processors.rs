use super::*;
use glam::Vec2;
/// Processors are evaluated in declaration order. Binding processors precede
/// action processors. They affect reads, not the physical button thresholds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum InputProcessor2D {
    Invert,
    Scale(f32),
    Clamp { min: f32, max: f32 },
    Normalize { min: f32, max: f32, zero: f32 },
    AxisDeadzone { min: f32, max: f32 },
    InvertVector { x: bool, y: bool },
    ScaleVector(Vec2),
    NormalizeVector,
    StickDeadzone { min: f32, max: f32 },
}
impl InputProcessor2D {
    fn valid(self) -> bool {
        use InputProcessor2D::*;
        match self {
            Scale(x) => x.is_finite(),
            ScaleVector(v) => v.is_finite(),
            Clamp { min, max } => min.is_finite() && max.is_finite() && min <= max,
            Normalize { min, max, zero } => {
                min.is_finite() && max.is_finite() && zero.is_finite() && min < max
            }
            AxisDeadzone { min, max } | StickDeadzone { min, max } => {
                min >= 0. && max.is_finite() && min < max
            }
            _ => true,
        }
    }
    pub fn apply(self, input: ActionValue2D) -> ActionValue2D {
        use ActionValue2D::*;
        use InputProcessor2D::*;
        let dead = |value: f32, min: f32, max: f32| {
            ((value.abs() - min) / (max - min)).clamp(0., 1.) * value.signum()
        };
        match (self, input) {
            (Invert, Scalar(x)) => Scalar(-x),
            (Scale(f), Scalar(x)) => Scalar(x * f),
            (Clamp { min, max }, Scalar(x)) if min <= max => Scalar(x.clamp(min, max)),
            (Normalize { min, max, zero }, Scalar(x)) if max > min => {
                let t = if (x - min).abs() < (1e-6 * x.abs().max(min.abs())).max(f32::from_bits(8))
                {
                    0.
                } else {
                    (x - min) / (max - min)
                };
                Scalar(if min < zero { 2. * t - 1. } else { t })
            }
            (AxisDeadzone { min, max }, Scalar(x)) if max > min => Scalar(dead(x, min, max)),
            (InvertVector { x, y }, Vector(v)) => Vector(Vec2::new(
                if x { -v.x } else { v.x },
                if y { -v.y } else { v.y },
            )),
            (ScaleVector(f), Vector(v)) => Vector(v * f),
            (NormalizeVector, Vector(v)) => Vector(if v.length() > 1e-5 {
                v.normalize()
            } else {
                Vec2::ZERO
            }),
            (StickDeadzone { min, max }, Vector(v)) if max > min => {
                Vector(v.normalize_or_zero() * dead(v.length(), min, max))
            }
            (_, value) => value,
        }
    }
}
impl InputMaps {
    pub(super) fn validate_processors(&self) -> Result<()> {
        for (&id, chain) in &self.processors {
            ensure!(
                self.find_action_guid(None, id).is_some()
                    || self
                        .binding_layout
                        .iter()
                        .any(|m| m.bindings.iter().any(|b| b.id == id))
                    || self.modifier_composites.iter().any(|c| c.id == id)
                    || self.axis_composites.iter().any(|c|c.id==id)
                    || self.direction_composites.iter().any(|c| c.id == id),
                "Unknown processor target"
            );
            ensure!(
                chain.iter().all(|p| p.valid()),
                "Invalid processor parameters"
            );
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn processors_apply_by_kind_and_keep_vector_direction() {
        use ActionValue2D::*;
        use InputProcessor2D::*;
        let v = StickDeadzone {
            min: 0.25,
            max: 0.75,
        }
        .apply(Vector(Vec2::new(0.3, 0.4)));
        assert_eq!(v, Vector(Vec2::new(0.3, 0.4)));
        assert_eq!(
            InvertVector { x: true, y: false }.apply(v.clone()),
            Vector(Vec2::new(-0.3, 0.4))
        );
        assert_eq!(
            Normalize {
                min: -2.,
                max: 2.,
                zero: 0.
            }
            .apply(Scalar(-1.)),
            Scalar(-0.5)
        );
        assert_eq!(
            AxisDeadzone {
                min: 0.25,
                max: 0.75
            }
            .apply(Scalar(-0.5)),
            Scalar(-0.5)
        );
        assert_eq!(Scale(2.).apply(v.clone()), v);
    }
}
