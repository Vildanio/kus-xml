#![doc = include_str!("../README.md")]
#![no_std]

mod document;

pub use document::*;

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
