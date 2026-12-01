use core::{fmt, ops::Deref};

use thiserror::Error;

use crate::{AsyncWrite, Writable};
use kus_xml_str::{InvalidXmlCommentError, XmlComment};

/// A validated XML comment, written as `<!--...-->`.
///
/// ```xml
/// <!--a note-->
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Comment<S = &'static str>(XmlComment<S>);

impl<S> Deref for Comment<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<S: AsRef<str>> Comment<S> {
    /// Validates and creates a comment.
    ///
    /// The content must consist of XML characters, must not contain `--` and
    /// must not end with `-`.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidCommentError`] if `value` cannot be used as comment
    /// content.
    pub fn try_from(value: S) -> Result<Self, InvalidCommentError> {
        Ok(Self(XmlComment::try_from(value)?))
    }

    /// Creates a comment without validation.
    ///
    /// The caller is responsible for supplying content that satisfies the XML
    /// `Comment` production.
    pub fn unchecked(value: S) -> Self {
        Self(XmlComment::unchecked(value))
    }

    /// Returns the underlying value.
    pub fn into_inner(self) -> S {
        self.0.into_inner()
    }

    /// Returns the comment content as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: AsRef<str>> Writable for Comment<S> {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str("<!--").await?;
        write.write_str(self.as_str()).await?;
        write.write_str("-->").await
    }
}

/// Error returned when a string cannot be used as an XML comment.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML comment")]
pub struct InvalidCommentError;

impl From<InvalidXmlCommentError> for InvalidCommentError {
    fn from(_: InvalidXmlCommentError) -> Self {
        Self
    }
}
