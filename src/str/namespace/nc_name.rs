use thiserror::Error;

use crate::{XmlNameRule, XmlRule, XmlStrRule};

/// Validation rule for the XML Namespaces `NCName` production.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlNcNameRule;

/// Error returned when a string is not a valid XML `NCName`.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string is not a valid XML NCName")]
pub struct InvalidXmlNcNameError;

impl XmlRule for XmlNcNameRule {
    type Error = InvalidXmlNcNameError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if XmlNcNameRule::is_valid(value) {
            Ok(())
        } else {
            Err(InvalidXmlNcNameError)
        }
    }
}

impl XmlNcNameRule {
    pub(crate) fn is_valid(value: &str) -> bool {
        let mut chars = value.chars();
        let Some(first) = chars.next() else {
            return false;
        };

        XmlStrRule::validate(value).is_ok()
            && first != ':'
            && XmlNameRule::is_name_start_char(first)
            && chars.all(|c| c != ':' && XmlNameRule::is_name_char(c))
    }
}
