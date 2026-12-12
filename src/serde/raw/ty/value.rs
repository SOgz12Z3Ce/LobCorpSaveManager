#[cfg(feature = "log")]
use crate::serde::de::log::Log;
use crate::serde::raw::{element::Element, id::Id, leb128_string::Leb128String};

#[allow(unused)] // TODO: It will be used someday.
#[derive(Debug)]
pub enum Value {
    Int(i32),
    Bool(bool),
    Float(f32),
    ObjectReference(Id),
    RuntimeObject(Element),
    String(Leb128String),
}

impl From<i32> for Value {
    fn from(value: i32) -> Self {
        Self::Int(value)
    }
}

impl From<bool> for Value {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<f32> for Value {
    fn from(value: f32) -> Self {
        Self::Float(value)
    }
}

impl From<Id> for Value {
    fn from(value: Id) -> Self {
        Self::ObjectReference(value)
    }
}

impl From<Element> for Value {
    fn from(value: Element) -> Self {
        Self::RuntimeObject(value)
    }
}

impl From<Leb128String> for Value {
    fn from(value: Leb128String) -> Self {
        Self::String(value)
    }
}

#[cfg(feature = "log")]
impl Log for Value {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Value::Int(value) => value.to_le_bytes().to_vec(),
            Value::Bool(value) => {
                if *value {
                    vec![0x01]
                } else {
                    vec![0x00]
                }
            }
            Value::Float(value) => value.to_le_bytes().to_vec(),
            Value::ObjectReference(id) => id.to_bytes(),
            Value::RuntimeObject(_runtime_object) => todo!(),
            Value::String(leb128_string) => leb128_string.to_bytes(),
        }
    }

    fn to_log(&self) -> String {
        match self {
            Value::Int(value) => value.to_string(),
            Value::Bool(value) => value.to_string(),
            Value::Float(value) => value.to_string(),
            Value::ObjectReference(id) => id.to_log(),
            Value::RuntimeObject(_runtime_object) => todo!(),
            Value::String(leb128_string) => leb128_string.to_log(),
        }
    }
}
