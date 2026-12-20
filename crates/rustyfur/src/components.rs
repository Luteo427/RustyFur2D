use glam::{Mat4, Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag(pub String);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SceneParent(pub hecs::Entity);

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Transform {
    /// Position in the XY plane and a depth used for layering.
    pub position: Vec3,
    #[serde(deserialize_with = "deserialize_planar_rotation")]
    pub rotation: Quat,
    #[serde(deserialize_with = "deserialize_planar_scale")]
    pub scale: Vec3,
}

fn deserialize_planar_rotation<'de, D: serde::Deserializer<'de>>(
    input: D,
) -> Result<Quat, D::Error> {
    let rotation = Quat::deserialize(input)?;
    Ok(if (rotation.length_squared() - 1.0).abs() < 0.001 {
        planar_rotation(rotation)
    } else {
        rotation
    })
}

fn deserialize_planar_scale<'de, D: serde::Deserializer<'de>>(input: D) -> Result<Vec3, D::Error> {
    Ok(Vec3::deserialize(input)?.truncate().extend(1.0))
}

fn planar_rotation(rotation: Quat) -> Quat {
    if rotation.x == 0.0 && rotation.y == 0.0 {
        rotation
    } else {
        Quat::from_rotation_z(rotation.normalize().to_euler(glam::EulerRot::XYZ).2)
    }
}
impl Default for Transform {
    fn default() -> Self {
        Self {
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}
impl Transform {
    pub fn at(position: Vec3) -> Self {
        Self {
            position,
            ..Self::default()
        }
    }
    /// Includes the layering depth. Local Z is measured from the object's world depth.
    pub fn transform_point_with_depth(self, local: Vec3) -> Vec3 {
        self.matrix().transform_point3(local)
    }
    pub fn inverse_transform_point_with_depth(self, world: Vec3) -> Option<Vec3> {
        self.inverse_transform_point(world.truncate())
            .map(|xy| xy.extend(world.z - self.position.z))
            .filter(|p| p.is_finite())
    }
    pub fn transform_point(self, local: Vec2) -> Vec2 {
        self.matrix().transform_point3(local.extend(0.0)).truncate()
    }
    pub fn inverse_transform_point(self, world: Vec2) -> Option<Vec2> {
        if self.scale.x == 0.0 || self.scale.y == 0.0 {
            return None;
        }
        self.inverse_point_scaled(world, Vec2::new(self.scale.x.recip(), self.scale.y.recip()))
    }
    pub(crate) fn inverse_point_scaled(self, world: Vec2, inverse: Vec2) -> Option<Vec2> {
        let rotation = planar_rotation(self.rotation);
        let twice_z = 2. * rotation.z;
        let diagonal = twice_z * rotation.z;
        let cross = twice_z * rotation.w;
        let delta = world - self.position.truncate();
        // Keep the native accumulation order at boundaries shared by two cells.
        let local = Vec2::new(
            (delta.x - diagonal * delta.x + cross * delta.y) * inverse.x,
            (delta.y - cross * delta.x - diagonal * delta.y) * inverse.y,
        );
        local.is_finite().then_some(local)
    }
    pub fn transform_direction(self, local: Vec2) -> Vec2 {
        (planar_rotation(self.rotation) * local.extend(0.0)).truncate()
    }
    pub fn inverse_transform_direction(self, world: Vec2) -> Vec2 {
        (planar_rotation(self.rotation).inverse() * world.extend(0.0)).truncate()
    }
    pub fn matrix(self) -> Mat4 {
        Mat4::from_scale_rotation_translation(
            self.scale.truncate().extend(1.0),
            planar_rotation(self.rotation),
            self.position,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sprite {
    pub size: Vec2,
    #[serde(default = "center_pivot")]
    pub pivot: Vec2,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nine_slice: Option<SpriteSlice2D>,
    /// UV rectangle: minimum U/V and maximum U/V.
    pub uv: [f32; 4],
    pub tint: [f32; 4],
    pub flip_x: bool,
}

fn center_pivot() -> Vec2 {
    Vec2::splat(0.5)
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpriteSlice2D {
    pub reference_size: Vec2,
    /// Left, right, bottom and top border widths in reference units.
    pub borders: [f32; 4],
}

impl SpriteSlice2D {
    pub(crate) fn valid(self) -> bool {
        let [left, right, bottom, top] = self.borders;
        self.reference_size.is_finite()
            && self.reference_size.min_element() > 0.0
            && self
                .borders
                .iter()
                .all(|width| width.is_finite() && *width >= 0.0)
            && left + right <= self.reference_size.x
            && bottom + top <= self.reference_size.y
    }
}
impl Sprite {
    pub fn solid(size: Vec2, tint: [f32; 4]) -> Self {
        Self {
            size,
            pivot: center_pivot(),
            nine_slice: None,
            uv: [0.75, 0.25, 0.75, 0.25],
            tint,
            flip_x: false,
        }
    }

    /// Local X, local Y, atlas U and atlas V at the four nine-slice boundaries.
    pub(crate) fn slice_grid(self) -> Option<[[f32; 4]; 4]> {
        let sprite = self;
        let [mut u0, v0, mut u1, v1] = sprite.uv;
        if sprite.flip_x {
            std::mem::swap(&mut u0, &mut u1);
        }
        let (min, max) = sprite.local_bounds();
        if let Some(slice) = sprite.nine_slice.filter(|slice| slice.valid()) {
            let [mut left, mut right, bottom, top] = slice.borders;
            if sprite.flip_x {
                std::mem::swap(&mut left, &mut right);
            }
            let border = |size: f32, a: f32, b: f32| (size / (a + b).max(0.001)).min(1.0);
            let horizontal = border(sprite.size.x, left, right);
            let vertical = border(sprite.size.y, bottom, top);
            let xs = [
                min.x,
                min.x + horizontal * left,
                max.x - horizontal * right,
                max.x,
            ];
            let ys = [
                min.y,
                min.y + vertical * bottom,
                max.y - vertical * top,
                max.y,
            ];
            let us = [
                u0,
                u0 + (u1 - u0) * left / slice.reference_size.x,
                u1 - (u1 - u0) * right / slice.reference_size.x,
                u1,
            ];
            let vs = [
                v1,
                v1 + (v0 - v1) * bottom / slice.reference_size.y,
                v0 - (v0 - v1) * top / slice.reference_size.y,
                v0,
            ];
            Some([xs, ys, us, vs])
        } else {
            None
        }
    }
    pub fn local_bounds(self) -> (Vec2, Vec2) {
        let minimum = -self.size * self.pivot;
        (minimum, minimum + self.size)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Collider2D {
    pub half_extents: Vec2,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CircleCollider2D {
    pub radius: f32,
    pub offset: Vec2,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CapsuleDirection2D {
    Horizontal,
    #[default]
    Vertical,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CapsuleCollider2D {
    pub radius: f32,
    pub half_segment: f32,
    pub direction: CapsuleDirection2D,
    pub offset: Vec2,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PolygonCollider2D {
    pub points: Vec<Vec2>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_paths: Vec<Vec<Vec2>>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub no_paths: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EdgeCollider2D {
    /// World-space thickness on either side of the chain, independent of scale.
    #[serde(default)]
    pub radius: f32,
    pub points: Vec<Vec2>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformEffector2D {
    pub one_way: bool,
}

impl Default for PlatformEffector2D {
    fn default() -> Self {
        Self { one_way: true }
    }
}

/// Colliders on this entity report overlaps instead of blocking movement.
#[derive(Clone, Copy, Debug, Default)]
pub struct TriggerZone2D;

pub const COLLIDER_POINT_LIMIT: usize = 32;

impl PolygonCollider2D {
    pub fn path_count(&self) -> usize {
        if self.no_paths {
            0
        } else {
            1 + self.extra_paths.len()
        }
    }
    pub fn set_path_count(&mut self, count: usize) {
        self.no_paths = count == 0;
        if count == 0 {
            self.points.clear();
        }
        self.extra_paths
            .resize_with(count.saturating_sub(1), Vec::new);
    }
    pub fn paths(&self) -> impl Iterator<Item = &[Vec2]> {
        std::iter::once(self.points.as_slice())
            .take(usize::from(!self.no_paths))
            .chain(self.extra_paths.iter().map(Vec::as_slice))
    }
    pub fn get_path(&self, index: usize) -> Option<&[Vec2]> {
        if index == 0 {
            (!self.no_paths).then_some(self.points.as_slice())
        } else {
            self.extra_paths.get(index - 1).map(Vec::as_slice)
        }
    }
    pub fn copy_path(&self, index: usize, out: &mut Vec<Vec2>) -> Option<usize> {
        let path = self.get_path(index)?;
        out.clear();
        out.extend_from_slice(path);
        Some(out.len())
    }
    pub fn get_path_in<A: allocator_api2::alloc::Allocator>(
        &self,
        index: usize,
        allocator: A,
    ) -> Option<allocator_api2::vec::Vec<Vec2, A>> {
        let mut out = allocator_api2::vec::Vec::new_in(allocator);
        out.extend_from_slice(self.get_path(index)?);
        Some(out)
    }
    pub fn total_point_count(&self) -> usize {
        self.paths().map(|p| p.len()).sum()
    }
    pub fn set_path(&mut self, index: usize, points: &[Vec2]) -> anyhow::Result<()> {
        anyhow::ensure!(index < self.path_count(), "Unknown polygon path");
        validate_collider_points(points, 3)?;
        anyhow::ensure!(
            crate::polygon::decompose(points).is_some(),
            "Invalid polygon perimeter"
        );
        let target = if index == 0 {
            &mut self.points
        } else {
            &mut self.extra_paths[index - 1]
        };
        target.clear();
        target.extend_from_slice(points);
        Ok(())
    }
    pub(crate) fn convex_paths(&self) -> anyhow::Result<Vec<Vec<Vec2>>> {
        use crate::physics::{
            composition::{ComposeOperation, PhysicsComposer2D},
            geometry::PhysicsGeometry2D,
        };
        if self.path_count() == 1 {
            if self.points.is_empty() { return Ok(vec![]); }
            return crate::polygon::ordered_fixtures(&self.points)
                .ok_or_else(|| anyhow::anyhow!("Invalid polygon path"));
        }
        let mut composer = PhysicsComposer2D::default();
        for path in self.paths().filter(|p| !p.is_empty()) {
            let pieces =
                PhysicsGeometry2D::polygons_from_contour(path, Default::default(), Vec2::ONE, 0.)?;
            composer.add_layer_group(ComposeOperation::Xor, pieces);
        }
        Ok(composer
            .polygons(8)?
            .iter()
            .map(|g| g.vertices().to_vec())
            .collect())
    }

    /// Constructs a counterclockwise polygon on an ellipse with local radii and offset.
    pub fn create_primitive(&mut self, sides: i32) -> anyhow::Result<()> {
        self.create_primitive_at(sides, Vec2::ONE, Vec2::ZERO)
    }

    pub fn create_scaled_primitive(&mut self, sides: i32, scale: Vec2) -> anyhow::Result<()> {
        self.create_primitive_at(sides, scale, Vec2::ZERO)
    }

    /// Replaces every path with a regular polygon starting on the positive Y axis.
    pub fn create_primitive_at(&mut self, sides: i32, scale: Vec2, offset: Vec2) -> anyhow::Result<()> {
        anyhow::ensure!(sides >= 3, "A polygon needs at least three sides");
        anyhow::ensure!(scale.x > 0. && scale.y > 0., "Both polygon scale components must be positive");
        let mut points = Vec::new();
        points.try_reserve_exact(sides as usize)?;
        let step = std::f32::consts::TAU / sides as f32;
        let mut angle = 0_f32;
        for _ in 0..sides {
            let (sin, cos) = angle.sin_cos();
            let point = offset + scale * Vec2::new(-sin, cos);
            points.push(if point.is_finite() { point } else { Vec2::ZERO });
            angle += step;
        }
        self.points = points;
        self.extra_paths.clear();
        self.no_paths = false;
        Ok(())
    }

    pub fn regular(sides: usize, radii: Vec2, offset: Vec2) -> anyhow::Result<Self> {
        anyhow::ensure!(
            (3..=COLLIDER_POINT_LIMIT).contains(&sides),
            "Unsupported polygon side count"
        );
        anyhow::ensure!(
            radii.is_finite() && radii.min_element() > 0.0,
            "Radii must be finite and positive"
        );
        let points = (0..sides)
            .map(|i| {
                let angle = std::f32::consts::TAU * i as f32 / sides as f32;
                offset + radii * Vec2::new(angle.cos(), angle.sin())
            })
            .collect();
        let collider = Self {
            points,
            ..Default::default()
        };
        collider.validate()?;
        Ok(collider)
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            !self.no_paths || (self.points.is_empty() && self.extra_paths.is_empty()),
            "Invalid empty polygon"
        );
        for points in self.paths().filter(|p| !p.is_empty()) {
            validate_collider_points(points, 3)?;
            anyhow::ensure!(
                crate::polygon::decompose(points).is_some(),
                "Polygon needs a closed, non-self-intersecting perimeter with nonzero area"
            );
        }
        Ok(())
    }
}

impl EdgeCollider2D {
    pub fn get_points(&self, output: &mut Vec<Vec2>) -> usize {
        output.clone_from(&self.points);
        output.len()
    }
    pub fn set_points(&mut self, mut points: Vec<Vec2>) -> anyhow::Result<()> {
        anyhow::ensure!(points.len() >= 2, "Edge needs at least two points");
        for point in &mut points {
            if !point.is_finite() { *point = Vec2::ZERO; }
        }
        self.points = points;
        Ok(())
    }
    /// Points remain available in authored order. Only sufficiently separated vertices join the collision chain.
    pub(crate) fn segments(&self, scale: Vec2) -> impl Iterator<Item = [Vec2;2]> + '_ {
        let mut points = self.points.iter().copied();
        let mut previous = points.next().unwrap_or_default();
        points.filter_map(move |next| {
            const MIN_LENGTH: f32 = 0.0070887236;
            if ((next - previous) * scale).length_squared() < MIN_LENGTH * MIN_LENGTH { return None; }
            let edge = [previous,next];
            previous = next;
            Some(edge)
        })
    }
    /// Restores a horizontal unit-length edge in local space.
    pub fn reset(&mut self) {
        self.radius = 0.;
        self.points = vec![Vec2::new(-0.5, 0.0), Vec2::new(0.5, 0.0)];
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(self.radius.is_finite() && self.radius>=0., "Invalid edge radius");
        anyhow::ensure!(self.points.len() >= 2 && self.points.iter().all(|p| p.is_finite()),
            "Edge needs at least two finite points");
        Ok(())
    }
}

fn validate_collider_points(points: &[Vec2], min: usize) -> anyhow::Result<()> {
    anyhow::ensure!(
        points.len() >= min,
        "Collider needs at least {min} points"
    );
    anyhow::ensure!(
        points
            .iter()
            .all(|point| point.is_finite() && point.abs().max_element() <= 10_000.0),
        "Collider points must be finite and within ±10000 units"
    );
    Ok(())
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Light2D {
    pub color: [f32; 3],
    pub intensity: f32,
    pub radius: f32,
    pub global: bool,
}

/// Optional receiver layers and a local XY boundary for a light. None targets all layers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LightTargets2D {
    pub layers: Option<std::collections::BTreeSet<i16>>,
    #[serde(skip_serializing_if="std::collections::BTreeMap::is_empty")]
    pub project_layers: std::collections::BTreeMap<i32, i16>,
    pub path: Vec<Vec2>,
    /// Local-space distance from a freeform boundary to zero light. None clips the regular light.
    pub freeform_falloff: Option<f32>,
}

impl LightTargets2D {
    pub fn add_target_sorting_layer(&mut self, layer: i16) -> bool {
        self.layers
            .get_or_insert_with(Default::default)
            .insert(layer)
    }
    pub fn remove_target_sorting_layer(&mut self, layer: i16) -> bool {
        self.project_layers.retain(|_, value| *value != layer);
        self.layers.as_mut().is_some_and(|s| s.remove(&layer))
    }
    pub fn set_shape_path(&mut self, path: Vec<Vec2>) -> anyhow::Result<()> {
        anyhow::ensure!(path.iter().all(|p| p.is_finite()), "Invalid light path vertex");
        self.path = path;
        Ok(())
    }
    pub fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(self.freeform_falloff.is_none_or(|v| v.is_finite() && v >= 0.), "Invalid light falloff");
        anyhow::ensure!(self.path.iter().all(|p| p.is_finite()), "Invalid light path vertex");
        Ok(())
    }
}

impl Default for Light2D {
    fn default() -> Self {
        Self {
            color: [1.; 3],
            intensity: 1.,
            radius: 5.,
            global: false,
        }
    }
}

impl Light2D {
    pub const MAX_POINTS: usize = 32;

    pub(crate) fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.color
                .iter()
                .all(|c| c.is_finite() && (0.0..=1.0).contains(c))
                && self.intensity.is_finite()
                && (0.0..=16.0).contains(&self.intensity)
                && self.radius.is_finite()
                && self.radius > 0.,
            "Invalid Light 2D parameters"
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum BodyType2D {
    Static,
    Kinematic,
    #[default]
    Dynamic,
}

/// A translational body in the XY plane.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rigidbody2D {
    pub body_type: BodyType2D,
    pub initial_velocity: Vec2,
    pub mass: f32,
    pub gravity_scale: f32,
}

impl Default for Rigidbody2D {
    fn default() -> Self {
        Self {
            body_type: BodyType2D::Dynamic,
            initial_velocity: Vec2::ZERO,
            mass: 1.,
            gravity_scale: 1.,
        }
    }
}

impl Rigidbody2D {
    pub(crate) fn inverse_mass(self) -> f32 {
        if self.body_type == BodyType2D::Dynamic && self.mass > 0. { self.mass.recip() } else { 0. }
    }
    pub fn validate(self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.initial_velocity.is_finite()
                && self.mass.is_finite()
                && self.mass >= 0.01
                && self.gravity_scale.is_finite(),
            "Invalid Rigidbody 2D parameters"
        );
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ConstantForce2D {
    pub force: Vec2,
}

impl Default for ConstantForce2D {
    fn default() -> Self {
        Self { force: Vec2::ZERO }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Velocity(pub Vec2);

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Animation {
    pub frames: Vec<[f32; 4]>,
    pub frame_seconds: f32,
    /// Sprite key positions for clips produced by legacy frame-range extraction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) legacy_frame_ticks: Option<Vec<u64>>,
    #[serde(skip)]
    elapsed: f32,
}
impl Animation {
    pub fn new(frames: Vec<[f32; 4]>, frame_seconds: f32) -> anyhow::Result<Self> {
        anyhow::ensure!(!frames.is_empty(), "Animation needs at least one frame");
        anyhow::ensure!(
            frame_seconds.is_finite() && frame_seconds > 0.0,
            "Invalid animation interval"
        );
        Ok(Self {
            frames,
            frame_seconds,
            legacy_frame_ticks: None,
            elapsed: 0.0,
        })
    }
    pub(crate) fn validate_clip(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            !self.frames.is_empty()
                && self.legacy_frame_ticks.as_ref().is_none_or(|ticks| {
                    ticks.len() == self.frames.len() && ticks.first() == Some(&0)
                        && ticks.last() != Some(&u64::MAX)
                        && ticks.windows(2).all(|pair| pair[0] < pair[1])
                })
                && self.frame_seconds.is_finite()
                && self.frame_seconds > 0.0
                && self
                    .frames
                    .iter()
                    .flatten()
                    .all(|v| v.is_finite() && (0.0..=1.0).contains(v)),
            "Invalid animation frames or interval"
        );
        Ok(())
    }

    pub(crate) fn last_frame_tick(&self) -> u64 {
        self.legacy_frame_ticks.as_ref().and_then(|ticks| ticks.last().copied())
            .unwrap_or_else(|| self.frames.len().saturating_sub(1) as u64)
    }

    pub(crate) fn push_frame(&mut self, frame: [f32; 4]) {
        if let Some(ticks) = &mut self.legacy_frame_ticks {
            ticks.push(ticks.last().map_or(0, |tick| tick + 1));
        }
        self.frames.push(frame);
    }

    pub(crate) fn sprite_frame_at(&self, seconds: f64) -> [f32; 4] {
        let tick = (seconds / f64::from(self.frame_seconds)) as u64;
        let index = match &self.legacy_frame_ticks {
            Some(times) => times.partition_point(|&t| t <= tick).saturating_sub(1),
            None => tick.min((self.frames.len() - 1) as u64) as usize,
        };
        self.frames[index]
    }

    pub(crate) fn crop_sprite_frames(&mut self, first: i32, last: i32, repeat: bool) {
        let key_tick = |i: usize| self.legacy_frame_ticks.as_ref().map_or(i as u64, |ticks| ticks[i]);
        let first = i64::from(first);
        let last = i64::from(last);
        let start_index = self.legacy_frame_ticks.as_ref().map_or_else(
            || (first.max(0) as usize).min(self.frames.len() - 1),
            |ticks| ticks.partition_point(|&t| t <= first.max(0) as u64).saturating_sub(1),
        );
        let mut frames = vec![self.frames[start_index]];
        let mut ticks = vec![0];
        for i in start_index + 1..self.frames.len() {
            let Ok(at) = i64::try_from(key_tick(i)) else { break };
            if at > last { break; }
            ticks.push((at - first) as u64);
            frames.push(self.frames[i]);
        }
        if repeat {
            ticks.push((last - first + 1) as u64);
            frames.push(frames[0]);
        }
        self.frames = frames;
        self.legacy_frame_ticks = Some(ticks);
    }

    pub fn advance(&mut self, dt: f32) -> [f32; 4] {
        let frame_count = self.legacy_frame_ticks.as_ref().and_then(|ticks| ticks.last())
            .map_or(self.frames.len() as f32, |last| *last as f32 + 1.);
        self.elapsed = (self.elapsed + dt.max(0.0)) % (self.frame_seconds * frame_count);
        if self.legacy_frame_ticks.is_some() {
            self.sprite_frame_at(f64::from(self.elapsed))
        } else {
            self.frames[(self.elapsed / self.frame_seconds) as usize % self.frames.len()]
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn creating_a_primitive_replaces_all_paths_in_native_vertex_order() {
        use super::PolygonCollider2D;
        use glam::Vec2;
        let mut c = PolygonCollider2D::default();
        c.set_path_count(2);
        c.create_primitive_at(3, Vec2::new(2., 3.), Vec2::new(-2., 7.)).unwrap();
        assert_eq!(c.path_count(), 1);
        for (&actual, expected) in c.points.iter().zip([
            Vec2::new(-2., 10.), Vec2::new(-3.732051, 5.5), Vec2::new(-0.267949, 5.5)
        ]) { assert!(actual.abs_diff_eq(expected, 1e-6)); }
        let old = c.clone();
        assert!(c.create_primitive(2).is_err());
        assert!(c.create_scaled_primitive(4, Vec2::new(f32::NAN, 2.)).is_err());
        assert_eq!(c, old);
        c.create_primitive_at(4096, Vec2::new(2., 3.), Vec2::new(-2., 7.)).unwrap();
        assert!(c.points[4095].abs_diff_eq(Vec2::new(-1.99696672, 9.999996), 0.000002));
        c.validate().unwrap();
        assert!(!c.convex_paths().unwrap().is_empty());
    }

    #[test]
    fn procedural_colliders_validate_the_generated_path() {
        use super::{EdgeCollider2D, PolygonCollider2D};
        use glam::Vec2;
        let polygon = PolygonCollider2D::regular(5, Vec2::new(2., 3.), Vec2::X).unwrap();
        assert_eq!(polygon.points.len(), 5);
        assert_eq!(polygon.points[0], Vec2::new(3., 0.));
        assert!(PolygonCollider2D::regular(2, Vec2::ONE, Vec2::ZERO).is_err());
        let mut edge = EdgeCollider2D { radius: 0., points: vec![] };
        edge.reset();
        assert!(edge.validate().is_ok());
        assert!(edge.set_points(vec![Vec2::Y]).is_err());
        assert_eq!(edge.points.len(),2);
        edge.set_points(vec![Vec2::new(f32::NAN,3.),Vec2::ZERO, Vec2::X * 0.004,Vec2::X * 0.008,Vec2::X]).unwrap();
        assert_eq!(edge.points[0],Vec2::ZERO);
        assert_eq!(edge.segments(Vec2::ONE).collect::<Vec<_>>(),[[Vec2::ZERO,Vec2::X*0.008],[Vec2::X*0.008,Vec2::X]]);
        assert_eq!(edge.segments(Vec2::splat(2.)).count(),3);
        edge.set_points((0..2048).map(|i|Vec2::new(i as f32 * 20.,0.)).collect()).unwrap();
        assert_eq!(edge.segments(Vec2::ONE).count(), 2047);
    }
    use super::*;
    #[test]
    fn animation_wraps_and_rejects_invalid_data() {
        assert!(Animation::new(vec![], 0.1).is_err());
        assert!(Animation::new(vec![[0.0; 4]], 0.0).is_err());
        let mut a = Animation::new(vec![[0.0; 4], [1.0; 4]], 0.125).unwrap();
        assert_eq!(a.advance(0.125), [1.0; 4]);
        assert_eq!(a.advance(0.125), [0.0; 4]);
    }
}

#[cfg(test)]
mod multipath_tests {
    use super::*;
    #[test]
    fn nested_paths_keep_holes_when_their_winding_changes() -> anyhow::Result<()> {
        use crate::physics::PhysicsQuery2D;
        let mut p = PolygonCollider2D::default();
        p.set_path_count(2);
        let outer = vec![
            Vec2::splat(-2.),
            Vec2::new(2., -2.),
            Vec2::splat(2.),
            Vec2::new(-2., 2.),
        ];
        p.set_path(0, &outer)?;
        let mut inner: Vec<_> = outer.iter().map(|v| *v * 0.5).collect();
        for _ in 0..2 {
            inner.reverse();
            p.set_path(1, &inner)?;
            assert_eq!(p.total_point_count(), 8);
            let mut world = hecs::World::new();
            let e = world.spawn((Transform::default(), p.clone()));
            let query = PhysicsQuery2D::new(&world);
            assert!(query.closest_point(e, Vec2::ZERO).unwrap().length() >= 0.999);
            assert_eq!(query.closest_point(e, Vec2::X * 1.5), Some(Vec2::X * 1.5));
            let out = p.get_path_in(1, allocator_api2::alloc::Global).unwrap();
            assert_eq!(out.as_slice(), inner);
        }
        let restored: PolygonCollider2D = ron::from_str(&ron::to_string(&p)?)?;
        assert_eq!(restored, p);
        p.set_path_count(0);
        assert_eq!(p.path_count(), 0);
        assert!(p.convex_paths()?.is_empty());
        Ok(())
    }
}
