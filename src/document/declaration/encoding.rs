use std::ops::Deref;

use thiserror::Error;

/// A validated XML `EncName` value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlEncoding<S>(S);

impl<S> Deref for XmlEncoding<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Error returned when a string is not a valid XML encoding name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string is not a valid XML encoding name")]
pub struct InvalidXmlEncodingError;

impl<S: AsRef<str>> XmlEncoding<S> {
    /// Validates and wraps `value`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidXmlEncodingError`] if `value` does not match the XML
    /// `EncName` production.
    pub fn try_from(value: S) -> Result<Self, InvalidXmlEncodingError> {
        if Self::is_valid(value.as_ref()) {
            Ok(Self(value))
        } else {
            Err(InvalidXmlEncodingError)
        }
    }

    /// Creates an XML encoding without validation.
    ///
    /// The caller is responsible for supplying a valid `EncName`.
    pub fn unchecked(value: S) -> Self {
        Self(value)
    }

    /// Returns the wrapped value.
    pub fn into(self) -> S {
        self.0
    }

    /// Returns the value as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    fn is_valid(value: &str) -> bool {
        let mut chars = value.chars();
        chars.next().is_some_and(|c| c.is_ascii_alphabetic())
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
    }
}
