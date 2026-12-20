use super::PhysicsMask;
use crate::project_data::{self, ProjectAsset};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

/// Project physics layer names keyed by bit ordinal. Names are case-sensitive.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PhysicsLayers2D {
    names: BTreeMap<u8, String>,
}
impl Default for PhysicsLayers2D {
    fn default() -> Self {
        Self {
            names: BTreeMap::from([(0, "Default".into())]),
        }
    }
}
impl ProjectAsset for PhysicsLayers2D {
    const FILE_NAME: &'static str = "physics_layers.rflayers";
    fn validate(&self) -> Result<()> {
        let mut used = BTreeSet::new();
        ensure!(
            self.names
                .iter()
                .all(|(&bit, name)| bit < 64 && !name.is_empty() && used.insert(name)),
            "Invalid physics layer names"
        );
        Ok(())
    }
}
impl PhysicsLayers2D {
    pub fn load(root: &Path) -> Result<Self> {
        project_data::load(root)
    }
    pub fn save(&self, root: &Path) -> Result<()> {
        project_data::save(root, self)
    }
    pub fn set_name(&mut self, bit: u8, name: &str) -> Result<()> {
        ensure!(bit < 64, "Invalid physics layer ordinal");
        if name.is_empty() {
            self.names.remove(&bit);
        } else {
            ensure!(
                !self
                    .names
                    .iter()
                    .any(|(&other, existing)| other != bit && existing == name),
                "Duplicate physics layer name"
            );
            self.names.insert(bit, name.to_owned());
        }
        Ok(())
    }
    pub fn name(&self, bit: u8) -> &str {
        self.names.get(&bit).map_or("", String::as_str)
    }
    pub fn ordinal(&self, name: &str) -> Option<u8> {
        self.names
            .iter()
            .find_map(|(&bit, value)| (value == name).then_some(bit))
    }
    pub fn mask(&self, names: &[&str]) -> Result<PhysicsMask> {
        ensure!(!names.is_empty(), "No physics layer names provided");
        let mut result = PhysicsMask::default();
        for &name in names {
            if let Some(bit) = self.ordinal(name) {
                result.set_bit(u32::from(bit))?;
            } else {
                log::warn!("Unknown physics layer {name}");
            }
        }
        Ok(result)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_reach_high_mask_bits_after_reloading() -> Result<()> {
        let root = tempfile::tempdir()?;
        let mut layers = PhysicsLayers2D::default();
        layers.set_name(63, "Climbable")?;
        layers.save(root.path())?;
        let mask =
            PhysicsLayers2D::load(root.path())?.mask(&["Climbable", "climbable", "Default"])?;
        assert_eq!(mask.indices().collect::<Vec<_>>(), [0, 63]);
        assert_eq!(
            mask.reset_indices().collect::<Vec<_>>(),
            (1..63).collect::<Vec<_>>()
        );
        Ok(())
    }
}
