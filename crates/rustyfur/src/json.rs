use anyhow::{Result, ensure};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::any::{Any, TypeId};
use std::collections::HashMap;
mod field;
mod parser;
mod references;
pub use references::{JsonDocument, JsonManagedRef};

/// A serialized enum field with its original integer discriminant. Use `TryFrom<R>`
/// on the Rust enum to interpret known values. Choose the integer representation
/// of the source field (i32 by default).
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(transparent)]
pub struct JsonEnumValue<E, R = i32> {
    raw: R,
    #[serde(skip)]
    variant: std::marker::PhantomData<fn() -> E>,
}

impl<E, R> JsonEnumValue<E, R> {
    pub fn from_raw(raw: R) -> Self {
        Self {
            raw,
            variant: std::marker::PhantomData,
        }
    }

    pub fn raw(&self) -> R
    where
        R: Copy,
    {
        self.raw
    }

    pub fn known(&self) -> Option<E>
    where
        R: Copy,
        E: TryFrom<R>,
    {
        E::try_from(self.raw).ok()
    }
}

impl<E, R: Default> Default for JsonEnumValue<E, R> {
    fn default() -> Self {
        Self::from_raw(R::default())
    }
}

type JsonReader = fn(field::Field) -> Result<Box<dyn Any>>;

/// Resolves runtime save-data types and their serialized names within a project.
#[derive(Default)]
pub struct JsonTypeRegistry {
    names: HashMap<String, TypeId>,
    readers: HashMap<TypeId, JsonReader>,
    managed_types: HashMap<references::ManagedType, (TypeId, JsonReader)>,
}

impl JsonTypeRegistry {
    pub fn register<T: Default + Serialize + DeserializeOwned + 'static>(
        &mut self,
        name: &str,
    ) -> Result<()> {
        let id = TypeId::of::<T>();
        ensure!(!name.trim().is_empty(), "Missing JSON type name");
        ensure!(
            self.names.get(name).is_none_or(|old| *old == id),
            "JSON type name already registered: {name}"
        );
        self.names.insert(name.to_owned(), id);
        self.readers.entry(id).or_insert(Self::read_fields::<T>);
        Ok(())
    }

    fn read_fields<T: Default + Serialize + DeserializeOwned + 'static>(
        patch: field::Field,
    ) -> Result<Box<dyn Any>> {
        let defaults = T::default();
        let mut merged = match serde_value::to_value(&defaults) {
            Ok(value) => field::Field::from_default(value)?,
            // Some custom serializers use types outside serde-value's data model.
            Err(_) => serde_json::to_value(defaults)?.into(),
        };
        ensure!(
            matches!(merged, field::Field::Object(_)) && matches!(patch, field::Field::Object(_)),
            "Expected a JSON object"
        );
        merged.apply(patch);
        let value = T::deserialize(merged)?;
        Ok(Box::new(value))
    }

    pub fn type_id(&self, name: &str) -> Option<TypeId> {
        self.names.get(name).copied()
    }

    /// Null and empty input yield no object. Fields absent from an object retain the registered type's defaults.
    pub fn from_json(&self, text: Option<&str>, id: TypeId) -> Result<Option<Box<dyn Any>>> {
        let Some(text) = text.filter(|s| !s.is_empty()) else {
            return Ok(None);
        };
        let read = self
            .readers
            .get(&id)
            .ok_or_else(|| anyhow::anyhow!("Unregistered JSON type"))?;
        read(parser::parse(text)?).map(Some)
    }
}

pub fn from_json<T: DeserializeOwned>(text: &str) -> Result<T> {
    Ok(serde_json::from_str(text)?)
}
pub fn to_json<T: Serialize>(value: &T, pretty: bool) -> Result<String> {
    Ok(if pretty {
        serde_json::to_string_pretty(value)?
    } else {
        serde_json::to_string(value)?
    })
}

/// Updates the supplied fields recursively. Arrays replace whole arrays, and explicit nulls remain null.
/// Deserialization must succeed before the caller's object is changed.
pub fn from_json_overwrite<T: Serialize + DeserializeOwned>(
    text: &str,
    target: &mut T,
) -> Result<()> {
    *target = serde_json::from_value(patched_object(text, target)?)?;
    Ok(())
}

fn patched_object<T: Serialize>(text: &str, target: &T) -> Result<Value> {
    let patch: Value = serde_json::from_str(text)?;
    let mut existing = serde_json::to_value(target)?;
    ensure!(
        patch.is_object() && existing.is_object(),
        "Overwrite requires a JSON object"
    );
    fn apply(target: &mut Value, patch: Value) {
        match (target, patch) {
            (Value::Object(fields), Value::Object(updates)) => {
                for (name, value) in updates {
                    if let Some(slot) = fields.get_mut(&name) {
                        apply(slot, value);
                    } else {
                        fields.insert(name, value);
                    }
                }
            }
            (slot, update) => *slot = update,
        }
    }
    apply(&mut existing, patch);
    Ok(existing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    #[test]
    fn char_fields_read_numeric_utf16_units_and_preserve_omitted_defaults() -> Result<()> {
        #[derive(Serialize, Deserialize)]
        struct Save {
            ch: char,
            unit: u16,
        }
        impl Default for Save {
            fn default() -> Self {
                Self { ch: 'A', unit: 65 }
            }
        }
        let mut registry = JsonTypeRegistry::default();
        registry.register::<Save>("Save")?;
        for (text, expected) in [
            (r#"{}"#, 65),
            (r#"{"ch":65537}"#, 1),
            (r#"{"ch":-1}"#, 65535),
            (r#"{"ch":"65"}"#, 65),
            (r#"{"ch":"A"}"#, 0),
            (r#"{"ch":1.75}"#, 1),
            (r#"{"ch":null}"#, 0),
        ] {
            let save = registry
                .from_json(Some(text), TypeId::of::<Save>())?
                .unwrap()
                .downcast::<Save>()
                .unwrap();
            assert_eq!(u32::from(save.ch), expected);
        }
        let save = registry
            .from_json(Some(r#"{"unit":55296}"#), TypeId::of::<Save>())?
            .unwrap()
            .downcast::<Save>()
            .unwrap();
        assert_eq!(save.unit, 0xd800);
        Ok(())
    }
    #[test]
    fn wide_integers_use_the_source_number_representation() -> Result<()> {
        #[derive(Default, Serialize, Deserialize)]
        struct Save {
            signed: i64,
            unsigned: u64,
            narrow: i32,
            double: f64,
        }
        let mut registry = JsonTypeRegistry::default();
        registry.register::<Save>("Save")?;
        for (literal, signed, unsigned, narrow) in [
            ("-1", -1, 4294967295, -1),
            ("-1.75", 4294967295, 4294967295, -1),
            ("18446744073709551615", 0, u64::MAX, 0),
            ("1e30", 0, 0, 0),
            (r#""18446744073709551617""#, 1, 1, 1),
            (r#""4294967297""#, 4294967297, 4294967297, 1),
        ] {
            let text = format!(
                r#"{{"signed":{literal},"unsigned":{literal},"narrow":{literal},"double":"0.123456789012345"}}"#
            );
            let save = registry
                .from_json(Some(&text), TypeId::of::<Save>())?
                .unwrap()
                .downcast::<Save>()
                .unwrap();
            assert_eq!(
                (save.signed, save.unsigned, save.narrow),
                (signed, unsigned, narrow),
                "{literal}"
            );
            assert_eq!(save.double, f64::from(0.12345679_f32));
        }
        Ok(())
    }
    #[test]
    fn enum_fields_keep_unknown_discriminants_and_serialize_as_numbers() -> Result<()> {
        #[derive(Debug, PartialEq)]
        enum Animal {
            None,
            Fox,
        }
        impl TryFrom<i32> for Animal {
            type Error = ();
            fn try_from(raw: i32) -> std::result::Result<Self, ()> {
                match raw {
                    0 => Ok(Self::None),
                    3 => Ok(Self::Fox),
                    _ => Err(()),
                }
            }
        }
        #[derive(Serialize, Deserialize)]
        struct Save {
            kind: JsonEnumValue<Animal>,
        }
        impl Default for Save {
            fn default() -> Self {
                Self {
                    kind: JsonEnumValue::from_raw(3),
                }
            }
        }
        let mut registry = JsonTypeRegistry::default();
        registry.register::<Save>("Save")?;
        for (literal, expected) in [
            ("0", 0),
            ("3", 3),
            ("17", 17),
            (r#""Fox""#, 0),
            (r#""3""#, 3),
            (r#""bad""#, 0),
            ("true", 0),
            ("null", 0),
            ("{}", 0),
        ] {
            let json = format!(r#"{{"kind":{literal}}}"#);
            let save = registry
                .from_json(Some(&json), TypeId::of::<Save>())?
                .unwrap()
                .downcast::<Save>()
                .unwrap();
            assert_eq!(save.kind.raw(), expected);
            assert_eq!(save.kind.known(), Animal::try_from(expected).ok());
            assert_eq!(to_json(&save, false)?, format!(r#"{{"kind":{expected}}}"#));
        }
        Ok(())
    }
    #[test]
    fn omitted_fields_retain_nonfinite_defaults_inside_arrays() -> Result<()> {
        #[derive(Serialize, Deserialize)]
        struct Save {
            samples: Vec<f64>,
            tick: i32,
        }
        impl Default for Save {
            fn default() -> Self {
                Self {
                    samples: vec![f64::NAN, f64::NEG_INFINITY],
                    tick: 0,
                }
            }
        }
        let mut registry = JsonTypeRegistry::default();
        registry.register::<Save>("Save")?;
        let result = registry
            .from_json(Some(r#"{"tick":7}"#), TypeId::of::<Save>())?
            .unwrap()
            .downcast::<Save>()
            .unwrap();
        assert!(result.samples[0].is_nan());
        assert_eq!((result.samples[1], result.tick), (f64::NEG_INFINITY, 7));
        Ok(())
    }
    #[test]
    fn special_numbers_follow_the_destination_field_type() -> Result<()> {
        #[derive(Default, Serialize, Deserialize)]
        struct Sample {
            i: i32,
            u: u32,
            b: bool,
            f: f64,
            s: String,
        }
        let mut registry = JsonTypeRegistry::default();
        registry.register::<Sample>("Sample")?;
        let id = TypeId::of::<Sample>();
        for (literal, spelling) in [
            ("NaN", "nan"),
            ("-NaN", "nan"),
            ("Infinity", "inf"),
            ("Inf", "inf"),
            ("-Infinity", "-inf"),
            ("-Inf", "-inf"),
        ] {
            let text = format!(
                r#"{{"i":{literal},"u":{literal},"b":{literal},"f":{literal},"s":{literal}}}"#
            );
            let result = registry
                .from_json(Some(&text), id)?
                .unwrap()
                .downcast::<Sample>()
                .unwrap();
            assert_eq!(
                (result.i, result.u, result.b, result.s.as_str()),
                (0, 0, false, spelling)
            );
            match spelling {
                "nan" => assert!(result.f.is_nan()),
                "inf" => assert_eq!(result.f, f64::INFINITY),
                _ => assert_eq!(result.f, f64::NEG_INFINITY),
            }
        }
        for literal in ["nan", "+Infinity", "1e9999", "InfX", "NaN 2"] {
            let text = format!(r#"{{"f":{literal}}}"#);
            assert!(registry.from_json(Some(&text), id).is_err());
        }
        let text = r#"{"f":"NaN","s":"quoted \"Infinity\""}"#;
        let result = registry
            .from_json(Some(text), id)?
            .unwrap()
            .downcast::<Sample>()
            .unwrap();
        assert_eq!((result.f, result.s.as_str()), (0.0, r#"quoted "Infinity""#));
        Ok(())
    }
    #[test]
    fn dynamically_selected_save_types_preserve_defaults_and_reject_name_collisions() -> Result<()>
    {
        #[derive(Serialize, Deserialize)]
        struct Settings {
            level: i32,
            name: String,
        }
        impl Default for Settings {
            fn default() -> Self {
                Self {
                    level: 17,
                    name: "default".into(),
                }
            }
        }
        let mut types = JsonTypeRegistry::default();
        types.register::<Settings>("Game.Settings")?;
        types.register::<Settings>("Old.Settings")?;
        assert!(types.register::<String>("Game.Settings").is_err());
        let id = types.type_id("Old.Settings").unwrap();
        assert_eq!(id, TypeId::of::<Settings>());
        for empty in [None, Some("")] {
            assert!(types.from_json(empty, id)?.is_none());
        }
        for invalid in [" ", "null", "[]", "5"] {
            assert!(types.from_json(Some(invalid), id).is_err());
        }
        let save = types
            .from_json(Some(r#"{"name":"fox","extra":3}"#), id)?
            .unwrap()
            .downcast::<Settings>()
            .unwrap();
        assert_eq!((save.level, save.name.as_str()), (17, "fox"));
        let save = types
            .from_json(Some(r#"{"name":1.75,"level":"oops"}"#), id)?
            .unwrap()
            .downcast::<Settings>()
            .unwrap();
        assert_eq!((save.level, save.name.as_str()), (0, "1.750000"));
        Ok(())
    }
    #[derive(Serialize, Deserialize, PartialEq, Debug)]
    struct Save {
        name: String,
        data: ([i32; 2], Option<String>),
        level: u64,
    }
    #[test]
    fn inline_and_array_objects_use_their_own_initializers() -> Result<()> {
        #[derive(Serialize, Deserialize)]
        #[serde(default)]
        struct Child {
            i: i32,
        }
        impl Default for Child {
            fn default() -> Self {
                Self { i: 17 }
            }
        }
        #[derive(Serialize, Deserialize)]
        struct Parent {
            child: Child,
            nums: Vec<i32>,
            records: Vec<Child>,
        }
        impl Default for Parent {
            fn default() -> Self {
                Self {
                    child: Child { i: 42 },
                    nums: vec![17],
                    records: vec![Child { i: 70 }, Child { i: 72 }],
                }
            }
        }
        let mut registry = JsonTypeRegistry::default();
        registry.register::<Parent>("Parent")?;
        for (input, nums, records) in [
            ("true", vec![], vec![70, 72]),
            ("null", vec![], vec![]),
            ("[3,null,{}]", vec![3, 0, 0], vec![17, 17, 17]),
            (r#"[{"i":"23"}]"#, vec![0], vec![23]),
        ] {
            let text = format!(r#"{{"nums":{input},"records":{input},"child":{input}}}"#);
            let value = registry
                .from_json(Some(&text), TypeId::of::<Parent>())?
                .unwrap()
                .downcast::<Parent>()
                .unwrap();
            assert_eq!(value.child.i, 42);
            assert_eq!(value.nums, nums);
            assert_eq!(
                value.records.iter().map(|r| r.i).collect::<Vec<_>>(),
                records
            );
        }
        Ok(())
    }
    #[test]
    fn runtime_fields_convert_nested_scalars_using_the_destination_type() -> Result<()> {
        #[derive(Default, Debug, Serialize, Deserialize, PartialEq)]
        struct Record {
            integer: i32,
            unsigned: u32,
            enabled: bool,
            number: f32,
            label: String,
        }
        #[derive(Default, Serialize, Deserialize)]
        struct Table {
            records: Vec<Record>,
        }
        let mut registry = JsonTypeRegistry::default();
        registry.register::<Table>("Table")?;
        let text = r#"{"records":[{"integer":" -3.4","integer":99,"unsigned":-3,"enabled":256,"number":"2.5xx","label":1.75},{"integer":4294967297,"unsigned":null,"enabled":"true","number":false,"label":{}}],"records":[]}"#;
        let data = registry
            .from_json(Some(text), TypeId::of::<Table>())?
            .unwrap()
            .downcast::<Table>()
            .unwrap();
        assert_eq!(
            data.records,
            [
                Record {
                    integer: -3,
                    unsigned: u32::MAX - 2,
                    enabled: false,
                    number: 2.5,
                    label: "1.750000".into()
                },
                Record {
                    integer: 1,
                    enabled: true,
                    ..Default::default()
                },
            ]
        );
        Ok(())
    }
    #[test]
    fn roundtrip_and_partial_updates_are_atomic() -> Result<()> {
        let mut save = Save {
            name: "Лиса 🦊".into(),
            data: ([2, 4], None),
            level: u64::MAX,
        };
        assert_eq!(from_json::<Save>(&to_json(&save, true)?)?, save);
        from_json_overwrite(r#"{"name":"Нора"}"#, &mut save)?;
        assert_eq!(save.level, u64::MAX);
        assert!(from_json_overwrite(r#"{"name":"bad","level":-7}"#, &mut save).is_err());
        assert_eq!(save.name, "Нора");
        Ok(())
    }
}
