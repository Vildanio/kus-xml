# kus-xml

A workspace of three `no_std` crates for working with XML documents in Rust:

- [`kus-xml-str`](crates/kus-xml-str) — validation of the strings used in XML
  documents.
- [`kus-xml-document`](crates/kus-xml-document) — generation of correct XML
  documents without an intermediate tree.
- [`kus-xml-builder`](crates/kus-xml-builder) — an allocation-free fluent
  builder on top of `kus-xml-document`.

See each crate's README for the full guarantees and limitations.

## Installation

```sh
cargo add kus-xml-str
cargo add kus-xml-document
cargo add kus-xml-builder
```

## MSRV

The workspace requires Rust 1.85 or newer and builds for `no_std` targets,
including bare-metal targets without `alloc`.

## License

Licensed under the [MIT License](LICENSE).
