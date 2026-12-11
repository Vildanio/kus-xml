//! Builds and serializes a document through the builder API.

use std::{
    future::Future,
    task::{Context, Poll, Waker},
};

use kus_xml_builder::DocumentBuilder;
use kus_xml_document::{Standalone, Writable};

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
    let document = DocumentBuilder::new()
        .declaration("1.0", "UTF-8", Some(Standalone::Yes))
        .expect("the literal version and encoding are valid")
        .prolog_comment("before")
        .expect("the literal before is a valid XML comment")
        .root("greeting", |element| {
            element
                .attribute("lang", "en & \"US\"")?
                .default_namespace("urn:greeting")?
                .text("Hello & goodbye")?
                .child("child", |child| child.text("nested"))
        })
        .expect("the literal greeting is a valid XML name")
        .epilog_processing_instruction("after", None)
        .expect("the literal after is a valid processing instruction target")
        .build();

    let mut output = String::new();
    block_on(document.write(&mut output)).expect("writing into a String cannot fail");

    assert_eq!(
        output,
        concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>",
            "<!--before-->",
            "<greeting lang=\"en &amp; &quot;US&quot;\" xmlns=\"urn:greeting\">",
            "Hello &amp; goodbye",
            "<child>nested</child>",
            "</greeting>",
            "<?after?>",
        ),
        "the example document must serialize as expected"
    );
}
