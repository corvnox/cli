// SPDX-License-Identifier: GPL-3.0-or-later

//! CLI result and error with exit-code mapping.

use core::fmt;

/// Execution result for a successful command invocation.
#[derive(Debug)]
pub enum CliError {
    /// Invalid command, option or operand (exit code 2).
    Usage {
        /// Human-readable error without the usage block.
        message: String,
        /// Short or full usage text appended to the message.
        usage: &'static str,
    },
    /// I/O failure while reading input or writing output (exit code 1).
    Io {
        /// Context label naming the operation and source.
        context: String,
        /// Underlying I/O error.
        source: std::io::Error,
    },
    /// Input exceeded the CLI byte limit (exit code 1).
    InputTooLarge {
        /// Escaped description of the input source.
        source: String,
        /// Maximum accepted bytes.
        limit: usize,
    },
}

impl CliError {
    /// Builds a usage error with an attached usage block.
    #[must_use]
    pub fn usage(message: impl Into<String>, usage: &'static str) -> Self {
        Self::Usage {
            message: message.into(),
            usage,
        }
    }

    /// Builds an I/O error with context.
    #[must_use]
    pub fn io(context: impl Into<String>, source: std::io::Error) -> Self {
        Self::Io {
            context: context.into(),
            source,
        }
    }

    /// Builds an input-size error.
    #[must_use]
    pub fn input_too_large(source: impl Into<String>, limit: usize) -> Self {
        Self::InputTooLarge {
            source: source.into(),
            limit,
        }
    }

    /// Returns the process exit code associated with this error.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Usage { .. } => 2,
            Self::Io { .. } | Self::InputTooLarge { .. } => 1,
        }
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Usage { message, usage } => {
                write!(formatter, "corvnox: error: {message}\n{usage}")
            }
            Self::Io { context, source } => {
                write!(formatter, "corvnox: error: {context}: {source}")
            }
            Self::InputTooLarge { source, limit } => write!(
                formatter,
                "corvnox: error: input {source} exceeds the {limit}-byte limit"
            ),
        }
    }
}

impl std::error::Error for CliError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Usage { .. } | Self::InputTooLarge { .. } => None,
        }
    }
}
