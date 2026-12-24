mod parser;

use std::fmt::Display;

use strum_macros::Display;
use winnow::Parser;

#[cfg(feature = "log")]
use crate::serde::de::log::Log;
use crate::{
    error::Error,
    serde::raw::{leb128_string::Leb128String, ty::class::parser::runtime_class},
};

// C# class.
#[derive(Debug, Clone)]
pub(crate) enum Class {
    Primitive(PrimitiveClass),
    Runtime(RuntimeClass),
}

impl From<PrimitiveClass> for Class {
    fn from(value: PrimitiveClass) -> Self {
        Self::Primitive(value)
    }
}

impl From<RuntimeClass> for Class {
    fn from(value: RuntimeClass) -> Self {
        Self::Runtime(value)
    }
}

impl Display for Class {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Primitive(primitive_class) => write!(f, "{primitive_class}"),
            Self::Runtime(runtime_class) => write!(f, "{runtime_class}"),
        }
    }
}

#[cfg(feature = "log")]
impl Log for Class {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Primitive(primitive_class) => primitive_class.to_bytes(),
            Self::Runtime(runtime_class) => runtime_class.to_bytes(),
        }
    }

    fn to_log(&self) -> String {
        match self {
            Self::Primitive(primitive_class) => primitive_class.to_log(),
            Self::Runtime(runtime_class) => runtime_class.to_log(),
        }
    }
}

impl Class {
    pub(crate) fn primitive(code: u8) -> Result<Self, Error> {
        let class = PrimitiveClass::try_from(code)?;
        Ok(Self::Primitive(class))
    }

    pub(crate) fn runtime(name: Leb128String) -> Result<Self, Error> {
        let class = RuntimeClass::try_parse_full_name(&name)
            .map_err(|_| Error::InvalidRuntimeClass(name.into()))?;
        Ok(Self::Runtime(class))
    }

    pub(crate) fn full_name(&self) -> String {
        match self {
            Self::Primitive(primitive_class) => primitive_class.full_name().into(),
            Self::Runtime(runtime_class) => runtime_class.full_name(),
        }
    }
}

// C# primitive class.
#[derive(Debug, Clone, Copy, Display)]
pub(crate) enum PrimitiveClass {
    //
    // Notice there is no the 0th primitive type.
    //
    #[strum(to_string = "bool")]
    Bool,

    #[strum(to_string = "byte")]
    Byte,

    #[strum(to_string = "char")]
    Char,

    //
    // Notice there is no the 4th primitive type.
    //
    #[strum(to_string = "decimal")]
    Decimal,

    #[strum(to_string = "double")]
    Double,

    #[strum(to_string = "short")]
    Short,

    #[strum(to_string = "int")]
    Int,

    #[strum(to_string = "long")]
    Long,

    #[strum(to_string = "sbyte")]
    SByte,

    #[strum(to_string = "float")]
    Float,

    TimeSpan,

    DateTime,

    #[strum(to_string = "ushort")]
    UShort,

    #[strum(to_string = "uint")]
    UInt,

    #[strum(to_string = "ulong")]
    ULong,

    //
    // The 17th primitive type is null.
    //
    #[strum(to_string = "string")]
    String,
}

impl TryFrom<u8> for PrimitiveClass {
    type Error = Error;

    // From the constructor of BinaryCommon (@06002AE8).
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            1 => Ok(Self::Bool),
            2 => Ok(Self::Byte),
            3 => Ok(Self::Char),
            5 => Ok(Self::Decimal),
            6 => Ok(Self::Double),
            7 => Ok(Self::Short),
            8 => Ok(Self::Int),
            9 => Ok(Self::Long),
            10 => Ok(Self::SByte),
            11 => Ok(Self::Float),
            12 => Ok(Self::TimeSpan),
            13 => Ok(Self::DateTime),
            14 => Ok(Self::UShort),
            15 => Ok(Self::UInt),
            16 => Ok(Self::ULong),
            18 => Ok(Self::String),
            _ => Err(Self::Error::InvalidPrimitiveClass(value)),
        }
    }
}

#[cfg(feature = "log")]
impl Log for PrimitiveClass {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Self::Bool => vec![0x01],
            Self::Byte => vec![0x02],
            Self::Char => vec![0x03],
            Self::Decimal => vec![0x05],
            Self::Double => vec![0x06],
            Self::Short => vec![0x07],
            Self::Int => vec![0x08],
            Self::Long => vec![0x09],
            Self::SByte => vec![0x0A],
            Self::Float => vec![0x0B],
            Self::TimeSpan => vec![0x0C],
            Self::DateTime => vec![0x0D],
            Self::UShort => vec![0x0E],
            Self::UInt => vec![0x0F],
            Self::ULong => vec![0x10],
            Self::String => vec![0x12],
        }
    }

    fn to_log(&self) -> String {
        self.to_string()
    }
}

impl PrimitiveClass {
    pub(crate) fn full_name(&self) -> &'static str {
        match self {
            Self::Bool => {
                "System.Boolean, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::Byte => {
                "System.Byte, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::Char => {
                "System.Char, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::Decimal => {
                "System.Decimal, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::Double => {
                "System.Double, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::Short => {
                "System.Int16, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::Int => {
                "System.Int32, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::Long => {
                "System.Int64, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::SByte => {
                "System.SByte, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::Float => {
                "System.Single, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::TimeSpan => {
                "System.TimeSpan, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::DateTime => {
                "System.DateTime, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::UShort => {
                "System.UInt16, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::UInt => {
                "System.UInt32, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::ULong => {
                "System.UInt64, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
            Self::String => {
                "System.String, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089"
            }
        }
    }

    pub(crate) fn array(&self) -> RuntimeClass {
        RuntimeClass::Array(Box::new(Class::Primitive(self.clone())))
    }
}

// C# runtime class.
#[derive(Debug, Clone)]
pub(crate) enum RuntimeClass {
    Object,
    Dictionary(Box<Class>, Box<Class>),
    GenericEqualityComparer(Box<Class>),
    KeyValuePair(Box<Class>, Box<Class>),
    List(Box<Class>),
    Array(Box<Class>),
}

impl Display for RuntimeClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Object => write!(f, "object"),
            Self::Dictionary(key, value) => write!(f, "Dictionary<{key}, {value}>"),
            Self::GenericEqualityComparer(class) => write!(f, "GenericEqualityComparer<{class}>"),
            Self::KeyValuePair(key, value) => write!(f, "KeyValuePair<{key}, {value}>"),
            Self::List(class) => write!(f, "List<{class}>"),
            Self::Array(class) => write!(f, "{class}[]"),
        }
    }
}

#[cfg(feature = "log")]
impl Log for RuntimeClass {
    fn to_bytes(&self) -> Vec<u8> {
        self.full_name().into_bytes()
    }

    fn to_log(&self) -> String {
        self.to_string()
    }
}

impl RuntimeClass {
    fn full_name(&self) -> String {
        match self {
            Self::Object => String::from("System.Object"),
            Self::Dictionary(key, value) => {
                let key = key.full_name();
                let value = value.full_name();
                format!("System.Collections.Generic.Dictionary`2[[{key}],[{value}]]")
            }
            Self::GenericEqualityComparer(class) => {
                let class = class.full_name();
                format!("System.Collections.Generic.GenericEqualityComparer`1[[{class}]]")
            }
            Self::KeyValuePair(key, value) => {
                let key = key.full_name();
                let value = value.full_name();
                format!("System.Collections.Generic.KeyValuePair`2[[{key}],[{value}]]")
            }
            Self::List(class) => {
                let class = class.full_name();
                format!("System.Collections.Generic.List`1[[{class}]]")
            }
            Self::Array(class) => {
                let class = class.full_name();
                format!("{class}[]")
            }
        }
    }

    fn try_parse_full_name(full_name: &Leb128String) -> Result<Self, Error> {
        let full_name = String::from(full_name.clone());
        match runtime_class.parse(&full_name) {
            Ok(class) => Ok(class),
            Err(_) => Err(Error::InvalidRuntimeClass(full_name)),
        }
    }
}
