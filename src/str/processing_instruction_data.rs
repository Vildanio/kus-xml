use thiserror::Error;

use super::{XmlRule, XmlStrRule};

/// Validation rule for XML 1.0 processing instruction data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlProcessingInstructionDataRule;

/// Error returned when a string cannot be used as processing instruction data.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as processing instruction data")]
pub struct InvalidXmlProcessingInstructionDataError;

impl XmlRule for XmlProcessingInstructionDataRule {
    type Error = InvalidXmlProcessingInstructionDataError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if XmlStrRule::validate(value).is_ok() && !value.contains("?>") {
            Ok(())
        } else {
            Err(InvalidXmlProcessingInstructionDataError)
        }
    }
}
