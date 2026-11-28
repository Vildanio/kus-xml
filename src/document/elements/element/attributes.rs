mod attribute;
pub use attribute::*;

use crate::Writable;
use core::fmt::{self, Write};

/// A collection of attributes written in order.
///
/// Implementations are expected to conform to the XML specification and to
/// handle attribute-name collisions.
pub trait Attributes {
    /// Writes the attributes into `writer`.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying formatter fails.
    fn write<W: Write>(&self, writer: &mut WriteAttributes<W>) -> fmt::Result;
}

impl Attributes for () {
    fn write<W: Write>(&self, _: &mut WriteAttributes<W>) -> fmt::Result {
        Ok(())
    }
}

impl<Name, Value> Attributes for &[Attribute<Name, Value>]
where
    Name: Writable,
    Value: AsRef<str>,
{
    fn write<W: Write>(&self, write: &mut WriteAttributes<W>) -> fmt::Result {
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
    fn write<W: Write>(&self, write: &mut WriteAttributes<W>) -> fmt::Result {
        for attribute in self {
            write.attribute(attribute)?;
        }

        Ok(())
    }
}

/// Writes attributes into an underlying formatter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteAttributes<W> {
    out: W,
}

impl<W: Write> WriteAttributes<W> {
    /// Creates a writer around `out`.
    pub fn new(out: W) -> Self {
        Self { out }
    }

    /// Writes one attribute preceded by a space.
    ///
    /// # Errors
    ///
    /// Returns an error if the underlying formatter fails.
    pub fn attribute(
        &mut self,
        attribute: &Attribute<impl Writable, impl AsRef<str>>,
    ) -> fmt::Result {
        attribute.write(&mut self.out)
    }
}
