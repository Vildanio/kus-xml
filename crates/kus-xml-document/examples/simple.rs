//! Minimal example that builds and serializes a document.

use std::{
    future::Future,
    task::{Context, Poll, Waker},
};

use kus_xml_document::{
    Attribute, AttributeName, AttributeValue, Document, DocumentDeclaration, Element, ElementName,
    TextContent, Writable,
};
use kus_xml_str::{XmlEncoding, XmlVersion};

// The library does not provide an executor; this helper is only for the example.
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

fn main() {
    let document = Document {
        declaration: Some(DocumentDeclaration {
            version: XmlVersion::try_from("1.0")
                .expect("the literal 1.0 is a valid XML version number"),
            encoding: XmlEncoding::try_from("UTF-8")
                .expect("the literal UTF-8 is a valid XML encoding name"),
            standalone: None,
        }),
        prolog: (),
        root: Element {
            name: ElementName::try_from("greeting")
                .expect("the literal greeting is a valid XML name"),
            attributes: [Attribute {
                name: AttributeName::try_from("lang")
                    .expect("the literal lang is a valid XML name"),
                value: AttributeValue::try_from("en & \"US\"")
                    .expect("the literal contains only XML characters"),
            }],
            content: TextContent::Unescaped("Hello & goodbye"),
        },
        epilog: (),
    };

    let mut output = String::new();
    block_on(document.write(&mut output)).expect("writing into a String cannot fail");

    assert_eq!(
        output,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
             <greeting lang=\"en &amp; &quot;US&quot;\">Hello &amp; goodbye</greeting>",
        "the example document must serialize as expected"
    );
}
