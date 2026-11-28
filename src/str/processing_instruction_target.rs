use thiserror::Error;

use super::{XmlNameRule, XmlRule};

/// Validation rule for an XML 1.0 processing instruction target.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlProcessingInstructionTargetRule;

/// Error returned when a string cannot be used as a processing instruction target.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as a processing instruction target")]
pub struct InvalidXmlProcessingInstructionTargetError;

impl XmlRule for XmlProcessingInstructionTargetRule {
    type Error = InvalidXmlProcessingInstructionTargetError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if XmlNameRule::validate(value).is_ok() && !value.eq_ignore_ascii_case("xml") {
            Ok(())
        } else {
            Err(InvalidXmlProcessingInstructionTargetError)
        }
    }
}
