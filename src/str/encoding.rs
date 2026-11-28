use thiserror::Error;

use super::XmlRule;

/// Validation rule for the XML `EncName` production.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlEncodingRule;

/// Error returned when a string is not a valid XML encoding name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string is not a valid XML encoding name")]
pub struct InvalidXmlEncodingError;

impl XmlRule for XmlEncodingRule {
    type Error = InvalidXmlEncodingError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        let mut chars = value.chars();
        let valid = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
            && chars.all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'));

        if valid {
            Ok(())
        } else {
            Err(InvalidXmlEncodingError)
        }
    }
}
