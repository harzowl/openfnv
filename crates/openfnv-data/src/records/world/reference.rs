//! Placed reference placement data and links.

use std::ops::{Deref, DerefMut};

use openfnv_core::{FormId, Position, Radians, TransformMatrix};
use openfnv_formats_esm::RecordFlags;

use crate::bytes::{f32_value, i32_value, text, uni32_value};
use crate::error::{DataError, Result};
use crate::rotation::Rotation;
use crate::signature::{DATA, EDID, NAME, ONAM, XESP, XLKR, XLOC, XOWN, XRNK, XSCL, XSRF, XTEL};
use crate::transform::Transform;

/// Scale, enable state, render flags, default-open state and ownership rank
/// attached to one placed reference.
#[derive(Debug, Clone, PartialEq)]
pub struct ReferenceMetadata {
    /// Uniform scale from `XSCL`, or `1.0` when absent.
    pub scale: f32,

    /// Whether the record header marks the reference initially disabled.
    pub initially_disabled: bool,

    /// Raw special render flags from `XSRF`, defaulting to zero.
    pub special_render_flags: u32,

    /// Whether `ONAM` marks the reference as open by default.
    pub open_by_default: bool,

    /// Required faction rank from `XRNK`, defaulting to zero.
    pub faction_rank: i32,
}

impl Default for ReferenceMetadata {
    fn default() -> Self {
        Self {
            scale: 1.0,
            initially_disabled: false,
            special_render_flags: 0,
            open_by_default: false,
            faction_rank: 0,
        }
    }
}

impl ReferenceMetadata {
    /// Returns whether `XSRF` marks the reference as a region imposter.
    #[must_use]
    pub const fn is_imposter(&self) -> bool {
        self.special_render_flags & SPECIAL_RENDER_IMPOSTER != 0
    }
}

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

    /// Scale, enable state, render flags, default-open state and faction rank.
    pub metadata: ReferenceMetadata,

    /// Enable-state parent from `XESP`.
    pub enable_parent: Option<EnableParent>,

    /// Load-door link from `XTEL`.
    pub teleport: Option<Teleport>,

    /// Linked reference form from `XLKR`, when present.
    pub linked_ref: Option<FormId>,

    /// Lock configuration from `XLOC`, when present.
    pub lock: Option<LockData>,

    /// Owner form from `XOWN`, when present.
    pub owner: Option<FormId>,
}

impl Deref for Reference {
    type Target = ReferenceMetadata;

    fn deref(&self) -> &Self::Target {
        &self.metadata
    }
}

impl DerefMut for Reference {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.metadata
    }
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
            metadata: ReferenceMetadata::default(),
            enable_parent: None,
            teleport: None,
            linked_ref: None,
            lock: None,
            owner: None,
        }
    }
}

/// `XSRF` bit marking a region-imposter reference.
const SPECIAL_RENDER_IMPOSTER: u32 = 0x0000_0002;

/// Enable-state inversion attached to one `XESP` parent link.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EnableParentState {
    /// When set, the reference is enabled while its parent is disabled.
    pub opposite: bool,
}

/// An `XESP` enable-state parent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnableParent {
    /// Reference whose enabled state this reference follows.
    pub parent: FormId,

    /// Enable-state inversion for the parent relationship.
    pub state: EnableParentState,
}

impl Deref for EnableParent {
    type Target = EnableParentState;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl DerefMut for EnableParent {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.state
    }
}

/// A load-door destination from `XTEL`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Teleport {
    /// Linked reference in the destination cell.
    pub door: FormId,

    /// Destination position and rotation.
    pub transform: Transform,
}

/// Bytes needed from an `XESP` data: form ID and flags byte.
///
/// Retail records store eight bytes, with the last three as padding.
const ENABLE_PARENT_BYTES: usize = 5;

/// `XESP` flag bit that inverts the parent's enabled state.
const ENABLE_PARENT_OPPOSITE: u8 = 0x01;

#[bon::bon]
impl Reference {
    /// Builds the column-vector world transform of this placed reference.
    ///
    /// Angles are radians. Scale is uniform and is applied before translation.
    #[must_use]
    pub fn world_transform(&self) -> TransformMatrix {
        self.transform.pose_matrix(self.scale)
    }

    /// Decodes a placed-reference subrecord stream and its record-header flags.
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn decode<'a>(
        flags: RecordFlags,
        fields: impl IntoIterator<Item = crate::RecordField<'a>>,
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

        for crate::RecordField { signature, data } in fields {
            match signature {
                EDID => editor_id = Some(text(signature, data)?),
                NAME => base = Some(FormId::from_raw(uni32_value(signature, data)?)),
                DATA => pose = Some(Transform::decode(signature, data)?),
                XSCL => scale = f32_value(signature, data)?,
                XSRF => special_render_flags = uni32_value(signature, data)?,
                XESP => {
                    if data.len() < ENABLE_PARENT_BYTES {
                        return Err(DataError::wrong_size(
                            signature,
                            data.len(),
                            ENABLE_PARENT_BYTES,
                        ));
                    }

                    enable_parent = Some(EnableParent {
                        parent: FormId::from_raw(uni32_value(signature, &data[..4])?),
                        state: EnableParentState {
                            opposite: data[4] & ENABLE_PARENT_OPPOSITE != 0,
                        },
                    });
                }
                XLKR => linked_ref = Some(FormId::from_raw(uni32_value(signature, data)?)),
                ONAM => open_by_default = true,
                XOWN => {
                    let raw = uni32_value(signature, data)?;
                    owner = (raw != 0).then(|| FormId::from_raw(raw));
                }
                XRNK => faction_rank = i32_value(signature, data)?,
                XLOC => {
                    if data.len() < 9 {
                        return Err(DataError::wrong_size(signature, data.len(), 9));
                    }

                    let key = uni32_value(signature, &data[4..8])?;
                    let broken = if data.len() >= 16 {
                        uni32_value(signature, &data[12..16])?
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
                        return Err(DataError::wrong_size(signature, data.len(), 32));
                    }

                    teleport = Some(Teleport {
                        door: FormId::from_raw(uni32_value(signature, &data[..4])?),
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
            metadata: ReferenceMetadata {
                scale,
                initially_disabled: flags.is_initially_disabled(),
                special_render_flags,
                open_by_default,
                faction_rank,
            },
            enable_parent,
            teleport,
            linked_ref,
            lock,
            owner,
        })
    }

    /// Returns whether `XSRF` marks this reference as a region imposter.
    #[must_use]
    pub const fn is_imposter(&self) -> bool {
        self.metadata.is_imposter()
    }
}
