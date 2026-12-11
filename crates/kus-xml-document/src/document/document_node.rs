use core::fmt;

use crate::{Comment, ProcessingInstruction, Writable};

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
pub trait DocumentNode {
    /// Writes the described nodes into `write`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    fn write<W: fmt::Write>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result;
}

impl DocumentNode for () {
    fn write<W: fmt::Write>(&self, _: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        Ok(())
    }
}

impl<S: AsRef<str>> DocumentNode for Comment<S> {
    fn write<W: fmt::Write>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        write.comment(self)
    }
}

impl<Target: AsRef<str>, Data: AsRef<str>> DocumentNode for ProcessingInstruction<Target, Data> {
    fn write<W: fmt::Write>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        write.processing_instruction(self)
    }
}

impl<T: DocumentNode> DocumentNode for &[T] {
    fn write<W: fmt::Write>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        for node in *self {
            node.write(write)?;
        }

        Ok(())
    }
}

impl<T: DocumentNode, const N: usize> DocumentNode for [T; N] {
    fn write<W: fmt::Write>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        for node in self {
            node.write(write)?;
        }

        Ok(())
    }
}

/// Writes document-level nodes into an underlying sink.
#[derive(Debug, PartialEq, Eq)]
pub struct WriteDocumentNode<'w, W> {
    write: &'w mut W,
}

impl<'w, W: fmt::Write> WriteDocumentNode<'w, W> {
    /// Creates a write around `write`.
    pub fn new(write: &'w mut W) -> Self {
        Self { write }
    }

    /// Writes the borrowed `comment`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    pub fn comment<S>(&mut self, comment: &Comment<S>) -> fmt::Result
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
    pub fn processing_instruction<Target, Data>(
        &mut self,
        instruction: &ProcessingInstruction<Target, Data>,
    ) -> fmt::Result
    where
        Target: AsRef<str>,
        Data: AsRef<str>,
    {
        Writable::write(instruction, &mut *self.write)
    }
}
