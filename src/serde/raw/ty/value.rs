#[cfg(feature = "log")]
use crate::serde::de::log::Log;
use crate::serde::raw::element::Element;

#[allow(unused)] // TODO: It will be used someday.
#[derive(Debug)]
pub enum Value {
    Bool(bool),
    Int(i32),
    Long(i64),
    Float(f32),
    RuntimeObject(Element),
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<i32> for Value {
    fn from(value: i32) -> Self {
        Self::Int(value)
    }
}

impl From<i64> for Value {
    fn from(value: i64) -> Self {
        Self::Long(value)
    }
}

impl From<f32> for Value {
    fn from(value: f32) -> Self {
        Self::Float(value)
    }
}

impl From<Element> for Value {
    fn from(value: Element) -> Self {
        Self::RuntimeObject(value)
    }
}

#[cfg(feature = "log")]
impl Log for Value {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Value::Bool(value) => {
                if *value {
                    vec![0x01]
                } else {
                    vec![0x00]
                }
            }
            Value::Int(value) => value.to_le_bytes().to_vec(),
            Value::Long(value) => value.to_le_bytes().to_vec(),
            Value::Float(value) => value.to_le_bytes().to_vec(),
            Value::RuntimeObject(_runtime_object) => todo!(),
        }
    }

    fn to_log(&self) -> String {
        match self {
            Value::Bool(value) => value.to_string(),
            Value::Int(value) => value.to_string(),
            Value::Long(value) => value.to_string(),
            Value::Float(value) => value.to_string(),
            Value::RuntimeObject(_runtime_object) => todo!(),
        }
    }
}
