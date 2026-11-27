use std::io::{self, Write};

use thiserror::Error;

use crate::{InvalidXmlStrError, XmlStr};

/// A validated XML attribute value.
///
/// The value is stored raw and escaped on write:
/// - `&` -> `&amp;`
/// - `<` -> `&lt;`
/// - `"` -> `&quot;`
/// - `'` -> `&apos;`
/// - tab, line feed and carriage return -> a single space
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttributeValue<S>(XmlStr<S>);

impl<S: AsRef<str>> AttributeValue<S> {
    /// Validates and creates an attribute value.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidAttributeValueError`] if the string contains characters
    /// forbidden by XML.
    pub fn try_from(value: S) -> Result<Self, InvalidAttributeValueError> {
        Ok(Self(XmlStr::try_from(value)?))
    }

    /// Returns the underlying value.
    pub fn into(self) -> S {
        self.0.into()
    }

    /// Returns the value as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Writes the value escaped and wrapped in double quotes.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write_escaped(&self, output: &mut impl Write) -> io::Result<()> {
        output.write_all(b"\"")?;

        for c in self.as_str().chars() {
            match c {
                '\t' | '\n' | '\r' => output.write_all(b" ")?,
                '&' => output.write_all(b"&amp;")?,
                '<' => output.write_all(b"&lt;")?,
                '"' => output.write_all(b"&quot;")?,
                '\'' => output.write_all(b"&apos;")?,
                c => {
                    let mut buf = [0_u8; 4];
                    let encoded = c.encode_utf8(&mut buf);
                    output.write_all(encoded.as_bytes())?;
                }
            }
        }

        output.write_all(b"\"")
    }
}

/// Error returned when a string cannot be used as an attribute value.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML attribute value")]
pub struct InvalidAttributeValueError;

impl From<InvalidXmlStrError> for InvalidAttributeValueError {
    fn from(_: InvalidXmlStrError) -> Self {
        Self
    }
}
