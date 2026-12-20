use super::*;
use anyhow::Context;
use serde::Deserialize;

#[derive(Debug, Hash, PartialEq, Eq, Deserialize)]
pub(super) struct ManagedType {
    #[serde(rename = "asm")]
    assembly: String,
    #[serde(rename = "ns")]
    namespace: String,
    class: String,
}

/// A document-local edge in Unity's SerializeReference graph.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct JsonManagedRef {
    rid: i64,
}

impl Default for JsonManagedRef {
    fn default() -> Self {
        Self { rid: -2 }
    }
}

/// Owns the root and all decoded managed objects. Cycles use IDs, so dropping
/// the document also frees cyclic graphs.
pub struct JsonDocument {
    root: Box<dyn Any>,
    objects: HashMap<i64, Box<dyn Any>>,
}

impl JsonDocument {
    pub fn root<T: Any>(&self) -> Option<&T> {
        self.root.downcast_ref()
    }
    pub fn resolve(&self, reference: JsonManagedRef) -> Option<&dyn Any> {
        self.objects.get(&reference.rid).map(Box::as_ref)
    }
}

impl JsonTypeRegistry {
    pub fn register_managed<T: Default + Serialize + DeserializeOwned + 'static>(
        &mut self,
        assembly: &str,
        namespace: &str,
        class: &str,
    ) -> Result<()> {
        ensure!(
            !assembly.is_empty() && !class.is_empty(),
            "Missing managed type name"
        );
        let key = ManagedType {
            assembly: assembly.into(),
            namespace: namespace.into(),
            class: class.into(),
        };
        match self.managed_types.entry(key) {
            std::collections::hash_map::Entry::Vacant(slot) => {
                slot.insert((TypeId::of::<T>(), Self::read_fields::<T>));
            }
            std::collections::hash_map::Entry::Occupied(slot) => {
                ensure!(
                    slot.get().0 == TypeId::of::<T>(),
                    "Managed type is already registered"
                );
            }
        }
        Ok(())
    }

    /// Read a root and Unity's version-2 managed-reference table. Unregistered
    /// classes have no local instance. Multiple references to a known RID share one object.
    pub fn from_json_document(
        &self,
        text: Option<&str>,
        id: TypeId,
    ) -> Result<Option<JsonDocument>> {
        let Some(text) = text.filter(|s| !s.is_empty()) else {
            return Ok(None);
        };
        let read = self.readers.get(&id).context("Unregistered JSON type")?;
        let field::Field::Object(mut root) = parser::parse(text)? else {
            anyhow::bail!("Expected a JSON object")
        };
        let mut objects = HashMap::new();
        // A regular save-data field named "references" is legal.
        if matches!(root.get("references"), Some(field::Field::Object(table)) if table.contains_key("RefIds") && table.contains_key("version"))
        {
            let Some(field::Field::Object(mut table)) = root.remove("references") else {
                unreachable!()
            };
            ensure!(
                i64::deserialize(table.remove("version").unwrap())? == 2,
                "Unsupported managed-reference version"
            );
            let Some(field::Field::Array(entries)) = table.remove("RefIds") else {
                anyhow::bail!("Expected managed-reference list")
            };
            let mut seen = std::collections::HashSet::new();
            for entry in entries {
                let field::Field::Object(mut fields) = entry else {
                    anyhow::bail!("Expected managed-reference entry")
                };
                let rid = i64::deserialize(fields.remove("rid").context("Missing reference ID")?)?;
                ensure!(seen.insert(rid), "Duplicate managed-reference ID {rid}");
                if rid == -2 || rid == -1 {
                    continue;
                }
                let kind = ManagedType::deserialize(
                    fields.remove("type").context("Missing managed type")?,
                )?;
                if let Some((_, decode)) = self.managed_types.get(&kind) {
                    objects.insert(
                        rid,
                        decode(fields.remove("data").context("Missing managed data")?)?,
                    );
                }
            }
        }
        Ok(Some(JsonDocument {
            root: read(field::Field::Object(root))?,
            objects,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn managed_graph_shares_derived_instances_and_retains_cycles() -> Result<()> {
        #[derive(Default, Serialize, Deserialize)]
        struct Save {
            first: JsonManagedRef,
            second: JsonManagedRef,
        }
        #[derive(Default, Serialize, Deserialize)]
        struct Leaf {
            value: i32,
            next: JsonManagedRef,
            label: String,
        }
        // Serialized by Unity 6000.5.11f1 with two fields pointing to a self-referencing derived class.
        let text = r#"{"first":{"rid":1000},"second":{"rid":1000},"references":{"version":2,"RefIds":[{"rid":1000,"type":{"class":"RustyJsonManagedRefs/Leaf","ns":"","asm":"Assembly-CSharp-Editor"},"data":{"value":5,"next":{"rid":1000},"label":"fox"}}]}}"#;
        let mut registry = JsonTypeRegistry::default();
        registry.register::<Save>("Save")?;
        registry.register_managed::<Leaf>(
            "Assembly-CSharp-Editor",
            "",
            "RustyJsonManagedRefs/Leaf",
        )?;
        let doc = registry
            .from_json_document(Some(text), TypeId::of::<Save>())?
            .unwrap();
        let save = doc.root::<Save>().unwrap();
        let node = doc
            .resolve(save.first)
            .unwrap()
            .downcast_ref::<Leaf>()
            .unwrap();
        assert_eq!((node.value, node.label.as_str()), (5, "fox"));
        for reference in [save.second, node.next] {
            assert!(std::ptr::eq(
                node,
                doc.resolve(reference)
                    .unwrap()
                    .downcast_ref::<Leaf>()
                    .unwrap()
            ));
        }
        assert!(doc.resolve(JsonManagedRef::default()).is_none());
        Ok(())
    }
}
