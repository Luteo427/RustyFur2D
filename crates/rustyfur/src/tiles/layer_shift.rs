use super::Tilemap2D;
use anyhow::{ensure, Result};
use std::collections::BTreeMap;
use std::ops::Range;

// Unity clips the lower endpoint first. If it crosses the lower edge,
// it does not also clip the upper endpoint. Positive deletion includes
// one extra boundary coordinate; a reverse cut keeps its original pivot.
pub(super) fn deletion_span(lo: i64, hi: i64, p: i64, n: i64) -> Range<i64> {
    let (mut a, mut b) = (p.min(p + n), p.max(p + n));
    if n == 0 {
        return p..p;
    }
    if a < lo {
        a = lo;
    } else if b > hi {
        if n > 0 {
            b = hi + 1;
        } else {
            a += b - hi;
        }
    }
    a..b.max(a)
}

/// The half-open Z extent includes empty planes. Sparse gaps do not allocate maps.
/// Existing plane settings, asset identities and cell overrides move with the plane.
pub fn insert_cells(
    layers: &mut BTreeMap<i32, Tilemap2D>,
    depth: &mut Range<i32>,
    at: [i32; 3],
    count: [i32; 3],
) -> Result<Range<i32>> {
    shift(layers, depth, at, count, false)
}

/// Return the signed native Z bounds, which may be reversed. The stored
/// depth remains safe for iteration and always includes surviving layers.
pub fn delete_cells(
    layers: &mut BTreeMap<i32, Tilemap2D>,
    depth: &mut Range<i32>,
    at: [i32; 3],
    count: [i32; 3],
) -> Result<Range<i32>> {
    shift(layers, depth, at, count, true)
}

fn shift(
    layers: &mut BTreeMap<i32, Tilemap2D>,
    depth: &mut Range<i32>,
    at: [i32; 3],
    count: [i32; 3],
    delete: bool,
) -> Result<Range<i32>> {
    ensure!(
        depth.start <= depth.end && layers.keys().all(|z| depth.contains(z)),
        "Invalid layer extent"
    );
    let (lo, hi) = (i64::from(depth.start), i64::from(depth.end));
    let p = i64::from(at[2]);
    let n = i64::from(count[2]);
    let cut = deletion_span(lo, hi, p, n);
    let delta = if delete {
        -(cut.end - cut.start) * n.signum()
    } else {
        n
    };
    let start = if n < 0 && p >= lo { lo + delta } else { lo };
    let end = if n > 0 && (delete || p < hi) {
        hi + delta
    } else {
        hi
    };
    let next_depth = i32::try_from(start)?..i32::try_from(end)?;
    let xy = [count[0], count[1]].map(i64::from);
    let mut next = BTreeMap::new();
    for (&index, plane) in layers.iter() {
        let z = i64::from(index);
        if delete && cut.contains(&z) {
            continue;
        }
        let moves = (n > 0 && z >= p) || (n < 0 && z < p);
        let dest = i32::try_from(if moves { z + delta } else { z })?;
        let mut map = plane.clone();
        if xy != [0, 0] {
            map.shift_cells([at[0], at[1]], xy, delete)?;
        }
        next.insert(dest, map);
    }
    let mut stored = next_depth.start..next_depth.end.max(next_depth.start);
    if let Some((&first, _)) = next.first_key_value() {
        stored.start = stored.start.min(first);
    }
    if let Some((&last, _)) = next.last_key_value() {
        stored.end = stored.end.max(
            last.checked_add(1)
                .ok_or_else(|| anyhow::anyhow!("Layer bound overflow"))?,
        );
    }
    *layers = next;
    *depth = stored;
    Ok(next_depth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tiles::Tile2D;

    #[test]
    fn layer_positions_match_unity_and_preserve_entries() -> Result<()> {
        for line in include_str!("testdata/unity_shift_z.txt").lines() {
            let mut fields = line.split_whitespace();
            let insert = fields.next() == Some("I");
            let pivot = fields.next().unwrap().parse()?;
            let n = fields.next().unwrap().parse()?;
            let start: i32 = fields.next().unwrap().parse()?;
            let size: i32 = fields.next().unwrap().parse()?;
            let mut depth = -2..3;
            let mut layers = BTreeMap::new();
            for z in depth.clone() {
                let mut plane = Tilemap2D::default();
                plane.set_tile([z, 0], Some(Tile2D::new_tile_asset()?))?;
                layers.insert(z, plane);
            }
            let original = layers.clone();
            let edit = if insert { insert_cells } else { delete_cells };
            let reported = edit(&mut layers, &mut depth, [0, 0, pivot], [0, 0, n])?;
            assert_eq!(reported, start..start + size, "{line}");
            assert!(layers.keys().all(|z| depth.contains(z)));
            let mut expected = BTreeMap::new();
            for pair in fields {
                let (x, z) = pair.split_once('=').unwrap();
                expected.insert(z.parse::<i32>()?, original[&x.parse::<i32>()?].clone());
            }
            assert_eq!(layers, expected, "{line}");
            if !insert {
                let mut map = Tilemap2D::default();
                for x in -2..=2 {
                    map.set_tile([x, 0], original[&x].get_tile([x, 0]))?;
                }
                map.compress_bounds()?;
                let bounds = map.delete_cells_reported([pivot, 0], [n, 0])?;
                assert_eq!((bounds.position.x, bounds.size.x), (start, size), "{line}");
                assert_eq!(map.cells.len(), expected.len());
                for (x, plane) in expected {
                    assert_eq!(
                        map.get_tile([x, 0]),
                        plane.cells.values().next().copied(),
                        "{line}"
                    );
                }
            }
        }
        Ok(())
    }

    #[test]
    fn simultaneous_axes_and_failed_shift_are_atomic() -> Result<()> {
        let mut plane = Tilemap2D::default();
        plane.set_tile([0, 0], Some(Tile2D::new_tile_asset()?))?;
        let mut layers = BTreeMap::from([(0, plane)]);
        let mut depth = 0..1;
        insert_cells(&mut layers, &mut depth, [0, 1, 0], [1, -1, 2])?;
        assert!(layers[&2].get_tile([1, -1]).is_some());
        let before = layers.clone();
        assert!(insert_cells(&mut layers, &mut depth, [0; 3], [i32::MAX, 0, 1]).is_err());
        assert_eq!(layers, before);
        assert_eq!(depth, 0..3);
        Ok(())
    }
}
