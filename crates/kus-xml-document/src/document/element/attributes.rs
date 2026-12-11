mod attribute;
mod namespace;
pub use attribute::{
    Attribute, AttributeName, AttributeValue, InvalidAttributeNameError, InvalidAttributeValueError,
};
pub use namespace::{InvalidNamespaceDeclarationError, NamespaceDeclaration};

use crate::Writable;
use core::fmt;

/// A collection of attributes written in order.
///
/// ```xml
/// <root lang="en" xmlns:p="urn:p">text</root>
/// ```
///
/// In this example the attributes are `lang="en"` and `xmlns:p="urn:p"`.
/// Implementations are expected to conform to the XML specification and to
/// handle attribute-name collisions.
pub trait Attributes {
    /// Writes the attributes into `write`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    fn write<W: fmt::Write>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result;
}

impl Attributes for () {
    fn write<W: fmt::Write>(&self, _: &mut WriteAttributes<'_, W>) -> fmt::Result {
        Ok(())
    }
}

impl<Name, Value> Attributes for &[Attribute<Name, Value>]
where
    Name: Writable,
    Value: AsRef<str>,
{
    fn write<W: fmt::Write>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        for attribute in *self {
            write.attribute(attribute)?;
        }

        Ok(())
    }
}

impl<Name, Value, const N: usize> Attributes for [Attribute<Name, Value>; N]
where
    Name: Writable,
    Value: AsRef<str>,
{
    fn write<W: fmt::Write>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        for attribute in self {
            write.attribute(attribute)?;
        }

        Ok(())
    }
}

impl<A: Attributes, B: Attributes> Attributes for (A, B) {
    fn write<W: fmt::Write>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        self.0.write(write)?;
        self.1.write(write)
    }
}

/// Writes attributes into an underlying sink.
#[derive(Debug, PartialEq, Eq)]
pub struct WriteAttributes<'w, W> {
    write: &'w mut W,
}

impl<'w, W: fmt::Write> WriteAttributes<'w, W> {
    /// Creates a write around `write`.
    pub fn new(write: &'w mut W) -> Self {
        Self { write }
    }

    /// Writes one attribute preceded by a space.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    pub fn attribute<Name, Value>(&mut self, attribute: &Attribute<Name, Value>) -> fmt::Result
    where
        Name: Writable,
        Value: AsRef<str>,
    {
        attribute.write(&mut *self.write)
    }

    /// Writes one namespace declaration preceded by a space.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    pub fn namespace<Prefix, Uri>(
        &mut self,
        declaration: &NamespaceDeclaration<Prefix, Uri>,
    ) -> fmt::Result
    where
        Prefix: AsRef<str>,
        Uri: AsRef<str>,
    {
        Writable::write(declaration, &mut *self.write)
    }
}
