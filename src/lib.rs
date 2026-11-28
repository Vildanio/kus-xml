//! # kus-xml
//!
//! A declarative, zero-copy XML writer. Validated values are streamed directly
//! into any [`AsyncWrite`]; no DOM or intermediate buffer is built.
//!
//! ```
//! use core::{future::Future, task::{Context, Poll, Waker}};
//!
//! use kus_xml::{
//!     Attribute, AttributeName, AttributeValue, Document, DocumentDeclaration, Element,
//!     ElementName, TextContent, Writable, XmlEncoding, XmlVersion,
//! };
//!
//! fn block_on<F: Future>(future: F) -> F::Output {
//!     let mut future = Box::pin(future);
//!     let waker = Waker::noop();
//!     let mut context = Context::from_waker(waker);
//!     loop {
//!         if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
//!             return output;
//!         }
//!     }
//! }
//!
//! let document = Document {
//!     declaration: Some(DocumentDeclaration {
//!         version: XmlVersion::try_from("1.0").unwrap(),
//!         encoding: XmlEncoding::try_from("UTF-8").unwrap(),
//!         standalone: None,
//!     }),
//!     prolog: (),
//!     root: Element {
//!         name: ElementName::try_from("greeting").unwrap(),
//!         attributes: [Attribute {
//!             name: AttributeName::try_from("lang").unwrap(),
//!             value: AttributeValue::try_from("en & \"fr\"").unwrap(),
//!         }],
//!         content: TextContent::Unescaped("Hello & goodbye"),
//!     },
//!     epilog: (),
//! };
//!
//! let mut output = String::new();
//! block_on(document.write(&mut output)).unwrap();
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
//! [`Comment`] and [`ProcessingInstruction`] write `<!--...-->` and
//! `<?target data?>` markup; their constructors validate the content before it
//! is streamed. XML allows them in a document prolog or epilog, expressed by
//! [`DocumentNode`] and the [`Document::prolog`] / [`Document::epilog`] fields,
//! and inside an element through the [`Content`] trait.
//!
//! [`Content`] implementations describe element content; `()` represents no
//! content, while arrays and slices write their items in order. See the README
//! for nested-element examples.

#![no_std]

pub mod str;

mod document;

pub use document::*;
pub use str::*;

use core::{fmt, future::Future};

/// A minimal asynchronous output sink.
///
/// Implement this trait for a custom sink, or use the blanket implementation
/// for [`fmt::Write`] sinks such as `String`. The returned futures borrow the
/// sink; the caller decides when and where to poll them.
pub trait AsyncWrite {
    /// Writes `value` into the sink.
    ///
    /// # Errors
    ///
    /// Returns an error if the sink fails.
    fn write_str(&mut self, value: &str) -> impl Future<Output = fmt::Result> + '_;

    /// Writes `value` as UTF-8 into the sink.
    ///
    /// # Errors
    ///
    /// Returns an error if the sink fails.
    fn write_char(&mut self, value: char) -> impl Future<Output = fmt::Result> + '_ {
        async move {
            let mut buffer = [0; 4];
            self.write_str(value.encode_utf8(&mut buffer)).await
        }
    }
}

impl<W: fmt::Write> AsyncWrite for W {
    fn write_str(&mut self, value: &str) -> impl Future<Output = fmt::Result> + '_ {
        core::future::ready(fmt::Write::write_str(self, value))
    }

    fn write_char(&mut self, value: char) -> impl Future<Output = fmt::Result> + '_ {
        core::future::ready(fmt::Write::write_char(self, value))
    }
}

/// Something that can write itself into an [`AsyncWrite`].
#[expect(
    async_fn_in_trait,
    reason = "the crate does not require Send futures; the caller chooses the executor"
)]
pub trait Writable {
    /// Writes this value into `write`.
    ///
    /// The returned future must be polled by the caller's executor. The crate
    /// does not spawn tasks or depend on a runtime.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result;
}

impl Writable for &str {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_str(self).await
    }
}

impl Writable for char {
    async fn write<W: AsyncWrite>(&self, write: &mut W) -> fmt::Result {
        write.write_char(*self).await
    }
}
