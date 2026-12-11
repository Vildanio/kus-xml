//! Allocation-free composition of attributes, content and document nodes.

use core::fmt;

use kus_xml_document::{
    Attribute, Attributes, DocumentNode, ElementContent, WriteAttributes, WriteDocumentNode,
    WriteElementContent,
};

/// Two values written in order.
///
/// The builder uses `Pair` to accumulate nodes without allocation: each added
/// node nests the current value and the new node, and the same type is accepted
/// by `kus-xml-document` as attributes, element content or document-level nodes.
#[derive(Debug)]
pub struct Pair<A, B> {
    first: A,
    second: B,
}

impl<A, B> Pair<A, B> {
    /// Pairs `first` and `second`.
    pub(crate) fn new(first: A, second: B) -> Self {
        Self { first, second }
    }
}

impl<A, B> Attributes for Pair<A, B>
where
    A: Attributes,
    B: Attributes,
{
    fn write<W: fmt::Write>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        Attributes::write(&self.first, &mut *write)?;
        Attributes::write(&self.second, write)
    }
}

impl<A, B> ElementContent for Pair<A, B>
where
    A: ElementContent,
    B: ElementContent,
{
    fn write<W: fmt::Write>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        ElementContent::write(&self.first, &mut *write)?;
        ElementContent::write(&self.second, write)
    }
}

impl<A, B> DocumentNode for Pair<A, B>
where
    A: DocumentNode,
    B: DocumentNode,
{
    fn write<W: fmt::Write>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        DocumentNode::write(&self.first, &mut *write)?;
        DocumentNode::write(&self.second, write)
    }
}

/// A single attribute wrapped so it can be accumulated as an `Attributes`
/// value.
#[derive(Debug)]
pub struct AttributeItem<'a> {
    attribute: Attribute<&'a str, &'a str>,
}

impl<'a> AttributeItem<'a> {
    /// Wraps a validated attribute.
    pub(crate) fn new(attribute: Attribute<&'a str, &'a str>) -> Self {
        Self { attribute }
    }
}

impl Attributes for AttributeItem<'_> {
    fn write<W: fmt::Write>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        write.attribute(&self.attribute)
    }
}
