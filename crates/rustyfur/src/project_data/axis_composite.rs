use super::*;
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AxisPriority2D {
    #[default]
    Neither,
    Positive,
    Negative,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AxisComposite2D {
    pub id: InputGuid,
    pub action: InputGuid,
    pub negative: Vec<InputGuid>,
    pub positive: Vec<InputGuid>,
    pub min: f32,
    pub max: f32,
    #[serde(default)]
    pub priority: AxisPriority2D,
}
impl AxisComposite2D {
    pub fn evaluate(&self, negative: f32, positive: f32) -> (f32, f32) {
        let midpoint = (self.min + self.max) * 0.5;
        let negative = negative.abs();
        let positive = positive.abs();
        let n = negative > f32::from_bits(1);
        let p = positive > f32::from_bits(1);
        let v = match (n, p, self.priority) {
            (true, false, _) | (true, true, AxisPriority2D::Negative) => {
                midpoint - (midpoint - self.min) * negative
            }
            (false, true, _) | (true, true, AxisPriority2D::Positive) => {
                midpoint + (self.max - midpoint) * positive
            }
            _ => midpoint,
        };
        let distance = (v - midpoint).abs();
        let limit = if v < midpoint {
            self.min.abs()
        } else {
            self.max.abs()
        };
        (
            v,
            if distance == 0. {
                0.
            } else if limit == 0. {
                1.
            } else {
                distance / limit
            },
        )
    }
}
pub(super) struct AxisParts<'a> {
    pub name: &'a str,
    pub config: &'a AxisComposite2D,
    pub values: [f32; 2],
}
impl AxisParts<'_> {
    pub fn accept(&mut self, id: InputGuid, sample: BindingSample) -> bool {
        let side = if self.config.negative.contains(&id) {
            0
        } else if self.config.positive.contains(&id) {
            1
        } else {
            return false;
        };
        if let ActionValue2D::Scalar(x) = sample.value {
            if x.abs() > self.values[side].abs() {
                self.values[side] = x;
            }
        }
        true
    }
    pub fn sample(&self, press: f32) -> BindingSample {
        let (v, mag) = self.config.evaluate(self.values[0], self.values[1]);
        BindingSample {
            key: (ActionControlId::Composite(self.config.id), None),
            value: ActionValue2D::Scalar(v),
            actuation: Some(mag),
            press,
            explicit: false,
            control_threshold: None,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn asymmetric_axis_and_both_sides() {
        let mut axis = AxisComposite2D {
            id: InputGuid([0; 16]),
            action: InputGuid([1; 16]),
            negative: vec![],
            positive: vec![],
            min: -2.,
            max: 4.,
            priority: AxisPriority2D::Neither,
        };
        assert_eq!(axis.evaluate(0., 0.), (1., 0.));
        assert_eq!(axis.evaluate(1., 0.5), (1., 0.));
        axis.priority = AxisPriority2D::Negative;
        assert_eq!(axis.evaluate(-0.5, 1.), (-0.5, 0.75));
        axis.priority = AxisPriority2D::Positive;
        assert_eq!(axis.evaluate(1., 0.5), (2.5, 0.375));
    }
}
