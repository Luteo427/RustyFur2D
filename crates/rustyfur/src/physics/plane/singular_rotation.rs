// Rotation from the Jacobi/QR 3x3 SVD of McAdams et al. (UW TR1690, 2011).
use glam::{Mat3, Quat, Vec3};

fn half_angle_rotation(axis: Vec3, sin: f32, cos: f32) -> Quat {
    let q = Quat::from_xyzw(axis.x * sin, axis.y * sin, axis.z * sin, cos);
    q * q.length().recip()
}

// The reduction order matters when two singular values tie. A single
// bit in the off-diagonal terms can select a different reflection axis.
fn product(a: Mat3, b: Mat3) -> Mat3 {
    let col = |v: Vec3| (a.y_axis * v.y + a.z_axis * v.z) + a.x_axis * v.x;
    Mat3::from_cols(col(b.x_axis), col(b.y_axis), col(b.z_axis))
}

pub(super) fn rotation(basis: Mat3) -> Quat {
    // Five cyclic Jacobi sweeps choose the right singular vectors, including
    // the deterministic quarter-turn choice for an ambiguous pair.
    let mut gram = product(basis.transpose(), basis);
    let mut right = Quat::IDENTITY;
    for _ in 0..5 {
        for (i, j, axis) in [(0, 1, Vec3::Z), (1, 2, Vec3::X), (2, 0, Vec3::Y)] {
            let gap = 2.0 * (gram.col(i)[i] - gram.col(j)[j]);
            let off = gram.col(i)[j];
            let turn = if 5.828427 * off * off < gap * gap {
                half_angle_rotation(axis, off, gap)
            } else {
                half_angle_rotation(axis, 0.38268343, 0.9238795)
            };
            right *= turn;
            let step = Mat3::from_quat(turn);
            gram = product(product(step.transpose(), gram), step);
        }
    }

    let mut sorted = product(basis, Mat3::from_quat(right));
    for (i, j, axis) in [(0, 1, Vec3::Z), (0, 2, Vec3::NEG_Y), (1, 2, Vec3::X)] {
        let a = sorted.col(i);
        let b = sorted.col(j);
        if a.length_squared() < b.length_squared() {
            *sorted.col_mut(i) = b;
            *sorted.col_mut(j) = -a;
            right *= half_angle_rotation(axis, 1.0, 1.0);
        }
    }
    // QR factorization selects the left rotation even if a diagonal vanishes.
    let mut left = Quat::IDENTITY;
    for (col, row, axis) in [(0, 1, Vec3::Z), (0, 2, Vec3::NEG_Y), (1, 2, Vec3::X)] {
        let diagonal = sorted.col(col)[col];
        let off = sorted.col(col)[row];
        let length = (diagonal * diagonal + off * off).sqrt();
        let mut cosine = diagonal.abs() + length.max(1e-15);
        let mut sine = if length > 1e-15 { off } else { 0.0 };
        if diagonal < 0.0 {
            std::mem::swap(&mut cosine, &mut sine);
        }
        let turn = half_angle_rotation(axis, sine, cosine);
        left *= turn;
        sorted = product(Mat3::from_quat(turn.conjugate()), sorted);
    }
    // Keep cancellation in the projected quaternion consistent with
    // the scene transform. Zero twist and an undefined twist are distinct.
    let mut q = left * right.conjugate();
    q.y = left.x * right.z - left.z * right.x - left.w * right.y + left.y * right.w;
    q.w = left.w * right.w + left.x * right.x + left.z * right.z + left.y * right.y;
    q.z = -left.w * right.z + left.y * right.x + left.z * right.w - left.x * right.y;
    q * q.length().recip()
}
