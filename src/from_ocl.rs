use crate::model::{Element, Value};
use std::fmt;

/// Error type for FromOcl deserialization
#[derive(Debug, Clone)]
pub struct FromOclError {
    pub message: String,
}

impl fmt::Display for FromOclError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for FromOclError {}

impl FromOclError {
    pub fn missing_positional(index: usize) -> Self {
        FromOclError {
            message: format!("missing positional attribute at index {}", index),
        }
    }

    pub fn missing_attribute(name: &str) -> Self {
        FromOclError {
            message: format!("missing attribute: {}", name),
        }
    }

    pub fn missing_child(name: &str) -> Self {
        FromOclError {
            message: format!("missing child element: {}", name),
        }
    }

    pub fn type_mismatch(expected: &str, got: &Value) -> Self {
        FromOclError {
            message: format!("type mismatch: expected {}, got {:?}", expected, got),
        }
    }

    pub fn invalid_value(msg: impl Into<String>) -> Self {
        FromOclError {
            message: msg.into(),
        }
    }
}

/// Trait for types that can be deserialized from an OCL Element
pub trait FromOcl: Sized {
    fn from_element(element: &Element) -> Result<Self, FromOclError>;
}

/// Trait for types that can be deserialized from an OCL Value
pub trait FromOclValue: Sized {
    fn from_value(value: &Value) -> Result<Self, FromOclError>;
}

// Implement FromOclValue for primitive types

impl FromOclValue for String {
    fn from_value(value: &Value) -> Result<Self, FromOclError> {
        match value {
            Value::String(s) | Value::Ident(s) => Ok(s.clone()),
            Value::Cast { value, .. } => Ok(value.clone()),
            _ => Err(FromOclError::type_mismatch("string", value)),
        }
    }
}

impl FromOclValue for bool {
    fn from_value(value: &Value) -> Result<Self, FromOclError> {
        match value {
            Value::Bool(b) => Ok(*b),
            Value::Ident(s) if s == "true" => Ok(true),
            Value::Ident(s) if s == "false" => Ok(false),
            _ => Err(FromOclError::type_mismatch("bool", value)),
        }
    }
}

macro_rules! impl_from_ocl_value_for_int {
    ($($ty:ty),*) => {
        $(
            impl FromOclValue for $ty {
                fn from_value(value: &Value) -> Result<Self, FromOclError> {
                    match value {
                        Value::Number(s) => {
                            let s = s.replace('_', "");
                            let n = if s.starts_with("0x") || s.starts_with("0X") {
                                <$ty>::from_str_radix(&s[2..], 16)
                            } else if s.starts_with("0o") || s.starts_with("0O") {
                                <$ty>::from_str_radix(&s[2..], 8)
                            } else if s.starts_with("0b") || s.starts_with("0B") {
                                <$ty>::from_str_radix(&s[2..], 2)
                            } else {
                                s.parse()
                            };
                            n.map_err(|e| FromOclError::invalid_value(format!("invalid number: {}", e)))
                        }
                        _ => Err(FromOclError::type_mismatch("number", value)),
                    }
                }
            }
        )*
    };
}

impl_from_ocl_value_for_int!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);

macro_rules! impl_from_ocl_value_for_float {
    ($($ty:ty),*) => {
        $(
            impl FromOclValue for $ty {
                fn from_value(value: &Value) -> Result<Self, FromOclError> {
                    match value {
                        Value::Number(s) => {
                            let s = s.replace('_', "");
                            s.parse()
                                .map_err(|e| FromOclError::invalid_value(format!("invalid float: {}", e)))
                        }
                        _ => Err(FromOclError::type_mismatch("float", value)),
                    }
                }
            }
        )*
    };
}

impl_from_ocl_value_for_float!(f32, f64);

impl<T: FromOclValue> FromOclValue for Vec<T> {
    fn from_value(value: &Value) -> Result<Self, FromOclError> {
        match value {
            Value::Array(arr) => arr.iter().map(T::from_value).collect(),
            _ => Err(FromOclError::type_mismatch("array", value)),
        }
    }
}

impl<T: FromOclValue> FromOclValue for Option<T> {
    fn from_value(value: &Value) -> Result<Self, FromOclError> {
        Ok(Some(T::from_value(value)?))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse;

    #[test]
    fn test_element_positional_attr() {
        let doc = parse(r#"foo "bar" "baz" key="value""#).unwrap();
        let elem = &doc.elements[0];

        assert_eq!(
            elem.positional_attr(0),
            Some(&Value::String("bar".to_string()))
        );
        assert_eq!(
            elem.positional_attr(1),
            Some(&Value::String("baz".to_string()))
        );
        assert_eq!(elem.positional_attr(2), None);
    }

    #[test]
    fn test_element_named_attr() {
        let doc = parse(r#"foo "bar" key="value" num=42"#).unwrap();
        let elem = &doc.elements[0];

        assert_eq!(
            elem.named_attr("key"),
            Some(&Value::String("value".to_string()))
        );
        assert_eq!(
            elem.named_attr("num"),
            Some(&Value::Number("42".to_string()))
        );
        assert_eq!(elem.named_attr("missing"), None);
    }

    #[test]
    fn test_from_ocl_value_string() {
        let val = Value::String("hello".to_string());
        assert_eq!(String::from_value(&val).unwrap(), "hello");

        let val = Value::Ident("world".to_string());
        assert_eq!(String::from_value(&val).unwrap(), "world");
    }

    #[test]
    fn test_from_ocl_value_bool() {
        let val = Value::Bool(true);
        assert!(bool::from_value(&val).unwrap());

        let val = Value::Bool(false);
        assert!(!bool::from_value(&val).unwrap());
    }

    #[test]
    fn test_from_ocl_value_number() {
        let val = Value::Number("42".to_string());
        assert_eq!(i32::from_value(&val).unwrap(), 42);

        let val = Value::Number("0xFF".to_string());
        assert_eq!(u8::from_value(&val).unwrap(), 255);

        let val = Value::Number("0o755".to_string());
        assert_eq!(u32::from_value(&val).unwrap(), 493);

        let val = Value::Number("0b1010".to_string());
        assert_eq!(u8::from_value(&val).unwrap(), 10);
    }

    #[test]
    fn test_from_ocl_value_vec() {
        let val = Value::Array(vec![
            Value::Number("1".to_string()),
            Value::Number("2".to_string()),
            Value::Number("3".to_string()),
        ]);
        assert_eq!(Vec::<i32>::from_value(&val).unwrap(), vec![1, 2, 3]);
    }
}
