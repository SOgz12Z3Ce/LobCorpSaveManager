pub(crate) mod class;
pub(crate) mod value;

use strum_macros::Display;

use crate::error::Error;
#[cfg(feature = "log")]
use crate::serde::de::log::Log;

// TypeTag @0200045D
#[derive(Debug, Clone, Copy, Display)]
pub(crate) enum TypeKind {
    PrimitiveType,
    String,
    ObjectType,
    RuntimeType,
    GenericType,
    ArrayOfObject,
    ArrayOfString,
    ArrayOfPrimitiveType,
}

impl TryFrom<u8> for TypeKind {
    type Error = Error;

    // From the constructor of BinaryCommon (@06002AE8).
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::PrimitiveType),
            1 => Ok(Self::String),
            2 => Ok(Self::ObjectType),
            3 => Ok(Self::RuntimeType),
            4 => Ok(Self::GenericType),
            5 => Ok(Self::ArrayOfObject),
            6 => Ok(Self::ArrayOfString),
            7 => Ok(Self::ArrayOfPrimitiveType),
            _ => Err(Self::Error::InvalidFieldKind(value)),
        }
    }
}

#[cfg(feature = "log")]
impl Log for TypeKind {
    fn to_bytes(&self) -> Vec<u8> {
        match self {
            TypeKind::PrimitiveType => vec![0x00],
            TypeKind::String => vec![0x01],
            TypeKind::ObjectType => vec![0x02],
            TypeKind::RuntimeType => vec![0x03],
            TypeKind::GenericType => vec![0x04],
            TypeKind::ArrayOfObject => vec![0x05],
            TypeKind::ArrayOfString => vec![0x06],
            TypeKind::ArrayOfPrimitiveType => vec![0x07],
        }
    }

    fn to_log(&self) -> String {
        self.to_string()
    }
}
