//! Fluent builder for a single XML element.

use kus_xml_document::{
    Attribute, AttributeName, AttributeValue, Attributes, Comment, Element, ElementContent,
    ElementName, NamespaceDeclaration, ProcessingInstruction, TextContent,
};
use kus_xml_str::XmlStr;

use crate::error::Error;
use crate::pair::{AttributeItem, Pair};

type AttributeElement<'a, Attrs, Content> =
    ElementBuilder<'a, Pair<Attrs, AttributeItem<'a>>, Content>;

type NamespacedElement<'a, Attrs, Content> =
    ElementBuilder<'a, Pair<Attrs, NamespaceDeclaration<&'a str, &'a str>>, Content>;

type TextElement<'a, Attrs, Content> =
    ElementBuilder<'a, Attrs, Pair<Content, TextContent<&'a str>>>;

type CommentElement<'a, Attrs, Content> =
    ElementBuilder<'a, Attrs, Pair<Content, Comment<&'a str>>>;

type InstructionElement<'a, Attrs, Content> =
    ElementBuilder<'a, Attrs, Pair<Content, ProcessingInstruction<&'a str, &'a str>>>;

type ChildElement<'a, Attrs, Content, ChildAttrs, ChildContent> =
    ElementBuilder<'a, Attrs, Pair<Content, Element<&'a str, ChildAttrs, ChildContent>>>;

/// Builder for an XML element and its content.
///
/// Receive one in the closure passed to [`crate::DocumentBuilder::root`] or
/// [`ElementBuilder::child`], add attributes and content, then return it.
///
/// Attributes and content are stored inline in the builder's type. Nothing is
/// allocated; the tradeoff is that the type grows with the number of nodes.
#[derive(Debug)]
pub struct ElementBuilder<'a, Attrs = (), Content = ()> {
    name: ElementName<&'a str>,
    attributes: Attrs,
    content: Content,
}

impl<'a> ElementBuilder<'a, (), ()> {
    /// Starts an element with a validated name.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ElementName`] if `name` is not a valid XML name.
    pub(crate) fn new(name: &'a str) -> Result<Self, Error> {
        Ok(Self {
            name: ElementName::try_from(name)?,
            attributes: (),
            content: (),
        })
    }
}

impl<'a, Attrs, Content> ElementBuilder<'a, Attrs, Content>
where
    Attrs: Attributes,
    Content: ElementContent,
{
    /// Appends a validated attribute.
    ///
    /// # Errors
    ///
    /// Returns [`Error::AttributeName`] or [`Error::AttributeValue`] if the
    /// name or value is invalid.
    pub fn attribute(
        self,
        name: &'a str,
        value: &'a str,
    ) -> Result<AttributeElement<'a, Attrs, Content>, Error> {
        let name = AttributeName::try_from(name)?;
        let value = AttributeValue::try_from(value)?;

        Ok(ElementBuilder {
            name: self.name,
            attributes: Pair::new(
                self.attributes,
                AttributeItem::new(Attribute { name, value }),
            ),
            content: self.content,
        })
    }

    /// Appends a default namespace declaration written as `xmlns="uri"`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Namespace`] if `uri` is invalid or reserved.
    pub fn default_namespace(
        self,
        uri: &'a str,
    ) -> Result<NamespacedElement<'a, Attrs, Content>, Error> {
        Ok(ElementBuilder {
            name: self.name,
            attributes: Pair::new(self.attributes, NamespaceDeclaration::try_default(uri)?),
            content: self.content,
        })
    }

    /// Appends a prefixed namespace declaration written as
    /// `xmlns:prefix="uri"`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Namespace`] if `prefix` or `uri` is invalid, reserved,
    /// or would undeclare a prefix.
    pub fn namespace(
        self,
        prefix: &'a str,
        uri: &'a str,
    ) -> Result<NamespacedElement<'a, Attrs, Content>, Error> {
        Ok(ElementBuilder {
            name: self.name,
            attributes: Pair::new(
                self.attributes,
                NamespaceDeclaration::try_prefixed(prefix, uri)?,
            ),
            content: self.content,
        })
    }

    /// Appends character data that is escaped while writing.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Text`] if `text` contains characters forbidden by XML.
    pub fn text(self, text: &'a str) -> Result<TextElement<'a, Attrs, Content>, Error> {
        XmlStr::try_from(text)?;

        Ok(ElementBuilder {
            name: self.name,
            attributes: self.attributes,
            content: Pair::new(self.content, TextContent::Unescaped(text)),
        })
    }

    /// Appends character data that the caller already escaped.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Text`] if `text` contains characters forbidden by XML.
    /// The caller must also ensure that the markup is already escaped.
    pub fn pre_escaped_text(self, text: &'a str) -> Result<TextElement<'a, Attrs, Content>, Error> {
        XmlStr::try_from(text)?;

        Ok(ElementBuilder {
            name: self.name,
            attributes: self.attributes,
            content: Pair::new(self.content, TextContent::Escaped(text)),
        })
    }

    /// Appends a validated comment.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Comment`] if `text` cannot be used as comment content.
    pub fn comment(self, text: &'a str) -> Result<CommentElement<'a, Attrs, Content>, Error> {
        Ok(ElementBuilder {
            name: self.name,
            attributes: self.attributes,
            content: Pair::new(self.content, Comment::try_from(text)?),
        })
    }

    /// Appends a validated processing instruction.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ProcessingInstruction`] if `target` or `data` is
    /// invalid.
    pub fn processing_instruction(
        self,
        target: &'a str,
        data: Option<&'a str>,
    ) -> Result<InstructionElement<'a, Attrs, Content>, Error> {
        Ok(ElementBuilder {
            name: self.name,
            attributes: self.attributes,
            content: Pair::new(
                self.content,
                ProcessingInstruction::try_from((target, data))?,
            ),
        })
    }

    /// Appends a nested element built by `content`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ElementName`] if `name` is invalid, or the error
    /// returned by `content`.
    pub fn child<F, ChildAttrs, ChildContent>(
        self,
        name: &'a str,
        content: F,
    ) -> Result<ChildElement<'a, Attrs, Content, ChildAttrs, ChildContent>, Error>
    where
        F: FnOnce(
            ElementBuilder<'a, (), ()>,
        ) -> Result<ElementBuilder<'a, ChildAttrs, ChildContent>, Error>,
        ChildAttrs: Attributes,
        ChildContent: ElementContent,
    {
        let child = content(ElementBuilder::new(name)?)?;

        Ok(ElementBuilder {
            name: self.name,
            attributes: self.attributes,
            content: Pair::new(self.content, child.into_element()),
        })
    }

    /// Converts the builder into a document element.
    pub(crate) fn into_element(self) -> Element<&'a str, Attrs, Content> {
        Element {
            name: self.name,
            attributes: self.attributes,
            content: self.content,
        }
    }
}
