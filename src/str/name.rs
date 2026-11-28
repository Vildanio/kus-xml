use thiserror::Error;

use super::{XmlRule, XmlStrRule};

/// Validation rule for the XML 1.0 `Name` production.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlNameRule;

/// Error returned when a string is not a valid XML `Name`.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string is not a valid XML name")]
pub struct InvalidXmlNameError;

impl XmlRule for XmlNameRule {
    type Error = InvalidXmlNameError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        let mut chars = value.chars();
        let Some(first) = chars.next() else {
            return Err(InvalidXmlNameError);
        };

        if XmlStrRule::validate(value).is_ok()
            && Self::is_name_start_char(first)
            && chars.all(Self::is_name_char)
        {
            Ok(())
        } else {
            Err(InvalidXmlNameError)
        }
    }
}

impl XmlNameRule {
    pub(crate) fn is_name_start_char(c: char) -> bool {
        matches!(
            c,
            ':' | 'A'..='Z'
                | '_'
                | 'a'..='z'
                | '\u{C0}'..='\u{D6}'
                | '\u{D8}'..='\u{F6}'
                | '\u{F8}'..='\u{2FF}'
                | '\u{370}'..='\u{37D}'
                | '\u{37F}'..='\u{1FFF}'
                | '\u{200C}'..='\u{200D}'
                | '\u{2070}'..='\u{218F}'
                | '\u{2C00}'..='\u{2FEF}'
                | '\u{3001}'..='\u{D7FF}'
                | '\u{F900}'..='\u{FDCF}'
                | '\u{FDF0}'..='\u{FFFD}'
                | '\u{10000}'..='\u{EFFFF}'
        )
    }

    pub(crate) fn is_name_char(c: char) -> bool {
        Self::is_name_start_char(c)
            || matches!(
                c,
                '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}'
            )
    }
}
