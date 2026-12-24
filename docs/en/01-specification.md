# corvnox-cli — specification

English | [Español](../es/01-specification.md)

## Architecture (RFMT)

```text
src/
├── lib.rs            # module wiring and public re-exports only
├── main.rs           # argv/stdin/stdout wiring, exit code mapping
├── cli/              # args, dispatch, error/exit codes, bounded input, usage
├── commands/         # replay, snapshot, parse command logic and shared grid args
├── replay/           # terminal options and kernel simulation (no formatting)
├── parse/            # Perform sink, payload capture and field formatting
└── output/           # escaping, rows, events, replies, JSON, snapshot rendering
```

Dependencies flow one way: `commands` -> `cli`/`replay`/`parse`/`output`; `output` -> `replay`; `cli` -> `commands`. No `utils`/`helpers` modules and no `unsafe`.

## Public library API

- `corvnox_cli::execute(args: &[String], stdin: &[u8]) -> Result<Output, CliError>` runs a command with in-memory standard input.
- `corvnox_cli::run<R: Read + ?Sized>(args: &[String], stdin: &mut R) -> Result<Output, CliError>` reads standard input lazily and in bounded chunks only if the command needs it.
- `Output { stdout: String, stderr: String }` holds rendered output.
- `CliError` has `Usage` (exit 2), `Io` (exit 1), and `InputTooLarge` (exit 1); `exit_code()` returns the process code and `Display` renders usage text.
- Commands validate arguments before reading input. `help`/`--help`/`-h`, `version`/`--version`/`-V`, and `replay --help` print to stdout and exit 0.

## Command surface

`replay [FILE|-]`

- `--cols N` 1..=4096 (default 80), `--rows N` 1..=2048 (default 24), `--scrollback N` 0..=100000 (default 10000).
- `--json`, `--events`, `--replies`, `--cursor`, `--trim` (default), `--raw-rows`; `--trim` with `--raw-rows` is a usage error.
- `--json` prints one JSON object; `--cursor` only affects plain output because JSON always includes the cursor object.

`snapshot [FILE|-]`

- Same grid/scrollback/row flags as `replay`; no JSON, events, replies, or cursor flags. Output is the stable snapshot format below.

`parse [FILE|-]`

- `--max-events N` 0..=1000000 (default 1000) limits printed event lines.
- Uses `corvnox-vt::Parser` with default `ParserLimits`, feeds input once, and ends with `events total=N shown=M truncated=BOOL`.

Unknown commands/options, bad values, missing values, and extra operands return exit 2 with a `Usage:` block on stderr. I/O and input-size failures return exit 1. `--` ends option parsing; `-` always denotes standard input.

## Output formats

Plain `replay`: one line per row (trailing spaces trimmed unless `--raw-rows`), then optional `cursor=ROW,COL` (zero-based), `events=N` plus `event I ...` lines, and `replies=N` plus `reply I text="..." hex=...` lines.

Event lines: `bell`, `title "..."`, `cwd "..."`, `clipboard_read selection="..."`, `clipboard_write selection="..." payload="..."`, `notification "..."`, `progress state=N percent=N|none`, `shell_mark kind=K exit_code=N|none` (kinds `prompt_start`, `prompt_end`, `command_start`, `command_end`), `hyperlink "..."`.

Reply lines: `text` is the quoted control-escaped display; `hex` is lowercase hex of raw reply bytes.

JSON `replay`: `{"cols":N,"rows":N,"cursor":{"row":R,"col":C},"alt":BOOL,"scrollback":N,"screen":[...]}` plus `"events":[...]` and/or `"replies":[...]` only when requested. Event objects have `"type"` plus kind fields; replies have `"text"` (escaped display) and `"hex"`.

Snapshot: first line `corvnox-snapshot 1`, second line `cols=... rows=... cursor=ROW,COL alt=BOOL scrollback=N`, then one line per row.

Parse lines use kinds `print`, `execute`, `csi`, `esc`, `osc`, `dcs_hook`, `dcs_unhook`, `dcs_abort`, `apc_start`, `apc_end`, `apc_abort` with quoted fields such as `params="1;2:3"`, `final="m"`, `private="?"|none`, `payload="..."`, `bytes=N`, `truncated=BOOL`.

## Escaping, limits and safety

- Rows and quoted strings escape C0/DEL as `\xNN`, other Unicode controls as `\u{...}`; printable UTF-8 is preserved. Invalid bytes in payloads become `\xNN`. JSON strings use standard JSON escaping.
- Input is capped at 16 MiB (16777216 bytes) for files and standard input.
- Parse payload fields show at most 1024 raw bytes and set `truncated=true`.
- Kernel queues are bounded: one `feed` drains at most 256 events and accepts at most 32 replies per feed (reply queue capacity 64).
- No input byte causes clipboard writes, link opening, notifications, file writes, or command execution; output goes only to stdout/stderr.

## Non-goals in this milestone

No session/IPC, theme/plugin/doctor/bench/conformance/screenshot/terminfo/config commands, no windowing, GPU, screenshots, or interactive prompts.
