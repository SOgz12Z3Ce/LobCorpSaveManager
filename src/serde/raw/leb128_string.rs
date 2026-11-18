#[cfg(feature = "log")]
use crate::serde::de::log::Log;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Leb128String(String);

impl From<&str> for Leb128String {
    fn from(value: &str) -> Self {
        Self(value.to_owned())
    }
}

impl From<String> for Leb128String {
    fn from(value: String) -> Self {
        Self(value)
    }
}

impl From<Leb128String> for String {
    fn from(value: Leb128String) -> Self {
        value.0
    }
}

#[cfg(feature = "log")]
impl Log for Leb128String {
    fn to_bytes(&self) -> Vec<u8> {
        encode_leb128(self.0.clone())
    }

    fn to_log(&self) -> String {
        self.0.clone()
    }
}

#[cfg(feature = "log")]
fn encode_leb128(value: String) -> Vec<u8> {
    let string = value.into_bytes();
    let mut length = string.len();
    let mut length = {
        let mut bytes = Vec::new();
        loop {
            let section = (length & 0b01111111) as u8;
            length >>= 7;
            let end = length == 0;
            if end {
                bytes.push(section);
                break bytes;
            } else {
                bytes.push(section | 0b10000000);
            }
        }
    };
    length.extend(string);
    length
}
