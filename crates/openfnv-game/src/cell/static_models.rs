//! Selection of the static references a cell can render.

use bevy::prelude::{Quat, Transform, Vec3};
use openfnv_engine::{to_bevy, to_bevy_euler_rotation};
use openfnv_formats::FormId;
use openfnv_formats::esm::{
    Container, Creature, GameString, LoadOrder, ObjectBounds, Plugin, Record, RecordFlags,
    Reference, Signature, StaticCollection, Vector3,
};
use openfnv_formats::nif::Vector3 as NifVector3;
use tracing::{debug, warn};

use super::query::resolve_record;
use crate::containers::InventoryKind;

/// Scale used when a reference omits `XSCL`.
const DEFAULT_REFERENCE_SCALE: f32 = 1.0;

/// One model instance selected from a reference or static collection.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PlacedModel {
    /// The NIF path from the base record.
    pub(crate) path: String,

    /// The instance transform in Bevy space.
    pub(crate) transform: Transform,
}

/// Selects the renderable static models for one reference.
///
/// Only `STAT`, `MSTT`, and `SCOL` bases are in scope. A disabled, deleted,
/// or malformed reference produces no models, and a missing asset is handled
/// by the caller so the rest of the cell still loads.
pub(crate) fn reference_models(
    order: &LoadOrder,
    plugin: &Plugin,
    reference: &Reference,
) -> Vec<PlacedModel> {
    if !reference_is_visible(reference) {
        return Vec::new();
    }

    let Some(base) = reference.base else {
        warn!(form_id = ?reference.form_id, "cell reference has no base record");
        return Vec::new();
    };
    let Some(placement) = reference.placement else {
        warn!(form_id = ?reference.form_id, "cell reference has no placement");
        return Vec::new();
    };
    let Some((base_plugin, base_id)) = resolve_record(order, plugin, base) else {
        warn!(form_id = ?reference.form_id, base = ?base, "base record is not in the load order");
        return Vec::new();
    };
    let transform = reference_transform(reference, placement);

    match base_plugin.record(base_id) {
        Ok(Some(record)) => models_from_record(order, base_plugin, &record, transform),
        Ok(None) => Vec::new(),
        Err(error) => {
            warn!(form_id = ?reference.form_id, base = ?base, %error, "base record could not be parsed");
            Vec::new()
        }
    }
}

/// Resolves a reference's base record through the load order.
fn reference_base<'a>(
    order: &'a LoadOrder,
    plugin: &Plugin,
    reference: &Reference,
) -> Option<(&'a Plugin, FormId)> {
    let base = reference.base?;

    resolve_record(order, plugin, base)
}

/// Returns the base record's editor ID for a reference.
pub(crate) fn reference_base_label(
    order: &LoadOrder,
    plugin: &Plugin,
    reference: &Reference,
) -> Option<String> {
    let (base_plugin, base_id) = reference_base(order, plugin, reference)?;

    match base_plugin.record(base_id) {
        Ok(Some(Record::Model { model_record })) => model_record
            .editor_id
            .as_ref()
            .map(|id| id.as_str().to_string()),
        Ok(Some(Record::Weapon { weapon })) => {
            weapon.editor_id.as_ref().map(|id| id.as_str().to_string())
        }
        Ok(Some(Record::Static { static_record })) => static_record
            .editor_id
            .as_ref()
            .map(|id| id.as_str().to_string()),
        Ok(Some(Record::MovableStatic { movable_static })) => movable_static
            .editor_id
            .as_ref()
            .map(|id| id.as_str().to_string()),
        _ => None,
    }
}

/// Returns a creature base for the first placed-actor slice.
///
/// TEMPORARY: only geckos with a model, health and bounds are spawned until
/// human NPCs (#381) and general creature hostility (#373) land.
pub(crate) fn reference_actor(
    order: &LoadOrder,
    plugin: &Plugin,
    reference: &Reference,
) -> Option<Creature> {
    let (base_plugin, base_id) = reference_base(order, plugin, reference)?;
    let Ok(Some(Record::Creature { creature })) = base_plugin.record(base_id) else {
        return None;
    };
    let editor_id = creature
        .editor_id
        .as_ref()
        .map(|id| id.as_str().to_ascii_lowercase())
        .unwrap_or_default();
    let usable =
        creature.model.is_some() && creature.health > 0 && creature.object_bounds.is_some();

    (usable && editor_id.contains("gecko")).then_some(creature)
}

/// A loose item reference that can be picked up.
pub(crate) struct PlacedItem {
    /// The item base FormID.
    pub(crate) item: FormId,

    /// The display label from `FULL`, then the editor ID.
    pub(crate) label: String,

    /// Unit weight from `DATA`.
    pub(crate) weight: f32,

    /// How the item is used.
    pub(crate) kind: InventoryKind,
}

/// Returns the loose item base for a reference, when it is pickable.
pub(crate) fn reference_item(
    order: &LoadOrder,
    plugin: &Plugin,
    reference: &Reference,
) -> Option<PlacedItem> {
    let base = reference.base?;
    let (base_plugin, base_id) = reference_base(order, plugin, reference)?;
    let record = base_plugin.record(base_id).ok().flatten()?;

    let (has_model, bounds) = match &record {
        Record::Model { model_record } if is_item_base(model_record.signature) => {
            (model_record.model.is_some(), model_record.object_bounds)
        }
        Record::Weapon { weapon } => (weapon.model.is_some(), weapon.object_bounds),
        _ => return None,
    };

    if !has_model || bounds.is_none() {
        return None;
    }

    let info = super::item_info(order, plugin, base);

    Some(PlacedItem {
        item: base,
        label: info.label,
        weight: info.weight,
        kind: info.kind,
    })
}

/// Returns whether a model-bearing signature is a takeable item base.
fn is_item_base(signature: Signature) -> bool {
    matches!(
        signature,
        Signature::MISC
            | Signature::ALCH
            | Signature::ARMO
            | Signature::AMMO
            | Signature::BOOK
            | Signature::INGR
            | Signature::KEYM
            | Signature::NOTE
    )
}

/// Returns the base record's interaction bounds.
pub(crate) fn reference_base_bounds(
    order: &LoadOrder,
    plugin: &Plugin,
    reference: &Reference,
) -> Option<ObjectBounds> {
    let (base_plugin, base_id) = reference_base(order, plugin, reference)?;

    match base_plugin.record(base_id).ok().flatten()? {
        Record::Model { model_record } => model_record.object_bounds,
        Record::Weapon { weapon } => weapon.object_bounds,
        Record::Container { container } => container.object_bounds,
        _ => None,
    }
}

/// Returns the container base for a reference, when it has one.
pub(crate) fn reference_container(
    order: &LoadOrder,
    plugin: &Plugin,
    reference: &Reference,
) -> Option<Container> {
    let (base_plugin, base_id) = reference_base(order, plugin, reference)?;

    match base_plugin.record(base_id) {
        Ok(Some(Record::Container { container })) => Some(container),
        _ => None,
    }
}

/// Returns whether a reference is live and initially enabled.
pub(crate) fn reference_is_visible(reference: &Reference) -> bool {
    !reference.flags.is_deleted()
        && !reference.flags.contains(RecordFlags::INITIALLY_DISABLED)
        && reference.base.is_some()
}

/// Builds the reference placement in Bevy space.
pub(crate) fn reference_transform(
    reference: &Reference,
    placement: openfnv_formats::esm::ReferencePlacement,
) -> Transform {
    Transform {
        translation: to_bevy(game_vector(placement.position)),
        rotation: to_bevy_euler_rotation(game_vector(placement.rotation)),
        scale: Vec3::splat(reference.scale.unwrap_or(DEFAULT_REFERENCE_SCALE)),
    }
}

/// Dispatches a base record to its model list.
fn models_from_record(
    order: &LoadOrder,
    plugin: &Plugin,
    record: &Record,
    transform: Transform,
) -> Vec<PlacedModel> {
    match record {
        Record::Static { static_record } => model(static_record.model.as_ref(), transform)
            .map(|model| vec![model])
            .unwrap_or_default(),
        Record::MovableStatic { movable_static } => model(movable_static.model.as_ref(), transform)
            .map(|model| vec![model])
            .unwrap_or_default(),
        Record::StaticCollection { static_collection } => {
            collection_models(order, plugin, static_collection, transform)
        }
        Record::Container { container } => model(container.model.as_ref(), transform)
            .map(|model| vec![model])
            .unwrap_or_default(),
        Record::Weapon { weapon } => model(weapon.model.as_ref(), transform)
            .map(|model| vec![model])
            .unwrap_or_default(),
        Record::Model { model_record } => model(model_record.model.as_ref(), transform)
            .map(|model| vec![model])
            .unwrap_or_default(),
        _ => {
            debug!("cell reference uses a non-static base record");
            Vec::new()
        }
    }
}

/// Expands a static collection into its part models.
fn collection_models(
    order: &LoadOrder,
    plugin: &Plugin,
    collection: &StaticCollection,
    base: Transform,
) -> Vec<PlacedModel> {
    let mut models = Vec::new();

    for part in &collection.parts {
        let Some((part_plugin, part_id)) = resolve_record(order, plugin, part.form_id) else {
            warn!(form_id = ?part.form_id, "static collection part is not in the load order");
            continue;
        };
        let record = match part_plugin.record(part_id) {
            Ok(Some(record)) => record,
            Ok(None) => continue,
            Err(error) => {
                warn!(form_id = ?part.form_id, %error, "static collection part could not be parsed");
                continue;
            }
        };
        let Some(path) = record_model(&record) else {
            continue;
        };

        for placement in &part.placements {
            let local = Transform {
                translation: to_bevy(game_vector(placement.position)),
                rotation: placement
                    .rotation
                    .map(|rotation| to_bevy_euler_rotation(game_vector(rotation)))
                    .unwrap_or(Quat::IDENTITY),
                scale: Vec3::splat(placement.scale),
            };

            models.push(PlacedModel {
                path: path.as_str().to_string(),
                transform: base.mul_transform(local),
            });
        }
    }

    models
}

/// Builds one model at the placement when the record has a path.
fn model(path: Option<&GameString>, transform: Transform) -> Option<PlacedModel> {
    Some(PlacedModel {
        path: path?.as_str().to_string(),
        transform,
    })
}

/// Returns the model path of a static-like record.
fn record_model(record: &Record) -> Option<&GameString> {
    match record {
        Record::Static { static_record } => static_record.model.as_ref(),
        Record::MovableStatic { movable_static } => movable_static.model.as_ref(),
        _ => None,
    }
}

/// Adapts a game record vector to the NIF vector used by the axis seam.
fn game_vector(value: Vector3) -> NifVector3 {
    NifVector3::new(value.x, value.y, value.z)
}
