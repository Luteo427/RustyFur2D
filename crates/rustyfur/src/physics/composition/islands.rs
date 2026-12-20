use super::{PhysicsComposer2D, Vec2, output::shares_edge};
use allocator_api2::{alloc::Allocator, vec::Vec as AllocVec};
use std::ops::Range;

impl PhysicsComposer2D {
    /// Ranges index the last returned polygon or hull array. Layer edits do not
    /// alter this snapshot. Composing chains replaces it with an empty list.
    pub fn geometry_islands_in<A: Allocator>(&self, allocator: A) -> AllocVec<Range<usize>, A> {
        let snapshot = self.geometry_islands();
        let mut ranges = AllocVec::with_capacity_in(snapshot.len(), allocator);
        ranges.extend(snapshot);
        ranges
    }
    pub fn geometry_islands(&self) -> Vec<Range<usize>> {
        self.last_islands.lock().unwrap().clone()
    }
    pub(super) fn group_output<T>(&self, items: &mut [T], vertices: fn(&T) -> &[Vec2]) {
        let mut parents: Vec<_> = (0..items.len()).collect();
        fn root(parents: &mut [usize], mut i: usize) -> usize {
            while parents[i] != i {
                parents[i] = parents[parents[i]];
                i = parents[i];
            }
            i
        }
        for i in 0..items.len() {
            for j in 0..i {
                if shares_edge(vertices(&items[i]), vertices(&items[j])) {
                    let a = root(&mut parents, i);
                    let b = root(&mut parents, j);
                    parents[a.max(b)] = a.min(b);
                }
            }
        }
        // Stable ordering within each island and by first appearance.
        let mut sizes = std::collections::BTreeMap::new();
        let mut order = Vec::with_capacity(items.len());
        for i in 0..items.len() {
            let id = root(&mut parents, i);
            *sizes.entry(id).or_insert(0usize) += 1;
            order.push((id, i));
        }
        order.sort_unstable();
        let mut dest = vec![0; items.len()];
        for (i, (_, original)) in order.into_iter().enumerate() {
            dest[original] = i;
        }
        for i in 0..items.len() {
            while dest[i] != i {
                let target = dest[i];
                items.swap(i, target);
                dest.swap(i, target);
            }
        }
        let mut start = 0;
        *self.last_islands.lock().unwrap() = sizes
            .into_values()
            .map(|n| {
                let range = start..start + n;
                start += n;
                range
            })
            .collect();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        memory::MemoryLabel,
        physics::{composition::ComposeOperation, geometry::PhysicsGeometry2D},
    };
    use anyhow::Result;
    fn square(x: f32, y: f32) -> Result<PhysicsGeometry2D> {
        let p = Vec2::new(x, y);
        PhysicsGeometry2D::polygon(vec![
            p - Vec2::ONE,
            p + Vec2::new(1., -1.),
            p + Vec2::ONE,
            p + Vec2::new(-1., 1.),
        ])
    }
    #[test]
    fn native_ranges_survive_layer_edits_but_not_chain_composition() -> Result<()> {
        use ComposeOperation::Union;
        let label = MemoryLabel::new("island ranges");
        for limit in [3, 8] {
            let size = if limit == 3 { 2 } else { 1 };
            let mut c = PhysicsComposer2D::default();
            c.set_max_polygon_vertices(limit)?;
            c.add_layer(Union, square(0., 0.)?);
            c.add_layer(Union, square(2., 2.)?);
            assert!(c.geometry_islands().is_empty());
            let p = c.polygon_geometry_in(16, Vec2::ONE, 0., &label)?;
            assert_eq!(p.len(), size * 2);
            let ranges = c.geometry_islands_in(&label);
            assert_eq!(&ranges[..], &[0..size, size..size * 2]);
            c.add_layer(Union, square(12., 0.)?);
            assert_eq!(&c.geometry_islands()[..], &ranges[..]);
            let h = c.convex_hulls_in(16, Vec2::ONE, &label)?;
            assert_eq!(h.len(), size * 3);
            assert_eq!(
                c.geometry_islands(),
                vec![0..size, size..size * 2, size * 2..size * 3]
            );
            c.clear_layers();
            assert_eq!(c.geometry_islands().len(), 3);
            c.add_layer(Union, square(0., 0.)?);
            c.chain_contours(16, Vec2::ONE)?;
            assert!(c.geometry_islands().is_empty());
            assert_eq!(ranges.len(), 2);
        }
        assert_eq!(label.reserved_bytes(), 0);
        Ok(())
    }
    #[test]
    fn partial_edges_connect_nonadjacent_output_records() -> Result<()> {
        let mut c = PhysicsComposer2D::default();
        for (x, y) in [(0., 0.), (8., 0.), (2., 1.)] {
            c.add_layer(ComposeOperation::Union, square(x, y)?);
        }
        let h = c.convex_hulls_in(16, Vec2::ONE, allocator_api2::alloc::Global)?;
        assert_eq!(c.geometry_islands(), vec![0..2, 2..3]);
        assert!(shares_edge(h[0].as_slice(), h[1].as_slice()));
        assert!(h[2].as_slice().iter().all(|p| p.x >= 7.));
        Ok(())
    }
}
