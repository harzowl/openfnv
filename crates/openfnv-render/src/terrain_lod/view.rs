//! Terrain LOD view selection and request caching.

use bevy::prelude::*;
use openfnv_assets::AssetSource;
use openfnv_core::FormId;
use openfnv_settings::Lod;
use openfnv_world::World;

use crate::settings::RenderSettings;
use crate::{GameAssets, SessionHost};

use super::objects::{ObjectBlockRequest, select_object_blocks};
use super::settings::{DlodSettings, lod_worldspace};
use super::tree::{LodNodeKey, LodView, select_nodes};
use super::{TerrainLodRequest, TerrainLodService};

/// Cheap inputs that determine the selected terrain LOD nodes and blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct LodSelectionKey {
    /// Root worldspace FormID.
    root_id: FormId,

    /// Player position X bits.
    x_bits: u32,

    /// Player position Y bits.
    y_bits: u32,

    /// Loaded window centre grid X.
    cell_x: i32,

    /// Loaded window centre grid Y.
    cell_y: i32,

    /// Loaded window side in cells.
    grid_size: i32,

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

    /// Whether terrain LOD land is displayed.
    display_lod_land: bool,

    /// Whether distant object blocks are displayed.
    display_lod_buildings: bool,

    /// Whether distant object blocks are enabled.
    use_distant_object_blocks: bool,
}

/// Latest terrain LOD quadtree view and cached worldspace settings.
#[derive(Resource, Default)]
pub(crate) struct TerrainLodViewState {
    /// Worldspace owning the loaded LOD settings.
    worldspace: Option<FormId>,

    /// Worldspace editor ID for asset path building.
    worldspace_name: String,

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

/// Root LOD worldspace identity and current exterior cell grid context.
struct LodCellContext {
    /// Root worldspace FormID used for cache and LOD settings identity.
    root_id: FormId,

    /// Worldspace editor ID used to build LOD asset paths.
    worldspace_name: String,

    /// Current cell exterior grid X coordinate.
    cell_x: i32,

    /// Current cell exterior grid Y coordinate.
    cell_y: i32,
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
        worldspace_name: name,
        cell_x: grid.x,
        cell_y: grid.y,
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
    state.worldspace_name = worldspace_name.to_string();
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
    let worldspace_name = context.worldspace_name;
    load_lod_settings(state, assets, root_id, &worldspace_name);

    let key = selection_key(
        root_id,
        position,
        context.cell_x,
        context.cell_y,
        grid_size,
        lod,
    );

    if state.selection_key == Some(key) {
        return None;
    }

    if state.settings.is_none() {
        return clear_missing_settings(state, key);
    }

    let view = LodView {
        x: position.x,
        y: position.y,
        cell_x: context.cell_x,
        cell_y: context.cell_y,
        grid_size,
        split_distance_mult: lod.split_distance_multiplier,
        morph_start_distance_mult: lod.morph_start_distance_multiplier,
        morph_end_distance_mult: lod.morph_end_distance_multiplier,
    };

    select_lod_request(state, key, root_id, worldspace_name, view, &lod)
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
        x_bits: position.x.to_bits(),
        y_bits: position.y.to_bits(),
        cell_x,
        cell_y,
        grid_size,
        split_bits: lod.split_distance_multiplier.to_bits(),
        morph_start_bits: lod.morph_start_distance_multiplier.to_bits(),
        morph_end_bits: lod.morph_end_distance_multiplier.to_bits(),
        block_load_bits: lod.block_load_distance.to_bits(),
        block_low_bits: lod.block_load_distance_low.to_bits(),
        display_lod_land: lod.display_lod_land,
        display_lod_buildings: lod.display_lod_buildings,
        use_distant_object_blocks: lod.use_distant_object_blocks,
    }
}

/// Selects terrain leaf nodes unless terrain LOD display is disabled.
fn selected_nodes(settings: &DlodSettings, view: LodView, lod: &Lod) -> Vec<LodNodeKey> {
    if lod.display_lod_land {
        select_nodes(settings, view)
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
    left.sort_by_key(|block| (block.node, block.high));
    right.sort_by_key(|block| (block.node, block.high));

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
    let blocks = select_object_blocks(settings, lod, view.x, view.y);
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
mod tests {
    use super::*;
    use crate::terrain_lod::objects::ObjectBlockRequest;
    use crate::terrain_lod::tree::LodNodeKey;

    /// Builds one object block selection request.
    fn block(x: i16, high: bool) -> ObjectBlockRequest {
        ObjectBlockRequest {
            node: LodNodeKey { level: 4, x, y: 0 },
            high,
        }
    }

    #[test]
    fn same_blocks_ignores_nearest_first_reordering() {
        let left = [block(0, false), block(4, true)];
        let right = [block(4, true), block(0, false)];

        assert!(same_blocks(&left, &right));
        assert!(!same_blocks(&left, &[block(0, false)]));
        assert!(!same_blocks(&left, &[block(0, true), block(4, true)]));
    }

    #[test]
    fn lod_display_toggles_change_the_selection_inputs() {
        let lod = Lod::default();
        let settings = crate::terrain_lod::tests::wasteland_settings();
        let view = crate::terrain_lod::tests::goodsprings_view();
        let key = |lod| {
            selection_key(
                FormId::from_raw(0x800),
                openfnv_core::Position::new(view.x, view.y, 0.0),
                view.cell_x,
                view.cell_y,
                view.grid_size,
                lod,
            )
        };
        let base = key(lod);

        assert_eq!(
            selected_nodes(&settings, view, &lod),
            select_nodes(&settings, view)
        );

        let hidden = Lod {
            display_lod_land: false,
            ..lod
        };
        assert!(selected_nodes(&settings, view, &hidden).is_empty());

        for changed in [
            hidden,
            Lod {
                display_lod_buildings: false,
                ..lod
            },
            Lod {
                use_distant_object_blocks: false,
                ..lod
            },
        ] {
            assert_ne!(base, key(changed));
        }
    }
}
