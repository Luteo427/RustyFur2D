use super::*;
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

const BUILTINS: [&str; 7] = [
    "Untagged",
    "Respawn",
    "Finish",
    "EditorOnly",
    "MainCamera",
    "Player",
    "GameController",
];
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TagHandle2D(Arc<str>);
impl TagHandle2D {
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn matches(&self, world: &World, entity: Entity) -> bool {
        compare_tag(world, entity, self.as_str())
    }
    pub fn find(&self, world: &World) -> Option<Entity> {
        first_by_tag(world, self.as_str())
    }
    pub fn find_all(&self, world: &World, output: &mut Vec<Entity>) {
        find_by_tag_into(world, self.as_str(), output);
    }
}
/// Project-wide names are available even when no object with that tag is loaded.
pub struct TagCatalog2D {
    names: BTreeSet<Arc<str>>,
}
impl Default for TagCatalog2D {
    fn default() -> Self {
        Self {
            names: BUILTINS.into_iter().map(Arc::from).collect(),
        }
    }
}
impl TagCatalog2D {
    pub fn register(&mut self, name: &str) -> Result<TagHandle2D> {
        ensure!(
            !name.is_empty()
                && name.len() <= 64
                && name.trim() == name
                && !name.chars().any(char::is_control),
            "Invalid tag name"
        );
        if let Some(value) = self.names.get(name) {
            return Ok(TagHandle2D(value.clone()));
        }
        let value: Arc<str> = name.into();
        self.names.insert(value.clone());
        Ok(TagHandle2D(value))
    }
    pub fn resolve(&self, name: &str) -> Result<TagHandle2D> {
        self.names
            .get(name)
            .cloned()
            .map(TagHandle2D)
            .ok_or_else(|| anyhow::anyhow!("Undefined tag {name}"))
    }
    pub fn include_scene(&mut self, scene: &crate::scene::Scene) -> Result<()> {
        for object in &scene.objects {
            if !object.tag.is_empty() {
                self.register(&object.tag)?;
            }
        }
        Ok(())
    }
    pub fn load(root: &Path) -> Result<Self> {
        let mut catalog = Self::default();
        match std::fs::read_to_string(root.join("tags.rfsettings")) {
            Ok(text) => {
                for name in ron::from_str::<Vec<String>>(&text)? {
                    catalog.register(&name)?;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }
        Ok(catalog)
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        use std::io::Write;
        let names: Vec<&str> = self
            .names
            .iter()
            .map(AsRef::as_ref)
            .filter(|n| !BUILTINS.contains(n))
            .collect();
        let mut tmp = tempfile::NamedTempFile::new_in(root)?;
        tmp.write_all(ron::ser::to_string(&names)?.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist(root.join("tags.rfsettings"))?;
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn registered_tags_survive_scene_unload_and_reuse_search_output() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut tags = TagCatalog2D::load(dir.path())?;
        assert!(tags.resolve("missing").is_err());
        let quest = tags.register("Quest")?;
        tags.save(dir.path())?;
        assert_eq!(TagCatalog2D::load(dir.path())?.resolve("Quest")?, quest);
        let mut w = World::new();
        let active = w.spawn((Tag("Quest".into()),));
        let hidden = w.spawn((Tag("Quest".into()), InactiveSceneObject));
        let mut hits = vec![hidden];
        quest.find_all(&w, &mut hits);
        assert_eq!(hits, [active]);
        assert!(quest.matches(&w, hidden));
        w.despawn(active)?;
        assert_eq!(quest.find(&w), None);
        quest.find_all(&w, &mut hits);
        assert!(hits.is_empty());
        Ok(())
    }
}
