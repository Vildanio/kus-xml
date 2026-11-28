use thiserror::Error;

use crate::{XmlRule, XmlStrRule};

/// Validation rule for an XML namespace name.
///
/// The name must contain only XML characters and no whitespace or characters
/// that are excluded from a URI reference. An empty name is allowed because it
/// undeclares the default namespace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlNamespaceUriRule;

/// Error returned when a string cannot be used as an XML namespace name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML namespace name")]
pub struct InvalidXmlNamespaceUriError;

impl XmlRule for XmlNamespaceUriRule {
    type Error = InvalidXmlNamespaceUriError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if XmlStrRule::validate(value).is_ok()
            && !value.chars().any(|c| {
                matches!(
                    c,
                    '\t' | '\n' | '\r' | ' ' | '<' | '>' | '"' | '{' | '}' | '|' | '\\' | '^' | '`'
                )
            })
        {
            Ok(())
        } else {
            Err(InvalidXmlNamespaceUriError)
        }
    }
}
