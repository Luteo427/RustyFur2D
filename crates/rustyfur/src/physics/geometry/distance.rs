use super::*;

/// A low-level shape sweep, including hits at the initial position.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeSweepResult2D {
    pub fraction: f32,
    pub normal: Vec2,
    pub point: Vec2,
    pub iterations: u32,
}

impl PhysicsGeometry2D {
    pub fn cast_proxy_input(
        &self,
        moving: &Self,
        translation: Vec2,
        max_fraction: f32,
        can_encroach: bool,
    ) -> Option<ShapeSweepResult2D> {
        self.cast_proxy_counted(moving, translation, max_fraction, can_encroach, &mut 0)
    }

    pub(super) fn cast_proxy_counted(
        &self,
        moving: &Self,
        translation: Vec2,
        max_fraction: f32,
        can_encroach: bool,
        count: &mut u32,
    ) -> Option<ShapeSweepResult2D> {
        const SLOP: f32 = 0.005;
        const TOLERANCE: f32 = SLOP * 0.25;
        if !translation.is_finite() || !max_fraction.is_finite() || max_fraction < 0. {
            return None;
        }
        let mut target = (self.radius() + moving.radius() - SLOP).max(SLOP);
        let mut fraction = 0.;
        for iterations in 1..=20 {
            *count = iterations;
            let pose = PhysicsPose2D {
                position: translation * fraction,
                radians: 0.,
            };
            let d = self
                .distance_result_at(Default::default(), moving, pose, false)
                .ok()?;
            if d.distance <= target + TOLERANCE {
                if iterations == 1 && can_encroach && d.distance > 2. * SLOP {
                    target = d.distance - SLOP;
                } else if iterations == 1 {
                    let a = d.point_a + d.normal * self.radius();
                    let b = d.point_b - d.normal * moving.radius();
                    return Some(ShapeSweepResult2D {
                        fraction,
                        normal: Vec2::ZERO,
                        point: (a + b) * 0.5,
                        iterations,
                    });
                } else {
                    return Some(ShapeSweepResult2D {
                        fraction,
                        normal: d.normal,
                        point: d.point_a + d.normal * self.radius(),
                        iterations,
                    });
                }
            }
            let approach = -translation.dot(d.normal);
            if approach <= 0. {
                return None;
            }
            let next = fraction + (d.distance - target) / approach;
            if !next.is_finite() || next > max_fraction || next <= fraction {
                return None;
            }
            fraction = next;
        }
        None
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShapeDistanceResult2D {
    pub point_a: Vec2,
    pub point_b: Vec2,
    pub normal: Vec2,
    pub distance: f32,
    pub iterations: u32,
}

#[derive(Clone, Copy)]
struct Support {
    indices: (usize, usize),
    a: Vec2,
    b: Vec2,
    difference: Vec2,
    weight: f32,
}

impl Support {
    fn new(ia: usize, ib: usize, a: Vec2, b: Vec2) -> Self {
        Self {
            indices: (ia, ib),
            a,
            b,
            difference: a - b,
            weight: 1.,
        }
    }
}

struct Simplex {
    vertices: [Support; 3],
    len: usize,
}

impl Simplex {
    fn point(&mut self, index: usize) -> Vec2 {
        let vertex = self.vertices[index];
        self.vertices[0] = Support {
            weight: 1.,
            ..vertex
        };
        self.len = 1;
        -vertex.difference
    }

    fn edge(&mut self, i: usize, j: usize) -> Vec2 {
        let (a, b) = (self.vertices[i], self.vertices[j]);
        let edge = b.difference - a.difference;
        let toward_b = -a.difference.dot(edge);
        let toward_a = b.difference.dot(edge);
        if toward_b <= 0. {
            return self.point(i);
        }
        if toward_a <= 0. {
            return self.point(j);
        }
        let inverse = (toward_a + toward_b).recip();
        self.vertices[0] = Support {
            weight: toward_a * inverse,
            ..a
        };
        self.vertices[1] = Support {
            weight: toward_b * inverse,
            ..b
        };
        self.len = 2;
        edge.perp() * (a.difference + b.difference).perp_dot(edge)
    }

    fn reduce(&mut self) -> Vec2 {
        if self.len == 1 {
            return self.point(0);
        }
        if self.len == 2 {
            return self.edge(0, 1);
        }
        let [a, b, c] = self.vertices.map(|v| v.difference);
        let orientation = (b - a).perp_dot(c - a);
        let areas = [b.perp_dot(c), c.perp_dot(a), a.perp_dot(b)];
        let weights = areas.map(|x| x * orientation);
        // Choose the closest vertex or edge in the triangle's exterior regions.
        for (i, j, k) in [(0, 1, 2), (1, 2, 0), (2, 0, 1)] {
            let p = self.vertices[i].difference;
            let q = self.vertices[j].difference;
            let r = self.vertices[k].difference;
            if p.dot(q - p) >= 0. && p.dot(r - p) >= 0. {
                return self.point(i);
            }
            if weights[k] <= 0. && p.dot(q - p) < 0. && q.dot(q - p) > 0. {
                return self.edge(i, j);
            }
        }
        let inverse = weights.iter().sum::<f32>().recip();
        for (vertex, weight) in self.vertices.iter_mut().zip(weights) {
            vertex.weight = weight * inverse;
        }
        Vec2::ZERO
    }

    fn witnesses(&self) -> (Vec2, Vec2) {
        self.vertices[..self.len]
            .iter()
            .fold((Vec2::ZERO, Vec2::ZERO), |(a, b), s| {
                (a + s.weight * s.a, b + s.weight * s.b)
            })
    }
}

fn farthest(points: &[Vec2], axis: Vec2) -> usize {
    let mut best = 0;
    let mut projection = points[0].dot(axis);
    for (i, point) in points.iter().enumerate().skip(1) {
        let next = point.dot(axis);
        if next > projection {
            best = i;
            projection = next;
        }
    }
    best
}

impl PhysicsGeometry2D {
    /// Closest points and support iterations for convex geometry in independent poses.
    pub fn distance_result_at(
        &self,
        pose: PhysicsPose2D,
        other: &Self,
        other_pose: PhysicsPose2D,
        use_radii: bool,
    ) -> Result<ShapeDistanceResult2D> {
        ShapeDistanceProxy2D::from(self).distance_at(
            pose,
            ShapeDistanceProxy2D::from(other),
            other_pose,
            use_radii,
        )
    }
}

/// A borrowed support point cloud with a rounded margin. The order of the
/// points breaks ties between equally distant support vertices.
#[derive(Clone, Copy, Debug, Default)]
pub struct ShapeDistanceProxy2D<'a> {
    pub vertices: &'a [Vec2],
    pub radius: f32,
}

impl<'a> From<&'a PhysicsGeometry2D> for ShapeDistanceProxy2D<'a> {
    fn from(geometry: &'a PhysicsGeometry2D) -> Self {
        Self {
            vertices: geometry.vertices(),
            radius: geometry.radius(),
        }
    }
}

impl ShapeDistanceProxy2D<'_> {
    pub fn distance_at(
        self,
        pose: PhysicsPose2D,
        other: ShapeDistanceProxy2D<'_>,
        other_pose: PhysicsPose2D,
        use_radii: bool,
    ) -> Result<ShapeDistanceResult2D> {
        if self.vertices.is_empty() || other.vertices.is_empty() {
            return Ok(ShapeDistanceResult2D::default());
        }
        for proxy in [self, other] {
            ensure!(
                proxy.radius.is_finite()
                    && proxy.radius >= 0.
                    && proxy.vertices.iter().all(|p| p.is_finite()),
                "Invalid distance proxy"
            );
        }
        ensure!(
            pose.position.is_finite()
                && pose.radians.is_finite()
                && other_pose.position.is_finite()
                && other_pose.radians.is_finite(),
            "Invalid distance query"
        );
        let inverse_rotation = PhysicsPose2D {
            position: Vec2::ZERO,
            radians: -pose.radians,
        };
        let relative = PhysicsPose2D {
            position: inverse_rotation.vector(other_pose.position - pose.position),
            radians: other_pose.radians - pose.radians,
        };
        let left = self.vertices;
        let right: Vec<_> = other.vertices.iter().map(|&p| relative.point(p)).collect();
        let seed = Support::new(0, 0, left[0], right[0]);
        let mut simplex = Simplex {
            vertices: [seed; 3],
            len: 1,
        };
        let mut axis = Vec2::ZERO;
        let mut iterations = 0;
        while iterations < 20 {
            let previous = simplex.vertices.map(|v| v.indices);
            let previous_len = simplex.len;
            axis = simplex.reduce();
            if axis.length_squared() < f32::EPSILON * f32::EPSILON {
                let (a, b) = simplex.witnesses();
                return Ok(ShapeDistanceResult2D {
                    point_a: pose.point(a),
                    point_b: pose.point(if simplex.len == 3 { a } else { b }),
                    ..Default::default()
                });
            }
            let ia = farthest(left, axis);
            let ib = farthest(&right, -axis);
            iterations += 1;
            if previous[..previous_len].contains(&(ia, ib)) {
                break;
            }
            simplex.vertices[simplex.len] = Support::new(ia, ib, left[ia], right[ib]);
            simplex.len += 1;
        }
        let (a, b) = simplex.witnesses();
        let normal = pose.vector(axis.normalize());
        let mut result = ShapeDistanceResult2D {
            point_a: pose.point(a),
            point_b: pose.point(b),
            distance: a.distance(b),
            normal,
            iterations,
        };
        if use_radii {
            result.distance = (result.distance - self.radius - other.radius).max(0.);
            result.point_a += normal * self.radius;
            result.point_b -= normal * other.radius;
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unity_proxy_sweeps_match_surface_points_normals_and_iterations() -> Result<()> {
        use crate::physics::chain_segment::ChainSegment2D;
        // Unity 6000.5.11f1, radius 0.2, two units vertically toward the X axis.
        // Columns: target, start XY, hit, fraction, normal XY, point XY, iterations.
        let edge = ChainSegment2D::new(-2. * Vec2::X, -Vec2::X, Vec2::X, 2. * Vec2::X)?;
        let disk = PhysicsGeometry2D::circle(Vec2::ZERO, 0.4)?;
        let capsule = PhysicsGeometry2D::capsule(-Vec2::X, Vec2::X, 0.4)?;
        let rect = PhysicsGeometry2D::rectangle(Vec2::new(1., 0.4))?;
        let segment = edge.proxy();
        let data = include_str!("sweep_unity.txt");
        assert_eq!(data.lines().count(), 50);
        for line in data.lines() {
            let row: Vec<_> = line.split_ascii_whitespace().collect();
            let n = |i: usize| row[i].parse::<f32>().unwrap();
            let moving = PhysicsGeometry2D::circle(Vec2::new(n(1), n(2)), 0.2)?;
            let travel = -2. * n(2).signum() * Vec2::Y;
            let hit = match row[0] {
                "L" => edge.cast_proxy_input(&moving, travel, 1., false),
                kind => {
                    let g = match kind {
                        "D" => &disk,
                        "K" => &capsule,
                        "P" => &rect,
                        "S" => &segment,
                        _ => panic!(),
                    };
                    g.cast_proxy_input(&moving, travel, 1., false)
                }
            };
            assert_eq!(hit.is_some(), row[3] == "True", "{line}");
            if let Some(h) = hit {
                assert!(
                    (h.fraction - n(4)).abs() < 1e-5
                        && h.normal.abs_diff_eq(Vec2::new(n(5), n(6)), 1e-5)
                        && h.point.abs_diff_eq(Vec2::new(n(7), n(8)), 1e-5)
                        && h.iterations == n(9) as u32,
                    "{line}: {h:?}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn native_empty_proxies_and_submicron_separations() -> Result<()> {
        let point = ShapeDistanceProxy2D {
            vertices: &[Vec2::ZERO],
            radius: 1.,
        };
        let empty = ShapeDistanceProxy2D::default();
        let identity = PhysicsPose2D::default();
        for (a, b) in [(empty, point), (point, empty), (empty, empty)] {
            assert_eq!(
                a.distance_at(identity, b, identity, true)?,
                Default::default()
            );
        }
        for (delta, iterations) in [(1e-7, 0), (2e-7, 1), (0.00049, 1), (0.001, 1)] {
            let result =
                point.distance_at(identity, point, PhysicsPose2D::at(Vec2::X * delta), true)?;
            assert_eq!(result.iterations, iterations);
            assert_eq!(result.distance, 0.);
            let normal = if iterations == 0 { Vec2::ZERO } else { Vec2::X };
            assert_eq!(result.normal, normal);
            assert_eq!(result.point_a, normal);
            assert_eq!(result.point_b, Vec2::X * delta - normal);
        }
        Ok(())
    }
}
