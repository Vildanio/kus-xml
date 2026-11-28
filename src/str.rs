//! Generic validated string type and the XML validation rules.

/// Validation rule for the XML `Char` production.
pub mod char;
/// Validation rule for the content of an XML `Comment`.
pub mod comment;
/// Validation rule for the XML `EncName` production.
pub mod encoding;
/// Validation rule for the XML `Name` production.
pub mod name;
/// Validation rules for XML namespace names and qualified-name parts.
pub mod namespace;
/// Validation rules for XML processing instructions.
pub mod processing_instruction;
/// Validation rule for the XML `VersionNum` production.
pub mod version;

pub use char::{InvalidXmlStrError, XmlStrRule};
pub use comment::{InvalidXmlCommentError, XmlCommentRule};
pub use encoding::{InvalidXmlEncodingError, XmlEncodingRule};
pub use name::{InvalidXmlNameError, XmlNameRule};
pub use namespace::{
    InvalidXmlLocalNameError, InvalidXmlNamespaceUriError, InvalidXmlNcNameError,
    InvalidXmlPrefixError, XmlLocalNameRule, XmlNamespaceUriRule, XmlNcNameRule, XmlPrefixRule,
};
pub use processing_instruction::{
    InvalidXmlPiDataError, InvalidXmlPiTargetError, XmlPiDataRule, XmlPiTargetRule,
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
    pub fn into_inner(self) -> S {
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

/// A string validated against the XML Namespaces `NCName` production.
pub type XmlNcName<S> = Validated<S, XmlNcNameRule>;

/// A string validated for use as an XML namespace prefix.
pub type XmlPrefix<S> = Validated<S, XmlPrefixRule>;

/// A string validated for use as the local part of a qualified XML name.
pub type XmlLocalName<S> = Validated<S, XmlLocalNameRule>;

/// A string validated for use as an XML namespace name.
pub type XmlNamespaceUri<S> = Validated<S, XmlNamespaceUriRule>;

/// A string validated against the XML `VersionNum` production.
pub type XmlVersion<S> = Validated<S, XmlVersionRule>;

/// A string validated against the XML `EncName` production.
pub type XmlEncoding<S> = Validated<S, XmlEncodingRule>;

/// A string validated for use as XML `Comment` content.
pub type XmlComment<S> = Validated<S, XmlCommentRule>;

/// A string validated against the XML `PITarget` production.
pub type XmlPiTarget<S> = Validated<S, XmlPiTargetRule>;

/// A string validated for use as XML processing instruction data.
pub type XmlPiData<S> = Validated<S, XmlPiDataRule>;
