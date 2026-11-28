# XML 1.0 compliance

`kus-xml` is a writer: it serializes Rust values into an `AsyncWrite` sink. It
does not parse XML, build a DOM, or verify the bytes it produces. The reference
specification is XML 1.0 (Fifth Edition, W3C Recommendation, 26 November 2008).
The crate targets XML 1.0 text and UTF-8; it does not convert between character
encodings.

## Guarantees provided

- `XmlStr::try_from` rejects characters forbidden by the XML `Char` production:
  control characters, `U+FFFE` and `U+FFFF`. Rust `str` cannot contain surrogate
  code points.
- `XmlName::try_from` validates the full XML 1.0 `Name` grammar: a non-empty
  string beginning with `NameStartChar` and containing only `NameChar`s. This
  includes the Unicode ranges from the specification, not just ASCII.
  `ElementName::try_from` and `AttributeName::try_from` wrap `XmlName`.
- `AttributeValue::write` produces a valid `AttValue` for CDATA-style attributes:
  `&`, `<`, `"` and `'` are escaped, and tab, LF and CR are each written as one
  space. The value is written in double quotes.
- `TextContent::Unescaped` escapes `&`, `<` and `>`. Escaping `>` also prevents
  the forbidden `]]>` sequence from appearing in character data.
- Element syntax is correct: attributes are preceded by a space, the end tag
  uses the same name as the start tag, and empty elements are written as an
  explicit start/end tag pair.
- `DocumentDeclaration` stores `version` as `XmlVersion` and `encoding` as
  `XmlEncoding`. Their `try_from` constructors validate `VersionNum` (`1.`
  followed by at least one digit) and `EncName`, so those fields cannot hold
  invalid values when constructed through `try_from`. The optional `standalone`
  field is written after `encoding` as `yes` or `no`; `write` itself only
  reports sink failures.
- When a document is written through `Document`, the XML declaration, if
  present, is written before the root element.

## Guarantees not provided

- **Duplicate attribute names are not checked.** This is the responsibility of
  the user of the library. The built-in array and slice `Attributes`
  implementations write every attribute they are given, so callers must ensure
  names are unique. Repeating an attribute name produces a start tag that is
  not well-formed.
- Namespaces are not validated. `:` is accepted as a `NameChar`, but prefix
  bindings, `xmlns` attributes, undeclared prefixes and reserved `xml*` names
  are not checked. The XML Namespaces specification is out of scope.
- `TextContent::Escaped` is written verbatim. The caller must ensure it contains
  only XML `Char`s, no literal `&` or `<`, and no `]]>` sequence.
- `unchecked` constructors on `XmlStr`, `XmlName`, `ElementName`,
  `AttributeName`, `AttributeValue`, `XmlVersion` and `XmlEncoding`, and raw `T`
  values stored in `TextContent`, bypass validation. The caller is responsible
  for their XML validity.
- Carriage returns in element text are written literally. XML processors
  normalize CR and CRLF to LF on input, so a literal CR does not round-trip as
  CR. A character reference must be supplied by the caller if that distinction
  matters.
- The crate does not check that a declaration matches the encoding of the bytes
  eventually produced by the writer. Since `AsyncWrite` produces Unicode text,
  declare an encoding only when the caller writes bytes in that encoding. In
  practice, use `UTF-8`.
- Names beginning with `xml` in any case are reserved by the specification. The
  library accepts them and does not enforce the reservation.

## Functionality implemented

- Validated wrappers with inherent `try_from` constructors and `unchecked`
  alternatives. `XmlStr`, `XmlName`, `XmlVersion` and `XmlEncoding` are aliases
  of `Validated<S, R>`; each rule implements `XmlRule` and has its own submodule
  in `str`.
- Element names, attribute names and attribute values, with generic borrowed or
  owned storage.
- `ElementContent` with three cases: no content, text, or child elements.
- `Elements` implementations for `()`, slices and arrays of `Element`.
- `Attributes` implementations for `()`, slices and arrays of `Attribute`, plus
  `WriteElements` and `WriteAttributes` for custom implementations.
- Async `Writable` implementations for documents, declarations, elements,
  attributes, text content, `&str` and `char`.
- Optional XML declaration with `version`, `encoding` and `standalone`.
- Escaping for attribute values and unescaped text as described above.
- Integration tests in `tests/xml_spec.rs` covering character validation, name
  grammar, declaration syntax, attribute-value normalization and text escaping.

## Functionality not implemented

- Parsing, validation of produced output, and round-tripping.
- Document type declarations (DTD), entity declarations, character references
  supplied by the caller, and validity constraints.
- Comments, processing instructions, CDATA sections, and `Misc` before or after
  the root element.
- Mixed content: an element cannot contain both text and child elements at the
  same time.
- Namespace processing and namespace-aware name checks.
- XML 1.1, alternative encodings, and encoding conversion.
- Tokenized or enumerated attribute types and their additional whitespace
  collapsing; all attributes are written as CDATA.
- Self-closing empty-element tags; empty elements use an explicit end tag.
- Rich error types for write-time failures: `Writable::write` is async and
  returns `fmt::Error`. Invalid values are rejected by `try_from` constructors,
  not during serialization. The caller chooses the executor that polls the
  future.
