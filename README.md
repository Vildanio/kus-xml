# kus-xml

A declarative, zero-copy XML writer for Rust.

Values are validated once, stored as borrowed strings or collections of your
choosing, and streamed straight into any `AsyncWrite` sink (`String` works
through the blanket `fmt::Write` implementation). No DOM or intermediate buffer
is built.

## Goals

- **Type safety.** Invalid names, values, versions and encodings are rejected
  when values are constructed, so well-typed values produce well-formed output
  by construction.
- **Performance.** Validation happens once and documents are streamed directly
  into the caller's sink. Allocation and owned storage are optional and chosen
  by the user, not imposed by the library.
- **Full XML 1.0 conformance.** Complete XML 1.0 support is the release gate:
  the crate is not published until the specification is fully implemented.
  XML 1.1 is not planned in the foreseeable future.
- **Runtime independence.** The core is `no_std` and async-friendly: the crate
  provides futures, while the caller provides the executor and the sink.
- **Future parsing.** Parsing is planned as an additive layer that reuses the
  same validated types and conformance rules.

## Current status

Generation only; the crate is not published yet. The writer
targets XML 1.0 (Fifth Edition, W3C Recommendation, 26 November 2008) text and
UTF-8, does not convert between encodings, and does not parse XML or verify the
bytes it produces. It currently covers declarations, elements, attributes, text
content, nested elements, comments, processing instructions, qualified names and
namespace declarations. See
[Type safety](docs/type-safety.md) for the exact guarantees. Progress is tracked in
[GitHub issues](https://github.com/Vildanio/kus-xml/issues) and
[GitHub milestones](https://github.com/Vildanio/kus-xml/milestones).

## Usage

```rust
use std::{
    future::Future,
    task::{Context, Poll, Waker},
};

use kus_xml::{
    Attribute, AttributeName, AttributeValue, Document, DocumentDeclaration, Element, ElementName,
    TextContent, Writable, XmlEncoding, XmlVersion,
};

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

let document = Document {
    declaration: Some(DocumentDeclaration {
        version: XmlVersion::try_from("1.0").unwrap(),
        encoding: XmlEncoding::try_from("UTF-8").unwrap(),
        standalone: None,
    }),
    prolog: (),
    root: Element {
        name: ElementName::try_from("greeting").unwrap(),
        attributes: [Attribute {
            name: AttributeName::try_from("lang").unwrap(),
            value: AttributeValue::try_from("en & \"US\"").unwrap(),
        }],
        content: TextContent::Unescaped("Hello & goodbye"),
    },
    epilog: (),
};

let mut output = String::new();
block_on(document.write(&mut output)).unwrap();

assert_eq!(
    output,
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
         <greeting lang=\"en &amp; &quot;US&quot;\">Hello &amp; goodbye</greeting>"
);
```

All serializable items implement the `Writable` trait, whose `write` method is
async and returns `fmt::Result`. The crate writes into an `AsyncWrite` sink; the
blanket implementation covers `fmt::Write` sinks such as `String`. It does not
use `std::io::Write` and does not depend on an async runtime: the caller polls
the future with the executor of their choice. Custom sinks implement
`AsyncWrite::write_str`; `write_char` has a default implementation. Neither
trait requires `Send` or a specific executor. For the common XML 1.0 / UTF-8
case, use `DocumentDeclaration::default()` instead of constructing the
declaration fields manually.

`TextContent`, `Comment`, `ProcessingInstruction` and `Element` implement both
`Writable` and `ElementContent` (comments and PIs also implement `DocumentNode`). When
several of these traits are in scope, use `Writable::write(&value, &mut sink)` to
write a single value directly to a sink without ambiguity.

### Elements and documents

`Element` combines an `ElementName`, an attributes collection implementing
`Attributes`, and content implementing `ElementContent`. `Document` adds an optional
`DocumentDeclaration`, a `prolog` and an `epilog` around an `Element` root.
`DocumentNode` implementations describe the comments and processing instructions
allowed in the prolog and epilog. `()` means no nodes; arrays and slices of a
type implementing either trait write their items in order.

```rust
use kus_xml::{Element, ElementName, TextContent, Writable};

let element = Element {
    name: ElementName::unchecked("greeting"),
    attributes: (),
    content: TextContent::Unescaped("Hello"),
};

let mut output = String::new();
block_on(element.write(&mut output)).unwrap(); // `block_on` from the first example
assert_eq!(output, "<greeting>Hello</greeting>");
```

`WriteElementContent` exposes `element`, `text`, `comment` and
`processing_instruction`; `WriteDocumentNode` exposes `comment` and
`processing_instruction`; `WriteAttributes` exposes `attribute` and `namespace`.
These are
the building blocks for custom content, prolog/epilog and attribute collections.
Duplicate attribute names are not checked; callers must ensure they are unique,
including with the built-in array and slice `Attributes` implementations.

### Comments and processing instructions

`Comment` writes `<!--...-->` and `ProcessingInstruction` writes `<?target data?>`.
Their content is validated at construction and written verbatim; no escaping is
needed inside these constructs.

```rust
use kus_xml::{Comment, ProcessingInstruction, Writable};

let comment = Comment::try_from("a & b < c").unwrap();
let instruction =
    ProcessingInstruction::try_from(("xml-stylesheet", Some("href=\"style.xsl\""))).unwrap();

let mut output = String::new();
block_on(comment.write(&mut output)).unwrap(); // `block_on` from the first example
block_on(instruction.write(&mut output)).unwrap();

assert_eq!(
    output,
    "<!--a & b < c--><?xml-stylesheet href=\"style.xsl\"?>"
);
```

`Comment::try_from` rejects XML-forbidden characters, `--` and a trailing `-`.
A PI target must satisfy the XML `Name` grammar and must not be `xml` in any
ASCII case. PI data must contain XML characters and must not contain `?>`.
`ProcessingInstruction::try_from((target, data))` validates both parts together;
`data` is an `Option<Data>` (for example, `None::<&str>`). A PI with no data
writes `<?target?>`.

#### Placement rules

XML permits comments and PIs at document level only in the prolog and epilog,
and never as document-level text or extra elements. `Comment` and
`ProcessingInstruction` implement `DocumentNode`; put an ordered collection in
`Document::prolog` or `Document::epilog`. If a declaration is present, it is
written before the prolog. Inside an element, comments and PIs may be
interleaved with character data and child elements because `TextContent`,
`Element`, `Comment` and `ProcessingInstruction` implement `ElementContent`. Use a
local enum implementing `ElementContent` or `DocumentNode` when different node kinds
must be mixed in one collection. `WriteAttributes` exposes no way to write
either node inside a start tag.

```rust
use std::fmt;

use kus_xml::{
    AsyncWrite, Comment, Document, DocumentDeclaration, Element, ElementContent, ElementName,
    ProcessingInstruction, TextContent, Writable, WriteElementContent,
};

enum Node {
    Text(TextContent<&'static str>),
    Comment(Comment<&'static str>),
    ProcessingInstruction(ProcessingInstruction<&'static str, &'static str>),
}

impl ElementContent for Node {
    async fn write<W: AsyncWrite>(
        &self,
        write: &mut WriteElementContent<'_, W>,
    ) -> fmt::Result {
        match self {
            Self::Text(text) => write.text(text).await,
            Self::Comment(comment) => write.comment(comment).await,
            Self::ProcessingInstruction(instruction) => {
                write.processing_instruction(instruction).await
            }
        }
    }
}

let prolog = [Comment::try_from("before").unwrap()];
let nodes = [
    Node::Text(TextContent::Unescaped("a & b")),
    Node::Comment(Comment::try_from("note").unwrap()),
    Node::ProcessingInstruction(ProcessingInstruction::try_from(("t", Some("d"))).unwrap()),
];
let document = Document {
    declaration: Some(DocumentDeclaration::default()),
    prolog,
    root: Element {
        name: ElementName::unchecked("root"),
        attributes: (),
        content: nodes,
    },
    epilog: (),
};

let mut output = String::new();
block_on(document.write(&mut output)).unwrap(); // `block_on` from the first example
assert_eq!(
    output,
    "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
     <!--before--><root>a &amp; b<!--note--><?t d?></root>"
);
```

### Namespaces

`QualifiedName::try_from` validates a prefix and local part as NCNames separated
by one colon. Unprefixed names are accepted too. `ElementName::from_qualified`
and `AttributeName::from_qualified` wrap a checked `QualifiedName`; raw names
from `ElementName::try_from`, `AttributeName::try_from` and their `unchecked`
constructors remain available.

`NamespaceDeclaration::try_default` writes `xmlns="uri"`, and
`NamespaceDeclaration::try_prefixed` writes `xmlns:prefix="uri"`. The namespace
name is escaped as an attribute value. Prefix bindings are checked for reserved
`xmlns`/`xml` forms and XML 1.0 forbids undeclaring a prefixed namespace.
Bindings are not tracked across the document, so undeclared prefixes and
duplicate declarations remain the caller's responsibility.

```rust
use kus_xml::{
    Attribute, AttributeName, AttributeValue, Element, ElementName,
    NamespaceDeclaration, QualifiedName, TextContent, Writable,
};

let element = Element {
    name: ElementName::from_qualified(QualifiedName::try_from("p:root").unwrap()),
    attributes: (
        NamespaceDeclaration::try_prefixed("p", "urn:p").unwrap(),
        [Attribute {
            name: AttributeName::from_qualified(QualifiedName::try_from("p:id").unwrap()),
            value: AttributeValue::try_from("42").unwrap(),
        }],
    ),
    content: TextContent::Unescaped("content"),
};

let mut output = String::new();
block_on(element.write(&mut output)).unwrap(); // `block_on` from the first example
assert_eq!(
    output,
    "<p:root xmlns:p=\"urn:p\" p:id=\"42\">content</p:root>"
);
```

### Validation and escaping

`XmlStr`, `XmlName`, `XmlNcName`, `XmlPrefix`, `XmlLocalName`, `XmlNamespaceUri`,
`XmlVersion`, `XmlEncoding`, `XmlComment`, `XmlPiTarget` and `XmlPiData` are
aliases of `Validated<S, R>`; rules live in the `str` module and
custom rules can be used directly. Wrappers expose inherent `try_from` and
`unchecked` constructors. `TextContent::Escaped` and raw `T` values are stored
as-is, so callers remain responsible for their XML validity. See
[Type safety](docs/type-safety.md) for the full guarantees and limitations.

Escaping rules:

| Value | Behavior |
| --- | --- |
| Attribute value | `&` → `&amp;`, `<` → `&lt;`, `"` → `&quot;`, `'` → `&apos;`; tab, LF and CR each become one space; `>` is left as-is |
| `TextContent::Unescaped` | `&` → `&amp;`, `<` → `&lt;`, `>` → `&gt;`; quotes are left as-is |
| `TextContent::Escaped` | Written verbatim; must already be valid XML character data |

Escaping `>` in `TextContent::Unescaped` also prevents the forbidden `]]>`
sequence in character data. Empty elements are written as `<name></name>`.

### Spec compliance tests

`tests/xml_spec.rs` covers the XML 1.0 `Char` and `Name` productions, declaration
syntax (including `standalone`), attribute-value normalization, character-data
escaping, comments, processing instructions and namespace validation. See
[docs/type-safety.md](docs/type-safety.md) for the exact guarantees and
limitations. Run everything with:

```sh
just check
```

`just check` runs Clippy with warnings denied, the test suite (including the
crate-level doctest), and rustdoc. Use `cargo test` for tests only and
`cargo fmt` to format the code.

### Memory model

The generic parameters of `Document`, `Element`, and the validated wrappers let
you choose borrowed or owned storage without forcing allocation. The library
only writes to the sink you provide and never builds an intermediate tree.

### Benchmarking

Benchmarks use [Criterion](https://crates.io/crates/criterion) and live in
`benches/`:

- `benches/serialization.rs` measures end-to-end document/element writing,
  scaling by attributes and child elements, and compares the same output with
  manual `write!` calls, `quick-xml` and `xml` (the crate formerly named
  `xml-rs`);
- `benches/primitives.rs` measures validation (`XmlStr`, `ElementName`,
  `AttributeName`, `AttributeValue`) and escaping into `String` and into a
  non-allocating `fmt::Write` sink.

```sh
just bench          # full run, writes reports to target/criterion
just bench-quick    # one iteration per benchmark, smoke check
just bench-save     # save the current run as baseline "before"
just bench-compare  # compare the current run with that baseline
```

`just check` also compiles the benches with `cargo bench --no-run`.

All measurements use stable Rust 1.100.0, release profile, Intel Core i3-8100
@ 3.60 GHz, Windows 10.0.19045, 60 samples, 500 ms warm-up and 3 s measurement
per benchmark (2026-11-27). Numbers below are median estimates from one run;
repeat on the target machine before making decisions. The full report with
confidence intervals is generated under `target/criterion/`.

**End-to-end comparison** — identical document,
`<root lang="en"><child>Hello world</child></root>`, written into a pre-sized
buffer:

| Implementation | Time | Throughput |
| --- | --- | --- |
| manual `write!` | 68.3 ns | 684 MiB/s |
| `kus_xml::Element::write` | 142.7 ns | 327 MiB/s |
| `quick_xml::writer::Writer` (events) | 406.8 ns | 115 MiB/s |
| `xml::EventWriter` | 811.4 ns | 57.6 MiB/s |

**Scaling within `kus-xml`** (fresh `String` unless noted):

| Scenario | Time | Throughput |
| --- | --- | --- |
| 32 B text, fresh buffer | 974.2 ns | 45.0 MiB/s |
| 32 B text, preallocated buffer | 60.5 ns | 726 MiB/s |
| 1 KiB text, fresh buffer | 626.5 ns | 166 MiB/s |
| 1 KiB text, preallocated buffer | 195.7 ns | 531 MiB/s |
| 32 KiB text, fresh buffer | 45.8 µs | 561 MiB/s |
| declaration off / on | 276.4 ns / 390.4 ns | 82.8 / 151 MiB/s |
| 1 / 4 / 16 attributes | 292.2 ns / 484.9 ns / 1.32 µs | 94.7 / 122 / 144 MiB/s |
| 1 / 10 / 100 / 1000 children | 948 ns / 936 ns / 3.75 µs / 31.0 µs | 1.06 / 10.7 / 26.6 / 32.2 Melem/s |

**Validation and escaping** (selected medians):

| Operation | Input | Time |
| --- | --- | --- |
| `XmlStr::try_from` | 8 B ASCII | 15.7 ns |
| `XmlStr::try_from` | 1.28 KiB ASCII | 2.12 µs |
| `ElementName::try_from` | 1.28 KiB ASCII | 4.53 µs |
| `AttributeValue::try_from` | 1.28 KiB ASCII | 2.07 µs |
| `XmlStr::unchecked` | 8 B ASCII | 6.62 ns |
| `TextContent::Unescaped` → `String` | 96 B, escape-dense | 456 ns |
| `TextContent::Unescaped` → sink | 96 B, escape-dense | 267 ns |
| `AttributeValue::write` → `String` | 96 B, escape-dense | 564 ns |
| `TextContent::Escaped` → `String` | 96 B, escape-dense | 73.5 ns |

The comparison is intentionally limited: `kus-xml` writes into `fmt::Write`
while `quick-xml` and `xml` write bytes into `io::Write`; construction and
validation happen outside the measured section, and empty-element syntax,
declaration casing and escaping rules differ between crates. The scenario
above uses non-empty content and identical bytes for every implementation, so
it measures serialization overhead rather than full feature parity. The
`manual_write` row is a lower bound, not a valid XML builder.
