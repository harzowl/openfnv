//! Terrain LOD view selection and request caching.

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_settings::Lod;
use openfnv_world::World;

use crate::settings::RenderSettings;
use crate::{GameAssets, SessionHost};

use super::objects::ObjectBlockRequest;
use super::settings::{DlodSettings, lod_worldspace};
use super::tree::{LodNodeKey, LodView};
use super::{TerrainLodRequest, TerrainLodService};

/// Player position bits captured for the terrain LOD selection key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SelectionPoint {
    /// Player position X bits.
    x_bits: u32,

    /// Player position Y bits.
    y_bits: u32,
}

impl SelectionPoint {
    /// Captures a player position as its component bits.
    fn new(position: openfnv_core::Position) -> Self {
        Self {
            x_bits: position.x.to_bits(),
            y_bits: position.y.to_bits(),
        }
    }
}

/// Loaded window grid context captured for the terrain LOD selection key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SelectionGrid {
    /// Loaded window centre grid X.
    cell_x: i32,

    /// Loaded window centre grid Y.
    cell_y: i32,

    /// Loaded window side in cells.
    grid_size: i32,
}

impl SelectionGrid {
    /// Builds the loaded window grid context.
    const fn new(cell_x: i32, cell_y: i32, grid_size: i32) -> Self {
        Self {
            cell_x,
            cell_y,
            grid_size,
        }
    }
}

/// Terrain LOD distance tuning bits captured for the selection key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SelectionDistances {
    /// Split-distance multiplier bits.
    split_bits: u32,

    /// Bits of `fTerrainLODMorphStart`, which scales parent radius where morphing starts.
    morph_start_bits: u32,

    /// Bits of `fTerrainLODMorphEnd`, which scales parent radius where morphing completes.
    morph_end_bits: u32,

    /// Distant-object load distance bits.
    block_load_bits: u32,

    /// Distant-object high-model threshold bits.
    block_low_bits: u32,
}

impl SelectionDistances {
    /// Captures the numeric LOD tuning values as bits.
    fn from_lod(lod: Lod) -> Self {
        Self {
            split_bits: lod.terrain.split_distance_multiplier.to_bits(),
            morph_start_bits: lod.terrain.morph_start_distance_multiplier.to_bits(),
            morph_end_bits: lod.terrain.morph_end_distance_multiplier.to_bits(),
            block_load_bits: lod.distances.block_load_distance.to_bits(),
            block_low_bits: lod.distances.block_load_distance_low.to_bits(),
        }
    }
}

/// Terrain LOD display flags captured for the selection key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SelectionDisplay {
    /// Whether terrain LOD land is displayed.
    display_lod_land: bool,

    /// Whether distant object blocks are displayed.
    display_lod_buildings: bool,

    /// Whether distant object blocks are enabled.
    use_distant_object_blocks: bool,
}

impl SelectionDisplay {
    /// Captures the LOD display and block toggles.
    const fn from_lod(lod: Lod) -> Self {
        Self {
            display_lod_land: lod.terrain.display_lod_land,
            display_lod_buildings: lod.terrain.display_lod_buildings,
            use_distant_object_blocks: lod.terrain.use_distant_object_blocks,
        }
    }
}

/// Cheap inputs that determine the selected terrain LOD nodes and blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LodSelectionKey {
    /// Root worldspace FormID.
    root_id: FormId,

    /// Player position bits.
    position: SelectionPoint,

    /// Loaded window grid context.
    grid: SelectionGrid,

    /// Terrain LOD distance tuning bits.
    distances: SelectionDistances,

    /// Terrain LOD display flags.
    display: SelectionDisplay,
}

/// Worldspace editor ID used for terrain LOD asset path building.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct WorldspaceName {
    /// Worldspace editor ID.
    name: String,
}

impl WorldspaceName {
    /// Builds a worldspace name from its editor ID.
    fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
        }
    }

    /// Returns whether the name is empty.
    fn is_empty(&self) -> bool {
        self.name.is_empty()
    }

    /// Returns the editor ID as a string slice.
    fn as_str(&self) -> &str {
        &self.name
    }

    /// Replaces the editor ID with a new name.
    fn set(&mut self, name: &str) {
        self.name.clear();
        self.name.push_str(name);
    }

    /// Consumes the owner and returns the owned editor ID.
    fn into_string(self) -> String {
        self.name
    }
}

/// Latest terrain LOD quadtree view and cached worldspace settings.
#[derive(Resource, Default)]
pub(crate) struct TerrainLodViewState {
    /// Worldspace owning the loaded LOD settings.
    worldspace: Option<FormId>,

    /// Worldspace editor ID for asset path building.
    worldspace_name: WorldspaceName,

    /// Parsed settings, or `None` when this worldspace has no LOD file.
    pub(super) settings: Option<DlodSettings>,

    /// View inputs used by the quadtree and material updates.
    pub(super) view: LodView,

    /// Selected leaf nodes for the current view.
    pub(super) nodes: Vec<LodNodeKey>,

    /// Selected distant-object blocks for the current view.
    blocks: Vec<ObjectBlockRequest>,

    /// Inputs that produced the current selection.
    selection_key: Option<LodSelectionKey>,
}

/// Selects and requests the retail LOD quadtree around the player.
pub(super) fn request_terrain_lod(
    host: Option<Res<SessionHost>>,
    assets: Option<Res<GameAssets>>,
    render_settings: Option<Res<RenderSettings>>,
    mut view_state: ResMut<TerrainLodViewState>,
    service: Option<ResMut<TerrainLodService>>,
) {
    let (grid_size, lod) = render_settings
        .as_deref()
        .map_or((5, Lod::default()), |settings| {
            (settings.cell_radius() * 2 + 1, *settings.lod())
        });
    let request = match (host, assets) {
        (Some(host), Some(assets)) => match host.session.as_ref().zip(host.pose()) {
            Some((session, pose)) => session.with_world(|world| {
                update_lod_view(
                    world,
                    &assets.source,
                    &mut view_state,
                    session.cell(),
                    pose.transform.position,
                    grid_size,
                    lod,
                )
            }),
            None => clear_lod_view(&mut view_state),
        },
        _ => clear_lod_view(&mut view_state),
    };

    if let (Some(request), Some(mut service)) = (request, service) {
        service.request(request);
    }
}

/// Resets the cached view and returns an empty request when it was non-empty.
fn clear_lod_view(state: &mut TerrainLodViewState) -> Option<TerrainLodRequest> {
    let had_view = state.worldspace.is_some()
        || !state.worldspace_name.is_empty()
        || !state.nodes.is_empty()
        || !state.blocks.is_empty()
        || state.selection_key.is_some();
    *state = TerrainLodViewState::default();

    had_view.then(TerrainLodRequest::default)
}

/// Exterior cell grid context for one root LOD worldspace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LodCellGrid {
    /// Current cell exterior grid X coordinate.
    cell_x: i32,

    /// Current cell exterior grid Y coordinate.
    cell_y: i32,
}

impl LodCellGrid {
    /// Builds the exterior cell grid context.
    const fn new(cell_x: i32, cell_y: i32) -> Self {
        Self { cell_x, cell_y }
    }
}

/// Worldspace editor ID and exterior grid context for one LOD cell.
#[derive(Debug, Clone, PartialEq, Eq)]
struct LodCellLocation {
    /// Worldspace editor ID used to build LOD asset paths.
    name: WorldspaceName,

    /// Current cell exterior grid coordinates.
    grid: LodCellGrid,
}

/// Root LOD worldspace identity and current exterior cell grid context.
struct LodCellContext {
    /// Root worldspace FormID used for cache and LOD settings identity.
    root_id: FormId,

    /// Worldspace editor ID and current cell exterior grid context.
    location: LodCellLocation,
}

/// Resolves the root LOD worldspace, its editor ID and the current cell.
fn lod_cell_context(world: &World, cell: openfnv_world::CellHandle) -> Option<LodCellContext> {
    let cell_data = world.cell(cell)?;
    let worldspace = cell_data.worldspace()?;
    let grid = cell_data.grid()?;
    let root = lod_worldspace(world, worldspace);
    let root_id = world.form_data(root).map(openfnv_world::Form::id)?;
    let name = world
        .worldspace_data(root)
        .and_then(|data| data.named.editor_id.clone())?;

    Some(LodCellContext {
        root_id,
        location: LodCellLocation {
            name: WorldspaceName::new(&name),
            grid: LodCellGrid::new(grid.x, grid.y),
        },
    })
}

/// Loads worldspace settings when the owning root worldspace changes.
fn load_lod_settings(
    state: &mut TerrainLodViewState,
    assets: &AssetSource,
    root_id: FormId,
    worldspace_name: &str,
) {
    if state.worldspace == Some(root_id) {
        return;
    }

    state.worldspace = Some(root_id);
    state.worldspace_name.set(worldspace_name);
    state.settings = DlodSettings::load(assets, worldspace_name);
}

/// Builds one LOD request when the view inputs changed since the last request.
fn update_lod_view(
    world: &World,
    assets: &AssetSource,
    state: &mut TerrainLodViewState,
    cell: openfnv_world::CellHandle,
    position: openfnv_core::Position,
    grid_size: i32,
    lod: Lod,
) -> Option<TerrainLodRequest> {
    let Some(context) = lod_cell_context(world, cell) else {
        return clear_lod_view(state);
    };
    let root_id = context.root_id;
    let name = context.location.name;
    let grid = context.location.grid;
    load_lod_settings(state, assets, root_id, name.as_str());

    let key = selection_key(root_id, position, grid.cell_x, grid.cell_y, grid_size, lod);

    if state.selection_key == Some(key) {
        return None;
    }

    if state.settings.is_none() {
        return clear_missing_settings(state, key);
    }

    let view = LodView {
        x: position.x,
        y: position.y,
        cell_x: grid.cell_x,
        cell_y: grid.cell_y,
        grid_size,
        split_distance_mult: lod.terrain.split_distance_multiplier,
        morph_start_distance_mult: lod.terrain.morph_start_distance_multiplier,
        morph_end_distance_mult: lod.terrain.morph_end_distance_multiplier,
    };

    select_lod_request(state, key, root_id, name.into_string(), view, &lod)
}

/// Builds the cheap key that determines quadtree selection.
fn selection_key(
    root_id: FormId,
    position: openfnv_core::Position,
    cell_x: i32,
    cell_y: i32,
    grid_size: i32,
    lod: Lod,
) -> LodSelectionKey {
    LodSelectionKey {
        root_id,
        position: SelectionPoint::new(position),
        grid: SelectionGrid::new(cell_x, cell_y, grid_size),
        distances: SelectionDistances::from_lod(lod),
        display: SelectionDisplay::from_lod(lod),
    }
}

/// Selects terrain leaf nodes unless terrain LOD display is disabled.
fn selected_nodes(settings: &DlodSettings, view: LodView, lod: &Lod) -> Vec<LodNodeKey> {
    if lod.terrain.display_lod_land {
        settings.select_nodes(view)
    } else {
        Vec::new()
    }
}

/// Clears the selection when a worldspace has no LOD settings file.
///
/// Keeps the loaded root and records the current input key so an exterior
/// worldspace without settings does not reload its file or clear on every frame.
fn clear_missing_settings(
    state: &mut TerrainLodViewState,
    key: LodSelectionKey,
) -> Option<TerrainLodRequest> {
    let had_selection = !state.nodes.is_empty() || !state.blocks.is_empty();
    state.nodes.clear();
    state.blocks.clear();
    state.selection_key = Some(key);

    had_selection.then(TerrainLodRequest::default)
}

/// Compares block selections regardless of nearest-first ordering.
fn same_blocks(
    left: &[super::objects::ObjectBlockRequest],
    right: &[super::objects::ObjectBlockRequest],
) -> bool {
    if left.len() != right.len() {
        return false;
    }

    let mut left = left.to_vec();
    let mut right = right.to_vec();
    left.sort_by_key(|block| (block.node, block.detail));
    right.sort_by_key(|block| (block.node, block.detail));

    left == right
}

/// Selects nodes and blocks for a changed view and stores them as current state.
///
/// Returns `None` when the selected nodes and blocks are unchanged, so moving
/// within one selection cell does not cancel and rebuild the worker window.
fn select_lod_request(
    state: &mut TerrainLodViewState,
    key: LodSelectionKey,
    root_id: FormId,
    worldspace_name: String,
    view: LodView,
    lod: &Lod,
) -> Option<TerrainLodRequest> {
    let settings = state.settings.as_ref()?;
    let nodes = selected_nodes(settings, view, lod);
    let blocks = settings.select_object_blocks(lod, view.x, view.y);
    let same_selection = state
        .selection_key
        .is_some_and(|previous| previous.root_id == root_id)
        && state.nodes == nodes
        && same_blocks(&state.blocks, &blocks);
    state.view = view;
    state.selection_key = Some(key);

    if same_selection {
        return None;
    }

    state.nodes = nodes.clone();
    state.blocks = blocks.clone();

    Some(TerrainLodRequest {
        worldspace: Some(root_id),
        worldspace_name,
        nodes,
        blocks,
    })
}

#[cfg(test)]
mod tests;
