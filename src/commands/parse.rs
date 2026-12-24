// SPDX-License-Identifier: GPL-3.0-or-later

//! `corvnox parse`: bounded dump of `corvnox-vt` parser callbacks.

use std::io::Read;

use corvnox_vt::{Parser, ParserLimits};

use crate::cli::args::{
    Token, Tokenizer, parse_bounded, required_value, unexpected_operand, unknown_option,
    unknown_short, wants_help,
};
use crate::cli::input::InputSource;
use crate::cli::{CliError, Output, usage};
use crate::parse::ParseSink;

const DEFAULT_MAX_EVENTS: usize = 1_000;
const MAX_EVENTS_LIMIT: usize = 1_000_000;

/// Runs the `parse` command.
pub fn run<R: Read + ?Sized>(args: &[String], stdin: &mut R) -> Result<Output, CliError> {
    if wants_help(args) {
        return Ok(Output::stdout(usage::PARSE_HELP));
    }
    let mut tokens = Tokenizer::new(args);
    let mut max_events = DEFAULT_MAX_EVENTS;
    let mut operand: Option<String> = None;
    while let Some(token) = tokens.next_token() {
        match token {
            Token::Flag { name, inline } => match name {
                "max-events" => {
                    let value = required_value(&mut tokens, inline, name, usage::PARSE)?;
                    max_events = parse_bounded(value, name, 0, MAX_EVENTS_LIMIT, usage::PARSE)?;
                }
                _ => return Err(unknown_option(name, usage::PARSE)),
            },
            Token::Short(short) => return Err(unknown_short(short, usage::PARSE)),
            Token::Operand(value) => {
                if operand.is_some() {
                    return Err(unexpected_operand(value, usage::PARSE));
                }
                operand = Some(value.to_owned());
            }
        }
    }
    let source = InputSource::from_operand(operand.as_deref());
    let input = source.read(stdin)?;
    let mut parser = Parser::new(ParserLimits::default());
    let mut sink = ParseSink::new(max_events);
    parser.advance(&mut sink, &input);
    let summary = sink.into_summary();
    let mut output = String::new();
    for line in &summary.lines {
        output.push_str(line);
        output.push('\n');
    }
    output.push_str(&format!(
        "events total={} shown={} truncated={}\n",
        summary.total,
        summary.lines.len(),
        summary.truncated
    ));
    Ok(Output::stdout(output))
}
