use thiserror::Error;

use super::{XmlNameRule, XmlRule, XmlStrRule};

/// Validation rule for an XML `PITarget`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlPiTargetRule;

/// Error returned when a string cannot be used as an XML processing instruction target.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML processing instruction target")]
pub struct InvalidXmlPiTargetError;

impl XmlRule for XmlPiTargetRule {
    type Error = InvalidXmlPiTargetError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if XmlNameRule::validate(value).is_ok() && !value.eq_ignore_ascii_case("xml") {
            Ok(())
        } else {
            Err(InvalidXmlPiTargetError)
        }
    }
}

/// Validation rule for XML processing instruction data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlPiDataRule;

/// Error returned when a string cannot be used as XML processing instruction data.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as XML processing instruction data")]
pub struct InvalidXmlPiDataError;

impl XmlRule for XmlPiDataRule {
    type Error = InvalidXmlPiDataError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if XmlStrRule::validate(value).is_ok() && !value.contains("?>") {
            Ok(())
        } else {
            Err(InvalidXmlPiDataError)
        }
    }
}
