use std::{
    fmt::{self, Write},
    ops::Deref,
};

use thiserror::Error;

use crate::{InvalidXmlStrError, Writable, XmlStr};

/// A collection of attributes written in order.
///
/// It is assumed that implementation conforms xml spec and handles attribute name collisions.
pub trait Attributes {
    /// Writes the attributes into `writer`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying formatter fails.
    fn write<W: Write>(&self, writer: &mut WriteAttributes<W>) -> fmt::Result;
}

impl Attributes for () {
    fn write<W: Write>(&self, _: &mut WriteAttributes<W>) -> fmt::Result {
        Ok(())
    }
}

impl<T: Attributes> Attributes for &[T] {
    fn write<W: Write>(&self, write: &mut WriteAttributes<W>) -> fmt::Result {
        for attribute in *self {
            attribute.write(write)?;
        }

        Ok(())
    }
}

/// Writes attributes into an underlying formatter.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteAttributes<W> {
    out: W,
}

impl<W: Write> WriteAttributes<W> {
    /// Creates a writer around `out`.
    pub fn new(out: W) -> Self {
        Self { out }
    }

    /// Writes one attribute preceded by a space.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying formatter fails.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the by-value parameter is part of the existing public API"
    )]
    pub fn attribute(
        &mut self,
        attribute: Attribute<impl Writable, impl AsRef<str>>,
    ) -> fmt::Result {
        attribute.write(&mut self.out)
    }
}

/// A single XML attribute.
///
/// The types of fields are generic to be able to represent attributes
/// with owned and borrowed fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute<Name, Value> {
    /// Attribute name.
    pub name: AttributeName<Name>,
    /// Attribute value.
    pub value: AttributeValue<Value>,
}

impl<Name: Writable, Value: AsRef<str>> Writable for Attribute<Name, Value> {
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_str(" ")?;
        self.name.write(&mut *write)?;
        write.write_str("=")?;
        self.value.write(&mut *write)
    }
}

/// Name of an attribute.
///
/// Validation checks XML characters; the full XML `Name` grammar is not enforced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeName<S>(XmlStr<S>);

impl<S> Deref for AttributeName<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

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

    /// Creates an attribute name without validation.
    ///
    /// This is useful for fixed names known to be valid XML `Name`s. The caller
    /// is responsible for the validity of `value`.
    pub fn unchecked(value: S) -> Self {
        Self(XmlStr::unchecked(value))
    }

    /// Returns the underlying value.
    pub fn into(self) -> S {
        self.0.into()
    }

    /// Returns the name as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: Writable> Writable for AttributeName<S> {
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        self.0.write(write)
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

impl<S> Deref for AttributeValue<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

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

    /// Creates an attribute value without validation.
    ///
    /// The caller is responsible for the validity of `value`; unlike
    /// [`Self::try_from`], this does not reject XML-forbidden characters.
    pub fn unchecked(value: S) -> Self {
        Self(XmlStr::unchecked(value))
    }

    /// Returns the underlying value.
    pub fn into(self) -> S {
        self.0.into()
    }

    /// Returns the value as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: AsRef<str>> Writable for AttributeValue<S> {
    /// Writes the value escaped and wrapped in double quotes.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `write` fails.
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_str("\"")?;

        for c in self.as_str().chars() {
            match c {
                '\t' | '\n' | '\r' => write.write_str(" ")?,
                '&' => write.write_str("&amp;")?,
                '<' => write.write_str("&lt;")?,
                '"' => write.write_str("&quot;")?,
                '\'' => write.write_str("&apos;")?,
                c => write.write_char(c)?,
            }
        }

        write.write_str("\"")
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
