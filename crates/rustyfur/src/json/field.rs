//! Field-directed primitive conversions used by the runtime-typed JSON reader.
use serde::de::{
    Deserializer, IntoDeserializer, Visitor,
    value::{MapDeserializer, SeqDeserializer},
};
use serde_json::{Error, Value};

pub(super) enum Field {
    Scalar(Value),
    DefaultChar(char),
    NonFinite(f64),
    Object(std::collections::BTreeMap<String, Field>),
    Array(Vec<Field>),
}

impl From<Value> for Field {
    fn from(value: Value) -> Self {
        match value {
            Value::Object(map) => {
                Self::Object(map.into_iter().map(|(k, v)| (k, v.into())).collect())
            }
            Value::Array(items) => Self::Array(items.into_iter().map(Self::from).collect()),
            v => Self::Scalar(v),
        }
    }
}

impl Field {
    /// Keep IEEE float defaults until the destination type reads them. Converting
    /// the entire defaults object to serde_json::Value would turn them into null.
    pub(super) fn from_default(value: serde_value::Value) -> Result<Self, Error> {
        use serde_value::Value as V;
        match value {
            V::Char(ch) => Ok(Self::DefaultChar(ch)),
            V::F32(f) if !f.is_finite() => Ok(Self::NonFinite(f64::from(f))),
            V::F64(f) if !f.is_finite() => Ok(Self::NonFinite(f)),
            V::Option(Some(inner)) | V::Newtype(inner) => Self::from_default(*inner),
            V::Seq(items) => Ok(Self::Array(
                items
                    .into_iter()
                    .map(Self::from_default)
                    .collect::<Result<_, _>>()?,
            )),
            V::Map(entries) => {
                let mut fields = std::collections::BTreeMap::new();
                for (key, v) in entries {
                    let name = match key {
                        V::String(name) => name,
                        other => {
                            // Delegate JSON's supported key types and their spelling to Serde.
                            let one = std::collections::BTreeMap::from([(other, ())]);
                            let encoded: std::collections::BTreeMap<String, ()> =
                                serde_json::from_value(serde_json::to_value(one)?)?;
                            encoded.into_keys().next().expect("single map key")
                        }
                    };
                    fields.insert(name, Self::from_default(v)?);
                }
                Ok(Self::Object(fields))
            }
            v => Ok(serde_json::to_value(v)?.into()),
        }
    }

    pub(super) fn apply(&mut self, patch: Field) {
        match (self, patch) {
            (Self::Object(fields), Self::Object(updates)) => {
                for (key, value) in updates {
                    match fields.entry(key) {
                        std::collections::btree_map::Entry::Occupied(mut entry) => {
                            entry.get_mut().apply(value)
                        }
                        std::collections::btree_map::Entry::Vacant(entry) => {
                            entry.insert(value);
                        }
                    }
                }
            }
            (Self::Object(_), _) => {}
            (Self::Array(items), v) if !matches!(v, Self::Array(_)) => {
                if matches!(v, Self::Scalar(Value::Null))
                    || !matches!(items.first(), Some(Self::Object(_)))
                {
                    items.clear();
                }
            }
            (slot, update) => *slot = update,
        }
    }
}
impl<'de> IntoDeserializer<'de, Error> for Field {
    type Deserializer = Self;
    fn into_deserializer(self) -> Self {
        self
    }
}

impl Field {
    fn integer(&self) -> u64 {
        match self {
            Self::Scalar(Value::Number(n)) => {
                // Narrow destinations and the fallback for wide fields pass through
                // a 32-bit unsigned result, even for floating-point JSON numbers.
                let f = n.as_f64().unwrap_or_default();
                if (-9223372036854775808.0..9223372036854775808.0).contains(&f) {
                    u64::from(f as i64 as u32)
                } else {
                    0
                }
            }
            Self::Scalar(Value::String(s)) => {
                let s = s.trim_ascii_start();
                let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
                let magnitude = digits
                    .bytes()
                    .take_while(u8::is_ascii_digit)
                    .fold(0u64, |v, d| {
                        v.wrapping_mul(10).wrapping_add(u64::from(d - b'0'))
                    });
                if s.starts_with('-') {
                    magnitude.wrapping_neg()
                } else {
                    magnitude
                }
            }
            _ => 0,
        }
    }

    fn float(&self) -> f64 {
        match self {
            Self::NonFinite(n) => *n,
            Self::Scalar(Value::Number(n)) => n.as_f64().unwrap_or_default(),
            Self::Scalar(Value::String(s)) => {
                let digits = s.strip_prefix(['+', '-']).unwrap_or(s);
                let before = digits.bytes().take_while(u8::is_ascii_digit).count();
                let rest = &digits[before..];
                let fraction = rest
                    .strip_prefix('.')
                    .map_or(0, |f| 1 + f.bytes().take_while(u8::is_ascii_digit).count());
                f64::from(
                    s[..s.len() - digits.len() + before + fraction]
                        .parse::<f32>()
                        .unwrap_or_default(),
                )
            }
            _ => 0.0,
        }
    }
}

macro_rules! integer_fields {
    ($($method:ident => $visit:ident($ty:ty)),* $(,)?) => {$(
        fn $method<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
            visitor.$visit(self.integer() as $ty)
        }
    )*};
}

impl<'de> Deserializer<'de> for Field {
    type Error = Error;
    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        match self {
            Self::Array(values) => visitor.visit_seq(SeqDeserializer::new(values.into_iter())),
            Self::Object(values) => visitor.visit_map(MapDeserializer::new(values.into_iter())),
            Self::Scalar(v) => v.deserialize_any(visitor),
            Self::DefaultChar(ch) => visitor.visit_char(ch),
            Self::NonFinite(v) => visitor.visit_f64(v),
        }
    }
    integer_fields!(
        deserialize_i8 => visit_i8(i8), deserialize_i16 => visit_i16(i16),
        deserialize_i32 => visit_i32(i32),
        deserialize_u8 => visit_u8(u8), deserialize_u16 => visit_u16(u16),
        deserialize_u32 => visit_u32(u32),
    );
    fn deserialize_i64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let value = match &self {
            Self::Scalar(Value::Number(n)) => n.as_i64().unwrap_or_else(|| self.integer() as i64),
            _ => self.integer() as i64,
        };
        visitor.visit_i64(value)
    }
    fn deserialize_u64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let value = match &self {
            Self::Scalar(Value::Number(n)) => n.as_u64().unwrap_or_else(|| self.integer()),
            _ => self.integer(),
        };
        visitor.visit_u64(value)
    }
    fn deserialize_f32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_f32(self.float() as f32)
    }
    fn deserialize_f64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_f64(self.float())
    }
    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_bool(match &self {
            Self::Scalar(Value::Bool(v)) => *v,
            Self::Scalar(Value::String(s)) if s.eq_ignore_ascii_case("true") => true,
            _ => self.integer() as u8 != 0,
        })
    }
    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        visitor.visit_string(match self {
            Self::NonFinite(n) => if n.is_nan() {
                "nan"
            } else if n.is_sign_negative() {
                "-inf"
            } else {
                "inf"
            }
            .into(),
            Self::Scalar(Value::String(s)) => s,
            Self::Scalar(Value::Bool(v)) => v.to_string(),
            Self::Scalar(Value::Number(n)) if n.is_f64() => format!("{:.6}", n.as_f64().unwrap()),
            Self::Scalar(Value::Number(n)) => n.to_string(),
            _ => String::new(),
        })
    }
    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        self.deserialize_string(visitor)
    }
    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        let ch = match self {
            Self::DefaultChar(ch) => ch,
            _ => char::from_u32(u32::from(self.integer() as u16)).ok_or_else(|| {
                <Error as serde::de::Error>::custom("Use u16 for a UTF-16 surrogate code unit")
            })?,
        };
        visitor.visit_char(ch)
    }
    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Error> {
        if matches!(self, Self::Scalar(Value::Null)) {
            visitor.visit_none()
        } else {
            visitor.visit_some(self)
        }
    }
    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        visitor: V,
    ) -> Result<V::Value, Error> {
        visitor.visit_newtype_struct(self)
    }
    fn deserialize_enum<V: Visitor<'de>>(
        self,
        name: &'static str,
        variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        match self {
            Self::Scalar(v) => v.deserialize_enum(name, variants, visitor),
            Self::Object(map) if map.len() == 1 => {
                let access = MapDeserializer::<_, Error>::new(map.into_iter());
                serde::de::value::MapAccessDeserializer::new(access)
                    .deserialize_enum(name, variants, visitor)
            }
            _ => Err(serde::de::Error::custom("Expected enum variant")),
        }
    }
    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _: &'static str,
        _: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Error> {
        if matches!(self, Self::Object(_)) {
            self.deserialize_any(visitor)
        } else {
            Field::Object(Default::default()).deserialize_any(visitor)
        }
    }
    serde::forward_to_deserialize_any! { bytes byte_buf unit unit_struct seq tuple tuple_struct map identifier ignored_any }
}
