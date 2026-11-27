use std::io::{self, Write};

mod declaration;
mod element;

pub use declaration::*;
pub use element::*;

/// A complete XML document: declaration plus root element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document<S, ES, AS> {
    /// The XML declaration.
    pub declaration: DocumentDecl<S>,
    /// The root element.
    pub root: Element<S, ES, AS>,
}

impl<S, ES, AS> Document<S, ES, AS>
where
    S: AsRef<str>,
    for<'a> &'a ES: IntoIterator<Item = &'a Element<S, ES, AS>>,
    for<'a> &'a AS: IntoIterator<Item = &'a Attribute<S>>,
{
    /// Writes the document.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write(self, output: &mut impl Write) -> io::Result<()>
    where
        S: for<'a> From<&'a str>,
    {
        self.declaration.write(output)?;
        self.root.write(output)
    }
}
