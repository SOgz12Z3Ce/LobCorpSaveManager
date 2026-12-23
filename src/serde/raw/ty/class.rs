use strum_macros::Display;

#[cfg(feature = "log")]
use crate::serde::de::log::Log;
use crate::{error::Error, serde::raw::leb128_string::Leb128String};

// C# class.
#[allow(unused)] // TODO: It will be used someday.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Class {
    Primitive(PrimitiveClass),
    Runtime(RuntimeClass),
}

impl Class {
    pub(crate) fn primitive(code: u8) -> Result<Self, Error> {
        let class = PrimitiveClass::try_from(code)?;
        Ok(Self::Primitive(class))
    }

    pub(crate) fn runtime(name: Leb128String) -> Result<Self, Error> {
        let class = RuntimeClass::try_from_full_name(&name)
            .map_err(|_| Error::InvalidRuntimeClass(name.into()))?;
        Ok(Self::Runtime(class))
    }
}

#[cfg(feature = "log")]
impl Log for Class {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            Class::Primitive(primitive_class) => primitive_class.to_bytes(),
            Class::Runtime(runtime_class) => runtime_class.to_bytes(),
        }
    }

    fn to_log(&self) -> String {
        match self {
            Class::Primitive(primitive_class) => primitive_class.to_log(),
            Class::Runtime(runtime_class) => runtime_class.to_log(),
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

    /// However, BinaryCommon..cctor() @06002AE8 shows that this is NOT null
    /// type. Instead, this is a null literal member in an array of Type.
    ///
    /// If this type is actually used, it will crash.
    #[strum(to_string = "null")]
    Null,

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
            17 => Ok(Self::Null),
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
            Self::Null => vec![0x11],
            Self::String => vec![0x12],
        }
    }

    fn to_log(&self) -> String {
        self.to_string()
    }
}

impl PrimitiveClass {
    pub(crate) fn full_name(&self) -> Result<&'static str, Error> {
        match self {
            PrimitiveClass::Bool => Ok("System.Boolean"),
            PrimitiveClass::Byte => Ok("System.Byte"),
            PrimitiveClass::Char => Ok("System.Char"),
            PrimitiveClass::Decimal => Ok("System.Decimal"),
            PrimitiveClass::Double => Ok("System.Double"),
            PrimitiveClass::Short => Ok("System.Int16"),
            PrimitiveClass::Int => Ok("System.Int32"),
            PrimitiveClass::Long => Ok("System.Int64"),
            PrimitiveClass::SByte => Ok("System.SByte"),
            PrimitiveClass::Float => Ok("System.Single"),
            PrimitiveClass::TimeSpan => Ok("System.TimeSpan"),
            PrimitiveClass::DateTime => Ok("System.DateTime"),
            PrimitiveClass::UShort => Ok("System.UInt16"),
            PrimitiveClass::UInt => Ok("System.UInt32"),
            PrimitiveClass::ULong => Ok("System.UInt64"),
            PrimitiveClass::Null => Err(Error::NoFullNameForNull),
            PrimitiveClass::String => Ok("System.String"),
        }
    }
}

// C# runtime class.
#[derive(Debug, Clone, Copy, Display)]
pub(crate) enum RuntimeClass {
    #[strum(to_string = "object")]
    Object,

    #[strum(to_string = "Dictionary<string, object>")]
    StringObjectDictinoary,

    #[strum(to_string = "GenericEqualityComparer<string>")]
    StringGenericEqualityComparer,

    #[strum(to_string = "KeyValuePair<string, object>")]
    StringObjectKeyValuePair,

    #[strum(to_string = "KeyValuePair<string, object>[]")]
    StringObjectKeyValuePairArray,

    #[strum(to_string = "Dictionary<long, Dictionary<string, object>>")]
    LongStringObjectDictionaryDictionary,

    #[strum(to_string = "GenericEqualityComparer<long>")]
    LongGenericEqualityComparer,

    #[strum(to_string = "KeyValuePair<long, Dictionary<string, object>>")]
    LongStringObjectDictionaryKeyValuePair,

    #[strum(to_string = "KeyValuePair<long, Dictionary<string, object>>[]")]
    LongStringObjectDictionaryKeyValuePairArray,

    #[strum(to_string = "List<long>")]
    LongList,

    #[strum(to_string = "long[]")]
    LongArray,
}

impl RuntimeClass {
    const ALL: [Self; 11] = [
        Self::Object,
        Self::StringObjectDictinoary,
        Self::StringGenericEqualityComparer,
        Self::StringObjectKeyValuePairArray,
        Self::StringObjectKeyValuePair,
        Self::LongStringObjectDictionaryDictionary,
        Self::LongGenericEqualityComparer,
        Self::LongStringObjectDictionaryKeyValuePair,
        Self::LongStringObjectDictionaryKeyValuePairArray,
        Self::LongList,
        Self::LongArray,
    ];

    fn full_name(&self) -> Leb128String {
        let name = match self {
            Self::Object => {
                // TODO: We don't know the assembly qualified name of object.
                ""
            }
            Self::StringObjectDictinoary => {
                "System.Collections.Generic.Dictionary`2[[System.String, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089],[System.Object, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]]"
            }
            Self::StringGenericEqualityComparer => {
                "System.Collections.Generic.GenericEqualityComparer`1[[System.String, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]]"
            }
            Self::StringObjectKeyValuePair => {
                "System.Collections.Generic.KeyValuePair`2[[System.String, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089],[System.Object, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]]"
            }
            Self::StringObjectKeyValuePairArray => {
                "System.Collections.Generic.KeyValuePair`2[[System.String, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089],[System.Object, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]][]"
            }
            Self::LongStringObjectDictionaryDictionary => {
                "System.Collections.Generic.Dictionary`2[[System.Int64, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089],[System.Collections.Generic.Dictionary`2[[System.String, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089],[System.Object, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]], mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]]"
            }
            Self::LongGenericEqualityComparer => {
                "System.Collections.Generic.GenericEqualityComparer`1[[System.Int64, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]]"
            }
            Self::LongStringObjectDictionaryKeyValuePair => {
                "System.Collections.Generic.KeyValuePair`2[[System.Int64, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089],[System.Collections.Generic.Dictionary`2[[System.String, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089],[System.Object, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]], mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]]"
            }
            Self::LongStringObjectDictionaryKeyValuePairArray => {
                "System.Collections.Generic.KeyValuePair`2[[System.Int64, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089],[System.Collections.Generic.Dictionary`2[[System.String, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089],[System.Object, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]], mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]][]"
            }
            Self::LongList => {
                "System.Collections.Generic.List`1[[System.Int64, mscorlib, Version=2.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089]]"
            }
            Self::LongArray => "System.Int64[]",
        };
        Leb128String::from(name)
    }

    fn try_from_full_name(full_name: &Leb128String) -> Result<Self, Error> {
        for class in Self::ALL {
            if class.full_name() == *full_name {
                return Ok(class);
            }
        }
        Err(Error::InvalidRuntimeClass(full_name.clone().into()))
    }
}

#[cfg(feature = "log")]
impl Log for RuntimeClass {
    fn to_bytes(&self) -> Vec<u8> {
        self.full_name().to_bytes()
    }

    fn to_log(&self) -> String {
        self.to_string()
    }
}
