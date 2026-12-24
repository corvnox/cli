# corvnox-cli — requisitos

[English](../en/04-requirements.md) | Español

## Requisitos funcionales (implementados)

- FR1: `replay` lee bytes arbitrarios de `FILE` o stdin (`-`/omitido), los
  alimenta una vez en `corvnox_kernel::Terminal` e imprime las filas finales.
- FR2: `replay` admite `--cols`, `--rows`, `--scrollback`, `--json`, `--events`,
  `--replies`, `--cursor`, `--trim` y `--raw-rows`; por defecto recorta espacios
  finales.
- FR3: `snapshot` comparte el núcleo de replay e imprime `corvnox-snapshot 1`, la
  línea de metadatos `cols=... rows=... cursor=... alt=... scrollback=...` y las
  filas.
- FR4: `parse` alimenta `corvnox_vt::Parser` con límites por defecto e imprime
  líneas acotadas para print, execute, CSI, ESC, OSC, DCS y APC, con
  `--max-events`.
- FR5: `version`/`--version`/`-V` imprime `corvnox 0.1.0`; `help`/`--help`/`-h` y
  el `--help` por comando imprimen el uso en stdout.
- FR6: La librería expone `execute(args, stdin)`, `run(args, reader)`, `Output` y
  `CliError` para probar comandos sin lanzar procesos.
- FR7: Los archivos y stdin pueden contener UTF-8 inválido; el kernel reemplaza
  secuencias inválidas y la CLI nunca entra en pánico con bytes malformados.

## Requisitos no funcionales

- NFR1: Rust 1.100.0, edición 2024, GPL-3.0-or-later, un paquete raíz
  `corvnox-cli`, binario `corvnox`.
- NFR2: Sin dependencias de terceros; solo `std` y crates git `corvnox-kernel`
  (de `corvnox/kernel`) y `corvnox-vt` (de `corvnox/libs`).
- NFR3: `#![forbid(unsafe_code)]` en librería y binario; sin `unwrap`, `expect` ni
  `panic` en rutas de librería; solo `main` llama a `std::process::exit`.
- NFR4: Salida determinista sin reloj, aleatoriedad, entorno, red, ventanas ni GPU.
- NFR5: Estructura RFMT: carpetas por responsabilidad, `mod.rs` solo de cableado,
  archivos <= 200 líneas, cabeceras SPDX en cada `.rs`.
- NFR6: Documentación bilingüe <= 100 líneas por archivo con paridad EN/ES y
  enlaces válidos.

## Requisitos de seguridad

- SR1: La entrada está limitada a 16 MiB para archivos y stdin; el exceso devuelve
  salida 1 con un mensaje que nombra la fuente y el límite.
- SR2: Todo texto de salida escapa C0/DEL y otros controles Unicode; eventos,
  respuestas, payloads de parse, cadenas JSON, filas, errores y rutas nunca emiten
  bytes ESC o BEL crudos de datos no confiables.
- SR3: La vista de payload de parse se limita a 1024 bytes crudos por campo; las
  líneas de eventos se limitan con `--max-events` (máximo 1000000) manteniendo los
  totales.
- SR4: Memoria y trabajo quedan acotados por los límites de la CLI (rejilla
  4096x2048, scrollback 100000, entrada 16 MiB) y del kernel (256 eventos, 32
  respuestas por feed).
- SR5: Ningún comando escribe archivos, abre enlaces, accede al portapapeles,
  muestra notificaciones, ejecuta entrada ni pregunta de forma interactiva.
- SR6: Los argumentos y rutas con caracteres de control se escapan en los mensajes
  de uso y de error de E/S.

## Códigos de salida y contrato de salida

- `0`: éxito (incluye ayuda, versión y ayuda por comando).
- `1`: fallo de E/S (abrir/leer) o entrada mayor de 16 MiB.
- `2`: error de uso (comando ausente/desconocido, opción desconocida, valor
  faltante/inválido, conflicto `--trim`/`--raw-rows`, operando inesperado).

Los errores de uso muestran `corvnox: error: <mensaje>` seguido del bloque
`Usage:` correspondiente. El éxito escribe la salida en stdout y deja stderr vacío.

## Mapa de verificación

| Requisito | Pruebas |
|---|---|
| FR1-FR3, FR7 | `tests/replay_snapshot.rs`, `tests/input_chunks.rs` |
| FR2 eventos/respuestas | `tests/events_replies.rs` |
| FR4 volcado del parser | `tests/parse.rs`, `tests/safety_limits.rs` |
| FR5-FR6 args/API | `tests/args_help.rs` |
| SR1, SR5, SR6 | `tests/safety_limits.rs` |
| SR2, SR4 topes | `tests/events_replies.rs`, `tests/safety_limits.rs`, `tests/parse.rs` |

## Brechas conocidas y próximos pasos

- Aún no hay cliente de sesión/IPC con daemon ni comandos `screenshot`, `theme`,
  `plugin`, `doctor`, `bench`, `conformance`, `terminfo` o `config`.
- `parse` no tiene modo JSON; `snapshot` no tiene flags de eventos/respuestas.
- Sin renderizador software, capturas, completions ni páginas man.
- El trabajo futuro debe conservar el comportamiento headless, las entradas
  acotadas y la paridad de documentación EN/ES.

## Licencia

Código: GPL-3.0-or-later (`LICENSE`, `NOTICE`). Docs: CC-BY-SA-4.0.
