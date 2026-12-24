# corvnox-cli — usage

English | [Español](../es/03-usage.md)

Build with `cargo build` (see [Build](02-build.md)) or use `cargo run -q --`; the
installed binary is `corvnox`.

## replay

Input comes from `FILE`; omitting it or passing `-` reads standard input. Rows
trim trailing spaces unless `--raw-rows` is used. `--json` prints one JSON object
instead of rows and metadata.

```sh
printf 'hi\x1b[31mred\x1b[0m\r\n' | corvnox replay --cols 10 --rows 3 --cursor
```

```text
hired


cursor=1,0
```

Events and replies (kernel queues drain at most 256 events and 32 replies):

```sh
printf '\x1b]2;build\x07\x1b[?7$p\x1b[6n' | \
  corvnox replay --cols 10 --rows 2 --events --replies
```

```text
events=1
event 0 title "build"
replies=2
reply 0 text="\x1b[?7;1$y" hex=1b5b3f373b312479
reply 1 text="\x1b[1;1R" hex=1b5b313b3152
```

## snapshot

```sh
printf 'r0\r\nr1\r\nr2' | corvnox snapshot --cols 4 --rows 2 --scrollback 5
```

```text
corvnox-snapshot 1
cols=4 rows=2 cursor=1,2 alt=false scrollback=1
r1
r2
```

## parse

```sh
printf 'a\x07\x1b[31m\x1b]2;title\x07' | corvnox parse --max-events 10
```

```text
print "a"
execute 0x07
csi params="31" intermediates="" private=none final="m"
osc number=2 payload="title" truncated=false
events total=4 shown=4 truncated=false
```

`--max-events 0` prints only the summary; payload fields cap at 1024 raw bytes
with `truncated=true`.

## Version, help and exit codes

`corvnox version` prints `corvnox 0.1.0`; `--help`/`-h` prints general usage and
`corvnox <command> --help` prints command usage. Exit codes: `0` success, `1` I/O
or input-limit error, `2` usage error with a `Usage:` block on stderr.

## Library API

```rust
use corvnox_cli::execute;

fn main() -> Result<(), corvnox_cli::CliError> {
    let args: Vec<String> = ["replay", "--cols", "5", "--rows", "1"].map(String::from).to_vec();
    let output = execute(&args, b"hi\x1b[31m!\x1b[0m")?;
    print!("{}", output.stdout);
    Ok(())
}
```

`run(&args, &mut reader)` is the streaming form; it reads stdin lazily in
8192-byte chunks with the same 16 MiB cap. `CliError::exit_code()` maps errors.

## Safety notes

Treat all replay/parse input as untrusted. Output escapes control bytes, JSON
uses JSON escaping, and errors escape untrusted arguments and paths. Inputs over
16 MiB are rejected before simulation. No command writes files, opens links,
touches the clipboard, or executes input.
