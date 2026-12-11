[windows]
set shell := ["pwsh.exe", "-NoLogo", "-Command"]

check:
    cargo clippy --workspace --all-targets --all-features -- -D warnings
    cargo test --workspace --all-targets --all-features
    cargo test --workspace --doc --all-features
    cargo doc --no-deps
    cargo bench --no-run

fmt:
    cargo fmt

bench:
    cargo bench
