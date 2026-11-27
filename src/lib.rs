//! # kus-xml
//!
//! A declarative, zero-copy XML writer. Build a [`Document`] from borrowed
//! strings and slices, then stream it into any [`std::io::Write`]:
//!
//! ```
//! use kus_xml::{
//!     Attribute, AttributeValue, Attributes, Document, DocumentDecl, Element, ElementContent,
//!     FormattingOptions, TextContent, XmlStr,
//! };
//!
//! let attributes = [Attribute {
//!     name: XmlStr::try_from("lang").unwrap(),
//!     value: AttributeValue::try_from("en").unwrap(),
//! }];
//! let document = Document {
//!     declaration: DocumentDecl {
//!         version: "1.0",
//!         encoding: "UTF-8",
//!     },
//!     root: Element {
//!         name: XmlStr::try_from("greeting").unwrap(),
//!         attributes: Attributes::try_from(attributes.as_slice()).unwrap(),
//!         content: ElementContent::Text(TextContent::try_from("Hello").unwrap()),
//!     },
//! };
//!
//! let mut output = Vec::new();
//! document
//!     .write(&mut output, &FormattingOptions::default())
//!     .unwrap();
//! assert_eq!(
//!     String::from_utf8(output).unwrap(),
//!     "<?xml version=\"1.0\" encoding=\"UTF-8\"?><greeting lang=\"en\">Hello</greeting>"
//! );
//! ```
//!
//! Validated strings and attribute collections are built with [`TryFrom`].

mod document;
mod xml_str;

pub use document::*;
pub use xml_str::*;
