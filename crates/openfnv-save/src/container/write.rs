//! Serialization of `.fos` sections.

use super::{ChangeForm, FosFile, GlobalData, LOCATION_TABLE_SIZE, LocationTable, MAGIC};
use crate::error::{Result, SaveError};
use crate::pipe::PipeWriter;

/// Serializes a container and patches the file location table.
pub(super) fn to_bytes(file: &FosFile) -> Result<Vec<u8>> {
    let header = file.header.to_pipe()?;

    let header_len =
        u32::try_from(header.len()).map_err(|_| SaveError::malformed(0, "header is too large"))?;

    let mut out = MAGIC.to_vec();

    out.extend_from_slice(&header_len.to_le_bytes());
    out.extend_from_slice(&header);
    append_screenshot(&mut out, file)?;
    out.push(file.minor_version);
    append_plugins(&mut out, &file.plugins)?;

    let table_offset = out.len();
    out.extend_from_slice(&[0u8; LOCATION_TABLE_SIZE]);

    let before_offset = out.len();
    append_global_data(&mut out, &file.globals_before);

    let change_offset = out.len();
    append_change_forms(&mut out, &file.change_forms)?;

    let after_offset = out.len();
    append_global_data(&mut out, &file.globals_after);

    let form_ids_offset = out.len();
    append_form_array(&mut out, &file.form_ids);
    append_form_array(&mut out, &file.worldspaces);

    let history_offset = out.len();
    append_history(&mut out, &file.history)?;

    let table = LocationTable {
        form_ids: to_u32(form_ids_offset, "form id array")?,
        history: to_u32(history_offset, "history")?,
        globals_before: to_u32(before_offset, "global data")?,
        change_forms: to_u32(change_offset, "change forms")?,
        globals_after: to_u32(after_offset, "global data after forms")?,
        before_count: to_u32(file.globals_before.len(), "before-form global count")?,
        after_count: to_u32(file.globals_after.len(), "after-form global count")?,
        change_count: to_u32(file.change_forms.len(), "change form count")?,
    };

    out[table_offset..table_offset + LOCATION_TABLE_SIZE].copy_from_slice(&table.to_bytes());

    Ok(out)
}

/// Converts a section length or offset to a `u32`.
fn to_u32(value: usize, section: &str) -> Result<u32> {
    u32::try_from(value).map_err(|_| SaveError::malformed(0, format!("{section} is too large")))
}

/// Appends the header screenshot, filling an empty document screenshot black.
fn append_screenshot(out: &mut Vec<u8>, file: &FosFile) -> Result<()> {
    let expected =
        file.header
            .screenshot_width
            .checked_mul(file.header.screenshot_height)
            .and_then(|count| count.checked_mul(3))
            .ok_or_else(|| SaveError::malformed(0, "screenshot size overflow"))? as usize;

    if file.screenshot.is_empty() {
        out.resize(out.len() + expected, 0);
    } else if file.screenshot.len() == expected {
        out.extend_from_slice(&file.screenshot);
    } else {
        return Err(SaveError::malformed(
            0,
            format!(
                "screenshot has {} bytes, expected {expected}",
                file.screenshot.len()
            ),
        ));
    }

    Ok(())
}

/// Appends the plugin pipe buffer.
fn append_plugins(out: &mut Vec<u8>, plugins: &[String]) -> Result<()> {
    let count = u8::try_from(plugins.len())
        .map_err(|_| SaveError::malformed(0, "more than 255 plugins"))?;

    let mut pipe = PipeWriter::new();

    pipe.u8(count);

    for plugin in plugins {
        pipe.wstr(plugin);
    }

    let bytes = pipe.finish();

    out.extend_from_slice(&to_u32(bytes.len(), "plugin block")?.to_le_bytes());
    out.extend_from_slice(&bytes);

    Ok(())
}

/// Appends one global data list.
fn append_global_data(out: &mut Vec<u8>, entries: &[GlobalData]) {
    for entry in entries {
        out.extend_from_slice(&entry.kind.to_le_bytes());
        out.extend_from_slice(&(entry.data.len() as u32).to_le_bytes());
        out.extend_from_slice(&entry.data);
    }
}

/// Appends change-form records.
fn append_change_forms(out: &mut Vec<u8>, forms: &[ChangeForm]) -> Result<()> {
    for form in forms {
        let raw = form.ref_id.raw();

        out.extend_from_slice(&[(raw >> 16) as u8, (raw >> 8) as u8, raw as u8]);
        out.extend_from_slice(&form.flags.to_le_bytes());

        let (size_code, length_bytes) = encode_length(form.data.len())?;

        out.push(form.save_type | (size_code << 6));
        out.push(form.version);
        out.extend_from_slice(&length_bytes);
        out.extend_from_slice(&form.data);
    }

    Ok(())
}

/// Picks the smallest change-form length field and returns its encoding.
fn encode_length(len: usize) -> Result<(u8, Vec<u8>)> {
    if len < 0x100 {
        Ok((0, vec![len as u8]))
    } else if len < 0x1_0000 {
        Ok((1, (len as u16).to_le_bytes().to_vec()))
    } else if let Ok(value) = u32::try_from(len) {
        Ok((2, value.to_le_bytes().to_vec()))
    } else {
        Err(SaveError::malformed(0, "change form is too large"))
    }
}

/// Appends one counted form id array.
fn append_form_array(out: &mut Vec<u8>, ids: &[u32]) {
    out.extend_from_slice(&(ids.len() as u32).to_le_bytes());

    for id in ids {
        out.extend_from_slice(&id.to_le_bytes());
    }
}

/// Appends the history pipe block.
fn append_history(out: &mut Vec<u8>, history: &[String]) -> Result<()> {
    let mut pipe = PipeWriter::new();

    pipe.u32(to_u32(history.len(), "history count")?);

    for entry in history {
        pipe.wstr(entry);
    }

    let bytes = pipe.finish();

    out.extend_from_slice(&to_u32(bytes.len(), "history")?.to_le_bytes());
    out.extend_from_slice(&bytes);

    Ok(())
}
