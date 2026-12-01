# kus-xml-str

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
