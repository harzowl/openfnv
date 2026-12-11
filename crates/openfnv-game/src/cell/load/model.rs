//! Static model selection, conversion, and collision.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use bevy::prelude::*;
use openfnv_engine::{ColliderHandle, spawn_converted_nif};
use openfnv_formats::FormId;
use openfnv_formats::asset::{AssetPath, AssetSource};
use openfnv_formats::esm::{Container, Creature, LoadOrder, Plugin, Record, Reference};
use openfnv_formats::nif::NifFile;
use tracing::warn;

use super::super::query;
use super::super::static_models::{
    PlacedModel, reference_actor, reference_base_bounds, reference_base_label, reference_container,
    reference_models, reference_transform,
};
use super::super::target::CellCoord;
use super::{AssetWorld, CellOutput, LoadSources};
use crate::containers::{ContainerEntity, InventoryItem, InventoryKind};
use crate::doors::DoorEntity;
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
    if !spawn.filter.accepts(reference) {
        return CellCounts::default();
    }

    if spawn.filter == ReferenceFilter::Persistent && persistent_seen.contains(&reference.form_id) {
        return CellCounts::default();
    }

    let models = tracing::debug_span!("select_models")
        .in_scope(|| reference_models(spawn.sources.order, spawn.sources.plugin, reference));
    let container = reference_container(spawn.sources.order, spawn.sources.plugin, reference);
    let actor = reference_actor(spawn.sources.order, spawn.sources.plugin, reference);

    if models.is_empty() && container.is_none() && reference.teleport.is_none() && actor.is_none() {
        return CellCounts::default();
    }

    if spawn.filter == ReferenceFilter::Persistent {
        persistent_seen.insert(reference.form_id);
    }

    let mut counts = CellCounts {
        static_references: 1,
        colliders: 0,
    };

    for model in &models {
        counts.colliders += spawn_model(
            commands,
            spawn.sources.source,
            output,
            assets,
            model,
            spawn.parent,
            colliders,
        )
        .unwrap_or(0);
    }

    spawn_reference_anchors(commands, &spawn, reference, container, actor);

    counts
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

/// Spawns the container and map-marker anchors for one reference.
fn spawn_reference_anchors(
    commands: &mut Commands,
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    container: Option<Container>,
    actor: Option<Creature>,
) {
    let Some(placement) = reference.placement else {
        return;
    };

    if let Some(container) = container {
        spawn_container_anchor(commands, spawn, reference, placement, &container);
    }

    if let Some(teleport) = reference.teleport {
        spawn_door_anchor(commands, spawn, reference, placement, teleport);
    }

    if let Some(creature) = actor {
        super::actor_anchor::spawn(commands, spawn, reference, placement, creature);
    }
}

/// Spawns the invisible interaction anchor for one load door.
fn spawn_door_anchor(
    commands: &mut Commands,
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    placement: openfnv_formats::esm::ReferencePlacement,
    teleport: openfnv_formats::esm::ReferenceTeleport,
) {
    let label = reference_base_label(spawn.sources.order, spawn.sources.plugin, reference)
        .unwrap_or_else(|| "Door".to_string());
    let bounds = reference_base_bounds(spawn.sources.order, spawn.sources.plugin, reference)
        .and_then(InteractionBounds::from_object_bounds);
    let mut entity = commands.spawn((
        DoorEntity {
            reference: reference.form_id,
            label,
            teleport,
        },
        reference_transform(reference, placement),
        Visibility::Inherited,
        ChildOf(spawn.parent),
    ));

    if let Some(bounds) = bounds {
        entity.insert(bounds);
    }
}

/// Spawns the invisible interaction anchor for one container reference.
fn spawn_container_anchor(
    commands: &mut Commands,
    spawn: &ReferenceSpawn<'_>,
    reference: &Reference,
    placement: openfnv_formats::esm::ReferencePlacement,
    container: &Container,
) {
    let label = container
        .full_name
        .as_ref()
        .or(container.editor_id.as_ref())
        .map_or_else(|| "Container".to_string(), |name| name.as_str().to_string());
    let items = container
        .items
        .iter()
        .map(|item| InventoryItem {
            item: item.item,
            label: item_label(spawn.sources.order, spawn.sources.plugin, item.item),
            count: item.count,
            kind: item_kind(spawn.sources.order, spawn.sources.plugin, item.item),
        })
        .collect();

    let bounds = container
        .object_bounds
        .and_then(InteractionBounds::from_object_bounds);
    let mut entity = commands.spawn((
        ContainerEntity {
            reference: reference.form_id,
            label,
            items,
            looted: false,
        },
        reference_transform(reference, placement),
        ChildOf(spawn.parent),
        Visibility::Inherited,
    ));

    if let Some(bounds) = bounds {
        entity.insert(bounds);
    }
}

/// Returns a readable label for one item base.
fn item_label(order: &LoadOrder, plugin: &Plugin, form_id: FormId) -> String {
    let Some((item_plugin, item_id)) = query::resolve_record(order, plugin, form_id) else {
        return format!("item {:08x}", form_id.raw());
    };

    match item_plugin.record(item_id) {
        Ok(Some(Record::Model { model_record })) => {
            label_or_id(model_record.editor_id.as_ref(), form_id)
        }
        Ok(Some(Record::Weapon { weapon })) => label_or_id(weapon.editor_id.as_ref(), form_id),
        Ok(Some(Record::Static { static_record })) => {
            label_or_id(static_record.editor_id.as_ref(), form_id)
        }
        Ok(Some(Record::MovableStatic { movable_static })) => {
            label_or_id(movable_static.editor_id.as_ref(), form_id)
        }
        _ => format!("item {:08x}", form_id.raw()),
    }
}

/// Returns how an item base is used.
fn item_kind(order: &LoadOrder, plugin: &Plugin, form_id: FormId) -> InventoryKind {
    let Some((item_plugin, item_id)) = query::resolve_record(order, plugin, form_id) else {
        return InventoryKind::Other;
    };

    match item_plugin.record(item_id) {
        Ok(Some(Record::Weapon { .. })) => InventoryKind::Weapon,
        Ok(Some(Record::Model { model_record })) => match model_record.signature {
            openfnv_formats::esm::Signature::ARMO => InventoryKind::Apparel,
            openfnv_formats::esm::Signature::ALCH => InventoryKind::Aid,
            _ => InventoryKind::Other,
        },
        _ => InventoryKind::Other,
    }
}

/// Returns a record's editor ID, or a readable FormID fallback.
fn label_or_id(editor_id: Option<&openfnv_formats::esm::GameString>, form_id: FormId) -> String {
    editor_id.map_or_else(
        || format!("item {:08x}", form_id.raw()),
        |id| id.as_str().to_string(),
    )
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
    colliders: &mut Vec<ColliderHandle>,
) -> Option<usize> {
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
    let roots = spawn_converted_nif(commands, &converted, model.transform);

    for root in roots {
        commands.entity(root).insert(ChildOf(parent));
    }

    let collision =
        tracing::debug_span!("nif_collision", model = %path).in_scope(|| nif.collision());

    match collision {
        Ok(collision) => {
            let handles = output
                .physics
                .add_nif_collision(&collision, model.transform);
            let count = handles.len();
            colliders.extend(handles);

            Some(count)
        }
        Err(error) => {
            warn!(model = %path, %error, "static collision could not be parsed");

            Some(0)
        }
    }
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
