mod attributes;
mod element_content;

pub use attributes::{
    Attribute, AttributeName, AttributeValue, Attributes, InvalidAttributeNameError,
    InvalidAttributeValueError, InvalidNamespaceDeclarationError, NamespaceDeclaration,
    WriteAttributes,
};
pub use element_content::{ElementContent, WriteElementContent};

use crate::{AsyncWrite, QualifiedName, Writable};
use core::{fmt, ops::Deref};
use kus_xml_str::{InvalidXmlNameError, XmlName};
use thiserror::Error;

/// An XML element: a name, validated attributes and its content.
///
/// ```xml
/// <greeting lang="en">Hello</greeting>
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element<Name, Attrs, C> {
    /// Element name; must be a valid XML `Name`.
    pub name: ElementName<Name>,
    /// Attributes, written in order without duplicate validation.
    pub attributes: Attrs,
    /// Content written according to the [`ElementContent`] trait.
    pub content: C,
}

impl<Name, Attrs, C> Writable for Element<Name, Attrs, C>
where
    Name: Writable,
    Attrs: Attributes,
    C: crate::ElementContent,
{
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str("<").await?;
        self.name.write(write).await?;

        self.attributes
            .write(&mut WriteAttributes::new(&mut *write))
            .await?;

        write.write_str(">").await?;

        self.content
            .write(&mut WriteElementContent::new(write))
            .await?;

        write.write_str("</").await?;
        self.name.write(write).await?;
        write.write_char('>').await
    }
}

/// Name of an element.
///
/// ```xml
/// <greeting lang="en">Hello</greeting>
/// ```
///
/// In this example the element name is `greeting`. Validation checks the full
/// XML 1.0 `Name` grammar, including the `NameStartChar` and `NameChar`
/// character ranges.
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
    pub fn into_inner(self) -> S {
        self.0.into_inner()
    }

    /// Returns the name as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: AsRef<str>> ElementName<QualifiedName<S>> {
    /// Creates an element name from an already validated qualified name.
    ///
    /// Use [`QualifiedName::try_from`] to validate the prefix and local part.
    pub fn from_qualified(name: QualifiedName<S>) -> Self {
        Self(XmlName::unchecked(name))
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
