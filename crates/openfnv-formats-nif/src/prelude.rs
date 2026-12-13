//! Internal imports shared by the typed block modules.

pub(crate) use crate::cursor::Cursor;
pub(crate) use crate::error::{NifError, Result};
pub(crate) use crate::nif::{Block, Nif, decode_text};
pub(crate) use crate::object::Object;
pub(crate) use crate::refs::{optional_ref, read_object_net, read_vector, required_ref};
