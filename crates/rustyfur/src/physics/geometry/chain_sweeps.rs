use super::*;

// Unity 6000.5.11f1. Each row has the moving shape group, sample number,
// origin, translation, ordered vertices, then hit/fraction/iterations/normal/point.
fn pair(s: &str) -> Vec2 {
    let (x, y) = s.split_once(',').unwrap();
    Vec2::new(x.parse().unwrap(), y.parse().unwrap())
}

#[test]
fn standalone_chain_cast_matches_native_edge_order() -> Result<()> {
    let data = include_str!("chain_sweeps_unity.txt");
    let mut mismatches = Vec::new();
    let mut hits = 0;
    for row in data.lines() {
        let mut fields = row.split_ascii_whitespace();
        let convex = fields.next().unwrap() == "convex";
        let i: usize = fields.next().unwrap().parse()?;
        let p = pair(fields.next().unwrap());
        let travel = pair(fields.next().unwrap());
        let native = fields
            .next_back()
            .unwrap()
            .split(',')
            .map(str::parse::<f32>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let chain = PhysicsChainGeometry2D::new(fields.map(pair).collect(), false)?;
        let moving = if !convex {
            PhysicsGeometry2D::circle(p, 0.2)?
        } else if i % 2 == 0 {
            PhysicsGeometry2D::capsule(p - Vec2::Y * 0.25, p + Vec2::Y * 0.25, 0.2)?
        } else {
            // The native probe constructs a hull from world-space points.
            // Rebuilding it determines the first support vertex for initial overlaps.
            let corners = PhysicsGeometry2D::rectangle(Vec2::new(0.3, 0.2))?
                .transformed(PhysicsPose2D::at(p));
            PolygonGeometry2D::create(corners.vertices(), 0.).shape_proxy()?
        };
        let max_fraction = if convex && i % 3 == 0 { 0.5 } else { 1. };
        let hit = chain.cast_proxy_input(&moving, travel, max_fraction, convex && i % 5 == 0);
        hits += usize::from(native[0] == 1.);
        let matches = match hit {
            None => native[0] == 0.,
            Some(h) => {
                native[0] == 1.
                    && (h.fraction - native[1]).abs() < 1e-5
                    && h.iterations == native[2] as u32
                    && h.normal.abs_diff_eq(Vec2::new(native[3], native[4]), 1e-4)
                    && h.point.abs_diff_eq(Vec2::new(native[5], native[6]), 1e-4)
            }
        };
        if !matches {
            mismatches.push(format!("{row} -> {hit:?}"));
        }
    }
    assert_eq!((data.lines().count(), hits), (1400, 165));
    assert!(
        mismatches.is_empty(),
        "{} failures\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    Ok(())
}
