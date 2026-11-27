use std::io::{self, Write};

use thiserror::Error;

use crate::{InvalidXmlStrError, XmlStr};

/// A validated XML text node.
///
/// `&`, `<` and `>` are escaped on write. Quotes are left untouched, since
/// text content is not delimited by them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextContent<S>(XmlStr<S>);

impl<S: AsRef<str>> TextContent<S> {
    /// Validates and creates a text node.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidTextContentError`] if the string contains characters
    /// forbidden by XML.
    pub fn try_from(value: S) -> Result<Self, InvalidTextContentError> {
        Ok(Self(XmlStr::try_from(value)?))
    }

    /// Returns the underlying value.
    pub fn into(self) -> S {
        self.0.into()
    }

    /// Returns the text as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Writes the text content, escaping XML-special characters.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write(&self, output: &mut impl Write) -> io::Result<()> {
        for c in self.as_str().chars() {
            match c {
                '&' => output.write_all(b"&amp;")?,
                '<' => output.write_all(b"&lt;")?,
                '>' => output.write_all(b"&gt;")?,
                c => {
                    let mut buf = [0_u8; 4];
                    let encoded = c.encode_utf8(&mut buf);
                    output.write_all(encoded.as_bytes())?;
                }
            }
        }
        Ok(())
    }
}

/// Error returned when a string cannot be used as text content.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as XML text content")]
pub struct InvalidTextContentError;

impl From<InvalidXmlStrError> for InvalidTextContentError {
    fn from(_: InvalidXmlStrError) -> Self {
        Self
    }
}
