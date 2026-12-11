//! A cell selected from the plugin tree.

use openfnv_formats::FormId;

use super::target::CellSpace;

/// A cell selected from the plugin tree.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct LocatedCell {
    /// The cell's file-local FormID.
    pub(crate) form_id: FormId,

    /// The cell editor ID, when present.
    pub(crate) editor_id: Option<String>,

    /// The cell's exterior grid coordinate or interior space.
    pub(crate) space: CellSpace,

    /// Whether the cell's `DATA` flags mark it as having water.
    pub(crate) has_water: bool,

    /// The cell's `XCLW` water height.
    pub(crate) water_height: Option<f32>,

    /// The cell's `XCWT` water type.
    pub(crate) water_type: Option<FormId>,

    /// The cell's `XEZN` encounter zone.
    pub(crate) encounter_zone: Option<FormId>,

    /// The `XCLC` force-hide flags, one bit per terrain quadrant.
    pub(crate) hidden_quadrants: u32,
}
