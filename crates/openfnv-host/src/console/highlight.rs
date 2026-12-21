//! Input syntax highlighting for console command tokens and literals.

use std::ops::Deref;

use bevy::prelude::*;

use super::commands;

/// Readable green used for a recognized command token.
pub(crate) const COMMAND_COLOR: Color = Color::srgb(0.48, 0.88, 0.52);

/// Readable red used for an unknown command token.
pub(crate) const INVALID_COMMAND_COLOR: Color = Color::srgb(0.96, 0.42, 0.42);

/// Readable yellow used for quoted strings and non-numeric arguments.
pub(crate) const STRING_COLOR: Color = Color::srgb(0.95, 0.84, 0.45);

/// Readable blue used for numeric literals.
pub(crate) const NUMBER_COLOR: Color = Color::srgb(0.48, 0.72, 0.98);

/// Subtle dark outline drawn around console glyphs.
pub(crate) const OUTLINE_COLOR: Color = Color::srgba(0.16, 0.16, 0.18, 0.95);

/// Default muted white used for whitespace and separators.
const DEFAULT_COLOR: Color = Color::srgba(0.92, 0.92, 0.92, 0.95);

/// One contiguous colored run in the console input line.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct InputSpan {
    /// Exact source text covered by this run.
    pub(crate) text: String,

    /// Color assigned to this run.
    pub(crate) color: Color,
}

/// Colored runs covering one console input line in source order.
pub(crate) struct InputSpans {
    /// Non-empty contiguous runs that reconstruct the input text.
    spans: Vec<InputSpan>,
}

impl InputSpans {
    /// Breaks one input line into colored runs without losing any characters.
    pub(crate) fn parse(input: &str) -> Self {
        let mut spans = Vec::new();
        let mut chars = input.char_indices().peekable();
        let mut first_token = true;

        while let Some((start, character)) = chars.next() {
            if character.is_whitespace() {
                let end = consume_run(&mut chars, start, character, |next| !next.is_whitespace());
                push_span(&mut spans, &input[start..end], DEFAULT_COLOR);

                continue;
            }

            if character == '"' {
                let end = consume_quoted(&mut chars, start, character);
                push_span(&mut spans, &input[start..end], STRING_COLOR);
                first_token = false;

                continue;
            }

            if character == ',' {
                let end = start + character.len_utf8();
                push_span(&mut spans, &input[start..end], DEFAULT_COLOR);

                continue;
            }

            let end = consume_run(&mut chars, start, character, |next| {
                next.is_whitespace() || next == ',' || next == '"'
            });
            let token = &input[start..end];
            let color = classify_token(token, &mut first_token);
            push_span(&mut spans, token, color);
        }

        Self { spans }
    }
}

impl Deref for InputSpans {
    type Target = [InputSpan];

    fn deref(&self) -> &[InputSpan] {
        &self.spans
    }
}

/// Consumes characters while `stop` returns false for the next character.
fn consume_run(
    chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
    start: usize,
    character: char,
    stop: impl Fn(char) -> bool,
) -> usize {
    let mut end = start + character.len_utf8();

    while let Some(&(index, next)) = chars.peek() {
        if stop(next) {
            break;
        }

        end = index + next.len_utf8();
        chars.next();
    }

    end
}

/// Consumes a quoted string including both quote characters when closed.
fn consume_quoted(
    chars: &mut std::iter::Peekable<std::str::CharIndices<'_>>,
    start: usize,
    character: char,
) -> usize {
    let mut end = start + character.len_utf8();

    for (index, next) in chars.by_ref() {
        end = index + next.len_utf8();

        if next == '"' {
            break;
        }
    }

    end
}

/// Assigns a syntax color to one token.
fn classify_token(token: &str, first_token: &mut bool) -> Color {
    if *first_token {
        *first_token = false;

        return if commands::command_is_known(token) {
            COMMAND_COLOR
        } else {
            INVALID_COMMAND_COLOR
        };
    }

    if token.parse::<f64>().is_ok_and(|value| value.is_finite()) {
        NUMBER_COLOR
    } else {
        STRING_COLOR
    }
}

/// Appends text to the last span when the color matches, otherwise starts a new span.
fn push_span(spans: &mut Vec<InputSpan>, text: &str, color: Color) {
    if text.is_empty() {
        return;
    }

    if let Some(last) = spans.last_mut()
        && last.color == color
    {
        last.text.push_str(text);

        return;
    }

    spans.push(InputSpan {
        text: text.to_string(),
        color,
    });
}
