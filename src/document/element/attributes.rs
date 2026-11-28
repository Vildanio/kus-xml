mod attribute;
pub use attribute::*;

use crate::{AsyncWrite, Writable};
use core::{fmt, future::Future};

/// A collection of attributes written in order.
///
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
}
