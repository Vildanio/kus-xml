#![allow(missing_docs, reason = "Just showcase")]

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
    let mut future = Box::pin(future);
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
            version: XmlVersion::try_from("1.0").expect("Trust me"),
            encoding: XmlEncoding::try_from("UTF-8").expect("Trust me"),
            standalone: None,
        }),
        prolog: (),
        root: Element {
            name: ElementName::try_from("greeting").expect("Trust me"),
            attributes: [Attribute {
                name: AttributeName::try_from("lang").expect("Trust me"),
                value: AttributeValue::try_from("en & \"US\"").expect("Trust me"),
            }],
            content: TextContent::Unescaped("Hello & goodbye"),
        },
        epilog: (),
    };

    let mut output = String::new();
    block_on(document.write(&mut output)).expect("Trust me");

    assert_eq!(
        output,
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
             <greeting lang=\"en &amp; &quot;US&quot;\">Hello &amp; goodbye</greeting>",
        "Trust me"
    );
}
