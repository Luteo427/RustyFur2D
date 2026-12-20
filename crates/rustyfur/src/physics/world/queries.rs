//! Query the individual fixtures of an independent physics world.
mod overlap_links;
use super::{
    geometry::{PhysicsBounds2D, PhysicsGeometry2D, PhysicsPose2D},
    *,
};
use crate::components::BodyType2D;

/// Reusable convex sweep in the coordinate space of the target geometry.
#[derive(Clone, Debug)]
pub struct CastShapeInput2D {
    pub geometry: PhysicsGeometry2D,
    pub translation: Vec2,
}

impl CastShapeInput2D {
    pub fn new(geometry: impl Into<PhysicsGeometry2D>, translation: Vec2) -> Self {
        Self {
            geometry: geometry.into(),
            translation,
        }
    }

    pub fn from_shape(
        world: &PhysicsWorld2D,
        shape: PhysicsShapeHandle,
        translation: Vec2,
    ) -> Result<Self> {
        Ok(Self::new(world.shape_geometry(shape)?, translation))
    }

    pub fn cast(
        &self,
        world: &PhysicsWorld2D,
        filter: FixtureQueryFilter2D,
    ) -> Vec<(PhysicsShapeHandle, f32, Vec2, Vec2)> {
        world.cast_proxy(&self.geometry, self.translation, filter)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FixtureQueryFilter2D {
    pub categories: PhysicsMask,
    pub hits: PhysicsMask,
    pub ignore: IgnoreFixtures2D,
}
impl Default for FixtureQueryFilter2D {
    fn default() -> Self {
        Self {
            categories: PhysicsMask(u64::MAX),
            hits: PhysicsMask(u64::MAX),
            ignore: Default::default(),
        }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IgnoreFixtures2D {
    pub static_bodies: bool,
    pub kinematic_bodies: bool,
    pub dynamic_bodies: bool,
    pub triggers: bool,
    pub solids: bool,
    pub circles: bool,
    pub capsules: bool,
    pub polygons: bool,
    pub segments: bool,
    pub chain_segments: bool,
}
/// World-space fixture query. A batch produces one group of matches per input,
/// including a repeated shape when more than one input hits it.
#[derive(Clone, Copy, Debug)]
pub enum WorldOverlapInput2D<'a> {
    Point(Vec2),
    Bounds(PhysicsBounds2D),
    Geometry(&'a PhysicsGeometry2D),
    ChainSegment(crate::physics::chain_segment::ChainSegment2D),
    Shape(PhysicsShapeHandle),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorldCastMode2D {
    Closest,
    All,
    AllSorted,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldCastHit2D {
    pub shape: PhysicsShapeHandle,
    pub point: Vec2,
    pub normal: Vec2,
    pub fraction: f32,
}
#[derive(Clone, Copy, Debug)]
pub enum WorldCastInput2D<'a> {
    Ray(Vec2),
    Geometry(&'a PhysicsGeometry2D),
    Shape(PhysicsShapeHandle),
}
impl PhysicsWorld2D {
    pub fn shape_cast_input(
        &self,
        shape: PhysicsShapeHandle,
        input: &CastShapeInput2D,
        max_fraction: f32,
        can_encroach: bool,
    ) -> Result<Option<geometry::ShapeSweepResult2D>> {
        Ok(self.shape_geometry(shape)?.cast_proxy_input(
            &input.geometry, input.translation, max_fraction, can_encroach,
        ))
    }

    pub fn shape_cast_ray(
        &self,
        shape: PhysicsShapeHandle,
        ray: geometry::CastRayInput2D,
    ) -> Result<Option<geometry::GeometryCastHit2D>> {
        Ok(self.shape_ray_result(shape, ray)?.hit)
    }

    pub fn shape_ray_result(
        &self,
        shape: PhysicsShapeHandle,
        ray: geometry::CastRayInput2D,
    ) -> Result<geometry::GeometryRayResult2D> {
        let fixture = self.fixture(shape)?;
        let geometry = fixture.geometry.transformed(self.pose(shape.body)?);
        Ok(if fixture.chain_neighbors.is_some() {
            geometry::GeometryRayResult2D {
                hit: geometry.cast_segment_ray(ray, true),
                iterations: 0,
            }
        } else {
            geometry.cast_ray_result(ray)
        })
    }

    /// Low-level result retains the native miss fraction and the zero
    /// iteration count of the analytic ray/segment intersection.
    pub fn chain_ray_result(
        &self,
        chain: PhysicsChainHandle,
        ray: geometry::CastRayInput2D,
    ) -> Result<(Option<PhysicsShapeHandle>, geometry::ShapeSweepResult2D)> {
        let hit = self.chain_cast_ray(chain, ray)?;
        let result = match hit {
            Some((_, h)) => geometry::ShapeSweepResult2D {
                fraction: h.fraction, point: h.point, normal: h.normal, iterations: 0,
            },
            None => geometry::ShapeSweepResult2D {
                fraction: f32::MAX, point: Vec2::ZERO, normal: Vec2::ZERO, iterations: 0,
            },
        };
        Ok((hit.map(|(shape, _)| shape), result))
    }

    pub fn chain_cast_ray(
        &self,
        chain: PhysicsChainHandle,
        ray: geometry::CastRayInput2D,
    ) -> Result<Option<(PhysicsShapeHandle, geometry::GeometryCastHit2D)>> {
        let mut nearest = None;
        for &segment in self.chain_segments(chain)? {
            if let Some(hit) = self.shape_cast_ray(segment, ray)? {
                if nearest.is_none_or(|(_, old): (_, geometry::GeometryCastHit2D)| {
                    hit.fraction < old.fraction
                }) {
                    nearest = Some((segment, hit));
                }
            }
        }
        Ok(nearest)
    }
    pub fn overlap_world_in<'a, A: allocator_api2::alloc::Allocator>(
        &self,
        inputs: impl IntoIterator<Item = WorldOverlapInput2D<'a>>,
        filter: FixtureQueryFilter2D,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<PhysicsShapeHandle, A>> {
        let mut output = allocator_api2::vec::Vec::new_in(allocator);
        for input in inputs {
            let fixture = match input {
                WorldOverlapInput2D::Shape(h) => Some(self.shape_geometry(h)?),
                WorldOverlapInput2D::ChainSegment(link) => Some(link.proxy()),
                _ => None,
            };
            self.visit_query(filter, |h, g| {
                let hit = match input {
                    WorldOverlapInput2D::Point(point) => {
                        point.is_finite() && g.contains_point(point)
                    }
                    WorldOverlapInput2D::Bounds(bounds) => g.bounds().overlaps(bounds),
                    WorldOverlapInput2D::Geometry(shape) => self.query_overlaps(g,shape),
                    WorldOverlapInput2D::ChainSegment(_) =>
                        fixture.as_ref().is_some_and(|shape| self.query_overlaps(g,shape)),
                    WorldOverlapInput2D::Shape(source) => {
                        h != source && fixture.as_ref().is_some_and(|shape| self.query_overlaps(g,shape))
                    }
                };
                if hit {
                    output.push(h);
                }
                false
            });
        }
        Ok(output)
    }
    pub fn cast_world_in<A: allocator_api2::alloc::Allocator>(
        &self,
        input: WorldCastInput2D<'_>,
        translation: Vec2,
        max_fraction: f32,
        filter: FixtureQueryFilter2D,
        mode: WorldCastMode2D,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<WorldCastHit2D, A>> {
        ensure!(
            translation.is_finite() && max_fraction.is_finite() && max_fraction >= 0.,
            "Invalid world cast"
        );
        let fixture = match input {
            WorldCastInput2D::Shape(h) => Some(self.shape_geometry(h)?),
            _ => None,
        };
        let mut output = allocator_api2::vec::Vec::new_in(allocator);
        let full_length = translation.length();
        let limit = full_length * max_fraction;
        ensure!(limit.is_finite(), "Invalid world cast distance");
        let unit = translation.try_normalize();
        let mut nearest = None;
        self.visit_query(filter, |shape, g| {
            let cast = |moving: &PhysicsGeometry2D| {
                g.cast_proxy_input(moving,translation,max_fraction,false)
                    .map(|hit|(hit.fraction*full_length,hit.normal,hit.point))
            };
            let hit = match input {
                WorldCastInput2D::Ray(origin) if g.contains_point(origin) => {
                    Some((0., Vec2::ZERO, origin))
                }
                WorldCastInput2D::Ray(origin) => unit.and_then(|direction| {
                    g.raycast(origin, direction, limit)
                        .map(|(dist, n)| (dist, n, origin + direction * dist))
                }),
                WorldCastInput2D::Geometry(moving) => cast(moving),
                WorldCastInput2D::Shape(h) if shape != h => fixture.as_ref().and_then(cast),
                _ => None,
            };
            if let Some((dist, normal, point)) = hit {
                let hit = WorldCastHit2D {
                    shape,
                    normal,
                    point,
                    fraction: if dist == 0. { 0. } else { dist / full_length },
                };
                if mode == WorldCastMode2D::Closest {
                    if nearest.is_none_or(|old: WorldCastHit2D| hit.fraction < old.fraction) {
                        nearest = Some(hit);
                    }
                } else {
                    output.push(hit);
                }
            }
            false
        });
        if let Some(first) = nearest {
            output.push(first);
        }
        if mode == WorldCastMode2D::AllSorted {
            output.sort_unstable_by(|a, b| {
                a.fraction
                    .total_cmp(&b.fraction)
                    .then(a.shape.slot.cmp(&b.shape.slot))
            });
        }
        Ok(output)
    }
}
impl PhysicsWorld2D {
    /// Supply the fixture's query categories and the query categories it accepts.
    pub fn set_shape_query_masks(
        &mut self,
        shape: PhysicsShapeHandle,
        categories: PhysicsMask,
        accepted: PhysicsMask,
    ) -> Result<()> {
        let entity = self.entity(shape.body)?;
        let mut compound = self.world.get::<&mut CompoundCollider2D>(entity)?;
        let f = compound
            .fixtures
            .get_mut(&shape.slot)
            .ok_or_else(|| anyhow::anyhow!("Stale fixture"))?;
        f.categories = categories;
        f.accepted_queries = accepted;
        Ok(())
    }
    pub(super) fn visit_query(
        &self,
        filter: FixtureQueryFilter2D,
        mut visit: impl FnMut(PhysicsShapeHandle, &PhysicsGeometry2D) -> bool,
    ) -> bool {
        let mut objects = self.world.query::<(
            &Transform,
            &Rigidbody2D,
            &CompoundCollider2D,
            Option<&TriggerZone2D>,
        )>().without::<&super::bounds::DisabledBody>();
        for (entity, (t, b, compound, trigger)) in objects.iter() {
            let excluded = match b.body_type {
                BodyType2D::Dynamic => filter.ignore.dynamic_bodies,
                BodyType2D::Kinematic => filter.ignore.kinematic_bodies,
                BodyType2D::Static => filter.ignore.static_bodies,
            };
            if excluded {
                continue;
            }
            let pose = PhysicsPose2D {
                position: t.position.truncate(),
                radians: t.rotation.to_euler(glam::EulerRot::XYZ).2,
            };
            let body = PhysicsBodyHandle {
                world: self.id,
                entity,
            };
            for (&slot, f) in &compound.fixtures {
                let sensor = trigger.is_some() || f.is_trigger;
                if (sensor && filter.ignore.triggers) || (!sensor && filter.ignore.solids) { continue; }
                if !filter.hits.any(f.categories) || !filter.categories.any(f.accepted_queries) {
                    continue;
                }
                let h = PhysicsShapeHandle { body, slot };
                let excluded = match f.geometry.vertices().len() {
                    1 => filter.ignore.circles,
                    2 if f.geometry.radius() > 0.0 => filter.ignore.capsules,
                    2 if filter.ignore.segments == filter.ignore.chain_segments => {
                        filter.ignore.segments
                    }
                    2 if f.chain_neighbors.is_some() => filter.ignore.chain_segments,
                    2 => filter.ignore.segments,
                    _ => filter.ignore.polygons,
                };
                if !excluded && visit(h, &f.geometry.transformed(pose)) {
                    return true;
                }
            }
        }
        false
    }
    pub fn test_overlap_points(&self, points: &[Vec2], filter: FixtureQueryFilter2D) -> bool {
        self.visit_query(filter, |_, g| {
            points.iter().any(|&p| p.is_finite() && g.contains_point(p))
        })
    }
    pub fn test_overlap_bounds(
        &self,
        bounds: &[PhysicsBounds2D],
        filter: FixtureQueryFilter2D,
    ) -> bool {
        self.visit_query(filter, |_, g| {
            let a = g.bounds();
            bounds.iter().any(|b| a.overlaps(*b))
        })
    }
    pub fn test_overlap_geometries(
        &self,
        queries: &[PhysicsGeometry2D],
        filter: FixtureQueryFilter2D,
    ) -> bool {
        self.visit_query(filter, |_, g| queries.iter().any(|q| self.query_overlaps(g,q)))
    }
    pub fn test_overlap_shape(
        &self,
        shape: PhysicsShapeHandle,
        filter: FixtureQueryFilter2D,
    ) -> Result<bool> {
        let geometry = self.shape_geometry(shape)?;
        Ok(self.visit_query(filter, |h, g| h != shape && self.query_overlaps(g,&geometry)))
    }
    pub fn overlap_proxies(
        &self,
        queries: &[PhysicsGeometry2D],
        filter: FixtureQueryFilter2D,
    ) -> Vec<PhysicsShapeHandle> {
        let mut hits = Vec::new();
        self.visit_query(filter, |h, g| {
            if queries.iter().any(|q| q.intersects(g)) {
                hits.push(h);
            }
            false
        });
        hits.sort_unstable_by_key(|h| h.slot);
        hits
    }
    pub fn cast_proxy(
        &self,
        moving: &PhysicsGeometry2D,
        translation: Vec2,
        filter: FixtureQueryFilter2D,
    ) -> Vec<(PhysicsShapeHandle, f32, Vec2, Vec2)> {
        let mut hits = Vec::new();
        self.visit_query(filter, |h, g| {
            if let Some(hit) = g.cast_proxy_input(moving,translation,1.,false) {
                hits.push((h, hit.fraction, hit.normal, hit.point));
            }
            false
        });
        hits.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.slot.cmp(&b.0.slot)));
        hits
    }
    pub fn shape_closest_point(&self, shape: PhysicsShapeHandle, p: Vec2) -> Result<Vec2> {
        Ok(self.shape_geometry(shape)?.closest_point(p))
    }
    pub fn shape_proxy(
        &self,
        h: PhysicsShapeHandle,
        pose: Option<PhysicsPose2D>,
    ) -> Result<PhysicsGeometry2D> {
        let g = self.fixture(h)?.geometry;
        Ok(match pose {
            Some(transform) => g.transformed(transform),
            None => g,
        })
    }

    pub fn shape_proxy_in_space(
        &self,
        shape: PhysicsShapeHandle,
        world_space: bool,
    ) -> Result<PhysicsGeometry2D> {
        if world_space {
            self.shape_geometry(shape)
        } else {
            self.shape_proxy(shape, None)
        }
    }

    /// Transform the fixture's local geometry independently of its body's pose.
    pub fn shape_proxy_matrix(
        &self,
        shape: PhysicsShapeHandle,
        matrix: glam::Mat4,
        scale_radius: bool,
    ) -> Result<PhysicsGeometry2D> {
        let local = self.fixture(shape)?.geometry;
        if local.vertices().len() <= 2 {
            return local.transformed_matrix(matrix, scale_radius);
        }
        anyhow::ensure!(matrix.is_finite(), "Invalid proxy transform");
        // Unity rebuilds the polygon hull and includes the third basis axis in the margin.
        let mut radius = local.radius();
        if scale_radius {
            let basis = glam::Mat3::from_mat4(matrix);
            radius *= basis.x_axis.length().max(basis.y_axis.length()).max(basis.z_axis.length());
        }
        geometry::PolygonGeometry2D::create_matrix(local.vertices(), radius, matrix).shape_proxy()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shape_proxies_match_unity_vertices_and_radii() -> Result<()> {
        use glam::{Mat4, Vec3};
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        world.set_pose(body, PhysicsPose2D {
            position: Vec2::new(123., -45.),
            radians: std::f32::consts::FRAC_PI_2,
        })?;
        let a = Vec2::new(-1., 2.);
        let b = Vec2::new(2., 2.);
        let disk = world.create_default_shape(body, PhysicsGeometry2D::circle(Vec2::new(1., 3.), 0.4)?)?;
        let cap = world.create_default_shape(body, PhysicsGeometry2D::capsule(a, b, 0.4)?)?;
        let seg = world.create_default_shape(body, PhysicsGeometry2D::segment(a, b)?)?;
        let rect = geometry::PolygonGeometry2D::create_box(Vec2::new(4., 2.), 0.4, false);
        let poly = world.create_default_shape(body, rect.shape_proxy()?)?;
        let matrix = Mat4::from_translation(Vec3::new(4., -7., 0.))
            * Mat4::from_scale(Vec3::new(-2., 3., 11.));
        let mut tilt = matrix;
        tilt.x_axis.z = 7.;
        tilt.y_axis.x = 1.;
        let pose = PhysicsPose2D {
            position: Vec2::new(4., -7.),
            radians: -std::f32::consts::FRAC_PI_2,
        };
        let rows = include_str!("testdata/unity_shape_proxies.tsv");
        assert_eq!(rows.lines().count(), 28);
        for row in rows.lines() {
            let mut fields = row.split_whitespace();
            let shape = match fields.next().unwrap() {
                "disk" => disk, "cap" => cap, "seg" => seg, "poly" => poly,
                _ => panic!("{row}"),
            };
            let proxy = match fields.next().unwrap() {
                "local" => world.shape_proxy_in_space(shape, false),
                "world" => world.shape_proxy_in_space(shape, true),
                "pose" => world.shape_proxy(shape, Some(pose)),
                "matrix" => world.shape_proxy_matrix(shape, matrix, true),
                "fixed" => world.shape_proxy_matrix(shape, matrix, false),
                "tilt" => world.shape_proxy_matrix(shape, tilt, true),
                "reflect" => world.shape_proxy_matrix(shape, Mat4::from_scale(Vec3::new(-5., 2., 1.)), true),
                _ => panic!("{row}"),
            }?;
            let radius = fields.next().unwrap().parse::<f32>()?;
            assert!((proxy.radius() - radius).abs() < 1e-6, "{row}");
            assert_eq!(proxy.vertices().len(), fields.next().unwrap().parse::<usize>()?, "{row}");
            for point in proxy.vertices() {
                let x = fields.next().unwrap().parse()?;
                let y = fields.next().unwrap().parse()?;
                assert!(point.distance(Vec2::new(x, y)) < 1e-5, "{row}: {point}");
            }
            assert!(fields.next().is_none());
        }
        Ok(())
    }
    #[test]
    fn native_perimeter_uses_local_axis_magnitude_for_every_fixture_kind() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let left = Vec2::new(-1., 2.);
        let right = Vec2::new(2., 2.);
        let disk = world.create_default_shape(body, PhysicsGeometry2D::circle(Vec2::new(1.,3.), 0.4)?)?;
        let capsule = world.create_default_shape(body, PhysicsGeometry2D::capsule(left, right, 0.4)?)?;
        let segment = world.create_default_shape(body, PhysicsGeometry2D::segment(left, right)?)?;
        let triangle = world.create_default_shape(body, PhysicsGeometry2D::new(vec![Vec2::ZERO, Vec2::new(2.,1.), Vec2::new(1.,3.)], 0.1)?)?;
        let chain = world.create_chain(body, &geometry::PhysicsChainGeometry2D::new(vec![Vec2::ZERO, Vec2::new(2.,1.), Vec2::Y, -Vec2::X], true)?)?;
        let link = world.chain_segments(chain)?[0];
        for radians in [0., std::f32::consts::FRAC_PI_2] {
            world.set_pose(body, PhysicsPose2D { position: Vec2::new(123.,-45.), radians })?;
            for (axis, expected) in [
                (Vec2::ZERO, [0.8,0.8,0.,0.2,0.]),
                (Vec2::X * 2., [0.8,6.8,6.,4.2,4.]),
                (-Vec2::Y * 3., [0.8,0.8,0.,9.2,3.]),
                (Vec2::new(3.,4.), [0.8,9.8,9.,15.2,10.]),
            ] {
                for (shape, value) in [disk,capsule,segment,triangle,link].into_iter().zip(expected) {
                    assert!((world.shape_projected_perimeter(shape, axis)? - value).abs() < 2e-6);
                }
            }
            let nan = Vec2::new(f32::NAN, 0.);
            assert_eq!(world.shape_projected_perimeter(disk, nan)?, 0.8);
            assert!(world.shape_projected_perimeter(segment, nan)?.is_nan());
        }
        Ok(())
    }
    #[test]
    fn shape_cast_encroachment_matches_unity_at_slop_boundary() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        let disk = world.create_shape(body, PhysicsGeometry2D::circle(Vec2::X * 0.5, 0.5)?, 1.)?;
        for (height, encroach, fraction, y) in [
            (0., true, 0., 0.), (0.01, true, 0., 0.155),
            (0.01001, true, 0.0025, 0.5), (0.49, false, 0., 0.395),
            (0.49, true, 0.0025, 0.5), (0.7, false, 0.0025, 0.5),
            (1., true, 0.1525, 0.5),
        ] {
            let input = CastShapeInput2D::new(
                PhysicsGeometry2D::circle(Vec2::new(0.5, height), 0.2)?, -2. * Vec2::Y,
            );
            let hit = world.shape_cast_input(disk, &input, 1., encroach)?.unwrap();
            assert!((hit.fraction - fraction).abs() < 1e-6);
            assert!(hit.point.abs_diff_eq(Vec2::new(0.5, y), 1e-6));
            assert_eq!(hit.iterations, if fraction == 0. { 1 } else { 2 });
        }
        Ok(())
    }

    #[test]
    fn world_sweeps_match_native_circle_capsule_box_fixture_and_proxy() -> Result<()> {
        use allocator_api2::alloc::Global;
        // Unity 6000.5.11f1, radius-one disk at (0.5, 0), translation (2, 0).
        for (x, fraction, point_x) in [
            (-2., 0.6525, -0.5), (-1., 0.1525, -0.5), (-0.7, 0.0025, -0.5),
            (-0.695, 0., -0.4975), (-0.5, 0., -0.4), (0.2, 0., -0.05),
            (0.5, 0., 0.5), (0.8, 0., 1.05),
        ] {
            let mut w=PhysicsWorld2D::new();
            let body=w.create_body(Default::default(),Default::default())?;
            let target=w.create_shape(body,PhysicsGeometry2D::circle(Vec2::X*0.5,1.)?,1.)?;
            let center=Vec2::X*x;
            let circle=PhysicsGeometry2D::circle(center,0.2)?;
            let capsule=PhysicsGeometry2D::capsule(center-Vec2::Y*0.3,center+Vec2::Y*0.3,0.2)?;
            let rect=PhysicsGeometry2D::rectangle(Vec2::new(0.2,0.4))?
                .transformed(PhysicsPose2D{position:center,radians:0.});
            let source=w.create_shape(body,circle.clone(),1.)?;
            let proxy=w.shape_proxy(source,None)?;
            for input in [
                WorldCastInput2D::Geometry(&circle),WorldCastInput2D::Geometry(&capsule),
                WorldCastInput2D::Geometry(&rect),WorldCastInput2D::Shape(source),
                WorldCastInput2D::Geometry(&proxy),
            ] {
                let hits=w.cast_world_in(input,Vec2::X*2.,1.,Default::default(),WorldCastMode2D::AllSorted,Global)?;
                let hit=hits.iter().find(|h|h.shape==target).unwrap();
                let expected_normal=if fraction==0. {Vec2::ZERO} else {-Vec2::X};
                assert!((hit.fraction-fraction).abs()<1e-5 && hit.point.abs_diff_eq(Vec2::X*point_x,1e-5)
                    && hit.normal.abs_diff_eq(expected_normal,1e-5),"{x} {hit:?}");
            }
        }
        Ok(())
    }
    #[test]
    fn native_batches_repeat_across_queries_and_skip_the_source_fixture() -> Result<()> {
        use allocator_api2::alloc::Global;
        let mut w = PhysicsWorld2D::new();
        let b = w.create_body(Default::default(), Default::default())?;
        let a = w.create_shape(b, PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
        let other = w.create_shape(b, PhysicsGeometry2D::circle(Vec2::X * 0.5, 1.)?, 1.)?;
        let filter = FixtureQueryFilter2D::default();
        let point = WorldOverlapInput2D::Point(Vec2::ZERO);
        let group = w.overlap_world_in([point], filter, Global)?;
        let repeated = w.overlap_world_in([point, point], filter, Global)?;
        assert_eq!(group.len(), 2);
        assert_eq!(&repeated[..2], group.as_slice());
        assert_eq!(&repeated[2..], group.as_slice());
        assert_eq!(
            w.overlap_world_in([WorldOverlapInput2D::Shape(a)], filter, Global)?
                .as_slice(),
            [other]
        );
        let ray = WorldCastInput2D::Ray(Vec2::X * -2.);
        let first = w.cast_world_in(
            ray,
            Vec2::X * 2.,
            1.,
            filter,
            WorldCastMode2D::Closest,
            Global,
        )?;
        let all = w.cast_world_in(
            ray,
            Vec2::X * 2.,
            1.,
            filter,
            WorldCastMode2D::AllSorted,
            Global,
        )?;
        assert_eq!(first.as_slice(), &all[..1]);
        assert_eq!(all[0].fraction, 0.5);
        assert_eq!(all[1].fraction, 0.75);
        let origin = Vec2::X * 0.2;
        for (translation, max_fraction) in
            [(Vec2::ZERO, 1.), (Vec2::X * 2., 0.), (Vec2::X * 2., 1.)]
        {
            let hits = w.cast_world_in(
                WorldCastInput2D::Ray(origin),
                translation,
                max_fraction,
                filter,
                WorldCastMode2D::AllSorted,
                Global,
            )?;
            assert_eq!(hits.len(), 2);
            assert!(hits
                .iter()
                .all(|h| h.fraction == 0. && h.point == origin && h.normal == Vec2::ZERO));
        }
        let mover = PhysicsGeometry2D::circle(origin, 0.2)?;
        let hits = w.cast_world_in(
            WorldCastInput2D::Geometry(&mover),
            Vec2::X * 2.,
            1.,
            filter,
            WorldCastMode2D::AllSorted,
            Global,
        )?;
        assert_eq!(hits.len(), 2);
        assert!(hits
            .iter()
            .any(|h| h.shape == other && h.point.abs_diff_eq(Vec2::X * -0.05,1e-6) && h.normal == Vec2::ZERO && h.fraction == 0.));
        Ok(())
    }
    #[test]
    fn individual_sleep_threshold_survives_sleep_and_controls_target_waking() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        let other = world.create_body(Default::default(), Default::default())?;
        world.set_circle(body, Vec2::ZERO, 2.)?;
        let entity = world.entity(body)?;
        for threshold in [0.05, 0., 0.2, 1.] {
            world.set_sleep_threshold(body, threshold)?;
            for speed in [0., 0.049, 0.05, 0.199, 0.2, 0.21, 1.] {
                sleep_body(&mut world.world, entity)?;
                world.set_transform_target(body, PhysicsPose2D::at(Vec2::X * speed), 1.)?;
                assert_eq!(world.world.get::<&BodySleep2D>(entity)?.is_sleeping(), speed < threshold);
            }
        }
        assert!(world.set_sleep_threshold(body, -1.).is_err());
        assert_eq!(world.sleep_threshold(body)?, 1.);
        assert_eq!(world.sleep_threshold(other)?, 0.05);
        for (radians, wakes) in [(0.49, false), (0.51, true)] {
            sleep_body(&mut world.world, entity)?;
            world.set_transform_target(body, PhysicsPose2D { position: Vec2::ZERO, radians }, 1.)?;
            assert_eq!(world.world.get::<&BodySleep2D>(entity)?.is_sleeping(), !wakes);
        }
        Ok(())
    }

    #[test]
    fn transform_target_moves_the_mass_center_and_respects_sleep() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let origin = Vec2::new(3., 2.);
        let body = world.create_body(Default::default(), PhysicsPose2D::at(origin))?;
        world.create_shape(body, PhysicsGeometry2D::circle(Vec2::X * 2., 1.)?, 1.)?;
        world.apply_mass_from_shapes(body)?;
        let entity = world.entity(body)?;
        for (rotation, awake, expected_v, expected_w) in [
            (0., false, Vec2::ZERO, 0.),
            (0.01, true, Vec2::new(0.001801, 0.039999), 0.02),
            (0.5, true, Vec2::new(-0.487670, 1.917702), 1.),
            (std::f32::consts::PI, true, Vec2::new(-7.998, 0.), std::f32::consts::TAU),
        ] {
            sleep_body(&mut world.world, entity)?;
            world.set_transform_target(body, PhysicsPose2D { position: origin + 0.001 * Vec2::X, radians: rotation }, 0.5)?;
            let (linear, angular) = world.velocity(body)?;
            assert!(linear.abs_diff_eq(expected_v, 2e-6));
            assert!((angular - expected_w).abs() < 1e-5);
            assert_eq!(world.world.get::<&BodySleep2D>(entity)?.is_sleeping(), !awake);
        }
        Ok(())
    }

    #[test]
    fn query_masks_filter_individual_fixtures_and_bounds_are_broad_phase() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let b = w.create_body(Default::default(), Default::default())?;
        let ring = PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        let s = w.create_shape(b, ring.clone(), 1.)?;
        w.set_shape_query_masks(s, PhysicsMask(1 << 58), PhysicsMask(8))?;
        let mut filter = FixtureQueryFilter2D {
            categories: PhysicsMask(8),
            hits: PhysicsMask(1 << 58),
            ..Default::default()
        };
        assert!(w.test_overlap_points(&[Vec2::ZERO], filter));
        assert!(!w.test_overlap_points(&[Vec2::splat(0.95)], filter));
        assert!(w.test_overlap_bounds(
            &[PhysicsBounds2D::new(Vec2::splat(0.95), Vec2::ONE)],
            filter
        ));
        assert_eq!(w.overlap_proxies(&[ring], filter), [s]);
        assert!(!w.test_overlap_shape(s, filter)?);
        filter.ignore.circles = true;
        assert!(!w.test_overlap_points(&[Vec2::ZERO], filter));
        filter.ignore.circles = false;
        filter.categories = PhysicsMask(2);
        assert!(!w.test_overlap_points(&[Vec2::ZERO], filter));
        Ok(())
    }
}

impl PhysicsWorld2D {
    pub fn shape_perimeter(&self, h: PhysicsShapeHandle) -> Result<f32> {
        let shape = self.fixture(h)?.geometry;
        let v = shape.vertices();
        let core: f32 = v
            .iter()
            .zip(v.iter().cycle().skip(1))
            .map(|(a, b)| a.distance(*b))
            .sum();
        Ok(core + std::f32::consts::TAU * shape.radius())
    }
    /// Project onto the supplied body-local axis, retaining its magnitude.
    pub fn shape_projected_perimeter(&self, h: PhysicsShapeHandle, axis: Vec2) -> Result<f32> {
        Ok(self.fixture(h)?.geometry.projected_perimeter(axis))
    }

    /// Width of the rounded shape along a world-space projection axis.
    pub fn shape_projected_width(&self, h: PhysicsShapeHandle, axis: Vec2) -> Result<f32> {
        let axis = axis
            .try_normalize()
            .ok_or_else(|| anyhow::anyhow!("Invalid projection axis"))?;
        let shape = self.shape_geometry(h)?;
        Ok(shape.projected_perimeter(axis))
    }
    pub fn draw_shape(
        &self,
        h: PhysicsShapeHandle,
        draw: &mut draw::PhysicsDraw2D,
        segments: usize,
        style: draw::DrawStyle2D,
    ) -> Result<()> {
        draw.geometry(&self.shape_geometry(h)?, segments, style)
    }
    pub fn draw_body(
        &self,
        h: PhysicsBodyHandle,
        draw: &mut draw::PhysicsDraw2D,
        segments: usize,
        style: draw::DrawStyle2D,
    ) -> Result<()> {
        for s in self.shapes(h)? {
            self.draw_shape(s, draw, segments, style)?;
        }
        Ok(())
    }
    pub fn joints_for_body(&self, body: PhysicsBodyHandle) -> Result<Vec<PhysicsJointHandle>> {
        let name = format!("body-{}", self.entity(body)?.to_bits());
        Ok(self
            .joints()
            .into_iter()
            .filter(|h| h.body == body || self.joint(*h).is_ok_and(|(_, j)| j.target == name))
            .collect())
    }
    pub fn wake_touching(&mut self, body: PhysicsBodyHandle) -> Result<()> {
        let entity = self.entity(body)?;
        for event in self.contacts(body)? {
            let other = if event.first == entity {
                event.second
            } else {
                event.first
            };
            if let Ok(mut sleep) = self.world.get::<&mut BodySleep2D>(other) {
                sleep.wake();
            }
        }
        Ok(())
    }
    pub fn sleep_threshold(&self, body: PhysicsBodyHandle) -> Result<f32> {
        Ok(self.world.get::<&BodySleep2D>(self.entity(body)?)?.threshold())
    }
    pub fn set_sleep_threshold(&mut self, body: PhysicsBodyHandle, threshold: f32) -> Result<()> {
        ensure!(threshold.is_finite() && threshold >= 0., "Invalid sleep threshold");
        self.world.get::<&mut BodySleep2D>(self.entity(body)?)?.threshold = Some(threshold);
        Ok(())
    }
    pub fn set_transform_target(
        &mut self,
        body: PhysicsBodyHandle,
        target: PhysicsPose2D,
        seconds: f32,
    ) -> Result<()> {
        ensure!(
            seconds.is_finite()
                && seconds > 0.0
                && target.position.is_finite()
                && target.radians.is_finite(),
            "Invalid target or duration"
        );
        let entity = self.entity(body)?;
        let kind = self.world.get::<&Rigidbody2D>(entity)?.body_type;
        if kind == BodyType2D::Static {
            return Ok(());
        }
        let from = self.pose(body)?;
        let center = if kind == BodyType2D::Dynamic {
            self.world.get::<&BodyMassFrame2D>(entity).map_or(Vec2::ZERO, |frame| frame.local_center)
        } else {
            Vec2::ZERO
        };
        let velocity = (target.point(center) - from.point(center)) / seconds;
        let mut delta = (target.radians - from.radians) % std::f32::consts::TAU;
        if delta > std::f32::consts::PI {
            delta -= std::f32::consts::TAU;
        } else if delta < -std::f32::consts::PI {
            delta += std::f32::consts::TAU;
        }
        let angle = delta / seconds;
        if self.world.get::<&BodySleep2D>(entity)?.is_sleeping() {
            let extent = if angle == 0. { 0. } else {
                PhysicsQuery2D::body_extent(&self.world, entity, from.point(center))
            };
            if velocity.length() + angle.abs() * extent < self.sleep_threshold(body)? {
                return Ok(());
            }
        }
        self.set_velocity(body, velocity, angle)
    }
}

impl PartialEq for PhysicsWorld2D {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl Eq for PhysicsWorld2D {}

#[derive(Clone, Copy, Debug)]
pub struct RadialImpulse2D {
    pub center: Vec2,
    pub radius: f32,
    pub falloff: f32,
    pub impulse_per_length: f32,
    pub hit_categories: PhysicsMask,
}

impl Default for RadialImpulse2D {
    fn default() -> Self {
        Self {
            center: Vec2::ZERO,
            radius: 0.,
            falloff: 0.,
            impulse_per_length: 0.,
            hit_categories: PhysicsMask(u64::MAX),
        }
    }
}

impl PhysicsWorld2D {
    /// Apply a gameplay radial impulse to each eligible dynamic fixture.
    pub fn radial_impulse(&mut self, settings: RadialImpulse2D) -> Result<usize> {
        ensure!(
            settings.center.is_finite()
                && settings.radius.is_finite()
                && settings.radius >= 0.0
                && settings.falloff.is_finite()
                && settings.falloff >= 0.0
                && settings.impulse_per_length.is_finite(),
            "Invalid radial impulse"
        );
        let mut impulses = Vec::new();
        for body in self.bodies() {
            if !self.body_enabled(body)? { continue; }
            if self
                .world
                .get::<&Rigidbody2D>(self.entity(body)?)?
                .body_type
                != crate::components::BodyType2D::Dynamic
            {
                continue;
            }
            for shape in self.shapes(body)? {
                let fixture = self.fixture(shape)?;
                if !settings.hit_categories.any(fixture.categories) {
                    continue;
                }
                let geometry = self.shape_geometry(shape)?;
                if geometry.vertices().len() == 2 && geometry.radius() == 0.0 {
                    continue;
                }
                let mut point = if geometry.contains_closed_point(settings.center) {
                    settings.center
                } else {
                    geometry.closest_point(settings.center)
                };
                let dist = point.distance(settings.center);
                if dist > settings.radius + settings.falloff {
                    continue;
                }
                if dist == 0.0 {
                    point = super::wind::core_center(geometry.vertices());
                }
                // A blast at the centroid uses the positive world X axis.
                let dir = (point - settings.center).try_normalize().unwrap_or(Vec2::X);
                let weight = if dist <= settings.radius {
                    1.0
                } else {
                    1.0 - (dist - settings.radius) / settings.falloff
                };
                let width = geometry.projected_perimeter(dir.perp());
                impulses.push((
                    body,
                    dir * (settings.impulse_per_length.clamp(-100000., 100000.) * width * weight),
                    point,
                ));
            }
        }
        let count = impulses.len();
        for (body, impulse, point) in impulses {
            self.apply_force(body, impulse, Some(point), ForceMode2D::Impulse)?;
        }
        Ok(count)
    }


}
#[cfg(test)]
mod radial_tests {
    use super::*;
    #[test]
    fn radial_impulse_matches_native_linear_and_angular_impulses() -> Result<()> {
        let shapes = [
            PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?,
            PhysicsGeometry2D::capsule(Vec2::NEG_X, Vec2::X, 0.5)?,
            PhysicsGeometry2D::rectangle(Vec2::new(1., 0.5))?,
        ];
        for line in include_str!("radial_impulses.tsv").lines().skip(1) {
            let values: Vec<f32> = line.split_whitespace().map(str::parse).collect::<Result<_, _>>()?;
            let [kind, x, y, ix, iy, torque] = values[..] else { panic!("{line}") };
            let mut world = PhysicsWorld2D::new();
            let body = world.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(x, y)))?;
            world.create_shape(body, shapes[kind as usize].clone(), 1.)?;
            world.set_mass_frame(body, 1., Vec2::ZERO, 1.)?;
            world.radial_impulse(RadialImpulse2D {
                radius: 1., falloff: 2., impulse_per_length: 2., ..Default::default()
            })?;
            let (linear, angular) = world.velocity(body)?;
            assert!(linear.abs_diff_eq(Vec2::new(ix, iy), 1e-5) && (angular - torque).abs() < 1e-5,
                "{line} got {linear:?} {angular}");
        }
        Ok(())
    }

    #[test]
    fn radial_impulse_uses_fixture_width_mask_and_falloff() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), PhysicsPose2D::at(Vec2::new(3., 0.)))?;
        let shape = world.create_shape(body, PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
        let mut impulse = RadialImpulse2D {
            center: Vec2::ZERO,
            radius: 1.,
            falloff: 2.,
            impulse_per_length: 2.,
            hit_categories: PhysicsMask(2),
        };
        assert_eq!(world.radial_impulse(impulse)?, 0);
        impulse.hit_categories = PhysicsMask(1);
        assert_eq!(world.radial_impulse(impulse)?, 1);
        assert!(world.velocity(body)?.0.abs_diff_eq(Vec2::X * 2., 1e-5));
        world.apply_wind(shape, Vec2::X * 2., 1., 0., true)?;
        Ok(())
    }
}
