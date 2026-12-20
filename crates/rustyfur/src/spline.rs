pub mod mesh;
pub mod controller;
pub mod profile;
use crate::{
    components::{Sprite, Transform},
    object_components::ObjectComponent as C,
    scene::Scene,
};
use glam::{Quat, Vec2, Vec3};
use hecs::{Entity, World};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TangentMode2D {
    #[default]
    Automatic,
    Linear,
    Continuous,
    Broken,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SplineNode2D {
    /// Local draw depth of this 2D control point.
    pub depth: f32,
    pub left: Vec2,
    pub right: Vec2,
    pub mode: TangentMode2D,
    pub corner: bool,
    pub height: f32,
    pub sprite_index: i32,
}
impl Default for SplineNode2D {
    fn default() -> Self {
        Self {
            depth: 0.,
            left: Vec2::ZERO,
            right: Vec2::ZERO,
            mode: TangentMode2D::Automatic,
            corner: false,
            height: 1.,
            sprite_index: 0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Spline2D {
    pub points: Vec<Vec2>,
    pub closed: bool,
    /// Atlas regions selectable by the starting control point of each edge.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub edge_sprites: Vec<[f32; 4]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    nodes: Vec<SplineNode2D>,
}

impl Default for Spline2D {
    fn default() -> Self {
        Self {
            points: vec![
                Vec2::new(-2.0, 0.0),
                Vec2::new(0.0, 1.0),
                Vec2::new(2.0, 0.0),
            ],
            closed: false,
            edge_sprites: Vec::new(),
            nodes: Vec::new(),
        }
    }
}

impl Spline2D {
    pub(crate) const SAMPLES_PER_SEGMENT: usize = 8;

    pub(crate) fn sample_height(&self, sample: usize, steps:usize) -> f32 {
        let segment = sample / steps;
        let fraction =
            (sample % steps) as f32 / steps as f32;
        let index = |i: usize| {
            if self.closed {
                i % self.points.len()
            } else {
                i.min(self.points.len() - 1)
            }
        };
        let a = self.node(index(segment)).unwrap().height;
        let b = self.node(index(segment + 1)).unwrap().height;
        a * (1. - fraction) + b * fraction
    }
    pub fn point_count(&self) -> usize {
        self.points.len()
    }

    pub fn position(&self, index: usize) -> Option<Vec3> {
        Some(self.points.get(index)?.extend(self.node(index)?.depth))
    }

    fn check_position(&self, index: usize, next: usize, point: Vec3) -> anyhow::Result<()> {
        anyhow::ensure!(
            point.is_finite(),
            "Invalid spline point"
        );
        let count = self.point_count();
        if count == 0 || ((!self.closed || count < 3) && (index == 0 || index == count)) {
            return Ok(());
        }
        let previous = if index == 0 { count - 1 } else { index - 1 };
        let next = if next >= count { 0 } else { next };
        anyhow::ensure!(
            [previous, next]
                .iter()
                .all(|&i| self.position(i).unwrap().distance(point) >= 0.01),
            "Spline point too close to neighbor"
        );
        Ok(())
    }

    pub fn set_position(&mut self, index: usize, point: Vec2) -> anyhow::Result<()> {
        let depth = self
            .node(index)
            .ok_or_else(|| anyhow::anyhow!("Invalid spline point index"))?
            .depth;
        self.set_position_with_depth(index, point.extend(depth))
    }

    pub fn set_position_with_depth(&mut self, index: usize, point: Vec3) -> anyhow::Result<()> {
        anyhow::ensure!(index < self.point_count(), "Invalid spline point index");
        self.check_position(index, index + 1, point)?;
        self.points[index] = point.truncate();
        if self.node(index).unwrap().depth != point.z {
            self.nodes
                .resize(self.nodes.len().max(index + 1), Default::default());
            self.nodes[index].depth = point.z;
        }
        Ok(())
    }
    pub fn node(&self, index: usize) -> Option<SplineNode2D> {
        self.points
            .get(index)
            .map(|_| self.nodes.get(index).copied().unwrap_or_default())
    }
    /// Store the exact control-point height without recomputing tangents.
    /// Non-finite values can be inspected but fail scene validation.
    pub fn set_height(&mut self, index: usize, height: f32) -> anyhow::Result<()> {
        anyhow::ensure!(index < self.points.len(), "Invalid spline point index");
        if self.nodes.len() <= index {
            self.nodes.resize(index + 1, SplineNode2D::default());
        }
        self.nodes[index].height = height;
        Ok(())
    }

    pub fn set_node(&mut self, index: usize, mut value: SplineNode2D) -> anyhow::Result<()> {
        anyhow::ensure!(
            index < self.points.len()
                && value.left.is_finite()
                && value.right.is_finite()
                && value.depth.is_finite()
                && value.height.is_finite(),
            "Invalid spline node"
        );
        let previous = self.node(index).unwrap();
        if previous.depth != value.depth {
            self.check_position(index, index + 1, self.points[index].extend(value.depth))?;
        }
        if value.mode == TangentMode2D::Continuous {
            if value.left != previous.left && value.left != Vec2::ZERO {
                value.right = -value.left.normalize() * value.right.length();
            } else if value.right != Vec2::ZERO {
                value.left = -value.right.normalize() * value.left.length();
            }
        }
        if self.nodes.len() <= index {
            self.nodes.resize(index + 1, SplineNode2D::default());
        }
        self.nodes[index] = value;
        Ok(())
    }
    pub fn insert_point(&mut self, index: usize, point: Vec2) -> anyhow::Result<()> {
        self.insert_point_with_depth(index, point.extend(0.))
    }

    pub fn insert_point_with_depth(&mut self, index: usize, point: Vec3) -> anyhow::Result<()> {
        anyhow::ensure!(
            index <= self.points.len(),
            "Invalid new spline point"
        );
        self.check_position(index, index, point)?;
        self.points.insert(index, point.truncate());
        if index < self.nodes.len() {
            self.nodes.insert(index, SplineNode2D::default());
        }
        if point.z != 0. {
            self.nodes
                .resize(self.nodes.len().max(index + 1), Default::default());
            self.nodes[index].depth = point.z;
        }
        Ok(())
    }
    pub fn remove_point(&mut self, index: usize) -> Option<Vec2> {
        if index >= self.points.len() || self.points.len() <= 2 {
            return None;
        }
        if index < self.nodes.len() {
            self.nodes.remove(index);
        }
        Some(self.points.remove(index))
    }
    pub fn clear(&mut self) {
        self.points.clear();
        self.nodes.clear();
    }

    pub(crate) fn valid(&self) -> bool {
        self.points.len() >= 2
            && self.edge_sprites.iter().all(|uv| {
                uv.iter().all(|x| (0.0..=1.0).contains(x)) && uv[0] <= uv[2] && uv[1] <= uv[3]
            })
            && self.nodes.len() <= self.points.len()
            && self.nodes.iter().all(|n| {
                n.left.is_finite()
                    && n.right.is_finite()
                    && n.height.is_finite()
                    && n.depth.is_finite()
            })
            && self
                .points
                .iter()
                .all(|point| point.is_finite())
    }

    pub(crate) fn curve(&self, transform: Transform) -> Path {
        self.curve_with_detail(transform, Self::SAMPLES_PER_SEGMENT)
    }
    pub(crate) fn curve_with_detail(&self,transform:Transform,steps:usize)->Path {
        let count = self.points.len();
        let mut samples = Vec::with_capacity(count * steps + 1);
        let matrix = transform.matrix();
        let at = |node: isize| {
            let index = if self.closed {
                node.rem_euclid(count as isize)
            } else {
                node.clamp(0, count as isize - 1)
            };
            self.points[index as usize]
        };
        if count >= 2 {
            let segments = if self.closed { count } else { count - 1 };
            for index in 0..segments {
                let index = index as isize;
                let [a, b, c, d] = [at(index - 1), at(index), at(index + 1), at(index + 2)];
                let start = self.node(index as usize).unwrap();
                let end = self.node((index as usize + 1) % count).unwrap();
                let outgoing = match start.mode {
                    TangentMode2D::Automatic if !start.corner => (c - a) / 6.,
                    TangentMode2D::Automatic | TangentMode2D::Linear => (c - b) / 3.,
                    _ => start.right,
                };
                let incoming = match end.mode {
                    TangentMode2D::Automatic if !end.corner => (b - d) / 6.,
                    TangentMode2D::Automatic | TangentMode2D::Linear => (b - c) / 3.,
                    _ => end.left,
                };
                for step in 0..steps {
                    let t = step as f32 / steps as f32;
                    let u = 1. - t;
                    let point = u * u * u * b
                        + 3. * u * u * t * (b + outgoing)
                        + 3. * u * t * t * (c + incoming)
                        + t * t * t * c;
                    samples.push(
                        matrix.transform_point3(point.extend(start.depth * u + end.depth * t)),
                    );
                }
            }
            samples.push(matrix.transform_point3(self.position(segments % count).unwrap()));
        }
        Path::new(samples)
    }
}

pub(crate) struct Path {
    pub points: Vec<Vec3>,
    cumulative: Vec<f32>,
}

impl Path {
    fn new(points: Vec<Vec3>) -> Self {
        let cumulative = std::iter::once(0.0)
            .chain(points.windows(2).scan(0.0, |length, edge| {
                *length += edge[1].distance(edge[0]);
                Some(*length)
            }))
            .collect();
        Self { points, cumulative }
    }

    pub fn length(&self) -> f32 {
        self.cumulative.last().copied().unwrap_or(0.0)
    }

    pub fn sample(&self, distance: f32, repeat: bool) -> Option<(Vec3, Quat)> {
        let length = self.length();
        if length <= 1e-6 {
            return None;
        }
        let distance = if repeat {
            distance.rem_euclid(length)
        } else {
            distance.clamp(0.0, length)
        };
        let end = self
            .cumulative
            .partition_point(|&value| value <= distance)
            .clamp(1, self.points.len() - 1);
        let start = end - 1;
        let [a, b] = [self.points[start], self.points[end]];
        let delta = b - a;
        let width = (self.cumulative[end] - self.cumulative[start]).max(1e-6);
        Some((
            a.lerp(b, (distance - self.cumulative[start]) / width),
            Quat::from_rotation_z(delta.y.atan2(delta.x)),
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SplineMovement2D {
    pub path: String,
    pub speed: f32,
    pub start: f32,
    pub looping: bool,
    pub align: bool,
}

impl Default for SplineMovement2D {
    fn default() -> Self {
        Self {
            path: String::new(),
            speed: 2.0,
            start: 0.0,
            looping: true,
            align: true,
        }
    }
}

impl SplineMovement2D {
    pub(crate) fn valid(&self) -> bool {
        (-1000.0..=1000.0).contains(&self.speed) && self.start.is_finite()
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SplineInstances2D {
    pub path: String,
    pub count: u16,
    pub size: Vec2,
    pub color: [f32; 4],
    pub uv: [f32; 4],
}

impl Default for SplineInstances2D {
    fn default() -> Self {
        Self {
            path: String::new(),
            count: 6,
            size: Vec2::splat(0.22),
            color: [1.0; 4],
            uv: [0.75, 0.25, 0.75, 0.25],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpriteShapeStyle2D {
    pub shader_user_value:u32,
    pub width: f32,
    pub color: [f32; 4],
    pub filled: bool,
    pub edge_uv: Option<[f32; 4]>,
    pub fill_uv: Option<[f32; 4]>,
    pub edge_repeat: f32,
    pub generate_collider: bool,
}

#[derive(Clone,Copy)]
pub(crate) struct ShapeEnabled(pub bool);

impl Default for SpriteShapeStyle2D {
    fn default() -> Self {
        Self {
            shader_user_value:0,
            width: 0.2,
            color: [0.22, 0.73, 0.48, 1.0],
            filled: true,
            edge_uv: None,
            fill_uv: None,
            edge_repeat: 1.0,
            generate_collider: false,
        }
    }
}

impl SpriteShapeStyle2D {
    pub(crate) fn valid(self) -> bool {
        let uv = |region: [f32; 4]| {
            region.iter().all(|value| (0.0..=1.0).contains(value))
                && region[0] <= region[2]
                && region[1] <= region[3]
        };
        (0.0001..=10000.0).contains(&self.width)
            && self.color.iter().all(|value| (0.0..=1.0).contains(value))
            && self.edge_uv.is_none_or(uv)
            && self.fill_uv.is_none_or(uv)
            && (0.01..=100.0).contains(&self.edge_repeat)
    }
}

pub(crate) struct FollowSpline {
    pub config: SplineMovement2D,
    pub spline: Entity,
    pub distance: f32,
    local_origin: Option<Transform>,
}

fn spline_for(scene: &Scene, owner: usize, name: &str) -> Option<usize> {
    if name.is_empty() {
        return Some(owner);
    }
    let mut candidates = scene
        .objects
        .iter()
        .enumerate()
        .filter(|(index, object)| object.name == name && scene.active_in_hierarchy(*index));
    let (index, _) = candidates.next()?;
    candidates.next().is_none().then_some(index)
}

pub(crate) fn bind_scene(scene: &Scene, world: &mut World, entities: &mut Vec<Entity>) {
    for (index, object) in scene.objects.iter().enumerate() {
        if !scene.active_in_hierarchy(index) {
            continue;
        }
        let owner = entities[index];
        bake_sprite_shape_collider(world, owner);
        for component in &object.components {
            match component {
                C::SplineAnimate(config) | C::CinemachineSplineCart(config) => {
                    if let Some(spline) = spline_for(scene, index, &config.path)
                        .map(|index| entities[index])
                        .filter(|&entity| world.get::<&Spline2D>(entity).is_ok())
                    {
                        let rule = FollowSpline {
                            config: config.clone(),
                            spline,
                            distance: config.start,
                            local_origin: (spline == owner).then_some(object.transform),
                        };
                        world
                            .insert_one(owner, rule)
                            .expect("Spline follower exists");
                    }
                }
                C::SplineInstantiate(config) | C::SpriteShapeObjectPlacement(config) => {
                    let Some(source) =
                        spline_for(scene, index, &config.path).map(|index| entities[index])
                    else {
                        continue;
                    };
                    let path = {
                        let (Ok(path), Ok(transform)) = (
                            world.get::<&Spline2D>(source),
                            world.get::<&Transform>(source),
                        ) else {
                            continue;
                        };
                        path.curve(*transform)
                    };
                    let count = usize::from(config.count);
                    for marker in 0..count {
                        let length =
                            path.length() * marker as f32 / count.saturating_sub(1).max(1) as f32;
                        if let Some((position, rotation)) = path.sample(length, false) {
                            let sprite = Sprite {
                                uv: config.uv,
                                ..Sprite::solid(config.size, config.color)
                            };
                            let transform = Transform {
                                position,
                                rotation,
                                ..Default::default()
                            };
                            entities.push(world.spawn((
                                transform,
                                sprite,
                                crate::components::SceneParent(owner),
                            )));
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

#[derive(Clone,Default)]
pub(crate) struct BakedSplineColliders {
    polygons:Vec<(usize,crate::components::PolygonCollider2D)>,
    edges:Vec<(usize,crate::components::EdgeCollider2D)>,
}
/// Replace the previous generated contours while preserving colliders supplied by other components.
pub fn bake_sprite_shape_collider(world:&mut World,entity:Entity) {
    use crate::components::{EdgeCollider2D,PolygonCollider2D,COLLIDER_POINT_LIMIT};
    use crate::object_components::CompoundCollider2D;
    if let Ok(previous)=world.remove_one::<BakedSplineColliders>(entity) {
        if let Ok(mut shapes)=world.get::<&mut CompoundCollider2D>(entity) {
            fn retire<T:PartialEq>(shapes:&mut Vec<T>,owned:Vec<(usize,T)>) {
                for (index,shape) in owned.into_iter().rev() {
                    if shapes.get(index)==Some(&shape) {shapes.remove(index);}
                }
            }
            retire(&mut shapes.polygons,previous.polygons);
            retire(&mut shapes.edges,previous.edges);
        }
    }
    let Some((curve, closed, filled)) = (|| {
        let style = world.get::<&SpriteShapeStyle2D>(entity).ok()?;
        let spline = world.get::<&Spline2D>(entity).ok()?;
        if !style.generate_collider
            || world
                .get::<&ShapeEnabled>(entity)
                .is_ok_and(|shape| !shape.0)
        {
            return None;
        }
        Some((
            spline.curve(Transform::default()),
            spline.closed,
            style.filled,
        ))
    })() else {
        return;
    };
    let mut geometry = world
        .get::<&CompoundCollider2D>(entity)
        .ok()
        .map_or_else(CompoundCollider2D::default, |shape| (*shape).clone());
    if closed && filled {
        let count = (curve.points.len().saturating_sub(1)).min(COLLIDER_POINT_LIMIT);
        let points = (0..count)
            .filter_map(|index| {
                curve
                    .sample(curve.length() * index as f32 / count as f32, false)
                    .map(|value| value.0.truncate())
            })
            .collect();
        let polygon = PolygonCollider2D {points, ..Default::default()};
        if polygon.validate().is_ok() {
            let previous=BakedSplineColliders{polygons:vec![(geometry.polygons.len(),polygon.clone())],..Default::default()};
            geometry.polygons.push(polygon);
            let _ = world.insert(entity,(geometry,previous));
            return;
        }
    }
    let mut points: Vec<_> = curve
        .points
        .into_iter()
        .map(|point| point.truncate())
        .collect();
    points.dedup_by(|a, b| a.distance_squared(*b) <= 1e-8);
    let mut previous=BakedSplineColliders::default();
    for start in (0..points.len().saturating_sub(1)).step_by(COLLIDER_POINT_LIMIT - 1) {
        let end = (start + COLLIDER_POINT_LIMIT).min(points.len());
        let edge = EdgeCollider2D {
            radius: 0.,
            points: points[start..end].to_vec(),
        };
        if edge.validate().is_ok() {
            previous.edges.push((geometry.edges.len(),edge.clone()));
            geometry.edges.push(edge);
        }
    }
    let _ = world.insert(entity,(geometry,previous));
}

pub fn update_splines(world: &mut World, dt: f32) {
    if !dt.is_finite() || dt <= 0.0 {
        return;
    }
    let mut transforms = Vec::new();
    for (entity, follower) in world.query::<&mut FollowSpline>().iter() {
        if let (Ok(spline), Ok(transform)) = (
            world.get::<&Spline2D>(follower.spline),
            world.get::<&Transform>(follower.spline),
        ) {
            follower.distance += dt * follower.config.speed;
            let path = spline.curve(follower.local_origin.unwrap_or(*transform));
            if let Some((position, rotation)) =
                path.sample(follower.distance, follower.config.looping)
            {
                transforms.push((entity, position, follower.config.align.then_some(rotation)));
            }
        }
    }
    for (entity, position, rotation) in transforms {
        if let Ok(mut transform) = world.get::<&mut Transform>(entity) {
            transform.position = position;
            if let Some(rotation) = rotation {
                transform.rotation = rotation;
            }
        }
    }
}

pub(crate) fn camera_position(
    scene: &Scene,
    entities: &[Entity],
    world: &World,
    index: usize,
    config: &SplineMovement2D,
    time: f32,
) -> Option<Vec2> {
    let source = *entities.get(spline_for(scene, index, &config.path)?)?;
    let path = world
        .get::<&Spline2D>(source)
        .ok()?
        .curve(*world.get::<&Transform>(source).ok()?);
    path.sample(config.start + time * config.speed, config.looping)
        .map(|(position, _)| position.truncate())
}

#[cfg(test)]
mod authored_curve_tests {
    use super::*;
    #[test]
    fn long_spline_preserves_large_coordinates_and_raw_heights() -> anyhow::Result<()> {
        let mut path = Spline2D::default();
        path.clear();
        for i in 0..256 {
            path.insert_point_with_depth(i, Vec3::new(i as f32 + 20000., -30000., 40000.))?;
        }
        let last = path.position(255).unwrap();
        path.set_height(255, -2.)?;
        path.insert_point_with_depth(128, Vec3::new(1., 2., -65000.))?;
        assert_eq!(path.position(256), Some(last));
        assert_eq!(path.node(256).unwrap().height, -2.);
        let moved = Vec3::new(-50000., 37000., 15000.);
        path.set_position_with_depth(128, moved)?;
        assert_eq!(path.position(128), Some(moved));
        let copy: Spline2D = serde_json::from_str(&serde_json::to_string(&path)?)?;
        assert_eq!(copy, path);
        assert!(path.valid());
        for v in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            path.set_height(128, v)?;
            assert_eq!(path.node(128).unwrap().height.to_bits(), v.to_bits());
            assert!(!path.valid());
        }
        path.set_height(128, 0.)?;
        assert!(path.valid());
        assert!(path.set_height(257, 1.).is_err());
        Ok(())
    }

    #[test]
    fn spline_edits_reject_close_neighbors_and_preserve_minimum_for_removal() -> anyhow::Result<()> {
        let mut path = Spline2D::default();
        let first = path.points[0];
        assert!(path.set_position(1, first + Vec2::X * 0.009).is_err());
        path.set_position(0, path.points[1])?;
        path.set_position_with_depth(1, path.points[0].extend(0.5))?;
        assert_eq!(path.position(1).unwrap().z, 0.5);
        assert_eq!(path.curve(Default::default()).points[Spline2D::SAMPLES_PER_SEGMENT].z, 0.5);
        path.set_position(1, Vec2::X)?;
        assert_eq!(path.position(1).unwrap().z, 0.5);
        path.closed = true;
        assert!(path.set_position(0, path.points[2]).is_err());
        assert!(path.insert_point(0, path.points[2]).is_err());
        assert_eq!(path.point_count(), 3);
        assert!(path.remove_point(0).is_some());
        assert!(path.remove_point(0).is_none());
        path.clear();
        assert_eq!(path.point_count(), 0);
        Ok(())
    }
    #[test]
    fn tangent_edit_changes_runtime_path_and_follows_node_after_insert() -> anyhow::Result<()> {
        let mut path = Spline2D::default();
        path.clear();
        path.insert_point(0, Vec2::ZERO)?;
        path.insert_point(1, Vec2::new(4., 0.))?;
        path.set_node(
            0,
            SplineNode2D {
                right: Vec2::Y * 4.,
                mode: TangentMode2D::Broken,
                ..Default::default()
            },
        )?;
        let curve = path.curve(Transform::default());
        assert!(curve.points[4].y > 1.);
        path.insert_point(0, -Vec2::X)?;
        assert_eq!(path.node(1).unwrap().right, Vec2::Y * 4.);
        path.remove_point(0);
        let saved = ron::to_string(&path)?;
        assert_eq!(ron::from_str::<Spline2D>(&saved)?, path);
        Ok(())
    }
}
