//! Reader for the 0x67/0x68 BSA container.
//!
//! The archive is read once into an index of hashes and record metadata. File
//! bytes stay on disk and are read on demand.

mod archive;
mod header;
mod parse;

pub(crate) use archive::{ArchiveEntry, BsaArchive};
