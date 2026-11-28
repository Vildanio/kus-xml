use thiserror::Error;

use super::XmlRule;

/// Validation rule for the XML `VersionNum` production.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlVersionRule;

/// Error returned when a string is not a valid XML version number.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string is not a valid XML version number")]
pub struct InvalidXmlVersionError;

impl XmlRule for XmlVersionRule {
    type Error = InvalidXmlVersionError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        let mut chars = value.chars();
        let valid = chars.next() == Some('1')
            && chars.next() == Some('.')
            && chars.next().is_some_and(|c| c.is_ascii_digit())
            && chars.all(|c| c.is_ascii_digit());

        if valid {
            Ok(())
        } else {
            Err(InvalidXmlVersionError)
        }
    }
}
