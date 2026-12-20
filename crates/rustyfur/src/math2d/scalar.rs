//! Scalar operations matching the managed argument widths in Unity 6000.5.11f1.
//! Trigonometric, exponential and logarithmic methods use double intermediates.

pub fn sin(x: f32) -> f32 {
    f64::from(x).sin() as f32
}
pub fn cos(x: f32) -> f32 {
    f64::from(x).cos() as f32
}
pub fn tan(x: f32) -> f32 {
    f64::from(x).tan() as f32
}
pub fn asin(x: f32) -> f32 {
    f64::from(x).asin() as f32
}
pub fn acos(x: f32) -> f32 {
    f64::from(x).acos() as f32
}
pub fn atan(x: f32) -> f32 {
    f64::from(x).atan() as f32
}
pub fn atan2(y: f32, x: f32) -> f32 {
    f64::from(y).atan2(f64::from(x)) as f32
}
pub fn sqrt(x: f32) -> f32 {
    f64::from(x).sqrt() as f32
}
pub fn exp(x: f32) -> f32 {
    f64::from(x).exp() as f32
}
pub fn pow(x: f32, exponent: f32) -> f32 {
    f64::from(x).powf(f64::from(exponent)) as f32
}
pub fn ln(x: f32) -> f32 {
    f64::from(x).ln() as f32
}
pub fn log10(x: f32) -> f32 {
    f64::from(x).log10() as f32
}
pub fn log(x: f32, base: f32) -> f32 {
    if base == 1. || (x != 1. && (base == 0. || base == f32::INFINITY)) {
        return f32::NAN;
    }
    (f64::from(x).ln() / f64::from(base).ln()) as f32
}

pub fn abs(x: f32) -> f32 {
    x.abs()
}
pub fn abs_int(x: i32) -> Option<i32> {
    x.checked_abs()
}
pub fn ceil(x: f32) -> f32 {
    x.ceil()
}
pub fn floor(x: f32) -> f32 {
    x.floor()
}

/// Absolute component extrema for two- or three-component game vectors.
/// A NaN component propagates, following System.Math.Min/Max.
pub fn min_abs_component<const N: usize>(v: [f32; N]) -> f32 {
    if v.iter().any(|x| x.is_nan()) {
        f32::NAN
    } else {
        v.into_iter().map(f32::abs).fold(f32::INFINITY, f32::min)
    }
}
pub fn max_abs_component<const N: usize>(v: [f32; N]) -> f32 {
    if v.iter().any(|x| x.is_nan()) {
        f32::NAN
    } else {
        v.into_iter().map(f32::abs).fold(0., f32::max)
    }
}

pub fn next_power_of_two(x: i32) -> i32 {
    let mut bits = x.wrapping_sub(1);
    for shift in [16, 8, 4, 2, 1] {
        bits |= bits >> shift;
    }
    bits.wrapping_add(1)
}

pub fn closest_power_of_two(x: i32) -> i32 {
    let upper = next_power_of_two(x);
    let lower = upper >> 1;
    if x.wrapping_sub(lower) < upper.wrapping_sub(x) {
        lower
    } else {
        upper
    }
}

/// The managed bit test also accepts zero and the sign bit alone.
pub fn is_power_of_two(x: i32) -> bool {
    x & x.wrapping_sub(1) == 0
}

/// Linear RGBA for a correlated color temperature in kelvins. The tabulated
/// locus spans 1000–40000 K. Values outside that range saturate at the ends.
pub fn correlated_color_temperature_to_rgb(kelvins: f32) -> [f32; 4] {
    use super::temperature_samples::LOCUS;
    if kelvins.is_nan() {
        return [f32::NAN, f32::NAN, f32::NAN, 1.];
    }
    let k = kelvins.clamp(LOCUS[0].0, LOCUS[LOCUS.len() - 1].0);
    let end = LOCUS.partition_point(|&(temperature, _)| temperature < k);
    let (b, high) = LOCUS[end];
    if b == k {
        return [high[0], high[1], high[2], 1.];
    }
    let (a, low) = LOCUS[end - 1];
    let t = (k - a) / (b - a);
    let [r, g, b] = std::array::from_fn(|i| low[i] + (high[i] - low[i]) * t);
    [r, g, b, 1.]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn correlated_color_preserves_kelvin_boundaries_and_discontinuity() {
        for (k, expected) in [
            (0., [1., 0.041611645, 0.00333669]),
            (2000., [1., 0.25385553, 0.01330162]),
            (6500., [1., 0.9433625, 0.98279023]),
            (6570., [1., 0.9517203, 0.99831563]),
            (6570.0005, [1., 0.9517204, 1.]),
            (f32::INFINITY, [0.32911316, 0.50275207, 1.]),
        ] {
            let actual = correlated_color_temperature_to_rgb(k);
            assert!((0..3).all(|c| (actual[c] - expected[c]).abs() < 0.00006));
            assert_eq!(actual[3], 1.);
        }
        assert!(correlated_color_temperature_to_rgb(f32::NAN)[1].is_nan());
    }
    #[test]
    fn signed_power_boundaries_and_logarithm_domains() {
        assert!(is_power_of_two(0) && is_power_of_two(i32::MIN));
        assert!(!is_power_of_two(-1));
        assert_eq!(next_power_of_two(0), 0);
        assert_eq!(next_power_of_two(i32::MAX), i32::MIN);
        assert_eq!(closest_power_of_two(12), 16);
        assert_eq!(abs_int(i32::MIN), None);
        assert!(log(2., 0.).is_nan() && log(1., 1.).is_nan());
        assert_eq!(log(1., 0.).to_bits(), (-0.0f32).to_bits());
        assert_eq!(log(8., 2.), 3.);
    }
}
