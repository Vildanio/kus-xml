use core::fmt;

use thiserror::Error;

use crate::{AsyncWrite, Writable};
use kus_xml_str::InvalidXmlLocalNameError;
use kus_xml_str::{
    InvalidXmlPrefixError, XmlLocalName, XmlLocalNameRule, XmlName, XmlPrefix, XmlPrefixRule,
    XmlRule,
};

/// An XML qualified name with a validated prefix and local part.
///
/// ```xml
/// <p:root xmlns:p="urn:p">text</p:root>
/// ```
///
/// In this example the qualified name of the element is `p:root`. The name is
/// stored as a single borrowed or owned string. When a prefix is
/// present, it is separated from the local part by one colon. Unprefixed names
/// are also accepted so callers can use one type for both forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QualifiedName<S> {
    name: XmlName<S>,
    prefix_len: usize,
}

impl<S: AsRef<str>> QualifiedName<S> {
    /// Validates and creates a qualified name.
    ///
    /// An unprefixed value must be a valid `NCName`. A prefixed value must have
    /// exactly one colon, a valid [`XmlPrefix`] before it and a valid
    /// [`XmlLocalName`] after it.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidQualifiedNameError`] if any part is invalid.
    pub fn try_from(value: S) -> Result<Self, InvalidQualifiedNameError> {
        let prefix_len = {
            let raw = value.as_ref();
            let prefix_len = raw.find(':').unwrap_or(0);

            if prefix_len == 0 {
                XmlLocalNameRule::validate(raw)?;
            } else {
                let (prefix, local) = raw.split_at(prefix_len);
                XmlPrefixRule::validate(prefix)?;
                XmlLocalNameRule::validate(&local[1..])?;
            }

            prefix_len
        };

        Ok(Self {
            name: XmlName::unchecked(value),
            prefix_len,
        })
    }

    /// Creates a qualified name without validating its parts.
    ///
    /// The caller is responsible for the validity of `value`.
    pub fn unchecked(value: S) -> Self {
        let prefix_len = value.as_ref().find(':').unwrap_or(0);
        Self {
            name: XmlName::unchecked(value),
            prefix_len,
        }
    }

    /// Returns the validated prefix, if the name has one.
    pub fn prefix(&self) -> Option<XmlPrefix<&str>> {
        (self.prefix_len > 0).then(|| XmlPrefix::unchecked(&self.as_str()[..self.prefix_len]))
    }

    /// Returns the validated local part.
    pub fn local(&self) -> XmlLocalName<&str> {
        let start = if self.prefix_len == 0 {
            0
        } else {
            self.prefix_len + 1
        };
        XmlLocalName::unchecked(&self.as_str()[start..])
    }

    /// Returns the name as a string slice, including the prefix and colon.
    pub fn as_str(&self) -> &str {
        self.name.as_str()
    }

    /// Returns the underlying value.
    pub fn into_inner(self) -> S {
        self.name.into_inner()
    }
}

impl<S: AsRef<str>> AsRef<str> for QualifiedName<S> {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl<S: AsRef<str>> Writable for QualifiedName<S> {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str(self.as_str()).await
    }
}

/// Error returned when a string is not a valid qualified XML name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string is not a valid XML qualified name")]
pub struct InvalidQualifiedNameError;

impl From<InvalidXmlPrefixError> for InvalidQualifiedNameError {
    fn from(_: InvalidXmlPrefixError) -> Self {
        Self
    }
}

impl From<InvalidXmlLocalNameError> for InvalidQualifiedNameError {
    fn from(_: InvalidXmlLocalNameError) -> Self {
        Self
    }
}
