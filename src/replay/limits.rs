// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounds accepted by the replay/snapshot commands.

/// Default grid columns.
pub const DEFAULT_COLS: usize = 80;
/// Default grid rows.
pub const DEFAULT_ROWS: usize = 24;
/// Maximum grid columns (matches kernel constructor clamp).
pub const MAX_COLS: usize = 4096;
/// Maximum grid rows (matches kernel constructor clamp).
pub const MAX_ROWS: usize = 2048;
/// Maximum `--scrollback` value accepted by the CLI.
pub const MAX_SCROLLBACK: usize = 100_000;
