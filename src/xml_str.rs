use std::ops::Deref;
use thiserror::Error;

/// An `str` which does not contain characters forbidden by XML 1.0.
///
/// Rejected characters:
/// - control characters `U+0000`–`U+0008`, `U+000B`, `U+000C`, `U+000E`–`U+001F`
/// - noncharacters `U+FFFE` and `U+FFFF`
///
/// Tab, line feed and carriage return are allowed here; attribute values are
/// normalized to spaces during serialization.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlStr<S>(S);

impl<S> Deref for XmlStr<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Error returned when a string contains a character forbidden by XML.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string contains a character forbidden by XML 1.0")]
pub struct InvalidXmlStrError;

impl<S: AsRef<str>> XmlStr<S> {
    pub fn try_from(value: S) -> Result<Self, InvalidXmlStrError> {
        if Self::is_valid(value.as_ref()) {
            Ok(Self(value))
        } else {
            Err(InvalidXmlStrError)
        }
    }

    pub fn into(self) -> S {
        self.0
    }

    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    fn is_valid(value: &str) -> bool {
        // todo:simplify
        let bytes = value.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            let byte = bytes[index];
            if byte <= 0x08 || byte == 0x0B || byte == 0x0C || (byte >= 0x0E && byte <= 0x1F) {
                return false;
            }
            if index + 2 < bytes.len()
                && byte == 0xEF
                && bytes[index + 1] == 0xBF
                && (bytes[index + 2] == 0xBE || bytes[index + 2] == 0xBF)
            {
                return false;
            }
            index += 1;
        }
        true
    }
}
