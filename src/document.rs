use std::fmt::{self, Write};

mod declaration;
mod element;

pub use declaration::*;
pub use element::*;

use crate::Writable;

/// A complete XML document: declaration plus root element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document<V, E, R> {
    /// Optional XML declaration written before the root element.
    pub declaration: Option<DocumentDeclaration<V, E>>,
    /// Describes the root element and its content.
    pub root: R,
}

impl<V, E, R> Writable for Document<V, E, R>
where
    V: AsRef<str> + Copy,
    E: AsRef<str> + Copy,
    R: Elements,
{
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        if let Some(declaration) = &self.declaration {
            declaration.write(write)?;
        }

        self.root.write(&mut WriteElements::new(write))
    }
}
