mod attributes;
mod content;

use core::{fmt, ops::Deref};

pub use attributes::*;
pub use content::*;
use thiserror::Error;

use crate::{AsyncWrite, Elements, InvalidXmlNameError, Writable, XmlName};

/// An XML element: a name, validated attributes and its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element<Name, Attrs, Text, Elem> {
    /// Element name; must be a valid XML `Name`.
    pub name: ElementName<Name>,
    /// Attributes, written in order without duplicate validation.
    pub attributes: Attrs,
    /// Text or child elements, chosen by the [`ElementContent`] enum.
    pub content: ElementContent<Text, Elem>,
}

impl<Name, Attrs, Text, Elem> Writable for Element<Name, Attrs, Text, Elem>
where
    Name: Writable,
    Text: AsRef<str>,
    Attrs: Attributes,
    Elem: Elements,
{
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str("<").await?;
        self.name.write(write).await?;

        self.attributes
            .write(&mut WriteAttributes::new(&mut *write))
            .await?;

        write.write_str(">").await?;

        self.content.write(write).await?;

        write.write_str("</").await?;
        self.name.write(write).await?;
        write.write_char('>').await
    }
}

/// Name of an element.
///
/// Validation checks the full XML 1.0 `Name` grammar, including the
/// `NameStartChar` and `NameChar` character ranges.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementName<S = &'static str>(XmlName<S>);

impl<S> Deref for ElementName<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<S: AsRef<str>> ElementName<S> {
    /// Validates and creates an element name.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidElementNameError`] if the string is not a valid XML
    /// `Name` or contains characters forbidden by XML 1.0.
    pub fn try_from(value: S) -> Result<Self, InvalidElementNameError> {
        Ok(Self(XmlName::try_from(value)?))
    }

    /// Creates an element name without validation.
    ///
    /// This is useful for fixed names known to be valid XML `Name`s. The caller
    /// is responsible for the validity of `value`.
    pub fn unchecked(value: S) -> Self {
        Self(XmlName::unchecked(value))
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

impl<S: Writable> Writable for ElementName<S> {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        self.0.write(write).await
    }
}

/// Error returned when a string cannot be used as an element name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML element name")]
pub struct InvalidElementNameError;

impl From<InvalidXmlNameError> for InvalidElementNameError {
    fn from(_: InvalidXmlNameError) -> Self {
        Self
    }
}
