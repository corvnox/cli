# corvnox-cli — index

English | [Español](../es/00-index.md) · [Docs root](../README.md)

## Purpose

`corvnox-cli` is the headless terminal tooling repository for Corvnox Terminal.
It provides the `corvnox` binary and callable library to feed untrusted bytes
into `corvnox-kernel`, inspect the resulting screen, and dump bounded
`corvnox-vt` parser callbacks. It is `#![forbid(unsafe_code)]` and uses only the
Rust standard library plus crates from `corvnox/kernel` and `corvnox/libs`.

Input is untrusted: no clipboard, link, notification, file, or media side
effects are executed, and output escapes control bytes before writing to stdout.

## Current milestone

First milestone, not the full architecture target.

- Single root package `corvnox-cli` (v0.1.0, edition 2024, MSRV Rust 1.100.0)
  with library target `corvnox_cli` and binary target `corvnox`.
- Dependencies resolve from git: `corvnox-kernel` (`corvnox/kernel`) and
  `corvnox-vt` (`corvnox/libs`), transitively using `corvnox-text` and `corvnox-types`.
- Implemented commands: `replay`, `snapshot`, `parse`, `version`, `help`
  (`-h`/`--help`, `-V`/`--version`).
- Integration tests cover arguments/help, replay/snapshot, events/replies,
  parser dump, chunked input, and safety limits.
- Not implemented: session/daemon IPC, screenshot, theme, plugin, doctor, bench,
  conformance, terminfo, config commands; no windowing or GPU.

## Command summary

| Command | Role |
|---|---|
| `replay [FILE\|-]` | Simulate input and print rows with optional cursor/events/replies |
| `snapshot [FILE\|-]` | Print the stable `corvnox-snapshot 1` screen format |
| `parse [FILE\|-]` | Dump parser callbacks with a `--max-events` bound |
| `version` | Print `corvnox 0.1.0` |
| `help` | Print general or per-command usage |

Input comes from `FILE`, or standard input when the operand is omitted or `-`.

## Documentation map

1. [Specification](01-specification.md) — RFMT layout, public API, commands,
   output formats, escaping, limits, error model.
2. [Build](02-build.md) — toolchain, dependency sources, commands, CI, tests.
3. [Usage](03-usage.md) — CLI examples, output samples, library API snippet.
4. [Requirements](04-requirements.md) — requirements, test map, current gaps.

## Dependencies and direction

| Crate | Source | Used for |
|---|---|---|
| `corvnox-kernel` | `corvnox/kernel` | `Terminal`, `TerminalConfig`, `CoreEvent` |
| `corvnox-vt` | `corvnox/libs` | `Parser`, `ParserLimits`, `Params`, `Perform` |

Direction: `corvnox-cli` -> `corvnox-kernel` -> `corvnox-vt` -> `corvnox-text`
-> `corvnox-types` (the CLI also uses `corvnox-vt` directly for `parse`).

## License

- Code: `GPL-3.0-or-later` ([LICENSE](../../LICENSE), [NOTICE](../../NOTICE)).
- Documentation: `CC-BY-SA-4.0` unless stated otherwise; code snippets inherit
  `GPL-3.0-or-later`.
