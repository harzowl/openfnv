//! Record and subrecord signatures for dialogue, messages and quest scripts.

use super::Signature;

/// Dialogue topic record signature.
pub(crate) const DIAL: Signature = Signature::new(*b"DIAL");

/// Dialogue response record signature.
pub(crate) const INFO: Signature = Signature::new(*b"INFO");

/// Message box record signature.
pub(crate) const MESG: Signature = Signature::new(*b"MESG");

/// Dialogue response text subrecord.
pub(crate) const NAM1: Signature = Signature::new(*b"NAM1");

/// Dialogue response emotion data subrecord.
pub(crate) const TRDT: Signature = Signature::new(*b"TRDT");

/// Dialogue topic quest owner subrecord.
pub(crate) const QSTI: Signature = Signature::new(*b"QSTI");

/// Dialogue follow-up topic or message button subrecord.
pub(crate) const NEXT: Signature = Signature::new(*b"NEXT");

/// Dialogue topic-choice link subrecord.
pub(crate) const TCLT: Signature = Signature::new(*b"TCLT");

/// Dialogue follow-up info link subrecord.
pub(crate) const TCFU: Signature = Signature::new(*b"TCFU");

/// Record condition subrecord.
pub(crate) const CTDA: Signature = Signature::new(*b"CTDA");

/// Message body text subrecord.
pub(crate) const DESC: Signature = Signature::new(*b"DESC");

/// Message button text subrecord.
pub(crate) const ITXT: Signature = Signature::new(*b"ITXT");

/// Quest stage index subrecord.
pub(crate) const INDX: Signature = Signature::new(*b"INDX");

/// Quest stage header subrecord.
pub(crate) const QSDT: Signature = Signature::new(*b"QSDT");

/// Quest objective header subrecord.
pub(crate) const QOBJ: Signature = Signature::new(*b"QOBJ");

/// Quest objective display text subrecord.
pub(crate) const NNAM: Signature = Signature::new(*b"NNAM");

/// Quest objective target subrecord.
pub(crate) const QSTA: Signature = Signature::new(*b"QSTA");

/// Actor idle animation record signature.
pub(crate) const IDLE: Signature = Signature::new(*b"IDLE");

/// AI package record signature.
pub(crate) const PACK: Signature = Signature::new(*b"PACK");

/// Package header subrecord.
pub(crate) const PKDT: Signature = Signature::new(*b"PKDT");

/// Package location subrecord.
pub(crate) const PLDT: Signature = Signature::new(*b"PLDT");

/// Package schedule subrecord.
pub(crate) const PSDT: Signature = Signature::new(*b"PSDT");

/// Package target subrecord.
pub(crate) const PTDT: Signature = Signature::new(*b"PTDT");

/// Package procedure data subrecord.
pub(crate) const PKDD: Signature = Signature::new(*b"PKDD");

/// Package idle flags subrecord.
pub(crate) const IDLF: Signature = Signature::new(*b"IDLF");

/// Package idle count subrecord.
pub(crate) const IDLC: Signature = Signature::new(*b"IDLC");

/// Package idle timer subrecord.
pub(crate) const IDLT: Signature = Signature::new(*b"IDLT");

/// Package idle animation list subrecord.
pub(crate) const IDLA: Signature = Signature::new(*b"IDLA");

/// Actor default package list entry subrecord.
pub(crate) const PKID: Signature = Signature::new(*b"PKID");

/// Third model collection path subrecord used for armor female biped models.
pub(crate) const MOD3: Signature = Signature::new(*b"MOD3");

/// Furniture base record signature.
pub(crate) const FURN: Signature = Signature::new(*b"FURN");
