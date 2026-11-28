use std::fmt::{self, Write};

use crate::{Elements, Writable, WriteElements};

/// Content of an element: either escaped text or borrowed child elements.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ElementContent<Text, Elem> {
    None,
    Text(TextContent<Text>),
    Elements(Elem),
}

impl<Text, Elem> Writable for ElementContent<Text, Elem>
where
    Text: AsRef<str>,
    Elem: Elements,
{
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        match self {
            ElementContent::None => Ok(()),
            ElementContent::Text(text) => text.write(write),
            ElementContent::Elements(elements) => elements.write(&mut WriteElements { write }),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextContent<T>(pub T);

impl<T> Writable for TextContent<T>
where
    T: AsRef<str>,
{
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        let value = self.0.as_ref();

        for c in value.chars() {
            match c {
                '&' => write.write_str("&amp;")?,
                '<' => write.write_str("&lt;")?,
                '>' => write.write_str("&gt;")?,
                c => {
                    let mut buf = [0_u8; 4];
                    let encoded = c.encode_utf8(&mut buf);
                    write.write_str(encoded)?;
                }
            }
        }
        Ok(())
    }
}
