#[cfg(feature = "log")]
use crate::serde::de::log::Log;

#[derive(Debug, Clone, Copy)]
pub(crate) struct U8Size(u8);

impl From<u8> for U8Size {
    fn from(value: u8) -> Self {
        Self(value)
    }
}

impl From<U8Size> for usize {
    fn from(value: U8Size) -> Self {
        value.0.into()
    }
}

#[cfg(feature = "log")]
impl Log for U8Size {
    fn to_bytes(&self) -> Vec<u8> {
        self.0.to_bytes()
    }

    fn to_log(&self) -> String {
        usize::from(self.0).to_log()
    }
}
