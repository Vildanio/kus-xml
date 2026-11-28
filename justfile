[windows]
set shell := ["pwsh.exe", "-NoLogo", "-Command"]

check:
    cargo clippy --all-targets --all-features -- -D warnings
    cargo test
    cargo doc --no-deps

fmt:
    cargo fmt

test:
    cargo test --workspace --all-targets --all-features
