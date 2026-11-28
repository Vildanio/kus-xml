//! Integration tests for XML 1.0 compliance and the public writer API.

use std::{
    fmt,
    future::Future,
    task::{Context, Poll, Waker},
};

use kus_xml::{
    AsyncWrite, Attribute, AttributeName, AttributeValue, Attributes, Comment, Document,
    DocumentDeclaration, Element, ElementContent, ElementName, Elements, InvalidAttributeNameError,
    InvalidAttributeValueError, InvalidElementNameError, InvalidXmlCommentError,
    InvalidXmlProcessingInstructionDataError, InvalidXmlProcessingInstructionTargetError,
    ProcessingInstruction, ProcessingInstructionData, ProcessingInstructionTarget, Standalone,
    TextContent, Writable, WriteAttributes, WriteElements, XmlEncoding, XmlStr, XmlVersion,
};

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

struct NoChildren;

impl Elements for NoChildren {
    fn write<W: AsyncWrite>(
        &self,
        _: &mut WriteElements<'_, W>,
    ) -> impl Future<Output = fmt::Result> {
        core::future::ready(Ok(()))
    }
}

struct TestAttributes;

impl Attributes for TestAttributes {
    async fn write<W: AsyncWrite>(&self, writer: &mut WriteAttributes<'_, W>) -> fmt::Result {
        writer
            .attribute(&Attribute {
                name: AttributeName::unchecked("id"),
                value: AttributeValue::try_from("42").unwrap(),
            })
            .await?;
        writer
            .attribute(&Attribute {
                name: AttributeName::unchecked("lang"),
                value: AttributeValue::try_from("en & \"US\"").unwrap(),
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

#[test]
fn declaration_uses_the_xml_declaration_production() {
    let declaration = DocumentDeclaration {
        version: XmlVersion::try_from("1.0").unwrap(),
        encoding: XmlEncoding::try_from("UTF-8").unwrap(),
        standalone: None,
    };

    let mut output = String::new();
    block_on(declaration.write(&mut output)).unwrap();

    assert_eq!(output, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
}

#[test]
fn declaration_writes_standalone() {
    for (standalone, expected) in [(Some(Standalone::Yes), "yes"), (Some(Standalone::No), "no")] {
        let declaration = DocumentDeclaration {
            version: XmlVersion::try_from("1.0").unwrap(),
            encoding: XmlEncoding::try_from("UTF-8").unwrap(),
            standalone,
        };

        let mut output = String::new();
        block_on(declaration.write(&mut output)).unwrap();

        assert_eq!(
            output,
            format!("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"{expected}\"?>")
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
        root: Element {
            name: ElementName::unchecked("root"),
            attributes: (),
            content: ElementContent::<&str, ()>::None,
        },
    };

    let mut output = String::new();
    block_on(document.write(&mut output)).unwrap();

    assert_eq!(output, "<root></root>");
}

#[test]
fn attribute_values_are_escaped_and_whitespace_is_normalized() {
    let value = AttributeValue::try_from("a&b<c>d\"e'f\tg\nh\ri").unwrap();

    let mut output = String::new();
    block_on(value.write(&mut output)).unwrap();

    // `>` needs no escape in an attribute value; each XML whitespace character
    // becomes one space (it is not collapsed any further for CDATA values).
    assert_eq!(output, "\"a&amp;b&lt;c>d&quot;e&apos;f g h i\"");
}

#[test]
fn text_content_escapes_the_three_forbidden_markup_characters() {
    let text = TextContent::Unescaped("a&b<c>]]> quotes \"' stay\tas-is");

    let mut output = String::new();
    block_on(text.write(&mut output)).unwrap();

    assert_eq!(output, "a&amp;b&lt;c&gt;]]&gt; quotes \"' stay\tas-is");
}

#[test]
fn escaped_text_is_written_verbatim() {
    let text = TextContent::Escaped("a &amp; b &lt; c");

    let mut output = String::new();
    block_on(text.write(&mut output)).unwrap();

    assert_eq!(output, "a &amp; b &lt; c");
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
fn element_name_validation_and_unchecked() {
    assert_eq!(ElementName::try_from("root").unwrap().as_str(), "root");
    assert_eq!(
        ElementName::try_from("bad\u{0001}").unwrap_err(),
        InvalidElementNameError
    );

    let name = ElementName::unchecked("raw");
    assert_eq!(name.as_str(), "raw");
    let name: &str = name.into();
    assert_eq!(name, "raw");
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
fn unchecked_wrappers_preserve_the_input() {
    let name = AttributeName::unchecked("lang");
    assert_eq!(name.as_str(), "lang");
    let name: &str = name.into();
    assert_eq!(name, "lang");

    let value = AttributeValue::unchecked("not\u{0000}valid");
    assert_eq!(value.as_str(), "not\u{0000}valid");
    let value: &str = value.into();
    assert_eq!(value, "not\u{0000}valid");
}

#[test]
fn element_writes_attributes_in_order_and_escapes_content() {
    let content: ElementContent<_, NoChildren> =
        ElementContent::Text(TextContent::Unescaped("Hello & goodbye"));
    let element = Element {
        name: ElementName::unchecked("root"),
        attributes: TestAttributes,
        content,
    };

    let mut output = String::new();
    block_on(element.write(&mut output)).unwrap();

    assert_eq!(
        output,
        "<root id=\"42\" lang=\"en &amp; &quot;US&quot;\">Hello &amp; goodbye</root>"
    );
}

#[test]
fn attribute_slices_and_arrays_are_written_in_order() {
    let slice_attributes = [
        Attribute {
            name: AttributeName::unchecked("first"),
            value: AttributeValue::try_from("1").unwrap(),
        },
        Attribute {
            name: AttributeName::unchecked("second"),
            value: AttributeValue::try_from("2").unwrap(),
        },
    ];
    let from_slice = Element {
        name: ElementName::unchecked("attrs"),
        attributes: slice_attributes.as_slice(),
        content: ElementContent::<&str, ()>::None,
    };

    let mut output = String::new();
    block_on(from_slice.write(&mut output)).unwrap();
    assert_eq!(output, "<attrs first=\"1\" second=\"2\"></attrs>");

    let array_attributes = [
        Attribute {
            name: AttributeName::unchecked("first"),
            value: AttributeValue::try_from("1").unwrap(),
        },
        Attribute {
            name: AttributeName::unchecked("second"),
            value: AttributeValue::try_from("2").unwrap(),
        },
    ];
    let from_array = Element {
        name: ElementName::unchecked("attrs"),
        attributes: array_attributes,
        content: ElementContent::<&str, ()>::None,
    };

    let mut output = String::new();
    block_on(from_array.write(&mut output)).unwrap();
    assert_eq!(output, "<attrs first=\"1\" second=\"2\"></attrs>");
}

#[test]
fn child_collections_are_written_in_order() {
    let slice_children = [
        Element {
            name: ElementName::unchecked("first"),
            attributes: (),
            content: ElementContent::<&str, ()>::None,
        },
        Element {
            name: ElementName::unchecked("second"),
            attributes: (),
            content: ElementContent::<&str, ()>::Text(TextContent::Unescaped("x & y")),
        },
    ];
    let parent = Element {
        name: ElementName::unchecked("parent"),
        attributes: (),
        content: ElementContent::<&str, _>::Elements(slice_children.as_slice()),
    };

    let mut output = String::new();
    block_on(parent.write(&mut output)).unwrap();
    assert_eq!(
        output,
        "<parent><first></first><second>x &amp; y</second></parent>"
    );

    let array_children = [
        Element {
            name: ElementName::unchecked("first"),
            attributes: (),
            content: ElementContent::<&str, ()>::None,
        },
        Element {
            name: ElementName::unchecked("second"),
            attributes: (),
            content: ElementContent::<&str, ()>::Text(TextContent::Unescaped("x & y")),
        },
    ];
    let parent = Element {
        name: ElementName::unchecked("parent"),
        attributes: (),
        content: ElementContent::<&str, _>::Elements(array_children),
    };

    let mut output = String::new();
    block_on(parent.write(&mut output)).unwrap();
    assert_eq!(
        output,
        "<parent><first></first><second>x &amp; y</second></parent>"
    );
}

#[test]
fn document_with_default_declaration_and_children_is_well_formed() {
    let children = [Element {
        name: ElementName::unchecked("child"),
        attributes: (),
        content: ElementContent::<&str, ()>::Text(TextContent::Unescaped("a & b")),
    }];
    let document = Document {
        declaration: Some(DocumentDeclaration::default()),
        root: Element {
            name: ElementName::unchecked("root"),
            attributes: (),
            content: ElementContent::<&str, _>::Elements(children.as_slice()),
        },
    };

    let mut output = String::new();
    block_on(document.write(&mut output)).unwrap();

    assert_eq!(
        output,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?><root><child>a &amp; b</child></root>"
    );
}

#[test]
fn empty_element_uses_an_explicit_end_tag() {
    let element = Element {
        name: ElementName::unchecked("empty"),
        attributes: (),
        content: ElementContent::<&str, NoChildren>::None,
    };

    let mut output = String::new();
    block_on(element.write(&mut output)).unwrap();

    assert_eq!(output, "<empty></empty>");
}

#[test]
fn empty_child_collection_writes_nothing() {
    let element = Element {
        name: ElementName::unchecked("empty"),
        attributes: (),
        content: ElementContent::<&str, ()>::Elements(()),
    };

    let mut output = String::new();
    block_on(element.write(&mut output)).unwrap();

    assert_eq!(output, "<empty></empty>");
}

#[test]
fn writer_errors_are_propagated() {
    assert!(block_on(TextContent::Unescaped("text").write(&mut FailingWriter)).is_err());
    assert!(
        block_on(
            AttributeValue::try_from("value")
                .unwrap()
                .write(&mut FailingWriter)
        )
        .is_err()
    );
    assert!(block_on(DocumentDeclaration::default().write(&mut FailingWriter)).is_err());
}

#[test]
fn comments_write_validated_content_verbatim() {
    let comment = Comment::try_from("a - b & < >").unwrap();
    let mut output = String::new();
    block_on(comment.write(&mut output)).unwrap();
    assert_eq!(output, "<!--a - b & < >-->");

    let empty = Comment::try_from("").unwrap();
    let mut output = String::new();
    block_on(empty.write(&mut output)).unwrap();
    assert_eq!(output, "<!---->");
}

#[test]
fn comments_reject_forbidden_content() {
    for invalid in ["a--b", "a-", "--", "a\u{0000}"] {
        assert!(
            Comment::try_from(invalid).is_err(),
            "comment content {invalid:?} must be rejected"
        );
    }

    assert_eq!(
        Comment::try_from("a--b").unwrap_err(),
        InvalidXmlCommentError
    );
}

#[test]
fn processing_instructions_write_target_and_optional_data() {
    let with_data = ProcessingInstruction {
        target: ProcessingInstructionTarget::try_from("xml-stylesheet").unwrap(),
        data: Some(ProcessingInstructionData::try_from("href=\"style.xsl\" & more").unwrap()),
    };
    let mut output = String::new();
    block_on(with_data.write(&mut output)).unwrap();
    assert_eq!(output, "<?xml-stylesheet href=\"style.xsl\" & more?>");

    let without_data = ProcessingInstruction {
        target: ProcessingInstructionTarget::unchecked("target"),
        data: None::<ProcessingInstructionData>,
    };
    let mut output = String::new();
    block_on(without_data.write(&mut output)).unwrap();
    assert_eq!(output, "<?target?>");

    let empty_data = ProcessingInstruction {
        target: ProcessingInstructionTarget::unchecked("target"),
        data: Some(ProcessingInstructionData::try_from("").unwrap()),
    };
    let mut output = String::new();
    block_on(empty_data.write(&mut output)).unwrap();
    assert_eq!(output, "<?target ?>");
}

#[test]
fn processing_instruction_targets_reject_invalid_names() {
    for invalid in ["xml", "XML", "xMl", "1target", "target name", "bad\u{0000}"] {
        assert!(
            ProcessingInstructionTarget::try_from(invalid).is_err(),
            "processing instruction target {invalid:?} must be rejected"
        );
    }

    assert_eq!(
        ProcessingInstructionTarget::try_from("xml").unwrap_err(),
        InvalidXmlProcessingInstructionTargetError
    );
}

#[test]
fn processing_instruction_data_rejects_terminator_and_invalid_characters() {
    for invalid in ["a?>b", "?>", "bad\u{000B}"] {
        assert!(
            ProcessingInstructionData::try_from(invalid).is_err(),
            "processing instruction data {invalid:?} must be rejected"
        );
    }

    assert_eq!(
        ProcessingInstructionData::try_from("a?>b").unwrap_err(),
        InvalidXmlProcessingInstructionDataError
    );
}

#[test]
fn comments_and_processing_instructions_propagate_writer_errors() {
    assert!(block_on(Comment::try_from("text").unwrap().write(&mut FailingWriter)).is_err());

    let instruction = ProcessingInstruction {
        target: ProcessingInstructionTarget::unchecked("target"),
        data: None::<ProcessingInstructionData>,
    };
    assert!(block_on(instruction.write(&mut FailingWriter)).is_err());
}
