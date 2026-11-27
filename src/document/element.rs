mod attributes;
mod content;
mod name;

use std::io::{self, Write};

pub use attributes::*;
pub use content::*;
pub use name::*;

/// An XML element: a name, validated attributes and its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Element<S, ES, AS> {
    /// Element name.
    pub name: ElementName<S>,
    /// Attributes; use [`Attributes::try_from`] to reject duplicate names.
    pub attributes: Attributes<AS>,
    /// Text or child elements, chosen by the [`ElementContent`] enum.
    pub content: ElementContent<S, ES, AS>,
}

impl<S, ES, AS> Element<S, ES, AS>
where
    S: AsRef<str>,
    for<'a> &'a ES: IntoIterator<Item = &'a Element<S, ES, AS>>,
    for<'a> &'a AS: IntoIterator<Item = &'a Attribute<S>>,
{
    /// Writes this element.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write(&self, output: &mut impl Write) -> io::Result<()> {
        output.write_all(b"<")?;
        self.name.write(output)?;
        self.attributes.write(output)?;
        output.write_all(b">")?;

        self.content.write(output)?;

        let name = self.name.as_str();
        write!(output, "</{name}>")
    }
}
