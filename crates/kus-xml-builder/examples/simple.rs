//! Builds and serializes a document through the builder API.

use kus_xml_builder::DocumentBuilder;
use kus_xml_document::{Standalone, Writable};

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
    document
        .write(&mut output)
        .expect("writing into a String cannot fail");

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
