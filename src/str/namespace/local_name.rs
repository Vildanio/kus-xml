use thiserror::Error;

use super::XmlNcNameRule;
use crate::XmlRule;

/// Validation rule for the local part of a qualified XML name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlLocalNameRule;

/// Error returned when a string cannot be used as a local name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML local name")]
pub struct InvalidXmlLocalNameError;

impl XmlRule for XmlLocalNameRule {
    type Error = InvalidXmlLocalNameError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if XmlNcNameRule::is_valid(value) {
            Ok(())
        } else {
            Err(InvalidXmlLocalNameError)
        }
    }
}
