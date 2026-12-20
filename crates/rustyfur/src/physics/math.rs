// For slopes above one, the physics backend refines a SIMD reciprocal twice.
fn reciprocal_slope(slope: f32) -> f32 {
    #[cfg(target_arch = "x86_64")]
    let estimate = {
        use std::arch::x86_64::{_mm_cvtss_f32, _mm_rcp_ss, _mm_set_ss};
        // SSE is part of the x86-64 baseline.
        unsafe { _mm_cvtss_f32(_mm_rcp_ss(_mm_set_ss(slope))) }
    };
    #[cfg(target_arch = "aarch64")]
    let estimate = unsafe { std::arch::aarch64::vrecpes_f32(slope) };
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    let estimate = slope.recip();

    if estimate == 0.0 {
        return estimate;
    }
    // The first refinement uses two f32 steps above 2; the second uses exactly 2.
    let refined = estimate * (2.0000005 - slope * estimate);
    refined * (2.0 - slope * refined)
}

/// Angle in radians of the 2D slope `y / x`, using the physics conventions
/// for signed zero, undefined slopes and non-finite inputs.
pub fn atan2(y: f32, x: f32) -> f32 {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

    if !x.is_finite() || !y.is_finite() {
        return 0.0;
    }
    let (ax, ay) = (x.abs(), y.abs());
    let angle = if ax == ay {
        if ax == 0.0 {
            return f32::from_bits(0x7fc0_0000).copysign(y);
        }
        FRAC_PI_4
    } else {
        // Sum in ascending powers. Reassociating this polynomial changes
        // the rounded result even when both inputs lie in the first octant.
        let ratio = ay / ax;
        let slope = if ratio > 1.0 {
            reciprocal_slope(ratio)
        } else {
            ratio
        };
        let square = slope * slope;
        let mut power = square;
        let mut polynomial = 0.99999946;
        for coefficient in [
            -0.3332646,
            0.19881524,
            -0.13487266,
            0.08387136,
            -0.037013143,
            0.007862508,
        ] {
            polynomial += coefficient * power;
            power *= square;
        }
        let acute = slope * polynomial;
        if ay > ax {
            FRAC_PI_2 - acute
        } else {
            acute
        }
    };
    let magnitude = if x < 0.0 { PI - angle } else { angle };
    magnitude.copysign(y)
}

/// Physics cosine and sine, in that order, for an angle in radians.
pub fn cos_sin(radians: f32) -> glam::Vec2 {
    if !radians.is_finite() {
        return glam::Vec2::ZERO;
    }
    use std::f32::consts::{PI, TAU};
    let mut wrapped = radians % TAU;
    if wrapped.abs() > PI {
        wrapped -= TAU.copysign(wrapped);
    }
    let turns = wrapped * TAU.recip();
    glam::Vec2::new(cosine_turns(turns), cosine_turns(turns - 0.25))
}

/// Write the components into separate outputs in cosine, sine order.
pub fn cos_sin_into(radians: f32, cosine: &mut f32, sine: &mut f32) {
    let pair = cos_sin(radians);
    *cosine = pair.x;
    *sine = pair.y;
}

fn cosine_turns(turns: f32) -> f32 {
    // Fold a full turn into a signed quarter-turn before evaluating the polynomial.
    let quarter = 0.25 - (turns - turns.round_ties_even()).abs();
    let square = quarter * quarter;
    let fourth = square * square;
    let low = 6.283185_f32 - 41.34166 * square;
    let middle = (81.60182 - 76.56862 * square) * fourth;
    (middle + low + (fourth * fourth) * 39.657032) * quarter
}

#[cfg(test)]
mod tests {
    use super::{atan2, cos_sin, cos_sin_into};

    const GRID: &str = include_str!("testdata/unity_physics_trig_bits.txt");
    const REGRESSION: &str = include_str!("testdata/unity_physics_trig_regression.txt");

    #[test]
    fn atan_matches_unity_grid_and_edge_bits() {
        let edges = include_str!("testdata/unity_atan_edges.txt");
        let angles = GRID
            .lines()
            .chain(REGRESSION.lines())
            .filter_map(|row| row.strip_prefix("a "));
        for row in edges.lines().chain(angles) {
            let mut words = row
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap());
            let y = f32::from_bits(words.next().unwrap());
            let x = f32::from_bits(words.next().unwrap());
            let expected = words.next().unwrap();
            let actual = atan2(y, x).to_bits();
            #[cfg(target_arch = "x86_64")]
            assert_eq!(actual, expected, "{row}");
            #[cfg(not(target_arch = "x86_64"))]
            assert!(actual.abs_diff(expected) <= 4, "{row}");
        }
    }

    #[test]
    fn both_cos_sin_overloads_match_unity() {
        for row in GRID
            .lines()
            .chain(REGRESSION.lines())
            .filter_map(|s| s.strip_prefix("c "))
        {
            let words: Vec<u32> = row
                .split_whitespace()
                .map(|s| u32::from_str_radix(s, 16).unwrap())
                .collect();
            let angle = f32::from_bits(words[0]);
            let pair = cos_sin(angle);
            let (mut c, mut s) = (f32::NAN, f32::NAN);
            cos_sin_into(angle, &mut c, &mut s);
            assert_eq!(
                [pair.x.to_bits(), pair.y.to_bits(), c.to_bits(), s.to_bits()],
                words[1..],
                "{row}"
            );
        }
    }
}
