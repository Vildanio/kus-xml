use core::fmt;

mod comment;
mod declaration;
mod elements;
mod processing_instruction;

pub use comment::*;
pub use declaration::*;
pub use elements::*;
pub use processing_instruction::*;

use crate::{AsyncWrite, Writable};

/// A complete XML document: declaration plus root element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document<Version, Encoding, Name, Attrs, Text, Elem> {
    /// Optional XML declaration written before the root element.
    pub declaration: Option<DocumentDeclaration<Version, Encoding>>,
    /// Describes the root element and its content.
    pub root: Element<Name, Attrs, Text, Elem>,
}

impl<Version, Encoding, Name, Attrs, Text, Elem> Writable
    for Document<Version, Encoding, Name, Attrs, Text, Elem>
where
    Version: AsRef<str> + Copy,
    Encoding: AsRef<str> + Copy,
    Name: Writable,
    Text: AsRef<str>,
    Attrs: Attributes,
    Elem: Elements,
{
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        if let Some(declaration) = &self.declaration {
            declaration.write(write).await?;
        }

        self.root.write(write).await
    }
}
