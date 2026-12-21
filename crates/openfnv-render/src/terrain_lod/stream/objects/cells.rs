//! Loaded-cell masking for distant-object LOD segments.

use std::collections::HashSet;

use openfnv_core::FormId;

use crate::SessionHost;
use crate::terrain_lod::objects::CellCoordinate;

impl CellCoordinate {
    /// Collects the grid cells whose distant-object LOD segments are hidden.
    ///
    /// Only cells whose full-detail scene chunk is currently visible are masked.
    /// Masking the whole loaded window before those chunks have spawned makes
    /// distant objects vanish during movement or boundary crossings; the scene
    /// stream promotes finished chunks as they spawn and hides leaving chunks when
    /// their replacement window is complete, so masking the visible cells keeps
    /// the hand-over free of both holes and overlapping geometry.
    pub(super) fn loaded(
        host: Option<&SessionHost>,
        scene: Option<&crate::scene::stream::SceneStream>,
    ) -> Option<HashSet<Self>> {
        let session = host?.session.as_ref()?;
        let scene = scene?;
        let forms: Vec<FormId> = scene.visible_cell_forms().collect();
        let mut cells = HashSet::new();

        session.with_world(|world| {
            for grid in forms.iter().filter_map(|form| cell_grid(world, *form)) {
                cells.insert(grid);
            }
        });

        Some(cells)
    }
}

/// Resolves one cell form to its exterior grid coordinate.
fn cell_grid(world: &openfnv_world::World, form: FormId) -> Option<CellCoordinate> {
    let grid = world
        .cell_by_id(form)
        .and_then(|cell| world.cell(cell))
        .and_then(openfnv_world::Cell::grid)?;

    Some(CellCoordinate::new(grid.x, grid.y))
}
