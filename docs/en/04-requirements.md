# corvnox-cli — requirements

English | [Español](../es/04-requirements.md)

## Functional requirements (implemented)

- FR1: `replay` reads arbitrary bytes from `FILE` or stdin (`-`/omitted), feeds
  them once into `corvnox_kernel::Terminal`, and prints final rows.
- FR2: `replay` supports `--cols`, `--rows`, `--scrollback`, `--json`, `--events`,
  `--replies`, `--cursor`, `--trim`, and `--raw-rows`; rows trim trailing spaces
  by default.
- FR3: `snapshot` shares the replay core and prints `corvnox-snapshot 1`, the meta
  line `cols=... rows=... cursor=... alt=... scrollback=...`, and rows.
- FR4: `parse` feeds `corvnox_vt::Parser` with default limits and prints bounded
  callback lines for print, execute, CSI, ESC, OSC, DCS, and APC events, with
  `--max-events`.
- FR5: `version`/`--version`/`-V` prints `corvnox 0.1.0`; `help`/`--help`/`-h`
  and per-command `--help` print usage to stdout.
- FR6: The library exposes `execute(args, stdin)`, `run(args, reader)`, `Output`,
  and `CliError` so tests call commands without spawning a process.
- FR7: Input files and stdin may contain invalid UTF-8; the kernel replaces
  invalid sequences and the CLI never panics on malformed bytes.

## Non-functional requirements

- NFR1: Rust 1.100.0, edition 2024, GPL-3.0-or-later, single root package
  `corvnox-cli`, binary `corvnox`.
- NFR2: No third-party dependencies; `std` only, plus git crates `corvnox-kernel`
  (from `corvnox/kernel`) and `corvnox-vt` (from `corvnox/libs`).
- NFR3: `#![forbid(unsafe_code)]` in library and binary; no `unwrap`, `expect`, or
  `panic` in library paths; only `main` calls `std::process::exit`.
- NFR4: Deterministic output with no clock, randomness, environment access,
  network, windowing, or GPU use.
- NFR5: RFMT source layout: responsibility folders, wiring-only `mod.rs`, files
  <= 200 lines, SPDX headers in every `.rs` file.
- NFR6: Bilingual docs <= 100 lines per file with EN/ES parity and valid links.

## Security requirements

- SR1: Input is capped at 16 MiB for files and stdin; oversized input returns
  exit 1 with a message naming the source and limit.
- SR2: All output text escapes C0/DEL and other Unicode controls; events, replies,
  parse payloads, JSON strings, rows, error messages, and paths never emit raw ESC
  or BEL bytes from untrusted data.
- SR3: Parse payload display is capped at 1024 raw bytes per field; event lines
  are capped by `--max-events` (maximum 1000000) with totals still reported.
- SR4: Memory and work stay bounded by CLI caps (grid 4096x2048, scrollback
  100000, input 16 MiB) and kernel queue caps (256 events, 32 replies/feed).
- SR5: No command writes files, opens links, accesses the clipboard, shows
  notifications, executes input, or prompts interactively.
- SR6: Arguments and file paths containing control characters are escaped in
  usage and I/O error messages.

## Exit codes and output contract

- `0`: success (including help, version, and per-command help).
- `1`: I/O failure (open/read error) or input larger than 16 MiB.
- `2`: usage error (missing/unknown command, unknown option, missing/invalid
  option value, conflicting `--trim`/`--raw-rows`, unexpected operand).

Usage errors render `corvnox: error: <message>` followed by the relevant `Usage:`
block. Success writes command output to stdout and leaves stderr empty.

## Verification map

| Requirement | Tests |
|---|---|
| FR1-FR3, FR7 | `tests/replay_snapshot.rs`, `tests/input_chunks.rs` |
| FR2 event/reply rendering | `tests/events_replies.rs` |
| FR4 parser dump | `tests/parse.rs`, `tests/safety_limits.rs` |
| FR5-FR6 args/API | `tests/args_help.rs` |
| SR1, SR5, SR6 | `tests/safety_limits.rs` |
| SR2, SR4 caps | `tests/events_replies.rs`, `tests/safety_limits.rs`, `tests/parse.rs` |

## Known gaps and next steps

- No session/daemon IPC client, `screenshot`, `theme`, `plugin`, `doctor`, `bench`,
  `conformance`, `terminfo`, or `config` commands yet.
- `parse` has no JSON mode; `snapshot` has no events/replies flags.
- No software renderer, screenshot output, completions, or man pages.
- Future work must keep headless behavior, bounded inputs, and EN/ES docs parity.

## License

Code: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0.
