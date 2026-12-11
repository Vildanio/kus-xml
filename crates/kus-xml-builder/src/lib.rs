#![doc = include_str!("../README.md")]
#![no_std]

/// Validation failures returned by the builder.
mod error;

/// Allocation-free composition of attributes, content and document nodes.
mod pair;

/// Fluent builder for a single XML element.
mod element;

/// Fluent builder for a whole XML document.
mod document;

/// Validation errors raised while building a document.
pub use error::Error;

/// Value pairs and attribute wrappers used to accumulate nodes without
/// allocation.
pub use pair::{AttributeItem, Pair};

/// Fluent builder for a single element.
pub use element::ElementBuilder;

/// Fluent document builder and the document type it produces.
pub use document::{BuiltDocument, DocumentBuilder, DocumentRootBuilder};
