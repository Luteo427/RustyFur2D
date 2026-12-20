use super::geometry::{PhysicsChainGeometry2D, PhysicsGeometry2D};
use super::*;
use crate::physics::chain_segment::ChainSegment2D;
use crate::physics::defaults::{
    PhysicsDefaults2D, PhysicsShapeDefinition2D, ShapeOptions2D, ShapeSurfaceMaterial2D,
};
use crate::physics::mask::ShapeContactFilter2D;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhysicsChainHandle {
    body: PhysicsBodyHandle,
    slot: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PhysicsChainDefinition2D {
    pub is_loop: bool,
    pub surface: ShapeSurfaceMaterial2D,
    pub contact_filter: ShapeContactFilter2D,
    pub trigger_events: bool,
}

impl Default for PhysicsChainDefinition2D {
    fn default() -> Self {
        Self::from(&PhysicsDefaults2D::default())
    }
}

impl From<&PhysicsDefaults2D> for PhysicsChainDefinition2D {
    fn from(settings: &PhysicsDefaults2D) -> Self {
        if let Some(chain) = settings.chain { return chain; }
        Self {
            is_loop: settings.chain_loop,
            surface: settings.shape_definition().surface_material(),
            contact_filter: settings.shape_options.contact_filter,
            trigger_events: settings.shape_options.trigger_events,
        }
    }
}

impl PhysicsChainDefinition2D {
    pub fn from_project(root: &std::path::Path, use_settings: bool) -> Result<Self> {
        Ok(Self::from(&PhysicsDefaults2D::from_project(root, use_settings)?))
    }

    fn segment_definition(self) -> PhysicsShapeDefinition2D {
        PhysicsShapeDefinition2D {
            density: 0.,
            contact_events: false,
            hit_events: false,
            surface: self.surface.material,
            options: ShapeOptions2D {
                start_mass_update: false,
                trigger_events: self.trigger_events,
                contact_filter: self.contact_filter,
                friction_priority: self.surface.friction_priority,
                bounce_priority: self.surface.bounce_priority,
                rolling_resistance: self.surface.rolling_resistance,
                tangent_speed: self.surface.tangent_speed,
                custom_color: self.surface.custom_color,
                ..Default::default()
            },
        }
    }
}

#[derive(Default)]
pub(super) struct Chains {
    next: u64,
    segments: BTreeMap<u64, ChainData>,
}

struct ChainData {
    body: PhysicsBodyHandle,
    handles: Vec<PhysicsShapeHandle>,
    edges: Vec<ChainSegment2D>,
    user_data: owners::PhysicsUserData2D,
    definition: PhysicsShapeDefinition2D,
}

impl PhysicsWorld2D {
    /// A separately authored chain segment has neighbours but no parent chain.
    /// Its own shape handle can be destroyed independently.
    pub fn create_chain_segment(
        &mut self,
        body: PhysicsBodyHandle,
        edge: ChainSegment2D,
        definition: Option<PhysicsShapeDefinition2D>,
    ) -> Result<PhysicsShapeHandle> {
        let handle = self.create_defined_shape(
            body,
            edge.proxy(),
            definition.unwrap_or(self.default_shape),
        )?;
        self.set_chain_neighbors(body, &[handle], &[edge])?;
        Ok(handle)
    }

    pub fn create_chain_segments_in<A: allocator_api2::alloc::Allocator>(
        &mut self,
        body: PhysicsBodyHandle,
        edges: &[ChainSegment2D],
        definition: PhysicsShapeDefinition2D,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<PhysicsShapeHandle, A>> {
        let shapes: Vec<_> = edges.iter().map(|edge| edge.proxy()).collect();
        let handles = self.create_defined_shapes_in(body, &shapes, definition, allocator)?;
        self.set_chain_neighbors(body, &handles, edges)?;
        Ok(handles)
    }

    pub fn shape_chain_segment(
        &self,
        handle: PhysicsShapeHandle,
    ) -> Result<Option<ChainSegment2D>> {
        let fixture = self.fixture(handle)?;
        let Some([before, after]) = fixture.chain_neighbors else {
            return Ok(None);
        };
        let [a, b] = fixture.geometry.vertices() else {
            anyhow::bail!("Invalid chain segment")
        };
        Ok(Some(ChainSegment2D::new(before, *a, *b, after)?))
    }

    fn set_chain_neighbors(
        &self,
        body: PhysicsBodyHandle,
        handles: &[PhysicsShapeHandle],
        edges: &[ChainSegment2D],
    ) -> Result<()> {
        let mut colliders = self.world.get::<&mut CompoundCollider2D>(body.entity)?;
        for (h, edge) in handles.iter().zip(edges) {
            let [before, _, _, after] = *edge.vertices();
            colliders
                .fixtures
                .get_mut(&h.slot)
                .context("Expired chain fixture")?
                .chain_neighbors = Some([before, after]);
        }
        Ok(())
    }

    /// Accept either a borrowed span or an authored chain. The definition
    /// selects the topology independently of standalone polyline queries.
    pub fn create_chain_from(
        &mut self,
        body: PhysicsBodyHandle,
        vertices: impl AsRef<[Vec2]>,
        definition: PhysicsChainDefinition2D,
    ) -> Result<PhysicsChainHandle> {
        let geometry = PhysicsChainGeometry2D::new(vertices.as_ref().to_vec(), definition.is_loop)?;
        self.create_defined_chain(body, &geometry, definition.segment_definition())
    }

    pub fn create_chain(
        &mut self,
        body: PhysicsBodyHandle,
        geometry: &PhysicsChainGeometry2D,
    ) -> Result<PhysicsChainHandle> {
        self.create_defined_chain(body, geometry, self.default_shape)
    }

    pub fn create_defined_chain(
        &mut self,
        body: PhysicsBodyHandle,
        geometry: &PhysicsChainGeometry2D,
        mut definition: PhysicsShapeDefinition2D,
    ) -> Result<PhysicsChainHandle> {
        let id = self.chains.next;
        let next = id
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("Chain IDs exhausted"))?;
        definition.density = 0.;
        definition.options.is_trigger = false;
        definition.options.start_mass_update = false;
        let edges = geometry.chain_segments()?;
        let shapes: Vec<_> = edges.iter().map(|s| s.proxy()).collect();
        let handles: Vec<_> = self
            .create_defined_shapes_in(body, &shapes, definition, allocator_api2::alloc::Global)?
            .into_iter()
            .collect();
        self.set_chain_neighbors(body, &handles, &edges)?;
        self.chains.segments.insert(
            id,
            ChainData {
                body,
                user_data: Default::default(),
                handles,
                edges,
                definition,
            },
        );
        self.chains.next = next;
        Ok(PhysicsChainHandle { body, slot: id })
    }
    pub fn chain_segments(&self, chain: PhysicsChainHandle) -> Result<&[PhysicsShapeHandle]> {
        self.entity(chain.body)?;
        let data = self
            .chains
            .segments
            .get(&chain.slot)
            .ok_or_else(|| anyhow::anyhow!("Stale chain handle"))?;
        ensure!(data.body == chain.body, "Incorrect chain body");
        Ok(&data.handles)
    }
    pub fn chain_segments_in<A: allocator_api2::alloc::Allocator>(
        &self,
        chain: PhysicsChainHandle,
        allocator: A,
    ) -> Result<allocator_api2::vec::Vec<PhysicsShapeHandle, A>> {
        let handles = self.chain_segments(chain)?;
        let mut out = allocator_api2::vec::Vec::new_in(allocator);
        out.try_reserve_exact(handles.len())
            .map_err(|_| anyhow::anyhow!("Cannot allocate chain segments"))?;
        out.extend_from_slice(handles);
        Ok(out)
    }
    /// Four body-local points, including the previous and following neighbours.
    pub fn chain_segment_geometry(
        &self,
        chain: PhysicsChainHandle,
        index: usize,
    ) -> Result<ChainSegment2D> {
        self.chain_segments(chain)?;
        self.chains.segments[&chain.slot]
            .edges
            .get(index)
            .copied()
            .context("Invalid segment index")
    }
    pub fn segment_index(
        &self,
        chain: PhysicsChainHandle,
        shape: PhysicsShapeHandle,
    ) -> Result<Option<usize>> {
        Ok(self.chain_segments(chain)?.iter().position(|&s| s == shape))
    }
    pub fn destroy_chain(&mut self, chain: PhysicsChainHandle) -> Result<()> {
        ensure!(
            self.numeric_key_matches(OwnedPhysicsObject::Chain(chain), 0),
            "Incorrect owner key"
        );
        self.remove_chain(chain)
    }
    pub(super) fn remove_chain(&mut self, chain: PhysicsChainHandle) -> Result<()> {
        let segments = self.chain_segments(chain)?.to_vec();
        self.chains.segments.remove(&chain.slot);
        for segment in segments {
            self.remove_shape(segment)?;
        }
        self.forget_owner(OwnedPhysicsObject::Chain(chain));
        Ok(())
    }
    pub fn update_chain(
        &mut self,
        chain: PhysicsChainHandle,
        geometry: &PhysicsChainGeometry2D,
    ) -> Result<()> {
        let edges = geometry.chain_segments()?;
        let handles = self.chain_segments(chain)?;
        ensure!(
            edges.len() == handles.len(),
            "Updating vertices must preserve the segment count"
        );
        let mut colliders = self
            .world
            .get::<&mut CompoundCollider2D>(chain.body.entity)?;
        ensure!(
            handles
                .iter()
                .all(|h| colliders.fixtures.contains_key(&h.slot)),
            "Expired chain fixture"
        );
        for (h, edge) in handles.iter().zip(&edges) {
            let fixture = colliders.fixtures.get_mut(&h.slot).unwrap();
            fixture.geometry = edge.proxy();
            let [before, _, _, after] = *edge.vertices();
            fixture.chain_neighbors = Some([before, after]);
        }
        drop(colliders);
        self.chains.segments.get_mut(&chain.slot).unwrap().edges = edges;
        Ok(())
    }

    /// Replace the topology and retire the previous segment handles.
    pub fn replace_chain(
        &mut self,
        chain: PhysicsChainHandle,
        geometry: &PhysicsChainGeometry2D,
    ) -> Result<()> {
        let old = self.chain_segments(chain)?.to_vec();
        let definition = self.chains.segments[&chain.slot].definition;
        let edges = geometry.chain_segments()?;
        let shapes: Vec<_> = edges.iter().map(|s| s.proxy()).collect();
        let handles: Vec<_> = self
            .create_defined_shapes_in(
                chain.body,
                &shapes,
                definition,
                allocator_api2::alloc::Global,
            )?
            .into_iter()
            .collect();
        self.set_chain_neighbors(chain.body, &handles, &edges)?;
        for segment in old {
            self.remove_shape(segment)?;
        }
        self.chains.segments.insert(
            chain.slot,
            ChainData {
                body: chain.body,
                user_data: self.chains.segments[&chain.slot].user_data.clone(),
                handles,
                edges,
                definition,
            },
        );
        self.propagate_chain_owner(OwnedPhysicsObject::Chain(chain));
        Ok(())
    }

    pub fn chain_user_data(&self, chain: PhysicsChainHandle) -> Result<&owners::PhysicsUserData2D> {
        self.chain_segments(chain)?;
        Ok(&self.chains.segments[&chain.slot].user_data)
    }

    pub fn set_chain_user_data(
        &mut self,
        chain: PhysicsChainHandle,
        mut data: owners::PhysicsUserData2D,
    ) -> Result<()> {
        self.chain_segments(chain)?;
        data.object_id = data.object_value_id();
        self.chains.segments.get_mut(&chain.slot).unwrap().user_data = data;
        Ok(())
    }

    pub fn chain_closest_point(
        &self,
        chain: PhysicsChainHandle,
        p: Vec2,
    ) -> Result<Option<(PhysicsShapeHandle, Vec2)>> {
        let mut best = None;
        for &s in self.chain_segments(chain)? {
            let segment = self.shape_geometry(s)?;
            let a = segment.vertices()[0];
            let edge = segment.vertices()[1] - a;
            let ratio = ((p - a).dot(edge) / edge.length_squared()).clamp(0., 1.);
            let point = a + edge * ratio;
            if best.is_none_or(|(_, old): (_, Vec2)| {
                point.distance_squared(p) < old.distance_squared(p)
            }) {
                best = Some((s, point));
            }
        }
        Ok(best)
    }
    pub fn chain_raycast(
        &self,
        chain: PhysicsChainHandle,
        origin: Vec2,
        direction: Vec2,
        length: f32,
    ) -> Result<Option<(PhysicsShapeHandle, f32, Vec2)>> {
        let mut best = None;
        for &s in self.chain_segments(chain)? {
            if let Some((t, n)) = self.shape_geometry(s)?.raycast(origin, direction, length) {
                if best.is_none_or(|(_, old, _)| t < old) {
                    best = Some((s, t, n));
                }
            }
        }
        Ok(best)
    }
    pub fn chain_cast_shape(
        &self,
        chain: PhysicsChainHandle,
        shape: &PhysicsGeometry2D,
        d: Vec2,
        length: f32,
    ) -> Result<Option<(PhysicsShapeHandle, f32, Vec2, Vec2)>> {
        if !length.is_finite() || length < 0. {
            return Ok(None);
        }
        let input = queries::CastShapeInput2D::new(shape.clone(), d.normalize_or_zero() * length);
        Ok(self
            .chain_cast_input(chain, &input, 1., false)?
            .map(|(h, hit)| (h, hit.fraction * length, hit.normal, hit.point)))
    }
    pub fn chain_cast_input(
        &self,
        chain: PhysicsChainHandle,
        input: &queries::CastShapeInput2D,
        max_fraction: f32,
        can_encroach: bool,
    ) -> Result<Option<(PhysicsShapeHandle, geometry::ShapeSweepResult2D)>> {
        let mut best = None;
        for &s in self.chain_segments(chain)? {
            if let Some(hit) = self.shape_geometry(s)?.cast_proxy_input(
                &input.geometry,
                input.translation,
                max_fraction,
                can_encroach,
            ) {
                if best.is_none_or(|(_, old): (_, geometry::ShapeSweepResult2D)| {
                    hit.fraction < old.fraction
                }) {
                    best = Some((s, hit));
                }
            }
        }
        Ok(best)
    }
}
impl Chains {
    pub(super) fn remove_body(&mut self, body: PhysicsBodyHandle) {
        self.segments.retain(|_, data| data.body != body);
    }
    pub(super) fn remove_shape(&mut self, shape: PhysicsShapeHandle) {
        for data in self.segments.values_mut() {
            if data.body == shape.body {
                if let Some(i) = data.handles.iter().position(|&s| s == shape) {
                    data.handles.remove(i);
                    data.edges.remove(i);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_chain_contacts_match_unity_at_both_faces_and_joins() -> Result<()> {
        // Unity 6000.5.11f1, one 1/60 s step, no gravity, solid shapes.
        let mut errors = Vec::new();
        let data = include_str!("testdata/unity_chain_faces.txt");
        assert_eq!(data.lines().count(), 198);
        for row in data.lines() {
            let f: Vec<_> = row.split_ascii_whitespace().collect();
            let v = Vec2::new(1., f[1].parse()?);
            let mut world = PhysicsWorld2D::new();
            world.set_gravity(Vec2::ZERO)?;
            let a = world.create_default_body()?;
            let pos = Vec2::new(f[2].parse()?, f[3].parse()?);
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    ..Default::default()
                },
                pose: PhysicsPose2D::at(pos),
                ..Default::default()
            })?;
            let path = PhysicsChainGeometry2D::new(
                vec![-2. * Vec2::X, -Vec2::X, Vec2::ZERO, v, v * 2.],
                false,
            )?;
            let chain = world.create_chain(a, &path)?;
            let geometry = match f[0] {
                "0" => PhysicsGeometry2D::circle(Vec2::ZERO, 0.2)?,
                "1" => PhysicsGeometry2D::capsule(-Vec2::X * 0.15, Vec2::X * 0.15, 0.2)?,
                "2" => PhysicsGeometry2D::rectangle(Vec2::splat(0.2))?,
                _ => unreachable!(),
            };
            world.create_defined_shape(b, geometry, world.default_shape)?;
            world.step(1. / 60.);
            let links = world.chain_segments(chain)?;
            let got = [
                world.shape_contacts(links[0])?.len(),
                world.shape_contacts(links[1])?.len(),
            ];
            if got != [f[4].parse::<usize>()?, f[5].parse::<usize>()?]
                || (got == [0, 0] && !world.pose(b)?.position.abs_diff_eq(pos, 1e-6))
            {
                errors.push(format!("{row} -> {got:?} {:?}", world.pose(b)?.position));
            }
        }
        assert!(errors.is_empty(), "{} failures: {errors:?}", errors.len());
        Ok(())
    }

    #[test]
    fn standalone_edges_keep_ghosts_and_can_be_destroyed_independently() -> Result<()> {
        use allocator_api2::alloc::Global;
        use queries::{FixtureQueryFilter2D, WorldOverlapInput2D};
        let edge = ChainSegment2D::new(-2. * Vec2::X, -Vec2::X, Vec2::X, 2. * Vec2::X)?;
        for mode in 0..3 {
            for trigger in [false, true] {
                for y in [-0.18, 0.18] {
                    let mut world = PhysicsWorld2D::new();
                    world.set_gravity(Vec2::ZERO)?;
                    let a = world.create_default_body()?;
                    let b = world.create_defined_body(PhysicsBodyDefinition2D {
                        body: Rigidbody2D {
                            body_type: BodyType2D::Dynamic,
                            ..Default::default()
                        },
                        pose: PhysicsPose2D::at(Vec2::Y * y),
                        ..Default::default()
                    })?;
                    world.create_default_shape(b, PhysicsGeometry2D::circle(Vec2::ZERO, 0.2)?)?;
                    let mut def = world.default_shape;
                    def.options.is_trigger = trigger;
                    world.default_shape.options.is_trigger = true;
                    let h = match mode {
                        0 => world.create_chain_segment(a, edge, None)?,
                        1 => world.create_chain_segment(a, edge, Some(def))?,
                        _ => {
                            let next = edge.transformed(PhysicsPose2D::at(Vec2::Y * 4.))?;
                            let handles =
                                world.create_chain_segments_in(a, &[edge, next], def, Global)?;
                            assert_eq!(world.shape_chain_segment(handles[1])?, Some(next));
                            world.destroy_shape(handles[1])?;
                            handles[0]
                        }
                    };
                    assert_eq!(world.shape_chain_segment(h)?, Some(edge));
                    assert_eq!(world.fixture(h)?.is_trigger, mode == 0 || trigger);
                    let ray = geometry::CastRayInput2D::new(y * Vec2::Y, -2. * y * Vec2::Y);
                    assert_eq!(world.shape_cast_ray(h, ray)?.is_some(), y < 0.);
                    let mut filter = FixtureQueryFilter2D::default();
                    filter.ignore.segments = true;
                    let bounds = WorldOverlapInput2D::Bounds(world.shape_geometry(h)?.bounds());
                    assert!(
                        world
                            .overlap_world_in([bounds], filter, Global)?
                            .contains(&h)
                    );
                    filter.ignore.segments = false;
                    filter.ignore.chain_segments = true;
                    assert!(
                        !world
                            .overlap_world_in([bounds], filter, Global)?
                            .contains(&h)
                    );
                    world.step(1. / 60.);
                    let contact = mode != 0 && !trigger && y < 0.;
                    assert_eq!(world.shape_contacts(h)?.len(), usize::from(contact));
                    assert_eq!(world.pose(b)?.position.y < y, contact);
                    world.destroy_shape(h)?;
                    assert!(world.shape_chain_segment(h).is_err());
                }
            }
        }
        Ok(())
    }

    #[test]
    fn chain_settings_are_independent_of_shape_defaults() -> Result<()> {
        let root = tempfile::tempdir()?;
        let factory = PhysicsChainDefinition2D::from_project(root.path(), false)?;
        assert!(factory.is_loop && !factory.trigger_events);
        assert_eq!(factory.surface.material.friction, 0.6);
        assert_eq!(factory.surface.material.restitution, 0.);
        assert_eq!(factory.contact_filter, ShapeContactFilter2D::new(
            crate::physics::PhysicsMask(1), crate::physics::PhysicsMask(u64::MAX), 0));
        let mut chain = factory;
        chain.is_loop = false;
        chain.trigger_events = true;
        chain.contact_filter.group_index = -7;
        chain.surface.tangent_speed = -3.;
        chain.surface.custom_color = [1, 2, 3, 4];
        let mut settings = PhysicsDefaults2D::default();
        settings.chain = Some(chain);
        settings.save(root.path())?;
        let saved = PhysicsDefaults2D::from_project(root.path(), true)?;
        assert_eq!(PhysicsChainDefinition2D::from_project(root.path(), true)?, chain);
        assert_eq!(PhysicsChainDefinition2D::from_project(root.path(), false)?, factory);
        assert_eq!(saved.shape_definition().surface_material(), factory.surface);
        let mut world = saved.create_world()?;
        let body = world.create_default_body()?;
        let handle = saved.create_chain(&mut world, body, vec![Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y])?;
        let segments = world.chain_segments(handle)?;
        assert_eq!(segments.len(), 1);
        let segment = world.fixture(segments[0])?;
        assert_eq!(segment.contact_filter, chain.contact_filter);
        assert_eq!(segment.surface, chain.surface);
        assert!(segment.trigger_events);
        Ok(())
    }

    #[test]
    fn chain_definition_controls_both_input_forms() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let points = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y, Vec2::new(-1., 0.5)];
        for is_loop in [true, false] {
            let mut def = PhysicsChainDefinition2D {
                is_loop,
                trigger_events: true,
                ..Default::default()
            };
            def.surface.material.friction = 0.72;
            def.surface.material.restitution = 0.45;
            def.contact_filter.group_index = 34;
            for n in 3..=5 {
                let v = &points[..n];
                let path = PhysicsChainGeometry2D::new(v.to_vec(), !is_loop)?;
                for result in [
                    world.create_chain_from(body, v, def),
                    world.create_chain_from(body, &path, def),
                ] {
                    if n == 3 && !is_loop {
                        assert!(result.is_err());
                        continue;
                    }
                    let chain = result?;
                    let links = world.chain_segments(chain)?;
                    assert_eq!(links.len(), if is_loop { n } else { n - 3 });
                    for &h in links {
                        let fixture = world.fixture(h)?;
                        assert_eq!(fixture.surface, def.surface);
                        assert_eq!(fixture.contact_filter, def.contact_filter);
                        assert!(fixture.trigger_events && !fixture.is_trigger);
                        assert_eq!(world.density(h)?, 0.);
                    }
                }
            }
        }
        Ok(())
    }

    #[test]
    fn chain_binding_propagates_but_owner_payloads_are_local() -> Result<()> {
        use OwnedPhysicsObject::{Body, Chain, Shape};
        use owners::{OwnerObject, PhysicsUserData2D};
        use std::sync::Arc;
        let mut w = PhysicsWorld2D::new();
        let body = w.create_default_body()?;
        let path =
            PhysicsChainGeometry2D::new((-2..=2).map(|i| Vec2::X * i as f32).collect(), false)?;
        let c = w.create_chain(body, &path)?;
        let b = w.create_chain(body, &path)?;
        let d = w.create_chain(body, &path)?;
        let a = Chain(c);
        let l = Shape(w.chain_segments(c)?[0]);
        let r = Shape(w.chain_segments(c)?[1]);
        let owner: Arc<OwnerObject> = Arc::new("owner");
        let other: Arc<OwnerObject> = Arc::new("other");
        let data = |integer| PhysicsUserData2D {
            integer,
            ..Default::default()
        };
        w.set_chain_user_data(c, data(777))?;
        assert!(w.set_physics_user_data(a, data(21), 0)?);
        assert!(!w.set_physics_user_data(a, data(22), -7)?);
        assert_eq!(w.assign_owners(&[l], Some(&other), 88), 1);
        assert!(w.set_physics_user_data(l, data(12), 88)?);
        let key = w.assign_owner(a, Some(&owner));
        assert!(w.owner(Body(body))?.is_none());
        for h in [a, l, r] {
            assert!(Arc::ptr_eq(&w.owner(h)?.unwrap(), &owner));
        }
        assert!(!w.set_physics_user_data(l, data(17), 88)?);
        assert_eq!(
            w.assign_owners(&[Chain(b), a, Chain(b), Chain(d)], Some(&other), 77),
            2
        );
        for chain in [b, d] {
            for &link in w.chain_segments(chain)? {
                assert!(Arc::ptr_eq(&w.owner(Shape(link))?.unwrap(), &other));
            }
        }
        assert_eq!(w.physics_user_data(a)?.integer, 21);
        assert!(w.set_physics_user_data(a, data(14), key)?);
        assert!(!w.set_physics_user_data(a, data(15), key.wrapping_add(1))?);
        assert!(w.set_physics_user_data(r, data(16), key)?);
        assert_eq!(w.physics_user_data(a)?.integer, 14);
        assert_eq!(w.physics_user_data(l)?.integer, 12);
        assert_eq!(w.physics_user_data(r)?.integer, 16);
        assert_eq!(w.chain_user_data(c)?.integer, 777);
        w.replace_chain(c, &path)?;
        assert!(w.owner(l).is_err());
        assert_eq!(w.chain_user_data(c)?.integer, 777);
        assert!(Arc::ptr_eq(
            &w.owner(Shape(w.chain_segments(c)?[0]))?.unwrap(),
            &owner
        ));
        assert!(w.destroy_owned(a, key)?);
        assert!(w.chain_user_data(c).is_err());
        Ok(())
    }

    #[test]
    fn chain_ray_reports_first_matching_link_and_native_miss() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_default_body()?;
        let path =
            PhysicsChainGeometry2D::new((-2..=2).map(|i| Vec2::X * i as f32).collect(), false)?;
        let chain = world.create_chain(body, &path)?;
        let links = world.chain_segments(chain)?;
        let data = include_str!("testdata/unity_chain_rays.txt");
        assert_eq!(data.lines().count(), 126);
        for row in data.lines() {
            let f: Vec<_> = row.split_ascii_whitespace().collect();
            let ray = geometry::CastRayInput2D {
                origin: Vec2::new(f[0].parse()?, f[1].parse()?),
                translation: Vec2::Y * f[2].parse::<f32>()?,
                max_fraction: f[3].parse()?,
            };
            let (link, hit) = world.chain_ray_result(chain, ray)?;
            let expected = if f[4] == "True" {
                Some(links[f[11].parse::<usize>()?])
            } else {
                None
            };
            assert_eq!(link, expected, "{row}");
            assert_eq!(
                hit.fraction,
                if link.is_some() {
                    f[5].parse()?
                } else {
                    f32::MAX
                },
                "{row}"
            );
            assert_eq!(hit.iterations, f[6].parse::<u32>()?);
            assert_eq!(hit.normal, Vec2::new(f[7].parse()?, f[8].parse()?));
            assert_eq!(hit.point, Vec2::new(f[9].parse()?, f[10].parse()?));
        }
        Ok(())
    }

    #[test]
    fn native_chain_cast_uses_both_faces_and_limits_encroachment() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        let path =
            PhysicsChainGeometry2D::new((-1..=3).map(|i| Vec2::X * i as f32).collect(), false)?;
        let chain = world.create_chain(body, &path)?;
        for side in [-1., 1.] {
            for x in [-0.1, 0., 0.5, 1., 1.5, 2.1] {
                let disk = PhysicsGeometry2D::circle(Vec2::new(x, side), 0.2)?;
                let input = queries::CastShapeInput2D::new(disk, Vec2::Y * (-2. * side));
                assert!(world.chain_cast_input(chain, &input, 0.4, false)?.is_none());
                let (s, h) = world.chain_cast_input(chain, &input, 1., false)?.unwrap();
                let fraction = if x < 0. || x > 2. { 0.41618407 } else { 0.4025 };
                assert_eq!(world.segment_index(chain, s)?, Some(usize::from(x > 1.)));
                assert!((h.fraction - fraction).abs() < 0.00001, "{x} {side} {h:?}");
                assert!(h.point.abs_diff_eq(Vec2::X * x.clamp(0., 2.), 0.00001));
                assert!(h.normal.y * side > 0.85);
            }
        }
        for (y, encroach, fraction, point, iterations) in [
            (0.1, false, 0., -0.05, 1),
            (0.1, true, 0.0025, 0., 2),
            (0.01, true, 0., -0.095, 1),
            (0.196, false, 0., -0.002, 1),
            (0.197, false, 0.001, 0., 2),
            (0.2, false, 0.0025, 0., 2),
        ] {
            let disk = PhysicsGeometry2D::circle(Vec2::new(0.5, y), 0.2)?;
            let input = queries::CastShapeInput2D::new(disk, -2. * Vec2::Y);
            let (_, hit) = world
                .chain_cast_input(chain, &input, 1., encroach)?
                .unwrap();
            assert!((hit.fraction - fraction).abs() < 1e-6);
            assert!(hit.point.abs_diff_eq(Vec2::new(0.5, point), 1e-6));
            assert_eq!(hit.iterations, iterations);
        }
        Ok(())
    }
    #[test]
    fn open_path_uses_ghost_endpoints_and_vertex_edits_keep_fixture_identity() -> Result<()> {
        let mut world = PhysicsWorld2D::new();
        let body = world.create_body(Default::default(), Default::default())?;
        let path = |n: usize| {
            PhysicsChainGeometry2D::new(
                (0..n).map(|i| Vec2::new(i as f32 - 1., 0.)).collect(),
                false,
            )
        };
        for n in 2..=3 {
            assert!(world.create_chain(body, &path(n)?).is_err());
        }
        assert!(world.shapes(body)?.is_empty());
        let chain = world.create_chain(body, &path(5)?)?;
        let original = world.chain_segments_in(chain, allocator_api2::alloc::Global)?;
        assert_eq!(original.len(), 2);
        assert_eq!(
            world.chain_segment_geometry(chain, 0)?.vertices(),
            &[-Vec2::X, Vec2::ZERO, Vec2::X, 2. * Vec2::X]
        );
        for x in [-1., 0., 0.5, 1., 1.5, 2.1, 3.] {
            for y in [-1., 1.] {
                let (handle, p) = world.chain_closest_point(chain, Vec2::new(x, y))?.unwrap();
                assert_eq!(p, Vec2::new(x.clamp(0., 2.), 0.));
                assert_eq!(
                    world.segment_index(chain, handle)?,
                    Some(usize::from(x > 1.))
                );
            }
        }
        let moved = PhysicsChainGeometry2D::new(
            (0..5)
                .map(|i| Vec2::new(i as f32, 5. + (i % 2) as f32))
                .collect(),
            false,
        )?;
        world.update_chain(chain, &moved)?;
        for n in [3, 4, 6, 7] {
            assert!(world.update_chain(chain, &path(n)?).is_err());
            assert_eq!(world.chain_segments(chain)?, original.as_slice());
            assert_eq!(
                world.shape_geometry(original[0])?.vertices(),
                &[Vec2::new(1., 6.), Vec2::new(2., 5.)]
            );
        }
        world.replace_chain(chain, &path(6)?)?;
        assert_eq!(world.chain_segments(chain)?.len(), 3);
        assert!(world.shape_geometry(original[0]).is_err());
        Ok(())
    }
    #[test]
    fn chain_replacement_invalidates_old_segments_but_preserves_chain() -> Result<()> {
        let mut w = PhysicsWorld2D::new();
        let b = w.create_body(Default::default(), Default::default())?;
        let line = PhysicsChainGeometry2D::new(
            vec![-Vec2::X, Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
            false,
        )?;
        let c = w.create_chain(b, &line)?;
        let old = w.chain_segments(c)?[0];
        assert_eq!(w.segment_index(c, old)?, Some(0));
        let near = w.chain_closest_point(c, Vec2::new(0.5, -1.))?.unwrap();
        assert_eq!(near.0, old);
        w.replace_chain(c, &line)?;
        assert!(w.density(old).is_err());
        w.destroy_body(b)?;
        assert!(w.chain_segments(c).is_err());
        Ok(())
    }
}

impl Chains {
    pub(super) fn is_segment(&self, h: PhysicsShapeHandle) -> bool {
        self.segments
            .values()
            .any(|data| data.body == h.body && data.handles.contains(&h))
    }
}
