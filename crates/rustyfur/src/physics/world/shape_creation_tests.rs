use super::*;
use crate::physics::{chain_segment::ChainSegment2D, geometry::PhysicsGeometry2D as G};
use allocator_api2::alloc::Global;

#[test]
fn unity_shape_definition_and_mass_for_body_and_static_creation_apis() -> Result<()> {
    // Unity 6000.5.11f1, project defaults and explicit settings differ.
    // Each batch contains two coincident shapes. Unity reports the combined
    // mass after creation for both entries. The Rust API unifies the body
    // instance and static PhysicsShape overloads in the owning world.
    let mut world = PhysicsWorld2D::new();
    let mut explicit = world.default_shape;
    explicit.density = 3.;
    explicit.hit_events = true;
    explicit.contact_events = true;
    explicit.options.trigger_events = true;
    explicit.options.contact_filter.group_index = 17;
    explicit.options.rolling_resistance = 0.375;
    explicit.options.mover_push_limit = 5.;
    let project = &mut world.default_shape;
    project.density = 7.;
    project.options.start_mass_update = false;
    project.options.is_trigger = true;
    project.hit_events = true;
    project.options.contact_filter.group_index = -4;
    project.options.rolling_resistance = 0.25;
    project.options.mover_push_limit = 42.;

    let u = Vec2::X;
    let edge = ChainSegment2D::new(-2. * u, -u, u, 2. * u)?;
    let mut rows = include_str!("testdata/unity_shape_creation.txt").lines();
    for (kind, geometry) in [
        ("Circle", G::circle(u, 0.5)?),
        ("Capsule", G::capsule(-u, u, 0.25)?),
        ("Polygon", G::rectangle(Vec2::new(1., 0.5))?),
        ("Segment", G::segment(-u, u)?),
        ("ChainSegment", edge.proxy()),
    ] {
        for mode in 0..6 {
            let b = world.create_defined_body(PhysicsBodyDefinition2D {
                body: Rigidbody2D {
                    body_type: BodyType2D::Dynamic,
                    ..Default::default()
                },
                ..Default::default()
            })?;
            let chain = kind == "ChainSegment";
            let handles = match mode {
                0 | 2 if chain => vec![world.create_chain_segment(b, edge, None)?],
                0 | 2 => vec![world.create_default_shape(b, geometry.clone())?],
                1 | 3 if chain => vec![world.create_chain_segment(b, edge, Some(explicit))?],
                1 | 3 => vec![world.create_defined_shape(b, geometry.clone(), explicit)?],
                _ if chain => world
                    .create_chain_segments_in(b, &[edge, edge], explicit, Global)?
                    .to_vec(),
                _ => world
                    .create_defined_shapes_in(
                        b,
                        &[geometry.clone(), geometry.clone()],
                        explicit,
                        Global,
                    )?
                    .to_vec(),
            };
            assert_eq!(handles.len(), if mode >= 4 { 2 } else { 1 });
            if handles.len() == 2 {
                assert_ne!(handles[0], handles[1]);
            }
            for h in handles {
                let row = rows.next().unwrap();
                let t: Vec<_> = row.split_ascii_whitespace().collect();
                let float = |i: usize| t[i].parse::<f32>().unwrap();
                let flag = |i: usize| t[i] == "True";
                let fixture = world.fixture(h)?;
                assert_eq!(t[1].parse::<usize>()?, mode);
                assert_eq!(t[2], kind);
                assert_eq!(fixture.geometry, geometry);
                assert_eq!(world.shape_chain_segment(h)?.is_some(), chain);
                assert_eq!(world.density(h)?, float(3));
                assert_eq!(fixture.start_mass_update, flag(4));
                assert_eq!(fixture.is_trigger, flag(5));
                assert_eq!(fixture.event_flags.hit, flag(6));
                assert_eq!(fixture.event_flags.contact, flag(7));
                assert_eq!(fixture.trigger_events, flag(8));
                assert_eq!(fixture.contact_filter.group_index, t[9].parse::<i32>()?);
                assert_eq!(fixture.surface.rolling_resistance, float(10));
                assert_eq!(fixture.mover_data.push_limit, float(11));
                let mc = world.body_mass_configuration(b)?;
                assert!((mc.mass - float(12)).abs() < 1e-5, "{row} {mc:?}");
                assert!(mc.center.abs_diff_eq(Vec2::new(float(13), float(14)), 1e-5));
                assert!(
                    (mc.rotational_inertia - float(15)).abs() < 1e-5,
                    "{row} {mc:?}"
                );
            }
            world.destroy_body(b)?;
        }
    }
    assert!(rows.next().is_none());
    Ok(())
}
