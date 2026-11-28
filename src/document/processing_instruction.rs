use core::{fmt, ops::Deref};

use crate::{
    AsyncWrite, InvalidXmlProcessingInstructionDataError,
    InvalidXmlProcessingInstructionTargetError, Writable, XmlProcessingInstructionData,
    XmlProcessingInstructionTarget,
};

/// The target of an XML processing instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessingInstructionTarget<S = &'static str>(XmlProcessingInstructionTarget<S>);

impl<S> Deref for ProcessingInstructionTarget<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<S: AsRef<str>> ProcessingInstructionTarget<S> {
    /// Validates and creates a processing instruction target.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidXmlProcessingInstructionTargetError`] if the string is
    /// not a valid XML `Name` or is a case-insensitive `xml` name.
    pub fn try_from(value: S) -> Result<Self, InvalidXmlProcessingInstructionTargetError> {
        Ok(Self(XmlProcessingInstructionTarget::try_from(value)?))
    }

    /// Creates a processing instruction target without validation.
    ///
    /// The caller is responsible for the validity of `value`.
    pub fn unchecked(value: S) -> Self {
        Self(XmlProcessingInstructionTarget::unchecked(value))
    }

    /// Returns the underlying target.
    pub fn into(self) -> S {
        self.0.into()
    }

    /// Returns the target as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: AsRef<str>> Writable for ProcessingInstructionTarget<S> {
    /// Writes the target verbatim.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str(self.as_str()).await
    }
}

/// Data of an XML processing instruction.
///
/// The data is written verbatim after the target and a single space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessingInstructionData<S = &'static str>(XmlProcessingInstructionData<S>);

impl<S> Deref for ProcessingInstructionData<S> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<S: AsRef<str>> ProcessingInstructionData<S> {
    /// Validates and creates processing instruction data.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidXmlProcessingInstructionDataError`] if the string
    /// contains characters forbidden by XML 1.0 or the `?>` terminator.
    pub fn try_from(value: S) -> Result<Self, InvalidXmlProcessingInstructionDataError> {
        Ok(Self(XmlProcessingInstructionData::try_from(value)?))
    }

    /// Creates processing instruction data without validation.
    ///
    /// The caller is responsible for the validity of `value`.
    pub fn unchecked(value: S) -> Self {
        Self(XmlProcessingInstructionData::unchecked(value))
    }

    /// Returns the underlying data.
    pub fn into(self) -> S {
        self.0.into()
    }

    /// Returns the data as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: AsRef<str>> Writable for ProcessingInstructionData<S> {
    /// Writes the data verbatim.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str(self.as_str()).await
    }
}

/// An XML processing instruction.
///
/// When `data` is present, it is separated from the target by one space.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessingInstruction<Target = &'static str, Data = &'static str> {
    /// Validated processing instruction target.
    pub target: ProcessingInstructionTarget<Target>,
    /// Optional validated processing instruction data.
    pub data: Option<ProcessingInstructionData<Data>>,
}

impl<Target, Data> Writable for ProcessingInstruction<Target, Data>
where
    Target: AsRef<str>,
    Data: AsRef<str>,
{
    /// Writes the target, optional data and processing instruction delimiters.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str("<?").await?;
        self.target.write(write).await?;

        if let Some(data) = &self.data {
            write.write_str(" ").await?;
            data.write(write).await?;
        }

        write.write_str("?>").await
    }
}
