use core::fmt::{self, Write};

mod declaration;
mod elements;

pub use declaration::*;
pub use elements::*;

use crate::Writable;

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
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        if let Some(declaration) = &self.declaration {
            declaration.write(write)?;
        }

        self.root.write(write)
    }
}
