// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared event field names for human and JSON renderers.

use corvnox_kernel::{GraphicsEvent, ShellMarkKind};

pub(super) fn graphics_parts(event: &GraphicsEvent) -> (&'static str, usize, usize, usize) {
    match event {
        GraphicsEvent::Iterm2 { payload, cursor } => {
            ("iterm2", payload.len(), cursor.row, cursor.col)
        }
        GraphicsEvent::Sixel {
            payload, cursor, ..
        } => ("sixel", payload.len(), cursor.row, cursor.col),
        GraphicsEvent::Kitty { payload, cursor } => {
            ("kitty", payload.len(), cursor.row, cursor.col)
        }
        GraphicsEvent::Clear => ("clear", 0, 0, 0),
    }
}

pub(super) fn shell_kind_name(kind: ShellMarkKind) -> &'static str {
    match kind {
        ShellMarkKind::PromptStart => "prompt_start",
        ShellMarkKind::PromptEnd => "prompt_end",
        ShellMarkKind::CommandStart => "command_start",
        ShellMarkKind::CommandEnd => "command_end",
    }
}
