# corvnox-cli — especificación

[English](../en/01-specification.md) | Español

## Arquitectura (RFMT)

```text
src/
├── lib.rs            # solo cableado de módulos y reexportaciones públicas
├── main.rs           # argv/stdin/stdout, mapeo de códigos de salida
├── cli/              # args, despacho, error/códigos, entrada acotada, uso
├── commands/         # lógica de replay, snapshot, parse y args de rejilla
├── replay/           # opciones de terminal y simulación del kernel (sin formato)
├── parse/            # sink Perform, captura de payload y formato de campos
└── output/           # escape, filas, eventos, respuestas, JSON y snapshot
```

Las dependencias van en un sentido: `commands` -> `cli`/`replay`/`parse`/`output`; `output` -> `replay`; `cli` -> `commands`. Sin módulos `utils`/`helpers` y sin `unsafe`.

## API pública de la librería

- `corvnox_cli::execute(args: &[String], stdin: &[u8]) -> Result<Output, CliError>` ejecuta un comando con stdin en memoria.
- `corvnox_cli::run<R: Read + ?Sized>(args: &[String], stdin: &mut R) -> Result<Output, CliError>` lee stdin de forma perezosa y por trozos acotados solo si el comando lo necesita.
- `Output { stdout: String, stderr: String }` contiene la salida renderizada.
- `CliError` tiene `Usage` (salida 2), `Io` (salida 1) e `InputTooLarge` (salida 1); `exit_code()` devuelve el código y `Display` el texto de uso.
- Los comandos validan argumentos antes de leer la entrada; `help`/`--help`/`-h`, `version`/`--version`/`-V` y `replay --help` escriben a stdout y salen con 0.

## Superficie de comandos

`replay [FILE|-]`

- `--cols N` 1..=4096 (80), `--rows N` 1..=2048 (24), `--scrollback N` 0..=100000 (10000).
- `--json`, `--events`, `--replies`, `--cursor`, `--trim` (por defecto), `--raw-rows`; `--trim` con `--raw-rows` es error de uso.
- `--json` imprime un objeto JSON; `--cursor` solo afecta al plano (JSON siempre incluye cursor).

`snapshot [FILE|-]`

- Mismos flags de rejilla/scrollback/filas que `replay`; sin JSON, eventos, respuestas ni cursor; salida con el formato estable de abajo.

`parse [FILE|-]`

- `--max-events N` 0..=1000000 (1000) limita las líneas de eventos impresas.
- Usa `corvnox-vt::Parser` con `ParserLimits` por defecto, alimenta la entrada una vez y termina con `events total=N shown=M truncated=BOOL`.

Comandos/opciones desconocidos, valores inválidos, faltantes y operandos extra devuelven salida 2 con un bloque `Usage:` en stderr. Fallos de E/S o de tamaño de entrada devuelven salida 1. `--` termina las opciones; `-` siempre es stdin.

## Formatos de salida

`replay` plano: una línea por fila (sin espacios finales salvo `--raw-rows`), luego `cursor=ROW,COL` opcional (base cero), `events=N` con líneas `event I ...` y `replies=N` con `reply I text="..." hex=...`.

Eventos: `bell`, `title "..."`, `cwd "..."`, `clipboard_read selection="..."`, `clipboard_write selection="..." payload="..."`, `notification "..."`, `progress state=N percent=N|none`, `shell_mark kind=K exit_code=N|none` (tipos `prompt_start`, `prompt_end`, `command_start`, `command_end`), `hyperlink "..."`.

Respuestas: `text` es la vista entrecomillada con controles escapados; `hex` es el hexadecimal en minúsculas de los bytes crudos.

JSON de `replay`: `{"cols":N,"rows":N,"cursor":{"row":R,"col":C},"alt":BOOL,"scrollback":N,"screen":[...]}` más `"events":[...]` y/o `"replies":[...]` solo si se piden; eventos con `"type"` y respuestas con `"text"`/`"hex"`.

Snapshot: primera línea `corvnox-snapshot 1`, segunda `cols=... rows=... cursor=ROW,COL alt=BOOL scrollback=N`, luego una línea por fila.

Líneas de `parse`: tipos `print`, `execute`, `csi`, `esc`, `osc`, `dcs_hook`, `dcs_unhook`, `dcs_abort`, `apc_start`, `apc_end`, `apc_abort` con campos entrecomillados `params="1;2:3"`, `final="m"`, `private="?"|none`, `payload="..."`, `bytes=N`, `truncated=BOOL`.

## Escape, límites y seguridad

- Filas y cadenas entrecomilladas escapan C0/DEL como `\xNN`, otros controles Unicode como `\u{...}`; se preserva UTF-8 imprimible. Los bytes inválidos en payloads pasan a `\xNN`. Las cadenas JSON usan escape JSON estándar.
- La entrada está limitada a 16 MiB (16777216 bytes) para archivos y stdin.
- Los campos de payload de `parse` muestran como máximo 1024 bytes crudos y marcan `truncated=true`.
- Las colas del kernel están acotadas: un `feed` drena como máximo 256 eventos y acepta como máximo 32 respuestas por feed (capacidad de cola 64).
- Ningún byte provoca portapapeles, apertura de enlaces, notificaciones, escrituras de archivos ni ejecución; la salida va solo a stdout/stderr.

## No objetivos de este hito

Sin sesión/IPC, temas/plugins/doctor/bench/conformance/captura/terminfo/config, ventanas, GPU, capturas ni preguntas interactivas.
