mod attributes;
mod content;

use std::fmt::{self, Write};

pub use attributes::*;
pub use content::*;

use crate::Writable;

/// An XML element: a name, validated attributes and its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element<Name, Attrs, Text, Elem> {
    /// Element name; must be a valid XML `Name`.
    pub name: Name,
    /// Attributes, written in order without duplicate validation.
    pub attributes: Attrs,
    /// Text or child elements, chosen by the [`ElementContent`] enum.
    pub content: ElementContent<Text, Elem>,
}

impl<Name, Attrs, Text, Elem> Writable for Element<Name, Attrs, Text, Elem>
where
    Name: Writable,
    Text: AsRef<str>,
    Attrs: Attributes,
    Elem: Elements,
{
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_str("<")?;
        self.name.write(write)?;

        self.attributes
            .write(&mut WriteAttributes::new(&mut *write))?;

        write.write_str(">")?;

        self.content.write(write)?;

        write.write_str("</")?;
        self.name.write(write)?;
        write.write_char('>')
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

/// Describes the content of an element or a document root.
pub trait Elements {
    /// Writes the described elements into `writer`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying formatter fails.
    fn write<W>(&self, writer: &mut WriteElements<W>) -> fmt::Result;
}
