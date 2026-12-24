# corvnox-cli — compilación

[English](../en/02-build.md) | Español

## Toolchain y manifiesto

- Rust `1.100.0` fijado por `rust-toolchain.toml` (`rustfmt`, `clippy`, minimal).
- Edición 2024, MSRV `rust-version = "1.100"`, versión `0.1.0`, licencia
  `GPL-3.0-or-later`, repositorio `https://github.com/corvnox/cli`.
- Un único paquete raíz `corvnox-cli` con librería `corvnox_cli` (`src/lib.rs`) y
  binario `corvnox` (`src/main.rs`).
- Lints: `unsafe_code = "forbid"`, clippy `all` en warn; CI niega warnings con
  `-D warnings`.

## Dependencias

Solo dependencias git:

```toml
[dependencies]
corvnox-kernel = { git = "https://github.com/corvnox/kernel", package = "corvnox-kernel" }
corvnox-vt = { git = "https://github.com/corvnox/libs", package = "corvnox-vt" }
```

`Cargo.lock` fija las revisiones git. `corvnox-kernel` y `corvnox-vt` aportan
`corvnox-text` y `corvnox-types` de forma transitiva; no hacen falta checkouts hermanos.

## Comandos

```sh
cargo build
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test
```

Los comandos fmt/clippy/test se ejecutan en `.github/workflows/ci.yml` sobre
`ubuntu-latest` con `permissions: contents: read`, acciones de checkout y
toolchain Rust fijadas por SHA, y toolchain `1.100.0`.

## Estructura del código (RFMT)

- `src/lib.rs` — cableado de módulos y reexportaciones (`execute`, `run`,
  `Output`, `CliError`).
- `src/main.rs` — comprobación UTF-8 de argv, stdin/stdout/stderr y único punto
  con `std::process::exit`.
- `src/cli/` — tokenizador/opciones, despacho, error/códigos, lector de entrada
  acotado, textos de uso y `Output`.
- `src/commands/` — un archivo por comando y args de rejilla compartidos.
- `src/replay/` — opciones validadas, límites, simulación del kernel.
- `src/parse/` — sink `Perform`, captura acotada de payload, formato de campos.
- `src/output/` — escape, filas, eventos/respuestas, JSON, snapshot.

Reglas: los `mod.rs` solo cablean y reexportan; sin módulos comodín; archivos
fuente por debajo de 200 líneas; cada `.rs` lleva
`// SPDX-License-Identifier: GPL-3.0-or-later`; las rutas de librería evitan
`unwrap`/`expect`/`panic` y usan operaciones comprobadas o acotadas.

## Pruebas

Las pruebas de integración viven en `tests/` y llaman a `execute`/`run` sin
lanzar el binario:

| Archivo | Cobertura |
|---|---|
| `args_help.rs` | ayuda/versión, comandos/opciones desconocidos, rangos, conflictos |
| `replay_snapshot.rs` | recorte de filas, filas crudas, cursor, alt/scrollback, JSON, archivos |
| `events_replies.rs` | formato de eventos/respuestas, escape, JSON, topes del kernel |
| `parse.rs` | tipos de callback, `--max-events`, truncado de payload, bytes inválidos |
| `safety_limits.rs` | topes de 16 MiB en stdin/archivo, errores de E/S, escape de controles |
| `input_chunks.rs` | lector por trozos, stdin con `-`/omitido, paridad archivo/stdin |

## Agregar código

Coloca el comportamiento en el archivo de su responsabilidad; divide en carpeta
cerca de 200 líneas o ante una segunda preocupación. Añade pruebas en el archivo
correspondiente de `tests/` o en uno nuevo descriptivo. Mantén las opciones nuevas
acotadas y documentadas en ambos idiomas. No añadas dependencias de terceros sin
decisión de arquitectura.

## Licencia

Código: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0.
