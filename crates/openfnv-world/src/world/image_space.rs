//! Cell and worldspace base image-space resolution.

use openfnv_core::FormId;
use openfnv_data::ImageSpace;

use crate::cell::CellHandle;
use crate::form::FormHandle;
use crate::world::World;

/// Interior fallback image space form from the retail data handler.
const DEFAULT_INTERIOR_IMAGE_SPACE: u32 = 0x160;

/// Exterior fallback image space form from the retail data handler.
const DEFAULT_EXTERIOR_IMAGE_SPACE: u32 = 0x161;

/// Parent worldspace inheritance bit for image spaces.
const PARENT_IMAGE_SPACE_FLAG: u16 = 1 << 5;

impl World {
    /// Returns the base image space used for a cell.
    ///
    /// A cell's own `XCIM` wins. Exterior cells then walk their worldspace
    /// and parent worldspaces for `INAM`, inherited when parent flag 5 is
    /// set. The default interior or exterior image space is the final
    /// fallback.
    #[must_use]
    pub fn usable_image_space(&self, cell: CellHandle) -> Option<&ImageSpace> {
        let cell = self.cells.get(cell)?;

        if let Some(space) = cell
            .data()
            .image_space
            .and_then(|id| self.image_space_form(id))
        {
            return Some(space);
        }

        if let Some(worldspace) = cell.worldspace() {
            if let Some(space) = self.worldspace_image_space(worldspace) {
                return Some(space);
            }

            return self.default_image_space(DEFAULT_EXTERIOR_IMAGE_SPACE);
        }

        let fake_exterior = cell.data().named.flags & 0x80 != 0;

        if !fake_exterior
            && let Some(space) = self.default_image_space(DEFAULT_INTERIOR_IMAGE_SPACE)
        {
            return Some(space);
        }

        self.default_image_space(DEFAULT_EXTERIOR_IMAGE_SPACE)
    }

    /// Resolves a worldspace's `INAM` through parents that inherit it.
    fn worldspace_image_space(&self, mut form: FormHandle) -> Option<&ImageSpace> {
        loop {
            let worldspace = self.worldspace_data(form)?;

            if let Some(space) = worldspace
                .image_space
                .and_then(|id| self.image_space_form(id))
            {
                return Some(space);
            }

            if worldspace.parent_use_flags & PARENT_IMAGE_SPACE_FLAG == 0 {
                return None;
            }

            let parent = worldspace.parent?;
            form = self.form(parent)?;
        }
    }

    /// Returns the loaded image space for a FormID.
    fn image_space_form(&self, id: FormId) -> Option<&ImageSpace> {
        let form = self.form(id)?;

        self.image_space_data(form)
    }

    /// Returns a default image space form by its raw FormID.
    fn default_image_space(&self, id: u32) -> Option<&ImageSpace> {
        self.image_space_form(FormId::from_raw(id))
    }
}
