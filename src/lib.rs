//! # kus-xml
//!
//! A declarative, zero-copy XML writer. Validated values are streamed directly
//! into any [`std::fmt::Write`]; no DOM or intermediate buffer is built.
//!
//! ```
//! use kus_xml::{
//!     Attribute, AttributeName, AttributeValue, DocumentDeclaration, TextContent, Writable,
//! };
//!
//! let declaration = DocumentDeclaration {
//!     version: AttributeValue::try_from("1.0").unwrap(),
//!     encoding: AttributeValue::try_from("UTF-8").unwrap(),
//! };
//! let mut output = String::new();
//! declaration.write(&mut output).unwrap();
//! assert_eq!(output, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
//!
//! let attribute = Attribute {
//!     name: AttributeName::unchecked("lang"),
//!     value: AttributeValue::try_from("en & \"fr\"").unwrap(),
//! };
//! let mut element = String::from("<greeting");
//! attribute.write(&mut element).unwrap();
//! element.push('>');
//! TextContent::Unescaped("Hello & goodbye").write(&mut element).unwrap();
//! element.push_str("</greeting>");
//! assert_eq!(
//!     element,
//!     "<greeting lang=\"en &amp; &quot;fr&quot;\">Hello &amp; goodbye</greeting>"
//! );
//! ```
//!
//! [`DocumentDeclaration::default()`] produces the common XML 1.0 / UTF-8
//! declaration. [`TextContent::Unescaped`] escapes `&`, `<` and `>` while
//! writing, while [`TextContent::Escaped`] writes pre-escaped text verbatim.
//!
//! To write a whole [`Document`], implement [`Elements`] for a type describing
//! its root content and use that type as [`Document::root`]. See the README for
//! a complete example.

mod document;
mod xml_str;

use core::fmt;
use std::fmt::Write;

pub use document::*;
pub use xml_str::*;

/// Something that can write itself into a [`fmt::Write`].
pub trait Writable {
    /// Writes this value into `write`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    fn write(&self, write: &mut impl Write) -> fmt::Result;
}

impl Writable for &str {
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_str(self)
    }
}

impl Writable for char {
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_char(*self)
    }
}
