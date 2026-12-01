use core::{fmt, ops::Deref};

use thiserror::Error;

use crate::{AsyncWrite, Writable};
use kus_xml_str::{InvalidXmlPiDataError, InvalidXmlPiTargetError, XmlPiData, XmlPiTarget};

/// A validated XML processing instruction, written as `<?target data?>`.
///
/// ```xml
/// <?xml-stylesheet href="style.xsl"?>
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessingInstruction<Target = &'static str, Data = &'static str> {
    /// Application target of the instruction.
    pub target: ProcessingInstructionTarget<Target>,
    /// Optional data, separated from the target by one space when written.
    pub data: Option<ProcessingInstructionData<Data>>,
}

impl<Target: AsRef<str>, Data: AsRef<str>> ProcessingInstruction<Target, Data> {
    /// Validates and creates a processing instruction from `(target, data)`.
    ///
    /// `data` is an `Option<Data>`. Leading and trailing spaces in `data` are
    /// preserved; one space is written between the target and the data when
    /// data is present.
    ///
    /// # Errors
    ///
    /// Returns [`InvalidProcessingInstructionError`] if `target` or `data`
    /// cannot be used in a processing instruction.
    pub fn try_from(
        (target, data): (Target, Option<Data>),
    ) -> Result<Self, InvalidProcessingInstructionError> {
        Ok(Self {
            target: ProcessingInstructionTarget::try_from(target)?,
            data: data.map(ProcessingInstructionData::try_from).transpose()?,
        })
    }

    /// Creates a processing instruction without validation from `(target, data)`.
    ///
    /// The caller is responsible for the validity of `target` and `data`.
    pub fn unchecked((target, data): (Target, Option<Data>)) -> Self {
        Self {
            target: ProcessingInstructionTarget::unchecked(target),
            data: data.map(ProcessingInstructionData::unchecked),
        }
    }
}

impl<Target: AsRef<str>, Data: AsRef<str>> Writable for ProcessingInstruction<Target, Data> {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str("<?").await?;
        self.target.write(write).await?;

        if let Some(data) = &self.data {
            write.write_char(' ').await?;
            data.write(write).await?;
        }

        write.write_str("?>").await
    }
}

/// Application target of a processing instruction.
///
/// ```xml
/// <?xml-stylesheet href="style.xsl"?>
/// ```
///
/// In this example the target is `xml-stylesheet`. Validation checks the full
/// XML 1.0 `Name` grammar and rejects `xml` in any ASCII case, as reserved by
/// the specification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessingInstructionTarget<S = &'static str>(XmlPiTarget<S>);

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
    /// Returns [`InvalidProcessingInstructionTargetError`] if `value` is not a
    /// valid `PITarget`.
    pub fn try_from(value: S) -> Result<Self, InvalidProcessingInstructionTargetError> {
        Ok(Self(XmlPiTarget::try_from(value)?))
    }

    /// Creates a processing instruction target without validation.
    ///
    /// The caller is responsible for the validity of `value`.
    pub fn unchecked(value: S) -> Self {
        Self(XmlPiTarget::unchecked(value))
    }

    /// Returns the underlying value.
    pub fn into_inner(self) -> S {
        self.0.into_inner()
    }

    /// Returns the target as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: AsRef<str>> Writable for ProcessingInstructionTarget<S> {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str(self.as_str()).await
    }
}

/// Error returned when a string cannot be used as a processing instruction target.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as an XML processing instruction target")]
pub struct InvalidProcessingInstructionTargetError;

impl From<InvalidXmlPiTargetError> for InvalidProcessingInstructionTargetError {
    fn from(_: InvalidXmlPiTargetError) -> Self {
        Self
    }
}

/// Validated data of a processing instruction.
///
/// ```xml
/// <?xml-stylesheet href="style.xsl"?>
/// ```
///
/// In this example the data is `href="style.xsl"`. The data consists of XML
/// characters and must not contain `?>`, which would end the instruction early.
/// It is written verbatim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessingInstructionData<S = &'static str>(XmlPiData<S>);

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
    /// Returns [`InvalidProcessingInstructionDataError`] if `value` contains
    /// forbidden characters or the `?>` terminator.
    pub fn try_from(value: S) -> Result<Self, InvalidProcessingInstructionDataError> {
        Ok(Self(XmlPiData::try_from(value)?))
    }

    /// Creates processing instruction data without validation.
    ///
    /// The caller is responsible for the validity of `value`.
    pub fn unchecked(value: S) -> Self {
        Self(XmlPiData::unchecked(value))
    }

    /// Returns the underlying value.
    pub fn into_inner(self) -> S {
        self.0.into_inner()
    }

    /// Returns the data as a string slice.
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl<S: AsRef<str>> Writable for ProcessingInstructionData<S> {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str(self.as_str()).await
    }
}

/// Error returned when a string cannot be used as processing instruction data.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the string cannot be used as XML processing instruction data")]
pub struct InvalidProcessingInstructionDataError;

impl From<InvalidXmlPiDataError> for InvalidProcessingInstructionDataError {
    fn from(_: InvalidXmlPiDataError) -> Self {
        Self
    }
}

/// Error returned when a processing instruction cannot be constructed.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("the values cannot be used as an XML processing instruction")]
pub struct InvalidProcessingInstructionError;

impl From<InvalidProcessingInstructionTargetError> for InvalidProcessingInstructionError {
    fn from(_: InvalidProcessingInstructionTargetError) -> Self {
        Self
    }
}

impl From<InvalidProcessingInstructionDataError> for InvalidProcessingInstructionError {
    fn from(_: InvalidProcessingInstructionDataError) -> Self {
        Self
    }
}
