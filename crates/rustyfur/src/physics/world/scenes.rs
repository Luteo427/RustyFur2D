//! Application-owned collection of simulation worlds. Its default scene always exists.
use super::{OwnedPhysicsObject, PhysicsOwnerKey, PhysicsWorld2D};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PhysicsSceneHandle2D(pub(super) u64);
pub struct PhysicsScenes2D {
    default_scene: PhysicsSceneHandle2D,
    worlds: BTreeMap<PhysicsSceneHandle2D, PhysicsWorld2D>,
}
impl Default for PhysicsScenes2D {
    fn default() -> Self {
        let world = PhysicsWorld2D::new_registered(true);
        let id = PhysicsSceneHandle2D(world.id);
        Self {
            default_scene: id,
            worlds: BTreeMap::from([(id, world)]),
        }
    }
}
impl PhysicsWorld2D {
    pub fn destroy_shape_batch<'a>(
        worlds: impl IntoIterator<Item = &'a mut PhysicsWorld2D>,
        shapes: &[super::PhysicsShapeHandle], update_mass: bool,
    ) -> (usize, Vec<super::PhysicsBodyHandle>) {
        let mut by_world: std::collections::HashMap<_,_> = worlds.into_iter().map(|w| (w.id,w)).collect();
        let mut removed = 0;
        let mut changed = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for &shape in shapes {
            let Some(world) = by_world.get_mut(&shape.body.world) else {
                continue;
            };
            if world.destroy_shape_with_mass_update(shape,false).is_err() {
                continue;
            }
            removed += 1;
            if update_mass && seen.insert(shape.body) {
                changed.push(shape.body);
            }
        }
        changed.retain(|body| {
            by_world
                .get_mut(&body.world)
                .unwrap()
                .apply_mass_from_shapes(*body)
                .is_err()
        });
        (removed, changed)
    }
}
impl PhysicsScenes2D {
    /// Looks up each shape in its own simulation, including mixed-world spans.
    pub fn shape_distance_result(&self, shape: super::PhysicsShapeHandle,
        target: super::ShapeDistanceTarget2D<'_>, use_radii: bool) -> anyhow::Result<super::geometry::ShapeDistanceResult2D> {
        super::distance::query_distance(shape, target, use_radii, |body|
            self.get(PhysicsSceneHandle2D(body.world)).ok_or_else(|| anyhow::anyhow!("Unknown physics world")))
    }
    /// Routes each edit to its owning world in submission order, including repeated bodies.
    pub fn apply_force_batch(
        &mut self, edits: &[super::batches::BodyForceEdit2D], mode: super::ForceMode2D,
    ) -> usize {
        edits.iter().filter(|edit| {
            self.worlds.get_mut(&PhysicsSceneHandle2D(edit.body.world))
                .is_some_and(|world| edit.apply(world, mode))
        }).count()
    }
    pub fn destroy_body_batch(&mut self, bodies: &[super::PhysicsBodyHandle]) -> usize {
        bodies
            .iter()
            .filter(|&&body| {
                self.worlds
                    .get_mut(&PhysicsSceneHandle2D(body.world))
                    .is_some_and(|world| world.destroy_body(body).is_ok())
            })
            .count()
    }

    /// Returns removed shape count and bodies whose remaining geometry could not supply a mass frame.
    pub fn destroy_shape_batch(
        &mut self,
        shapes: &[super::PhysicsShapeHandle],
        update_mass: bool,
    ) -> (usize, Vec<super::PhysicsBodyHandle>) {
        PhysicsWorld2D::destroy_shape_batch(self.worlds.values_mut(), shapes, update_mass)
    }

    /// Attempt each joint independently, preserving protected joints and ignoring stale handles.
    pub fn destroy_joint_batch(&mut self, joints: &[super::PhysicsJointHandle]) -> usize {
        joints
            .iter()
            .filter(|&&joint| {
                self.worlds
                    .get_mut(&PhysicsSceneHandle2D(joint.body.world))
                    .is_some_and(|world| world.destroy_joint(joint).is_ok())
            })
            .count()
    }

    fn body_world(&self, body: super::PhysicsBodyHandle) -> Option<&PhysicsWorld2D> {
        self.worlds.values().find(|world| world.id == body.world)
    }

    pub fn transform_batch(
        &self,
        bodies: &[super::PhysicsBodyHandle],
    ) -> Vec<super::batches::BodyTransformEdit2D> {
        bodies
            .iter()
            .map(|&body| {
                self.body_world(body)
                    .and_then(|w| w.transform_edit(body).ok())
                    .unwrap_or_else(|| super::batches::BodyTransformEdit2D::new(body))
            })
            .collect()
    }

    pub fn velocity_batch(
        &self,
        bodies: &[super::PhysicsBodyHandle],
    ) -> Vec<super::batches::BodyVelocityEdit2D> {
        bodies
            .iter()
            .map(|&body| {
                self.body_world(body)
                    .and_then(|w| w.velocity_edit(body).ok())
                    .unwrap_or_else(|| super::batches::BodyVelocityEdit2D::new(body))
            })
            .collect()
    }

    pub fn apply_transform_batch(
        &mut self,
        edits: &[super::batches::BodyTransformEdit2D],
    ) -> usize {
        self.worlds
            .values_mut()
            .map(|w| w.apply_transform_edits(edits))
            .sum()
    }
    pub fn apply_velocity_batch(&mut self, edits: &[super::batches::BodyVelocityEdit2D]) -> usize {
        self.worlds
            .values_mut()
            .map(|w| w.apply_velocity_edits(edits))
            .sum()
    }
    pub fn assign_owners(
        &mut self,
        objects: &[(PhysicsSceneHandle2D, OwnedPhysicsObject)],
        owner: Option<&std::sync::Arc<super::OwnerObject>>,
        key: i32,
    ) -> usize {
        objects
            .iter()
            .map(|(scene, h)| {
                self.get_mut(*scene)
                    .map_or(0, |w| w.assign_owners(&[*h], owner, key))
            })
            .sum()
    }
    pub fn default_scene(&self) -> PhysicsSceneHandle2D {
        self.default_scene
    }
    pub fn worlds(&self) -> impl ExactSizeIterator<Item = PhysicsSceneHandle2D> + '_ {
        self.worlds.keys().copied()
    }
    pub fn create(&mut self) -> PhysicsSceneHandle2D {
        let world = PhysicsWorld2D::new();
        let id = PhysicsSceneHandle2D(world.id);
        self.worlds.insert(id, world);
        id
    }
    pub fn get(&self, scene: PhysicsSceneHandle2D) -> Option<&PhysicsWorld2D> {
        self.worlds.get(&scene)
    }
    pub fn get_mut(&mut self, scene: PhysicsSceneHandle2D) -> Option<&mut PhysicsWorld2D> {
        self.worlds.get_mut(&scene)
    }
    pub fn is_valid(&self, scene: PhysicsSceneHandle2D) -> bool {
        self.worlds.contains_key(&scene)
    }
    pub fn is_empty(&self, scene: PhysicsSceneHandle2D) -> Option<bool> {
        Some(
            self.get(scene)?
                .world
                .query::<&crate::components::Rigidbody2D>()
                .iter()
                .next()
                .is_none(),
        )
    }
    pub fn destroy_with_numeric_key(&mut self, scene: PhysicsSceneHandle2D, key: i32) -> bool {
        if scene == self.default_scene
            || !self
                .get(scene)
                .is_some_and(|w| w.numeric_key_matches(OwnedPhysicsObject::World, key))
        {
            return false;
        }
        self.worlds.remove(&scene).is_some()
    }
    pub fn destroy(&mut self, scene: PhysicsSceneHandle2D, key: Option<&PhysicsOwnerKey>) -> bool {
        if scene == self.default_scene
            || !self
                .get(scene)
                .is_some_and(|w| w.owner_key_matches(OwnedPhysicsObject::World, key))
        {
            return false;
        }
        self.worlds.remove(&scene).is_some()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_shape_destruction_preserves_owners_chain_segments_and_optional_mass() -> anyhow::Result<()> {
        use super::super::{geometry::{PhysicsChainGeometry2D,PhysicsGeometry2D},PhysicsBodyDefinition2D,Rigidbody2D};
        use glam::Vec2;
        for update in [false,true] {
            let mut first=PhysicsWorld2D::new();
            let mut second=PhysicsWorld2D::new();
            let def=PhysicsBodyDefinition2D {body:Rigidbody2D::default(),..Default::default()};
            let a=first.create_defined_body(def)?;
            let b=second.create_defined_body(def)?;
            let disk=PhysicsGeometry2D::circle(Vec2::ZERO,0.5)?;
            let x=first.create_shape(a,disk.clone(),1.)?;
            let y=second.create_shape(b,disk.clone(),1.)?;
            let protected=first.create_shape(a,disk,1.)?;
            first.assign_owners(&[OwnedPhysicsObject::Shape(protected)],None,42);
            let line=PhysicsChainGeometry2D::new(vec![Vec2::ZERO,Vec2::X,Vec2::Y,-Vec2::X],true)?;
            let chain=first.create_chain(a,&line)?;
            let link=first.chain_segments(chain)?[0];
            assert!(first.destroy_shape_with_key(link,update,0).is_err());
            assert!(first.destroy_shape_with_key(protected,update,0).is_err());
            let removed=PhysicsWorld2D::destroy_shape_batch([&mut first,&mut second], &[x,link,protected,y,x],update);
            assert_eq!(removed,(2,vec![]));
            assert!(first.density(x).is_err() && second.density(y).is_err());
            assert!(first.density(link).is_ok() && first.density(protected).is_ok());
            let mass=std::f32::consts::FRAC_PI_4;
            assert!((first.body_mass_configuration(a)?.mass-if update {mass} else {2.*mass}).abs()<1e-6);
            assert!((second.body_mass_configuration(b)?.mass-if update {0.} else {mass}).abs()<1e-6);
            first.destroy_shape_with_key(protected,update,42)?;
            assert!((first.body_mass_configuration(a)?.mass-if update {0.} else {2.*mass}).abs()<1e-6);
        }
        Ok(())
    }

    #[test]
    fn force_edits_replace_slots_and_route_repeated_bodies_across_worlds() -> anyhow::Result<()> {
        use super::super::{batches::BodyForceEdit2D, geometry::PhysicsGeometry2D, ForceMode2D};
        use glam::Vec2;
        let mut scenes = PhysicsScenes2D::default();
        let first = scenes.default_scene();
        let second = scenes.create();
        let mut body_in = |scene| -> anyhow::Result<_> {
            let world = scenes.get_mut(scene).unwrap();
            world.gravity = Vec2::ZERO;
            let body = world.create_body(Default::default(), Default::default())?;
            world.create_shape(body, PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?, 1.)?;
            world.apply_mass_from_shapes(body)?;
            Ok(body)
        };
        let a = body_in(first)?;
        let b = body_in(second)?;
        let mut x = BodyForceEdit2D::new(a);
        x.set_linear(9. * Vec2::Y, Some(Vec2::X), true);
        x.set_linear(2. * Vec2::X, None, true);
        x.set_angular(3., false);
        let mut y = BodyForceEdit2D::new(b);
        y.set_linear(2. * Vec2::Y, Some(Vec2::X), true);
        assert_eq!(scenes.apply_force_batch(&[x, y, x], ForceMode2D::Impulse), 3);
        let pi = std::f32::consts::PI;
        let check = |world: &PhysicsWorld2D, body, linear, angular: f32| -> anyhow::Result<()> {
            let (v, w) = world.velocity(body)?;
            assert!(v.abs_diff_eq(linear, 1e-5), "{v:?} vs {linear:?}");
            assert!((w - angular).abs() < 1e-5, "{w} vs {angular}");
            Ok(())
        };
        check(scenes.get(first).unwrap(), a, 4. * Vec2::X / pi, 12. / pi)?;
        check(scenes.get(second).unwrap(), b, 2. * Vec2::Y / pi, 4. / pi)?;
        x.set_linear(10. * Vec2::Y, None, true);
        x.set_linear(3. * Vec2::X, Some(Vec2::Y), true);
        x.set_angular(1., true);
        y = BodyForceEdit2D::new(b);
        y.set_linear(5. * Vec2::Y, None, true);
        assert_eq!(scenes.apply_force_batch(&[x, y], ForceMode2D::Force), 2);
        scenes.get_mut(first).unwrap().step(0.1);
        scenes.get_mut(second).unwrap().step(0.1);
        check(scenes.get(first).unwrap(), a, 4.3 * Vec2::X / pi, 11.6 / pi)?;
        check(scenes.get(second).unwrap(), b, 2.5 * Vec2::Y / pi, 4. / pi)?;
        Ok(())
    }
    #[test]
    fn body_and_shape_removal_respects_chain_membership_and_protected_bodies() -> anyhow::Result<()>
    {
        use super::super::geometry::{PhysicsChainGeometry2D, PhysicsGeometry2D};
        use glam::Vec2;
        let mut scenes = PhysicsScenes2D::default();
        let first = scenes.default_scene();
        let second = scenes.create();
        let w = scenes.get_mut(first).unwrap();
        let a = w.create_body(Default::default(), Default::default())?;
        let circle = PhysicsGeometry2D::circle(Vec2::ZERO, 1.)?;
        let shape = w.create_shape(a, circle.clone(), 1.)?;
        let remaining = w.create_shape(a, circle, 2.)?;
        let line = PhysicsChainGeometry2D::new(vec![-Vec2::X, Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y], false)?;
        let chain = w.create_chain(a, &line)?;
        let segment = w.chain_segments(chain)?[0];
        let w = scenes.get_mut(second).unwrap();
        let b = w.create_body(Default::default(), Default::default())?;
        w.assign_owners(&[OwnedPhysicsObject::Body(b)], None, 42);
        assert_eq!(
            scenes.destroy_shape_batch(&[shape, segment, shape], true),
            (1, vec![])
        );
        assert_eq!(scenes.get(first).unwrap().density(remaining)?, 2.);
        assert_eq!(
            scenes.get(first).unwrap().chain_segments(chain)?[0],
            segment
        );
        assert_eq!(scenes.destroy_body_batch(&[a, b, a]), 1);
        assert!(scenes.get(first).unwrap().density(remaining).is_err());
        assert!(scenes.get(second).unwrap().pose(b).is_ok());
        Ok(())
    }
    #[test]
    fn batches_preserve_order_and_skip_invalid_values_across_scenes() -> anyhow::Result<()> {
        let mut scenes = PhysicsScenes2D::default();
        let first = scenes.default_scene();
        let second = scenes.create();
        let a = scenes
            .get_mut(first)
            .unwrap()
            .create_body(Default::default(), Default::default())?;
        let b = scenes
            .get_mut(second)
            .unwrap()
            .create_body(Default::default(), Default::default())?;
        let mut values = scenes.velocity_batch(&[b, a, b]);
        values[0].linear = Some(glam::Vec2::Y);
        values[0].angular = None;
        values[1].linear = Some(glam::Vec2::NAN);
        values[2].linear = None;
        values[2].angular = Some(2.);
        assert_eq!(scenes.apply_velocity_batch(&values), 2);
        assert_eq!(
            scenes.get(second).unwrap().velocity(b)?,
            (glam::Vec2::Y, 2.)
        );
        assert_eq!(
            scenes.get(first).unwrap().velocity(a)?,
            (glam::Vec2::ZERO, 0.)
        );
        Ok(())
    }
    #[test]
    fn registry_preserves_default_and_validates_owner_across_worlds() -> anyhow::Result<()> {
        let mut scenes = PhysicsScenes2D::default();
        let default = scenes.default_scene();
        assert_eq!(scenes.worlds().collect::<Vec<_>>(), [default]);
        assert!(!scenes.destroy(default, None));
        let other = scenes.create();
        let wrong = scenes.get_mut(default).unwrap().create_owner_key(None)?;
        let w = scenes.get_mut(other).unwrap();
        let key = w.create_owner_key(None)?;
        w.set_owner(&[OwnedPhysicsObject::World], &key)?;
        w.create_body(Default::default(), Default::default())?;
        assert_eq!(scenes.is_empty(other), Some(false));
        assert!(!scenes.destroy(other, Some(&wrong)));
        assert!(!scenes.destroy(other, None));
        assert!(scenes.destroy(other, Some(&key)));
        assert!(!scenes.is_valid(other));
        Ok(())
    }
}
