use std::fmt::{self, Write};

use crate::{AttributeValue, Writable};

/// The `<?xml ... ?>` declaration at the start of a document.
///
/// [`DocumentDeclaration::default()`] uses version `1.0` and encoding `UTF-8`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentDeclaration<Version = &'static str, Encoding = &'static str> {
    /// Value of the `version` pseudo-attribute.
    pub version: AttributeValue<Version>,
    /// Value of the `encoding` pseudo-attribute.
    pub encoding: AttributeValue<Encoding>,
}

impl Default for DocumentDeclaration<&'static str, &'static str> {
    fn default() -> Self {
        Self {
            version: AttributeValue::unchecked("1.0"),
            encoding: AttributeValue::unchecked("UTF-8"),
        }
    }
}

impl<Version, Encoding> Writable for DocumentDeclaration<Version, Encoding>
where
    Version: AsRef<str> + Copy,
    Encoding: AsRef<str> + Copy,
{
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_str("<?xml version=")?;
        self.version.write(write)?;
        write.write_str(" encoding=")?;
        self.encoding.write(write)?;
        write.write_str("?>")
    }
}
