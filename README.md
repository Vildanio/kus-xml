# kus-xml

A no-fluff, zero-copy, declarative XML writer for Rust.

Describe the document with borrowed strings and slices, then stream it into any
`std::io::Write`. Attributes and children are held by reference, so no DOM or
intermediate buffer is built.

## Usage

```rust
use kus_xml::{
    Attribute, AttributeValue, Attributes, Document, DocumentDecl, Element, ElementContent,
    FormattingOptions, TextContent, XmlStr,
};

let attributes = [Attribute {
    name: XmlStr::try_from("id").unwrap(),
    value: AttributeValue::try_from("42").unwrap(),
}];

let document = Document {
    declaration: DocumentDecl {
        version: "1.0",
        encoding: "UTF-8",
    },
    root: Element {
        name: XmlStr::try_from("root").unwrap(),
        attributes: Attributes::try_from(attributes.as_slice()).unwrap(),
        content: ElementContent::Text(TextContent::try_from("Hello & goodbye").unwrap()),
    },
};

let mut output = Vec::new();
document
    .write(&mut output, &FormattingOptions::default())
    .unwrap();
assert_eq!(
    String::from_utf8(output).unwrap(),
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?><root id=\"42\">Hello &amp; goodbye</root>"
);

let name: &str = document.root.name.into();
assert_eq!(name, "root");
```

### Formatting

`Document::write` and `Element::write` take `FormattingOptions`. Its default
value uses double-quoted attributes and self-closing empty elements; pass a
custom value to change this. `Attribute::write` takes only
`AttributeValueQuotes`; `DocumentDecl::write` and `TextContent::write` need no
options:

```rust
use kus_xml::{AttributeValueQuotes, FormattingOptions, SingleElementStyle};

let options = FormattingOptions {
    attribute_value_quotes: AttributeValueQuotes::SingleQuotes,
    single_element_style: SingleElementStyle::DoubleTag,
};
// document.write(&mut output, &options)?;
```

### Validation

The validated string types in `kus_xml` borrow their input and reject invalid characters.
Construct them with `TryFrom<&str>`. The only way to read the underlying string is
`From<T> for &str` (for example, `let value: &str = xml_str.into()`).
Escaping is done while writing:

- `XmlStr` — no XML-forbidden control characters or noncharacters
- `AttributeValue` — escaped `&`, `<` and quotes; tab, line feed and carriage return become a space
- `TextContent` — escaped `&`, `<`, `>`; quotes left as-is
- `CommentStr` — no `--` and no trailing `-`

`Attributes::try_from(&[Attribute])` rejects duplicate attribute names.

### Memory model
There are 3 generics in this library:
- `S`  - type of reference which holds string data.
- `ES` - type of collection which holds sets of elements.
- `AS` - type of collection which holds sets of attributes.

They are essential to keep API declarative and efficient at the same time.
