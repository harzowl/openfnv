//! Shared static and collection model placements from world references.

use openfnv_core::{FormId, TransformMatrix};
use openfnv_data::{ItemKind, RecordKind};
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

    /// Skeleton bone that additionally transforms this model, when attached.
    pub bone_attachment: Option<BoneAttachment>,

    /// Whether this placement belongs to a runtime actor rendered separately.
    pub actor: bool,
}

/// Bone model and node name used to place an attached actor part.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BoneAttachment {
    /// Archive path of the skeleton or head model holding the bone.
    pub model: String,

    /// Named node whose model-space matrix receives the attached part.
    pub bone: String,
}

/// Role of one humanoid actor render part.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorPartKind {
    /// Head mesh carrying the face geometry.
    Head,

    /// Face feature mesh attached to the head bone.
    Face,

    /// Upper body or hand mesh.
    Body,

    /// Hair style mesh attached to the head bone.
    Hair,

    /// Worn armor or clothing mesh skinned with the actor body.
    Equipment,
}

/// One bind-pose model of a placed humanoid actor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RaceActorPart {
    /// Role of the part in the actor assembly.
    pub kind: ActorPartKind,

    /// Archive model path of the part.
    pub model: String,

    /// Skeleton bone the part attaches to, when it follows a bone.
    pub bone_attachment: Option<BoneAttachment>,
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
        RecordKind::ActorBase => {
            actor_placements(world, reference, owner, imposter, out);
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

    if is_debug_model(model) {
        return;
    }

    out.push(ModelPlacement {
        owner,
        imposter,
        model: model.to_string(),
        transform: reference_transform(reference.data()),
        bone_attachment: None,
        actor: false,
    });
}

/// Appends the visible bind-pose race parts of one placed humanoid actor.
///
/// The head bone places mouth, teeth, tongue and eye meshes. Static extraction
/// skips these actor placements; runtime actor assembly skins and poses them
/// under #527.
fn actor_placements(
    world: &World,
    reference: &openfnv_world::Reference,
    owner: FormId,
    imposter: bool,
    out: &mut Vec<ModelPlacement>,
) {
    // TODO(#527): replace procedural runtime poses with shipped idle and talk
    // clips once the animation runtime lands.
    let Some(base) = world
        .form_data(reference.base())
        .map(openfnv_world::Form::id)
    else {
        return;
    };
    let Some(actor) = world.actor_base_by_form(base) else {
        return;
    };
    let Some(race) = actor.race else {
        return;
    };
    let transform = reference_transform(reference.data());
    let parts = race_actor_parts(world, race, actor.is_female());
    let head = actor_head_model(&parts).map(str::to_string);

    for part in parts {
        push_actor_part(out, owner, imposter, transform, part);
    }

    if let (Some(head), Some(hair_style)) = (head, actor.hair)
        && let Some(part) = hair_actor_part(world, hair_style, &head)
    {
        push_actor_part(out, owner, imposter, transform, part);
    }
}

/// Appends one actor render part as a model placement.
fn push_actor_part(
    out: &mut Vec<ModelPlacement>,
    owner: FormId,
    imposter: bool,
    transform: TransformMatrix,
    part: RaceActorPart,
) {
    out.push(ModelPlacement {
        owner,
        imposter,
        model: part.model,
        transform,
        bone_attachment: part.bone_attachment,
        actor: true,
    });
}

/// Returns the head model path of a composed actor part list.
#[must_use]
pub fn actor_head_model(parts: &[RaceActorPart]) -> Option<&str> {
    parts
        .iter()
        .find(|part| part.kind == ActorPartKind::Head)
        .map(|part| part.model.as_str())
}

/// Returns the first renderable worn-armor biped model from an actor base.
#[must_use]
pub fn actor_equipment_parts(world: &World, actor: FormId, female: bool) -> Vec<RaceActorPart> {
    let Some(base) = world.actor_base_by_form(actor) else {
        return Vec::new();
    };

    for entry in &base.items {
        let Some(item) = world.item_by_form(entry.item) else {
            continue;
        };

        if item.kind != ItemKind::Armor {
            continue;
        }

        let model = if female {
            item.female_biped_model.as_deref()
        } else {
            item.biped_model.as_deref()
        };

        if let Some(model) = model.filter(|model| is_renderable_actor_model(model)) {
            return vec![RaceActorPart {
                kind: ActorPartKind::Equipment,
                model: model.to_string(),
                bone_attachment: None,
            }];
        }
    }

    Vec::new()
}

/// Builds one actor hair part attached to the supplied head model.
#[must_use]
pub fn hair_actor_part(
    world: &World,
    hair_style: FormId,
    head_model: &str,
) -> Option<RaceActorPart> {
    let model = world.hair_by_form(hair_style)?.model.as_deref()?;

    if !is_renderable_actor_model(model) {
        return None;
    }

    Some(RaceActorPart {
        kind: ActorPartKind::Hair,
        model: model.to_string(),
        bone_attachment: Some(BoneAttachment {
            model: head_model.to_string(),
            bone: "Bip01 Head".to_string(),
        }),
    })
}

/// Returns the bind-pose race meshes for one humanoid sex.
#[must_use]
pub fn race_actor_models(world: &World, race: FormId, female: bool) -> Vec<String> {
    race_actor_parts(world, race, female)
        .into_iter()
        .map(|part| part.model)
        .collect()
}

/// Returns the bind-pose race parts and bone attachments for one humanoid sex.
///
/// The head mesh is the base. Remaining head slots (mouth, teeth, tongue and
/// eyes) attach to its `Bip01 Head` bone. The upper body and both hands are
/// placed directly. Non-mesh body texture bases are skipped.
#[must_use]
pub fn race_actor_parts(world: &World, race: FormId, female: bool) -> Vec<RaceActorPart> {
    let Some(race) = world.race_by_form(race) else {
        return Vec::new();
    };
    let (head_parts, body_parts) = if female {
        (&race.female_head_parts, &race.female_body_parts)
    } else {
        (&race.male_head_parts, &race.male_body_parts)
    };
    let head_model = head_parts
        .iter()
        .find(|part| part.index == 0)
        .and_then(|part| part.model.as_deref())
        .filter(|model| is_renderable_actor_model(model));
    let mut parts = Vec::new();

    push_head_part(&mut parts, head_model);
    push_face_parts(&mut parts, head_parts, head_model);
    push_body_parts(&mut parts, body_parts);

    parts
}

/// Appends the base head mesh when it names a renderable model.
fn push_head_part(parts: &mut Vec<RaceActorPart>, head_model: Option<&str>) {
    let Some(model) = head_model else {
        return;
    };

    parts.push(RaceActorPart {
        kind: ActorPartKind::Head,
        model: model.to_string(),
        bone_attachment: None,
    });
}

/// Appends head-face parts attached to the head bone.
fn push_face_parts(
    parts: &mut Vec<RaceActorPart>,
    head_parts: &[openfnv_data::RacePart],
    head_model: Option<&str>,
) {
    let Some(head) = head_model else {
        return;
    };

    for part in head_parts {
        let Some(model) = part.model.as_deref() else {
            continue;
        };

        if part.index == 0 || !is_renderable_actor_model(model) {
            continue;
        }

        parts.push(RaceActorPart {
            kind: ActorPartKind::Face,
            model: model.to_string(),
            bone_attachment: Some(BoneAttachment {
                model: head.to_string(),
                bone: "Bip01 Head".to_string(),
            }),
        });
    }
}

/// Appends the upper body and both hands.
fn push_body_parts(parts: &mut Vec<RaceActorPart>, body_parts: &[openfnv_data::RacePart]) {
    for part in body_parts {
        if part.index > 2 {
            continue;
        }

        let Some(model) = part.model.as_deref() else {
            continue;
        };

        if is_renderable_actor_model(model) {
            parts.push(RaceActorPart {
                kind: ActorPartKind::Body,
                model: model.to_string(),
                bone_attachment: None,
            });
        }
    }
}

/// Returns whether a race part path names a renderable NIF mesh.
fn is_renderable_actor_model(model: &str) -> bool {
    let normalized = model.replace('/', "\\").to_ascii_lowercase();

    !is_debug_model(model) && normalized.ends_with(".nif")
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

        if is_debug_model(model) {
            continue;
        }

        for placement in &part.placements {
            out.push(ModelPlacement {
                owner,
                imposter,
                model: model.to_string(),
                transform: multiply(&base, &placement_transform(placement)),
                bone_attachment: None,
                actor: false,
            });
        }
    }
}

/// Returns whether a model path names editor-only marker geometry.
///
/// Marker statics use root-level `Marker*.nif` models or models under the
/// `Markers` archive folder. The game hides these points in rendered cells;
/// drawing them leaves debug boxes and axes in the scene.
fn is_debug_model(model: &str) -> bool {
    let normalized = model.replace('/', "\\").to_ascii_lowercase();
    let file = normalized.rsplit('\\').next().unwrap_or(&normalized);

    normalized.starts_with("markers\\")
        || normalized.contains("\\markers\\")
        || file.starts_with("marker")
}

/// Returns a static form's model path, or `None` when it has no static component.
fn static_model(world: &World, form: openfnv_world::FormHandle) -> Option<&str> {
    world
        .static_data(form)
        .and_then(|stat| stat.model.as_deref())
}

#[cfg(test)]
mod tests {
    use super::is_debug_model;

    #[test]
    fn skips_marker_models_and_keeps_visible_models() {
        assert!(is_debug_model("MarkerXHeading.nif"));
        assert!(is_debug_model("marker_audio.NIF"));
        assert!(is_debug_model("Markers\\furnituremarker01.nif"));
        assert!(!is_debug_model("Architecture\\Goodsprings\\House.NIF"));
        assert!(!is_debug_model(
            "Effects\\Ambient\\Industrial\\IndFXLightRays01.NIF"
        ));
    }
}
