//! Record and subrecord signatures for dialogue, messages and quest scripts.

use super::Signature;

/// Builds a four-character signature from its on-disk tag bytes.
pub(crate) const fn record_signature(first: u8, second: u8, third: u8, fourth: u8) -> Signature {
    Signature::new(first, second, third, fourth)
}

/// Dialogue topic record signature.
pub(crate) const DIAL: Signature = record_signature(b'D', b'I', b'A', b'L');

/// Dialogue response record signature.
pub(crate) const INFO: Signature = record_signature(b'I', b'N', b'F', b'O');

/// Message box record signature.
pub(crate) const MESG: Signature = record_signature(b'M', b'E', b'S', b'G');

/// Dialogue response text or race body-model marker subrecord.
pub(crate) const NAM1: Signature = record_signature(b'N', b'A', b'M', b'1');

/// Dialogue response emotion data subrecord.
pub(crate) const TRDT: Signature = record_signature(b'T', b'R', b'D', b'T');

/// Dialogue topic quest owner subrecord.
pub(crate) const QSTI: Signature = record_signature(b'Q', b'S', b'T', b'I');

/// Dialogue follow-up topic or message button subrecord.
pub(crate) const NEXT: Signature = record_signature(b'N', b'E', b'X', b'T');

/// Dialogue topic-choice link subrecord.
pub(crate) const TCLT: Signature = record_signature(b'T', b'C', b'L', b'T');

/// Dialogue follow-up info link subrecord.
pub(crate) const TCFU: Signature = record_signature(b'T', b'C', b'F', b'U');

/// Record condition subrecord.
pub(crate) const CTDA: Signature = record_signature(b'C', b'T', b'D', b'A');

/// Message body text subrecord.
pub(crate) const DESC: Signature = record_signature(b'D', b'E', b'S', b'C');

/// Message button text subrecord.
pub(crate) const ITXT: Signature = record_signature(b'I', b'T', b'X', b'T');

/// Quest stage index subrecord.
pub(crate) const INDX: Signature = record_signature(b'I', b'N', b'D', b'X');

/// Quest stage header subrecord.
pub(crate) const QSDT: Signature = record_signature(b'Q', b'S', b'D', b'T');

/// Quest objective header subrecord.
pub(crate) const QOBJ: Signature = record_signature(b'Q', b'O', b'B', b'J');

/// Quest objective display text subrecord.
pub(crate) const NNAM: Signature = record_signature(b'N', b'N', b'A', b'M');

/// Quest objective target subrecord.
pub(crate) const QSTA: Signature = record_signature(b'Q', b'S', b'T', b'A');
