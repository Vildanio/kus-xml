use core::{fmt, future::Future};

use crate::{AsyncWrite, Comment, ProcessingInstruction, Writable};

/// A node that can be written in a document prolog or epilog.
///
/// ```xml
/// <!--before--><root></root><?after data?>
/// ```
///
/// XML permits comments and processing instructions around the document element,
/// but not character data or additional elements. [`Comment`] and
/// [`ProcessingInstruction`] implement this trait; collections of them and
/// custom enums can implement it to control their order.
#[expect(
    async_fn_in_trait,
    reason = "the crate does not require Send futures; the caller chooses the executor"
)]
pub trait DocumentNode {
    /// Writes the described nodes into `write`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    async fn write<W: AsyncWrite>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result;
}

impl DocumentNode for () {
    fn write<W: AsyncWrite>(
        &self,
        _: &mut WriteDocumentNode<'_, W>,
    ) -> impl Future<Output = fmt::Result> {
        core::future::ready(Ok(()))
    }
}

impl<S: AsRef<str>> DocumentNode for Comment<S> {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        write.comment(self).await
    }
}

impl<Target: AsRef<str>, Data: AsRef<str>> DocumentNode for ProcessingInstruction<Target, Data> {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        write.processing_instruction(self).await
    }
}

impl<T: DocumentNode> DocumentNode for &[T] {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        for node in *self {
            node.write(write).await?;
        }

        Ok(())
    }
}

impl<T: DocumentNode, const N: usize> DocumentNode for [T; N] {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        for node in self {
            node.write(write).await?;
        }

        Ok(())
    }
}

/// Writes document-level nodes into an underlying sink.
#[derive(Debug, PartialEq, Eq)]
pub struct WriteDocumentNode<'w, W> {
    write: &'w mut W,
}

impl<'w, W: AsyncWrite> WriteDocumentNode<'w, W> {
    /// Creates a write around `write`.
    pub fn new(write: &'w mut W) -> Self {
        Self { write }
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
