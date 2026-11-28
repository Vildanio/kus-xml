use core::{fmt, ops::Deref};

use crate::{AsyncWrite, InvalidXmlCommentError, Writable, XmlComment};

/// An XML comment node.
///
/// The content is validated when constructed with [`Self::try_from`] and is
/// written verbatim between `<!--` and `-->`.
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
    /// # Errors
    ///
    /// Returns [`InvalidXmlCommentError`] if the content is not valid XML 1.0
    /// comment content.
    pub fn try_from(value: S) -> Result<Self, InvalidXmlCommentError> {
        Ok(Self(XmlComment::try_from(value)?))
    }

    /// Creates a comment without validation.
    ///
    /// The caller is responsible for the validity of `value`.
    pub fn unchecked(value: S) -> Self {
        Self(XmlComment::unchecked(value))
    }

    /// Returns the underlying content.
    pub fn into(self) -> S {
        self.0.into()
    }

    /// Returns the content as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: AsRef<str>> Writable for Comment<S> {
    /// Writes the comment delimiters and content.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str("<!--").await?;
        write.write_str(self.as_str()).await?;
        write.write_str("-->").await
    }
}
