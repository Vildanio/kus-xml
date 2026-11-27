use std::io::{self, Write};

use thiserror::Error;

use crate::{InvalidXmlStrError, XmlStr};

/// Name of an element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementName<S>(XmlStr<S>);

impl<S: AsRef<str>> ElementName<S> {
    /// Validates and creates an element name.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidElementNameError`] if the string contains characters
    /// forbidden by XML.
    pub fn try_from(value: S) -> Result<Self, InvalidElementNameError> {
        Ok(Self(XmlStr::try_from(value)?))
    }

    /// Returns the underlying value.
    pub fn into(self) -> S {
        self.0.into()
    }

    /// Returns the name as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// Writes the element name.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write(&self, output: &mut impl Write) -> io::Result<()> {
        output.write_all(self.0.as_str().as_bytes())
    }
}

/// Error returned when a string cannot be used as an element name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML element name")]
pub struct InvalidElementNameError;

impl From<InvalidXmlStrError> for InvalidElementNameError {
    fn from(_: InvalidXmlStrError) -> Self {
        Self
    }
}
