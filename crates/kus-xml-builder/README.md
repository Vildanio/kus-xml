# kus-xml-builder

A fluent builder for XML documents. It is a thin wrapper over the
`kus-xml-document` model: every name, value, comment, processing instruction and
namespace declaration is validated through `kus-xml-document` and
`kus-xml-str` while it is added, and the finished value is a regular
`kus_xml_document::Document`.

Strings are borrowed from the caller and nodes are stored inline in the
builder's type. Nothing is allocated: the crate is `no_std` and does not use
`alloc`. Serialize the result with `kus_xml_document::Writable` into any
`AsyncWrite` sink.

The tradeoff of allocation-free composition is that the concrete type grows
with the number of attributes and nodes. The builder is therefore intended for
small and medium documents; for large dynamic collections use the arrays and
slices accepted directly by `kus-xml-document`.

## Installation

```sh
cargo add kus-xml-builder
```

The crate is `no_std`, does not use `alloc` and requires Rust 1.85 or newer.
API documentation is available on
[docs.rs](https://docs.rs/kus-xml-builder).

## Usage

See `examples/simple.rs` for a complete document. The builder has two stages:

- `DocumentBuilder` collects the declaration and prolog and requires a root
  element.
- `DocumentRootBuilder` collects the epilog and converts the result with
  `build`.

`ElementBuilder` collects attributes, namespace declarations and content.
Nested elements are added with `child` and receive their own `ElementBuilder`.
Every fallible step returns `Result<_, kus_xml_builder::Error>`, so the same
error type flows through `?` in the closures:

```rust
# use kus_xml_builder::DocumentBuilder;
# fn main() -> Result<(), kus_xml_builder::Error> {
let _document = DocumentBuilder::new()
    .declaration("1.0", "UTF-8", None)?
    .root("root", |root| {
        root.attribute("lang", "en")?
            .text("Hello")?
            .child("child", |child| child.text("nested"))
    })?
    .build();
# Ok(())
# }
```

Attributes, element content and prolog/epilog nodes are accumulated with
`Pair<A, B>`, which writes its two values in order. A single attribute is
wrapped in `AttributeItem` so it can participate in the same accumulation.
These types appear in the built document's type, but they are created by the
builder rather than by hand.

## Validation and guarantees

The builder adds no XML rules of its own. It delegates to the document types:

- Element and attribute names use `ElementName::try_from` and
  `AttributeName::try_from`.
- Attribute values use `AttributeValue::try_from`, so forbidden characters are
  rejected and the value is escaped on write.
- `text` validates the XML `Char` production and escapes `&`, `<` and `>`;
  `pre_escaped_text` validates the characters but writes the text verbatim.
- `comment`, `processing_instruction`, `default_namespace` and `namespace`
  delegate to their `kus-xml-document` constructors.
- The declaration validates `VersionNum` and `EncName`.

The output guarantees and the escaping rules are documented in the
`kus-xml-document` README. Because the builder produces that crate's `Document`,
the same limitations apply.

## Limitations

- Duplicate attribute names and duplicate namespace declarations are not
  detected. They are written in insertion order.
- Namespace prefixes are not tracked across elements. Undeclared prefixes and
  out-of-scope bindings are the caller's responsibility.
- The builder validates text characters but, like the underlying writer, does
  not convert encodings or add whitespace between nodes.
- The type of a built document includes every node. Very deep or very large
  trees increase compile time and the size of the value on the stack.

## License

Licensed under the [MIT License](https://github.com/Vildanio/kus-xml/blob/main/LICENSE).
