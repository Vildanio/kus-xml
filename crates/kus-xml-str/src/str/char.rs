use thiserror::Error;

use super::XmlRule;

/// Validation rule for the XML 1.0 `Char` production.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct XmlStrRule;

/// Error returned when a string contains a character forbidden by XML 1.0.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string contains a character forbidden by XML 1.0")]
pub struct InvalidXmlStrError;

impl XmlRule for XmlStrRule {
    type Error = InvalidXmlStrError;

    fn validate(value: &str) -> Result<(), Self::Error> {
        if Self::is_valid(value) {
            Ok(())
        } else {
            Err(InvalidXmlStrError)
        }
    }
}

impl XmlStrRule {
    fn is_valid(value: &str) -> bool {
        let bytes = value.as_bytes();
        for &byte in bytes {
            if byte <= 0x08 || byte == 0x0B || byte == 0x0C || (0x0E..=0x1F).contains(&byte) {
                return false;
            }
        }

        // U+FFFE and U+FFFF are encoded as EF BF BE and EF BF BF.
        for window in bytes.windows(3) {
            if window == [0xEF, 0xBF, 0xBE] || window == [0xEF, 0xBF, 0xBF] {
                return false;
            }
        }

        true
    }
}
