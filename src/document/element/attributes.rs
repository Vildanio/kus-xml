use std::io::{self, Write};

use thiserror::Error;

mod name;
mod value;

pub use name::*;
pub use value::*;

/// A validated collection of attributes.
///
/// Construct with [`Attributes::try_from`]; duplicate attribute names are rejected.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Attributes<I>(I);

impl<S, I> Attributes<I>
where
    S: AsRef<str>,
    for<'a> &'a I: IntoIterator<Item = &'a Attribute<S>>,
{
    /// Validates that no two attributes share the same name.
    ///
    /// Memory allocation: O(n)
    /// Algorithm complexity: O(n^2)
    ///
    /// # Errors
    ///
    /// Returns [`InvalidAttributesError`] if two attributes have the same name.
    pub fn try_from(value: I) -> Result<Self, InvalidAttributesError> {
        let mut seen: Vec<&str> = Vec::new();
        for attribute in &value {
            let name = attribute.name.as_str();
            if seen.contains(&name) {
                return Err(InvalidAttributesError);
            }
            seen.push(name);
        }
        Ok(Self(value))
    }

    /// Creates instance without validation.
    pub fn unchecked(value: I) -> Self {
        Self(value)
    }

    /// Writes all attributes in order, each preceded by a space.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write(&self, output: &mut impl Write) -> io::Result<()> {
        for attribute in &self.0 {
            attribute.write(output)?;
        }
        Ok(())
    }
}

/// Error returned when two attributes in a collection have the same name.
#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
#[error("duplicate attribute name")]
pub struct InvalidAttributesError;

/// A single XML attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attribute<S> {
    /// Attribute name.
    pub name: AttributeName<S>,
    /// Attribute value.
    pub value: AttributeValue<S>,
}

impl<S: AsRef<str>> Attribute<S> {
    /// Writes the attribute.
    ///
    /// # Errors
    ///
    /// Returns an error if writing to `output` fails.
    pub fn write(&self, output: &mut impl Write) -> io::Result<()> {
        output.write_all(b" ")?;
        self.name.write(output)?;
        output.write_all(b"=")?;
        self.value.write_escaped(output)
    }
}
