use super::geometry::PhysicsGeometry2D;
use anyhow::{ensure, Result};
use glam::Vec2;

type Polygon = Vec<Vec2>;
pub mod destruction;

/// Cuts a convex polygon by dot(normal, point-origin)>=0. Empty and tangent cuts yield no area.
fn clip(points: &[Vec2], origin: Vec2, normal: Vec2) -> Polygon {
    let mut out = Vec::new();
    let Some(&last) = points.last() else {
        return out;
    };
    let mut a = last;
    let mut da = (a - origin).dot(normal);
    for &b in points {
        let db = (b - origin).dot(normal);
        if (da > 0. && db < 0.) || (da < 0. && db > 0.) {
            let t = f64::from(da) / (f64::from(da) - f64::from(db));
            let mut point=a.as_dvec2().lerp(b.as_dvec2(), t).as_vec2();
            // The plane fixes this coordinate exactly. Tiny residuals at zero
            // otherwise split shared edges into two disconnected islands.
            if normal.y==0.{point.x=origin.x;}
            if normal.x==0.{point.y=origin.y;}
            out.push(point);
        }
        if db >= 0. {
            out.push(b);
        }
        a = b;
        da = db;
    }
    out.dedup_by(|a, b| a.distance_squared(*b) < 1e-10);
    if out.len() > 1 && out[0].distance_squared(*out.last().unwrap()) < 1e-10 {
        out.pop();
    }
    if out.len() < 3 || area(&out) <= 1e-8 {
        out.clear();
    }
    out
}
fn area(p: &[Vec2]) -> f64 {
    if p.len() < 3 {
        return 0.;
    }
    p[1..]
        .windows(2)
        .map(|w| {
            let a = (w[0] - p[0]).as_dvec2();
            let b = (w[1] - p[0]).as_dvec2();
            a.perp_dot(b)
        })
        .sum::<f64>()
        .abs()
        * 0.5
}
pub(super) fn subtract(subject: Polygon, cutter: &[Vec2]) -> Vec<Polygon> {
    // A separating edge also covers touching polygons. Clipping a distant
    // polygon by the first few half-planes creates artificial internal seams.
    let separated = |p:&[Vec2], q:&[Vec2]| p.iter().zip(p.iter().cycle().skip(1)).any(|(&a,&b)| {
        let n=(b-a).perp();
        n!=Vec2::ZERO && q.iter().all(|&v|(v-a).dot(n)<=0.)
    });
    if separated(cutter,&subject) || separated(&subject,cutter) {
        return vec![subject];
    }
    let mut inside = subject;
    let mut result = Vec::new();
    for (&a, &b) in cutter.iter().zip(cutter.iter().cycle().skip(1)) {
        let n = (b - a).perp();
        let outside = clip(&inside, a, -n);
        if !outside.is_empty() {
            result.push(outside);
        }
        inside = clip(&inside, a, n);
        if inside.is_empty() {
            break;
        }
    }
    result
}
pub(super) fn intersect(mut subject: Polygon, cutter: &[Vec2]) -> Polygon {
    for (&a, &b) in cutter.iter().zip(cutter.iter().cycle().skip(1)) {
        subject = clip(&subject, a, (b - a).perp());
        if subject.is_empty() {
            break;
        }
    }
    subject
}
fn materialize(polygons: impl IntoIterator<Item = Polygon>) -> Result<Vec<PhysicsGeometry2D>> {
    let mut result = Vec::new();
    for p in polygons {
        if p.is_empty() {
            continue;
        }
        if p.len() <= crate::components::COLLIDER_POINT_LIMIT {
            result.push(PhysicsGeometry2D::polygon(p)?);
        } else {
            for edge in p[1..].windows(2) {
                result.push(PhysicsGeometry2D::polygon(vec![p[0], edge[0], edge[1]])?);
            }
        }
    }
    Ok(result)
}

pub struct Slice2D {
    pub positive: Vec<PhysicsGeometry2D>,
    pub negative: Vec<PhysicsGeometry2D>,
}
pub fn slice(
    geometry: &PhysicsGeometry2D,
    origin: Vec2,
    normal: Vec2,
    segments: usize,
) -> Result<Slice2D> {
    ensure!(origin.is_finite(), "Invalid plane origin");
    let n = normal
        .try_normalize()
        .ok_or_else(|| anyhow::anyhow!("Invalid cut normal"))?;
    let p = geometry.outline(segments)?;
    Ok(Slice2D {
        positive: materialize([clip(&p, origin, n)])?,
        negative: materialize([clip(&p, origin, -n)])?,
    })
}
pub struct Fragments2D {
    pub broken: Vec<PhysicsGeometry2D>,
    pub unbroken: Vec<PhysicsGeometry2D>,
}
/// Clips the target to each seed's Voronoi cell; duplicate seed positions share a region.
pub fn fragment(
    geometry: &PhysicsGeometry2D,
    seeds: &[Vec2],
    segments: usize,
) -> Result<Fragments2D> {
    ensure!(
        seeds.iter().all(|p| p.is_finite()),
        "Invalid fragment seeds"
    );
    let outline = geometry.outline(segments)?;
    if seeds.is_empty() {
        return Ok(Fragments2D {
            broken: vec![],
            unbroken: vec![geometry.clone()],
        });
    }
    let mut polygons = Vec::new();
    for (i, &seed) in seeds.iter().enumerate() {
        if seeds[..i].contains(&seed) {
            continue;
        }
        let mut cell = outline.clone();
        for &other in seeds {
            if other == seed {
                continue;
            }
            cell = clip(&cell, seed * 0.5 + other * 0.5, seed - other);
            if cell.is_empty() {
                break;
            }
        }
        polygons.push(cell);
    }
    let parts = materialize(polygons)?;
    if seeds.iter().any(|&s| geometry.contains_point(s)) {
        Ok(Fragments2D {
            broken: parts,
            unbroken: vec![],
        })
    } else {
        Ok(Fragments2D {
            broken: vec![],
            unbroken: parts,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComposeOperation {
    Union,
    Subtract,
    Intersect,
    Xor,
}
mod islands;
mod boundary;
pub struct PhysicsComposer2D {
    last_islands: std::sync::Mutex<Vec<std::ops::Range<usize>>>,
    layers: Vec<(ComposeOperation, Vec<PhysicsGeometry2D>)>,
    max_polygon_vertices: usize,
    pub use_delaunay: bool,
}
impl Default for PhysicsComposer2D {
    fn default() -> Self {
        Self { last_islands: Default::default(), layers: Vec::new(), max_polygon_vertices: 8, use_delaunay: true }
    }
}
impl PhysicsComposer2D {
    pub fn max_polygon_vertices(&self) -> usize {
        self.max_polygon_vertices
    }
    pub fn set_max_polygon_vertices(&mut self, limit: usize) -> Result<()> {
        ensure!((3..=8).contains(&limit), "Expected three to eight polygon vertices");
        self.max_polygon_vertices = limit;
        Ok(())
    }
    pub fn add_layer(&mut self, operation: ComposeOperation, geometry: PhysicsGeometry2D) -> usize {
        self.add_layer_group(operation, vec![geometry])
    }
    /// One closed simple boundary. Windings are equivalent. Do not retain
    /// any of the layer if a vertex or diagonal fails validation.
    pub fn add_contour_layer(&mut self, operation: ComposeOperation, points: &[Vec2]) -> Result<usize> {
        use crate::polygon::{collider_parts, ConvexParts, merge_fixtures, split_convex};
        let mut path=points.to_vec();
        if path.len()>1 && path.first()==path.last() { path.pop(); }
        let winding:f64=path.iter().zip(path.iter().cycle().skip(1))
            .map(|(a,b)|a.as_dvec2().perp_dot(b.as_dvec2())).sum();
        if winding<0. {path.reverse();}
        let parts=match collider_parts(&path) {
            Some(ConvexParts::Contour(p))=>split_convex(p),
            Some(ConvexParts::Triangles(ts))=>merge_fixtures(ts),
            None=>anyhow::bail!("Invalid composer contour"),
        };
        let geometries=parts.into_iter().map(PhysicsGeometry2D::polygon).collect::<Result<Vec<_>>>()?;
        Ok(self.add_layer_group(operation, geometries))
    }
    /// Treats the union of the supplied shapes as one operand for this layer.
    pub fn add_layer_group(
        &mut self,
        operation: ComposeOperation,
        geometry: Vec<PhysicsGeometry2D>,
    ) -> usize {
        let i = self.layers.len();
        self.layers.push((operation, geometry));
        i
    }
    pub fn remove_layer(&mut self, i: usize) -> bool {
        if i >= self.layers.len() {
            return false;
        }
        self.layers.remove(i);
        true
    }
    pub fn clear_layers(&mut self) {
        self.layers.clear();
    }
    /// Returns disjoint convex pieces. Rounded boundaries are tessellated at the requested resolution.
    pub fn polygons(&self, segments: usize) -> Result<Vec<PhysicsGeometry2D>> {
        materialize(self.composed_outlines(segments, Vec2::ONE)?)
    }

    fn composed_outlines(&self, segments: usize, scale: Vec2) -> Result<Vec<Polygon>> {
        ensure!(scale.is_finite(), "Invalid vertex scale");
        if scale.x == 0. || scale.y == 0. {
            return Ok(Vec::new());
        }
        let mut result: Vec<Polygon> = Vec::new();
        fn difference(mut pieces: Vec<Polygon>, cutters: &[Polygon]) -> Vec<Polygon> {
            for cutter in cutters {
                pieces = pieces
                    .into_iter()
                    .flat_map(|p| subtract(p, cutter))
                    .collect();
            }
            pieces
        }
        for (operation, geometries) in &self.layers {
            let mut layer = Vec::new();
            for geometry in geometries {
                let mut polygon = geometry.outline(segments)?;
                ensure!(polygon.len() >= 3, "Boolean layers require filled shapes");
                for point in &mut polygon {
                    *point *= scale;
                    ensure!(point.is_finite(), "Scaled vertex outside finite range");
                }
                if scale.x.is_sign_negative() != scale.y.is_sign_negative() {
                    polygon.reverse();
                }
                let extra = difference(vec![polygon], &layer);
                layer.extend(extra);
            }
            result = match operation {
                ComposeOperation::Union => {
                    let extra = difference(layer, &result);
                    result.extend(extra);
                    result
                }
                ComposeOperation::Subtract => difference(result, &layer),
                ComposeOperation::Intersect => result
                    .iter()
                    .flat_map(|p| layer.iter().map(move |c| intersect(p.clone(), c)))
                    .filter(|p| !p.is_empty())
                    .collect(),
                ComposeOperation::Xor => {
                    let extra = difference(layer.clone(), &result);
                    let mut keep = difference(result, &layer);
                    keep.extend(extra);
                    keep
                }
            };
        }
        Ok(result)
    }
    /// Groups connected convex pieces. Pieces meeting at a vertex belong to the same island.
    pub fn islands(&self, segments: usize) -> Result<Vec<Vec<PhysicsGeometry2D>>> {
        let mut pieces = self.polygons(segments)?;
        let mut result = Vec::new();
        while let Some(seed) = pieces.pop() {
            let mut region = vec![seed];
            let mut index = 0;
            while index < region.len() {
                let mut other = 0;
                while other < pieces.len() {
                    if region[index].intersects(&pieces[other]) {
                        region.push(pieces.swap_remove(other));
                    } else {
                        other += 1;
                    }
                }
                index += 1;
            }
            result.push(region);
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::physics::geometry::PhysicsPose2D;
    fn total(p: &[PhysicsGeometry2D]) -> f64 {
        p.iter().map(|g| area(g.vertices())).sum()
    }
    #[test]
    fn cutting_and_composition_preserve_area() -> Result<()> {
        let base = PhysicsGeometry2D::rectangle(Vec2::ONE)?;
        let slice = slice(&base, Vec2::ZERO, Vec2::Y, 16)?;
        assert_eq!((total(&slice.positive), total(&slice.negative)), (2., 2.));
        let split = fragment(&base, &[-0.5 * Vec2::X, 0.5 * Vec2::X, 0.5 * Vec2::X], 16)?;
        assert_eq!(split.broken.len(), 2);
        assert_eq!(total(&split.broken), 4.);
        let mut grouped = PhysicsComposer2D::default();
        grouped.add_layer_group(
            ComposeOperation::Union,
            vec![
                base.clone(),
                base.transformed(PhysicsPose2D {
                    position: 6. * Vec2::X,
                    radians: 0.,
                }),
            ],
        );
        assert_eq!(grouped.islands(16)?.len(), 2);
        for (op, expected) in [
            (ComposeOperation::Union, 6.),
            (ComposeOperation::Intersect, 2.),
            (ComposeOperation::Subtract, 2.),
            (ComposeOperation::Xor, 4.),
        ] {
            let mut c = PhysicsComposer2D::default();
            c.add_layer(ComposeOperation::Union, base.clone());
            c.add_layer(
                op,
                base.transformed(PhysicsPose2D {
                    position: Vec2::X,
                    radians: 0.,
                }),
            );
            assert_eq!(total(&c.polygons(16)?), expected);
        }
        Ok(())
    }
}

mod registry;
pub use registry::{ComposerHandle2D, PhysicsComposers2D};

mod contours;
pub use contours::ComposerContours2D;
mod output;
