//! Builders for the synthetic plugins used by the tests.

use crate::record::signature::{RecordFlags, Signature};
use openfnv_core::FormId;

/// Builds one record with a size-prefixed payload and zeroed padding.
pub(crate) fn record(
    signature: Signature,
    flags: RecordFlags,
    form_id: FormId,
    form_version: u16,
    data: Vec<u8>,
) -> Vec<u8> {
    let mut out = Vec::with_capacity(24 + data.len());
    out.extend_from_slice(&signature.to_raw_u32().to_le_bytes());
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&flags.raw().to_le_bytes());
    out.extend_from_slice(&form_id.raw().to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&form_version.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&data);

    out
}

/// Builds one subrecord.
pub(crate) fn sub(signature: Signature, data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(6 + data.len());
    out.extend_from_slice(&signature.to_raw_u32().to_le_bytes());
    out.extend_from_slice(&(data.len() as u16).to_le_bytes());
    out.extend_from_slice(data);

    out
}

/// Builds an `XXXX` extended-size pair for a target subrecord.
pub(crate) fn xxxx(signature: Signature, data: &[u8]) -> Vec<u8> {
    let mut out = sub(Signature::XXXX, &(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&sub(signature, &[]));
    out.extend_from_slice(data);

    out
}

/// Builds one group with the given type and label.
pub(crate) fn group(kind: i32, label: u32, children: Vec<u8>) -> Vec<u8> {
    let size = 24 + children.len() as u32;
    let mut out = Vec::with_capacity(size as usize);
    out.extend_from_slice(&Signature::GRUP.to_raw_u32().to_le_bytes());
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&label.to_le_bytes());
    out.extend_from_slice(&kind.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&children);

    out
}

/// Header fields used by the synthetic `TES4` record.
pub(crate) struct HeaderSpec {
    /// Header record flags.
    pub(crate) flags: RecordFlags,

    /// `HEDR` version written into the synthetic header.
    pub(crate) version: f32,

    /// `HEDR` record count written into the synthetic header.
    pub(crate) record_count: u32,

    /// `HEDR` next object ID written into the synthetic header.
    pub(crate) next_object_id: u32,

    /// Header record form version.
    pub(crate) form_version: u16,

    /// Master filenames and declared sizes.
    pub(crate) masters: Vec<(String, u64)>,

    /// Optional `CNAM` author text.
    pub(crate) author: Option<String>,

    /// Optional `SNAM` description text.
    pub(crate) description: Option<String>,
}

/// Builds a `TES4` header record.
pub(crate) fn header(spec: HeaderSpec) -> Vec<u8> {
    let mut hed = Vec::new();
    hed.extend_from_slice(&spec.version.to_le_bytes());
    hed.extend_from_slice(&spec.record_count.to_le_bytes());
    hed.extend_from_slice(&spec.next_object_id.to_le_bytes());

    let mut data = sub(Signature::HEDR, &hed);

    for (master, size) in &spec.masters {
        data.extend_from_slice(&sub(Signature::MAST, &cstring(master)));
        data.extend_from_slice(&sub(Signature::DATA, &size.to_le_bytes()));
    }

    if let Some(author) = &spec.author {
        data.extend_from_slice(&sub(Signature::CNAM, &cstring(author)));
    }

    if let Some(description) = &spec.description {
        data.extend_from_slice(&sub(Signature::SNAM, &cstring(description)));
    }

    record(
        Signature::TES4,
        spec.flags,
        FormId::from_raw(0),
        spec.form_version,
        data,
    )
}

fn cstring(value: &str) -> Vec<u8> {
    let mut bytes = value.as_bytes().to_vec();
    bytes.push(0);

    bytes
}
