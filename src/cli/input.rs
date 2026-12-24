// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded input reading from a file path or standard input.

use std::fs::File;
use std::io::Read;
use std::path::PathBuf;

use crate::cli::CliError;
use crate::output::escape::quote;

/// Maximum accepted input size in bytes (16 MiB).
pub const MAX_INPUT_BYTES: usize = 16 * 1024 * 1024;

const READ_CHUNK: usize = 8192;

/// Where a command reads its terminal byte stream from.
pub enum InputSource {
    /// Standard input (`-` or omitted operand).
    Stdin,
    /// A filesystem path.
    File(PathBuf),
}

impl InputSource {
    /// Builds a source from an optional positional operand.
    #[must_use]
    pub fn from_operand(operand: Option<&str>) -> Self {
        match operand {
            None | Some("-") => Self::Stdin,
            Some(path) => Self::File(PathBuf::from(path)),
        }
    }

    /// Reads the whole source, rejecting inputs larger than [`MAX_INPUT_BYTES`].
    pub fn read<R: Read + ?Sized>(&self, stdin: &mut R) -> Result<Vec<u8>, CliError> {
        match self {
            Self::Stdin => match read_limited(stdin, MAX_INPUT_BYTES) {
                Ok(bytes) => Ok(bytes),
                Err(ReadError::Io(error)) => {
                    Err(CliError::io("failed to read standard input", error))
                }
                Err(ReadError::TooLarge) => {
                    Err(CliError::input_too_large(quote("stdin"), MAX_INPUT_BYTES))
                }
            },
            Self::File(path) => {
                let label = quote(&path.to_string_lossy());
                let mut file = File::open(path).map_err(|error| {
                    CliError::io(format!("failed to open input {label}"), error)
                })?;
                match read_limited(&mut file, MAX_INPUT_BYTES) {
                    Ok(bytes) => Ok(bytes),
                    Err(ReadError::Io(error)) => {
                        Err(CliError::io(format!("failed to read input {label}"), error))
                    }
                    Err(ReadError::TooLarge) => {
                        Err(CliError::input_too_large(label, MAX_INPUT_BYTES))
                    }
                }
            }
        }
    }
}

enum ReadError {
    Io(std::io::Error),
    TooLarge,
}

fn read_limited(reader: &mut (impl Read + ?Sized), limit: usize) -> Result<Vec<u8>, ReadError> {
    let mut output = Vec::new();
    let mut chunk = [0_u8; READ_CHUNK];
    loop {
        let read = reader.read(&mut chunk).map_err(ReadError::Io)?;
        if read == 0 {
            return Ok(output);
        }
        let next_len = output.len().saturating_add(read);
        if next_len > limit {
            return Err(ReadError::TooLarge);
        }
        let Some(part) = chunk.get(..read) else {
            return Err(ReadError::TooLarge);
        };
        output.extend_from_slice(part);
    }
}
