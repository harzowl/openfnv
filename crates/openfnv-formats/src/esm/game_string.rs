//! Null-terminated Windows-1252 text from subrecords.

use std::fmt;
use std::ops::Deref;

/// The 32 characters in the Windows-1252 `0x80..=0x9F` range.
///
/// Bytes `0xA0..=0xFF` are Latin-1 and map straight to the same code point,
/// so only this range needs a table. The five undefined positions keep their
/// control code point instead of failing the whole record.
const WINDOWS_1252: [char; 32] = [
    '\u{20AC}', '\u{0081}', '\u{201A}', '\u{0192}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{02C6}', '\u{2030}', '\u{0160}', '\u{2039}', '\u{0152}', '\u{008D}', '\u{017D}', '\u{008F}',
    '\u{0090}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{02DC}', '\u{2122}', '\u{0161}', '\u{203A}', '\u{0153}', '\u{009D}', '\u{017E}', '\u{0178}',
];

/// The first byte that needs the table.
const TABLE_START: u8 = 0x80;

/// One past the last byte that needs the table.
const TABLE_END: u8 = 0xA0;

/// Text stored inline in a plugin.
///
/// The format stores one null terminator, so [`GameString::from_bytes`] strips
/// exactly one trailing NUL and decodes the rest as Windows-1252. It never
/// validates UTF-8, because the source bytes are not UTF-8.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct GameString {
    value: String,
}

impl GameString {
    /// Decodes subrecord bytes into a game string.
    #[must_use]
    pub fn from_bytes(bytes: &[u8]) -> Self {
        let body = bytes.strip_suffix(&[0]).unwrap_or(bytes);
        let value = body.iter().copied().map(decode).collect();

        Self { value }
    }

    /// Returns the decoded text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.value
    }
}

impl Deref for GameString {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        self.as_str()
    }
}

impl AsRef<str> for GameString {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for GameString {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Decodes one Windows-1252 byte.
fn decode(byte: u8) -> char {
    if (TABLE_START..TABLE_END).contains(&byte) {
        let index = usize::from(byte - TABLE_START);
        WINDOWS_1252[index]
    } else {
        char::from(byte)
    }
}

#[cfg(test)]
mod tests {
    use super::GameString;

    #[test]
    fn strips_one_trailing_nul() {
        assert_eq!(GameString::from_bytes(b"Cell\0").as_str(), "Cell");
        assert_eq!(GameString::from_bytes(b"Cell\0\0").as_str(), "Cell\0");
    }

    #[test]
    fn decodes_windows_1252() {
        assert_eq!(
            GameString::from_bytes(b"caf\xE9 \x93quoted\x94\0").as_str(),
            "café “quoted”"
        );
    }
}
