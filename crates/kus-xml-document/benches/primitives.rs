//! Micro-benchmarks for validation and escaping.

mod support;

use std::{fmt::Write, hint::black_box, time::Duration};

use criterion::{BenchmarkId, Criterion, Throughput, criterion_group, criterion_main};
use kus_xml_document::{AttributeName, AttributeValue, ElementName, TextContent, Writable};
use kus_xml_str::XmlStr;

use support::{Fixture, Sink};

fn config() -> Criterion {
    Criterion::default()
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(3))
        .sample_size(60)
        .without_plots()
}

fn bench_validation(c: &mut Criterion) {
    let fixture = Fixture::new();
    let mut group = c.benchmark_group("validation");

    let inputs = [
        ("short", fixture.short_ascii.as_str()),
        ("long", fixture.long_ascii.as_str()),
        ("unicode", fixture.unicode.as_str()),
        ("invalid-first", fixture.invalid_first.as_str()),
        ("invalid-last", fixture.invalid_last.as_str()),
    ];

    for (label, input) in inputs {
        group.throughput(Throughput::Bytes(
            u64::try_from(input.len()).expect("input length fits in u64"),
        ));

        group.bench_with_input(
            BenchmarkId::new("XmlStr::try_from", label),
            &input,
            |b, input| {
                b.iter(|| black_box(XmlStr::try_from(black_box(*input))));
            },
        );
        group.bench_with_input(
            BenchmarkId::new("XmlStr::unchecked", label),
            &input,
            |b, input| {
                b.iter(|| black_box(XmlStr::unchecked(black_box(*input))));
            },
        );

        group.bench_with_input(
            BenchmarkId::new("ElementName::try_from", label),
            &input,
            |b, input| {
                b.iter(|| black_box(ElementName::try_from(black_box(*input))));
            },
        );
        group.bench_with_input(
            BenchmarkId::new("AttributeName::try_from", label),
            &input,
            |b, input| {
                b.iter(|| black_box(AttributeName::try_from(black_box(*input))));
            },
        );
        group.bench_with_input(
            BenchmarkId::new("AttributeValue::try_from", label),
            &input,
            |b, input| {
                b.iter(|| black_box(AttributeValue::try_from(black_box(*input))));
            },
        );
    }

    group.finish();
}

fn bench_escaping(c: &mut Criterion) {
    let fixture = Fixture::new();
    let mut group = c.benchmark_group("escaping");

    let inputs = [
        ("clean", fixture.clean_text.as_str()),
        ("dense", fixture.dense_text.as_str()),
        ("whitespace", fixture.whitespace_text.as_str()),
        ("unicode", fixture.unicode.as_str()),
    ];

    for (label, text) in inputs {
        group.throughput(Throughput::Bytes(
            u64::try_from(text.len()).expect("input length fits in u64"),
        ));

        group.bench_with_input(
            BenchmarkId::new("text/unescaped/String", label),
            &text,
            |b, text| {
                b.iter(|| {
                    let mut output = String::with_capacity(text.len().saturating_mul(2));
                    TextContent::Unescaped(black_box(*text))
                        .write(&mut output)
                        .expect("writing into a String cannot fail");
                    black_box(output)
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("text/unescaped/Sink", label),
            &text,
            |b, text| {
                b.iter(|| {
                    let mut sink = Sink::default();
                    TextContent::Unescaped(black_box(*text))
                        .write(&mut sink)
                        .expect("writing into Sink cannot fail");
                    black_box(sink)
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("text/escaped/String", label),
            &text,
            |b, text| {
                b.iter(|| {
                    let mut output = String::with_capacity(text.len().saturating_mul(2));
                    TextContent::Escaped(black_box(*text))
                        .write(&mut output)
                        .expect("writing into a String cannot fail");
                    black_box(output)
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("attribute/String", label),
            &text,
            |b, text| {
                b.iter(|| {
                    let mut output = String::with_capacity(text.len().saturating_mul(2));
                    AttributeValue::unchecked(black_box(*text))
                        .write(&mut output)
                        .expect("writing into a String cannot fail");
                    black_box(output)
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("attribute/Sink", label),
            &text,
            |b, text| {
                b.iter(|| {
                    let mut sink = Sink::default();
                    AttributeValue::unchecked(black_box(*text))
                        .write(&mut sink)
                        .expect("writing into Sink cannot fail");
                    black_box(sink)
                });
            },
        );

        group.bench_with_input(
            BenchmarkId::new("raw_write_str", label),
            &text,
            |b, text| {
                b.iter(|| {
                    let mut output = String::with_capacity(text.len().saturating_mul(2));
                    output
                        .write_str(black_box(*text))
                        .expect("writing into a String cannot fail");
                    black_box(output)
                });
            },
        );
    }

    group.finish();
}

criterion_group! {
    name = benches;
    config = config();
    targets = bench_validation, bench_escaping
}
criterion_main!(benches);
