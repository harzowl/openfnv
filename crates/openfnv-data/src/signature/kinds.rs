//! Record-kind helper behaviors and signatures shared with the main table.

use openfnv_formats_esm::Signature;

use super::RecordKind;

/// The talking-activator record signature.
pub(crate) const TACT: Signature = Signature::new(*b"TACT");

/// The terminal record signature.
pub(crate) const TERM: Signature = Signature::new(*b"TERM");

/// The placeable-water record signature.
pub(crate) const PWAT: Signature = Signature::new(*b"PWAT");

/// The tree record signature.
pub(crate) const TREE: Signature = Signature::new(*b"TREE");

/// Weapon mod item record signature.
pub(crate) const IMOD: Signature = Signature::new(*b"IMOD");

/// Caravan money item record signature.
pub(crate) const CMNY: Signature = Signature::new(*b"CMNY");

/// Caravan card item record signature.
pub(crate) const CCRD: Signature = Signature::new(*b"CCRD");

/// Light item record signature.
pub(crate) const LIGH: Signature = Signature::new(*b"LIGH");

/// Casino chip item record signature.
pub(crate) const CHIP: Signature = Signature::new(*b"CHIP");

/// Symmetric FaceGen shape-coordinate subrecord.
pub(crate) const FGGS: Signature = Signature::new(*b"FGGS");

/// Asymmetric FaceGen shape-coordinate subrecord.
pub(crate) const FGGA: Signature = Signature::new(*b"FGGA");

/// FaceGen texture-coordinate subrecord.
pub(crate) const FGTS: Signature = Signature::new(*b"FGTS");

/// NPC hair colour subrecord.
pub(crate) const HCLR: Signature = Signature::new(*b"HCLR");

impl RecordKind {
    /// Returns whether this kind is a placed reference (`REFR`, `ACHR` or `ACRE`).
    #[must_use]
    pub const fn is_reference(self) -> bool {
        matches!(
            self,
            Self::Reference | Self::ActorReference | Self::CreatureReference
        )
    }
}
