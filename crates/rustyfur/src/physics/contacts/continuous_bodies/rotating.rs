use super::{ConvexShape, Vec2, sweep_angle};

fn support(points: &[Vec2], axis: Vec2) -> Vec2 {
    points
        .iter()
        .copied()
        .reduce(|a, b| if a.dot(axis) < b.dot(axis) { b } else { a })
        .unwrap()
}

/// Advance a separating plane through the normalized rotation sweep.
/// A face of the moving shape carries its normal with it. For a vertex
/// pair the axis stays fixed until a new closest feature is selected.
pub(super) fn impact(
    source: &ConvexShape,
    dest: &ConvexShape,
    pivot: Vec2,
    delta: Vec2,
    angle: f32,
    limit: f32,
) -> Option<(f32, Vec2)> {
    impact_with_mode(source, dest, pivot, delta, angle, limit, false)
}

pub(in crate::physics::contacts) fn impact_with_mode(
    source: &ConvexShape,
    dest: &ConvexShape,
    pivot: Vec2,
    delta: Vec2,
    angle: f32,
    limit: f32,
    legacy: bool,
) -> Option<(f32, Vec2)> {
    let angle_at = |t: f32| if legacy { angle * t } else { sweep_angle(angle, t) };
    let (a, ra) = source.core();
    let (b, rb) = dest.core();
    let reach = source.max_distance_from(pivot);
    let (lo, hi) = dest.bounds();
    let end = pivot + delta * limit;
    if (pivot.min(end) - Vec2::splat(reach + 0.005))
        .cmpgt(hi)
        .any()
        || (pivot.max(end) + Vec2::splat(reach + 0.005))
            .cmplt(lo)
            .any()
    {
        return None;
    }
    let target = if legacy {
        let skin = |points: &[Vec2]| if points.len() >= 2 { 0.01 } else { 0. };
        (ra + rb + skin(a) + skin(b) - 0.015).max(0.005)
    } else {
        (ra + rb + source.legacy_contact_skin(dest) + dest.legacy_contact_skin(source) - 0.005).max(0.005)
    };
    const TOL: f32 = 0.00125;
    let rotation = |t| Vec2::from_angle(angle_at(t));
    let mut time = 0.;
    for _ in 0..20 {
        let start = source.repositioned(pivot, pivot + time * delta, angle_at(time));
        let (axis, gap) = start.separation_axis(dest, true);
        if gap + ra + rb <= target + TOL {
            return (time > 0. && start.accepts_swept_pair(dest, Vec2::ZERO))
                .then_some((time, axis));
        }
        let local = Vec2::from_angle(-angle_at(time)).rotate(axis);
        let extreme = support(a, local);
        let stationary = support(b, -axis);
        let fixed_face = b
            .iter()
            .any(|&v| v != stationary && (v - stationary).dot(axis).abs() <= 1e-5);
        let face = !fixed_face
            && a.iter()
                .any(|&v| v != extreme && (v - extreme).dot(local).abs() <= 1e-5);
        let normal_at = |t| {
            if face {
                rotation(t).rotate(local)
            } else {
                axis
            }
        };
        let mut upper = limit;
        for _ in 0..8 {
            let n = normal_at(upper);
            let va = if face {
                extreme
            } else {
                support(a, Vec2::from_angle(-angle_at(upper)).rotate(n))
            };
            let vb = support(b, -n);
            let separation = |t| {
                let p = pivot + delta * t + rotation(t).rotate(va - pivot);
                (vb - p).dot(normal_at(t))
            };
            let mut high_gap = separation(upper);
            if high_gap > target + TOL {
                return None;
            }
            if high_gap >= target - TOL {
                time = upper;
                break;
            }
            let mut low = time;
            let mut low_gap = separation(low);
            if low_gap < target - TOL {
                return None;
            }
            if low_gap <= target + TOL {
                return (time > 0. && start.accepts_swept_pair(dest, Vec2::ZERO))
                    .then_some((time, axis));
            }
            let mut high = upper;
            for step in 0..50 {
                let t = if step % 2 == 0 {
                    (low + high) * 0.5
                } else {
                    low + (target - low_gap) * (high - low) / (high_gap - low_gap)
                };
                let distance = separation(t);
                if (distance - target).abs() < TOL {
                    upper = t;
                    break;
                }
                if distance > target {
                    low = t;
                    low_gap = distance;
                } else {
                    high = t;
                    high_gap = distance;
                }
            }
        }
    }
    None
}
