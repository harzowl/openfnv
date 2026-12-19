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
