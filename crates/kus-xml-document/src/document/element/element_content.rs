use crate::{Attributes, Comment, Element, ProcessingInstruction, TextContent, Writable};
use core::fmt;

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
pub trait ElementContent {
    /// Writes the described content into `write`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    fn write<W: fmt::Write>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result;
}

impl ElementContent for () {
    fn write<W: fmt::Write>(&self, _: &mut WriteElementContent<'_, W>) -> fmt::Result {
        Ok(())
    }
}

impl<Name, Attrs, C> ElementContent for Element<Name, Attrs, C>
where
    Name: Writable,
    Attrs: Attributes,
    C: crate::ElementContent,
{
    fn write<W: fmt::Write>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        write.element(self)
    }
}

impl<T: AsRef<str>> ElementContent for TextContent<T> {
    fn write<W: fmt::Write>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        write.text(self)
    }
}

impl<S: AsRef<str>> ElementContent for Comment<S> {
    fn write<W: fmt::Write>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        write.comment(self)
    }
}

impl<Target: AsRef<str>, Data: AsRef<str>> ElementContent for ProcessingInstruction<Target, Data> {
    fn write<W: fmt::Write>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        write.processing_instruction(self)
    }
}

impl<T: ElementContent> ElementContent for &[T] {
    fn write<W: fmt::Write>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        for node in *self {
            node.write(write)?;
        }

        Ok(())
    }
}

impl<T: ElementContent, const N: usize> ElementContent for [T; N] {
    fn write<W: fmt::Write>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        for node in self {
            node.write(write)?;
        }

        Ok(())
    }
}

/// Writes element content nodes into an underlying sink.
#[derive(Debug, PartialEq, Eq)]
pub struct WriteElementContent<'w, W> {
    write: &'w mut W,
}

impl<'w, W: fmt::Write> WriteElementContent<'w, W> {
    /// Creates a write around `write`.
    pub fn new(write: &'w mut W) -> Self {
        Self { write }
    }

    /// Writes the borrowed `element`.
    ///
    /// # Errors
    ///
    /// Returns an error if `write` fails.
    pub fn element<Name, Attrs, C>(&mut self, element: &Element<Name, Attrs, C>) -> fmt::Result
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
    pub fn text<T>(&mut self, text: &TextContent<T>) -> fmt::Result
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
