use core::{fmt, ops::Deref};

use thiserror::Error;

use crate::{AsyncWrite, QualifiedName, Writable};
use kus_xml_str::{InvalidXmlNameError, InvalidXmlStrError, XmlName, XmlStr};

/// A single XML attribute.
///
/// ```xml
/// <greeting lang="en">Hello</greeting>
/// ```
///
/// In this example the attribute is `lang="en"`. The types of fields are
/// generic to be able to represent attributes with owned and borrowed fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute<Name = &'static str, Value = &'static str> {
    /// Attribute name.
    pub name: AttributeName<Name>,
    /// Attribute value.
    pub value: AttributeValue<Value>,
}

impl<Name, Value> Writable for Attribute<Name, Value>
where
    Name: Writable,
    Value: AsRef<str>,
{
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str(" ").await?;
        self.name.write(&mut *write).await?;
        write.write_str("=").await?;
        self.value.write(&mut *write).await
    }
}

/// Name of an attribute.
///
/// ```xml
/// <greeting lang="en">Hello</greeting>
/// ```
///
/// In this example the attribute name is `lang`. Validation checks the full
/// XML 1.0 `Name` grammar, including the `NameStartChar` and `NameChar`
/// character ranges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeName<S = &'static str>(XmlName<S>);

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
    /// Returns [`InvalidAttributeNameError`] if the string is not a valid XML
    /// `Name` or contains characters forbidden by XML 1.0.
    pub fn try_from(value: S) -> Result<Self, InvalidAttributeNameError> {
        Ok(Self(XmlName::try_from(value)?))
    }

    /// Creates an attribute name without validation.
    ///
    /// This is useful for fixed names known to be valid XML `Name`s. The caller
    /// is responsible for the validity of `value`.
    pub fn unchecked(value: S) -> Self {
        Self(XmlName::unchecked(value))
    }

    /// Returns the underlying value.
    pub fn into_inner(self) -> S {
        self.0.into_inner()
    }

    /// Returns the name as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: AsRef<str>> AttributeName<QualifiedName<S>> {
    /// Creates an attribute name from an already validated qualified name.
    ///
    /// Use [`QualifiedName::try_from`] to validate the prefix and local part.
    pub fn from_qualified(name: QualifiedName<S>) -> Self {
        Self(XmlName::unchecked(name))
    }
}

impl<S: Writable> Writable for AttributeName<S> {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        self.0.write(write).await
    }
}

/// Error returned when a string cannot be used as an attribute name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML attribute name")]
pub struct InvalidAttributeNameError;

impl From<InvalidXmlNameError> for InvalidAttributeNameError {
    fn from(_: InvalidXmlNameError) -> Self {
        Self
    }
}

/// A validated XML attribute value.
///
/// ```xml
/// <greeting lang="en &amp; &quot;US&quot;">Hello</greeting>
/// ```
///
/// In this example the value is `en &amp; &quot;US&quot;` in the source text.
/// The value is stored raw and escaped on write:
/// - `&` -> `&amp;`
/// - `<` -> `&lt;`
/// - `"` -> `&quot;`
/// - `'` -> `&apos;`
/// - tab, line feed and carriage return -> a single space
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttributeValue<S = &'static str>(XmlStr<S>);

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
    pub fn into_inner(self) -> S {
        self.0.into_inner()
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
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str("\"").await?;

        for c in self.as_str().chars() {
            match c {
                '\t' | '\n' | '\r' => write.write_str(" ").await?,
                '&' => write.write_str("&amp;").await?,
                '<' => write.write_str("&lt;").await?,
                '"' => write.write_str("&quot;").await?,
                '\'' => write.write_str("&apos;").await?,
                c => write.write_char(c).await?,
            }
        }

        write.write_str("\"").await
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
