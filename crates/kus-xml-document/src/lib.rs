#![doc = include_str!("../README.md")]
#![no_std]

/// XML document model: declaration, prolog and epilog nodes, elements,
/// attributes, names, comments, processing instructions and text.
mod document;

/// XML document model and its building blocks.
pub use document::{
    Attribute, AttributeName, AttributeValue, Attributes, Comment, Document, DocumentDeclaration,
    DocumentNode, Element, ElementContent, ElementName, InvalidAttributeNameError,
    InvalidAttributeValueError, InvalidCommentError, InvalidElementNameError,
    InvalidNamespaceDeclarationError, InvalidProcessingInstructionDataError,
    InvalidProcessingInstructionError, InvalidProcessingInstructionTargetError,
    InvalidQualifiedNameError, NamespaceDeclaration, ProcessingInstruction,
    ProcessingInstructionData, ProcessingInstructionTarget, QualifiedName, Standalone, TextContent,
    Writable, WriteAttributes, WriteDocumentNode, WriteElementContent,
};
