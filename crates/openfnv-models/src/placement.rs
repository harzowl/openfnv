//! Shared static and collection model placements from world references.

use openfnv_core::{FormId, TransformMatrix};
use openfnv_data::RecordKind;
use openfnv_world::World;

use crate::transform::{multiply, placement_transform, reference_transform};

/// One model placement captured from a placed reference or collection part.
#[derive(Debug, Clone, PartialEq)]
pub struct ModelPlacement {
    /// FormID of the placed reference that owns the model.
    pub owner: FormId,

    /// Whether the owning reference has the special render imposter flag.
    pub imposter: bool,

    /// Archive model path resolved from the static or collection part.
    pub model: String,

    /// Composed world transform applied to the model.
    pub transform: TransformMatrix,
}

/// Collects one reference's static and collection model placements.
///
/// Other record kinds and references without a model contribute nothing.
pub fn reference_placements(
    world: &World,
    reference: &openfnv_world::Reference,
    out: &mut Vec<ModelPlacement>,
) {
    let Some(form) = world.form_data(reference.base()) else {
        return;
    };
    let Some(owner) = world.form_data(reference.form()).map(|value| value.id()) else {
        return;
    };
    let imposter = reference.data().is_imposter();

    match form.kind() {
        RecordKind::Static | RecordKind::Door => {
            push_static_placement(world, reference, owner, imposter, out);
        }
        RecordKind::StaticCollection => {
            collection_placements(world, reference, owner, imposter, out);
        }
        _ => {}
    }
}

/// Appends one static or door reference's model placement.
fn push_static_placement(
    world: &World,
    reference: &openfnv_world::Reference,
    owner: FormId,
    imposter: bool,
    out: &mut Vec<ModelPlacement>,
) {
    let Some(model) = static_model(world, reference.base()) else {
        return;
    };

    out.push(ModelPlacement {
        owner,
        imposter,
        model: model.to_string(),
        transform: reference_transform(reference.data()),
    });
}

/// Appends enabled reference placements of one cell in reference order.
///
/// Returns `false` when `cancelled` stops collection before completion.
pub fn cell_reference_placements(
    world: &World,
    cell: &openfnv_world::Cell,
    out: &mut Vec<ModelPlacement>,
    cancelled: &dyn Fn() -> bool,
) -> bool {
    for reference_handle in cell.references() {
        if cancelled() {
            return false;
        }

        if !world.reference_enabled(*reference_handle) {
            continue;
        }

        if let Some(reference) = world.reference(*reference_handle) {
            reference_placements(world, reference, out);
        }
    }

    true
}

/// Appends every part placement of one static collection.
fn collection_placements(
    world: &World,
    reference: &openfnv_world::Reference,
    owner: FormId,
    imposter: bool,
    out: &mut Vec<ModelPlacement>,
) {
    let Some(collection) = world.static_collection_data(reference.base()) else {
        return;
    };
    let base = reference_transform(reference.data());

    for part in &collection.parts {
        let Some(form) = world.form(part.base) else {
            continue;
        };
        let Some(model) = static_model(world, form) else {
            continue;
        };

        for placement in &part.placements {
            out.push(ModelPlacement {
                owner,
                imposter,
                model: model.to_string(),
                transform: multiply(&base, &placement_transform(placement)),
            });
        }
    }
}

/// Returns a static form's model path, or `None` when it has no static component.
fn static_model(world: &World, form: openfnv_world::FormHandle) -> Option<&str> {
    world
        .static_data(form)
        .and_then(|stat| stat.model.as_deref())
}
