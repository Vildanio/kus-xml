//! Integration tests for XML 1.0 compliance and the public writer API.

use std::fmt;

use kus_xml::{
    Attribute, AttributeName, AttributeValue, Attributes, Document, DocumentDeclaration, Element,
    ElementContent, Elements, InvalidAttributeNameError, InvalidAttributeValueError, TextContent,
    Writable, WriteAttributes, WriteElements, XmlStr,
};

struct NoChildren;

impl Elements for NoChildren {
    fn write<W>(&self, _: &mut WriteElements<W>) -> fmt::Result {
        Ok(())
    }
}

struct TestAttributes;

impl Attributes for TestAttributes {
    fn write<W: fmt::Write>(&self, writer: &mut WriteAttributes<W>) -> fmt::Result {
        writer.attribute(Attribute {
            name: AttributeName::unchecked("id"),
            value: AttributeValue::try_from("42").unwrap(),
        })?;
        writer.attribute(Attribute {
            name: AttributeName::unchecked("lang"),
            value: AttributeValue::try_from("en & \"US\"").unwrap(),
        })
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
        version: AttributeValue::try_from("1.0").unwrap(),
        encoding: AttributeValue::try_from("UTF-8").unwrap(),
    };

    let mut output = String::new();
    declaration.write(&mut output).unwrap();

    assert_eq!(output, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
}

#[test]
fn declaration_is_optional_for_a_document() {
    let document = Document::<&str, &str, NoChildren> {
        declaration: None,
        root: NoChildren,
    };

    let mut output = String::new();
    document.write(&mut output).unwrap();

    assert_eq!(output, "");
}

#[test]
fn attribute_values_are_escaped_and_whitespace_is_normalized() {
    let value = AttributeValue::try_from("a&b<c>d\"e'f\tg\nh\ri").unwrap();

    let mut output = String::new();
    value.write(&mut output).unwrap();

    // `>` needs no escape in an attribute value; each XML whitespace character
    // becomes one space (it is not collapsed any further for CDATA values).
    assert_eq!(output, "\"a&amp;b&lt;c>d&quot;e&apos;f g h i\"");
}

#[test]
fn text_content_escapes_the_three_forbidden_markup_characters() {
    let text = TextContent::Unescaped("a&b<c>]]> quotes \"' stay\tas-is");

    let mut output = String::new();
    text.write(&mut output).unwrap();

    assert_eq!(output, "a&amp;b&lt;c&gt;]]&gt; quotes \"' stay\tas-is");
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
        name: "root",
        attributes: TestAttributes,
        content,
    };

    let mut output = String::new();
    element.write(&mut output).unwrap();

    assert_eq!(
        output,
        "<root id=\"42\" lang=\"en &amp; &quot;US&quot;\">Hello &amp; goodbye</root>"
    );
}

#[test]
fn empty_element_uses_an_explicit_end_tag() {
    let element = Element {
        name: "empty",
        attributes: (),
        content: ElementContent::<&str, NoChildren>::None,
    };

    let mut output = String::new();
    element.write(&mut output).unwrap();

    assert_eq!(output, "<empty></empty>");
}

#[test]
fn writer_errors_are_propagated() {
    assert!(
        TextContent::Unescaped("text")
            .write(&mut FailingWriter)
            .is_err()
    );
    assert!(
        AttributeValue::try_from("value")
            .unwrap()
            .write(&mut FailingWriter)
            .is_err()
    );
}
