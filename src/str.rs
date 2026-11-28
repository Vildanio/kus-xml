//! Generic validated string type and the XML validation rules.

/// Validation rule for the XML `Char` production.
pub mod char;
/// Validation rule for XML comment content.
pub mod comment;
/// Validation rule for the XML `EncName` production.
pub mod encoding;
/// Validation rule for the XML `Name` production.
pub mod name;
/// Validation rule for processing instruction data.
pub mod processing_instruction_data;
/// Validation rule for a processing instruction target.
pub mod processing_instruction_target;
/// Validation rule for the XML `VersionNum` production.
pub mod version;

pub use char::{InvalidXmlStrError, XmlStrRule};
pub use comment::{InvalidXmlCommentError, XmlCommentRule};
pub use encoding::{InvalidXmlEncodingError, XmlEncodingRule};
pub use name::{InvalidXmlNameError, XmlNameRule};
pub use processing_instruction_data::{
    InvalidXmlProcessingInstructionDataError, XmlProcessingInstructionDataRule,
};
pub use processing_instruction_target::{
    InvalidXmlProcessingInstructionTargetError, XmlProcessingInstructionTargetRule,
};
pub use version::{InvalidXmlVersionError, XmlVersionRule};

use core::{marker::PhantomData, ops::Deref};

/// A string validated against an XML rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Validated<S, R> {
    value: S,
    rule: PhantomData<R>,
}

impl<S, R> Deref for Validated<S, R> {
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.value
    }
}

/// A validation rule for an XML string type.
pub trait XmlRule {
    /// Error returned when validation fails.
    type Error;

    /// Validates `value` or returns the rule's error.
    ///
    /// # Errors
    ///
    /// Returns [`Self::Error`] if `value` does not satisfy the rule.
    fn validate(value: &str) -> Result<(), Self::Error>;
}

impl<S: AsRef<str>, R: XmlRule> Validated<S, R> {
    /// Validates and wraps `value`.
    ///
    /// # Errors
    ///
    /// Returns the rule's error if `value` does not satisfy `R`.
    pub fn try_from(value: S) -> Result<Self, R::Error> {
        R::validate(value.as_ref())?;
        Ok(Self {
            value,
            rule: PhantomData,
        })
    }

    /// Creates a validated string without validation.
    ///
    /// The caller is responsible for satisfying the rule.
    pub fn unchecked(value: S) -> Self {
        Self {
            value,
            rule: PhantomData,
        }
    }

    /// Returns the wrapped value.
    pub fn into(self) -> S {
        self.value
    }

    /// Returns the value as a string slice.
    pub fn as_str(&self) -> &str {
        self.value.as_ref()
    }
}

/// A string validated against the XML `Char` production.
pub type XmlStr<S> = Validated<S, XmlStrRule>;

/// A string validated against the XML `Name` production.
pub type XmlName<S> = Validated<S, XmlNameRule>;

/// A string validated against the XML `VersionNum` production.
pub type XmlVersion<S> = Validated<S, XmlVersionRule>;

/// A string validated against the XML `EncName` production.
pub type XmlEncoding<S> = Validated<S, XmlEncodingRule>;

/// A string validated as XML comment content.
pub type XmlComment<S> = Validated<S, XmlCommentRule>;

/// A string validated as processing instruction data.
pub type XmlProcessingInstructionData<S> = Validated<S, XmlProcessingInstructionDataRule>;

/// A string validated as a processing instruction target.
pub type XmlProcessingInstructionTarget<S> = Validated<S, XmlProcessingInstructionTargetRule>;
