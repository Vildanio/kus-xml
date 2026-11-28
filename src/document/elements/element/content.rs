use core::fmt;

use crate::{AsyncWrite, Elements, Writable, WriteElements};

/// Content of an element: either escaped text or borrowed child elements.
#[non_exhaustive]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum ElementContent<Text = &'static str, Elem = ()> {
    /// No content: the element is written as an empty start/end tag pair.
    #[default]
    None,
    /// Character data; see [`TextContent`] for its escaping modes.
    Text(TextContent<Text>),
    /// Child elements described by an [`Elements`] implementation.
    Elements(Elem),
}

impl<Text, Elem> Writable for ElementContent<Text, Elem>
where
    Text: AsRef<str>,
    Elem: Elements,
{
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        match self {
            ElementContent::None => Ok(()),
            ElementContent::Text(text) => text.write(write).await,
            ElementContent::Elements(elements) => {
                elements.write(&mut WriteElements::new(write)).await
            }
        }
    }
}

/// Character data, either already escaped or escaped while writing.
///
/// Both variants store `T` as-is; the caller must ensure it contains only
/// characters allowed by XML 1.0.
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
