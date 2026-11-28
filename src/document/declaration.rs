mod encoding;
mod version;

pub use encoding::{InvalidXmlEncodingError, XmlEncoding};
pub use version::{InvalidXmlVersionError, XmlVersion};

use std::fmt::{self, Write};

use crate::Writable;

/// The `<?xml ... ?>` declaration at the start of a document.
///
/// [`DocumentDeclaration::default()`] uses version `1.0`, encoding `UTF-8` and
/// no `standalone` pseudo-attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DocumentDeclaration<Version = &'static str, Encoding = &'static str> {
    /// Value of the `version` pseudo-attribute.
    pub version: XmlVersion<Version>,
    /// Value of the `encoding` pseudo-attribute.
    pub encoding: XmlEncoding<Encoding>,
    /// Value of the optional `standalone` pseudo-attribute.
    pub standalone: Option<Standalone>,
}

/// Value of the `standalone` pseudo-attribute of an XML declaration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standalone {
    /// Corresponds to `standalone="yes"`.
    Yes,
    /// Corresponds to `standalone="no"`.
    No,
}

impl Writable for Standalone {
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_str(match self {
            Self::Yes => "yes",
            Self::No => "no",
        })
    }
}

impl Default for DocumentDeclaration<&'static str, &'static str> {
    fn default() -> Self {
        Self {
            version: XmlVersion::unchecked("1.0"),
            encoding: XmlEncoding::unchecked("UTF-8"),
            standalone: None,
        }
    }
}

impl<Version, Encoding> Writable for DocumentDeclaration<Version, Encoding>
where
    Version: AsRef<str> + Copy,
    Encoding: AsRef<str> + Copy,
{
    /// Writes the declaration.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_str("<?xml version=\"")?;
        write.write_str(self.version.as_str())?;
        write.write_str("\" encoding=\"")?;
        write.write_str(self.encoding.as_str())?;
        write.write_char('"')?;

        if let Some(standalone) = self.standalone {
            write.write_str(" standalone=\"")?;
            standalone.write(write)?;
            write.write_char('"')?;
        }

        write.write_str("?>")
    }
}
