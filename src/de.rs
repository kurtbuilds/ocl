use serde::de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor};
use serde::Deserialize;
use std::fmt;

use crate::model::{Document, Element, Value};

/// Error type for deserialization
#[derive(Debug, Clone)]
pub struct DeError {
    pub message: String,
}

impl std::fmt::Display for DeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for DeError {}

impl DeError {
    fn err<T>(msg: impl Into<String>) -> Result<T, Self> {
        Err(DeError {
            message: msg.into(),
        })
    }

    fn from_msg(msg: impl Into<String>) -> Self {
        DeError {
            message: msg.into(),
        }
    }
}

impl de::Error for DeError {
    fn custom<T: fmt::Display>(msg: T) -> Self {
        DeError {
            message: msg.to_string(),
        }
    }
}

/// Deserialize from an OCL Element
pub fn from_element<'de, T: Deserialize<'de>>(element: &'de Element) -> Result<T, DeError> {
    T::deserialize(ElementDeserializer { element })
}

/// Deserialize from an OCL Document (takes first element)
pub fn from_document<'de, T: Deserialize<'de>>(document: &'de Document) -> Result<T, DeError> {
    if document.elements.is_empty() {
        return DeError::err("Document has no elements");
    }
    from_element(&document.elements[0])
}

/// Deserialize from a Document into a Vec of elements
pub fn from_document_all<'de, T: Deserialize<'de>>(
    document: &'de Document,
) -> Result<Vec<T>, DeError> {
    document
        .elements
        .iter()
        .map(|e| from_element(e))
        .collect()
}

/// Deserializer for an Element
struct ElementDeserializer<'de> {
    element: &'de Element,
}

impl<'de> de::Deserializer<'de> for ElementDeserializer<'de> {
    type Error = DeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_map(visitor)
    }

    fn deserialize_bool<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as bool")
    }

    fn deserialize_i8<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as i8")
    }

    fn deserialize_i16<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as i16")
    }

    fn deserialize_i32<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as i32")
    }

    fn deserialize_i64<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as i64")
    }

    fn deserialize_u8<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as u8")
    }

    fn deserialize_u16<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as u16")
    }

    fn deserialize_u32<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as u32")
    }

    fn deserialize_u64<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as u64")
    }

    fn deserialize_f32<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as f32")
    }

    fn deserialize_f64<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as f64")
    }

    fn deserialize_char<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as char")
    }

    fn deserialize_str<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as str")
    }

    fn deserialize_string<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as string")
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as bytes")
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as byte_buf")
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_some(self)
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_unit()
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_unit()
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_seq<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as seq")
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        _len: usize,
        _visitor: V,
    ) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as tuple")
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _len: usize,
        _visitor: V,
    ) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as tuple struct")
    }

    fn deserialize_map<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_map(ElementMapAccess::new(self.element))
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_map(visitor)
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as enum")
    }

    fn deserialize_identifier<V: Visitor<'de>>(
        self,
        _visitor: V,
    ) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize element as identifier")
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_unit()
    }
}

/// MapAccess for Element - exposes attributes and children as map entries
struct ElementMapAccess<'de> {
    element: &'de Element,
    positional_index: usize,
    attr_index: usize,
    child_index: usize,
    state: MapState,
}

#[derive(Clone, Copy)]
enum MapState {
    Attributes,
    Children,
    Done,
}

impl<'de> ElementMapAccess<'de> {
    fn new(element: &'de Element) -> Self {
        ElementMapAccess {
            element,
            positional_index: 0,
            attr_index: 0,
            child_index: 0,
            state: MapState::Attributes,
        }
    }
}

impl<'de> MapAccess<'de> for ElementMapAccess<'de> {
    type Error = DeError;

    fn next_key_seed<K: DeserializeSeed<'de>>(
        &mut self,
        seed: K,
    ) -> Result<Option<K::Value>, Self::Error> {
        loop {
            match self.state {
                MapState::Attributes => {
                    if self.attr_index < self.element.attributes.len() {
                        let attr = &self.element.attributes[self.attr_index];
                        let key = match &attr.key {
                            Some(k) => k.clone(),
                            None => {
                                // Positional attribute - use index as key
                                let key = format!("_{}", self.positional_index);
                                self.positional_index += 1;
                                key
                            }
                        };
                        return seed
                            .deserialize(de::value::StrDeserializer::new(&key))
                            .map(Some);
                    }
                    self.state = MapState::Children;
                }
                MapState::Children => {
                    if self.child_index < self.element.children.len() {
                        let child = &self.element.children[self.child_index];
                        return seed
                            .deserialize(de::value::StrDeserializer::new(&child.name))
                            .map(Some);
                    }
                    self.state = MapState::Done;
                }
                MapState::Done => return Ok(None),
            }
        }
    }

    fn next_value_seed<V: DeserializeSeed<'de>>(
        &mut self,
        seed: V,
    ) -> Result<V::Value, Self::Error> {
        match self.state {
            MapState::Attributes => {
                let attr = &self.element.attributes[self.attr_index];
                self.attr_index += 1;
                seed.deserialize(ValueDeserializer { value: &attr.value })
            }
            MapState::Children => {
                let child = &self.element.children[self.child_index];
                self.child_index += 1;
                seed.deserialize(ElementDeserializer { element: child })
            }
            MapState::Done => DeError::err("no more entries"),
        }
    }
}

/// Deserializer for Value
struct ValueDeserializer<'de> {
    value: &'de Value,
}

impl<'de> de::Deserializer<'de> for ValueDeserializer<'de> {
    type Error = DeError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.value {
            Value::String(s) => visitor.visit_str(s),
            Value::Ident(s) => visitor.visit_str(s),
            Value::Number(s) => {
                // Try to parse as various number types
                if let Ok(n) = s.parse::<i64>() {
                    visitor.visit_i64(n)
                } else if let Ok(n) = s.parse::<f64>() {
                    visitor.visit_f64(n)
                } else {
                    visitor.visit_str(s)
                }
            }
            Value::Bool(b) => visitor.visit_bool(*b),
            Value::Null => visitor.visit_none(),
            Value::SpecialFloat(sf) => {
                use crate::model::SpecialFloat;
                match sf {
                    SpecialFloat::Inf => visitor.visit_f64(f64::INFINITY),
                    SpecialFloat::NegInf => visitor.visit_f64(f64::NEG_INFINITY),
                    SpecialFloat::NaN => visitor.visit_f64(f64::NAN),
                }
            }
            Value::Array(arr) => visitor.visit_seq(ArraySeqAccess { iter: arr.iter() }),
            Value::Cast { tag: _, value } => visitor.visit_str(value),
            Value::PrefixedString { prefix: _, value } => visitor.visit_str(value),
        }
    }

    fn deserialize_bool<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.value {
            Value::Bool(b) => visitor.visit_bool(*b),
            Value::Ident(s) if s == "true" => visitor.visit_bool(true),
            Value::Ident(s) if s == "false" => visitor.visit_bool(false),
            _ => DeError::err(format!("expected bool, got {:?}", self.value)),
        }
    }

    fn deserialize_i8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_i16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_i32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_i64(visitor)
    }

    fn deserialize_i64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.value {
            Value::Number(s) => {
                let s = s.replace('_', "");
                let n = if s.starts_with("0x") || s.starts_with("0X") {
                    i64::from_str_radix(&s[2..], 16)
                } else if s.starts_with("0o") || s.starts_with("0O") {
                    i64::from_str_radix(&s[2..], 8)
                } else if s.starts_with("0b") || s.starts_with("0B") {
                    i64::from_str_radix(&s[2..], 2)
                } else {
                    s.parse()
                };
                n.map_err(|e| DeError::from_msg(format!("invalid number: {}", e)))
                    .and_then(|n| visitor.visit_i64(n))
            }
            _ => DeError::err(format!("expected number, got {:?}", self.value)),
        }
    }

    fn deserialize_u8<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_u64(visitor)
    }

    fn deserialize_u16<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_u64(visitor)
    }

    fn deserialize_u32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_u64(visitor)
    }

    fn deserialize_u64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.value {
            Value::Number(s) => {
                let s = s.replace('_', "");
                let n = if s.starts_with("0x") || s.starts_with("0X") {
                    u64::from_str_radix(&s[2..], 16)
                } else if s.starts_with("0o") || s.starts_with("0O") {
                    u64::from_str_radix(&s[2..], 8)
                } else if s.starts_with("0b") || s.starts_with("0B") {
                    u64::from_str_radix(&s[2..], 2)
                } else {
                    s.parse()
                };
                n.map_err(|e| DeError::from_msg(format!("invalid number: {}", e)))
                    .and_then(|n| visitor.visit_u64(n))
            }
            _ => DeError::err(format!("expected number, got {:?}", self.value)),
        }
    }

    fn deserialize_f32<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_f64(visitor)
    }

    fn deserialize_f64<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.value {
            Value::Number(s) => {
                let s = s.replace('_', "");
                s.parse::<f64>()
                    .map_err(|e| DeError::from_msg(format!("invalid float: {}", e)))
                    .and_then(|n| visitor.visit_f64(n))
            }
            _ => DeError::err(format!("expected number, got {:?}", self.value)),
        }
    }

    fn deserialize_char<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.value {
            Value::String(s) | Value::Ident(s) => {
                let mut chars = s.chars();
                match (chars.next(), chars.next()) {
                    (Some(c), None) => visitor.visit_char(c),
                    _ => DeError::err("expected single character"),
                }
            }
            _ => DeError::err("expected string for char"),
        }
    }

    fn deserialize_str<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.value {
            Value::String(s) | Value::Ident(s) => visitor.visit_str(s),
            Value::Cast { value, .. } => visitor.visit_str(value),
            _ => DeError::err(format!("expected string, got {:?}", self.value)),
        }
    }

    fn deserialize_string<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        self.deserialize_str(visitor)
    }

    fn deserialize_bytes<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("bytes not supported")
    }

    fn deserialize_byte_buf<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("byte_buf not supported")
    }

    fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_some(self)
    }

    fn deserialize_unit<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        visitor.visit_unit()
    }

    fn deserialize_unit_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_unit()
    }

    fn deserialize_newtype_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_newtype_struct(self)
    }

    fn deserialize_seq<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
        match self.value {
            Value::Array(arr) => visitor.visit_seq(ArraySeqAccess { iter: arr.iter() }),
            _ => DeError::err(format!("expected array, got {:?}", self.value)),
        }
    }

    fn deserialize_tuple<V: Visitor<'de>>(
        self,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_tuple_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _len: usize,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_seq(visitor)
    }

    fn deserialize_map<V: Visitor<'de>>(self, _visitor: V) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize value as map")
    }

    fn deserialize_struct<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _fields: &'static [&'static str],
        _visitor: V,
    ) -> Result<V::Value, Self::Error> {
        DeError::err("cannot deserialize value as struct")
    }

    fn deserialize_enum<V: Visitor<'de>>(
        self,
        _name: &'static str,
        _variants: &'static [&'static str],
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        match self.value {
            Value::String(s) | Value::Ident(s) => {
                visitor.visit_enum(de::value::StrDeserializer::new(s))
            }
            _ => DeError::err("expected string for enum"),
        }
    }

    fn deserialize_identifier<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        self.deserialize_str(visitor)
    }

    fn deserialize_ignored_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, Self::Error> {
        visitor.visit_unit()
    }
}

/// SeqAccess for Array values
struct ArraySeqAccess<'de> {
    iter: std::slice::Iter<'de, Value>,
}

impl<'de> SeqAccess<'de> for ArraySeqAccess<'de> {
    type Error = DeError;

    fn next_element_seed<T: DeserializeSeed<'de>>(
        &mut self,
        seed: T,
    ) -> Result<Option<T::Value>, Self::Error> {
        match self.iter.next() {
            Some(value) => seed.deserialize(ValueDeserializer { value }).map(Some),
            None => Ok(None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    #[test]
    fn test_deserialize_simple_struct() {
        #[derive(Debug, Deserialize, PartialEq)]
        struct Config {
            name: String,
            port: u16,
        }

        let doc = parse(r#"config name="myapp" port=8080"#).unwrap();
        let config: Config = from_element(&doc.elements[0]).unwrap();

        assert_eq!(config.name, "myapp");
        assert_eq!(config.port, 8080);
    }

    #[test]
    fn test_deserialize_with_bool() {
        #[derive(Debug, Deserialize, PartialEq)]
        struct Feature {
            enabled: bool,
            debug: bool,
        }

        let doc = parse("feature enabled=true debug=false").unwrap();
        let feature: Feature = from_element(&doc.elements[0]).unwrap();

        assert!(feature.enabled);
        assert!(!feature.debug);
    }

    #[test]
    fn test_deserialize_with_array() {
        #[derive(Debug, Deserialize, PartialEq)]
        struct Server {
            ports: Vec<u16>,
        }

        let doc = parse("server ports=[80, 443, 8080]").unwrap();
        let server: Server = from_element(&doc.elements[0]).unwrap();

        assert_eq!(server.ports, vec![80, 443, 8080]);
    }

    #[test]
    fn test_deserialize_hex_number() {
        #[derive(Debug, Deserialize, PartialEq)]
        struct Color {
            value: u32,
        }

        let doc = parse("color value=0xFF5500").unwrap();
        let color: Color = from_element(&doc.elements[0]).unwrap();

        assert_eq!(color.value, 0xFF5500);
    }

    #[test]
    fn test_deserialize_optional() {
        #[derive(Debug, Deserialize, PartialEq, Default)]
        struct Config {
            name: String,
            #[serde(default)]
            version: Option<String>,
        }

        let doc = parse(r#"config name="myapp""#).unwrap();
        let config: Config = from_element(&doc.elements[0]).unwrap();

        assert_eq!(config.name, "myapp");
        assert_eq!(config.version, None);
    }
}
