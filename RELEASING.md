# Releasing

The crates are published in dependency order. Each step must finish and appear
in the crates.io index before the next one can be verified.

## Preconditions

- The working tree is clean and CI is green on `main`.
- `just check` passes locally.
- `cargo package --list -p <crate>` contains the expected files.
- The version in `[workspace.package]` is the intended release version.
- `cargo login` has been run, or `CARGO_REGISTRY_TOKEN` is set for CI.

## Steps

```sh
git tag v0.1.0
git push origin v0.1.0

cargo publish -p kus-xml-str
cargo publish -p kus-xml-document
cargo publish -p kus-xml-builder
```

`kus-xml-document` depends on the published `kus-xml-str` version, and
`kus-xml-builder` depends on both. A dry run for a dependent crate fails until
its dependencies are available on crates.io, so verify those crates with
`cargo package --list` and the local test suite before publishing the first
crate.

## After publishing

- Confirm that docs.rs builds every crate.
- Add each crate to a clean temporary project with `cargo add` and build it.
- If a release is broken, yank it with `cargo yank --version <version> -p <crate>`
  and publish a fixed patch version.
