pub(super) mod slice;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurveInterpolation2D {
    #[default]
    Linear,
    Smooth,
    Step,
    Cubic,
    ClampedAuto,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CurveKey2D {
    pub seconds: f32,
    pub value: f32,
    #[serde(default)]
    pub interpolation: CurveInterpolation2D,
    /// Incoming and outgoing slopes in property units per second.
    #[serde(default)]
    pub in_tangent: f32,
    #[serde(default)]
    pub out_tangent: f32,
    /// Fraction of a segment spanned by each Bezier handle. None uses the Hermite default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_weight: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out_weight: Option<f32>,
}

impl CurveKey2D {
    pub fn from_tangents(seconds: f32, value: f32, in_tangent: f32, out_tangent: f32) -> Self {
        Self {
            seconds,
            value,
            in_tangent,
            out_tangent,
            interpolation: CurveInterpolation2D::Cubic,
            ..Default::default()
        }
    }
    pub(crate) fn valid_clip_values(self, extracted: bool) -> bool {
        if extracted && (self.in_tangent.is_nan() || self.out_tangent.is_nan()) {
            // Native weighted step cuts can produce an undefined derivative or value.
            return !self.value.is_infinite() && [self.in_weight, self.out_weight]
                .into_iter().flatten().all(f32::is_finite);
        }
        self.valid_values()
    }

    pub(crate) fn valid_values(self) -> bool {
        self.value.is_finite()
            && !self.in_tangent.is_nan()
            && !self.out_tangent.is_nan()
            && [self.in_weight, self.out_weight]
                .into_iter()
                .flatten()
                .all(f32::is_finite)
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CurveWrap2D {
    #[default]
    Clamp,
    Loop,
    PingPong,
}
/// Editable scalar curve with independent pre- and post-wrap modes.
#[derive(Default, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnimationCurve2D {
    keys: Vec<CurveKey2D>,
    pub pre_wrap: CurveWrap2D,
    pub post_wrap: CurveWrap2D,
}

impl AnimationCurve2D {
    pub(super) fn clip_range(&self, start: f32, end: f32, loop_step: Option<f32>) -> Self {
        Self {
            keys: slice::clip_keys(&self.keys, start, end, loop_step),
            pre_wrap: CurveWrap2D::Clamp,
            post_wrap: CurveWrap2D::Clamp,
        }
    }
    pub fn keys(&self) -> &[CurveKey2D] {
        &self.keys
    }

    pub fn add_key(&mut self, key: CurveKey2D) -> Option<usize> {
        if !key.seconds.is_finite() || !key.valid_values() {
            return None;
        }
        let index = self
            .keys
            .partition_point(|other| other.seconds < key.seconds);
        if self
            .keys
            .get(index)
            .is_some_and(|other| other.seconds == key.seconds)
        {
            return None;
        }
        self.keys.insert(index, key);
        Some(index)
    }

    pub fn move_key(&mut self, index: usize, key: CurveKey2D) -> Option<usize> {
        if index >= self.keys.len()
            || !key.seconds.is_finite()
            || !key.valid_values()
            || self
                .keys
                .iter()
                .enumerate()
                .any(|(i, k)| i != index && k.seconds == key.seconds)
        {
            return None;
        }
        self.keys.remove(index);
        self.add_key(key)
    }

    /// Unity MoveKey removes the old key even when the target timestamp is occupied.
    pub fn relocate_key(&mut self, index: usize, key: CurveKey2D) -> Option<usize> {
        self.remove_key(index)?;
        self.add_key(key)
    }
    pub fn remove_key(&mut self, index: usize) -> Option<CurveKey2D> {
        (index < self.keys.len()).then(|| self.keys.remove(index))
    }

    pub fn evaluate(&self, seconds: f32) -> Option<f32> {
        if self.keys.is_empty() {
            return Some(0.);
        }
        let first = self.keys.first()?;
        if seconds.is_nan() {
            return None;
        }
        let last = self.keys.last()?;
        let (mode, boundary) = if seconds < first.seconds {
            (self.pre_wrap, first)
        } else if seconds > last.seconds
            || seconds == last.seconds && self.post_wrap == CurveWrap2D::Loop
        {
            (self.post_wrap, last)
        } else {
            return sample_curve(&self.keys, seconds);
        };
        let span = f64::from(last.seconds) - f64::from(first.seconds);
        if mode == CurveWrap2D::Clamp || span == 0.0 || !seconds.is_finite() {
            return Some(boundary.value);
        }
        let offset = f64::from(seconds) - f64::from(first.seconds);
        let phase = match mode {
            CurveWrap2D::Loop => offset.rem_euclid(span),
            CurveWrap2D::PingPong => span - (offset.rem_euclid(2.0 * span) - span).abs(),
            CurveWrap2D::Clamp => unreachable!(),
        };
        sample_curve(&self.keys, (f64::from(first.seconds) + phase) as f32)
    }

    pub fn add_smooth_key(&mut self, seconds: f32, value: f32) -> Option<usize> {
        let index = self.add_key(CurveKey2D::from_tangents(seconds, value, 0., 0.))?;
        for i in index.saturating_sub(1)..=(index + 1).min(self.keys.len() - 1) {
            let left = i.checked_sub(1).map(|p| slope(self.keys[p], self.keys[i]));
            let right = self.keys.get(i + 1).map(|r| slope(self.keys[i], *r));
            let tangent = match (left, right) {
                (Some(a), Some(b)) => (a + b) * 0.5,
                (a, b) => a.or(b).unwrap_or_default(),
            } as f32;
            self.keys[i].in_tangent = tangent;
            self.keys[i].out_tangent = tangent;
            self.keys[i].interpolation = CurveInterpolation2D::Cubic;
        }
        Some(index)
    }
    pub fn linear(start: [f32; 2], end: [f32; 2]) -> Option<Self> {
        Self::segment(start, end, CurveInterpolation2D::Linear)
    }
    pub fn ease_in_out(start: [f32; 2], end: [f32; 2]) -> Option<Self> {
        Self::segment(start, end, CurveInterpolation2D::Smooth)
    }
    pub fn constant(start: f32, end: f32, value: f32) -> Option<Self> {
        Self::segment([start, value], [end, value], CurveInterpolation2D::Step)
    }
    fn segment(
        start: [f32; 2],
        end: [f32; 2],
        interpolation: CurveInterpolation2D,
    ) -> Option<Self> {
        if !end[0].is_finite() || !end[1].is_finite() {
            return None;
        }
        let mut curve = Self::default();
        for [seconds, value] in
            [start, end]
                .into_iter()
                .take(if start[0] == end[0] { 1 } else { 2 })
        {
            curve.add_key(CurveKey2D {
                seconds,
                value,
                interpolation,
                ..Default::default()
            })?;
        }
        Some(curve)
    }
}

fn slope(a: CurveKey2D, b: CurveKey2D) -> f64 {
    (f64::from(b.value) - f64::from(a.value)) / (f64::from(b.seconds) - f64::from(a.seconds))
}

fn monotone_slope(keys: &[CurveKey2D], index: usize) -> f64 {
    let key = keys[index];
    let left = index.checked_sub(1).map(|i| keys[i]);
    let right = keys.get(index + 1).copied();
    match (left, right) {
        (Some(a), Some(b)) if a.seconds < key.seconds && key.seconds < b.seconds => {
            let first = slope(a, key);
            let second = slope(key, b);
            if first * second <= 0.0 {
                return 0.0;
            }
            let left_span = f64::from(key.seconds) - f64::from(a.seconds);
            let right_span = f64::from(b.seconds) - f64::from(key.seconds);
            let w1 = 2.0 * right_span + left_span;
            let w2 = right_span + 2.0 * left_span;
            (w1 + w2) / (w1 / first + w2 / second)
        }
        (None, Some(b)) if b.seconds > key.seconds => slope(key, b),
        (Some(a), None) if key.seconds > a.seconds => slope(a, key),
        _ => 0.0,
    }
}

/// Invert the Bezier time coordinate before evaluating the value coordinate.
fn weighted_segment(t: f64, values: [f64; 4], outgoing: f64, incoming: f64) -> f64 {
    if values[1].is_nan() || values[2].is_nan() { return f64::NAN; }
    if t <= 0.0 { return values[0]; }
    if t >= 1.0 { return values[3]; }
    bezier(bezier_parameter(t, outgoing, incoming), values)
}

fn bezier(u: f64, p: [f64; 4]) -> f64 {
    let v = 1.0 - u;
    v*v*v*p[0] + 3.0*v*v*u*p[1] + 3.0*v*u*u*p[2] + u*u*u*p[3]
}

fn bezier_parameter(t: f64, outgoing: f64, incoming: f64) -> f64 {
    let t = t as f32;
    let x1 = outgoing as f32;
    let x2 = 1. - incoming as f32;
    let a = (3. * x1 - 3. * x2) + 1.;
    let b = 3. * x2 - 6. * x1;
    let c = 3. * x1;
    let fallback = if t < 0.5 { 0. } else { 1. };
    let valid = |u: &f32| (0.0..=1.0).contains(u);
    // Near-degenerate time polynomials use the lower-degree solution.
    let u = if a.abs() <= 0.001 {
        if b.abs() > 0.001 {
            let root = (c * c + (4. * b) * t).sqrt();
            [(-c - root) / (2. * b), (root - c) / (2. * b)]
                .into_iter().find(valid).unwrap_or(fallback)
        } else if c.abs() > 0.001 {
            t / c
        } else {
            0.
        }
    } else {
        let center = -b / (3. * a);
        let p = c / (3. * a) - center * center;
        let q = (c * b + (3. * a) * t) / ((6. * a) * a) + (center * center) * center;
        let discriminant = (p * p) * p + q * q;
        // Unity rounds the logarithm to float before taking the cube root in double.
        let cube_root = |x: f32| ((f64::from(x.abs().ln()) / 3.).exp() as f32).copysign(x);
        if discriminant < 0. {
            let radius = 2. * cube_root((q * q - discriminant).sqrt());
            let angle = (-discriminant).sqrt().atan2(q) / 3.;
            let third_turn = std::f32::consts::TAU / 3.;
            [angle, angle + third_turn, angle - third_turn].into_iter()
                .map(|phase| radius * phase.cos() + center)
                .find(valid).unwrap_or(fallback)
        } else {
            let root = discriminant.sqrt();
            let u = (cube_root(q + root) + cube_root(q - root)) + center;
            if valid(&u) { u } else { fallback }
        }
    };
    f64::from(u)
}
/// Keys are sorted stably by time. At coincident keys the last one takes effect.
pub(crate) fn sample_curve(keys: &[CurveKey2D], seconds: f32) -> Option<f32> {
    let end = keys.partition_point(|key| key.seconds <= seconds);
    let start = end.checked_sub(1)?;
    let a = keys[start];
    let Some(&b) = keys.get(end) else {
        return Some(a.value);
    };
    let span = f64::from(b.seconds) - f64::from(a.seconds);
    let t = (f64::from(seconds) - f64::from(a.seconds)) / span;
    let from = f64::from(a.value);
    let delta = f64::from(b.value) - from;
    let smooth = t * t * (3.0 - 2.0 * t);
    let value = match a.interpolation {
        CurveInterpolation2D::Step => from,
        CurveInterpolation2D::Linear => from + delta * t,
        CurveInterpolation2D::Smooth => from + delta * smooth,
        mode => {
            let (outgoing, incoming) = if mode == CurveInterpolation2D::Cubic {
                (f64::from(a.out_tangent), f64::from(b.in_tangent))
            } else {
                (monotone_slope(keys, start), monotone_slope(keys, end))
            };
            if outgoing == f64::INFINITY || incoming == f64::INFINITY {
                return Some(a.value);
            }
            if outgoing == f64::NEG_INFINITY || incoming == f64::NEG_INFINITY {
                return Some(b.value);
            }
            if mode == CurveInterpolation2D::Cubic
                && (a.out_weight.is_some() || b.in_weight.is_some())
            {
                let w0 = a.out_weight.map_or(1.0 / 3.0, f64::from);
                let w1 = b.in_weight.map_or(1.0 / 3.0, f64::from);
                let to = f64::from(b.value);
                weighted_segment(
                    t,
                    [
                        from,
                        from + outgoing * w0 * span,
                        to - incoming * w1 * span,
                        to,
                    ],
                    w0,
                    w1,
                )
            } else {
                from + delta * smooth + span * t * (1.0 - t) * ((1.0 - t) * outgoing - t * incoming)
            }
        }
    };
    Some(value.clamp(-f64::from(f32::MAX), f64::from(f32::MAX)) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn weighted_segments_match_unity_across_degenerate_and_folded_time_curves() {
        for row in include_str!("testdata/unity_weighted_curve.tsv").lines() {
            let mut fields = row.split_whitespace().map(|s| s.parse::<f32>().unwrap());
            let mut a = CurveKey2D::from_tangents(0., 0., 0., 2.);
            let mut b = CurveKey2D::from_tangents(1., 1., -1., 0.);
            a.out_weight = Some(fields.next().unwrap());
            b.in_weight = Some(fields.next().unwrap());
            let time = fields.next().unwrap();
            let expected = fields.next().unwrap();
            let value = sample_curve(&[a, b], time).unwrap();
            assert!((value - expected).abs() < 0.000002, "{row}: {value}");
        }
    }
    #[test]
    fn weighted_handles_can_extend_beyond_either_key() {
        for (outgoing, incoming, t, expected) in [
            (-1., 0., 0.25, -0.08063132),
            (1., 2., 0.25, 1.822706),
            (2., 1., 0.75, 1.41447),
            (2., 2., 0.5, 1.632379),
        ] {
            let mut a = CurveKey2D::from_tangents(0., 0., 0., 2.);
            a.out_weight = Some(outgoing);
            let mut b = CurveKey2D::from_tangents(1., 1., -1., 0.);
            b.in_weight = Some(incoming);
            let mut curve = AnimationCurve2D::default();
            curve.add_key(a).unwrap();
            curve.add_key(b).unwrap();
            assert!((curve.evaluate(t).unwrap() - expected).abs() < 3e-5);
        }
    }
    #[test]
    fn native_insertion_recalculates_only_neighbors_and_move_collision_consumes_key() {
        let mut c = AnimationCurve2D::default();
        assert_eq!(c.evaluate(0.), Some(0.));
        for (t, v) in [(0., 0.), (1., 2.), (4., 8.), (2., 7.), (6., -1.)] {
            c.add_smooth_key(t, v).unwrap();
        }
        assert_eq!(
            c.keys().iter().map(|k| k.in_tangent).collect::<Vec<_>>(),
            [2., 3.5, 2.75, -2., -4.5]
        );
        assert_eq!(c.evaluate(0.5), Some(0.8125));
        assert_eq!(c.relocate_key(1, c.keys()[2]), None);
        assert_eq!(c.keys().len(), 4);
        for (incoming, expected) in [(f32::INFINITY, 2.), (f32::NEG_INFINITY, 8.)] {
            let mut step = AnimationCurve2D::default();
            step.add_key(CurveKey2D::from_tangents(0., 2., 0., 0.))
                .unwrap();
            step.add_key(CurveKey2D::from_tangents(1., 8., incoming, 0.))
                .unwrap();
            assert_eq!(step.evaluate(0.), Some(expected));
            assert_eq!(step.evaluate(0.5), Some(expected));
        }
        let mut looping = AnimationCurve2D::linear([2., 0.], [4., 8.]).unwrap();
        looping.post_wrap = CurveWrap2D::Loop;
        assert_eq!(looping.evaluate(4.), Some(0.));
    }
    #[test]
    fn curve_edit_reorders_keys_and_preserves_state_on_conflict() {
        let mut curve = AnimationCurve2D::linear([1., 2.], [3., 6.]).unwrap();
        assert_eq!(curve.evaluate(-1.), Some(2.));
        assert_eq!(curve.evaluate(2.), Some(4.));
        assert_eq!(curve.move_key(0, curve.keys()[1]), None);
        assert_eq!(
            curve.move_key(
                0,
                CurveKey2D {
                    seconds: 4.,
                    value: 8.,
                    ..Default::default()
                }
            ),
            Some(1)
        );
        assert_eq!(curve.remove_key(0).unwrap().seconds, 3.);
        assert_eq!(curve.evaluate(0.), Some(8.));
    }

    #[test]
    fn manual_slopes_scale_with_duration_and_survive_serialization() {
        let keys = [
            CurveKey2D {
                out_tangent: 8.0,
                interpolation: CurveInterpolation2D::Cubic,
                ..Default::default()
            },
            CurveKey2D {
                seconds: 2.0,
                in_tangent: -4.0,
                ..Default::default()
            },
        ];
        let saved = ron::to_string(&keys).unwrap();
        let loaded: [CurveKey2D; 2] = ron::from_str(&saved).unwrap();
        assert_eq!(sample_curve(&loaded, 1.0), Some(3.0));
        assert_eq!(sample_curve(&loaded, -0.1), None);
        assert_eq!(sample_curve(&loaded, 3.0), Some(0.0));
    }
    #[test]
    fn automatic_tangents_respect_extrema_and_coincident_keys() {
        let keys = [
            (0.0, 0.0),
            (0.1, 10.0),
            (5.0, 11.0),
            (5.0, 20.0),
            (7.0, -2.0),
        ]
        .map(|(seconds, value)| CurveKey2D {
            seconds,
            value,
            interpolation: CurveInterpolation2D::ClampedAuto,
            ..Default::default()
        });
        for i in 0..500 {
            let t = i as f32 / 100.0;
            let value = sample_curve(&keys, t).unwrap();
            let range = if t < 0.1 { 0.0..=10.0 } else { 10.0..=11.0 };
            assert!(range.contains(&value));
        }
        assert_eq!(sample_curve(&keys, 5.0), Some(20.0));
    }
}

#[cfg(test)]
mod weighted_tests {
    use super::*;
    #[test]
    fn weighted_evaluation_solves_time_and_retains_legacy_defaults() {
        let mut curve = AnimationCurve2D::default();
        curve
            .add_key(CurveKey2D {
                interpolation: CurveInterpolation2D::Cubic,
                out_weight: Some(0.75),
                ..Default::default()
            })
            .unwrap();
        curve
            .add_key(CurveKey2D {
                seconds: 1.0,
                value: 1.0,
                in_weight: Some(0.25),
                ..Default::default()
            })
            .unwrap();
        assert!((curve.evaluate(0.6875).unwrap() - 0.5).abs() < 1e-6);
        assert!(curve
            .add_key(CurveKey2D {
                seconds: 2.0,
                in_weight: Some(f32::NAN),
                ..Default::default()
            })
            .is_none());
        let keys: Vec<CurveKey2D> = ron::from_str(&ron::to_string(curve.keys()).unwrap()).unwrap();
        assert_eq!(sample_curve(&keys, 0.6875), curve.evaluate(0.6875));
        assert_eq!(
            AnimationCurve2D::linear([1., 2.], [1., 4.])
                .unwrap()
                .evaluate(9.),
            Some(2.)
        );
        assert_eq!(
            AnimationCurve2D::linear([1., 2.], [0., 0.])
                .unwrap()
                .evaluate(0.5),
            Some(1.)
        );
    }
}

#[cfg(test)]
mod wrap_tests {
    use super::*;
    #[test]
    fn pre_and_post_modes_respect_offset_duration_and_exact_endpoints() {
        let mut c = AnimationCurve2D::linear([2.0, 0.0], [4.0, 8.0]).unwrap();
        c.pre_wrap = CurveWrap2D::Loop;
        c.post_wrap = CurveWrap2D::PingPong;
        assert_eq!(c.evaluate(1.5), Some(6.0));
        assert_eq!(c.evaluate(4.0), Some(8.0));
        assert_eq!(c.evaluate(4.5), Some(6.0));
        assert_eq!(c.evaluate(6.5), Some(2.0));
        assert_eq!(c.add_smooth_key(3.0, 4.0), Some(1));
        assert_eq!(c.add_smooth_key(3.0, 1.0), None);
    }
}
