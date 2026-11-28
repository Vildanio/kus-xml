use std::fmt::{self, Write};

use crate::{Attribute, AttributeName, AttributeValue, Writable, WriteAttributes};

/// The `<?xml ... ?>` declaration at the start of a document.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentDeclaration<Version, Encoding> {
    pub version: AttributeValue<Version>,
    pub encoding: AttributeValue<Encoding>,
}

impl<Version, Encoding> Writable for DocumentDeclaration<Version, Encoding>
where
    Version: AsRef<str> + Copy,
    Encoding: AsRef<str> + Copy,
{
    fn write(&self, mut write: &mut impl Write) -> fmt::Result {
        write.write_str("<?xml version=\"")?;

        let mut attributes = WriteAttributes::new(&mut write);

        attributes.attribute(Attribute {
            name: AttributeName::unchecked("version"),
            value: self.version,
        })?;
        attributes.attribute(Attribute {
            name: AttributeName::unchecked("encoding"),
            value: self.encoding,
        })?;

        write.write_str("\"?>")
    }
}
