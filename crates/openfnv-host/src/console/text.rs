//! Character-indexed text helpers shared by the console input and output buffers.

use std::ops::Range;

/// Counts Unicode scalar values in `text`.
pub(crate) fn char_len(text: &str) -> usize {
    text.chars().count()
}

/// Converts a character index into a byte index clamped to the end of `text`.
pub(crate) fn byte_offset(text: &str, char_index: usize) -> usize {
    text.char_indices()
        .nth(char_index)
        .map_or(text.len(), |(offset, _)| offset)
}

/// Copies a half-open character range out of `text`.
pub(crate) fn char_slice(text: &str, range: Range<usize>) -> String {
    let start = byte_offset(text, range.start);
    let end = byte_offset(text, range.end);

    text[start..end].to_string()
}

/// Replaces a half-open character range and returns the resulting string.
pub(crate) fn replace_chars(text: &str, range: Range<usize>, replacement: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let start = byte_offset(text, range.start);
    let end = byte_offset(text, range.end);

    result.push_str(&text[..start]);
    result.push_str(replacement);
    result.push_str(&text[end..]);

    result
}

/// Returns whether a character belongs to a console word for selection and shortcuts.
pub(crate) fn is_word_char(character: char) -> bool {
    character.is_alphanumeric() || matches!(character, '_' | '.' | '-' | '\\' | '/')
}

/// Finds the start of the word before `cursor`, skipping separators first.
pub(crate) fn word_start_before(text: &str, cursor: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let mut index = cursor.min(chars.len());

    while index > 0 && !is_word_char(chars[index - 1]) {
        index -= 1;
    }

    while index > 0 && is_word_char(chars[index - 1]) {
        index -= 1;
    }

    index
}

/// Finds the end of the word after `cursor`, skipping separators first.
pub(crate) fn word_end_after(text: &str, cursor: usize) -> usize {
    let chars: Vec<char> = text.chars().collect();
    let len = chars.len();
    let mut index = cursor.min(len);

    while index < len && !is_word_char(chars[index]) {
        index += 1;
    }

    while index < len && is_word_char(chars[index]) {
        index += 1;
    }

    index
}

/// Returns the inclusive cell bounds around `column` for double-click selection.
pub(crate) fn word_bounds_at(text: &str, column: usize) -> Option<Range<usize>> {
    let chars: Vec<char> = text.chars().collect();

    if chars.is_empty() {
        return None;
    }

    let index = column.min(chars.len() - 1);
    let selected = chars[index];
    let matches = |character: char| {
        if is_word_char(selected) {
            is_word_char(character)
        } else if selected.is_whitespace() {
            character.is_whitespace()
        } else {
            !is_word_char(character) && !character.is_whitespace()
        }
    };
    let mut start = index;
    let mut end = index + 1;

    while start > 0 && matches(chars[start - 1]) {
        start -= 1;
    }

    while end < chars.len() && matches(chars[end]) {
        end += 1;
    }

    Some(start..end)
}
