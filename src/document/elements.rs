mod element;
pub use element::*;

use crate::{AsyncWrite, Writable};
use core::{fmt, future::Future};

/// Describes a collection of child elements.
///
/// `()` writes nothing; arrays and slices of [`Element`] write every element in
/// order.
#[expect(
    async_fn_in_trait,
    reason = "the crate does not require Send futures; the caller chooses the executor"
)]
pub trait Elements {
    /// Writes the described elements into `writer`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    async fn write<W: AsyncWrite>(&self, writer: &mut WriteElements<'_, W>) -> fmt::Result;
}

impl Elements for () {
    fn write<W: AsyncWrite>(
        &self,
        _: &mut WriteElements<'_, W>,
    ) -> impl Future<Output = fmt::Result> {
        core::future::ready(Ok(()))
    }
}

impl<Name, Attrs, Text, Elem> Elements for &[Element<Name, Attrs, Text, Elem>]
where
    Name: Writable,
    Text: AsRef<str>,
    Attrs: Attributes,
    Elem: Elements,
{
    async fn write<W: AsyncWrite>(&self, writer: &mut WriteElements<'_, W>) -> fmt::Result {
        for element in *self {
            writer.element(element).await?;
        }

        Ok(())
    }
}

impl<Name, Attrs, Text, Elem, const N: usize> Elements for [Element<Name, Attrs, Text, Elem>; N]
where
    Name: Writable,
    Text: AsRef<str>,
    Attrs: Attributes,
    Elem: Elements,
{
    async fn write<W: AsyncWrite>(&self, writer: &mut WriteElements<'_, W>) -> fmt::Result {
        for element in self {
            writer.element(element).await?;
        }

        Ok(())
    }
}

/// Writes elements into an underlying sink.
#[derive(Debug, PartialEq, Eq)]
pub struct WriteElements<'w, W> {
    write: &'w mut W,
}

impl<'w, W: AsyncWrite> WriteElements<'w, W> {
    /// Creates a writer around `write`.
    pub fn new(write: &'w mut W) -> Self {
        Self { write }
    }

    /// Writes the borrowed `element`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    pub fn element<'a, Name, Text, Attrs, Elem>(
        &'a mut self,
        element: &'a Element<Name, Attrs, Text, Elem>,
    ) -> impl Future<Output = fmt::Result> + 'a
    where
        Name: Writable,
        Text: AsRef<str>,
        Attrs: Attributes,
        Elem: Elements,
    {
        element.write(&mut *self.write)
    }
}
