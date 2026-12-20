//! Parse the JSON dialect accepted by the runtime-typed scene/save-data reader.
use super::field::Field;
use anyhow::{Result, ensure};
use std::collections::BTreeMap;

pub(super) fn parse(text: &str) -> Result<Field> {
    let mut reader = Reader(text);
    let value = reader.value(0)?;
    ensure!(reader.peek().is_none(), "Unexpected data after JSON value");
    Ok(value)
}

struct Reader<'a>(&'a str);

impl Reader<'_> {
    fn peek(&mut self) -> Option<u8> {
        self.0 = self.0.trim_start_matches([' ', '\n', '\r', '\t']);
        self.0.as_bytes().first().copied()
    }

    fn take(&mut self, byte: u8) -> bool {
        if self.peek() == Some(byte) {
            self.0 = &self.0[1..];
            true
        } else {
            false
        }
    }

    fn string(&mut self) -> Result<String> {
        ensure!(self.peek() == Some(b'"'), "Expected a JSON string");
        let mut stream = serde_json::Deserializer::from_str(self.0).into_iter::<String>();
        let text = stream.next().expect("nonempty quoted input")?;
        self.0 = &self.0[stream.byte_offset()..];
        Ok(text)
    }

    fn value(&mut self, depth: usize) -> Result<Field> {
        ensure!(depth < 128, "JSON nesting limit exceeded");
        match self.peek() {
            Some(b'{') => {
                self.0 = &self.0[1..];
                let mut fields = BTreeMap::new();
                if !self.take(b'}') {
                    loop {
                        let key = self.string()?;
                        ensure!(self.take(b':'), "Expected colon after key");
                        let value = self.value(depth + 1)?;
                        fields.entry(key).or_insert(value);
                        if self.take(b'}') {
                            break;
                        }
                        ensure!(self.take(b','), "Expected comma between fields");
                    }
                }
                Ok(Field::Object(fields))
            }
            Some(b'[') => {
                self.0 = &self.0[1..];
                let mut items = Vec::new();
                if !self.take(b']') {
                    loop {
                        items.push(self.value(depth + 1)?);
                        if self.take(b']') {
                            break;
                        }
                        ensure!(self.take(b','), "Expected comma between elements");
                    }
                }
                Ok(Field::Array(items))
            }
            Some(b'"') => Ok(Field::Scalar(self.string()?.into())),
            _ => {
                let end = self
                    .0
                    .find([' ', '\n', '\r', '\t', ',', '}', ']'])
                    .unwrap_or(self.0.len());
                let (token, rest) = self.0.split_at(end);
                self.0 = rest;
                Ok(match token {
                    "NaN" | "-NaN" => Field::NonFinite(f64::NAN),
                    "Inf" | "Infinity" => Field::NonFinite(f64::INFINITY),
                    "-Inf" | "-Infinity" => Field::NonFinite(f64::NEG_INFINITY),
                    _ => Field::Scalar(serde_json::from_str(token)?),
                })
            }
        }
    }
}
