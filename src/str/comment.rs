use thiserror::Error;

use super::{XmlRule, XmlStrRule};

/// Validation rule for the content of an XML `Comment`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlCommentRule;

/// Error returned when a string cannot be used as XML comment content.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as XML comment content")]
pub struct InvalidXmlCommentError;

impl XmlRule for XmlCommentRule {
    type Error = InvalidXmlCommentError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if XmlStrRule::validate(value).is_ok() && !value.contains("--") && !value.ends_with('-') {
            Ok(())
        } else {
            Err(InvalidXmlCommentError)
        }
    }
}
