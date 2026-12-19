//! Record-kind helper behaviors.

use super::RecordKind;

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
