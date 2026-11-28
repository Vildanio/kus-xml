mod element;
pub use element::*;

use crate::Writable;
use core::fmt::{self, Write};

/// Describes a collection of child elements.
///
/// `()` writes nothing; arrays and slices of [`Element`] write every element in
/// order.
pub trait Elements {
    /// Writes the described elements into `writer`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying formatter fails.
    fn write<W: Write>(&self, writer: &mut WriteElements<W>) -> fmt::Result;
}

impl Elements for () {
    fn write<W: Write>(&self, _: &mut WriteElements<W>) -> fmt::Result {
        Ok(())
    }
}

impl<Name, Attrs, Text, Elem> Elements for &[Element<Name, Attrs, Text, Elem>]
where
    Name: Writable,
    Text: AsRef<str>,
    Attrs: Attributes,
    Elem: Elements,
{
    fn write<W: Write>(&self, writer: &mut WriteElements<W>) -> fmt::Result {
        for element in *self {
            writer.element(element)?;
        }

        Ok(())
    }
}

impl<Name, Attrs, Text, Elem, const N: usize> Elements for [Element<Name, Attrs, Text, Elem>; N]
where
    Name: Writable,
    Text: AsRef<str>,
    Attrs: Attributes,
    Elem: Elements,
{
    fn write<W: Write>(&self, writer: &mut WriteElements<W>) -> fmt::Result {
        for element in self {
            writer.element(element)?;
        }

        Ok(())
    }
}

/// Writes elements into an underlying formatter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteElements<W> {
    write: W,
}

impl<W: Write> WriteElements<W> {
    /// Creates a writer around `write`.
    pub fn new(write: W) -> Self {
        Self { write }
    }

    /// Writes the borrowed `element`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    pub fn element<Name, Text, Attrs, Elem>(
        &mut self,
        element: &Element<Name, Attrs, Text, Elem>,
    ) -> fmt::Result
    where
        Name: Writable,
        Text: AsRef<str>,
        Attrs: Attributes,
        Elem: Elements,
    {
        element.write(&mut self.write)
    }
}
