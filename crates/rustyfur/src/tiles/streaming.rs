use super::*;
use anyhow::{ensure, Context, Result};
use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
    thread::JoinHandle,
};
type Coord = [i32; 2];
type Cells = BTreeMap<Coord, Tile2D>;
type ChunkBatch = Vec<(Coord, Result<Cells>)>;
pub(super) const WIDTH: i32 = 32;
pub(super) fn chunk(cell: Coord) -> Coord {
    cell.map(|v| v.div_euclid(WIDTH))
}

fn load(root: &Path, path: &str, key: Coord) -> Result<Cells> {
    ensure!(
        crate::assets::valid_asset_path(path),
        "Invalid tile chunk path"
    );
    let root = root.canonicalize()?;
    let file = root
        .join(path)
        .canonicalize()
        .with_context(|| format!("Locating {path}"))?;
    ensure!(file.starts_with(&root), "Tile chunk outside Assets");
    let cells: Cells = ron::from_str(&std::fs::read_to_string(file)?)?;
    ensure!(
        cells.len() <= 1024
            && cells.iter().all(|(&c, t)| chunk(c) == key
                && c.iter()
                    .all(|n| (-TILE_COORD_LIMIT..=TILE_COORD_LIMIT).contains(n))
                && t.valid()),
        "Invalid tile in {path}"
    );
    Ok(cells)
}

impl Tilemap2D {
    pub fn export_chunks(&mut self, root: &Path) -> Result<()> {
        self.validate()?;
        ensure!(
            self.chunks.is_empty() && !self.cells.is_empty(),
            "Select an embedded tilemap"
        );
        let folder = tempfile::Builder::new()
            .prefix("TileChunks-")
            .tempdir_in(root)?;
        let mut groups = BTreeMap::<Coord, Cells>::new();
        for (&cell, &tile) in &self.cells {
            groups.entry(chunk(cell)).or_default().insert(cell, tile);
        }
        let mut manifest = BTreeMap::new();
        for (key, cells) in groups {
            let name = format!("{}_{}.rfchunk", key[0], key[1]);
            let path = folder.path().join(&name);
            std::fs::write(&path, ron::to_string(&cells)?)?;
            manifest.insert(
                key,
                format!(
                    "{}/{}",
                    folder.path().file_name().unwrap().to_string_lossy(),
                    name
                ),
            );
        }
        let _ = folder.keep();
        self.chunks = manifest;
        self.replace_loaded_cells(BTreeMap::new());
        Ok(())
    }

    pub fn embed_chunks(&mut self, root: &Path) -> Result<()> {
        let mut cells = self.cells.clone();
        for (&key, path) in &self.chunks {
            for (cell, tile) in load(root, path, key)? {
                ensure!(cells.insert(cell, tile).is_none(), "Overlapping tile chunk");
            }
            ensure!(
                cells.len() <= TILE_LIMIT,
                "Tilemap exceeds the embedded cell limit"
            );
        }
        self.replace_loaded_cells(cells);
        self.chunks.clear();
        Ok(())
    }

    pub(crate) fn check_chunks(&self, root: &Path) -> Vec<String> {
        self.chunks
            .iter()
            .filter_map(|(&key, path)| {
                load(root, path, key)
                    .err()
                    .map(|e| format!("{path}: {e:#}"))
            })
            .collect()
    }
}

#[derive(Default)]
struct Resident {
    ready: BTreeSet<Coord>,
    failed: BTreeSet<Coord>,
    pending: Option<JoinHandle<ChunkBatch>>,
}

#[derive(Default)]
pub struct TileStreaming2D {
    maps: HashMap<hecs::Entity, Resident>,
    waiting_for_colliders: bool,
}

impl TileStreaming2D {
    pub fn waiting_for_colliders(&self) -> bool {
        self.waiting_for_colliders
    }

    /// Load cells around each camera and release cells after all cameras leave.
    pub fn update(
        &mut self,
        world: &mut hecs::World,
        root: &Path,
        views: &[(Vec2, f32)],
    ) -> Vec<String> {
        self.waiting_for_colliders = false;
        self.maps.retain(|e, _| world.contains(*e));
        let mut errors = Vec::new();
        for (e, (grid, transform, map)) in
            world.query_mut::<(&Grid2D, &Transform, &mut Tilemap2D)>()
        {
            if map.chunks.is_empty() {
                continue;
            }
            let state = self.maps.entry(e).or_default();
            let matrix = transform.matrix();
            let desired: BTreeSet<_> = map
                .chunks
                .keys()
                .copied()
                .filter(|&key| {
                    let origin = key.map(|v| v * WIDTH);
                    let corners = [[0, 0], [WIDTH, 0], [0, WIDTH], [WIDTH, WIDTH]].map(|[x, y]| {
                        matrix
                            .transform_point3(
                                grid.center([origin[0] + x, origin[1] + y]).extend(0.0),
                            )
                            .truncate()
                    });
                    let min = corners
                        .into_iter()
                        .fold(Vec2::splat(f32::INFINITY), Vec2::min);
                    let max = corners
                        .into_iter()
                        .fold(Vec2::splat(f32::NEG_INFINITY), Vec2::max);
                    views.iter().any(|&(center, radius)| {
                        center.distance_squared(center.clamp(min, max)) <= radius.max(1.0).powi(2)
                    })
                })
                .collect();
            let evicted: BTreeSet<_> = state.ready.difference(&desired).copied().collect();
            if !evicted.is_empty() {
                let scripted = map.needs_tile_refresh();
                let mut removed = Vec::new();
                map.cells.retain(|cell, tile| {
                    let keep = !evicted.contains(&chunk(*cell));
                    if !keep && scripted { removed.push((*cell, Some(*tile))); }
                    keep
                });
                map.asset_slots.residency_changed();
                map.refresh_changed_scripts(&removed);
                state.ready.retain(|k| desired.contains(k));
            }
            state.failed.retain(|k| desired.contains(k));
            if state.pending.as_ref().is_some_and(|p| p.is_finished()) {
                match state.pending.take().unwrap().join() {
                    Ok(result) => {
                        for (key, data) in result {
                            if !desired.contains(&key) {
                                continue;
                            }
                            match data {
                                Ok(cells) => {
                                    let previous = if map.needs_tile_refresh() {
                                        cells.keys().map(|&p| (p, map.get_tile(p))).collect()
                                    } else { Vec::new() };
                                    map.cells.extend(cells);
                                    map.asset_slots.residency_changed();
                                    map.refresh_changed_scripts(&previous);
                                    state.ready.insert(key);
                                }
                                Err(error) => {
                                    errors.push(format!("{}: {error:#}", map.chunks[&key]));
                                    state.failed.insert(key);
                                }
                            }
                        }
                    }
                    Err(_) => errors.push("Tile loader stopped unexpectedly".into()),
                }
            }
            self.waiting_for_colliders |=
                map.collider && desired.iter().any(|k| !state.ready.contains(k));
            if state.pending.is_none() {
                let requests: Vec<_> = desired
                    .iter()
                    .filter(|k| !state.ready.contains(*k) && !state.failed.contains(*k))
                    .take(16)
                    .map(|k| (*k, map.chunks[k].clone()))
                    .collect();
                if !requests.is_empty() {
                    let directory: PathBuf = root.into();
                    match std::thread::Builder::new()
                        .name("tile-stream".into())
                        .spawn(move || {
                            requests
                                .into_iter()
                                .map(|(k, p)| (k, load(&directory, &p, k)))
                                .collect()
                        }) {
                        Ok(task) => state.pending = Some(task),
                        Err(error) => errors.push(error.to_string()),
                    }
                }
            }
        }
        errors
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn camera_crossing_loads_and_evicts_render_and_collision_cells() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut map = Tilemap2D {
            collider: true,
            ..Default::default()
        };
        for cell in [[-1, 0], [200, 0]] {
            map.cells.insert(cell, Tile2D::default());
        }
        let original = map.clone();
        map.export_chunks(dir.path())?;
        assert_eq!(map.chunks.len(), 2);
        let mut embedded = map.clone();
        embedded.embed_chunks(dir.path())?;
        assert_eq!(embedded, original);
        let mut world = hecs::World::new();
        let entity = world.spawn((map, Grid2D::default(), Transform::default()));
        let mut loader = TileStreaming2D::default();
        for cell in [[-1, 0], [200, 0]] {
            let target = Grid2D::default().center(cell);
            let end = std::time::Instant::now() + std::time::Duration::from_secs(3);
            loop {
                assert!(loader
                    .update(&mut world, dir.path(), &[(target, 1.0)])
                    .is_empty());
                let map = world.get::<&Tilemap2D>(entity)?;
                if map.cells.contains_key(&cell) {
                    assert_eq!(map.cells.len(), 1);
                    assert_eq!(
                        map.obstacles(Grid2D::default(), Transform::default())
                            .count(),
                        1
                    );
                    break;
                }
                assert!(std::time::Instant::now() < end);
                std::thread::yield_now();
            }
        }
        Ok(())
    }
}
