use super::*;
use crate::components::Transform;
use glam::{Mat4, Quat, Vec3};

/// Runtime Transform stores world TRS. Keep the missing shear separately so a
/// round trip through a rotated, non-uniform parent does not lose local axes.
#[derive(Clone, Copy)]
pub(crate) struct AffinePose {
    pub matrix: Mat4,
    pub pose: Transform,
    pub local: Transform,
    parent: Option<Entity>,
    parent_matrix: Mat4,
}

fn matrix(t: Transform) -> Mat4 {
    Mat4::from_scale_rotation_translation(t.scale, t.rotation, t.position)
}
fn project(m: Mat4, q: Quat) -> Vec3 {
    let basis = Mat4::from_quat(q.conjugate()) * m;
    Vec3::new(basis.x_axis.x, basis.y_axis.y, basis.z_axis.z)
}
fn reflected(q: Quat, basis: Mat4) -> Quat {
    if basis.determinant() < 0. {
        q.conjugate()
    } else {
        q
    }
}
pub(crate) fn saved(world: &World, e: Entity) -> Option<AffinePose> {
    let state = *world.get::<&AffinePose>(e).ok()?;
    let t = *world.get::<&Transform>(e).ok()?;
    let parent = world.get::<&SceneParent>(e).ok().map(|p| p.0);
    (state.pose == t && state.parent == parent).then_some(state)
}
fn read(world: &World, e: Option<Entity>) -> AffinePose {
    let pose = e
        .and_then(|e| world.get::<&Transform>(e).ok().map(|v| *v))
        .unwrap_or_default();
    e.and_then(|e| saved(world, e)).unwrap_or(AffinePose {
        matrix: matrix(pose),
        pose,
        local: pose,
        parent: None,
        parent_matrix: Mat4::IDENTITY,
    })
}
/// Exact runtime local-to-world matrix, including shear retained on reparenting.
pub fn world_matrix(world: &World, e: Entity) -> Result<Mat4> {
    world.get::<&Transform>(e)?;
    Ok(read(world, Some(e)).matrix)
}
fn local_for(parent: AffinePose, pose: Transform) -> Result<Transform> {
    let rotation = reflected(
        parent.pose.rotation.inverse() * pose.rotation,
        parent.matrix,
    )
    .normalize();
    let unit = parent.matrix * Mat4::from_quat(rotation);
    let scale = pose.scale / project(unit, pose.rotation);
    let position = parent.matrix.inverse().transform_point3(pose.position);
    ensure!(
        position.is_finite() && scale.is_finite(),
        "Cannot recover local pose through a singular transform"
    );
    Ok(Transform {
        position,
        rotation,
        scale,
    })
}
pub fn local_transform(world: &World, e: Entity) -> Result<Transform> {
    let pose = *world.get::<&Transform>(e)?;
    let parent = world.get::<&SceneParent>(e).ok().map(|p| p.0);
    if parent.is_none() {
        return Ok(pose);
    }
    let base = read(world, parent);
    if let Some(state) = saved(world, e).filter(|state| state.parent_matrix == base.matrix) {
        return Ok(state.local);
    }
    local_for(base, pose)
}

pub(super) fn plan(
    world: &World,
    root: Entity,
    parent: Option<Entity>,
    keep_world: bool,
) -> Result<Vec<(Entity, AffinePose)>> {
    let mut updates = Vec::new();
    let mut changed = HashMap::new();
    for e in descendants_with::<Transform>(world, root, true) {
        let old = *world.get::<&Transform>(e)?;
        let target = if e == root {
            parent
        } else {
            world.get::<&SceneParent>(e).ok().map(|p| p.0)
        };
        let base = target
            .and_then(|p| changed.get(&p).copied())
            .unwrap_or_else(|| read(world, target));
        let local = if e == root && keep_world {
            local_for(base, old)?
        } else {
            local_transform(world, e)?
        };
        let m = base.matrix * matrix(local);
        let rotation = (base.pose.rotation * reflected(local.rotation, base.matrix)).normalize();
        let pose = if e == root && keep_world {
            old
        } else {
            Transform {
                position: m.w_axis.truncate(),
                rotation,
                scale: project(m, rotation),
            }
        };
        ensure!(
            m.is_finite() && pose.scale.is_finite(),
            "Invalid new hierarchy transform"
        );
        let state = AffinePose {
            pose,
            matrix: m,
            local,
            parent: target,
            parent_matrix: base.matrix,
        };
        changed.insert(e, state);
        updates.push((e, state));
    }
    Ok(updates)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reparent_and_detach_match_native_affine_axes() -> Result<()> {
        for row in include_str!("unity_reparent.tsv").lines() {
            let mut fields = row.split_whitespace();
            let detach = fields.next() == Some("BACK");
            let keep = fields.next() == Some("True");
            let values = fields
                .map(str::parse::<f32>)
                .collect::<Result<Vec<_>, _>>()?;
            let mut w = World::new();
            let spawn = |w: &mut World, position: Vec3, degrees: f32, scale: Vec3| {
                w.spawn((Transform {
                    position,
                    scale,
                    rotation: Quat::from_rotation_z(degrees.to_radians()),
                },))
            };
            let a = spawn(
                &mut w,
                Vec3::new(3., -2., 5.),
                20.,
                Vec3::new(values[0], 3., 2.),
            );
            let b = spawn(
                &mut w,
                Vec3::new(-1., 1., 3.),
                values[1],
                Vec3::new(4., 0.5, 1.),
            );
            let c = spawn(&mut w, Vec3::new(2., -1., 1.), 35., Vec3::ONE);
            set_parent_with_pose(&mut w, c, Some(b), false)?;
            set_parent_with_pose(&mut w, b, Some(a), keep)?;
            if detach {
                set_parent_with_pose(&mut w, b, None, keep)?;
            }
            for (e, v) in [b, c].into_iter().zip(values[2..].chunks_exact(16)) {
                let t = *w.get::<&Transform>(e)?;
                let m = world_matrix(&w, e)?;
                let local = local_transform(&w, e)?;
                let check = |p: Vec3, i: usize| {
                    assert!(
                        p.abs_diff_eq(Vec3::from_slice(&v[i..]), 1e-4),
                        "{row} {i} {p:?}"
                    )
                };
                check(t.position, 0);
                assert!(
                    (t.rotation * Vec3::X)
                        .abs_diff_eq(Quat::from_rotation_z(v[3].to_radians()) * Vec3::X, 1e-4),
                    "{row}"
                );
                check(t.scale, 4);
                check(local.scale, 7);
                check(m.x_axis.truncate(), 10);
                check(m.y_axis.truncate(), 13);
            }
        }
        Ok(())
    }
}
