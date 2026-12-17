//! Parsing of `.fos` sections.

use super::{ChangeForm, FosFile, GlobalData, LOCATION_TABLE_SIZE, LocationTable, MAGIC, VERSION};
use crate::MINOR_VERSION;
use crate::error::{Result, SaveError};
use crate::header::Header;
use crate::pipe::PipeReader;
use crate::table::RefId;

/// Reads a `u32` at a byte offset without a separator.
fn read_u32(bytes: &[u8], offset: usize) -> Result<u32> {
    let end = offset
        .checked_add(4)
        .ok_or_else(|| SaveError::malformed(offset, "u32 offset overflows"))?;

    let slice = bytes
        .get(offset..end)
        .ok_or_else(|| SaveError::malformed(offset, "truncated u32"))?;

    Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

/// Parses a complete container.
pub(super) fn parse(bytes: &[u8]) -> Result<FosFile> {
    let (header, cursor) = parse_header(bytes)?;
    validate_version(&header)?;

    let (screenshot, minor_version, cursor) = parse_screenshot(bytes, &header, cursor)?;
    validate_minor_version(minor_version)?;

    let (plugins, cursor) = parse_plugins(bytes, cursor)?;

    let (table, cursor) = parse_location_table(bytes, cursor)?;

    let (globals_before, cursor) = parse_global_table(
        bytes,
        cursor,
        table.before_count,
        table.change_forms,
        "before forms",
    )?;

    let (change_forms, cursor) = parse_change_forms(bytes, cursor, table)?;

    let (globals_after, cursor) = parse_global_table(
        bytes,
        cursor,
        table.after_count,
        table.form_ids,
        "after forms",
    )?;

    let (form_ids, worldspaces, cursor) = parse_form_arrays(bytes, cursor, table)?;

    let history = parse_history(bytes, cursor, table)?;

    Ok(FosFile {
        header,
        screenshot,
        minor_version,
        plugins,
        globals_before,
        change_forms,
        globals_after,
        form_ids,
        worldspaces,
        history,
    })
}

/// Parses magic, header length, header block and returns the next offset.
fn parse_header(bytes: &[u8]) -> Result<(Header, usize)> {
    if bytes.len() < MAGIC.len() + 4 {
        return Err(SaveError::TooShort { size: bytes.len() });
    }

    if &bytes[..MAGIC.len()] != MAGIC {
        return Err(SaveError::BadMagic);
    }

    let len_offset = MAGIC.len();

    let header_len = read_u32(bytes, len_offset)? as usize;

    let start = len_offset + 4;

    let end = start
        .checked_add(header_len)
        .ok_or_else(|| SaveError::malformed(len_offset, "header length overflow"))?;

    let header_bytes = bytes
        .get(start..end)
        .ok_or_else(|| SaveError::malformed(start, "header block is truncated"))?;

    let header = Header::from_pipe(header_bytes, start)?;

    Ok((header, end))
}

/// Rejects a header version other than the supported 1.4.0.525 format.
fn validate_version(header: &Header) -> Result<()> {
    if header.version != VERSION {
        return Err(SaveError::UnsupportedVersion {
            version: header.version,
        });
    }

    Ok(())
}

/// Rejects a minor version other than the supported 27 layout.
fn validate_minor_version(version: u8) -> Result<()> {
    if version != MINOR_VERSION {
        return Err(SaveError::UnsupportedMinorVersion { version });
    }

    Ok(())
}

/// Parses the screenshot, minor version and returns the plugin offset.
fn parse_screenshot(bytes: &[u8], header: &Header, cursor: usize) -> Result<(Vec<u8>, u8, usize)> {
    let pixels = header
        .screenshot_width
        .checked_mul(header.screenshot_height)
        .and_then(|count| count.checked_mul(3))
        .ok_or_else(|| SaveError::malformed(cursor, "screenshot size overflow"))?
        as usize;

    let end = cursor
        .checked_add(pixels)
        .ok_or_else(|| SaveError::malformed(cursor, "screenshot offset overflow"))?;

    let screenshot = bytes
        .get(cursor..end)
        .ok_or_else(|| SaveError::malformed(cursor, "screenshot is truncated"))?
        .to_vec();

    let minor = *bytes
        .get(end)
        .ok_or_else(|| SaveError::malformed(end, "minor version is missing"))?;

    Ok((screenshot, minor, end + 1))
}

/// Parses the plugin pipe buffer.
fn parse_plugins(bytes: &[u8], cursor: usize) -> Result<(Vec<String>, usize)> {
    let size = read_u32(bytes, cursor)? as usize;

    let start = cursor + 4;

    let end = start
        .checked_add(size)
        .ok_or_else(|| SaveError::malformed(cursor, "plugin block size overflow"))?;

    let data = bytes
        .get(start..end)
        .ok_or_else(|| SaveError::malformed(start, "plugin block is truncated"))?;

    let mut pipe = PipeReader::new(data, start);

    let count = pipe.u8()? as usize;

    let mut plugins = Vec::with_capacity(count);

    for _ in 0..count {
        plugins.push(pipe.wstr()?);
    }

    pipe.finish("plugin list")?;

    Ok((plugins, end))
}

/// Parses the location table and checks it starts directly after the plugins.
fn parse_location_table(bytes: &[u8], cursor: usize) -> Result<(LocationTable, usize)> {
    let end = cursor
        .checked_add(LOCATION_TABLE_SIZE)
        .ok_or_else(|| SaveError::malformed(cursor, "location table overflow"))?;

    let raw = bytes
        .get(cursor..end)
        .ok_or_else(|| SaveError::malformed(cursor, "location table is truncated"))?;

    let table = LocationTable::parse(raw)?;

    if table.globals_before as usize != end {
        return Err(SaveError::malformed(
            cursor + 0x08,
            "global data does not follow the file location table",
        ));
    }

    Ok((table, end))
}

/// Parses one global data table and requires its recorded end offset.
fn parse_global_table(
    bytes: &[u8],
    mut cursor: usize,
    count: u32,
    expected: u32,
    label: &str,
) -> Result<(Vec<GlobalData>, usize)> {
    let mut entries = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let (entry, next) = parse_global_entry(bytes, cursor)?;
        entries.push(entry);
        cursor = next;
    }

    if cursor != expected as usize {
        return Err(SaveError::malformed(
            cursor,
            format!("global data {label} ends at the wrong offset"),
        ));
    }

    Ok((entries, cursor))
}

/// Parses one typed global data entry.
fn parse_global_entry(bytes: &[u8], cursor: usize) -> Result<(GlobalData, usize)> {
    let kind = read_u32(bytes, cursor)?;

    let size = read_u32(bytes, cursor + 4)? as usize;

    let start = cursor + 8;

    let end = start
        .checked_add(size)
        .ok_or_else(|| SaveError::malformed(start, "global data size overflow"))?;

    let data = bytes
        .get(start..end)
        .ok_or_else(|| SaveError::malformed(start, "global data is truncated"))?
        .to_vec();

    Ok((GlobalData { kind, data }, end))
}

/// Parses the change-form records.
fn parse_change_forms(
    bytes: &[u8],
    mut cursor: usize,
    table: LocationTable,
) -> Result<(Vec<ChangeForm>, usize)> {
    let expected = table.globals_after as usize;

    let mut forms = Vec::with_capacity(table.change_count as usize);

    for _ in 0..table.change_count {
        let (form, next) = parse_change_form(bytes, cursor)?;
        forms.push(form);
        cursor = next;
    }

    if cursor != expected {
        return Err(SaveError::malformed(
            cursor,
            "change forms do not end at the second global data block",
        ));
    }

    Ok((forms, cursor))
}

/// Parsed fixed fields of one change form header.
struct FormHeader {
    /// Save reference id of the changed form.
    ref_id: RefId,

    /// Change flags selecting which fields were written.
    flags: u32,

    /// Save type in the low six bits of the type byte.
    save_type: u8,

    /// Encoding width selector in the high two bits.
    size_code: u8,

    /// Change-form minor version.
    version: u8,

    /// Offset of the length field that follows the header.
    length_offset: usize,
}

/// Parses the nine-byte change form header.
fn parse_form_header(bytes: &[u8], offset: usize) -> Result<FormHeader> {
    let header = bytes
        .get(offset..offset + 9)
        .ok_or_else(|| SaveError::malformed(offset, "change form header is truncated"))?;
    let ref_id = RefId::from_raw(
        u32::from(header[0]) << 16 | u32::from(header[1]) << 8 | u32::from(header[2]),
    );
    let flags = u32::from_le_bytes([header[3], header[4], header[5], header[6]]);
    let type_byte = header[7];

    Ok(FormHeader {
        ref_id,
        flags,
        save_type: type_byte & 0x3F,
        size_code: type_byte >> 6,
        version: header[8],
        length_offset: offset + 9,
    })
}

/// Parses a change form's variable-width length and pipe buffer.
fn parse_form_data(bytes: &[u8], header: &FormHeader) -> Result<(Vec<u8>, usize)> {
    let length_size = match header.size_code {
        0 => 1,
        1 => 2,
        2 => 4,
        _ => {
            return Err(SaveError::malformed(
                header.length_offset - 2,
                "invalid change form length code",
            ));
        }
    };
    let length_end = header.length_offset + length_size;
    let length_bytes = bytes.get(header.length_offset..length_end).ok_or_else(|| {
        SaveError::malformed(header.length_offset, "change form length is truncated")
    })?;
    let data_len = match header.size_code {
        0 => usize::from(length_bytes[0]),
        1 => usize::from(u16::from_le_bytes([length_bytes[0], length_bytes[1]])),
        _ => u32::from_le_bytes([
            length_bytes[0],
            length_bytes[1],
            length_bytes[2],
            length_bytes[3],
        ]) as usize,
    };
    let data_end = length_end
        .checked_add(data_len)
        .ok_or_else(|| SaveError::malformed(length_end, "change form length overflow"))?;
    let data = bytes
        .get(length_end..data_end)
        .ok_or_else(|| SaveError::malformed(length_end, "change form data is truncated"))?;

    Ok((data.to_vec(), data_end))
}

/// Parses one change form header and its pipe buffer.
fn parse_change_form(bytes: &[u8], offset: usize) -> Result<(ChangeForm, usize)> {
    let header = parse_form_header(bytes, offset)?;
    let (data, end) = parse_form_data(bytes, &header)?;

    Ok((
        ChangeForm {
            ref_id: header.ref_id,
            flags: header.flags,
            save_type: header.save_type,
            version: header.version,
            data,
        },
        end,
    ))
}

/// Parses the form id and worldspace id arrays.
fn parse_form_arrays(
    bytes: &[u8],
    cursor: usize,
    table: LocationTable,
) -> Result<(Vec<u32>, Vec<u32>, usize)> {
    if cursor != table.form_ids as usize {
        return Err(SaveError::malformed(
            cursor,
            "form id array is not at the recorded offset",
        ));
    }

    let (form_ids, next) = parse_form_array(bytes, cursor)?;

    let (worldspaces, end) = parse_form_array(bytes, next)?;

    if end != table.history as usize {
        return Err(SaveError::malformed(
            end,
            "worldspace array does not end at the history block",
        ));
    }

    Ok((form_ids, worldspaces, end))
}

/// Parses one counted form id array.
fn parse_form_array(bytes: &[u8], cursor: usize) -> Result<(Vec<u32>, usize)> {
    let count = read_u32(bytes, cursor)? as usize;

    let start = cursor + 4;

    let end = start
        .checked_add(
            count
                .checked_mul(4)
                .ok_or_else(|| SaveError::malformed(start, "form id array overflow"))?,
        )
        .ok_or_else(|| SaveError::malformed(start, "form id array overflow"))?;

    let data = bytes
        .get(start..end)
        .ok_or_else(|| SaveError::malformed(start, "form id array is truncated"))?;

    let mut ids = Vec::with_capacity(count);

    for chunk in data.as_chunks::<4>().0 {
        ids.push(u32::from_le_bytes(*chunk));
    }

    Ok((ids, end))
}

/// Parses the history block and requires it to reach the end of the file.
fn parse_history(bytes: &[u8], cursor: usize, table: LocationTable) -> Result<Vec<String>> {
    if cursor != table.history as usize {
        return Err(SaveError::malformed(
            cursor,
            "history is not at the recorded offset",
        ));
    }

    let size = read_u32(bytes, cursor)? as usize;

    let start = cursor + 4;

    let end = start
        .checked_add(size)
        .ok_or_else(|| SaveError::malformed(start, "history size overflow"))?;

    let data = bytes
        .get(start..end)
        .ok_or_else(|| SaveError::malformed(start, "history block is truncated"))?;

    let mut pipe = PipeReader::new(data, start);

    let count = pipe.u32()? as usize;

    let mut history = Vec::with_capacity(count);

    for _ in 0..count {
        history.push(pipe.wstr()?);
    }

    pipe.finish("history")?;

    if end != bytes.len() {
        return Err(SaveError::malformed(
            end,
            "bytes found after the history block",
        ));
    }

    Ok(history)
}
