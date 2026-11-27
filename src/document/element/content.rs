mod text;

use std::{
    io::{self, Write},
    marker::PhantomData,
};

pub use text::*;

use crate::{Attribute, Element};

/// Content of an element: either escaped text or borrowed child elements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElementContent<S, ES, AS> {
    /// A text node.
    Text(TextContent<S>),
    /// Child elements.
    Elements(ES, PhantomData<AS>),
}

impl<S, ES, AS> ElementContent<S, ES, AS>
where
    S: AsRef<str>,
    for<'a> &'a ES: IntoIterator<Item = &'a Element<S, ES, AS>>,
    for<'a> &'a AS: IntoIterator<Item = &'a Attribute<S>>,
{
    /// Writes the element content.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write(&self, output: &mut impl Write) -> io::Result<()> {
        match self {
            Self::Text(text) => text.write(output),
            Self::Elements(elements, _) => {
                for child in elements {
                    child.write(output)?;
                }
                Ok(())
            }
        }
    }
}
