//! Image-space base and modifier records.

pub(crate) mod parameter_data;
mod record;

pub(crate) use record::fixed_parameter_data;
pub use record::{
    ImageSpace, ImageSpaceColorKey, ImageSpaceColumn, ImageSpaceFloatKey, ImageSpaceKeyTime,
    ImageSpaceModifier, ImageSpaceTrackRow,
};
