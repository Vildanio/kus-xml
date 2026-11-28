[windows]
set shell := ["pwsh.exe", "-NoLogo", "-Command"]

check:
    cargo clippy --all-targets --all-features -- -D warnings
    cargo test
    cargo doc --no-deps
    cargo bench --no-run

fmt:
    cargo fmt

test:
    cargo test --workspace --all-targets --all-features

bench:
    cargo bench

bench-quick:
    cargo bench -- --quick --test

bench-save:
    cargo bench -- --save-baseline before

bench-compare:
    cargo bench -- --baseline before
