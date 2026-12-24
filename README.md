# corvnox-cli

Headless terminal tooling for Corvnox Terminal: the `corvnox` binary and
`corvnox-cli` library feed untrusted bytes into `corvnox-kernel`, dump bounded
`corvnox-vt` parser callbacks, and render plain, JSON, or snapshot output. No
windowing, GPU, live session IPC, clipboard access, or link opening.

Single root package `corvnox-cli` (0.1.0, edition 2024, Rust 1.100.0), binary
`corvnox`. Dependencies resolve from `corvnox/kernel` (`corvnox-kernel`) and
`corvnox/libs` (`corvnox-vt`) and are pinned in `Cargo.lock`; `#![forbid(unsafe_code)]`
applies to both targets.

## Build and test

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test
```

## Documentation

[`docs/README.md`](docs/README.md):
[English](docs/en/00-index.md) · [Español](docs/es/00-index.md). Commands and
output formats: [`docs/en/01-specification.md`](docs/en/01-specification.md),
[`docs/en/03-usage.md`](docs/en/03-usage.md).

## License

Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Documentation: CC-BY-SA-4.0
unless a file states otherwise; code snippets inherit GPL-3.0-or-later.
