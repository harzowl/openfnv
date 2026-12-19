//! Placed reference placement data and links.

use openfnv_core::FormId;
use openfnv_formats_esm::{RecordFlags, Signature};

use super::bounds::ReferencePrimitive;
use crate::bytes::{f32_value, i32_value, text, transform, u32_value};
use crate::error::{DataError, Result};
use crate::rotation::Rotation;
use crate::signature::{
    DATA, EDID, NAME, ONAM, XESP, XLKR, XLOC, XOWN, XPRM, XRNK, XSCL, XSRF, XTEL,
};
use crate::transform::Transform;
use openfnv_core::{Position, Radians};

/// A placed reference (`REFR`, `ACHR` or `ACRE`): base form, world pose, enable state and optional teleport link.
#[derive(Debug, Clone, PartialEq)]
pub struct Reference {
    /// Editor ID from `EDID`.
    pub editor_id: Option<String>,

    /// Form referenced by `NAME`.
    ///
    /// The placed reference inherits its model, collision and behavior from
    /// this form.
    pub base: FormId,

    /// World position and rotation from `DATA`.
    pub transform: Transform,

    /// Uniform scale from `XSCL`, or `1.0` when absent.
    pub scale: f32,

    /// Whether the record header marks the reference initially disabled.
    pub initially_disabled: bool,

    /// Enable-state parent from `XESP`.
    pub enable_parent: Option<EnableParent>,

    /// Load-door link from `XTEL`.
    pub teleport: Option<Teleport>,

    /// Raw special render flags from `XSRF`, defaulting to zero.
    pub special_render_flags: u32,

    /// Linked reference form from `XLKR`, when present.
    pub linked_ref: Option<FormId>,

    /// Whether `ONAM` marks the reference as open by default.
    pub open_by_default: bool,

    /// Lock configuration from `XLOC`, when present.
    pub lock: Option<LockData>,

    /// Owner form from `XOWN`, when present.
    pub owner: Option<FormId>,

    /// Required faction rank from `XRNK`, defaulting to zero.
    pub faction_rank: i32,

    /// Collision primitive bounds from `XPRM`, when present.
    pub primitive: Option<ReferencePrimitive>,
}

/// Lock level, key form and initial lock flag from `XLOC`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LockData {
    /// Lock difficulty level byte from the record.
    pub level: u8,

    /// Key form from `XLOC`, when non-zero.
    pub key: Option<FormId>,

    /// Whether the lock starts locked.
    pub locked: bool,

    /// Raw broken-lock progress word from `XLOC`; nonzero marks a broken lock.
    pub broken_stage: u32,
}

impl Default for Reference {
    fn default() -> Self {
        Self {
            editor_id: None,
            base: FormId::from_raw(0),
            transform: Transform::default(),
            scale: 1.0,
            initially_disabled: false,
            enable_parent: None,
            teleport: None,
            special_render_flags: 0,
            linked_ref: None,
            open_by_default: false,
            lock: None,
            owner: None,
            faction_rank: 0,
            primitive: None,
        }
    }
}

/// `XSRF` bit marking a region-imposter reference.
const SPECIAL_RENDER_IMPOSTER: u32 = 0x0000_0002;

/// An `XESP` enable-state parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnableParent {
    /// Reference whose enabled state this reference follows.
    pub parent: FormId,

    /// When set, the reference is enabled while its parent is disabled.
    pub opposite: bool,
}

/// A load-door destination from `XTEL`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Teleport {
    /// Linked reference in the destination cell.
    pub door: FormId,

    /// Destination position and rotation.
    pub transform: Transform,
}

/// Bytes needed from an `XESP` payload: form ID and flags byte.
///
/// Retail records store eight bytes, with the last three as padding.
const ENABLE_PARENT_BYTES: usize = 5;

/// `XESP` flag bit that inverts the parent's enabled state.
const ENABLE_PARENT_OPPOSITE: u8 = 0x01;

impl Reference {
    /// Decodes a placed-reference subrecord stream and its record-header flags.
    pub fn decode<'a>(
        flags: RecordFlags,
        fields: impl IntoIterator<Item = (Signature, &'a [u8])>,
    ) -> Result<Self> {
        let mut editor_id = None;
        let mut base = None;
        let mut pose = None;
        let mut scale = 1.0;
        let mut enable_parent = None;
        let mut teleport = None;
        let mut special_render_flags = 0;
        let mut linked_ref = None;
        let mut open_by_default = false;
        let mut lock = None;
        let mut owner = None;
        let mut faction_rank = 0;
        let mut primitive = None;

        for (signature, data) in fields {
            match signature {
                EDID => editor_id = Some(text(signature, data)?),
                NAME => base = Some(FormId::from_raw(u32_value(signature, data)?)),
                DATA => {
                    let values = transform(signature, data)?;
                    pose = Some(Transform::new(
                        Position::new(values[0], values[1], values[2]),
                        Rotation::new(
                            Radians::new(values[3]),
                            Radians::new(values[4]),
                            Radians::new(values[5]),
                        ),
                    ));
                }
                XSCL => scale = f32_value(signature, data)?,
                XPRM => primitive = Some(ReferencePrimitive::decode(signature, data)?),
                XSRF => special_render_flags = u32_value(signature, data)?,
                XESP => {
                    if data.len() < ENABLE_PARENT_BYTES {
                        return Err(DataError::WrongSize {
                            signature,
                            size: data.len(),
                            expected: ENABLE_PARENT_BYTES,
                        });
                    }

                    enable_parent = Some(EnableParent {
                        parent: FormId::from_raw(u32_value(signature, &data[..4])?),
                        opposite: data[4] & ENABLE_PARENT_OPPOSITE != 0,
                    });
                }
                XLKR => linked_ref = Some(FormId::from_raw(u32_value(signature, data)?)),
                ONAM => open_by_default = true,
                XOWN => {
                    let raw = u32_value(signature, data)?;
                    owner = (raw != 0).then(|| FormId::from_raw(raw));
                }
                XRNK => faction_rank = i32_value(signature, data)?,
                XLOC => {
                    if data.len() < 9 {
                        return Err(DataError::WrongSize {
                            signature,
                            size: data.len(),
                            expected: 9,
                        });
                    }

                    let key = u32_value(signature, &data[4..8])?;
                    let broken = if data.len() >= 16 {
                        u32_value(signature, &data[12..16])?
                    } else {
                        0
                    };
                    lock = Some(LockData {
                        level: data[0],
                        key: (key != 0).then(|| FormId::from_raw(key)),
                        locked: data[8] & 0x01 != 0,
                        broken_stage: broken,
                    });
                }
                XTEL => {
                    if data.len() < 32 {
                        return Err(DataError::WrongSize {
                            signature,
                            size: data.len(),
                            expected: 32,
                        });
                    }

                    teleport = Some(Teleport {
                        door: FormId::from_raw(u32_value(signature, &data[..4])?),
                        transform: Transform::new(
                            Position::new(
                                f32_value(signature, &data[4..8])?,
                                f32_value(signature, &data[8..12])?,
                                f32_value(signature, &data[12..16])?,
                            ),
                            Rotation::new(
                                Radians::new(f32_value(signature, &data[16..20])?),
                                Radians::new(f32_value(signature, &data[20..24])?),
                                Radians::new(f32_value(signature, &data[24..28])?),
                            ),
                        ),
                    });
                }
                _ => {}
            }
        }

        Ok(Self {
            editor_id,
            base: base.ok_or(DataError::MissingBase)?,
            transform: pose.ok_or(DataError::MissingTransform)?,
            scale,
            initially_disabled: flags.is_initially_disabled(),
            enable_parent,
            teleport,
            special_render_flags,
            linked_ref,
            open_by_default,
            lock,
            owner,
            faction_rank,
            primitive,
        })
    }

    /// Returns whether `XSRF` marks this reference as a region imposter.
    #[must_use]
    pub const fn is_imposter(&self) -> bool {
        self.special_render_flags & SPECIAL_RENDER_IMPOSTER != 0
    }
}
