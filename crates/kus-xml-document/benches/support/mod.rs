//! Shared fixtures and helpers for the benchmark targets.
//!
//! Each bench target uses a different subset of the fixtures.
#![expect(
    dead_code,
    reason = "each bench target uses a different subset of the shared fixtures"
)]

use std::{
    fmt,
    future::Future,
    task::{Context, Poll, Waker},
};

/// Inputs reused by the validation and escaping benchmarks.
#[derive(Debug)]
pub(crate) struct Fixture {
    /// A short, valid XML string.
    pub(crate) short_ascii: String,
    /// A long, valid ASCII string.
    pub(crate) long_ascii: String,
    /// A valid string with two-, three- and four-byte UTF-8 sequences.
    pub(crate) unicode: String,
    /// A string with a forbidden control character at the start.
    pub(crate) invalid_first: String,
    /// A string with a forbidden noncharacter at the end.
    pub(crate) invalid_last: String,
    /// Text without characters that need escaping.
    pub(crate) clean_text: String,
    /// Text where almost every character needs escaping.
    pub(crate) dense_text: String,
    /// Text with tab, line feed and carriage return separators.
    pub(crate) whitespace_text: String,
}

impl Fixture {
    /// Builds the shared inputs once, outside the measured sections.
    pub(crate) fn new() -> Self {
        Self {
            short_ascii: "greeting".to_owned(),
            long_ascii: "abcdefghij".repeat(128),
            unicode: "ÄÖÜПривет😀".repeat(16),
            invalid_first: format!("\u{0001}{}", "a".repeat(128)),
            invalid_last: format!("{}\u{FFFF}", "a".repeat(128)),
            clean_text: "Hello world ".repeat(8),
            dense_text: "&<>\"'".repeat(32),
            whitespace_text: "a\tb\nc\rd".repeat(32),
        }
    }
}

/// A `fmt::Write` sink that keeps writes observable without allocating.
#[derive(Debug, Default)]
pub(crate) struct Sink {
    /// Number of bytes passed to `write_str`.
    pub(crate) bytes: usize,
    /// Number of `write_str` calls.
    pub(crate) writes: usize,
}

impl fmt::Write for Sink {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        self.bytes = self.bytes.saturating_add(value.len());
        self.writes = self.writes.saturating_add(1);
        let _ = std::hint::black_box(value);
        Ok(())
    }
}

/// Polls a future to completion without depending on an async runtime.
pub(crate) fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = core::pin::pin!(future);
    let waker = Waker::noop();
    let mut context = Context::from_waker(waker);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}
