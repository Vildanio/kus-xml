#![doc = include_str!("../README.md")]
#![no_std]

/// Generic validated string wrapper, the validation-rule trait, the XML
/// validation rules and the validated string aliases built from them.
mod str;

/// Generic validated string wrapper and the validation-rule trait.
pub use str::{Validated, XmlRule};

/// Validated string aliases for XML productions, namespace parts and node
/// content.
pub use str::{
    XmlComment, XmlEncoding, XmlLocalName, XmlName, XmlNamespaceUri, XmlNcName, XmlPiData,
    XmlPiTarget, XmlPrefix, XmlStr, XmlVersion,
};

/// Validation rules that back the validated string aliases.
pub use str::{
    XmlCommentRule, XmlEncodingRule, XmlLocalNameRule, XmlNameRule, XmlNamespaceUriRule,
    XmlNcNameRule, XmlPiDataRule, XmlPiTargetRule, XmlPrefixRule, XmlStrRule, XmlVersionRule,
};

/// Errors returned by the validation rules.
pub use str::{
    InvalidXmlCommentError, InvalidXmlEncodingError, InvalidXmlLocalNameError, InvalidXmlNameError,
    InvalidXmlNamespaceUriError, InvalidXmlNcNameError, InvalidXmlPiDataError,
    InvalidXmlPiTargetError, InvalidXmlPrefixError, InvalidXmlStrError, InvalidXmlVersionError,
};
