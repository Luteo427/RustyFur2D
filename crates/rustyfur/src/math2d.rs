use glam::Vec2;

pub fn inverse_lerp(a: f32, b: f32, value: f32) -> f32 {
    if a == b {
        0.0
    } else {
        ((value - a) / (b - a)).clamp(0.0, 1.0)
    }
}
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t.clamp(0.0, 1.0)
}
pub fn smooth_step(a: f32, b: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    a + (b - a) * t * t * (3.0 - 2.0 * t)
}
/// Shortest signed turn in degrees, in (-180, 180].
pub fn delta_angle(from: f32, to: f32) -> f32 {
    let turn = (to - from).rem_euclid(360.0);
    if turn > 180.0 {
        turn - 360.0
    } else {
        turn
    }
}
pub fn lerp_angle(from: f32, to: f32, t: f32) -> f32 {
    from + delta_angle(from, to) * t.clamp(0.0, 1.0)
}
pub fn move_towards(current: f32, target: f32, max_delta: f32) -> f32 {
    let delta = target - current;
    if delta.abs() <= max_delta {
        target
    } else {
        current + delta.signum() * max_delta
    }
}
pub fn move_towards_angle(current: f32, target: f32, max_delta: f32) -> f32 {
    move_towards(current, current + delta_angle(current, target), max_delta)
}
pub fn repeat(t: f32, length: f32) -> f32 {
    if length > 0.0 {
        t.rem_euclid(length)
    } else {
        0.0
    }
}
pub fn ping_pong(t: f32, length: f32) -> f32 {
    if length > 0.0 {
        length - (repeat(t, 2.0 * length) - length).abs()
    } else {
        0.0
    }
}

/// Critically damped follow in XY. Velocity is in world units per second.
pub fn smooth_damp_vec2(
    current: Vec2,
    target: Vec2,
    velocity: &mut Vec2,
    smooth_time: f32,
    max_speed: f32,
    dt: f32,
) -> Vec2 {
    let mut xy = velocity.to_array();
    let result = crate::scripting::smooth_damp_xy(
        current.to_array(),
        target.to_array(),
        &mut xy,
        smooth_time,
        max_speed,
        dt,
    );
    *velocity = Vec2::from_array(xy);
    Vec2::from_array(result)
}
pub fn smooth_damp(
    current: f32,
    target: f32,
    velocity: &mut f32,
    smooth_time: f32,
    max_speed: f32,
    dt: f32,
) -> f32 {
    if dt <= 0. || !dt.is_finite() {
        return current;
    }
    let mut v = Vec2::new(*velocity, 0.0);
    let point = smooth_damp_vec2(
        Vec2::new(current, 0.),
        Vec2::new(target, 0.),
        &mut v,
        smooth_time,
        max_speed.max(0.),
        dt,
    );
    *velocity = v.x;
    point.x
}
pub fn smooth_damp_angle(
    current: f32,
    target: f32,
    velocity: &mut f32,
    smooth_time: f32,
    max_speed: f32,
    dt: f32,
) -> f32 {
    smooth_damp(
        current,
        current + delta_angle(current, target),
        velocity,
        smooth_time,
        max_speed,
        dt,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn component_extrema_and_signed_damping_match_unity() {
        let b = Vec2::new(-0., f32::NAN);
        for v in [min_vec2(Vec2::ZERO, b), max_vec2(Vec2::ZERO, b)] {
            assert_eq!(v.x.to_bits(), (-0f32).to_bits());
            assert!(v.y.is_nan());
        }
        let mut velocity = Vec2::new(1., 3.);
        let result = smooth_damp_vec2(
            Vec2::new(1., 2.),
            Vec2::new(6., -3.),
            &mut velocity,
            0.4,
            -2.,
            -0.1,
        );
        assert!(result.abs_diff_eq(Vec2::new(0.7438895, 1.57886183), 0.000001));
        assert!(velocity.abs_diff_eq(Vec2::new(4.93411827, 5.22461176), 0.000002));
    }
    #[test]
    fn angles_wrap_and_damping_does_not_overshoot() {
        assert_eq!(delta_angle(350., 10.), 20.);
        assert_eq!(lerp_angle(350., 10., 0.5), 360.);
        assert_eq!(ping_pong(-1., 3.), 1.);
        assert_eq!(inverse_lerp(3., 1., 2.), 0.5);
        let mut v = 0.;
        let mut pos = 0.;
        for _ in 0..120 {
            let next = smooth_damp(pos, 1., &mut v, 0.1, f32::INFINITY, 1. / 60.);
            assert!((pos..=1.).contains(&next));
            pos = next;
        }
        assert!(pos > 0.999);
    }
}
pub fn lerp_unclamped(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn sign(v: f32) -> f32 {
    if v >= 0. {
        1.
    } else {
        -1.
    }
}
pub fn approximately(a: f32, b: f32) -> bool {
    (b - a).abs() < (1e-6 * a.abs().max(b.abs())).max(8. * f32::from_bits(1))
}
pub fn float_to_half(v: f32) -> u16 {
    half::f16::from_f32(v).to_bits()
}
pub fn half_to_float(v: u16) -> f32 {
    half::f16::from_bits(v).to_f32()
}

pub fn closest_power_of_two(v: u32) -> u32 {
    if v == 0 {
        return 0;
    }
    let lower = 1u32 << (31 - v.leading_zeros());
    match lower.checked_mul(2) {
        Some(higher) if higher - v <= v - lower => higher,
        _ => lower,
    }
}
pub fn gamma(value: f32, abs_max: f32, exponent: f32) -> f32 {
    if value.abs() > abs_max || abs_max == 0. {
        return value;
    }
    sign(value) * (value.abs() / abs_max).powf(exponent) * abs_max
}
pub fn gamma_to_linear_space(v: f32) -> f32 {
    if v <= 0.04045 {
        v / 12.92
    } else if v < 1. {
        ((v + 0.055) / 1.055).powf(2.4)
    } else {
        v.powf(2.2)
    }
}
pub fn linear_to_gamma_space(v: f32) -> f32 {
    if v <= 0. {
        0.
    } else if v <= 0.0031308 {
        12.92 * v
    } else if v < 1. {
        1.055 * v.powf(1. / 2.4) - 0.055
    } else {
        v.powf(1. / 2.2)
    }
}

#[cfg(test)]
mod conversion_tests {
    use super::*;
    #[test]
    fn half_patterns_and_transfer_curves_roundtrip() {
        for bits in 0..=u16::MAX {
            let v = half_to_float(bits);
            if !v.is_nan() {
                assert_eq!(float_to_half(v), bits);
            }
        }
        for v in [0., 0.02, 0.2, 0.8, 1., 2.] {
            assert!(approximately(
                linear_to_gamma_space(gamma_to_linear_space(v)),
                v
            ));
        }
        assert_eq!(closest_power_of_two(6), 8);
        assert_eq!(closest_power_of_two(u32::MAX), 1 << 31);
        assert_eq!(gamma(-0.5, 1., 2.), -0.25);
        assert_eq!(sign(0.), 1.);
    }
}
/// Implicit one-dimensional spring integration. Frequency is in Hz and damping is the damping ratio.
pub fn spring_damper(frequency: f32, damping: f32, translation: f32, speed: f32, dt: f32) -> f32 {
    if dt <= 0. || !dt.is_finite() {
        return speed;
    }
    let omega = std::f64::consts::TAU * f64::from(frequency.max(0.));
    let dt = f64::from(dt);
    ((f64::from(speed) - dt * omega * omega * f64::from(translation))
        / (1. + 2. * dt * omega * f64::from(damping.max(0.)) + dt * dt * omega * omega)) as f32
}

// Fixed lattice permutation used by Ken Perlin's Improved Noise reference implementation.
// https://mrl.cs.nyu.edu/~perlin/noise/
const NOISE_PERMUTATION: [u8; 256] = [
    151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225,
    140, 36, 103, 30, 69, 142, 8, 99, 37, 240, 21, 10, 23, 190, 6, 148,
    247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219, 203, 117, 35, 11, 32,
    57, 177, 33, 88, 237, 149, 56, 87, 174, 20, 125, 136, 171, 168, 68, 175,
    74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122,
    60, 211, 133, 230, 220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54,
    65, 25, 63, 161, 1, 216, 80, 73, 209, 76, 132, 187, 208, 89, 18, 169,
    200, 196, 135, 130, 116, 188, 159, 86, 164, 100, 109, 198, 173, 186, 3, 64,
    52, 217, 226, 250, 124, 123, 5, 202, 38, 147, 118, 126, 255, 82, 85, 212,
    207, 206, 59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183, 170, 213,
    119, 248, 152, 2, 44, 154, 163, 70, 221, 153, 101, 155, 167, 43, 172, 9,
    129, 22, 39, 253, 19, 98, 108, 110, 79, 113, 224, 232, 178, 185, 112, 104,
    218, 246, 97, 228, 251, 34, 242, 193, 238, 210, 144, 12, 191, 179, 162, 241,
    81, 51, 145, 235, 249, 14, 239, 107, 49, 192, 214, 31, 181, 199, 106, 157,
    184, 84, 204, 176, 115, 121, 50, 45, 127, 4, 150, 254, 138, 236, 205, 93,
    222, 114, 67, 29, 24, 72, 243, 141, 128, 195, 78, 66, 215, 61, 156, 180,
];

/// Unity-compatible planar gradient noise. Mirrored coordinates sample the same lattice.
/// Normalization follows Mathf, so peaks may fall outside the unit interval.
pub fn perlin_noise(x: f32, y: f32) -> f32 {
    if !x.is_finite() || !y.is_finite() {
        return f32::NAN;
    }
    fn lattice(value: f32) -> (usize, f32) {
        let value = value.abs();
        // Unity's signed conversion returns INT_MIN above the representable range.
        let cell = if value >= 2147483648. { i32::MIN } else { value as i32 };
        ((cell & 255) as usize, value - cell as f32)
    }
    fn gradient(i: usize, j: usize, x: f32, y: f32) -> f32 {
        let row = usize::from(NOISE_PERMUTATION[i & 255]);
        let corner = usize::from(NOISE_PERMUTATION[(row + j) & 255]);
        let h = NOISE_PERMUTATION[corner] & 15;
        let u = if h < 8 { x } else { y };
        let v = match h { 0..=3 => y, 12 | 14 => x, _ => 0. };
        let a = if h & 1 == 0 { u } else { -u };
        let b = if h & 2 == 0 { v } else { -v };
        a + b
    }
    let (i, dx) = lattice(x);
    let (j, dy) = lattice(y);
    let fade = |t: f32| {
        let t = t.min(1.);
        t * t * t * (t * (t * 6. - 15.) + 10.)
    };
    let u = fade(dx);
    let a = lerp_unclamped(gradient(i, j, dx, dy), gradient(i + 1, j, dx - 1., dy), u);
    let b = lerp_unclamped(gradient(i, j + 1, dx, dy - 1.), gradient(i + 1, j + 1, dx - 1., dy - 1.), u);
    (lerp_unclamped(a, b, fade(dy)) + 0.69) / 1.483
}
pub fn perlin_noise_1d(x: f32) -> f32 {
    perlin_noise(x, 0.)
}

#[cfg(test)]
mod noise_tests {
    use super::*;
    #[test]
    fn noise_is_continuous_across_zero_and_spring_converges() {
        assert!((perlin_noise(-0.0001, 0.3) - perlin_noise(0.0001, 0.3)).abs() < 0.001);
        assert_eq!(perlin_noise(0.25, 2.5), perlin_noise(256.25, -258.5));
        assert_eq!(perlin_noise(0., 0.), 0.46527308);
        assert_eq!(perlin_noise_1d(-0.25), 0.56404877);
        assert_eq!(perlin_noise(0.125, 0.125), 0.52926636);
        assert_eq!(perlin_noise(2_147_483_648., 0.25), 2_896_134_400.);
        assert!(perlin_noise(f32::INFINITY, 0.).is_nan());
        let (mut pos, mut vel) = (1., 0.);
        for _ in 0..180 {
            vel = spring_damper(2., 1., pos, vel, 1. / 60.);
            pos += vel / 60.;
        }
        assert!(pos.abs() < 0.001);
    }
}

/// Rounds halfway values to the nearest even integer, including negative values.
pub fn round(value: f32) -> f32 {
    value.round_ties_even()
}

pub fn round_to_int(value: f32) -> i32 {
    rounded_i32(round(value))
}

pub fn ceil_to_int(value: f32) -> i32 {
    rounded_i32(value.ceil())
}

pub fn floor_to_int(value: f32) -> i32 {
    rounded_i32(value.floor())
}

/// Matches the out-of-range conversion in the 6000.5.11f1 Windows Mono runtime.
fn rounded_i32(value: f32) -> i32 {
    if (-2147483648.0..2147483648.0).contains(&value) {
        value as i32
    } else {
        i32::MIN
    }
}

/// Equal and unordered comparisons select the second operand.
pub fn min_pair<T: PartialOrd>(a: T, b: T) -> T {
    if a < b {
        a
    } else {
        b
    }
}

pub fn max_pair<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}

pub fn min_vec2(a: Vec2, b: Vec2) -> Vec2 {
    Vec2::new(min_pair(a.x, b.x), min_pair(a.y, b.y))
}
pub fn max_vec2(a: Vec2, b: Vec2) -> Vec2 {
    Vec2::new(max_pair(a.x, b.x), max_pair(a.y, b.y))
}

/// Starts with the first element and returns zero for an empty numeric slice.
pub fn min_slice<T: Copy + Default + PartialOrd>(values: &[T]) -> T {
    let Some((&first, rest)) = values.split_first() else {
        return T::default();
    };
    rest.iter()
        .copied()
        .fold(first, |best, next| if next < best { next } else { best })
}

pub fn max_slice<T: Copy + Default + PartialOrd>(values: &[T]) -> T {
    let Some((&first, rest)) = values.split_first() else {
        return T::default();
    };
    rest.iter()
        .copied()
        .fold(first, |best, next| if next > best { next } else { best })
}

#[cfg(test)]
mod extrema_tests {
    use super::*;
    #[test]
    fn extrema_and_integer_rounding_handle_ties_empty_inputs_and_nan() {
        assert_eq!(
            [-2.5, -1.5, 0.5, 1.5, 2.5].map(round_to_int),
            [-2, -2, 0, 2, 2]
        );
        assert_eq!((ceil_to_int(-1.1), floor_to_int(-1.1)), (-1, -2));
        assert_eq!((min_slice::<i32>(&[]), max_slice::<f32>(&[])), (0, 0.0));
        assert_eq!(max_slice(&[-3, -7, -1]), -1);
        assert!(min_slice(&[f32::NAN, 1.0]).is_nan());
        assert_eq!(min_slice(&[2.0, f32::NAN, -1.0]), -1.0);
        assert!(max_pair(1.0, f32::NAN).is_nan());
        assert_eq!(min_pair(0.0f32, -0.0).to_bits(), (-0.0f32).to_bits());
    }
}

/// Angle between directions, in degrees. Degenerate direction pairs yield zero.
pub fn angle_vec2(from: Vec2, to: Vec2) -> f32 {
    let denominator = (from.length_squared() * to.length_squared()).sqrt();
    if denominator < 1e-15 {
        return 0.0;
    }
    (from.dot(to) / denominator)
        .clamp(-1.0, 1.0)
        .acos()
        .to_degrees()
}

pub fn signed_angle_vec2(from: Vec2, to: Vec2) -> f32 {
    angle_vec2(from, to) * sign(from.perp_dot(to))
}

pub fn normalize_vec2(value: Vec2) -> Vec2 {
    let length = value.length();
    if length > 1e-5 {
        value / length
    } else {
        Vec2::ZERO
    }
}

pub fn move_towards_vec2(current: Vec2, target: Vec2, max_delta: f32) -> Vec2 {
    let offset = target - current;
    let squared = offset.length_squared();
    if squared == 0.0 || (max_delta >= 0.0 && squared <= max_delta * max_delta) {
        target
    } else {
        current + offset / squared.sqrt() * max_delta
    }
}

pub fn lerp_vec2_unclamped(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    a + (b - a) * t
}

pub fn lerp_vec2(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    lerp_vec2_unclamped(a, b, t.clamp(0.0, 1.0))
}

pub fn approximately_vec2(a: Vec2, b: Vec2) -> bool {
    (a - b).length_squared() < 1e-5_f32.powi(2)
}

#[cfg(test)]
mod direction_tests {
    use super::*;
    #[test]
    fn direction_math_handles_opposites_tiny_vectors_and_negative_steps() {
        assert_eq!(angle_vec2(Vec2::ZERO, Vec2::Y), 0.0);
        assert_eq!(signed_angle_vec2(Vec2::X, Vec2::NEG_X), 180.0);
        assert_eq!(signed_angle_vec2(Vec2::Y, Vec2::X), -90.0);
        assert_eq!(normalize_vec2(Vec2::X * 1e-6), Vec2::ZERO);
        assert_eq!(
            move_towards_vec2(Vec2::ZERO, Vec2::X, -2.0),
            Vec2::NEG_X * 2.0
        );
        assert_eq!(lerp_vec2(Vec2::ZERO, Vec2::X, 2.0), Vec2::X);
        assert!(approximately_vec2(Vec2::ZERO, Vec2::X * 1e-6));
        assert!(!approximately_vec2(Vec2::ZERO, Vec2::X * 1e-5));
    }
}

/// Bound vector length with a signed limit. A negative limit reverses longer vectors.
pub fn clamp_magnitude_vec2(value: Vec2, limit: f32) -> Vec2 {
    let squared = value.length_squared();
    if squared > limit * limit {
        value / squared.sqrt() * limit
    } else {
        value
    }
}

pub fn reflect_vec2(direction: Vec2, normal: Vec2) -> Vec2 {
    direction - 2.0 * direction.dot(normal) * normal
}

/// Clamp comparisons in lower-then-upper order, including for reversed limits.
pub fn clamp_scalar<T: Copy + PartialOrd>(value: T, min: T, max: T) -> T {
    if value < min {
        min
    } else if value > max {
        max
    } else {
        value
    }
}

pub fn round_grid(point: Vec2) -> glam::IVec2 {
    glam::IVec2::new(round_to_int(point.x), round_to_int(point.y))
}
pub fn ceil_grid(point: Vec2) -> glam::IVec2 {
    glam::IVec2::new(ceil_to_int(point.x), ceil_to_int(point.y))
}
pub fn floor_grid(point: Vec2) -> glam::IVec2 {
    glam::IVec2::new(floor_to_int(point.x), floor_to_int(point.y))
}

pub fn distance_grid(a: glam::IVec2, b: glam::IVec2) -> f32 {
    Vec2::new(a.x.wrapping_sub(b.x) as f32, a.y.wrapping_sub(b.y) as f32).length()
}

pub fn clamp_grid(point: glam::IVec2, lower: glam::IVec2, upper: glam::IVec2) -> glam::IVec2 {
    glam::IVec2::new(
        clamp_scalar(point.x, lower.x, upper.x),
        clamp_scalar(point.y, lower.y, upper.y),
    )
}

pub fn scale_grid(point: &mut glam::IVec2, scale: glam::IVec2) {
    *point = point.wrapping_mul(scale);
}

#[cfg(test)]
mod grid_math_tests {
    use super::*;
    #[test]
    fn integer_grid_matches_windows_mono_overflow_and_reversed_limits() {
        for value in [
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            2147483648.0,
            -2147483904.0,
        ] {
            assert_eq!(
                [ceil_to_int(value), floor_to_int(value), round_to_int(value)],
                [i32::MIN; 3]
            );
        }
        assert_eq!(round_to_int(2147483520.0), 2147483520);
        assert_eq!(
            clamp_grid(
                glam::IVec2::new(5, 33),
                glam::IVec2::splat(10),
                glam::IVec2::ZERO
            ),
            glam::IVec2::new(10, 0)
        );
        let mut v = glam::IVec2::new(i32::MAX, -4);
        scale_grid(&mut v, glam::IVec2::splat(2));
        assert_eq!(v, glam::IVec2::new(-2, -8));
    }
    #[test]
    fn signed_length_limits_and_grid_rounding() {
        let v = Vec2::new(3., 4.);
        assert_eq!(clamp_magnitude_vec2(v, -2.5), v * -0.5);
        assert_eq!(clamp_magnitude_vec2(v, 6.), v);
        assert_eq!(reflect_vec2(Vec2::ONE, Vec2::X), Vec2::new(-1., 1.));
        assert_eq!(round_grid(Vec2::new(-2.5, 3.5)), glam::IVec2::new(-2, 4));
        assert_eq!(distance_grid(glam::IVec2::ZERO, glam::IVec2::new(3, 4)), 5.);
        assert_eq!(clamp_scalar(1, 3, -2), 3);
    }
}
pub mod scalar;
mod temperature_samples;

/// Two-component values with the C layout used by external math libraries.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Float2 {
    pub x: f32,
    pub y: f32,
}
impl From<Float2> for Vec2 {
    fn from(v: Float2) -> Self {
        Self::new(v.x, v.y)
    }
}
impl From<Vec2> for Float2 {
    fn from(v: Vec2) -> Self {
        Self { x: v.x, y: v.y }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Int2 {
    pub x: i32,
    pub y: i32,
}
impl From<Int2> for glam::IVec2 {
    fn from(v: Int2) -> Self {
        Self::new(v.x, v.y)
    }
}
impl From<glam::IVec2> for Int2 {
    fn from(v: glam::IVec2) -> Self {
        Self { x: v.x, y: v.y }
    }
}
pub fn planar_vec3(v: Vec2) -> glam::Vec3 {
    v.extend(0.)
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridDivisionError {
    DivideByZero,

    Overflow,
}
pub fn divide_grid(v: glam::IVec2, divisor: i32) -> Result<glam::IVec2, GridDivisionError> {
    if divisor == 0 {
        return Err(GridDivisionError::DivideByZero);
    }
    Ok(glam::IVec2::new(
        v.x.checked_div(divisor)
            .ok_or(GridDivisionError::Overflow)?,
        v.y.checked_div(divisor)
            .ok_or(GridDivisionError::Overflow)?,
    ))
}
#[cfg(test)]
mod interchange_tests {
    use super::*;
    #[test]
    fn signed_division_and_vector_interchange_preserve_components() {
        let v = glam::IVec2::new(-7, 5);
        assert_eq!(divide_grid(v, 2), Ok(glam::IVec2::new(-3, 2)));
        assert_eq!(divide_grid(v, 0), Err(GridDivisionError::DivideByZero));
        assert_eq!(
            divide_grid(glam::IVec2::new(0, i32::MIN), -1),
            Err(GridDivisionError::Overflow)
        );
        assert_eq!(glam::IVec2::from(Int2::from(v)), v);
        let v = Vec2::new(-0., f32::from_bits(0x7fc01234));
        let p = planar_vec3(Float2::from(v).into());
        assert_eq!(p.to_array().map(f32::to_bits), [0x80000000, 0x7fc01234, 0]);
        assert_eq!(std::mem::size_of::<Float2>(), 8);
        assert_eq!(std::mem::size_of::<Int2>(), 8);
    }
}
