use core::fmt;

use crate::{AsyncWrite, Writable};
use kus_xml_str::{XmlEncoding, XmlVersion};

/// The `<?xml ... ?>` declaration at the start of a document.
///
/// ```xml
/// <?xml version="1.0" encoding="UTF-8" standalone="yes"?>
/// ```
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
///
/// ```xml
/// standalone="yes"
/// ```
#[expect(
    clippy::exhaustive_enums,
    reason = "the XML declaration defines exactly the yes and no values, so the enum is a closed set"
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standalone {
    /// Corresponds to `standalone="yes"`.
    Yes,
    /// Corresponds to `standalone="no"`.
    No,
}

impl Writable for Standalone {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write
            .write_str(match self {
                Self::Yes => "yes",
                Self::No => "no",
            })
            .await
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
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str("<?xml version=\"").await?;
        write.write_str(self.version.as_str()).await?;
        write.write_str("\" encoding=\"").await?;
        write.write_str(self.encoding.as_str()).await?;
        write.write_char('"').await?;

        if let Some(standalone) = self.standalone {
            write.write_str(" standalone=\"").await?;
            standalone.write(write).await?;
            write.write_char('"').await?;
        }

        write.write_str("?>").await
    }
}
