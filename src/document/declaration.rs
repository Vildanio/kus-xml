use std::io::{self, Write};

use crate::{Attribute, AttributeName, AttributeValue, Attributes};

/// The `<?xml ... ?>` declaration at the start of a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentDecl<S> {
    /// XML version, for example `"1.0"`.
    pub version: AttributeValue<S>,
    /// Character encoding, for example `"UTF-8"`.
    pub encoding: AttributeValue<S>,
}

impl<S: AsRef<str>> DocumentDecl<S> {
    /// Writes the declaration. The XML declaration always uses double quotes.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write(self, output: &mut impl Write) -> io::Result<()>
    where
        S: for<'a> From<&'a str>,
    {
        output.write_all(b"<?xml version=\"")?;

        self.into_attributes().write(output)?;

        output.write_all(b"\"?>")
    }

    /// Returns attributes of this element.
    pub fn into_attributes(self) -> Attributes<[Attribute<S>; 2]>
    where
        S: for<'a> From<&'a str>,
    {
        Attributes::unchecked([
            Attribute {
                name: AttributeName::try_from(S::from("version")).unwrap(),
                value: self.version,
            },
            Attribute {
                name: AttributeName::try_from(S::from("encoding")).unwrap(),
                value: self.encoding,
            },
        ])
    }
}
