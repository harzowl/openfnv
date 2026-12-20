//! Resolved actor appearance inputs from race and actor-base records.

use openfnv_core::{ByteRgba, FormId};
use openfnv_data::FaceGenValues;
use openfnv_world::World;

use crate::equipment::{WornEquipment, actor_equipment};
use crate::placement::{
    ActorPartKind, RaceActorPart, actor_head_model, hair_actor_part, race_actor_parts,
};

/// Default hair tint from the engine's actor initializer (`0x19324b`).
const DEFAULT_HAIR_COLOR: ByteRgba = ByteRgba::new(0x4b, 0x32, 0x19, 0xff);

/// Returns the combined race-baseline and actor FaceGen coordinates.
#[must_use]
pub fn actor_facegen_values(world: &World, actor: FormId, female: bool) -> FaceGenValues {
    let Some(base) = world.actor_base_by_form(actor) else {
        return FaceGenValues::default();
    };
    let baseline = base
        .race
        .and_then(|race| world.race_by_form(race))
        .map(|race| {
            if female {
                race.female_facegen.clone()
            } else {
                race.male_facegen.clone()
            }
        })
        .unwrap_or_default();

    baseline.combined(&base.facegen)
}

/// Returns the actor's hair tint colour or the record default.
#[must_use]
pub fn actor_hair_color(world: &World, actor: FormId) -> ByteRgba {
    world
        .actor_base_by_form(actor)
        .and_then(|base| base.hair_color)
        .unwrap_or(DEFAULT_HAIR_COLOR)
}

/// Returns the sex-specific race body FaceGen texture-model path.
#[must_use]
pub fn race_body_facegen_model(world: &World, race: FormId, female: bool) -> Option<String> {
    let race = world.race_by_form(race)?;
    let parts = if female {
        &race.female_body_parts
    } else {
        &race.male_body_parts
    };

    parts
        .iter()
        .find(|part| part.index == 3)
        .and_then(|part| part.model.as_ref())
        .filter(|model| model.to_ascii_lowercase().ends_with(".egt"))
        .cloned()
}

/// Returns whether one actor mesh shape renders on an intact actor.
///
/// Dismemberment caps are hidden while all limbs remain attached. Hair meshes
/// named `NoHat` and `Hat` are complementary variants chosen by headwear.
#[must_use]
pub fn actor_mesh_visible(
    kind: ActorPartKind,
    mesh_name: Option<&str>,
    wearing_headgear: bool,
) -> bool {
    let Some(name) = mesh_name else {
        return true;
    };
    let lower = name.to_ascii_lowercase();

    if lower.starts_with("meatcap")
        || matches!(
            lower.as_str(),
            "bodycaps" | "limbcaps" | "meathead01" | "meatneck01"
        )
    {
        return false;
    }

    if kind != ActorPartKind::Hair {
        return true;
    }

    match lower.as_str() {
        "hat" => wearing_headgear,
        "nohat" => !wearing_headgear,
        _ => true,
    }
}

/// Resolves all render parts and worn equipment for one actor base.
///
/// Race body parts replaced by worn equipment are removed, hair follows the
/// head attachment before equipment, and the equipment's occupied slots stay
/// available for biped and hair-variant selection.
#[must_use]
pub fn actor_render_parts(
    world: &World,
    actor_base: FormId,
) -> Option<(Vec<RaceActorPart>, WornEquipment)> {
    let actor = world.actor_base_by_form(actor_base)?;
    let race = actor.race?;
    let female = actor.is_female();
    let equipment = actor_equipment(world, actor_base, female);
    let mut parts = equipment.filter_replaced(race_actor_parts(world, race, female));
    let head = actor_head_model(&parts).map(str::to_string);

    if let (Some(head), Some(hair)) = (head, actor.hair)
        && let Some(part) = hair_actor_part(world, hair, &head)
    {
        parts.push(part);
    }

    parts.extend(equipment.parts.clone());

    Some((parts, equipment))
}
