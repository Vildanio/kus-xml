use core::fmt;

use crate::{AsyncWrite, Writable};

/// Character data, either already escaped or escaped while writing.
///
/// ```xml
/// <note>Hello &amp; goodbye</note>
/// ```
///
/// In this example the character data is `Hello &amp; goodbye`. Both variants
/// store `T` as-is; the caller must ensure it contains only characters allowed
/// by XML 1.0.
#[expect(
    clippy::exhaustive_enums,
    reason = "escaped and unescaped are the only ways to supply character data, so the enum is a closed set"
)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextContent<T = &'static str> {
    /// Pre-escaped text, written verbatim.
    Escaped(T),
    /// Raw text; `&`, `<` and `>` are escaped during writing.
    Unescaped(T),
}

impl<T> Writable for TextContent<T>
where
    T: AsRef<str>,
{
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        match self {
            TextContent::Escaped(escaped) => write.write_str(escaped.as_ref()).await,
            TextContent::Unescaped(unescaped) => {
                for c in unescaped.as_ref().chars() {
                    match c {
                        '&' => write.write_str("&amp;").await?,
                        '<' => write.write_str("&lt;").await?,
                        '>' => write.write_str("&gt;").await?,
                        c => write.write_char(c).await?,
                    }
                }
                Ok(())
            }
        }
    }
}
