//! Reference map-marker payloads.

use super::fields::FieldSet;
use super::types::MapMarker;

/// Returns the reference's map marker, when it has one.
///
/// The `XMRK` header is empty; the marker fields follow it as sibling
/// subrecords in the same reference.
pub(super) fn reference(fields: &FieldSet<'_>) -> Option<MapMarker> {
    fields.first(super::super::signature::Signature::XMRK)?;

    Some(MapMarker {
        flags: fields
            .first(super::super::signature::Signature::FNAM)
            .and_then(|field| field.u8().ok())
            .unwrap_or(0),
        name: fields.string(super::super::signature::Signature::FULL),
        marker_type: fields
            .first(super::super::signature::Signature::TNAM)
            .and_then(|field| field.u16_at(0).ok())
            .unwrap_or(0),
    })
}
