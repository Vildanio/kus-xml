# kus-xml

A declarative, zero-copy XML writer for Rust.

Values are validated once, stored as borrowed strings or collections of your
choosing, and streamed straight into any `std::fmt::Write` (for example,
`String`). No DOM or intermediate buffer is built.

## Usage

```rust
use kus_xml::{
    Attribute, AttributeName, AttributeValue, Document, DocumentDeclaration, Element,
    ElementContent, ElementName, TextContent, Writable,
};

let document = Document {
    declaration: Some(DocumentDeclaration {
        version: AttributeValue::try_from("1.0").unwrap(),
        encoding: AttributeValue::try_from("UTF-8").unwrap(),
    }),
    root: Element {
        name: ElementName::try_from("greeting").unwrap(),
        attributes: [Attribute {
            name: AttributeName::try_from("lang").unwrap(),
            value: AttributeValue::try_from("en & \"US\"").unwrap(),
        }],
        content: ElementContent::<&str, ()>::Text(TextContent::Unescaped("Hello & goodbye")),
    },
};

let mut output = String::new();
document.write(&mut output).unwrap();

assert_eq!(
    output,
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <greeting lang=\"en &amp; &quot;US&quot;\">Hello &amp; goodbye</greeting>"
);
```

All serializable items implement the `Writable` trait, whose `write` method
returns `fmt::Result`. The crate writes into `std::fmt::Write`, not
`std::io::Write`. For the common XML 1.0 / UTF-8 case, use
`DocumentDeclaration::default()` instead of constructing the declaration fields
manually.

### Elements and documents

`Element` combines an `ElementName`, an attributes collection implementing
`Attributes`, and an `ElementContent` value. `Document` adds an optional
`DocumentDeclaration` and an `Element` root. `Elements` implementations describe
child collections used by `ElementContent::Elements`; `()` means no children.

```rust
use std::fmt;

use kus_xml::{
    Element, ElementContent, ElementName, Elements, TextContent, Writable, WriteElements,
};

// A marker type for elements that have no children.
struct NoChildren;

impl Elements for NoChildren {
    fn write<W>(&self, _: &mut WriteElements<W>) -> fmt::Result {
        Ok(())
    }
}

let content: ElementContent<_, NoChildren> =
    ElementContent::Text(TextContent::Unescaped("Hello"));
let element = Element {
    name: ElementName::unchecked("greeting"),
    attributes: (),
    content,
};

let mut output = String::new();
element.write(&mut output).unwrap();
assert_eq!(output, "<greeting>Hello</greeting>");
```

`ElementContent` is `#[non_exhaustive]`, so matches outside the crate need a
wildcard arm. `WriteElements::element` takes a borrowed `Element` and
`WriteAttributes::attribute` takes a borrowed `Attribute`; both are the
building blocks for custom `Elements` and `Attributes` implementations.
Attribute collections are written in order. An `Attributes` implementation is
expected to conform to the XML specification and to handle duplicate-name
collisions itself.

### Validation and escaping

Validated wrappers are created with their inherent `try_from` methods:

- `XmlStr::try_from` rejects XML-forbidden control characters and `U+FFFE` /
  `U+FFFF`.
- `ElementName::try_from`, `AttributeName::try_from` and
  `AttributeValue::try_from` wrap `XmlStr` and return a specific error type.
  The name types check XML characters, not the full XML `Name` grammar.
- `XmlStr`, `ElementName`, `AttributeName` and `AttributeValue` each have an
  `unchecked` constructor that skips validation; the caller is then responsible
  for supplying XML-valid input.

`TextContent::Escaped`, unchecked names and all raw `T` values are stored as-is,
so callers must supply XML 1.0 characters; element and attribute names must also
follow the XML `Name` grammar. Escaping rules:

| Value | Behavior |
| --- | --- |
| Attribute value | `&` → `&amp;`, `<` → `&lt;`, `"` → `&quot;`, `'` → `&apos;`; tab, LF and CR each become one space; `>` is left as-is |
| `TextContent::Unescaped` | `&` → `&amp;`, `<` → `&lt;`, `>` → `&gt;`; quotes are left as-is |
| `TextContent::Escaped` | Written verbatim; must already be valid XML character data |

Escaping `>` in `TextContent::Unescaped` also prevents the forbidden `]]>`
sequence in character data. Empty elements are written as `<name></name>`.

### Spec compliance tests

`tests/xml_spec.rs` covers the XML 1.0 `Char` production, declaration syntax,
attribute-value normalization, and character-data escaping. Run everything with:

```sh
just check
```

`just check` runs Clippy with warnings denied, the test suite (including the
crate-level doctest), and rustdoc. Use `cargo test` for tests only and
`cargo fmt` to format the code.

### Memory model

The generic parameters of `Document`, `Element`, and the validated wrappers let
you choose borrowed or owned storage without forcing allocation. The library
only writes to the formatter you provide and never builds an intermediate tree.
