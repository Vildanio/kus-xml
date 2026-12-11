use core::fmt;

use thiserror::Error;

use crate::{AsyncWrite, AttributeValue, Attributes, Writable, WriteAttributes};
use kus_xml_str::{InvalidXmlNamespaceUriError, InvalidXmlPrefixError, XmlNamespaceUri, XmlPrefix};

/// A namespace declaration written in an element start tag.
///
/// ```xml
/// <p:root xmlns:p="urn:p">text</p:root>
/// ```
///
/// In this example the declaration is `xmlns:p="urn:p"`. The default form writes
/// `xmlns="uri"`; the prefixed form writes
/// `xmlns:prefix="uri"`. Both forms include the leading space, so a declaration
/// can be written through [`crate::WriteAttributes`].
#[expect(
    clippy::exhaustive_enums,
    reason = "the default and prefixed forms are the only namespace declaration forms in XML Namespaces 1.0"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NamespaceDeclaration<Prefix = &'static str, Uri = &'static str> {
    /// A default namespace declaration.
    Default(XmlNamespaceUri<Uri>),
    /// A prefixed namespace declaration.
    Prefixed(XmlPrefix<Prefix>, XmlNamespaceUri<Uri>),
}

impl<Uri: AsRef<str>> NamespaceDeclaration<&'static str, Uri> {
    /// Validates and creates a default namespace declaration.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidNamespaceDeclarationError`] if `uri` is invalid or
    /// reserved for namespace declarations.
    pub fn try_default(uri: Uri) -> Result<Self, InvalidNamespaceDeclarationError> {
        Ok(Self::Default(Self::checked_uri(None, uri)?))
    }

    /// Creates a default declaration without validation.
    ///
    /// The caller is responsible for the validity of `uri`.
    pub fn unchecked_default(uri: Uri) -> Self {
        Self::Default(XmlNamespaceUri::unchecked(uri))
    }
}

impl<Prefix: AsRef<str>, Uri: AsRef<str>> NamespaceDeclaration<Prefix, Uri> {
    const XML_NAMESPACE: &str = "http://www.w3.org/XML/1998/namespace";
    const XMLNS_NAMESPACE: &str = "http://www.w3.org/2000/xmlns/";

    /// Validates and creates a prefixed namespace declaration.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidNamespaceDeclarationError`] if `prefix` or `uri` is
    /// invalid, reserved, or would undeclare a prefix.
    pub fn try_prefixed(
        prefix: Prefix,
        uri: Uri,
    ) -> Result<Self, InvalidNamespaceDeclarationError> {
        if prefix.as_ref().eq_ignore_ascii_case("xmlns") {
            return Err(InvalidNamespaceDeclarationError::ReservedPrefix);
        }

        let prefix = XmlPrefix::try_from(prefix)?;
        let uri = Self::checked_uri(Some(prefix.as_str()), uri)?;
        Ok(Self::Prefixed(prefix, uri))
    }

    /// Creates a prefixed declaration without validation.
    ///
    /// The caller is responsible for the validity of `prefix` and `uri`.
    pub fn unchecked_prefixed(prefix: Prefix, uri: Uri) -> Self {
        Self::Prefixed(
            XmlPrefix::unchecked(prefix),
            XmlNamespaceUri::unchecked(uri),
        )
    }

    fn checked_uri(
        prefix: Option<&str>,
        uri: Uri,
    ) -> Result<XmlNamespaceUri<Uri>, InvalidNamespaceDeclarationError> {
        let namespace = XmlNamespaceUri::try_from(uri)?;

        if namespace.as_str() == Self::XMLNS_NAMESPACE {
            return Err(InvalidNamespaceDeclarationError::ReservedNamespace);
        }

        if let Some(prefix) = prefix {
            if prefix.eq_ignore_ascii_case("xmlns") {
                return Err(InvalidNamespaceDeclarationError::ReservedPrefix);
            }
            if prefix.eq_ignore_ascii_case("xml") && namespace.as_str() != Self::XML_NAMESPACE {
                return Err(InvalidNamespaceDeclarationError::ReservedPrefix);
            }
            if namespace.as_str().is_empty() {
                return Err(InvalidNamespaceDeclarationError::EmptyPrefixBinding);
            }
        }

        Ok(namespace)
    }

    /// Returns the declared prefix, if any.
    pub fn prefix(&self) -> Option<XmlPrefix<&str>> {
        match self {
            Self::Default(_) => None,
            Self::Prefixed(prefix, _) => Some(XmlPrefix::unchecked(prefix.as_str())),
        }
    }

    /// Returns the declared namespace name.
    pub fn uri(&self) -> XmlNamespaceUri<&str> {
        match self {
            Self::Default(uri) | Self::Prefixed(_, uri) => XmlNamespaceUri::unchecked(uri.as_str()),
        }
    }
}

impl<Prefix: AsRef<str>, Uri: AsRef<str>> Writable for NamespaceDeclaration<Prefix, Uri> {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        match self {
            Self::Default(uri) => {
                write.write_str(" xmlns=").await?;
                AttributeValue::unchecked(uri.as_str()).write(write).await
            }
            Self::Prefixed(prefix, uri) => {
                write.write_str(" xmlns:").await?;
                write.write_str(prefix.as_str()).await?;
                write.write_str("=").await?;
                AttributeValue::unchecked(uri.as_str()).write(write).await
            }
        }
    }
}

impl<Prefix: AsRef<str>, Uri: AsRef<str>> Attributes for NamespaceDeclaration<Prefix, Uri> {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        write.namespace(self).await
    }
}

/// Error returned when a namespace declaration cannot be created.
#[expect(
    clippy::exhaustive_enums,
    reason = "the variants cover every declared failure mode, so callers can match them exhaustively"
)]
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum InvalidNamespaceDeclarationError {
    /// The prefix is not a valid namespace prefix.
    #[error("the string cannot be used as an XML namespace prefix")]
    Prefix,
    /// The namespace name is not a valid XML namespace name.
    #[error("the string cannot be used as an XML namespace name")]
    NamespaceUri,
    /// The prefix is reserved for namespace declarations.
    #[error("the prefix cannot be declared")]
    ReservedPrefix,
    /// The namespace name is reserved for namespace declarations.
    #[error("the namespace name cannot be declared")]
    ReservedNamespace,
    /// XML 1.0 namespace declarations cannot undeclare a prefix.
    #[error("a namespace prefix cannot be undeclared in XML 1.0")]
    EmptyPrefixBinding,
}

impl From<InvalidXmlPrefixError> for InvalidNamespaceDeclarationError {
    fn from(_: InvalidXmlPrefixError) -> Self {
        Self::Prefix
    }
}

impl From<InvalidXmlNamespaceUriError> for InvalidNamespaceDeclarationError {
    fn from(_: InvalidXmlNamespaceUriError) -> Self {
        Self::NamespaceUri
    }
}
