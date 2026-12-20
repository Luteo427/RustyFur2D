use super::{bezier_parameter, monotone_slope, slope, CurveInterpolation2D, CurveKey2D};
use glam::DVec2;

pub(in crate::animation) fn clip_keys(
    source: &[CurveKey2D],
    start: f32,
    end: f32,
    loop_step: Option<f32>,
) -> Vec<CurveKey2D> {
    if source.len() < 2
        || start >= end
        || source.last().unwrap().seconds <= start
        || source[0].seconds >= end
    {
        return Vec::new();
    }
    let mut keys = source.to_vec();
    // Materialize the derivatives that depended on neighbors before removing them.
    for i in 0..source.len() - 1 {
        let tangents = match source[i].interpolation {
            CurveInterpolation2D::Linear => {
                let linear = slope(source[i], source[i + 1]) as f32;
                (linear, linear)
            }
            CurveInterpolation2D::Step => (f32::INFINITY, f32::INFINITY),
            CurveInterpolation2D::Smooth => (0., 0.),
            CurveInterpolation2D::ClampedAuto => (
                monotone_slope(source, i) as f32,
                monotone_slope(source, i + 1) as f32,
            ),
            _ => continue,
        };
        keys[i].interpolation = CurveInterpolation2D::Cubic;
        keys[i].out_tangent = tangents.0;
        keys[i + 1].in_tangent = tangents.1;
        keys[i].out_weight = None;
        keys[i + 1].in_weight = None;
    }
    split(&mut keys, start);
    split(&mut keys, end);
    keys.retain(|key| (start..=end).contains(&key.seconds));
    for key in &mut keys {
        key.seconds -= start;
    }
    if let Some(step) = loop_step.filter(|_| keys.len() >= 2) {
        let last = keys.len() - 1;
        let mut repeat = CurveKey2D::from_tangents(end - start + step, keys[0].value, 0., 0.);
        let secant = |a: CurveKey2D, b: CurveKey2D| {
            if a.seconds == b.seconds {
                0.
            } else {
                slope(a, b)
            }
        };
        let first = ((secant(keys[0], keys[1]) + secant(keys[0], keys[last])) * 0.5) as f32;
        keys[0].in_tangent = first;
        keys[0].out_tangent = first;
        if repeat.seconds == keys[last].seconds {
            keys[last].in_tangent = 0.;
            keys[last].out_tangent = 0.;
            return keys;
        }
        let tail = if last == 1 {
            secant(keys[last], repeat)
        } else {
            (secant(keys[last], repeat) + secant(keys[1], repeat)) * 0.5
        } as f32;
        repeat.in_tangent = tail;
        repeat.out_tangent = tail;
        keys.push(repeat);
    }
    keys
}

// Subdivide the time/value Bezier in parameter space so both surviving
// segments keep their shape, including asymmetric weighted handles.
fn split(keys: &mut Vec<CurveKey2D>, seconds: f32) {
    let i = keys.partition_point(|k| k.seconds < seconds);
    if i == 0 || i == keys.len() || keys[i].seconds == seconds {
        return;
    }
    let (a, b) = (keys[i - 1], keys[i]);
    let weighted = a.out_weight.is_some() || b.in_weight.is_some();
    let positive = a.out_tangent == f32::INFINITY || b.in_tangent == f32::INFINITY;
    let negative = a.out_tangent == f32::NEG_INFINITY || b.in_tangent == f32::NEG_INFINITY;
    if a.interpolation == CurveInterpolation2D::Step || positive || negative && !weighted {
        let (value, tangent) = if negative {
            (b.value, f32::NEG_INFINITY)
        } else {
            (a.value, f32::INFINITY)
        };
        let mut key = CurveKey2D::from_tangents(seconds, value, tangent, tangent);
        if !negative && (a.out_weight.is_some() || b.in_weight.is_some()) {
            keys[i - 1].out_weight = Some(0.);
            key.in_weight = Some(0.);
            key.out_weight = Some(0.);
            keys[i].in_weight = Some(0.);
        }
        keys.insert(i, key);
        return;
    }
    let left = DVec2::new(a.seconds.into(), a.value.into());
    let right = DVec2::new(b.seconds.into(), b.value.into());
    let span = right.x - left.x;
    let outgoing = a.out_weight.map_or(1. / 3., f64::from);
    let incoming = b.in_weight.map_or(1. / 3., f64::from);
    let p = left + DVec2::new(1., a.out_tangent.into()) * (outgoing * span);
    let q = right - DVec2::new(1., b.in_tangent.into()) * (incoming * span);
    let u = bezier_parameter((f64::from(seconds) - left.x) / span, outgoing, incoming);
    let l = left.lerp(p, u);
    let mid = p.lerp(q, u);
    let r = q.lerp(right, u);
    let before = l.lerp(mid, u);
    let after = mid.lerp(r, u);
    let cut = before.lerp(after, u);
    let tangent = if before.x == after.x {
        0.
    } else {
        ((after.y - before.y) / (after.x - before.x)) as f32
    };
    let value = if negative { b.value } else { cut.y as f32 };
    let mut key = CurveKey2D::from_tangents(seconds, value, tangent, tangent);
    if a.out_weight.is_some() || b.in_weight.is_some() {
        let left_span = f64::from(seconds) - left.x;
        let right_span = right.x - f64::from(seconds);
        keys[i - 1].out_weight = Some(((l.x - left.x) / left_span) as f32);
        key.in_weight = Some(((cut.x - before.x) / left_span) as f32);
        key.out_weight = Some(((after.x - cut.x) / right_span) as f32);
        keys[i].in_weight = Some(((right.x - r.x) / right_span) as f32);
    }
    keys.insert(i, key);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_range_boundaries_for_different_key_types() {
        for row in include_str!("../testdata/unity_legacy_clip_key_types.txt").lines() {
            let fields: Vec<_> = row.split_whitespace().collect();
            let key = CurveKey2D::from_tangents;
            let source = match fields[0] {
                "dense" => [1., 4., 0., 9., 3.]
                    .iter()
                    .enumerate()
                    .map(|(i, v)| key(i as f32 * 0.5, *v, i as f32 + 1., i as f32 - 1.))
                    .collect(),
                "single" => vec![key(0.5, 7., 0., 0.)],
                "constant" => vec![key(0., 7., 0., 0.), key(2., 7., 0., 0.)],
                "step" => vec![
                    key(0., 3., 0., f32::INFINITY),
                    key(2., 7., f32::INFINITY, 0.),
                ],
                "unweightedLeft" => vec![key(0., 3., 0., f32::NEG_INFINITY), key(2., 7., 0., 0.)],
                "positive" | "negative" => {
                    let tangent = if fields[0] == "positive" {
                        f32::INFINITY
                    } else {
                        f32::NEG_INFINITY
                    };
                    let mut left = key(0., 3., 0., tangent);
                    let mut right = key(2., 7., 0., 0.);
                    left.out_weight = Some(0.45);
                    right.in_weight = Some(0.7);
                    vec![left, right]
                }
                "mixed" => {
                    let mut right = key(2., 7., -4., 0.);
                    right.in_weight = Some(0.7);
                    vec![key(0., 3., 0., 2.), right]
                }
                _ => panic!("Unknown reference curve in {row}"),
            };
            let seconds = |i: usize| fields[i].parse::<f32>().unwrap() * 0.25;
            let keys = clip_keys(
                &source,
                seconds(1).min(seconds(2)),
                seconds(1).max(seconds(2)),
                (fields[3] == "True").then_some(0.25),
            );
            if fields[0] == "step" {
                let mut authored = vec![key(0., 3., 0., 0.), key(2., 7., 0., 0.)];
                authored[0].interpolation = CurveInterpolation2D::Step;
                let stepped = clip_keys(
                    &authored,
                    seconds(1),
                    seconds(2),
                    (fields[3] == "True").then_some(0.25),
                );
                assert_eq!(keys, stepped, "{row}");
            }
            let expected = fields[4].strip_prefix("keys=").unwrap();
            if expected == "null" {
                assert!(keys.is_empty(), "{row}");
                continue;
            }
            assert_eq!(keys.len(), expected.split(';').count(), "{row}");
            for (key, reference) in keys.iter().zip(expected.split(';')) {
                let values: Vec<_> = reference.split(',').collect();
                for (i, actual) in [key.seconds, key.value, key.in_tangent, key.out_tangent]
                    .into_iter()
                    .enumerate()
                {
                    let native = values[i].parse::<f32>().unwrap();
                    assert!(
                        actual == native
                            || actual.is_nan() && native.is_nan()
                            || (actual - native).abs() < 2e-4,
                        "{row}, field {i}: {actual} vs {native}"
                    );
                }
                for (weight, field, enabled) in
                    [(key.in_weight, 4, "In"), (key.out_weight, 5, "Out")]
                {
                    assert_eq!(
                        weight.is_some(),
                        values[6] == enabled || values[6] == "Both",
                        "{row}"
                    );
                    if let Some(weight) = weight {
                        assert!(
                            (weight - values[field].parse::<f32>().unwrap()).abs() < 2e-4,
                            "{row}"
                        );
                    }
                }
            }
        }
    }
}
