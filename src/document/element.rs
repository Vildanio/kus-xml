mod attributes;
mod content;

use std::fmt::{self, Write};

pub use attributes::*;
pub use content::*;

use crate::Writable;

/// An XML element: a name, validated attributes and its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element<Name, Attrs, Text, Elem> {
    pub name: Name,
    pub attributes: Attrs,
    pub content: ElementContent<Text, Elem>,
}

impl<Name, Attrs, Text, Elem> Writable for Element<Name, Attrs, Text, Elem>
where
    Name: Writable,
    Text: AsRef<str>,
    Attrs: Attributes,
    Elem: Elements,
{
    fn write(&self, mut write: &mut impl Write) -> fmt::Result {
        // open tag
        write.write_str("<")?;
        self.name.write(write)?;

        self.attributes
            .write(&mut WriteAttributes::new(&mut write))?;

        write.write_str(">")?;

        // content
        self.content.write(write)?;

        // close tag
        write.write_str("</")?;
        self.name.write(write)?;
        write.write_char('>')
    }
}

pub struct WriteElements<W> {
    write: W,
}

impl<W: Write> WriteElements<W> {
    pub fn new(write: W) -> Self {
        Self { write }
    }

    pub fn element<Text: AsRef<str>, Elems: Elements>(
        &mut self,
        name: &str,
        attributes: impl Attributes,
        content: ElementContent<Text, Elems>,
    ) -> fmt::Result {
        Element {
            name,
            attributes,
            content,
        }
        .write(&mut self.write)
    }
}

pub trait Elements {
    fn write<W>(&self, writer: &mut WriteElements<W>) -> fmt::Result;
}
