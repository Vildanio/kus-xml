//! End-to-end serialization benchmarks, including cross-crate comparisons.

mod support;

use std::{
    fmt::{self, Write},
    hint::black_box,
    time::Duration,
};

use criterion::{
    BatchSize, BenchmarkGroup, BenchmarkId, Criterion, Throughput, criterion_group, criterion_main,
    measurement::WallTime,
};
use kus_xml::{
    Attribute, AttributeName, AttributeValue, Document, DocumentDeclaration, Element,
    ElementContent, ElementName, TextContent, Writable,
};

use support::{Fixture, block_on};

const EXPECTED_COMPARISON_OUTPUT: &str = "<root lang=\"en\"><child>Hello world</child></root>";

const ATTRIBUTE_NAMES: [&str; 16] = [
    "a0", "a1", "a2", "a3", "a4", "a5", "a6", "a7", "a8", "a9", "a10", "a11", "a12", "a13", "a14",
    "a15",
];

#[derive(Debug, Clone, Copy)]
enum Declaration {
    Off,
    On,
}

fn config() -> Criterion {
    Criterion::default()
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(3))
        .sample_size(60)
        .without_plots()
}

fn text_document(text: &str, declaration: Declaration) -> impl Writable + '_ {
    Document {
        declaration: match declaration {
            Declaration::Off => None,
            Declaration::On => Some(DocumentDeclaration::default()),
        },
        root: Element {
            name: ElementName::unchecked("root"),
            attributes: (),
            content: ElementContent::<&str, ()>::Text(TextContent::Unescaped(text)),
        },
    }
}

fn attribute_document<'a>(
    attributes: &'a [Attribute<&'static str, &'static str>],
) -> impl Writable + 'a {
    Element {
        name: ElementName::unchecked("root"),
        attributes,
        content: ElementContent::<&str, ()>::Text(TextContent::Unescaped("hello")),
    }
}

fn children_document<'a>(
    children: &'a [Element<&'static str, (), &'static str, ()>],
) -> impl Writable + 'a {
    Element {
        name: ElementName::unchecked("root"),
        attributes: (),
        content: ElementContent::<&'static str, &'a [Element<&'static str, (), &'static str, ()>]>::Elements(children),
    }
}

fn attribute_fixture(count: usize) -> Vec<Attribute<&'static str, &'static str>> {
    ATTRIBUTE_NAMES
        .into_iter()
        .take(count)
        .map(|name| Attribute {
            name: AttributeName::unchecked(name),
            value: AttributeValue::unchecked("value"),
        })
        .collect()
}

fn children_fixture(count: usize) -> Vec<Element<&'static str, (), &'static str, ()>> {
    (0..count)
        .map(|_| Element {
            name: ElementName::unchecked("child"),
            attributes: (),
            content: ElementContent::<&str, ()>::Text(TextContent::Unescaped("hello")),
        })
        .collect()
}

fn write_into_string(document: &impl Writable, output: &mut String) {
    block_on(black_box(document).write(output))
        .expect("writing a document into a String cannot fail");
}

fn set_bytes_throughput(group: &mut BenchmarkGroup<'_, WallTime>, document: &impl Writable) {
    let mut output = String::new();
    write_into_string(document, &mut output);
    group.throughput(Throughput::Bytes(
        u64::try_from(output.len()).expect("output length fits in u64"),
    ));
}

fn bench_document(c: &mut Criterion) {
    let fixture = Fixture::new();
    let mut group = c.benchmark_group("document");

    let large_text = fixture.clean_text.repeat(280);
    for (label, text) in [
        ("32B", "Hello & goodbye <world>"),
        ("1KiB", fixture.clean_text.as_str()),
        ("32KiB", large_text.as_str()),
    ] {
        let document = text_document(text, Declaration::Off);
        let mut expected = String::new();
        block_on(document.write(&mut expected)).expect("fixture document is writable");
        let bytes = u64::try_from(expected.len()).expect("output length fits in u64");
        group.throughput(Throughput::Bytes(bytes));

        group.bench_with_input(
            BenchmarkId::new("text/fresh", label),
            &document,
            |b, doc| {
                b.iter(|| {
                    let mut output = String::new();
                    write_into_string(doc, &mut output);
                    black_box(output)
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("text/preallocated", label),
            &document,
            |b, doc| {
                b.iter_batched(
                    || String::with_capacity(expected.len()),
                    |mut output| {
                        write_into_string(doc, &mut output);
                        black_box(output)
                    },
                    BatchSize::SmallInput,
                );
            },
        );
    }

    let short = text_document("Hello world", Declaration::Off);
    set_bytes_throughput(&mut group, &short);
    group.bench_function("declaration/off", |b| {
        b.iter(|| {
            let mut output = String::new();
            write_into_string(&short, &mut output);
            black_box(output)
        });
    });

    let with_declaration = text_document("Hello world", Declaration::On);
    set_bytes_throughput(&mut group, &with_declaration);
    group.bench_function("declaration/on", |b| {
        b.iter(|| {
            let mut output = String::new();
            write_into_string(&with_declaration, &mut output);
            black_box(output)
        });
    });

    for count in [1, 4, 16] {
        let attributes = attribute_fixture(count);
        let document = attribute_document(&attributes);
        set_bytes_throughput(&mut group, &document);
        group.bench_with_input(
            BenchmarkId::new("attributes", count),
            &document,
            |b, doc| {
                b.iter(|| {
                    let mut output = String::new();
                    write_into_string(doc, &mut output);
                    black_box(output)
                });
            },
        );
    }

    for count in [1, 10, 100, 1000] {
        let children = children_fixture(count);
        let document = children_document(&children);
        group.throughput(Throughput::Elements(
            u64::try_from(count).expect("count fits in u64"),
        ));
        group.bench_with_input(BenchmarkId::new("children", count), &document, |b, doc| {
            b.iter(|| {
                let mut output = String::new();
                write_into_string(doc, &mut output);
                black_box(output)
            });
        });
    }

    group.finish();
}

fn comparison_document() -> impl Writable {
    Element {
        name: ElementName::unchecked("root"),
        attributes: [Attribute {
            name: AttributeName::unchecked("lang"),
            value: AttributeValue::unchecked("en"),
        }],
        content: ElementContent::<
            &'static str,
            [Element<&'static str, (), &'static str, ()>; 1],
        >::Elements([Element {
            name: ElementName::unchecked("child"),
            attributes: (),
            content: ElementContent::<&'static str, ()>::Text(TextContent::Unescaped("Hello world")),
        }]),
    }
}

fn write_manual(output: &mut String) -> fmt::Result {
    write!(output, "<root lang=\"en\">")?;
    write!(output, "<child>")?;
    write!(output, "Hello world")?;
    write!(output, "</child>")?;
    output.write_str("</root>")
}

fn write_quick_xml(buffer: &mut Vec<u8>) -> Result<(), quick_xml::Error> {
    use quick_xml::{
        events::{BytesStart, BytesText, Event},
        writer::Writer,
    };

    let mut writer = Writer::new(buffer);
    let mut root = BytesStart::new("root");
    root.push_attribute(("lang", "en"));
    writer.write_event(Event::Start(root.borrow()))?;

    let child = BytesStart::new("child");
    writer.write_event(Event::Start(child.borrow()))?;
    writer.write_event(Event::Text(BytesText::new("Hello world")))?;
    writer.write_event(Event::End(child.to_end()))?;
    writer.write_event(Event::End(root.to_end()))?;
    Ok(())
}

fn write_xml(buffer: &mut Vec<u8>) -> xml::writer::Result<()> {
    use xml::writer::{EmitterConfig, EventWriter, XmlEvent};

    let config = EmitterConfig::new()
        .write_document_declaration(false)
        .perform_indent(false);
    let mut writer = EventWriter::new_with_config(buffer, config);
    writer.write(XmlEvent::start_element("root").attr("lang", "en"))?;
    writer.write(XmlEvent::start_element("child"))?;
    writer.write(XmlEvent::characters("Hello world"))?;
    writer.write(XmlEvent::end_element())?;
    writer.write(XmlEvent::end_element())?;
    Ok(())
}

fn assert_comparison_parity() {
    let mut kus_xml_output = String::new();
    block_on(comparison_document().write(&mut kus_xml_output))
        .expect("comparison document is writable");
    assert_eq!(
        kus_xml_output, EXPECTED_COMPARISON_OUTPUT,
        "unexpected kus-xml output"
    );

    let mut manual_output = String::new();
    write_manual(&mut manual_output).expect("manual writer cannot fail");
    assert_eq!(
        manual_output, EXPECTED_COMPARISON_OUTPUT,
        "unexpected manual output"
    );

    let mut quick_xml_output = Vec::new();
    write_quick_xml(&mut quick_xml_output).expect("quick-xml writer cannot fail");
    assert_eq!(
        std::str::from_utf8(&quick_xml_output).expect("quick-xml emitted UTF-8"),
        EXPECTED_COMPARISON_OUTPUT,
        "unexpected quick-xml output"
    );

    let mut xml_output = Vec::new();
    write_xml(&mut xml_output).expect("xml writer cannot fail");
    assert_eq!(
        std::str::from_utf8(&xml_output).expect("xml emitted UTF-8"),
        EXPECTED_COMPARISON_OUTPUT,
        "unexpected xml output"
    );
}

fn bench_comparison(c: &mut Criterion) {
    assert_comparison_parity();

    let document = comparison_document();
    let mut group = c.benchmark_group("comparison");
    group.throughput(Throughput::Bytes(
        u64::try_from(EXPECTED_COMPARISON_OUTPUT.len()).expect("output length fits in u64"),
    ));

    group.bench_function("kus_xml", |b| {
        b.iter(|| {
            let mut output = String::with_capacity(EXPECTED_COMPARISON_OUTPUT.len());
            write_into_string(&document, &mut output);
            black_box(output)
        });
    });

    group.bench_function("manual_write", |b| {
        b.iter(|| {
            let mut output = String::with_capacity(EXPECTED_COMPARISON_OUTPUT.len());
            write_manual(&mut output).expect("manual writer cannot fail");
            black_box(output)
        });
    });

    group.bench_function("quick_xml", |b| {
        b.iter(|| {
            let mut output = Vec::with_capacity(EXPECTED_COMPARISON_OUTPUT.len());
            write_quick_xml(&mut output).expect("quick-xml writer cannot fail");
            black_box(output)
        });
    });

    group.bench_function("xml", |b| {
        b.iter(|| {
            let mut output = Vec::with_capacity(EXPECTED_COMPARISON_OUTPUT.len());
            write_xml(&mut output).expect("xml writer cannot fail");
            black_box(output)
        });
    });

    group.finish();
}

criterion_group! {
    name = benches;
    config = config();
    targets = bench_document, bench_comparison
}
criterion_main!(benches);
