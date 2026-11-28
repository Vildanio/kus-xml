use std::ops::Deref;
use thiserror::Error;

/// An `str` which does not contain characters forbidden by XML 1.0.
///
/// Rejected characters:
/// - control characters `U+0000`–`U+0008`, `U+000B`, `U+000C`, `U+000E`–`U+001F`
/// - noncharacters `U+FFFE` and `U+FFFF`
///
/// Tab, line feed and carriage return are allowed here; attribute values are
/// normalized to spaces during serialization. A Rust `str` cannot contain
/// surrogate code points, so no separate check for them is needed.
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
    /// Validates and wraps `value`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidXmlStrError`] if `value` contains a character forbidden
    /// by XML 1.0.
    pub fn try_from(value: S) -> Result<Self, InvalidXmlStrError> {
        if Self::is_valid(value.as_ref()) {
            Ok(Self(value))
        } else {
            Err(InvalidXmlStrError)
        }
    }

    /// Creates an xml str without validation.
    ///
    /// The caller is responsible for the validity of `value`; unlike
    /// [`Self::try_from`], this does not reject XML-forbidden characters.
    pub fn unchecked(value: S) -> Self {
        Self(value)
    }

    /// Returns the wrapped value.
    pub fn into(self) -> S {
        self.0
    }

    /// Returns the wrapped value as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    fn is_valid(value: &str) -> bool {
        let bytes = value.as_bytes();
        for &byte in bytes {
            if byte <= 0x08 || byte == 0x0B || byte == 0x0C || (0x0E..=0x1F).contains(&byte) {
                return false;
            }
        }

        // U+FFFE and U+FFFF are encoded as EF BF BE and EF BF BF.
        for window in bytes.windows(3) {
            if window == [0xEF, 0xBF, 0xBE] || window == [0xEF, 0xBF, 0xBF] {
                return false;
            }
        }

        true
    }
}
