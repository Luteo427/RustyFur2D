use super::*;
use crate::physics::{geometry::PolygonGeometry2D, ConvexHull2D};
use allocator_api2::{alloc::Allocator, vec::Vec as AllocVec};

impl PhysicsComposer2D {
    /// Allocates inline hull records in the caller's allocation domain.
    pub fn convex_hulls_in<A: Allocator>(
        &self,
        segments: usize,
        vertex_scale: Vec2,
        allocator: A,
    ) -> Result<AllocVec<ConvexHull2D, A>> {
        let mut output = AllocVec::new_in(allocator);
        self.visit_output_polygons(segments, vertex_scale, |points| {
            output.push(ConvexHull2D::from_ordered(points)?);
            Ok(())
        })?;
        self.group_output(&mut output, ConvexHull2D::as_slice);
        Ok(output)
    }

    /// The radius is a margin in output units and leaves the scaled vertices in place.
    pub fn polygon_geometry_in<A: Allocator>(
        &self,
        segments: usize,
        vertex_scale: Vec2,
        radius: f32,
        allocator: A,
    ) -> Result<AllocVec<PolygonGeometry2D, A>> {
        let mut output = AllocVec::new_in(allocator);
        self.visit_output_polygons(segments, vertex_scale, |points| {
            let polygon = PolygonGeometry2D::create(points, radius);
            if polygon.is_valid() {
                output.push(polygon);
            }
            Ok(())
        })?;
        self.group_output(&mut output, PolygonGeometry2D::vertices);
        Ok(output)
    }

    fn visit_output_polygons(
        &self,
        segments: usize,
        scale: Vec2,
        mut visit: impl FnMut(&[Vec2]) -> Result<()>,
    ) -> Result<()> {
        let pieces = self.composed_outlines(segments, scale)?;
        let pieces = if self.layers.len()>1{
            super::boundary::triangulate(&pieces,self.use_delaunay).unwrap_or(pieces)
        }else{pieces};
        let mut hulls = Vec::new();
        for piece in pieces {
            let hull = super::super::paths::convex_hull(piece);
            if hull.len() > self.max_polygon_vertices {
                let mut triangles: Vec<_> = hull[1..]
                    .windows(2)
                    .map(|pair| [hull[0], pair[0], pair[1]])
                    .collect();
                if self.use_delaunay {
                    crate::polygon::refine_delaunay(&mut triangles);
                }
                hulls.extend(triangles.into_iter().map(Vec::from));
            } else if hull.len() >= 3 {
                hulls.push(hull);
            }
        }
        let mut first = 0;
        while first < hulls.len() {
            let mut other = first + 1;
            while other < hulls.len() {
                if let Some(joined) =
                    join_convex(&hulls[first], &hulls[other], self.max_polygon_vertices)
                {
                    hulls[first] = joined;
                    hulls.swap_remove(other);
                    other = first + 1;
                } else {
                    other += 1;
                }
            }
            first += 1;
        }
        for hull in &hulls {
            let ring = junctions(hull, &hulls, self.max_polygon_vertices);
            visit(&ring)?;
        }
        Ok(())
    }
}

/// Raw hulls retain a neighboring fixture's endpoint on a shared edge.
/// PolygonGeometry2D subsequently applies its own collinearity tolerance.
fn junctions(hull:&[Vec2], parts:&[Polygon], limit:usize)->Polygon{
    if parts.len()==1 || hull.len()>=limit{return hull.to_vec();}
    let mut result=Vec::with_capacity(limit);
    for (&a,&b) in hull.iter().zip(hull.iter().cycle().skip(1)) {
        result.push(a);
        let d=b.as_dvec2()-a.as_dvec2();
        let start=result.len();
        for &p in parts.iter().flatten(){
            let v=p.as_dvec2()-a.as_dvec2();
            if d.perp_dot(v)==0. && d.dot(v)>0. && d.dot(v)<d.length_squared() && !result[start..].contains(&p) {
                result.push(p);
                if result.len()>limit{return hull.to_vec();}
            }
        }
        result[start..].sort_by(|p,q|p.distance_squared(a).total_cmp(&q.distance_squared(a)));
    }
    if result.len()<=limit{result}else{hull.to_vec()}
}

pub(super) fn shares_edge(a:&[Vec2],b:&[Vec2])->bool {
    let edges =
        |ring: &[Vec2], i: usize| (ring[i].as_dvec2(), ring[(i + 1) % ring.len()].as_dvec2());
    let adjacent = (0..a.len()).any(|i| {
        let (p, q) = edges(a, i);
        let d = q - p;
        (0..b.len()).any(|j| {
            let (r, s) = edges(b, j);
            if d.dot(s - r) >= 0. || d.perp_dot(r - p) != 0. || d.perp_dot(s - p) != 0. {
                return false;
            }
            d.dot(r - p).min(d.length_squared()) > d.dot(s - p).max(0.)
        })
    });
    adjacent
}

/// Disjoint convex pieces with a common side can be coalesced when their
/// convex hull introduces no extra area. A shared point alone is insufficient.
fn join_convex(a: &[Vec2], b: &[Vec2], limit: usize) -> Option<Polygon> {
    let adjacent = shares_edge(a,b);
    if !adjacent {
        return None;
    }
    let hull = super::super::paths::convex_hull(a.iter().chain(b).copied().collect());
    let sum = area(a) + area(b);
    (hull.len() <= limit && (area(&hull) - sum).abs() <= sum * 1e-12).then_some(hull)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::MemoryLabel;

    #[test]
    fn raw_and_cooked_contour_parts_match_native_vertices() -> Result<()> {
        let parse = |s:&str| s.split_whitespace().map(|word|{
            let (x,y)=word.split_once(',').unwrap();
            Vec2::new(x.parse().unwrap(),y.parse().unwrap())
        }).collect::<Vec<_>>();
        let mut matched=[0;2];
        for line in include_str!("unity_contour_layers.txt").lines(){
            let mut fields=line.split(" / ");
            let mut head=fields.next().unwrap().split_whitespace();
            let raw=head.next()==Some("HUL");
            let index=head.next().unwrap().parse::<usize>()?;
            let src=include_str!("../testdata/unity_concave_shapes.txt").lines().nth(index).unwrap();
            let mut path=parse(src.split(" / ").next().unwrap());
            if head.next()==Some("True"){path.reverse();}
            let mut composer=PhysicsComposer2D::default();
            composer.use_delaunay=head.next()==Some("True");
            composer.add_contour_layer(ComposeOperation::Union,&path)?;
            let alloc=allocator_api2::alloc::Global;
            let mut pieces:Vec<Vec<Vec2>>=if raw{
                composer.convex_hulls_in(16,Vec2::ONE,alloc)?.iter().map(|p|p.as_slice().to_vec()).collect()
            }else{
                composer.polygon_geometry_in(16,Vec2::ONE,0.,alloc)?.iter().map(|p|p.vertices().to_vec()).collect()
            };
            let mut ok=pieces.len()==fields.clone().count();
            for expected in fields.map(parse){
                if let Some(i)=pieces.iter().position(|p|p.len()==expected.len() &&
                    (0..p.len()).any(|start|p.iter().cycle().skip(start).take(p.len()).eq(expected.iter()))){
                    pieces.swap_remove(i);
                }else{ok=false;}
            }
            if ok{matched[raw as usize]+=1;}else{println!("composer differs {line}: {pieces:?}");}
        }
        assert_eq!(matched,[28,28]);
        Ok(())
    }

    #[test]
    fn boolean_outputs_match_native_rectangle_counts_and_area() -> Result<()> {
        use ComposeOperation::*;
        let rect = |x, y, w, h| {
            PhysicsGeometry2D::polygon(vec![
                Vec2::new(x, y),
                Vec2::new(x + w, y),
                Vec2::new(x + w, y + h),
                Vec2::new(x, y + h),
            ])
        };
        // For each second operand: hull count, loop count, and area in Unity
        // for union, intersection, subtraction, and symmetric difference.
        for (second, expected) in [
            (
                rect(2., 0., 4., 4.)?,
                [(1, 1, 24.), (1, 1, 8.), (1, 1, 8.), (2, 2, 16.)],
            ),
            (
                rect(1., 1., 2., 2.)?,
                [(1, 1, 16.), (1, 1, 4.), (4, 2, 12.), (4, 2, 12.)],
            ),
            (
                rect(5., 0., 4., 4.)?,
                [(2, 2, 32.), (0, 0, 0.), (1, 1, 16.), (2, 2, 32.)],
            ),
            (
                rect(4., 0., 4., 4.)?,
                [(1, 1, 32.), (0, 0, 0.), (1, 1, 16.), (1, 1, 32.)],
            ),
            (
                rect(4., 4., 4., 4.)?,
                [(2, 2, 32.), (0, 0, 0.), (1, 1, 16.), (2, 2, 32.)],
            ),
        ] {
            for (op, (count, loops, total)) in
                [Union, Intersect, Subtract, Xor].into_iter().zip(expected)
            {
                let mut c = PhysicsComposer2D::default();
                c.add_layer(Union, rect(0., 0., 4., 4.)?);
                c.add_layer(op, second.clone());
                let a = allocator_api2::alloc::Global;
                let polygons = c.polygon_geometry_in(16, Vec2::ONE, 0., a)?;
                let hulls = c.convex_hulls_in(16, Vec2::ONE, a)?;
                let (ranges, verts) = c.chain_contours_in(16, Vec2::ONE, a)?;
                assert_eq!(
                    (polygons.len(), hulls.len(), ranges.len(), verts.len()),
                    (count, count, loops, loops * 4),
                    "{op:?} {:?}",
                    second.vertices()
                );
                let measured: f64 = polygons.iter().map(|p| area(p.vertices())).sum();
                assert!(
                    (measured - total).abs() < 1e-5,
                    "{op:?} area {measured} vs {total}"
                );
            }
        }
        Ok(())
    }

    #[test]
    fn scaled_composer_outputs_respect_native_shape_limits_and_allocator() -> Result<()> {
        let mut composer = PhysicsComposer2D::default();
        composer.add_layer(
            ComposeOperation::Union,
            PhysicsGeometry2D::polygon(vec![
                Vec2::new(1., 1.),
                Vec2::new(5., 1.),
                Vec2::new(5., 3.),
                Vec2::new(1., 3.),
            ])?,
        );
        let label = MemoryLabel::new("composer outputs");
        for (scale, counts) in [
            (Vec2::ONE, (1, 1, 1)),
            (Vec2::new(-2., 3.), (1, 1, 1)),
            (Vec2::new(0., 1.), (0, 0, 0)),
            (Vec2::new(0.0001, 1.), (0, 1, 0)),
            (Vec2::new(0.0005, 1.), (0, 1, 1)),
            (Vec2::new(0.0051, 1.), (1, 1, 1)),
        ] {
            let polys = composer.polygon_geometry_in(16, scale, 0.3, &label)?;
            let hulls = composer.convex_hulls_in(16, scale, &label)?;
            let (loops, vertices) = composer.chain_contours_in(16, scale, &label)?;
            assert_eq!((polys.len(), hulls.len(), loops.len()), counts);
            fn bytes<T, A: Allocator>(v: &AllocVec<T, A>) -> usize {
                v.capacity() * std::mem::size_of::<T>()
            }
            let reserved = bytes(&polys) + bytes(&hulls) + bytes(&loops) + bytes(&vertices);
            assert_eq!(reserved, label.reserved_bytes());
            if let Some(p) = polys.first() {
                assert_eq!(p.radius, 0.3);
                assert!(p.vertices().contains(&(Vec2::new(5., 3.) * scale)));
            }
            if let Some(range) = loops.first() {
                assert_eq!(vertices[range.clone()].len(), 4);
                assert!(vertices[range.clone()].contains(&(Vec2::new(1., 1.) * scale)));
            }
        }
        assert!(composer
            .polygon_geometry_in(16, Vec2::ONE, -0.2, &label)?
            .is_empty());
        assert_eq!(label.reserved_bytes(), 0);
        assert!(composer.use_delaunay);
        assert!(composer.set_max_polygon_vertices(2).is_err());
        assert_eq!(composer.max_polygon_vertices(), 8);
        composer.set_max_polygon_vertices(3)?;
        for refine in [false, true] {
            composer.use_delaunay = refine;
            let triangles = composer.convex_hulls_in(16, Vec2::ONE, &label)?;
            assert_eq!(triangles.len(), 2);
            assert!(triangles.iter().all(|h| h.as_slice().len() == 3));
        }
        Ok(())
    }
}
