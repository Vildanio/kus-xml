use std::ops::Deref;

use thiserror::Error;

use crate::XmlStr;

/// A string that satisfies the XML 1.0 `Name` production.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlName<S>(S);

impl<S> Deref for XmlName<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

/// Error returned when a string is not a valid XML `Name`.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string is not a valid XML name")]
pub struct InvalidXmlNameError;

impl<S: AsRef<str>> XmlName<S> {
    /// Validates and wraps `value`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidXmlNameError`] if `value` contains characters forbidden
    /// by XML 1.0 or does not match the XML `Name` production.
    pub fn try_from(value: S) -> Result<Self, InvalidXmlNameError> {
        if Self::is_valid(value.as_ref()) {
            Ok(Self(value))
        } else {
            Err(InvalidXmlNameError)
        }
    }

    /// Creates an XML name without validation.
    ///
    /// The caller is responsible for supplying a valid XML `Name`.
    pub fn unchecked(value: S) -> Self {
        Self(value)
    }

    /// Returns the wrapped value.
    pub fn into(self) -> S {
        self.0
    }

    /// Returns the name as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }

    fn is_valid(value: &str) -> bool {
        let mut chars = value.chars();
        let Some(first) = chars.next() else {
            return false;
        };

        XmlStr::try_from(value).is_ok()
            && Self::is_name_start_char(first)
            && chars.all(Self::is_name_char)
    }

    fn is_name_start_char(c: char) -> bool {
        matches!(
            c,
            ':' | 'A'..='Z'
                | '_'
                | 'a'..='z'
                | '\u{C0}'..='\u{D6}'
                | '\u{D8}'..='\u{F6}'
                | '\u{F8}'..='\u{2FF}'
                | '\u{370}'..='\u{37D}'
                | '\u{37F}'..='\u{1FFF}'
                | '\u{200C}'..='\u{200D}'
                | '\u{2070}'..='\u{218F}'
                | '\u{2C00}'..='\u{2FEF}'
                | '\u{3001}'..='\u{D7FF}'
                | '\u{F900}'..='\u{FDCF}'
                | '\u{FDF0}'..='\u{FFFD}'
                | '\u{10000}'..='\u{EFFFF}'
        )
    }

    fn is_name_char(c: char) -> bool {
        Self::is_name_start_char(c)
            || matches!(
                c,
                '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}'
            )
    }
}
