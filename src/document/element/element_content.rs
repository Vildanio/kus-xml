use crate::{
    AsyncWrite, Attributes, Comment, Element, ProcessingInstruction, TextContent, Writable,
};
use core::{fmt, future::Future};

/// Content that can be written inside an [`Element`].
///
/// ```xml
/// <root>text<!--note--><child></child></root>
/// ```
///
/// `()` writes nothing; arrays and slices of any type implementing [`ElementContent`]
/// write every node in order. [`TextContent`], [`Element`], [`Comment`] and
/// [`ProcessingInstruction`] implement this trait, so callers can also define
/// their own enum to interleave different kinds of nodes.
#[expect(
    async_fn_in_trait,
    reason = "the crate does not require Send futures; the caller chooses the executor"
)]
pub trait ElementContent {
    /// Writes the described content into `write`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    async fn write<W: AsyncWrite>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result;
}

impl ElementContent for () {
    fn write<W: AsyncWrite>(
        &self,
        _: &mut WriteElementContent<'_, W>,
    ) -> impl Future<Output = fmt::Result> {
        core::future::ready(Ok(()))
    }
}

impl<Name, Attrs, C> ElementContent for Element<Name, Attrs, C>
where
    Name: Writable,
    Attrs: Attributes,
    C: crate::ElementContent,
{
    async fn write<W: AsyncWrite>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        write.element(self).await
    }
}

impl<T: AsRef<str>> ElementContent for TextContent<T> {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        write.text(self).await
    }
}

impl<S: AsRef<str>> ElementContent for Comment<S> {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        write.comment(self).await
    }
}

impl<Target: AsRef<str>, Data: AsRef<str>> ElementContent for ProcessingInstruction<Target, Data> {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        write.processing_instruction(self).await
    }
}

impl<T: ElementContent> ElementContent for &[T] {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        for node in *self {
            node.write(write).await?;
        }

        Ok(())
    }
}

impl<T: ElementContent, const N: usize> ElementContent for [T; N] {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        for node in self {
            node.write(write).await?;
        }

        Ok(())
    }
}

/// Writes element content nodes into an underlying sink.
#[derive(Debug, PartialEq, Eq)]
pub struct WriteElementContent<'w, W> {
    write: &'w mut W,
}

impl<'w, W: AsyncWrite> WriteElementContent<'w, W> {
    /// Creates a write around `write`.
    pub fn new(write: &'w mut W) -> Self {
        Self { write }
    }

    /// Writes the borrowed `element`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    pub fn element<'a, Name, Attrs, C>(
        &'a mut self,
        element: &'a Element<Name, Attrs, C>,
    ) -> impl Future<Output = fmt::Result> + 'a
    where
        Name: Writable,
        Attrs: Attributes,
        C: crate::ElementContent,
    {
        Writable::write(element, &mut *self.write)
    }

    /// Writes the borrowed `text`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    pub fn text<'a, T>(
        &'a mut self,
        text: &'a TextContent<T>,
    ) -> impl Future<Output = fmt::Result> + 'a
    where
        T: AsRef<str>,
    {
        Writable::write(text, &mut *self.write)
    }

    /// Writes the borrowed `comment`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    pub fn comment<'a, S>(
        &'a mut self,
        comment: &'a Comment<S>,
    ) -> impl Future<Output = fmt::Result> + 'a
    where
        S: AsRef<str>,
    {
        Writable::write(comment, &mut *self.write)
    }

    /// Writes the borrowed processing `instruction`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    pub fn processing_instruction<'a, Target, Data>(
        &'a mut self,
        instruction: &'a ProcessingInstruction<Target, Data>,
    ) -> impl Future<Output = fmt::Result> + 'a
    where
        Target: AsRef<str>,
        Data: AsRef<str>,
    {
        Writable::write(instruction, &mut *self.write)
    }
}
