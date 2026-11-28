use thiserror::Error;

use super::XmlNcNameRule;
use crate::XmlRule;

/// Validation rule for an XML namespace prefix.
///
/// A prefix is an `NCName` and cannot be `xmlns`. Prefixes beginning with
/// `xml` in any ASCII case are reserved by the Namespaces specification; this
/// rule allows them so that predefined prefixes such as `xml` remain usable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlPrefixRule;

/// Error returned when a string cannot be used as a namespace prefix.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML namespace prefix")]
pub struct InvalidXmlPrefixError;

impl XmlRule for XmlPrefixRule {
    type Error = InvalidXmlPrefixError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if XmlNcNameRule::is_valid(value) && !value.eq_ignore_ascii_case("xmlns") {
            Ok(())
        } else {
            Err(InvalidXmlPrefixError)
        }
    }
}
