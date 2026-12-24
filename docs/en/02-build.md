# corvnox-cli — build

English | [Español](../es/02-build.md)

## Toolchain and manifest

- Rust `1.100.0` pinned by `rust-toolchain.toml` (`rustfmt`, `clippy`, minimal).
- Edition 2024, MSRV `rust-version = "1.100"`, version `0.1.0`, license
  `GPL-3.0-or-later`, repository `https://github.com/corvnox/cli`.
- Single root package `corvnox-cli` with library `corvnox_cli` (`src/lib.rs`) and
  binary `corvnox` (`src/main.rs`).
- Lints: `unsafe_code = "forbid"`, clippy `all` at warn; CI denies warnings with
  `-D warnings`.

## Dependencies

Git dependencies only:

```toml
[dependencies]
corvnox-kernel = { git = "https://github.com/corvnox/kernel", package = "corvnox-kernel" }
corvnox-vt = { git = "https://github.com/corvnox/libs", package = "corvnox-vt" }
```

`Cargo.lock` pins the git revisions. `corvnox-kernel` and `corvnox-vt` bring
`corvnox-text` and `corvnox-types` transitively; no sibling checkouts are required.

## Commands

```sh
cargo build
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test
```

The fmt/clippy/test commands run in `.github/workflows/ci.yml` on `ubuntu-latest`
with `permissions: contents: read`, pinned checkout and Rust toolchain actions by
SHA, and toolchain `1.100.0`.

## Source layout (RFMT)

- `src/lib.rs` — module wiring and re-exports (`execute`, `run`, `Output`,
  `CliError`).
- `src/main.rs` — UTF-8 argv check, stdin/stdout/stderr wiring, single
  `std::process::exit` site.
- `src/cli/` — tokenizer/option helpers, dispatch, error/exit codes, bounded
  input reader, usage texts, `Output`.
- `src/commands/` — one file per command and shared terminal-grid args.
- `src/replay/` — validated options, limits, kernel simulation.
- `src/parse/` — `Perform` sink, bounded payload capture, field formatting.
- `src/output/` — escaping, row rendering, event/reply formatting, JSON,
  snapshot rendering.

Rules: `mod.rs` files wire modules and re-export only; no catch-all modules;
source files under 200 lines; every `.rs` file carries
`// SPDX-License-Identifier: GPL-3.0-or-later`; library paths avoid
`unwrap`/`expect`/`panic` and use checked or bounded operations.

## Tests

Integration tests live in `tests/` and call `execute`/`run` directly:

| File | Coverage |
|---|---|
| `args_help.rs` | help/version, unknown commands/options, value bounds, conflicts |
| `replay_snapshot.rs` | row trimming, raw rows, cursor, alt/scrollback, JSON, files |
| `events_replies.rs` | event/reply formatting, escaping, JSON, kernel caps |
| `parse.rs` | callback kinds, `--max-events`, payload truncation, malformed bytes |
| `safety_limits.rs` | 16 MiB stdin/file caps, I/O errors, control-char escaping |
| `input_chunks.rs` | chunked reader, `-`/omitted stdin, file/stdin parity |

## Adding code

Place behavior in the matching responsibility file; split into a folder near 200
lines or on a second concern. Add tests under the matching `tests/` file or a new
descriptive file. Keep new options bounded and documented in both languages. Do
not add third-party dependencies without an architecture decision.

## License

Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0.
