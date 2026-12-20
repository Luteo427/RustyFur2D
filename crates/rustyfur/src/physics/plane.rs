mod singular_rotation;
use super::geometry::PhysicsPose2D;
use anyhow::{Result, ensure};
use glam::{Affine2, Mat4, Quat, Vec2, Vec3};

/// The sign of lossy X scale follows the expanded 3x3 determinant. Factoring
/// it into a cross product changes the sign for almost-coplanar columns.
fn lossy_scale(basis: glam::Mat3) -> Vec3 {
    let [a, b, c] = [basis.x_axis, basis.y_axis, basis.z_axis];
    let determinant = c.y * b.x * a.z + b.y * a.x * c.z + c.x * a.y * b.z
        - c.x * b.y * a.z - b.x * a.y * c.z - c.y * a.x * b.z;
    let x = a.length();
    Vec3::new(if determinant < 0.0 { -x } else { x }, b.length(), c.length())
}

/// Invert a scene matrix using partial pivots. The reverse order of back
/// substitution matters for signed scales when a custom plane is nearly flat.
fn inverse_scene_matrix(matrix: Mat4) -> Option<Mat4> {
    let mut rows = [[0.0; 8]; 4];
    for (i, row) in rows.iter_mut().enumerate() {
        row[..4].copy_from_slice(&matrix.row(i).to_array());
        row[4 + i] = 1.0;
    }
    for col in 0..4 {
        let mut pivot = col;
        for r in col + 1..4 {
            if f32::abs(rows[r][col]) > f32::abs(rows[pivot][col]) {
                pivot = r;
            }
        }
        if rows[pivot][col] == 0.0 {
            return None;
        }
        rows.swap(col, pivot);
        let pivot_row = rows[col];
        for row in &mut rows[col + 1..] {
            let factor = row[col] / pivot_row[col];
            for j in col + 1..8 {
                row[j] -= factor * pivot_row[j];
            }
        }
    }
    for i in (0..4).rev() {
        let inverse_pivot = rows[i][i].recip();
        for j in (i + 1..4).rev() {
            let factor = rows[i][j];
            for k in 4..8 {
                rows[i][k] -= factor * rows[j][k];
            }
        }
        for value in &mut rows[i][4..] {
            *value *= inverse_pivot;
        }
    }
    Some(Mat4::from_cols_array(&std::array::from_fn(|i| rows[i % 4][4 + i / 4])))
}

/// Proper rotation closest to the affine basis, including reflected and sheared bases.
fn matrix_rotation(matrix: Mat4) -> Quat {
    let basis = glam::Mat3::from_mat4(matrix);
    // A non-finite basis has no extractable rotation. Preserve translation
    // and per-axis lossy scale independently, without passing NaNs to SVD.
    if !basis.is_finite() {
        return Quat::IDENTITY;
    }
    // Unity takes a direct matrix-to-quaternion path near unit determinant, even for shear.
    if (basis.determinant() - 1.).abs() < 1e-6 {
        let raw = nalgebra::Matrix3::from_column_slice(&basis.to_cols_array());
        let rotation = nalgebra::Rotation3::from_matrix_unchecked(raw);
        let quaternion = nalgebra::UnitQuaternion::from_rotation_matrix(&rotation).into_inner();
        return Quat::from_xyzw(quaternion.i, quaternion.j, quaternion.k, quaternion.w).normalize();
    }
    let largest = basis.to_cols_array().into_iter().map(f32::abs).fold(0., f32::max);
    if largest == 0.0 {
        return singular_rotation::rotation(basis);
    }
    let scaled = glam::Mat3::from_cols_array(&basis.to_cols_array().map(|x| x / largest));
    let det = scaled.determinant();
    // A reflected basis needs the same singular vector ordering as a
    // collapsed basis, even when its determinant is far from zero.
    if det < 1e-6 {
        // Prevent overflow in the Jacobi normal equations for very large bases.
        return singular_rotation::rotation(if largest > 1e8 { scaled } else { basis });
    }
    let columns = basis.to_cols_array().map(f64::from);
    let matrix = nalgebra::Matrix3::from_column_slice(&columns);
    let factors = matrix.svd(true, true);
    let mut u = factors.u.expect("requested left singular vectors");
    let vt = factors.v_t.expect("requested right singular vectors");
    if u.determinant() * vt.determinant() < 0. {
        u.column_mut(2).neg_mut();
    }
    let rotation = u * vt;
    let basis = glam::Mat3::from_cols_array(&std::array::from_fn(|i| rotation.as_slice()[i] as f32));
    Quat::from_mat3(&basis).normalize()
}

/// Orthonormal XY basis embedded in a scene. Positive rotation follows x cross y.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SimulationPlane2D {
    origin: Vec3,
    x: Vec3,
    y: Vec3,
    normal: Vec3,
}
impl SimulationPlane2D {
    pub const XY: Self = Self {
        origin: Vec3::ZERO,
        x: Vec3::X,
        y: Vec3::Y,
        normal: Vec3::Z,
    };
    pub const XZ: Self = Self {
        origin: Vec3::ZERO,
        x: Vec3::X,
        y: Vec3::Z,
        normal: Vec3::NEG_Y,
    };
    pub const YZ: Self = Self {
        origin: Vec3::ZERO,
        x: Vec3::Y,
        y: Vec3::Z,
        normal: Vec3::X,
    };
    pub const ZY: Self = Self {
        origin: Vec3::ZERO,
        x: Vec3::Z,
        y: Vec3::Y,
        normal: Vec3::NEG_X,
    };
    pub fn from_axes(origin: Vec3, x: Vec3, y: Vec3) -> Result<Self> {
        ensure!(origin.is_finite(), "Invalid plane origin");
        let x = x
            .try_normalize()
            .ok_or_else(|| anyhow::anyhow!("Invalid first axis"))?;
        let normal = x
            .cross(y)
            .try_normalize()
            .ok_or_else(|| anyhow::anyhow!("Collinear plane axes"))?;
        let y = normal.cross(x);
        Ok(Self {
            origin,
            x,
            y,
            normal,
        })
    }
    pub fn axes(self) -> (Vec3, Vec3, Vec3) {
        (self.x, self.y, self.normal)
    }
    pub fn project_vector(self, v: Vec3) -> Vec2 {
        Vec2::new(v.dot(self.x), v.dot(self.y))
    }
    pub fn project(self, p: Vec3) -> Vec2 {
        self.project_vector(p - self.origin)
    }
    pub fn swizzle(self, v: Vec3) -> Vec3 {
        self.project_vector(v).extend(v.dot(self.normal))
    }
    pub fn lift(self, p: Vec2, previous: Vec3) -> Vec3 {
        self.origin
            + self.x * p.x
            + self.y * p.y
            + self.normal * (previous - self.origin).dot(self.normal)
    }
    pub fn rotation(self, radians: f32) -> Quat {
        Quat::from_axis_angle(self.normal, radians)
    }
    pub fn angle(self, q: Quat) -> Option<f32> {
        let v = self.project_vector(q * self.x).try_normalize()?;
        Some(v.y.atan2(v.x))
    }
    pub fn rotate_preserving_tilt(self, q: Quat, radians: f32) -> Option<Quat> {
        Some((self.rotation(radians - self.angle(q)?) * q).normalize())
    }
    pub fn angular_step(self, radians_per_second: f32, dt: f32) -> Quat {
        self.rotation(radians_per_second * dt)
    }
    pub fn pose(self, p: Vec3, q: Quat) -> Option<PhysicsPose2D> {
        Some(PhysicsPose2D {
            position: self.project(p),
            radians: self.angle(q)?,
        })
    }
    pub fn matrix(self, m: Mat4) -> Affine2 {
        let x = self.project_vector(m.transform_vector3(self.x));
        let y = self.project_vector(m.transform_vector3(self.y));
        Affine2::from_mat2_translation(
            glam::Mat2::from_cols(x, y),
            self.project(m.transform_point3(self.origin)),
        )
    }
    pub fn relative_matrix(self, parent: Mat4, child: Mat4) -> Option<Affine2> {
        let p = self.matrix(parent);
        if p.matrix2.determinant().abs() <= f32::EPSILON {
            return None;
        }
        Some(p.inverse() * self.matrix(child))
    }
}

/// Axis order of a Unity PhysicsWorld transform plane. Custom plane coordinates
/// are XY in the custom transform's own space.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PhysicsAxes2D {
    #[default]
    XY,
    XZ,
    ZY,
    Custom,
}

/// A custom simulation plane takes local XY through translation, Unity's Z-X-Y
/// Euler rotation (degrees), and uniform scale into scene coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CustomPhysicsPlane2D {
    to_scene: Mat4,
    from_scene: Mat4,
    rotation: Quat,
}
impl Default for CustomPhysicsPlane2D {
    fn default() -> Self {
        Self {
            to_scene: Mat4::IDENTITY,
            from_scene: Mat4::IDENTITY,
            rotation: Quat::IDENTITY,
        }
    }
}
impl CustomPhysicsPlane2D {
    pub fn new(translation: Vec3, euler_degrees: Vec3, scale: f32) -> Result<Self> {
        ensure!(
            translation.is_finite() && euler_degrees.is_finite() && scale.is_finite(),
            "Invalid custom simulation plane"
        );
        let v = euler_degrees * (std::f32::consts::PI / 180.);
        let rotation = Quat::from_euler(glam::EulerRot::YXZ, v.y, v.x, v.z);
        let to_scene = Mat4::from_scale_rotation_translation(
            Vec3::splat(scale.clamp(0.001, 10.)),
            rotation,
            translation,
        );
        Ok(Self {
            rotation,
            to_scene,
            from_scene: inverse_scene_matrix(to_scene).ok_or_else(|| anyhow::anyhow!("Invalid custom plane matrix"))?,
        })
    }
    pub fn to_scene_matrix(self) -> Mat4 {
        self.to_scene
    }
    pub fn from_scene_matrix(self) -> Mat4 {
        self.from_scene
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum ScenePhysicsPlane2D {
    #[default]
    XY,
    XZ,
    ZY,
    Custom(CustomPhysicsPlane2D),
}
impl ScenePhysicsPlane2D {
    fn axes(self) -> PhysicsAxes2D {
        match self {
            Self::XY | Self::Custom(_) => PhysicsAxes2D::XY,
            Self::XZ => PhysicsAxes2D::XZ,
            Self::ZY => PhysicsAxes2D::ZY,
        }
    }
    pub fn project(self, position: Vec3) -> Vec2 {
        match self {
            Self::Custom(p) => p.from_scene.transform_point3(position).truncate(),
            _ => self.axes().swizzle(position).truncate(),
        }
    }
    /// For a custom plane, the reference Z is the depth in plane coordinates.
    pub fn lift(self, position: Vec2, reference: Vec3) -> Vec3 {
        match self {
            Self::Custom(p) => p.to_scene.transform_point3(position.extend(reference.z)),
            _ => self.axes().basis().lift(position, reference),
        }
    }
    pub(crate) fn tween_pose(self, pose: PhysicsPose2D, from: (Vec3, Quat), fast_2d: bool) -> Result<(Vec3, Quat)> {
        if let Self::Custom(custom) = self {
            let position = custom.to_scene.transform_point3(pose.position.extend(0.));
            return Ok((position, custom.rotation * Quat::from_rotation_z(pose.radians)));
        }
        let axes = self.axes();
        let rotation = if fast_2d { axes.basis().rotation(pose.radians) }
            else { axes.replace_twist(from.1, pose.radians)? };
        Ok((self.lift(pose.position, from.0), rotation))
    }

    pub(crate) fn extrapolate_scene(self, pose: PhysicsPose2D, from: (Vec3, Quat), velocity: Vec2,
        angular_velocity: f32, seconds: f32) -> Result<(Vec3, Quat)> {
        let travel = velocity * seconds;
        if matches!(self, Self::Custom(_)) {
            let next = PhysicsPose2D {
                position: pose.position + travel,
                radians: pose.radians + (angular_velocity * seconds).atan(),
            };
            return self.tween_pose(next, from, true);
        }
        let axes = self.axes();
        let position = from.0 + axes.swizzle(travel.extend(0.));
        Ok((position, axes.angular_velocity_quaternion(angular_velocity, seconds) * from.1))
    }

    pub fn twist(self, rotation: Quat) -> Result<f32> {
        ensure!(rotation.is_normalized(), "Invalid rotation");
        let rotation = match self {
            Self::Custom(p) => p.rotation.conjugate() * rotation,
            _ => rotation,
        };
        let q = if rotation.w < 0. { -rotation } else { rotation };
        let projected = match self {
            Self::XY | Self::Custom(_) => q.z,
            Self::XZ => -q.y,
            Self::ZY => -q.x,
        };
        if projected == 0.0 && q.w == 0.0 {
            return Ok(f32::NAN);
        }
        Ok(2.0 * super::math::atan2(projected, q.w))
    }
    /// Relative physics translation and twist, plus the child's in-plane lossy scale.
    /// Both inputs are scene local-to-world TRS matrices.
    pub fn relative_pose(self, parent: Mat4, child: Mat4) -> Result<(PhysicsPose2D, Vec3)> {
        for m in [parent, child] {
            ensure!(
                m.row(3).truncate() == Vec3::ZERO
                    && m.w_axis.w.abs() == 1.0,
                "Expected affine transforms"
            );
        }
        let (parent, child, plane) = match self {
            Self::Custom(p) => {
                // Round once per component after changing basis. Intermediate f32
                // rounding can reverse the scale sign on a collapsed child axis.
                let from_scene = p.from_scene.as_dmat4();
                ((parent.as_dmat4() * from_scene).as_mat4(),
                 (child.as_dmat4() * from_scene).as_mat4(), Self::XY)
            },
            _ => (parent, child, self),
        };
        let inverse = inverse_scene_matrix(parent).unwrap_or(Mat4::ZERO);
        let basis = glam::Mat3::from_mat4(child);
        let scale = lossy_scale(basis);
        let point = child.w_axis.truncate().extend(1.0).as_dvec4();
        let point = (inverse.as_dmat4() * point).as_vec4();
        let position = if point.w == 0.0 { Vec3::NAN } else { point.truncate() / point.w };
        let rotation = (matrix_rotation(inverse) * matrix_rotation(child)).normalize();
        Ok((
            PhysicsPose2D {
                position: plane.project(position),
                radians: plane.twist(rotation)?,
            },
            plane.axes().swizzle(scale),
        ))
    }
    pub fn relative_pose_matrix(self, parent: Mat4, child: Mat4) -> Result<Mat4> {
        self.relative_pose_matrix_with_scale(parent, child, true)
    }
    /// The Unity 6000.5.11f1 matrix overload retains child scale for both flag values.
    pub fn relative_pose_matrix_with_scale(self, parent: Mat4, child: Mat4, _use_scale: bool) -> Result<Mat4> {
        let (pose, scale) = self.relative_pose(parent, child)?;
        let rotation = if pose.radians.is_finite() { Quat::from_rotation_z(pose.radians) } else { Quat::IDENTITY };
        Ok(Mat4::from_scale_rotation_translation(
            scale,
            rotation,
            pose.position.extend(0.),
        ))
    }
    pub fn pose(self, transform: &crate::components::Transform) -> Result<PhysicsPose2D> {
        Ok(PhysicsPose2D {
            position: self.project(transform.position),
            radians: self.twist(transform.rotation)?,
        })
    }
}
/// Scene rotation tracks reflections in ancestor scales independently of matrix shear.
struct HierarchyTransform {
    matrix: Mat4,
    rotation: Quat,
    local_scale: Vec3,
}
impl HierarchyTransform {
    fn read(world: &hecs::World, mut entity: hecs::Entity) -> Result<Self> {
        use crate::components::{SceneParent, Transform};
        if let Some(state)=crate::hierarchy::affine::saved(world,entity){
            return Ok(Self{matrix:state.matrix,rotation:state.pose.rotation,local_scale:state.local.scale});
        }
        let mut chain = Vec::new();
        let mut visited = std::collections::HashSet::new();
        loop {
            ensure!(visited.insert(entity), "Cycle in transform hierarchy");
            chain.push(*world.get::<&Transform>(entity)?);
            let Ok(parent) = world.get::<&SceneParent>(entity) else { break };
            entity = parent.0;
        }
        let local_scale = chain[0].scale;
        let mut matrix = Mat4::IDENTITY;
        let mut rotation = Quat::IDENTITY;
        let mut signs = Vec3::ONE;
        for local in chain.into_iter().rev() {
            matrix *= Mat4::from_scale_rotation_translation(local.scale, local.rotation, local.position);
            let axis = local.rotation.xyz() * signs * (signs.x * signs.y * signs.z);
            rotation = (rotation * Quat::from_xyzw(axis.x, axis.y, axis.z, local.rotation.w)).normalize();
            signs *= local.scale.signum();
        }
        Ok(Self { matrix, rotation, local_scale })
    }
    fn lossy_scale(&self) -> Vec3 {
        let basis = glam::Mat3::from_quat(self.rotation).transpose() * glam::Mat3::from_mat4(self.matrix);
        Vec3::new(basis.x_axis.x, basis.y_axis.y, basis.z_axis.z)
    }
}
impl PhysicsAxes2D {
    /// Computes the physics transform between two scene entities, retaining ancestor scale.
    pub fn relative_transform_matrix(
        self, world: &hecs::World, from: hecs::Entity, to: hecs::Entity, use_scale: bool,
    ) -> Result<Mat4> {
        let target = HierarchyTransform::read(world, to)?;
        if from == to {
            return Ok(if use_scale { Mat4::from_scale(self.swizzle(target.lossy_scale())) } else { Mat4::IDENTITY });
        }
        let source = HierarchyTransform::read(world, from)?;
        let plane = match self {
            Self::XY => ScenePhysicsPlane2D::XY,
            Self::XZ => ScenePhysicsPlane2D::XZ,
            Self::ZY => ScenePhysicsPlane2D::ZY,
            Self::Custom => anyhow::bail!("Separate transforms require a principal physics plane"),
        };
        let inverse = self.basis().rotation(-plane.twist(source.rotation)?);
        let translation = inverse * -self.swizzle(source.matrix.w_axis.truncate());
        let mut matrix = target.matrix;
        if !use_scale {
            if target.local_scale.cmpeq(Vec3::ZERO).any() {
                return Ok(Mat4::ZERO);
            }
            matrix *= Mat4::from_scale(target.local_scale.recip());
        }
        Ok(Mat4::from_rotation_translation(inverse, translation) * self.swizzle_matrix(matrix))
    }
    /// Replace the in-plane twist while retaining the reference quaternion's tilt.
    pub fn replace_twist(self, reference: Quat, radians: f32) -> Result<Quat> {
        ensure!(
            self != Self::Custom && reference.is_normalized() && radians.is_finite(),
            "Expected a principal plane and a valid rotation"
        );
        let q = if reference.w < 0. {
            -reference
        } else {
            reference
        };
        let plane = self.basis();
        let angle = 2. * q.xyz().dot(plane.normal).atan2(q.w);
        Ok((plane.rotation(radians - angle) * q).normalize())
    }

    pub fn write_scene_pose(
        self,
        transform: &mut crate::components::Transform,
        pose: PhysicsPose2D,
        preserve_tilt: bool,
    ) -> Result<()> {
        ensure!(
            pose.position.is_finite() && pose.radians.is_finite(),
            "Invalid physics pose"
        );
        let plane = self.basis();
        let rotation = if preserve_tilt {
            self.replace_twist(transform.rotation, pose.radians)?
        } else {
            plane.rotation(pose.radians)
        };
        transform.position = plane.lift(pose.position, transform.position);
        transform.rotation = rotation;
        Ok(())
    }
    pub fn basis(self) -> SimulationPlane2D {
        match self {
            Self::XY | Self::Custom => SimulationPlane2D::XY,
            Self::XZ => SimulationPlane2D::XZ,
            Self::ZY => SimulationPlane2D::ZY,
        }
    }

    pub fn rotation_axes(self) -> Vec3 {
        self.basis().normal.abs()
    }
    pub fn translation_axes(self) -> Vec3 {
        Vec3::ONE - self.rotation_axes()
    }
    pub fn ignored_translation(self, position: Vec3) -> f32 {
        match self {
            Self::XY | Self::Custom => position.z,
            Self::XZ => position.y,
            Self::ZY => position.x,
        }
    }
    pub fn swizzle(self, vector: Vec3) -> Vec3 {
        match self {
            Self::XY | Self::Custom => vector,
            Self::XZ => Vec3::new(vector.x, vector.z, vector.y),
            Self::ZY => Vec3::new(vector.z, vector.y, vector.x),
        }
    }
    pub fn swizzle4(self, vector: glam::Vec4) -> glam::Vec4 {
        self.swizzle(vector.truncate()).extend(vector.w)
    }
    pub fn swizzle_matrix(self, mut matrix: Mat4) -> Mat4 {
        matrix.w_axis = self.swizzle4(matrix.w_axis);
        matrix
    }
    pub fn angular_velocity_quaternion(self, velocity: f32, delta_time: f32) -> Quat {
        if velocity.abs() < 1e-5 {
            return Quat::IDENTITY;
        }
        Quat::from_axis_angle(self.rotation_axes(), velocity * delta_time).normalize()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn relative_entity_matrix_keeps_parent_scale_and_compares_entity_identity() -> Result<()> {
        use crate::components::{SceneParent, Transform};
        let mut world = hecs::World::new();
        let parent = world.spawn((Transform {
            position: Vec3::new(4., 5., 6.),
            rotation: Quat::IDENTITY,
            scale: Vec3::new(-2., 3., 4.),
        },));
        let local = Transform {
            position: Vec3::X,
            rotation: Quat::from_rotation_z(std::f32::consts::FRAC_PI_2),
            scale: Vec3::new(5., 6., 7.),
        };
        let child = world.spawn((local, SceneParent(parent)));
        let duplicate = world.spawn((local, SceneParent(parent)));
        let actual = PhysicsAxes2D::XY.relative_transform_matrix(&world, parent, child, false)?;
        let expected = Mat4::from_cols(
            (3. * Vec3::Y).extend(0.), (2. * Vec3::X).extend(0.),
            (4. * Vec3::Z).extend(0.), (-2. * Vec3::X).extend(1.),
        );
        assert!(actual.abs_diff_eq(expected, 1e-5));
        assert!(PhysicsAxes2D::Custom.relative_transform_matrix(&world, child, duplicate, false).is_err());
        assert_eq!(PhysicsAxes2D::Custom.relative_transform_matrix(&world, child, child, false)?, Mat4::IDENTITY);
        assert!(PhysicsAxes2D::XZ.relative_transform_matrix(&world, child, child, true)?
            .abs_diff_eq(Mat4::from_scale(Vec3::new(-15., 28., 12.)), 1e-5));
        Ok(())
    }
    #[test]
    fn relative_pose_uses_affine_rotation_and_keeps_scale_for_both_matrix_modes() -> Result<()> {
        let mut child = Mat4::IDENTITY;
        child.y_axis.x = 0.5;
        child.w_axis.x = 3.;
        let plane = ScenePhysicsPlane2D::XY;
        let (pose, scale) = plane.relative_pose(Mat4::IDENTITY, child)?;
        assert_eq!(pose.position, Vec2::X * 3.);
        assert!((pose.radians + 0.248710051).abs() < 2e-6);
        assert!(scale.abs_diff_eq(Vec3::new(1., 1.118034, 1.), 1e-6));
        assert_eq!(plane.relative_pose_matrix_with_scale(Mat4::IDENTITY, child, false)?,
            plane.relative_pose_matrix(Mat4::IDENTITY, child)?);
        // A reflection on Z has negative lossy X scale. Its nearest proper
        // rotation corrects the shortest axis, which is Z for these lengths.
        let reflected = Mat4::from_scale(Vec3::new(3., 2., -1.));
        let (pose, scale) = plane.relative_pose(Mat4::IDENTITY, reflected)?;
        assert!(pose.radians.abs() < 1e-6);
        assert_eq!(scale, Vec3::new(-3., 2., 1.));
        Ok(())
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn projected_quaternion_twist_matches_unity_bits() -> Result<()> {
        let planes = [ScenePhysicsPlane2D::XY, ScenePhysicsPlane2D::XZ, ScenePhysicsPlane2D::ZY];
        for row in include_str!("testdata/unity_projected_twist.txt").lines() {
            let mut words = row.split_whitespace();
            let plane = planes[words.next().unwrap().parse::<usize>().unwrap()];
            let mut next = || u32::from_str_radix(words.next().unwrap(), 16).unwrap();
            let q = Quat::from_array(std::array::from_fn(|_| f32::from_bits(next())));
            assert_eq!(plane.twist(q)?.to_bits(), next(), "{row}");
        }
        Ok(())
    }

    #[test]
    fn reference_inverses_round_like_unity() {
        for row in include_str!("testdata/unity_scene_inverses.txt").lines() {
            let values: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let matrix = Mat4::from_cols_array(values[..16].try_into().unwrap());
            let inverse = inverse_scene_matrix(matrix).unwrap().to_cols_array();
            for (actual, expected) in inverse.iter().zip(&values[16..]) {
                assert_eq!(actual.to_bits(), expected.to_bits());
            }
        }
    }

    #[test]
    fn reflected_xy_keeps_planar_twist_when_singular_values_tie() -> Result<()> {
        let mut matched = 0;
        for row in include_str!("testdata/unity_reflected_xy.txt").lines()
            .chain(include_str!("testdata/unity_reflected_more.txt").lines()) {
            let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let child = Mat4::from_cols(
                glam::vec4(v[0], v[1], 0., 0.), glam::vec4(v[2], v[3], 0., 0.),
                glam::vec4(0., 0., v[4], 0.), glam::Vec4::W,
            );
            let (pose, _) = ScenePhysicsPlane2D::XY.relative_pose(Mat4::IDENTITY, child)?;
            let diff = (pose.radians - v[5]).abs();
            if (v[5].is_nan() && pose.radians.is_nan()) || diff < 1e-4 || (diff - std::f32::consts::TAU).abs() < 1e-4 {
                matched += 1;
            }
        }
        eprintln!("reflected xy {matched}/2700");
        assert_eq!(matched, 2700);
        Ok(())
    }

    #[test]
    fn relative_pose_and_matrix_match_all_reflected_planes() -> Result<()> {
        use ScenePhysicsPlane2D::{XY, XZ, ZY};
        let equal = |x: f32, y: f32| (x-y).abs() < 1e-4 || (x.is_nan() && y.is_nan());
        let same_angle = |x: f32, y: f32| equal(x,y) || equal((x-y).abs(), std::f32::consts::TAU);
        let mut counts = [0; 3];
        for row in include_str!("testdata/unity_reflected_planes.txt").lines() {
            let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let index = v[0] as usize;
            let basis = glam::Mat3::from_cols_array(v[1..10].try_into().unwrap());
            let (pose, _) = [XY, XZ, ZY][index].relative_pose(Mat4::IDENTITY, Mat4::from_mat3(basis))?;
            assert!(same_angle(pose.radians, v[10]), "{row} {pose:?}");
            counts[index] += 1;
        }
        assert_eq!(counts, [600; 3]);
        counts = [0; 3];
        for row in include_str!("testdata/unity_relative_planes.txt").lines() {
            let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let index = v[0] as usize;
            let plane = [XY, XZ, ZY][index];
            let parent = Mat4::from_cols_array(v[1..17].try_into().unwrap());
            let child = Mat4::from_cols_array(v[17..33].try_into().unwrap());
            let m = plane.relative_pose_matrix(parent, child)?.to_cols_array();
            assert!(m.iter().zip(&v[33..49]).all(|(&x,&y)| equal(x,y)), "{row} {m:?}");
            let (pose, scale) = plane.relative_pose(parent, child)?;
            assert!(equal(pose.position.x,v[49]) && equal(pose.position.y,v[50]), "{row}");
            assert!(same_angle(pose.radians,v[51]), "{row} {pose:?}");
            assert!(equal(scale.x,v[52]) && equal(scale.y,v[53]), "{row}");
            counts[index] += 1;
        }
        assert_eq!(counts, [432; 3]);
        Ok(())
    }

    #[test]
    fn relative_pose_special_values() -> Result<()> {
        let mut bad = Vec::new();
        let same = |a:f32,b:f32| a==b || (a.is_nan() && b.is_nan()) || (a-b).abs()<0.0001;
        for row in include_str!("testdata/unity_relative_special.txt").lines() {
            let v: Vec<f32> = row.split_whitespace().map(|s|s.parse().unwrap()).collect();
            let mut input = [Mat4::IDENTITY;2];
            input[v[2] as usize].as_mut()[v[1] as usize] = v[0];
            let [a,b]=input;
            let plane=ScenePhysicsPlane2D::XY;
            let (pose, scale)=plane.relative_pose(a,b)?;
            let m=plane.relative_pose_matrix(a,b)?.to_cols_array();
            let actual=[pose.position.x,pose.position.y,pose.radians,scale.x,scale.y,m[0],m[5],m[10],m[4],m[1],m[8],m[9]];
            if !actual.iter().zip(&v[3..]).all(|(&x,&y)|same(x,y)) {
                bad.push(format!("{row} -> {actual:?}"));
            }
        }
        assert!(bad.is_empty(),"{}",bad.join("\n"));
        Ok(())
    }

    #[test]
    fn relative_position_uses_signed_homogeneous_coordinate() -> Result<()> {
        let mut parent = Mat4::from_translation(Vec3::new(2., 3., 4.));
        parent.w_axis.w = -1.0;
        let child = Mat4::from_translation(Vec3::new(5., 8., 2.));
        let (pose, _) = ScenePhysicsPlane2D::XY.relative_pose(parent, child)?;
        assert_eq!(pose.position, Vec2::new(-7., -11.));
        parent.x_axis.w = 1e-7;
        assert!(ScenePhysicsPlane2D::XY.relative_pose(parent, child).is_err());
        Ok(())
    }

    #[test]
    fn undefined_twist_preserves_matrix_scale_and_translation() -> Result<()> {
        let plane = ScenePhysicsPlane2D::XZ;
        let child = Mat4::from_translation(Vec3::new(3., 2., 4.))
            * Mat4::from_scale(Vec3::new(-1., -1., 1.));
        let (pose, scale) = plane.relative_pose(Mat4::IDENTITY, child)?;
        assert!(pose.radians.is_nan());
        let expected = Mat4::from_translation(pose.position.extend(0.)) * Mat4::from_scale(scale);
        assert_eq!(plane.relative_pose_matrix(Mat4::IDENTITY, child)?, expected);
        Ok(())
    }

    #[test]
    fn singular_reference_and_collapsed_child_match_unity() -> Result<()> {
        let planes = [ScenePhysicsPlane2D::XY, ScenePhysicsPlane2D::XZ, ScenePhysicsPlane2D::ZY];
        let close = |actual: f32, expected: f32| {
            actual.is_nan() && expected.is_nan() || (actual - expected).abs() <= 1e-4
        };
        for row in include_str!("testdata/unity_singular_relative.txt").lines() {
            let v: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let matrix = |offset: usize| Mat4::from_cols_array(v[offset..offset+16].try_into().unwrap());
            let (plane, parent, child) = (planes[v[0] as usize], matrix(1), matrix(17));
            let (pose, scale) = plane.relative_pose(parent, child)?;
            let actual = [pose.position.x, pose.position.y, pose.radians, scale.x, scale.y];
            assert!(actual.into_iter().zip(&v[33..38]).all(|(a,&b)| close(a,b)), "{row}");
            for (flag, offset) in [(true,38), (false,54)] {
                let result = plane.relative_pose_matrix_with_scale(parent,child,flag)?;
                assert!(result.to_cols_array().into_iter().zip(&v[offset..offset+16])
                    .all(|(a,&b)| close(a,b)), "{row}");
            }
        }
        Ok(())
    }

    #[test]
    fn lossy_scale_sign_matches_unity_for_nearly_flat_bases() {
        for row in include_str!("testdata/unity_flat_basis_scale.txt").lines() {
            let values: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let basis = glam::Mat3::from_cols_array(values[..9].try_into().unwrap());
            assert_eq!(lossy_scale(basis).x.to_bits(), values[9].to_bits(), "{row}");
        }
    }

    #[test]
    fn flat_child_transforms_match_unity_pose_and_matrices() -> Result<()> {
        let custom = CustomPhysicsPlane2D::new(Vec3::new(4., 5., 6.), Vec3::new(20., 50., 70.), 2.)?;
        let planes = [ScenePhysicsPlane2D::XY, ScenePhysicsPlane2D::XZ,
            ScenePhysicsPlane2D::ZY, ScenePhysicsPlane2D::Custom(custom)];
        for row in include_str!("testdata/unity_flat_child_matrices.txt").lines() {
            let values: Vec<f32> = row.split_whitespace().map(|n| n.parse().unwrap()).collect();
            let plane = planes[values[0] as usize];
            let matrix = |offset: usize| Mat4::from_cols_array(values[offset..offset+16].try_into().unwrap());
            let parent = matrix(2);
            let child = matrix(18);
            let (pose, scale) = plane.relative_pose(parent, child)?;
            assert!(pose.position.abs_diff_eq(Vec2::new(values[34], values[35]), 1e-4), "{row}");
            assert!((pose.radians-values[36]).abs() < 1e-4, "{row}");
            let expected_scale = Vec2::new(values[37], values[38]);
            assert!(scale.truncate().abs_diff_eq(expected_scale, 1e-4), "{row}");
            for (flag, offset) in [(true,39), (false,55)] {
                assert!(plane.relative_pose_matrix_with_scale(parent,child,flag)?.abs_diff_eq(matrix(offset), 1e-4), "{row}");
            }
        }
        Ok(())
    }

    #[test]
    fn relative_scene_pose_preserves_child_scale_and_converts_plane_axes() -> Result<()> {
        let parent = Mat4::from_translation(Vec3::new(1., 2., 3.));
        let child = Mat4::from_scale_rotation_translation(
            Vec3::new(2., 3., 4.),
            Quat::from_rotation_y(0.3),
            Vec3::new(5., 6., 7.),
        );
        let (pose, scale) = ScenePhysicsPlane2D::XZ.relative_pose(parent, child)?;
        assert!(pose.position.abs_diff_eq(Vec2::splat(4.), 1e-6));
        assert!((pose.radians + 0.3).abs() < 1e-5);
        assert!(scale.abs_diff_eq(Vec3::new(2., 4., 3.), 1e-5));
        assert!(
            ScenePhysicsPlane2D::XY
                .relative_pose(Mat4::ZERO, child)
                .is_err()
        );
        Ok(())
    }
    #[test]
    fn custom_plane_supports_scale_rotation_translation_and_reference_depth() -> Result<()> {
        let custom = CustomPhysicsPlane2D::new(Vec3::new(4., 2., 3.), Vec3::new(0., 0., 90.), 20.)?;
        let p = ScenePhysicsPlane2D::Custom(custom);
        let world = p.lift(Vec2::new(2., 3.), Vec3::Z * 0.5);
        assert!(world.abs_diff_eq(Vec3::new(-26., 22., 8.), 0.00001));
        assert!(p.project(world).abs_diff_eq(Vec2::new(2., 3.), 1e-5));
        assert!(
            (p.twist(Quat::from_rotation_z(2.))? - (2. - std::f32::consts::FRAC_PI_2)).abs() < 1e-5
        );
        assert!((ScenePhysicsPlane2D::XZ.twist(Quat::from_rotation_y(0.25))? + 0.25).abs() < 1e-5);
        Ok(())
    }
    #[test]
    fn writing_a_pose_retains_depth_and_optionally_removes_tilt() -> Result<()> {
        let axes = PhysicsAxes2D::XZ;
        let tilt = Quat::from_rotation_x(0.35);
        let mut t = crate::components::Transform::at(Vec3::splat(9.));
        t.rotation = Quat::from_rotation_y(0.6) * tilt;
        let pose = PhysicsPose2D {
            position: Vec2::new(1., 2.),
            radians: 0.4,
        };
        axes.write_scene_pose(&mut t, pose, true)?;
        assert_eq!(t.position, Vec3::new(1., 9., 2.));
        assert!(
            t.rotation
                .abs_diff_eq(Quat::from_rotation_y(-0.4) * tilt, 1e-5)
        );
        axes.write_scene_pose(&mut t, pose, false)?;
        assert!(t.rotation.abs_diff_eq(Quat::from_rotation_y(-0.4), 1e-5));
        assert!(
            PhysicsAxes2D::Custom
                .write_scene_pose(&mut t, pose, true)
                .is_err()
        );
        Ok(())
    }
    #[test]
    fn projection_preserves_depth_and_in_plane_rotation() -> Result<()> {
        for plane in [
            SimulationPlane2D::XY,
            SimulationPlane2D::XZ,
            SimulationPlane2D::YZ,
            SimulationPlane2D::from_axes(Vec3::splat(1.), Vec3::new(1., 1., 0.), Vec3::Z)?,
        ] {
            let original = Vec3::new(2., 3., 5.);
            assert!(
                plane
                    .lift(plane.project(original), original)
                    .abs_diff_eq(original, 1e-5)
            );
            let q = plane.rotation(0.7);
            assert!((plane.angle(q).unwrap() - 0.7).abs() < 1e-5);
            assert_eq!(plane.relative_matrix(Mat4::ZERO, Mat4::IDENTITY), None);
        }
        Ok(())
    }
}

/// A uniformly scaled XY simulation plane placed in the scene by Z-X-Y Euler angles.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CustomTransformPlane2D {
    basis: SimulationPlane2D,
    scale: f32,
}
impl CustomTransformPlane2D {
    pub fn new(translation: Vec3, euler_degrees: Vec3, scale: f32) -> Result<Self> {
        ensure!(
            euler_degrees.is_finite() && scale.is_finite() && scale != 0.0,
            "Invalid custom plane transform"
        );
        let rotation = Quat::from_euler(
            glam::EulerRot::YXZ,
            euler_degrees.y.to_radians(),
            euler_degrees.x.to_radians(),
            euler_degrees.z.to_radians(),
        );
        let basis =
            SimulationPlane2D::from_axes(translation, rotation * Vec3::X, rotation * Vec3::Y)?;
        Ok(Self { basis, scale })
    }
    pub fn to_position(self, point: Vec2) -> Vec3 {
        self.basis.lift(point * self.scale, self.basis.origin)
    }
    pub fn from_position(self, point: Vec3) -> Vec2 {
        self.basis.project(point) / self.scale
    }
}
#[cfg(test)]
mod custom_tests {
    use super::*;
    #[test]
    fn zy_mapping_preserves_ignored_axis_and_swizzles_only_matrix_translation() {
        let axes = PhysicsAxes2D::ZY;
        let p = Vec3::new(1., 2., 3.);
        assert_eq!(axes.swizzle(p), Vec3::new(3., 2., 1.));
        assert_eq!(
            axes.basis().lift(Vec2::new(6., 7.), p),
            Vec3::new(1., 7., 6.)
        );
        assert_eq!(axes.translation_axes(), Vec3::new(0., 1., 1.));
        let m =
            Mat4::from_scale_rotation_translation(Vec3::splat(2.), Quat::from_rotation_y(0.7), p);
        let n = axes.swizzle_matrix(m);
        assert_eq!(n.x_axis, m.x_axis);
        assert_eq!(n.w_axis, Vec3::new(3., 2., 1.).extend(1.));
        assert_eq!(axes.angular_velocity_quaternion(1e-7, 1.), Quat::IDENTITY);
    }
    #[test]
    fn arbitrary_plane_projects_points_off_the_plane_and_supports_negative_scale() -> Result<()> {
        for scale in [0.25, -3.0] {
            let custom = CustomTransformPlane2D::new(
                Vec3::new(4., 2., -3.),
                Vec3::new(30., -20., 80.),
                scale,
            )?;
            let p = Vec2::new(1.25, -7.0);
            let scene = custom.to_position(p) + custom.basis.normal * 3.0;
            assert!(custom.from_position(scene).abs_diff_eq(p, 1e-5));
        }
        let rotated = CustomTransformPlane2D::new(Vec3::ZERO, Vec3::Z * 90.0, 2.0)?;
        assert!(
            rotated
                .to_position(Vec2::X)
                .abs_diff_eq(Vec3::Y * 2.0, 1e-5)
        );
        assert!(CustomTransformPlane2D::new(Vec3::ZERO, Vec3::ZERO, 0.0).is_err());
        Ok(())
    }
}
