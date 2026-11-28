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

use core::fmt;
use std::fmt::Write;

pub use document::*;
pub use xml_str::*;

// fn test(write: &mut impl Write) -> fmt::Result {
//     let declaration = DocumentDeclaration {
//         version: "1.0",
//         encoding: "utf-8",
//     };
//
//     write_document(write, Some(declaration), |root| {
//         root.text_element(
//             "quiz",
//             |attributes| {
//                 attributes.attribute(Attribute {
//                     name: AttributeName::unchecked("df"),
//                     value: AttributeValue::unchecked("hgn"),
//                 })
//             },
//             "df",
//         )?;
//         root.content_element(
//             "parent",
//             |_| Ok(()),
//             |content| content.text_element("child1", |_| Ok(()), "this"),
//         )
//     })
// }
//
// fn test2() -> impl Writable {
//     Document {
//         declaration: Some(DocumentDeclaration {
//             version: AttributeValue::unchecked("1.0"),
//             encoding: AttributeValue::unchecked("utf-8"),
//         }),
//         root: Element {
//             name: AttributeName::unchecked("quiz"),
//             attributes: (),
//             content: ElementContent::None,
//         },
//     }
// }

/// Something that can write into `fmt::Write`.
pub trait Writable {
    fn write(&self, write: &mut impl Write) -> fmt::Result;
}

impl<'a> Writable for &'a str {
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_str(self)
    }
}

impl Writable for char {
    fn write(&self, write: &mut impl Write) -> fmt::Result {
        write.write_char(*self)
    }
}

//
// impl<T: Elements> Writable for T {
//     fn write(&self, write: &mut impl Write) -> fmt::Result {
//         <T as Elements>::write(&self, &mut ElementsWriter::new(write))
//     }
// }
