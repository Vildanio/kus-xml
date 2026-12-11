use core::fmt;

mod comment;
mod declaration;
mod document_node;
mod element;
mod processing_instruction;
mod qualified_name;
mod text;

pub use comment::{Comment, InvalidCommentError};
pub use declaration::{DocumentDeclaration, Standalone};
pub use document_node::{DocumentNode, WriteDocumentNode};
pub use element::{
    Attribute, AttributeName, AttributeValue, Attributes, Element, ElementContent, ElementName,
    InvalidAttributeNameError, InvalidAttributeValueError, InvalidElementNameError,
    InvalidNamespaceDeclarationError, NamespaceDeclaration, WriteAttributes, WriteElementContent,
};
pub use processing_instruction::{
    InvalidProcessingInstructionDataError, InvalidProcessingInstructionError,
    InvalidProcessingInstructionTargetError, ProcessingInstruction, ProcessingInstructionData,
    ProcessingInstructionTarget,
};
pub use qualified_name::{InvalidQualifiedNameError, QualifiedName};
pub use text::TextContent;

/// A value that can write itself into a [`fmt::Write`] sink.
pub trait Writable {
    /// Writes this value into `write`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    fn write<W: fmt::Write>(&self, write: &mut W) -> fmt::Result;
}

impl Writable for &str {
    fn write<W: fmt::Write>(&self, write: &mut W) -> fmt::Result {
        write.write_str(self)
    }
}

impl Writable for char {
    fn write<W: fmt::Write>(&self, write: &mut W) -> fmt::Result {
        write.write_char(*self)
    }
}

/// A complete XML document: optional declaration, prolog, root element and epilog.
///
/// ```xml
/// <?xml version="1.0" encoding="UTF-8"?>
/// <!--before--><root>text</root><?after data?>
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document<Version, Encoding, Name, Attrs, C, Prolog = (), Epilog = ()> {
    /// Optional XML declaration written before the prolog and root element.
    pub declaration: Option<DocumentDeclaration<Version, Encoding>>,
    /// Comments and processing instructions written after the declaration and before the root element.
    pub prolog: Prolog,
    /// Describes the root element and its content.
    pub root: Element<Name, Attrs, C>,
    /// Comments and processing instructions written after the root element.
    pub epilog: Epilog,
}

impl<Version, Encoding, Name, Attrs, C, Prolog, Epilog> Writable
    for Document<Version, Encoding, Name, Attrs, C, Prolog, Epilog>
where
    Version: AsRef<str> + Copy,
    Encoding: AsRef<str> + Copy,
    Name: Writable,
    Attrs: Attributes,
    C: crate::ElementContent,
    Prolog: DocumentNode,
    Epilog: DocumentNode,
{
    fn write<W: fmt::Write>(&self, write: &mut W) -> fmt::Result {
        if let Some(declaration) = &self.declaration {
            declaration.write(write)?;
        }

        self.prolog.write(&mut WriteDocumentNode::new(write))?;
        Writable::write(&self.root, write)?;
        self.epilog.write(&mut WriteDocumentNode::new(write))
    }
}
