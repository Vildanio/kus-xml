//! # kus-xml
//!
//! A declarative, zero-copy XML writer. Validated values are streamed directly
//! into any [`std::fmt::Write`]; no DOM or intermediate buffer is built.
//!
//! ```
//! use kus_xml::{
//!     Attribute, AttributeName, AttributeValue, Document, DocumentDeclaration, Element,
//!     ElementContent, ElementName, TextContent, Writable, XmlEncoding, XmlVersion,
//! };
//!
//! let document = Document {
//!     declaration: Some(DocumentDeclaration {
//!         version: XmlVersion::try_from("1.0").unwrap(),
//!         encoding: XmlEncoding::try_from("UTF-8").unwrap(),
//!         standalone: None,
//!     }),
//!     root: Element {
//!         name: ElementName::try_from("greeting").unwrap(),
//!         attributes: [Attribute {
//!             name: AttributeName::try_from("lang").unwrap(),
//!             value: AttributeValue::try_from("en & \"fr\"").unwrap(),
//!         }],
//!         content: ElementContent::<&str, ()>::Text(TextContent::Unescaped("Hello & goodbye")),
//!     },
//! };
//!
//! let mut output = String::new();
//! document.write(&mut output).unwrap();
//! assert_eq!(
//!     output,
//!     "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
//!      <greeting lang=\"en &amp; &quot;fr&quot;\">Hello &amp; goodbye</greeting>"
//! );
//! ```
//!
//! [`DocumentDeclaration::default()`] produces the common XML 1.0 / UTF-8
//! declaration without a `standalone` pseudo-attribute. [`XmlVersion`] and
//! [`XmlEncoding`] validate the declaration pseudo-attributes at construction
//! time.
//! [`TextContent::Unescaped`] escapes `&`, `<` and `>` while writing, while
//! [`TextContent::Escaped`] writes pre-escaped text verbatim.
//!
//! [`Elements`] implementations describe child collections used by
//! [`ElementContent::Elements`]; `()` represents no children. See the README
//! for nested-element examples.

mod document;
mod xml_name;
mod xml_str;

pub use document::*;
pub use xml_name::*;
pub use xml_str::*;

use core::fmt;
use std::fmt::Write;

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
