use std::ops::Deref;

use thiserror::Error;

/// A validated XML `VersionNum` value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlVersion<S>(S);

impl<S> Deref for XmlVersion<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Error returned when a string is not a valid XML version number.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string is not a valid XML version number")]
pub struct InvalidXmlVersionError;

impl<S: AsRef<str>> XmlVersion<S> {
    /// Validates and wraps `value`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidXmlVersionError`] if `value` does not match the XML
    /// `VersionNum` production.
    pub fn try_from(value: S) -> Result<Self, InvalidXmlVersionError> {
        if Self::is_valid(value.as_ref()) {
            Ok(Self(value))
        } else {
            Err(InvalidXmlVersionError)
        }
    }

    /// Creates an XML version without validation.
    ///
    /// The caller is responsible for supplying a valid `VersionNum`.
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
        chars.next() == Some('1')
            && chars.next() == Some('.')
            && chars.next().is_some_and(|c| c.is_ascii_digit())
            && chars.all(|c| c.is_ascii_digit())
    }
}
