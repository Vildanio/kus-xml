//! Fluent builder for a whole XML document.

use kus_xml_document::{
    Attributes, Comment, Document, DocumentDeclaration, DocumentNode, ElementContent,
    ProcessingInstruction, Standalone,
};
use kus_xml_str::{XmlEncoding, XmlVersion};

use crate::element::ElementBuilder;
use crate::error::Error;
use crate::pair::Pair;

type PrologCommentBuilder<'a, Prolog> = DocumentBuilder<'a, Pair<Prolog, Comment<&'a str>>>;

type PrologInstructionBuilder<'a, Prolog> =
    DocumentBuilder<'a, Pair<Prolog, ProcessingInstruction<&'a str, &'a str>>>;

type EpilogCommentBuilder<'a, Attrs, Content, Prolog, Epilog> =
    DocumentRootBuilder<'a, Attrs, Content, Prolog, Pair<Epilog, Comment<&'a str>>>;

type EpilogInstructionBuilder<'a, Attrs, Content, Prolog, Epilog> = DocumentRootBuilder<
    'a,
    Attrs,
    Content,
    Prolog,
    Pair<Epilog, ProcessingInstruction<&'a str, &'a str>>,
>;

/// A document assembled by the builder.
///
/// The strings are borrowed from the caller and every node is stored inline in
/// the document's type; nothing is allocated.
pub type BuiltDocument<'a, Attrs, Content, Prolog, Epilog> =
    Document<&'a str, &'a str, &'a str, Attrs, Content, Prolog, Epilog>;

/// Builder for a document before its root element is added.
#[derive(Debug)]
pub struct DocumentBuilder<'a, Prolog = ()> {
    declaration: Option<DocumentDeclaration<&'a str, &'a str>>,
    prolog: Prolog,
}

impl DocumentBuilder<'_, ()> {
    /// Creates an empty builder.
    #[must_use]
    pub fn new() -> Self {
        Self {
            declaration: None,
            prolog: (),
        }
    }
}

impl Default for DocumentBuilder<'_, ()> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, Prolog> DocumentBuilder<'a, Prolog>
where
    Prolog: DocumentNode,
{
    /// Adds an XML declaration.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Version`] or [`Error::Encoding`] if either value is
    /// invalid.
    pub fn declaration(
        self,
        version: &'a str,
        encoding: &'a str,
        standalone: Option<Standalone>,
    ) -> Result<Self, Error> {
        Ok(Self {
            declaration: Some(DocumentDeclaration {
                version: XmlVersion::try_from(version)?,
                encoding: XmlEncoding::try_from(encoding)?,
                standalone,
            }),
            prolog: self.prolog,
        })
    }

    /// Appends a comment to the prolog written before the root element.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Comment`] if `text` cannot be used as comment content.
    pub fn prolog_comment(self, text: &'a str) -> Result<PrologCommentBuilder<'a, Prolog>, Error> {
        Ok(DocumentBuilder {
            declaration: self.declaration,
            prolog: Pair::new(self.prolog, Comment::try_from(text)?),
        })
    }

    /// Appends a processing instruction to the prolog written before the root
    /// element.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ProcessingInstruction`] if `target` or `data` is
    /// invalid.
    pub fn prolog_processing_instruction(
        self,
        target: &'a str,
        data: Option<&'a str>,
    ) -> Result<PrologInstructionBuilder<'a, Prolog>, Error> {
        Ok(DocumentBuilder {
            declaration: self.declaration,
            prolog: Pair::new(
                self.prolog,
                ProcessingInstruction::try_from((target, data))?,
            ),
        })
    }

    /// Adds the root element built by `content`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ElementName`] if `name` is invalid, or the error
    /// returned by `content`.
    pub fn root<F, Attrs, Content>(
        self,
        name: &'a str,
        content: F,
    ) -> Result<DocumentRootBuilder<'a, Attrs, Content, Prolog>, Error>
    where
        F: FnOnce(ElementBuilder<'a, (), ()>) -> Result<ElementBuilder<'a, Attrs, Content>, Error>,
        Attrs: Attributes,
        Content: ElementContent,
    {
        let root = content(ElementBuilder::new(name)?)?;

        Ok(DocumentRootBuilder {
            declaration: self.declaration,
            prolog: self.prolog,
            root,
            epilog: (),
        })
    }
}

/// Builder for a document after its root element is added.
#[derive(Debug)]
pub struct DocumentRootBuilder<'a, Attrs, Content, Prolog = (), Epilog = ()> {
    declaration: Option<DocumentDeclaration<&'a str, &'a str>>,
    prolog: Prolog,
    root: ElementBuilder<'a, Attrs, Content>,
    epilog: Epilog,
}

impl<'a, Attrs, Content, Prolog, Epilog> DocumentRootBuilder<'a, Attrs, Content, Prolog, Epilog>
where
    Attrs: Attributes,
    Content: ElementContent,
    Prolog: DocumentNode,
    Epilog: DocumentNode,
{
    /// Appends a comment to the epilog written after the root element.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Comment`] if `text` cannot be used as comment content.
    pub fn epilog_comment(
        self,
        text: &'a str,
    ) -> Result<EpilogCommentBuilder<'a, Attrs, Content, Prolog, Epilog>, Error> {
        Ok(DocumentRootBuilder {
            declaration: self.declaration,
            prolog: self.prolog,
            root: self.root,
            epilog: Pair::new(self.epilog, Comment::try_from(text)?),
        })
    }

    /// Appends a processing instruction to the epilog written after the root
    /// element.
    ///
    /// # Errors
    ///
    /// Returns [`Error::ProcessingInstruction`] if `target` or `data` is
    /// invalid.
    pub fn epilog_processing_instruction(
        self,
        target: &'a str,
        data: Option<&'a str>,
    ) -> Result<EpilogInstructionBuilder<'a, Attrs, Content, Prolog, Epilog>, Error> {
        Ok(DocumentRootBuilder {
            declaration: self.declaration,
            prolog: self.prolog,
            root: self.root,
            epilog: Pair::new(
                self.epilog,
                ProcessingInstruction::try_from((target, data))?,
            ),
        })
    }

    /// Converts the builder into a serializable document.
    #[must_use]
    pub fn build(self) -> BuiltDocument<'a, Attrs, Content, Prolog, Epilog> {
        Document {
            declaration: self.declaration,
            prolog: self.prolog,
            root: self.root.into_element(),
            epilog: self.epilog,
        }
    }
}
