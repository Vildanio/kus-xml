# Type safety

This document describes the guarantees provided by the typed API today and the
cases that remain the caller's responsibility. The XML 1.0 scope and publish
gate are described in the [README](../README.md).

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
- `Comment::try_from` validates XML characters, rejects `--` anywhere in the
  content and rejects a trailing `-`, so the written `<!--...-->` cannot end
  with `--->`.
- `ProcessingInstructionTarget::try_from` validates the full XML `Name` grammar
  and rejects `xml` in any ASCII case. `ProcessingInstructionData::try_from`
  validates XML characters and rejects `?>`. `ProcessingInstruction::try_from`
  validates both parts, and `write` inserts exactly one space before data when
  data is present.
- At document level, `Document::prolog` and `Document::epilog` accept types
  implementing `DocumentNode`. `WriteDocumentNode` exposes only `comment` and
  `processing_instruction`, and `Comment` and `ProcessingInstruction` implement
  `DocumentNode`. Character data and extra elements therefore cannot be written
  around the root element. An XML declaration, when present, is written before
  the prolog.
- In element content, `ElementContent` is implemented by `TextContent`, `Element`,
  `Comment` and `ProcessingInstruction`. `WriteElementContent` exposes only
  `element`, `text`, `comment` and `processing_instruction`, so custom
  implementations cannot write anything else. Arrays and slices of an `ElementContent`
  type write their nodes in order, and a local enum can interleave different
  node kinds. `WriteAttributes` exposes only `attribute`, so comments and PIs
  cannot be written inside a start tag.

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
- `unchecked` constructors on `XmlStr`, `XmlName`, `XmlVersion`, `XmlEncoding`,
  `XmlComment`, `XmlPiTarget`, `XmlPiData`, `ElementName`, `AttributeName`,
  `AttributeValue`, `Comment`, `ProcessingInstructionTarget`,
  `ProcessingInstructionData` and `ProcessingInstruction`, and raw `T` values
  stored in `TextContent`, bypass validation. The caller is responsible for
  their XML validity.
- The writer does not insert whitespace between adjacent prolog, element or
  epilog nodes. Callers who need readable output must add whitespace through a
  text node where XML allows it.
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
