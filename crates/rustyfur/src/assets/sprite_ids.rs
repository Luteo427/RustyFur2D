use super::SpriteImageId;
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    ffi::OsString,
    fs,
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
};

const SUFFIX: &str = ".rfmeta";

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SpriteMetadata {
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    physics: std::collections::BTreeMap<[u32; 4], Vec<crate::components::PolygonCollider2D>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    attachments: Vec<String>,
    id: SpriteImageId,
    #[serde(default)]
    legacy_paths: BTreeSet<String>,
}

pub(super) fn is_png(path: &Path) -> bool {
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("png"))
}

pub(super) fn sidecar(path: &Path) -> PathBuf {
    let mut name = OsString::from(path.as_os_str());
    name.push(SUFFIX);
    PathBuf::from(name)
}

pub(super) fn is_sidecar(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_suffix(SUFFIX))
        .is_some_and(|name| is_png(Path::new(name)))
}

fn read_metadata(path: &Path) -> Result<Option<SpriteMetadata>> {
    let path = sidecar(path);
    let text = match fs::symlink_metadata(&path) {
        Ok(info) => {
            ensure!(
                info.is_file() && !info.file_type().is_symlink(),
                "Expected a regular metadata file at {}",
                path.display()
            );
            fs::read_to_string(&path)?
        }
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    Ok(Some(
        ron::from_str(&text).with_context(|| format!("Parsing {}", path.display()))?,
    ))
}

pub(super) fn attachments(path: &Path) -> Result<Vec<String>> {
    Ok(read_metadata(path)?.map_or_else(Vec::new, |m| m.attachments))
}

pub(super) fn edit_attachments<T>(
    path: &Path,
    legacy: &str,
    edit: impl FnOnce(&mut Vec<String>) -> Result<T>,
) -> Result<T> {
    edit_metadata(path, legacy, |metadata| {
        let result = edit(&mut metadata.attachments)?;
        ensure!(
            metadata
                .attachments
                .iter()
                .all(|p| super::valid_asset_path(p)),
            "Invalid attached asset path"
        );
        Ok(result)
    })
}
fn edit_metadata<T>(
    path: &Path,
    legacy: &str,
    edit: impl FnOnce(&mut SpriteMetadata) -> Result<T>,
) -> Result<T> {
    if read_metadata(path)?.is_none() {
        remember_path(path, legacy)?;
    }
    let mut metadata = read_metadata(path)?.context("Missing sprite metadata")?;
    let result = edit(&mut metadata)?;
    stage_metadata(path, &metadata)?.persist(sidecar(path))?;
    Ok(result)
}
fn uv_key(uv: [f32; 4]) -> Result<[u32; 4]> {
    ensure!(
        uv.iter().all(|v| (0.0..=1.0).contains(v)) && uv[0] < uv[2] && uv[1] < uv[3],
        "Invalid sprite rectangle"
    );
    Ok(uv.map(|v| if v == 0. { 0 } else { v.to_bits() }))
}
pub(super) fn physics_shapes(
    path: &Path,
    uv: [f32; 4],
) -> Result<Option<Vec<crate::components::PolygonCollider2D>>> {
    let key = uv_key(uv)?;
    Ok(read_metadata(path)?.and_then(|mut data| data.physics.remove(&key)))
}
pub(super) fn set_physics_shapes(
    path: &Path,
    legacy: &str,
    uv: [f32; 4],
    shapes: Option<Vec<crate::components::PolygonCollider2D>>,
) -> Result<()> {
    let key = uv_key(uv)?;
    if let Some(shapes) = &shapes {
        for shape in shapes {
            shape.validate()?;
        }
    }
    edit_metadata(path, legacy, |data| {
        if let Some(shapes) = shapes {
            data.physics.insert(key, shapes);
        } else {
            data.physics.remove(&key);
        }
        Ok(())
    })
}

pub(super) fn read_id(path: &Path) -> Result<Option<SpriteImageId>> {
    Ok(read_metadata(path)?.map(|metadata| metadata.id))
}

pub(super) fn has_legacy_path(path: &Path, name: &str) -> Result<bool> {
    Ok(read_metadata(path)?.is_some_and(|metadata| metadata.legacy_paths.contains(name)))
}

fn stage_metadata(path: &Path, metadata: &SpriteMetadata) -> Result<tempfile::NamedTempFile> {
    let mut temporary =
        tempfile::NamedTempFile::new_in(path.parent().context("Missing sprite folder")?)?;
    temporary.write_all(ron::ser::to_string_pretty(metadata, Default::default())?.as_bytes())?;
    temporary.as_file().sync_all()?;
    Ok(temporary)
}

pub(super) fn remember_path(path: &Path, legacy: &str) -> Result<(SpriteImageId, bool)> {
    if let Some(mut data) = read_metadata(path)? {
        let changed = data.legacy_paths.insert(legacy.to_owned());
        if changed {
            stage_metadata(path, &data)?.persist(sidecar(path))?;
        }
        return Ok((data.id, changed));
    }

    let mut random = [0; 16];
    getrandom::fill(&mut random)
        .map_err(|error| anyhow::anyhow!("Generating sprite ID: {error}"))?;
    let data = SpriteMetadata {
        physics: Default::default(),
        attachments: Vec::new(),
        id: SpriteImageId(random),
        legacy_paths: [legacy.to_owned()].into(),
    };
    match stage_metadata(path, &data)?.persist_noclobber(sidecar(path)) {
        Ok(_) => Ok((data.id, true)),
        Err(error) if error.error.kind() == ErrorKind::AlreadyExists => read_id(path)?
            .map(|id| (id, true))
            .context("The sprite metadata disappeared during registration"),
        Err(error) => Err(error.into()),
    }
}

#[derive(Default)]
pub(super) struct SpriteIndex {
    ids: HashMap<SpriteImageId, Vec<PathBuf>>,
    legacy: HashMap<String, Vec<PathBuf>>,
    metadata_errors: Vec<String>,
}

impl SpriteIndex {
    pub(super) fn scan(root: &Path) -> Result<Self> {
        Self::scan_except(root, None)
    }

    fn scan_except(root: &Path, exclude: Option<&Path>) -> Result<Self> {
        let mut index = Self::default();
        let mut folders = vec![root.to_owned()];
        let mut visited = HashSet::new();
        while let Some(folder) = folders.pop() {
            let folder = folder.canonicalize()?;
            if !folder.starts_with(root)
                || exclude == Some(folder.as_path())
                || !visited.insert(folder.clone())
            {
                continue;
            }
            for entry in fs::read_dir(folder)? {
                let entry = entry?;
                let kind = entry.file_type()?;
                let path = entry.path();
                if kind.is_dir() {
                    folders.push(path);
                } else if kind.is_file() && is_png(&path) {
                    match read_metadata(&path) {
                        Ok(Some(metadata)) => {
                            index.ids.entry(metadata.id).or_default().push(path.clone());
                            for name in metadata.legacy_paths {
                                index.legacy.entry(name).or_default().push(path.clone());
                            }
                        }
                        Ok(None) => {}
                        Err(error) => index
                            .metadata_errors
                            .push(format!("{}: {error:#}", path.display())),
                    }
                }
            }
        }
        Ok(index)
    }

    pub(super) fn validate_import(root: &Path, stage: &Path) -> Result<()> {
        let root = root.canonicalize()?;
        let stage = stage.canonicalize()?;
        let current = Self::scan_except(&root, Some(&stage))?;
        let imported = Self::scan(&stage)?;
        ensure!(
            imported.metadata_errors.is_empty(),
            "{}",
            imported.metadata_errors.join("; ")
        );
        for (id, paths) in &imported.ids {
            ensure!(
                paths.len() == 1 && !current.ids.contains_key(id),
                "The package contains an existing sprite ID ({})",
                paths[0].file_name().unwrap_or_default().to_string_lossy()
            );
        }
        Ok(())
    }

    pub(super) fn by_id(&self, id: SpriteImageId) -> Result<Option<&Path>> {
        Self::unique(
            self.ids.get(&id),
            "Multiple PNG files have the same sprite ID",
        )
    }

    pub(super) fn by_legacy_path(&self, path: &str) -> Result<Option<&Path>> {
        Self::unique(
            self.legacy.get(path),
            "Multiple PNG files claim the same legacy path",
        )
    }

    fn unique<'a>(paths: Option<&'a Vec<PathBuf>>, error: &str) -> Result<Option<&'a Path>> {
        match paths.map(Vec::as_slice) {
            Some([path]) => Ok(Some(path)),
            Some(_) => anyhow::bail!("{error}"),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod attachment_tests {
    use super::*;
    #[test]
    fn edit_keeps_id_and_rejects_invalid_paths_without_rewriting() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("sprite.png");
        fs::write(&path, [])?;
        let (id, _) = remember_path(&path, "sprite.png")?;
        edit_attachments(&path, "sprite.png", |a| {
            a.push("Items/sword.ron".into());
            Ok(())
        })?;
        assert!(edit_attachments(&path, "sprite.png", |a| {
            a.push("../outside".into());
            Ok(())
        })
        .is_err());
        assert_eq!(attachments(&path)?, ["Items/sword.ron"]);
        let uv = [0., 0., 0.5, 1.];
        let polygon =
            crate::components::PolygonCollider2D::regular(4, glam::Vec2::ONE, glam::Vec2::ZERO)?;
        set_physics_shapes(&path, "sprite.png", uv, Some(vec![polygon.clone()]))?;
        assert_eq!(physics_shapes(&path, uv)?, Some(vec![polygon]));
        assert!(physics_shapes(&path, [0.5, 0., 1., 1.])?.is_none());
        assert_eq!(attachments(&path)?, ["Items/sword.ron"]);
        assert_eq!(read_id(&path)?, Some(id));
        Ok(())
    }
}
