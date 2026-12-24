# corvnox-cli — índice

[English](../en/00-index.md) | Español · [Raíz de docs](../README.md)

## Propósito

`corvnox-cli` es el repositorio de herramientas headless de terminal para Corvnox
Terminal. Proporciona el binario `corvnox` y una librería invocable para alimentar
bytes de terminal no confiables en `corvnox-kernel`, inspeccionar la pantalla y
volcar callbacks acotados del parser `corvnox-vt`. Usa `#![forbid(unsafe_code)]`
y solo la librería estándar de Rust más crates de `corvnox/kernel` y `corvnox/libs`.

La entrada es no confiable: no se ejecutan efectos secundarios de portapapeles,
enlaces, notificaciones, archivos o medios, y la salida escapa bytes de control
antes de escribir a stdout.

## Hito actual

Primer hito, no el objetivo completo de la arquitectura.

- Un paquete raíz `corvnox-cli` (v0.1.0, edición 2024, MSRV Rust 1.100.0) con la
  librería `corvnox_cli` y el binario `corvnox`.
- Dependencias git: `corvnox-kernel` (`corvnox/kernel`) y `corvnox-vt`
  (`corvnox/libs`), que usan transitivamente `corvnox-text` y `corvnox-types`.
- Comandos implementados: `replay`, `snapshot`, `parse`, `version`, `help`
  (`-h`/`--help`, `-V`/`--version`).
- Pruebas de integración para argumentos/ayuda, replay/snapshot, eventos/
  respuestas, volcado del parser, entrada por trozos y límites de seguridad.
- Aún no: sesión/IPC con daemon, captura, temas, plugins, doctor, bench,
  conformance, terminfo ni configuración; sin ventanas ni GPU.

## Resumen de comandos

| Comando | Rol |
|---|---|
| `replay [FILE\|-]` | Simula la entrada e imprime filas con cursor/eventos/respuestas opcionales |
| `snapshot [FILE\|-]` | Imprime el formato estable `corvnox-snapshot 1` |
| `parse [FILE\|-]` | Vuelca callbacks del parser con límite `--max-events` |
| `version` | Imprime `corvnox 0.1.0` |
| `help` | Imprime el uso general o de un comando |

La entrada proviene de `FILE`, o de stdin cuando el operando se omite o es `-`.

## Mapa de documentación

1. [Especificación](01-specification.md) — diseño RFMT, API pública, comandos,
   formatos de salida, escape, límites, modelo de errores.
2. [Compilación](02-build.md) — toolchain, fuentes de dependencias, comandos, CI,
   pruebas.
3. [Uso](03-usage.md) — ejemplos de CLI, salidas de muestra, API de librería.
4. [Requisitos](04-requirements.md) — requisitos, mapa de pruebas, brechas.

## Dependencias y dirección

| Crate | Fuente | Uso |
|---|---|---|
| `corvnox-kernel` | `corvnox/kernel` | `Terminal`, `TerminalConfig`, `CoreEvent` |
| `corvnox-vt` | `corvnox/libs` | `Parser`, `ParserLimits`, `Params`, `Perform` |

Dirección: `corvnox-cli` -> `corvnox-kernel` -> `corvnox-vt` -> `corvnox-text`
-> `corvnox-types` (la CLI también usa `corvnox-vt` directamente para `parse`).

## Licencia

- Código: `GPL-3.0-or-later` ([LICENSE](../../LICENSE), [NOTICE](../../NOTICE)).
- Documentación: `CC-BY-SA-4.0` salvo indicación distinta; los fragmentos de
  código heredan `GPL-3.0-or-later`.
