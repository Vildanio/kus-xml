mod attribute;
mod namespace;
pub use attribute::{
    Attribute, AttributeName, AttributeValue, InvalidAttributeNameError, InvalidAttributeValueError,
};
pub use namespace::{InvalidNamespaceDeclarationError, NamespaceDeclaration};

use crate::{AsyncWrite, Writable};
use core::{fmt, future::Future};

/// A collection of attributes written in order.
///
/// ```xml
/// <root lang="en" xmlns:p="urn:p">text</root>
/// ```
///
/// In this example the attributes are `lang="en"` and `xmlns:p="urn:p"`.
/// Implementations are expected to conform to the XML specification and to
/// handle attribute-name collisions.
#[expect(
    async_fn_in_trait,
    reason = "the crate does not require Send futures; the caller chooses the executor"
)]
pub trait Attributes {
    /// Writes the attributes into `write`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    async fn write<W: AsyncWrite>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result;
}

impl Attributes for () {
    fn write<W: AsyncWrite>(
        &self,
        _: &mut WriteAttributes<'_, W>,
    ) -> impl Future<Output = fmt::Result> {
        core::future::ready(Ok(()))
    }
}

impl<Name, Value> Attributes for &[Attribute<Name, Value>]
where
    Name: Writable,
    Value: AsRef<str>,
{
    async fn write<W: AsyncWrite>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        for attribute in *self {
            write.attribute(attribute).await?;
        }

        Ok(())
    }
}

impl<Name, Value, const N: usize> Attributes for [Attribute<Name, Value>; N]
where
    Name: Writable,
    Value: AsRef<str>,
{
    async fn write<W: AsyncWrite>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        for attribute in self {
            write.attribute(attribute).await?;
        }

        Ok(())
    }
}

impl<A: Attributes, B: Attributes> Attributes for (A, B) {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        self.0.write(write).await?;
        self.1.write(write).await
    }
}

/// Writes attributes into an underlying sink.
#[derive(Debug, PartialEq, Eq)]
pub struct WriteAttributes<'w, W> {
    write: &'w mut W,
}

impl<'w, W: AsyncWrite> WriteAttributes<'w, W> {
    /// Creates a write around `write`.
    pub fn new(write: &'w mut W) -> Self {
        Self { write }
    }

    /// Writes one attribute preceded by a space.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying sink fails.
    pub fn attribute<'a, Name, Value>(
        &'a mut self,
        attribute: &'a Attribute<Name, Value>,
    ) -> impl Future<Output = fmt::Result> + 'a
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
    pub fn namespace<'a, Prefix, Uri>(
        &'a mut self,
        declaration: &'a NamespaceDeclaration<Prefix, Uri>,
    ) -> impl Future<Output = fmt::Result> + 'a
    where
        Prefix: AsRef<str>,
        Uri: AsRef<str>,
    {
        Writable::write(declaration, &mut *self.write)
    }
}
