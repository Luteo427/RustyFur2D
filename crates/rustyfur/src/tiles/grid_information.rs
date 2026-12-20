mod objects;
pub use objects::{GridObjectProperty, GridSceneObject};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum CellProperty {
    Integer(i32),
    Float(f32),
    Double(f64),
    Text(String),
    Color([f32; 4]),
    /// Persistent project-relative resource identifier.
    Asset(String),
    Object(GridSceneObject),
    Resource(crate::assets::resources::ResourceObjectRef2D),
}

/// The explicit generic overload in Tilemap Extras rejects every type, including
/// types that have a dedicated setter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsupportedGenericGridProperty;

impl std::fmt::Display for UnsupportedGenericGridProperty {
    fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Storing this type is not accepted in GridInformation")
    }
}
impl std::error::Error for UnsupportedGenericGridProperty {}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct GridInformation {
    // An initialized, empty dictionary still hashes a queried key in Unity.
    #[serde(skip)]
    initialized_empty: bool,
    properties: BTreeMap<String, BTreeMap<[i32; 3], CellProperty>>,
}

impl GridInformation {
    pub fn is_empty(&self) -> bool {
        self.properties.is_empty()
    }

    pub fn set_position_property_generic<T>(&mut self, _position:[i32;3], _name:Option<&str>, _value:T) -> Result<bool,UnsupportedGenericGridProperty> {
        Err(UnsupportedGenericGridProperty)
    }

    pub fn set(&mut self, position: [i32; 3], name: &str, value: CellProperty) {
        self.initialized_empty = false;
        self.properties
            .entry(name.to_owned())
            .or_default()
            .insert(position, value);
    }

    /// A null reference leaves the existing cell property intact.
    pub fn set_asset(&mut self, position: [i32; 3], name: &str, asset_id: Option<&str>) -> bool {
        let Some(id) = asset_id else { return false; };
        self.set(position, name, CellProperty::Asset(id.to_owned()));
        true
    }

    /// Resolve a stored reference through the caller's typed asset loader.
    /// A missing key uses the fallback. An existing reference of another asset type resolves to None.
    pub fn get_asset<T>(
        &self, position: [i32; 3], name: &str, default: Option<T>,
        resolve: impl FnOnce(&str) -> Option<T>,
    ) -> anyhow::Result<Option<T>> {
        match self.properties.get(name).and_then(|cells| cells.get(&position)) {
            None => Ok(default),
            Some(CellProperty::Asset(id)) => Ok(resolve(id)),
            Some(CellProperty::Object(_) | CellProperty::Resource(_)) => Ok(None),
            Some(_) => anyhow::bail!("Grid property type mismatch for {name}"),
        }
    }

    /// Missing entries return the supplied default. A mismatched stored type is an error.
    pub fn get(
        &self,
        position: [i32; 3],
        name: &str,
        default: CellProperty,
    ) -> anyhow::Result<CellProperty> {
        let Some(value) = self.properties.get(name).and_then(|p| p.get(&position)) else {
            return Ok(default);
        };
        anyhow::ensure!(
            std::mem::discriminant(value) == std::mem::discriminant(&default),
            "Grid property type mismatch for {name}"
        );
        Ok(value.clone())
    }

    pub fn positions(&self, name: &str) -> impl Iterator<Item = [i32; 3]> + '_ {
        self.properties
            .get(name)
            .into_iter()
            .flat_map(|p| p.keys().copied())
    }

    pub fn erase(&mut self, position: [i32; 3], name: &str) -> bool {
        let Some(properties) = self.properties.get_mut(name) else {
            return false;
        };
        let removed = properties.remove(&position).is_some();
        if properties.is_empty() {
            self.properties.remove(name);
            self.initialized_empty = self.properties.is_empty();
        }
        removed
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellSwizzle {
    Xyz,
    Xzy,
    Yxz,
    Yzx,
    Zxy,
    Zyx,
}

impl CellSwizzle {
    pub fn apply<T: Copy>(self, [x, y, z]: [T; 3]) -> [T; 3] {
        match self {
            Self::Xyz => [x, y, z],
            Self::Xzy => [x, z, y],
            Self::Yxz => [y, x, z],
            Self::Yzx => [y, z, x],
            Self::Zxy => [z, x, y],
            Self::Zyx => [z, y, x],
        }
    }
    pub fn inverse<T: Copy>(self, v: [T; 3]) -> [T; 3] {
        match self {
            Self::Yzx => Self::Zxy,
            Self::Zxy => Self::Yzx,
            other => other,
        }
        .apply(v)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_generic_setter_rejects_supported_and_custom_types_before_inspecting_the_key() {
        let mut info=GridInformation::default();
        let p=[1,2,3];
        info.set(p,"key",CellProperty::Integer(9));
        let err=Err(UnsupportedGenericGridProperty);
        assert_eq!(info.set_position_property_generic(p,Some("key"),4),err);
        assert_eq!(info.set_position_property_generic(p,None,None::<String>),err);
        assert_eq!(info.set_position_property_generic(p,Some("key"),crate::object_reference::JsonObjectRef::default()),err);
        assert_eq!(info.get(p,"key",CellProperty::Integer(0)).unwrap(),CellProperty::Integer(9));
    }

    #[test]
    fn asset_defaults_only_apply_to_absent_properties() -> anyhow::Result<()> {
        let mut info = GridInformation::default();
        let cell = [4, -2, 0];
        let load = |id: &str| (id == "grass.png").then_some(42u32);
        assert_eq!(info.get_asset(cell, "icon", Some(3), load)?, Some(3));
        assert!(info.set_asset(cell, "icon", Some("grass.png")));
        assert!(!info.set_asset(cell, "icon", None));
        assert_eq!(info.get_asset(cell, "icon", Some(3), load)?, Some(42));
        info.set_asset(cell, "icon", Some("sound.wav"));
        assert_eq!(info.get_asset(cell, "icon", Some(3), load)?, None);
        info.set(cell, "icon", CellProperty::Integer(1));
        assert!(info.get_asset(cell, "icon", Some(3), load).is_err());
        Ok(())
    }
    #[test]
    fn properties_survive_scene_format_and_check_types() -> anyhow::Result<()> {
        use super::super::Tilemap2D;
        let mut map = Tilemap2D::default();
        let p = [-2, 3, 1];
        map.information.set(p, "cost", CellProperty::Float(1.5));
        let mut restored: Tilemap2D = ron::from_str(&ron::to_string(&map)?)?;
        let info = &mut restored.information;
        assert_eq!(info.positions("cost").collect::<Vec<_>>(), [p]);
        assert_eq!(
            info.get(p, "cost", CellProperty::Float(0.))?,
            CellProperty::Float(1.5)
        );
        assert!(info.get(p, "cost", CellProperty::Integer(0)).is_err());
        assert!(info.erase(p, "cost") && info.is_empty());
        for s in [
            CellSwizzle::Xyz,
            CellSwizzle::Xzy,
            CellSwizzle::Yxz,
            CellSwizzle::Yzx,
            CellSwizzle::Zxy,
            CellSwizzle::Zyx,
        ] {
            assert_eq!(s.inverse(s.apply(p)), p);
        }
        Ok(())
    }
}
