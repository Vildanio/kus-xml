//! Integration tests for the builder API.

use std::{
    future::Future,
    task::{Context, Poll, Waker},
};

use kus_xml_builder::{DocumentBuilder, Error};
use kus_xml_document::{Standalone, Writable};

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

#[test]
fn builds_document_with_declaration_prolog_root_and_epilog() {
    let document = DocumentBuilder::new()
        .declaration("1.0", "UTF-8", Some(Standalone::Yes))
        .expect("the literal version and encoding are valid")
        .prolog_comment("before")
        .expect("the literal before is a valid comment")
        .root("root", |root| root.text("value"))
        .expect("the literal root is a valid XML name")
        .epilog_processing_instruction("after", None)
        .expect("the literal after is a valid processing instruction target")
        .build();

    let mut output = String::new();
    block_on(document.write(&mut output)).expect("writing into a String cannot fail");

    assert_eq!(
        output,
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
         <!--before--><root>value</root><?after?>",
        "the document must serialize the declaration, prolog, root and epilog"
    );
}

#[test]
fn builds_namespaces_nested_elements_and_mixed_content() {
    let document = DocumentBuilder::new()
        .root("p:root", |root| {
            root.namespace("p", "urn:p")?
                .attribute("lang", "en")?
                .comment("note")?
                .child("p:child", |child| {
                    child.processing_instruction("render", Some("now"))
                })
        })
        .expect("the literal p:root is a valid XML name")
        .build();

    let mut output = String::new();
    block_on(document.write(&mut output)).expect("writing into a String cannot fail");

    assert_eq!(
        output,
        "<p:root xmlns:p=\"urn:p\" lang=\"en\">\
         <!--note--><p:child><?render now?></p:child></p:root>",
        "the document must serialize namespaces and mixed content in order"
    );
}

#[test]
fn rejects_an_invalid_element_name() {
    let result = DocumentBuilder::new().root("1root", Ok);

    assert!(
        matches!(result, Err(Error::ElementName(_))),
        "an element name that starts with a digit must be rejected"
    );
}

#[test]
fn rejects_text_with_a_forbidden_character() {
    let result = DocumentBuilder::new().root("root", |root| root.text("bad\u{0}text"));

    assert!(
        matches!(result, Err(Error::Text(_))),
        "text containing a forbidden XML character must be rejected"
    );
}

#[test]
fn rejects_an_invalid_attribute_name() {
    let result = DocumentBuilder::new().root("root", |root| root.attribute("1bad", "value"));

    assert!(
        matches!(result, Err(Error::AttributeName(_))),
        "an attribute name that starts with a digit must be rejected"
    );
}

#[test]
fn rejects_an_attribute_value_with_a_forbidden_character() {
    let result = DocumentBuilder::new().root("root", |root| root.attribute("name", "bad\u{0}"));

    assert!(
        matches!(result, Err(Error::AttributeValue(_))),
        "an attribute value containing a forbidden XML character must be rejected"
    );
}

#[test]
fn rejects_an_invalid_comment() {
    let result = DocumentBuilder::new().root("root", |root| root.comment("a--b"));

    assert!(
        matches!(result, Err(Error::Comment(_))),
        "a comment containing a double hyphen must be rejected"
    );
}

#[test]
fn rejects_a_reserved_processing_instruction_target() {
    let result =
        DocumentBuilder::new().root("root", |root| root.processing_instruction("xml", None));

    assert!(
        matches!(result, Err(Error::ProcessingInstruction(_))),
        "a processing instruction target reserved by XML must be rejected"
    );
}

#[test]
fn rejects_a_reserved_namespace_prefix() {
    let result = DocumentBuilder::new().root("root", |root| root.namespace("xmlns", "urn:x"));

    assert!(
        matches!(result, Err(Error::Namespace(_))),
        "the xmlns prefix must not be declared as a namespace prefix"
    );
}

#[test]
fn rejects_an_invalid_declaration_version() {
    let result = DocumentBuilder::new().declaration("2.0", "UTF-8", None);

    assert!(
        matches!(result, Err(Error::Version(_))),
        "an unsupported XML version must be rejected"
    );
}

#[test]
fn writes_pre_escaped_text_verbatim() {
    let document = DocumentBuilder::new()
        .root("root", |root| root.pre_escaped_text("a &amp; b"))
        .expect("the literal root is a valid XML name")
        .build();

    let mut output = String::new();
    block_on(document.write(&mut output)).expect("writing into a String cannot fail");

    assert_eq!(
        output, "<root>a &amp; b</root>",
        "pre-escaped text must not be escaped a second time"
    );
}

#[test]
fn writes_a_default_namespace() {
    let document = DocumentBuilder::new()
        .root("root", |root| root.default_namespace("urn:x"))
        .expect("the literal root is a valid XML name")
        .build();

    let mut output = String::new();
    block_on(document.write(&mut output)).expect("writing into a String cannot fail");

    assert_eq!(
        output, "<root xmlns=\"urn:x\"></root>",
        "a default namespace must serialize as an xmlns attribute"
    );
}
