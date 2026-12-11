//! Validation failures returned by the builder.

use kus_xml_document::{
    InvalidAttributeNameError, InvalidAttributeValueError, InvalidCommentError,
    InvalidElementNameError, InvalidNamespaceDeclarationError, InvalidProcessingInstructionError,
};
use kus_xml_str::{InvalidXmlEncodingError, InvalidXmlStrError, InvalidXmlVersionError};
use thiserror::Error;

/// A value passed to the builder failed XML validation.
#[expect(
    clippy::exhaustive_enums,
    reason = "the variants cover every validation step the builder exposes"
)]
#[derive(Debug, Error)]
pub enum Error {
    /// The element name is not a valid XML name.
    #[error(transparent)]
    ElementName(#[from] InvalidElementNameError),
    /// The attribute name is not a valid XML name.
    #[error(transparent)]
    AttributeName(#[from] InvalidAttributeNameError),
    /// The attribute value contains characters forbidden by XML.
    #[error(transparent)]
    AttributeValue(#[from] InvalidAttributeValueError),
    /// The namespace declaration is invalid or reserved.
    #[error(transparent)]
    Namespace(#[from] InvalidNamespaceDeclarationError),
    /// The comment content is invalid.
    #[error(transparent)]
    Comment(#[from] InvalidCommentError),
    /// The processing instruction target or data is invalid.
    #[error(transparent)]
    ProcessingInstruction(#[from] InvalidProcessingInstructionError),
    /// The XML version is not a valid `VersionNum`.
    #[error(transparent)]
    Version(#[from] InvalidXmlVersionError),
    /// The encoding is not a valid `EncName`.
    #[error(transparent)]
    Encoding(#[from] InvalidXmlEncodingError),
    /// The character data contains characters forbidden by XML.
    #[error(transparent)]
    Text(#[from] InvalidXmlStrError),
}
