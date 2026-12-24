# corvnox-cli — uso

[English](../en/03-usage.md) | Español

Compila con `cargo build` (ver [Compilación](02-build.md)) o usa
`cargo run -q --`; el binario instalado es `corvnox`.

## replay

La entrada se lee de `FILE`; omitirlo o pasar `-` lee stdin. Las filas recortan
espacios finales salvo `--raw-rows`. `--json` imprime un objeto JSON en lugar de
filas y metadatos.

```sh
printf 'hi\x1b[31mred\x1b[0m\r\n' | corvnox replay --cols 10 --rows 3 --cursor
```

```text
hired


cursor=1,0
```

Eventos y respuestas (las colas del kernel drenan como máximo 256 eventos y 32
respuestas):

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

`--max-events 0` imprime solo el resumen; los payloads se limitan a 1024 bytes
crudos con `truncated=true`.

## Versión, ayuda y códigos de salida

`corvnox version` imprime `corvnox 0.1.0`; `--help`/`-h` imprime el uso general y
`corvnox <command> --help` el uso del comando. Códigos: `0` éxito, `1` error de
E/S o límite de entrada, `2` error de uso con bloque `Usage:` en stderr.

## API de librería

```rust
use corvnox_cli::execute;

fn main() -> Result<(), corvnox_cli::CliError> {
    let args: Vec<String> = ["replay", "--cols", "5", "--rows", "1"].map(String::from).to_vec();
    let output = execute(&args, b"hi\x1b[31m!\x1b[0m")?;
    print!("{}", output.stdout);
    Ok(())
}
```

`run(&args, &mut reader)` es la forma en streaming; lee stdin por trozos de 8192
bytes con el mismo límite de 16 MiB. `CliError::exit_code()` mapea errores.

## Notas de seguridad

Trata toda entrada de replay/parse como no confiable. La salida escapa bytes de
control, JSON usa escape JSON y los errores escapan argumentos y rutas no
confiables. Las entradas mayores de 16 MiB se rechazan antes de simular. Ningún
comando escribe archivos, abre enlaces, toca el portapapeles ni ejecuta entrada.
