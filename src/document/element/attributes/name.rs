use std::io::{self, Write};

use thiserror::Error;

use crate::{InvalidXmlStrError, XmlStr};

/// Name of an attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeName<S>(XmlStr<S>);

impl<S: AsRef<str>> AttributeName<S> {
    /// Validates and creates an attribute name.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidAttributeNameError`] if the string contains characters
    /// forbidden by XML.
    pub fn try_from(value: S) -> Result<Self, InvalidAttributeNameError> {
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

    /// Writes the attribute name.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write(&self, output: &mut impl Write) -> io::Result<()> {
        self.0.write(output)
    }
}

/// Error returned when a string cannot be used as an attribute name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML attribute name")]
pub struct InvalidAttributeNameError;

impl From<InvalidXmlStrError> for InvalidAttributeNameError {
    fn from(_: InvalidXmlStrError) -> Self {
        Self
    }
}
