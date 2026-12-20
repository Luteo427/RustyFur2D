use super::*;
use allocator_api2::{alloc::Allocator, vec::Vec as AllocVec};
use crate::physics::geometry::PhysicsChainGeometry2D;
use std::{collections::BTreeSet, ops::Range};

/// Ranges reference a shared vertex buffer. Every range describes a closed loop.
pub struct ComposerContours2D {
    pub vertices: Vec<Vec2>,
    pub loops: Vec<Range<usize>>,
}
impl ComposerContours2D {
    pub fn chains(&self) -> impl Iterator<Item = Result<PhysicsChainGeometry2D>> + '_ {
        self.loops.iter().map(|r| {
            let vertices = self
                .vertices
                .get(r.clone())
                .ok_or_else(|| anyhow::anyhow!("Invalid contour range"))?;
            PhysicsChainGeometry2D::from_loop(vertices.to_vec())
        })
    }
}

impl PhysicsComposer2D {
    /// Extract oriented exterior and hole boundaries. Subdividing edges at
    /// adjacent vertices cancels internal seams even at T-junctions.
    pub fn chain_contours(
        &self,
        segments: usize,
        vertex_scale: Vec2,
    ) -> Result<ComposerContours2D> {
        let mut output = ComposerContours2D { vertices: Vec::new(), loops: Vec::new() };
        self.visit_contours(segments, vertex_scale, |ring| {
            let start = output.vertices.len();
            output.vertices.extend_from_slice(ring);
            output.loops.push(start..output.vertices.len());
        })?;
        Ok(output)
    }

    /// Returns loop ranges and their shared vertex buffer, both owned by the caller.
    pub fn chain_contours_in<A: Allocator + Clone>(
        &self, segments: usize, vertex_scale: Vec2, allocator: A,
    ) -> Result<(AllocVec<Range<usize>, A>, AllocVec<Vec2, A>)> {
        let mut loops = AllocVec::new_in(allocator.clone());
        let mut vertices = AllocVec::new_in(allocator);
        self.visit_contours(segments, vertex_scale, |ring| {
            let start = vertices.len();
            vertices.extend_from_slice(ring);
            loops.push(start..vertices.len());
        })?;
        Ok((loops, vertices))
    }

    fn visit_contours(
        &self, segments: usize, vertex_scale: Vec2, visit: impl FnMut(&[Vec2]),
    ) -> Result<()> {
        let pieces = self.composed_outlines(segments, vertex_scale)?;
        self.last_islands.lock().unwrap().clear();
        if vertex_scale.length_squared() < 0.0001 { return Ok(()); }
        Self::boundary_loops(&pieces,true,visit)
    }

    pub(super) fn boundary_loops(pieces:&[Polygon],simplify:bool,mut visit:impl FnMut(&[Vec2]))->Result<()>{
        const EPS: f64 = 1e-5;
        let mut points = Vec::<glam::DVec2>::new();
        let mut outlines = Vec::new();
        for piece in pieces {
            let mut ids = Vec::new();
            for point in piece {
                let v = point.as_dvec2();
                let id = points
                    .iter()
                    .position(|p| p.distance_squared(v) <= EPS * EPS)
                    .unwrap_or_else(|| {
                        points.push(v);
                        points.len() - 1
                    });
                ids.push(id);
            }
            outlines.push(ids);
        }
        let mut edges = BTreeSet::new();
        for ring in outlines {
            for (&a, &b) in ring.iter().zip(ring.iter().cycle().skip(1)) {
                if a == b {
                    continue;
                }
                let delta = points[b] - points[a];
                let length = delta.length();
                let unit = delta / length;
                let mut split = vec![(0., a), (length, b)];
                for (id, &p) in points.iter().enumerate() {
                    let rel = p - points[a];
                    let along = rel.dot(unit);
                    if id != a
                        && id != b
                        && along > 0.
                        && along < length
                        && rel.perp_dot(unit).abs() <= EPS
                    {
                        split.push((along, id));
                    }
                }
                split.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
                for pair in split.windows(2) {
                    let (u, v) = (pair[0].1, pair[1].1);
                    if !edges.remove(&(v, u)) {
                        edges.insert((u, v));
                    }
                }
            }
        }
        let mut ring = Vec::new();
        while let Some((start, mut to)) = edges.pop_first() {
            ring.clear();
            let mut from = start;
            loop {
                ring.push(points[from].as_vec2());
                if to == start {
                    break;
                }
                let incoming = points[to] - points[from];
                let turn = |end: usize| {
                    let outgoing = points[end] - points[to];
                    incoming.perp_dot(outgoing).atan2(incoming.dot(outgoing))
                };
                let next = edges
                    .range((to, 0)..=(to, usize::MAX))
                    .max_by(|a, b| turn(a.1).total_cmp(&turn(b.1)))
                    .copied()
                    .ok_or_else(|| anyhow::anyhow!("Open contour after composing polygons"))?;
                edges.remove(&next);
                (from, to) = next;
            }
            if simplify {simplify_ring(&mut ring);}else{
                // Only discard exact straight runs for raw hulls. The grid
                // tolerance of chain geometry would erase small features.
                let mut i=0;
                while ring.len()>3 && i<ring.len() {
                    let a=ring[(i+ring.len()-1)%ring.len()].as_dvec2();
                    let b=ring[i].as_dvec2();
                    let c=ring[(i+1)%ring.len()].as_dvec2();
                    if (b-a).perp_dot(c-b)==0. && (b-a).dot(c-b)>0.{
                        ring.remove(i);
                        i=i.saturating_sub(1);
                    }else{i+=1;}
                }
            }
            if ring.len() >= 3 {
                visit(&ring);
            }
        }
        Ok(())
    }
}

// The clipping grid truncates each scaled f32 coordinate toward zero in
// double precision. Keep integer grid units until choosing retained vertices.
fn simplify_ring(ring: &mut Vec<Vec2>) {
    const GRID: f64 = 10_000_000.;
    const TOLERANCE: f64 = 10_250.;
    let points: Vec<_> = ring.iter().map(|p| (p.as_dvec2()*GRID).trunc()).collect();
    let n=points.len();
    let mut previous:Vec<_>=(0..n).map(|i|(i+n-1)%n).collect();
    let mut next:Vec<_>=(0..n).map(|i|(i+1)%n).collect();
    let mut remaining=n;
    let mut pending:Vec<_>=(0..n).rev().collect();
    while let Some(i)=pending.pop(){
        if remaining<3 {break;}
        let (a,b)=(previous[i],next[i]);
        if a==i {continue;}
        let chord=points[b]-points[a];
        let offset=points[i]-points[a];
        let t=if chord==glam::DVec2::ZERO {0.}else{(offset.dot(chord)/chord.length_squared()).clamp(0.,1.)};
        if offset.distance_squared(chord*t)<=TOLERANCE*TOLERANCE {
            next[a]=b;
            previous[b]=a;
            previous[i]=i;
            remaining-=1;
            pending.extend([a,b]);
        }
    }
    ring.clear();
    if remaining<3{return;}
    for (i,p) in points.iter().enumerate(){
        if previous[i]!=i {ring.push((*p/GRID).as_vec2());}
    }
    // Start rectangular exterior and hole loops at opposite corners.
    if ring.len()==4 && (0..4).all(|i|{
        let d=ring[(i+1)%4]-ring[i]; d.x==0. || d.y==0.
    }){
        let exterior=(ring[1]-ring[0]).perp_dot(ring[2]-ring[1])>0.;
        let first=(0..4).max_by(|&a,&b|{
            let order=ring[a].y.total_cmp(&ring[b].y).then(ring[a].x.total_cmp(&ring[b].x));
            if exterior {order}else{order.reverse()}
        }).unwrap();
        ring.rotate_left(first);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_chain_grid_and_diagonal_weld_thresholds() -> Result<()> {
        for line in include_str!("chain_thresholds.tsv").lines().skip(1) {
            let v: Vec<f32> = line.split_whitespace().map(str::parse).collect::<Result<_, _>>()?;
            let [x, width, lo, hi] = v[..] else { panic!("{line}") };
            let mut c = PhysicsComposer2D::default();
            let a = x - width * 0.5;
            let b = x + width * 0.5;
            c.add_layer(ComposeOperation::Union, PhysicsGeometry2D::polygon(vec![
                Vec2::new(a,1.), Vec2::new(b,1.), Vec2::new(b,3.), Vec2::new(a,3.),
            ])?);
            for (w, count) in [(lo,0),(hi,1)] {
                let mesh = c.chain_contours(16,Vec2::new(w/width,1.))?;
                assert_eq!(mesh.loops.len(),count,"{line} {w}");
            }
        }
        let mut c = PhysicsComposer2D::default();
        c.add_layer(ComposeOperation::Union,PhysicsGeometry2D::rectangle(Vec2::splat(2.))?);
        c.add_layer(ComposeOperation::Subtract,PhysicsGeometry2D::rectangle(Vec2::ONE)?);
        assert!(c.chain_contours(16,Vec2::splat(0.007071067))?.loops.is_empty());
        assert_eq!(c.chain_contours(16,Vec2::splat(0.007071068))?.loops.len(),2);
        let mesh=c.chain_contours(16, Vec2::splat(0.01))?;
        assert_eq!(mesh.vertices[0],Vec2::splat(0.0199999));
        assert_eq!(mesh.vertices[4],Vec2::splat(-0.0099999));
        Ok(())
    }
    #[test]
    fn subtracted_hole_keeps_its_own_loop_without_partition_seams() -> Result<()> {
        let mut composer = PhysicsComposer2D::default();
        composer.add_layer(
            ComposeOperation::Union,
            PhysicsGeometry2D::rectangle(Vec2::splat(2.))?,
        );
        composer.add_layer(
            ComposeOperation::Subtract,
            PhysicsGeometry2D::rectangle(Vec2::ONE)?,
        );
        let mesh = composer.chain_contours(12, Vec2::new(4., 2.))?;
        let mut areas: Vec<_> = mesh
            .loops
            .iter()
            .map(|r| {
                let ring = &mesh.vertices[r.clone()];
                ring.iter()
                    .zip(ring.iter().cycle().skip(1))
                    .map(|(a, b)| a.perp_dot(*b))
                    .sum::<f32>()
                    * 0.5
            })
            .collect();
        areas.sort_by(f32::total_cmp);
        assert_eq!(areas.len(), 2);
        assert!((areas[0] + 32.).abs() < 1e-5 && (areas[1] - 128.).abs() < 1e-5);
        assert_eq!(mesh.chains().collect::<Result<Vec<_>>>()?.len(), 2);
        Ok(())
    }
}
