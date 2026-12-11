//! Integration tests for XML 1.0 compliance and the public writer API.

use std::{
    fmt,
    future::Future,
    task::{Context, Poll, Waker},
};

use kus_xml_document::{
    AsyncWrite, Attribute, AttributeName, AttributeValue, Attributes, Comment, Document,
    DocumentDeclaration, DocumentNode, Element, ElementContent, ElementName,
    InvalidAttributeNameError, InvalidAttributeValueError, InvalidCommentError,
    InvalidElementNameError, InvalidNamespaceDeclarationError, InvalidProcessingInstructionError,
    InvalidQualifiedNameError, NamespaceDeclaration, ProcessingInstruction,
    ProcessingInstructionData, ProcessingInstructionTarget, QualifiedName, Standalone, TextContent,
    Writable, WriteAttributes, WriteDocumentNode, WriteElementContent,
};
use kus_xml_str::{XmlEncoding, XmlLocalName, XmlNamespaceUri, XmlPrefix, XmlStr, XmlVersion};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = core::pin::pin!(future);
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

fn assert_writes(value: &impl Writable, expected: &str) {
    let mut output = String::new();
    block_on(Writable::write(value, &mut output)).expect("writing into a String cannot fail");
    assert_eq!(
        output, expected,
        "the written value must match the expectation"
    );
}

struct NoChildren;

impl ElementContent for NoChildren {
    fn write<W: AsyncWrite>(
        &self,
        _: &mut WriteElementContent<'_, W>,
    ) -> impl Future<Output = fmt::Result> {
        core::future::ready(Ok(()))
    }
}

struct TestAttributes;

impl Attributes for TestAttributes {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteAttributes<'_, W>) -> fmt::Result {
        write
            .attribute(&Attribute {
                name: AttributeName::unchecked("id"),
                value: AttributeValue::try_from("42")
                    .expect("the literal 42 contains only XML characters"),
            })
            .await?;
        write
            .attribute(&Attribute {
                name: AttributeName::unchecked("lang"),
                value: AttributeValue::try_from("en & \"US\"")
                    .expect("the literal contains only XML characters"),
            })
            .await
    }
}

struct FailingWriter;

impl fmt::Write for FailingWriter {
    fn write_str(&mut self, _: &str) -> fmt::Result {
        Err(fmt::Error)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum MiscNode {
    Comment(Comment<&'static str>),
    ProcessingInstruction(ProcessingInstruction<&'static str, &'static str>),
}

impl DocumentNode for MiscNode {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        match self {
            Self::Comment(comment) => write.comment(comment).await,
            Self::ProcessingInstruction(instruction) => {
                write.processing_instruction(instruction).await
            }
        }
    }
}

type Child = Element<&'static str, (), TextContent<&'static str>>;

#[derive(Debug, Clone, PartialEq, Eq)]
enum MixedNode {
    Text(TextContent<&'static str>),
    Comment(Comment<&'static str>),
    Element(Child),
    ProcessingInstruction(ProcessingInstruction<&'static str, &'static str>),
}

impl ElementContent for MixedNode {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        match self {
            Self::Text(text) => write.text(text).await,
            Self::Comment(comment) => write.comment(comment).await,
            Self::Element(element) => write.element(element).await,
            Self::ProcessingInstruction(instruction) => {
                write.processing_instruction(instruction).await
            }
        }
    }
}

#[test]
fn declaration_uses_the_xml_declaration_production() {
    let declaration = DocumentDeclaration {
        version: XmlVersion::try_from("1.0").unwrap(),
        encoding: XmlEncoding::try_from("UTF-8").unwrap(),
        standalone: None,
    };

    assert_writes(&declaration, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
}

#[test]
fn declaration_writes_standalone() {
    for (standalone, expected) in [(Some(Standalone::Yes), "yes"), (Some(Standalone::No), "no")] {
        let declaration = DocumentDeclaration {
            version: XmlVersion::try_from("1.0").unwrap(),
            encoding: XmlEncoding::try_from("UTF-8").unwrap(),
            standalone,
        };

        assert_writes(
            &declaration,
            &format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"{expected}\"?>"),
        );
    }
}

#[test]
fn declaration_rejects_invalid_pseudo_attribute_values() {
    for version in ["1", "1.", "1.0x", "2.0"] {
        assert!(
            XmlVersion::try_from(version).is_err(),
            "version {version:?} must be rejected"
        );
    }

    for encoding in ["8UTF", "UTF 8", ""] {
        assert!(
            XmlEncoding::try_from(encoding).is_err(),
            "encoding {encoding:?} must be rejected"
        );
    }
}

#[test]
fn declaration_is_optional_for_a_document() {
    let document = Document {
        declaration: Option::<DocumentDeclaration>::None,
        prolog: (),
        root: Element {
            name: ElementName::unchecked("root"),
            attributes: (),
            content: (),
        },
        epilog: (),
    };

    assert_writes(&document, "<root></root>");
}

#[test]
fn attribute_values_are_escaped_and_whitespace_is_normalized() {
    let value = AttributeValue::try_from("a&b<c>d\"e'f\tg\nh\ri").unwrap();

    // `>` needs no escape in an attribute value; each XML whitespace character
    // becomes one space (it is not collapsed any further for CDATA values).
    assert_writes(&value, "\"a&amp;b&lt;c>d&quot;e&apos;f g h i\"");
}

#[test]
fn text_content_escapes_the_three_forbidden_markup_characters() {
    let text = TextContent::Unescaped("a&b<c>]]> quotes \"' stay\tas-is");

    assert_writes(&text, "a&amp;b&lt;c&gt;]]&gt; quotes \"' stay\tas-is");
}

#[test]
fn escaped_text_is_written_verbatim() {
    let text = TextContent::Escaped("a &amp; b &lt; c");

    assert_writes(&text, "a &amp; b &lt; c");
}

#[test]
fn xml_str_accepts_characters_allowed_by_xml_1_0() {
    assert!(XmlStr::try_from("").is_ok());
    assert!(XmlStr::try_from("\t\n\r ").is_ok());
    assert!(XmlStr::try_from("\u{0085}").is_ok());
    assert!(XmlStr::try_from("\u{FFFD}").is_ok());
    assert!(XmlStr::try_from("\u{1F600}").is_ok());
}

#[test]
fn xml_str_rejects_characters_forbidden_by_xml_1_0() {
    for forbidden in [
        "\u{0000}", "\u{0008}", "\u{000B}", "\u{000C}", "\u{001F}", "\u{FFFE}", "\u{FFFF}",
    ] {
        assert!(
            XmlStr::try_from(forbidden).is_err(),
            "character {forbidden:?} must be rejected"
        );
    }
}

#[test]
fn validated_wrappers_reject_forbidden_characters() {
    assert_eq!(
        AttributeName::try_from("bad\u{0000}").unwrap_err(),
        InvalidAttributeNameError
    );
    assert_eq!(
        AttributeValue::try_from("bad\u{000B}").unwrap_err(),
        InvalidAttributeValueError
    );
}

#[test]
fn element_name_validation_and_unchecked_wrappers() {
    assert_eq!(ElementName::try_from("root").unwrap().as_str(), "root");
    assert_eq!(
        ElementName::try_from("bad\u{0001}").unwrap_err(),
        InvalidElementNameError
    );

    let name = ElementName::unchecked("raw");
    assert_eq!(name.as_str(), "raw");
    assert_eq!(name.into_inner(), "raw");

    let attribute_name = AttributeName::unchecked("lang");
    assert_eq!(attribute_name.as_str(), "lang");
    assert_eq!(attribute_name.into_inner(), "lang");

    let value = AttributeValue::unchecked("not\u{0000}valid");
    assert_eq!(value.as_str(), "not\u{0000}valid");
    assert_eq!(value.into_inner(), "not\u{0000}valid");
}

#[test]
fn namespace_prefixes_and_local_names_are_validated() {
    for valid in ["p", "xml", "_p", "\u{E9}p"] {
        assert!(
            XmlPrefix::try_from(valid).is_ok(),
            "prefix {valid:?} must be accepted"
        );
    }

    for invalid in ["", "1p", "p:q", "p q", "xmlns", "XMLNS", "\u{0001}p"] {
        assert!(
            XmlPrefix::try_from(invalid).is_err(),
            "prefix {invalid:?} must be rejected"
        );
    }

    for valid in ["local", "_local", "l-1"] {
        assert!(
            XmlLocalName::try_from(valid).is_ok(),
            "local name {valid:?} must be accepted"
        );
    }

    for invalid in ["", "1local", "p:local", "bad name", "\u{0001}"] {
        assert!(
            XmlLocalName::try_from(invalid).is_err(),
            "local name {invalid:?} must be rejected"
        );
    }
}

#[test]
fn qualified_names_expose_validated_parts() {
    let name = QualifiedName::try_from("p:local").unwrap();
    assert_eq!(name.as_str(), "p:local");
    assert_eq!(name.prefix().unwrap().as_str(), "p");
    assert_eq!(name.local().as_str(), "local");
    assert_writes(&name, "p:local");
    assert_eq!(name.into_inner(), "p:local");

    let plain = QualifiedName::try_from("local").unwrap();
    assert!(plain.prefix().is_none());
    assert_eq!(plain.local().as_str(), "local");

    for invalid in [
        "",
        ":local",
        "p:",
        "p:q:r",
        "1p:local",
        "p:1local",
        "xmlns:local",
        "p:bad name",
    ] {
        assert_eq!(
            QualifiedName::try_from(invalid).unwrap_err(),
            InvalidQualifiedNameError,
            "qualified name {invalid:?} must be rejected"
        );
    }
}

#[test]
fn namespace_names_validate_uri_references() {
    assert!(XmlNamespaceUri::try_from("https://example.com/a?b=1&c=2").is_ok());
    assert!(XmlNamespaceUri::try_from("").is_ok());

    for invalid in [
        "urn:exa mple",
        "urn:<x>",
        "urn:{x}",
        "urn:^",
        "urn:\u{0001}",
    ] {
        assert!(
            XmlNamespaceUri::try_from(invalid).is_err(),
            "namespace name {invalid:?} must be rejected"
        );
    }
}

#[test]
fn namespace_declarations_write_default_and_prefixed_forms() {
    let default = NamespaceDeclaration::try_default("urn:default").unwrap();
    assert_writes(&default, " xmlns=\"urn:default\"");

    let prefixed = NamespaceDeclaration::try_prefixed("p", "urn:p&q").unwrap();
    assert_writes(&prefixed, " xmlns:p=\"urn:p&amp;q\"");

    let undeclared_default = NamespaceDeclaration::try_default("").unwrap();
    assert_writes(&undeclared_default, " xmlns=\"\"");
}

#[test]
fn namespace_declarations_reject_reserved_or_empty_bindings() {
    assert_eq!(
        NamespaceDeclaration::try_prefixed("xmlns", "urn:x").unwrap_err(),
        InvalidNamespaceDeclarationError::ReservedPrefix
    );
    assert_eq!(
        NamespaceDeclaration::try_prefixed("xml", "urn:x").unwrap_err(),
        InvalidNamespaceDeclarationError::ReservedPrefix
    );
    assert_eq!(
        NamespaceDeclaration::try_default("http://www.w3.org/2000/xmlns/").unwrap_err(),
        InvalidNamespaceDeclarationError::ReservedNamespace
    );
    assert_eq!(
        NamespaceDeclaration::try_prefixed("p", "").unwrap_err(),
        InvalidNamespaceDeclarationError::EmptyPrefixBinding
    );
    assert_eq!(
        NamespaceDeclaration::try_default("urn:\u{0001}").unwrap_err(),
        InvalidNamespaceDeclarationError::NamespaceUri
    );

    assert!(
        NamespaceDeclaration::try_prefixed("xml", "http://www.w3.org/XML/1998/namespace").is_ok()
    );
}

#[test]
fn qualified_names_write_as_element_and_attribute_names() {
    let root = ElementName::from_qualified(QualifiedName::try_from("p:root").unwrap());
    let id = AttributeName::from_qualified(QualifiedName::try_from("p:id").unwrap());
    let namespace = NamespaceDeclaration::try_prefixed("p", "urn:p").unwrap();
    let element = Element {
        name: root,
        attributes: (
            namespace,
            [Attribute {
                name: id,
                value: AttributeValue::try_from("42").unwrap(),
            }],
        ),
        content: (),
    };

    assert_writes(&element, "<p:root xmlns:p=\"urn:p\" p:id=\"42\"></p:root>");
}

#[test]
fn names_follow_the_xml_name_grammar() {
    for valid in ["a", "a-b.1", "_x", ":x", "\u{E9}", "\u{10000}"] {
        assert!(
            ElementName::try_from(valid).is_ok(),
            "element name {valid:?} must be accepted"
        );
        assert!(
            AttributeName::try_from(valid).is_ok(),
            "attribute name {valid:?} must be accepted"
        );
    }

    for invalid in [
        "",
        "1a",
        "-a",
        ".a",
        "a b",
        "a@b",
        "a\u{0000}",
        "\u{B7}",
        "\u{F0000}",
    ] {
        assert!(
            ElementName::try_from(invalid).is_err(),
            "element name {invalid:?} must be rejected"
        );
        assert!(
            AttributeName::try_from(invalid).is_err(),
            "attribute name {invalid:?} must be rejected"
        );
    }
}

#[test]
fn element_writes_attributes_in_order_and_escapes_content() {
    let element = Element {
        name: ElementName::unchecked("root"),
        attributes: TestAttributes,
        content: TextContent::Unescaped("Hello & goodbye"),
    };

    assert_writes(
        &element,
        "<root id=\"42\" lang=\"en &amp; &quot;US&quot;\">Hello &amp; goodbye</root>",
    );
}

#[test]
fn attribute_slices_and_arrays_are_written_in_order() {
    let attributes = [
        Attribute {
            name: AttributeName::unchecked("first"),
            value: AttributeValue::try_from("1").unwrap(),
        },
        Attribute {
            name: AttributeName::unchecked("second"),
            value: AttributeValue::try_from("2").unwrap(),
        },
    ];
    let expected = "<attrs first=\"1\" second=\"2\"></attrs>";

    let from_slice = Element {
        name: ElementName::unchecked("attrs"),
        attributes: attributes.as_slice(),
        content: (),
    };
    assert_writes(&from_slice, expected);

    let from_array = Element {
        name: ElementName::unchecked("attrs"),
        attributes,
        content: (),
    };
    assert_writes(&from_array, expected);
}

#[test]
fn child_collections_are_written_in_order() {
    let children = [
        Element {
            name: ElementName::unchecked("first"),
            attributes: (),
            content: TextContent::Unescaped(""),
        },
        Element {
            name: ElementName::unchecked("second"),
            attributes: (),
            content: TextContent::Unescaped("x & y"),
        },
    ];
    let expected = "<parent><first></first><second>x &amp; y</second></parent>";

    let from_slice = Element {
        name: ElementName::unchecked("parent"),
        attributes: (),
        content: children.as_slice(),
    };
    assert_writes(&from_slice, expected);

    let from_array = Element {
        name: ElementName::unchecked("parent"),
        attributes: (),
        content: children,
    };
    assert_writes(&from_array, expected);
}

#[test]
fn document_with_default_declaration_and_children_is_well_formed() {
    let children = [Element {
        name: ElementName::unchecked("child"),
        attributes: (),
        content: TextContent::Unescaped("a & b"),
    }];
    let document = Document {
        declaration: Some(DocumentDeclaration::default()),
        prolog: (),
        root: Element {
            name: ElementName::unchecked("root"),
            attributes: (),
            content: children.as_slice(),
        },
        epilog: (),
    };

    assert_writes(
        &document,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><root><child>a &amp; b</child></root>",
    );
}

#[test]
fn empty_element_uses_an_explicit_end_tag() {
    let element = Element {
        name: ElementName::unchecked("empty"),
        attributes: (),
        content: NoChildren,
    };

    assert_writes(&element, "<empty></empty>");
}

#[test]
fn empty_child_collection_writes_nothing() {
    let element = Element {
        name: ElementName::unchecked("empty"),
        attributes: (),
        content: (),
    };

    assert_writes(&element, "<empty></empty>");
}

#[test]
fn comments_are_written_verbatim_between_delimiters() {
    let comment = Comment::try_from(" a & b < c > d ").unwrap();

    assert_writes(&comment, "<!-- a & b < c > d -->");

    let empty = Comment::try_from("").unwrap();
    assert_writes(&empty, "<!---->");
}

#[test]
fn comments_reject_forbidden_hyphens_and_xml_characters() {
    for invalid in ["-", "a-", "a--b", "--", "a\u{0000}", "a\u{FFFE}"] {
        assert!(
            Comment::try_from(invalid).is_err(),
            "comment {invalid:?} must be rejected"
        );
    }

    assert_eq!(Comment::try_from("a--b").unwrap_err(), InvalidCommentError);
    assert_eq!(Comment::try_from("-a").unwrap().as_str(), "-a");
}

#[test]
fn processing_instructions_write_target_and_data() {
    let with_data =
        ProcessingInstruction::try_from(("xml-stylesheet", Some("href=\"style.xsl\""))).unwrap();

    assert_writes(&with_data, "<?xml-stylesheet href=\"style.xsl\"?>");

    let without_data = ProcessingInstruction::try_from(("target", None::<&str>)).unwrap();
    assert_writes(&without_data, "<?target?>");

    let from_tuple = ProcessingInstruction::try_from(("target", Some("data"))).unwrap();
    assert_writes(&from_tuple, "<?target data?>");
}

#[test]
fn processing_instructions_validate_target_and_data() {
    for target in [
        "",
        "xml",
        "XML",
        "xMl",
        "1target",
        "bad target",
        "bad\u{0001}",
    ] {
        assert!(
            ProcessingInstructionTarget::try_from(target).is_err(),
            "target {target:?} must be rejected"
        );
        assert!(
            ProcessingInstruction::try_from((target, Some("data"))).is_err(),
            "target {target:?} must be rejected"
        );
    }

    for data in ["bad ?> data", "?>", "bad\u{000B}", "bad\u{FFFF}"] {
        assert!(
            ProcessingInstructionData::try_from(data).is_err(),
            "data {data:?} must be rejected"
        );
        assert!(
            ProcessingInstruction::try_from(("target", Some(data))).is_err(),
            "data {data:?} must be rejected"
        );
    }

    assert_eq!(
        ProcessingInstruction::try_from(("xml", Some("?>"))).unwrap_err(),
        InvalidProcessingInstructionError
    );
    assert_eq!(
        ProcessingInstructionTarget::try_from("x-m_l")
            .unwrap()
            .as_str(),
        "x-m_l"
    );
    assert_eq!(
        ProcessingInstructionData::try_from("a?b>c")
            .unwrap()
            .as_str(),
        "a?b>c"
    );
}

#[test]
fn unchecked_comment_and_processing_instruction_preserve_input() {
    let comment = Comment::unchecked("raw--value-");
    assert_eq!(comment.as_str(), "raw--value-");
    let comment: &str = comment.into_inner();
    assert_eq!(comment, "raw--value-");

    let instruction = ProcessingInstruction::unchecked(("xml", Some("unclosed ?>")));
    assert_eq!(instruction.target.as_str(), "xml");
    assert_eq!(
        instruction
            .data
            .as_ref()
            .map(ProcessingInstructionData::as_str),
        Some("unclosed ?>")
    );
}

#[test]
fn document_writes_prolog_and_epilog_nodes_around_the_root() {
    let prolog = [
        MiscNode::Comment(Comment::try_from("before root").unwrap()),
        MiscNode::ProcessingInstruction(
            ProcessingInstruction::try_from(("start", Some("yes"))).unwrap(),
        ),
    ];
    let document = Document {
        declaration: Some(DocumentDeclaration::default()),
        prolog: prolog.as_slice(),
        root: Element {
            name: ElementName::unchecked("root"),
            attributes: (),
            content: (),
        },
        epilog: [MiscNode::Comment(Comment::try_from("after root").unwrap())],
    };

    assert_writes(
        &document,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <!--before root--><?start yes?><root></root><!--after root-->",
    );
}

#[test]
fn element_content_interleaves_text_children_comments_and_instructions() {
    let nodes: [MixedNode; 5] = [
        MixedNode::Text(TextContent::Unescaped("a & b")),
        MixedNode::Comment(Comment::try_from("note").unwrap()),
        MixedNode::Element(Element {
            name: ElementName::unchecked("child"),
            attributes: (),
            content: TextContent::Unescaped("x"),
        }),
        MixedNode::ProcessingInstruction(
            ProcessingInstruction::try_from(("target", Some("data"))).unwrap(),
        ),
        MixedNode::Text(TextContent::Escaped(" & done")),
    ];
    let element = Element {
        name: ElementName::unchecked("root"),
        attributes: (),
        content: nodes,
    };

    assert_writes(
        &element,
        "<root>a &amp; b<!--note--><child>x</child><?target data?> & done</root>",
    );
}

struct CustomMixed;

impl ElementContent for CustomMixed {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteElementContent<'_, W>) -> fmt::Result {
        write.text(&TextContent::Unescaped("x")).await?;
        write.comment(&Comment::unchecked("c")).await?;
        write
            .processing_instruction(&ProcessingInstruction::unchecked(("t", None::<&str>)))
            .await
    }
}

struct CustomProlog;

impl DocumentNode for CustomProlog {
    async fn write<W: AsyncWrite>(&self, write: &mut WriteDocumentNode<'_, W>) -> fmt::Result {
        write.comment(&Comment::unchecked("before")).await?;
        write
            .processing_instruction(&ProcessingInstruction::unchecked(("pi", Some("data"))))
            .await
    }
}

#[test]
fn custom_collections_can_write_only_nodes_allowed_in_their_position() {
    let element = Element {
        name: ElementName::unchecked("root"),
        attributes: (),
        content: CustomMixed,
    };
    let document = Document {
        declaration: Option::<DocumentDeclaration>::None,
        prolog: CustomProlog,
        root: element,
        epilog: (),
    };

    assert_writes(
        &document,
        "<!--before--><?pi data?><root>x<!--c--><?t?></root>",
    );
}

#[test]
fn writer_errors_are_propagated() {
    assert!(
        block_on(Writable::write(
            &Comment::unchecked("text"),
            &mut FailingWriter
        ))
        .is_err()
    );
    assert!(
        block_on(Writable::write(
            &ProcessingInstruction::try_from(("target", Some("data"))).unwrap(),
            &mut FailingWriter
        ))
        .is_err()
    );
    assert!(
        block_on(Writable::write(
            &TextContent::Unescaped("text"),
            &mut FailingWriter
        ))
        .is_err()
    );
    assert!(
        block_on(Writable::write(
            &AttributeValue::try_from("value").unwrap(),
            &mut FailingWriter
        ))
        .is_err()
    );
    assert!(
        block_on(Writable::write(
            &DocumentDeclaration::default(),
            &mut FailingWriter
        ))
        .is_err()
    );
}
