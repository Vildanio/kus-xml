#![doc = include_str!("../README.md")]
#![no_std]

/// XML document model: declaration, prolog and epilog nodes, elements,
/// attributes, names, comments, processing instructions and text.
mod document;

/// Asynchronous output sink and the trait for values that write themselves.
mod write;

/// XML document model and its building blocks.
pub use document::{
    Attribute, AttributeName, AttributeValue, Attributes, Comment, Document, DocumentDeclaration,
    DocumentNode, Element, ElementContent, ElementName, InvalidAttributeNameError,
    InvalidAttributeValueError, InvalidCommentError, InvalidElementNameError,
    InvalidNamespaceDeclarationError, InvalidProcessingInstructionDataError,
    InvalidProcessingInstructionError, InvalidProcessingInstructionTargetError,
    InvalidQualifiedNameError, NamespaceDeclaration, ProcessingInstruction,
    ProcessingInstructionData, ProcessingInstructionTarget, QualifiedName, Standalone, TextContent,
    WriteAttributes, WriteDocumentNode, WriteElementContent,
};

/// Asynchronous output sink and the trait for values that write themselves.
pub use write::{AsyncWrite, Writable};
