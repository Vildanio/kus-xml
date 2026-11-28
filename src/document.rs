use core::fmt;

mod comment;
mod declaration;
mod document_node;
mod element;
mod processing_instruction;
mod qualified_name;
mod text;

pub use comment::*;
pub use declaration::*;
pub use document_node::*;
pub use element::*;
pub use processing_instruction::*;
pub use qualified_name::*;
pub use text::*;

use crate::{AsyncWrite, Writable};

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
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        if let Some(declaration) = &self.declaration {
            declaration.write(write).await?;
        }

        self.prolog
            .write(&mut WriteDocumentNode::new(write))
            .await?;
        Writable::write(&self.root, write).await?;
        self.epilog.write(&mut WriteDocumentNode::new(write)).await
    }
}
