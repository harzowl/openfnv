//! Static model selection, conversion, and collision.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use bevy::prelude::*;
use openfnv_engine::{ColliderHandle, spawn_converted_nif};
use openfnv_formats::FormId;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::{Container, Creature, Reference};
use openfnv_formats::nif::NifFile;
use tracing::warn;

use super::super::query;
use super::super::static_models::{
    PlacedItem, PlacedModel, reference_actor, reference_container, reference_item, reference_models,
};
use super::super::target::CellCoord;
use super::anchor::{SpawnedItem, spawn_reference_anchors};
use super::bounds::{converted_bounds, merge_bounds};
use super::{AssetWorld, CellOutput, LoadSources};
use crate::highlight::ReferenceModel;
use crate::raycast::InteractionBounds;

/// Parsed NIF files reused by every placed instance of the same model.
#[derive(Resource, Default)]
pub(super) struct NifCache {
    files: HashMap<AssetPath, Arc<NifFile>>,
}

impl NifCache {
    /// Returns an open NIF, parsing it the first time this path is requested.
    #[tracing::instrument(level = "debug", skip_all, fields(model = %model.path))]
    pub(super) fn open_model(
        &mut self,
        source: &AssetSource,
        model: &PlacedModel,
    ) -> Option<(AssetPath, Arc<NifFile>)> {
        let path = match AssetPath::model(&model.path) {
            Ok(path) => path,
            Err(error) => {
                warn!(model = model.path.as_str(), %error, "static model path is invalid");

                return None;
            }
        };

        if let Some(file) = self.files.get(&path) {
            return Some((path.clone(), Arc::clone(file)));
        }

        let bytes = match source.open(&path) {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                warn!(model = %path, "static model is missing");

                return None;
            }
            Err(error) => {
                warn!(model = %path, %error, "static model could not be read");

                return None;
            }
        };
        let file = match NifFile::parse(bytes.to_vec()) {
            Ok(file) => Arc::new(file),
            Err(error) => {
                warn!(model = %path, %error, "static model could not be parsed");

                return None;
            }
        };
        self.files.insert(path.clone(), Arc::clone(&file));

        Some((path, file))
    }
}

/// Which references one spawn pass owns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ReferenceFilter {
    /// References unloaded with their cell.
    Temporary,

    /// References that outlive their cell.
    Persistent,
}

impl ReferenceFilter {
    /// Returns whether a reference belongs to this pass.
    fn accepts(self, reference: &Reference) -> bool {
        reference.flags.is_persistent() == (self == Self::Persistent)
    }
}

/// Plugin data and ownership for one reference.
pub(super) struct ReferenceSpawn<'a> {
    /// Plugin data for the cell.
    pub(super) sources: &'a LoadSources<'a>,

    /// Which references this pass accepts.
    pub(super) filter: ReferenceFilter,

    /// Parent for the spawned roots.
    pub(super) parent: Entity,
}

/// Counts produced by one cell load.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct CellCounts {
    /// Visible static references selected from the cell.
    pub(super) static_references: usize,

    /// Rapier colliders added for static models.
    pub(super) colliders: usize,
}

/// Converts and spawns the static models selected from one reference.
#[tracing::instrument(level = "debug", skip_all, fields(reference = ?reference.form_id))]
pub(super) fn spawn_reference(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    reference: &Reference,
    colliders: &mut Vec<ColliderHandle>,
    persistent_seen: &mut BTreeSet<FormId>,
    spawn: ReferenceSpawn<'_>,
) -> CellCounts {
    if !spawn.filter.accepts(reference)
        || (spawn.filter == ReferenceFilter::Persistent
            && persistent_seen.contains(&reference.form_id))
        || spawn.sources.picked_up.contains(reference.form_id)
    {
        return CellCounts::default();
    }

    let selection = select_reference(&spawn, reference);

    if selection.is_empty() && reference.teleport.is_none() {
        return CellCounts::default();
    }

    if spawn.filter == ReferenceFilter::Persistent {
        persistent_seen.insert(reference.form_id);
    }

    let (mut counts, roots, item_colliders, visual_bounds) = spawn_models(
        commands,
        output,
        assets,
        &spawn,
        &selection.models,
        reference.form_id,
        colliders,
    );
    counts.static_references = 1;

    let item = selection.item.map(|item| SpawnedItem {
        item,
        roots,
        colliders: item_colliders,
    });

    spawn_reference_anchors(
        commands,
        &spawn,
        reference,
        selection.container,
        selection.actor,
        item,
        visual_bounds,
    );

    counts
}

/// The parts selected from one reference.
struct ReferenceSelection {
    /// Visible model paths.
    models: Vec<PlacedModel>,

    /// Lootable container base.
    container: Option<Container>,

    /// Creature actor base.
    actor: Option<Creature>,

    /// Loose item base.
    item: Option<PlacedItem>,
}

impl ReferenceSelection {
    /// Returns whether the reference has nothing to spawn.
    fn is_empty(&self) -> bool {
        self.models.is_empty()
            && self.container.is_none()
            && self.actor.is_none()
            && self.item.is_none()
    }
}

/// Resolves every spawnable part of one reference.
fn select_reference(spawn: &ReferenceSpawn<'_>, reference: &Reference) -> ReferenceSelection {
    let order = spawn.sources.order;
    let plugin = spawn.sources.plugin;

    ReferenceSelection {
        models: tracing::debug_span!("select_models")
            .in_scope(|| reference_models(order, plugin, reference)),
        container: reference_container(order, plugin, reference),
        actor: reference_actor(order, plugin, reference),
        item: reference_item(order, plugin, reference),
    }
}

/// Spawns one reference's models, returning counts, roots and collider handles.
fn spawn_models(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    spawn: &ReferenceSpawn<'_>,
    models: &[PlacedModel],
    reference: FormId,
    colliders: &mut Vec<ColliderHandle>,
) -> (
    CellCounts,
    Vec<Entity>,
    Vec<ColliderHandle>,
    Option<InteractionBounds>,
) {
    let mut counts = CellCounts::default();
    let mut roots = Vec::new();
    let mut item_colliders = Vec::new();
    let mut visual_bounds: Option<InteractionBounds> = None;

    for model in models {
        let Some(spawned) = spawn_model(
            commands,
            spawn.sources.source,
            output,
            assets,
            model,
            spawn.parent,
        ) else {
            continue;
        };

        for root in &spawned.roots {
            commands.entity(*root).insert(ReferenceModel { reference });
        }

        counts.colliders += spawned.colliders.len();
        roots.extend(spawned.roots);
        item_colliders.extend(spawned.colliders.iter().copied());
        colliders.extend(spawned.colliders);

        if let Some(bounds) = spawned.bounds {
            visual_bounds = Some(merge_bounds(visual_bounds, bounds));
        }
    }

    (counts, roots, item_colliders, visual_bounds)
}

/// The persistent cell and the loaded ring it is filtered against.
pub(super) struct PersistentCellSpawn {
    /// The worldspace's persistent cell FormID.
    pub(super) cell: FormId,

    /// Parent for persistent reference anchors.
    pub(super) parent: Entity,

    /// Ring centre.
    pub(super) center: CellCoord,

    /// Ring radius, in cells.
    pub(super) radius: i32,
}

/// Spawns the persistent references that overlap the loaded ring.
pub(super) fn spawn_persistent_cell(
    commands: &mut Commands,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    sources: &LoadSources<'_>,
    spawn: PersistentCellSpawn,
    seen: &mut BTreeSet<FormId>,
) {
    let records = output.records.records(sources.plugin, spawn.cell);

    for info in records.iter() {
        let Some(reference) = query::parse_reference(sources.plugin, info) else {
            continue;
        };

        if !overlaps_ring(&reference, spawn.center, spawn.radius) {
            continue;
        }

        let reference_spawn = ReferenceSpawn {
            sources,
            filter: ReferenceFilter::Persistent,
            parent: spawn.parent,
        };
        let mut ignored = Vec::new();
        spawn_reference(
            commands,
            output,
            assets,
            &reference,
            &mut ignored,
            seen,
            reference_spawn,
        );
    }
}

/// Returns whether a persistent reference's placement is inside the ring.
fn overlaps_ring(reference: &Reference, center: CellCoord, radius: i32) -> bool {
    let Some(placement) = reference.placement else {
        return false;
    };
    let coord = CellCoord::from_game(placement.position.x, placement.position.y);

    (coord.x - center.x).abs() <= radius && (coord.y - center.y).abs() <= radius
}

/// Loads one NIF, converts its render tree, and adds its collision bodies.
#[tracing::instrument(level = "debug", skip_all, fields(model = %model.path))]
fn spawn_model(
    commands: &mut Commands,
    source: &AssetSource,
    output: &mut CellOutput,
    assets: &mut AssetWorld,
    model: &PlacedModel,
    parent: Entity,
) -> Option<SpawnedModel> {
    let (path, nif) = output.nif.open_model(source, model)?;
    let converted = tracing::debug_span!("convert_nif", model = %path).in_scope(|| {
        output.conversion.convert_nif(
            &path,
            nif.scene(),
            source,
            &mut assets.meshes,
            &mut assets.materials,
            &mut assets.images,
        )
    });
    let bounds = converted_bounds(&converted);
    let roots = spawn_converted_nif(commands, &converted, model.transform);

    for root in &roots {
        commands.entity(*root).insert(ChildOf(parent));
    }

    let collision =
        tracing::debug_span!("nif_collision", model = %path).in_scope(|| nif.collision());
    let colliders = match collision {
        Ok(collision) => output
            .physics
            .add_nif_collision(&collision, model.transform),
        Err(error) => {
            warn!(model = %path, %error, "static collision could not be parsed");

            Vec::new()
        }
    };

    Some(SpawnedModel {
        roots,
        colliders,
        bounds,
    })
}

/// The visual roots, static colliders and local bounds produced by one model.
struct SpawnedModel {
    /// Spawned model roots.
    roots: Vec<Entity>,

    /// Colliders added for the model.
    colliders: Vec<ColliderHandle>,

    /// Visual bounds in the reference's local frame.
    bounds: Option<InteractionBounds>,
}

#[cfg(test)]
mod tests {
    use openfnv_formats::esm::RecordFlags;

    use super::*;

    /// Builds a reference with the given flags.
    fn reference(flags: u32) -> Reference {
        Reference {
            form_id: FormId::from_parts(0, 1),
            flags: RecordFlags::from_raw(flags),
            base: None,
            placement: None,
            scale: None,
            enable_parent: None,
            teleport: None,
            map_marker: None,
            marker_radius: None,
        }
    }

    #[test]
    fn reference_filters_split_persistent_flags() {
        let temporary = reference(0);
        let persistent = reference(RecordFlags::PERSISTENT);

        assert!(ReferenceFilter::Temporary.accepts(&temporary));
        assert!(!ReferenceFilter::Temporary.accepts(&persistent));
        assert!(ReferenceFilter::Persistent.accepts(&persistent));
        assert!(!ReferenceFilter::Persistent.accepts(&temporary));
    }
}
