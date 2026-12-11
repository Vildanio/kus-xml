# kus-xml-str

Validation rules for the strings that appear in XML documents. Every rule
implements `XmlRule`, and each rule has a type alias wrapping
`Validated<S, R>`. Invalid values are rejected at construction, so the writer in
`kus-xml-document` can rely on checked values.

## Installation

```sh
cargo add kus-xml-str
```

The crate is `no_std`, has no default features and requires Rust 1.85 or newer.
API documentation is available on
[docs.rs](https://docs.rs/kus-xml-str).

## Validated strings

The crate re-exports one alias per rule at the crate root. Each wrapper exposes
inherent `try_from` and `unchecked` constructors, `as_str`, and `into_inner`.
Custom rules can be used directly with `Validated<S, R>` or `XmlRule::validate`.

| Alias | Validates |
| --- | --- |
| `XmlStr` | The XML 1.0 `Char` production: no control characters, `U+FFFE` or `U+FFFF` |
| `XmlName` | The XML 1.0 `Name` production, including the Unicode `NameStartChar` and `NameChar` ranges |
| `XmlNcName` | The Namespaces 1.0 `NCName` production: a `Name` without colons |
| `XmlPrefix` | A namespace prefix: an `NCName` other than `xmlns` (case-insensitive) |
| `XmlLocalName` | The local part of a qualified name: an `NCName` |
| `XmlNamespaceUri` | An XML character string without whitespace or URI-excluded characters; empty is allowed to undeclare the default namespace |
| `XmlVersion` | `VersionNum`: `1.` followed by at least one digit, then only digits (`1.0`, `1.1`, ...) |
| `XmlEncoding` | `EncName`: an ASCII letter followed by ASCII letters, digits, `.`, `_` or `-` |
| `XmlComment` | XML characters, no `--`, and no trailing `-` |
| `XmlPiTarget` | The XML `Name` production, but not `xml` in any ASCII case |
| `XmlPiData` | XML characters and no `?>` |

The validation rules are also re-exported at the crate root as the `*Rule`
types. Each rule's error type is available as an `InvalidXml*Error`.

## Guarantees not provided

- `unchecked` constructors bypass validation; the caller is responsible for the
  value's XML validity.
- `XmlNamespaceUri` checks characters, not URI syntax. Relative and absolute
  references are both accepted, and no URI parser is run.
- `XmlVersion` and `XmlEncoding` validate the grammar only. They do not check
  that the declared version or encoding is supported by a processor.
- Names beginning with `xml` in any case are reserved by the specification. The
  rules accept them (except for `XmlPiTarget`, which must reject `xml`) and do
  not enforce the reservation.

## License

Licensed under the [MIT License](https://github.com/Vildanio/kus-xml/blob/main/LICENSE).
