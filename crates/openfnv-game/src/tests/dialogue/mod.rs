//! Dialogue menu gating, greeting flags and speaker facing tests.

use openfnv_core::{FormId, Position};
use openfnv_data::{
    DialogueInfo, DialogueInfoData, DialogueResponseLine, DialogueTopic, RecordKind,
};
use openfnv_world::World;

use super::support::{add_actor_base, place_reference};
use super::world;

mod facing;
mod flags;
mod menu;

/// Player reference form used by dialogue tests.
const PLAYER: FormId = FormId::from_raw(0x0000_0014);

/// Synthetic dialogue references and topic forms.
struct DialogueFixture {
    /// World containing the dialogue records and actors.
    world: World,

    /// Cell containing placed references.
    cell: FormId,

    /// NPC speaker reference.
    speaker: FormId,

    /// Greeting topic form.
    greeting: FormId,

    /// Follow-up topic form.
    follow: FormId,
}

/// Builds one response line with text only.
fn response(text: &str) -> DialogueResponseLine {
    DialogueResponseLine {
        text: text.to_string(),
        ..DialogueResponseLine::default()
    }
}

/// Adds the speaker and player actor references.
fn add_actor_pair(world: &mut World, cell: FormId) -> FormId {
    let speaker_base = add_actor_base(world, 0x910);

    add_actor_base(world, 0x911);
    place_reference(
        world,
        cell,
        FormId::from_raw(0x912),
        speaker_base,
        Position::new(0.0, 100.0, 0.0),
        0.0,
    );
    place_reference(
        world,
        cell,
        PLAYER,
        FormId::from_raw(0x911),
        Position::new(0.0, 0.0, 0.0),
        0.0,
    );

    FormId::from_raw(0x912)
}

/// Adds the greeting and follow topic records.
fn add_topics(world: &mut World) -> (FormId, FormId) {
    let greeting_id = FormId::from_raw(0x920);
    let greeting = world
        .add_form(greeting_id, RecordKind::Dialogue, 0)
        .expect("greeting topic");

    world
        .set_dialogue_topic(
            greeting,
            DialogueTopic {
                editor_id: Some("GREETING".to_string()),
                name: Some("Greeting".to_string()),
                ..DialogueTopic::default()
            },
        )
        .expect("greeting data");

    let follow_id = FormId::from_raw(0x921);
    let follow = world
        .add_form(follow_id, RecordKind::Dialogue, 0)
        .expect("follow topic");

    world
        .set_dialogue_topic(
            follow,
            DialogueTopic {
                editor_id: Some("Follow".to_string()),
                name: Some("Follow".to_string()),
                flags: 0x0002,
                ..DialogueTopic::default()
            },
        )
        .expect("follow data");

    (greeting_id, follow_id)
}

/// Adds the greeting response with optional goodbye flag and topic link.
fn add_greeting_info(
    world: &mut World,
    greeting_id: FormId,
    follow_id: FormId,
    greeting_flags: u16,
    next_topic: bool,
) {
    let greeting_info = world
        .add_form(FormId::from_raw(0x922), RecordKind::DialogueInfo, 0)
        .expect("greeting info");

    world
        .set_dialogue_info(
            greeting_info,
            DialogueInfo {
                topic: Some(greeting_id),
                data: DialogueInfoData {
                    header: 0,
                    flags: greeting_flags,
                },
                lines: vec![response("Hello there.")],
                next_topics: if next_topic {
                    vec![follow_id]
                } else {
                    Vec::new()
                },
                ..DialogueInfo::default()
            },
        )
        .expect("greeting info data");
}

/// Adds the follow-up response.
fn add_follow_info(world: &mut World, follow_id: FormId) {
    let follow_info = world
        .add_form(FormId::from_raw(0x923), RecordKind::DialogueInfo, 0)
        .expect("follow info");

    world
        .set_dialogue_info(
            follow_info,
            DialogueInfo {
                topic: Some(follow_id),
                lines: vec![response("Follow up.")],
                ..DialogueInfo::default()
            },
        )
        .expect("follow info data");
}

/// Builds a synthetic dialogue world with greeting flags and topic linking.
fn dialogue_world(greeting_flags: u16, next_topic: bool) -> DialogueFixture {
    let (mut world, cell) = world();
    let speaker = add_actor_pair(&mut world, cell);
    let (greeting, follow) = add_topics(&mut world);

    add_greeting_info(&mut world, greeting, follow, greeting_flags, next_topic);
    add_follow_info(&mut world, follow);

    DialogueFixture {
        world,
        cell,
        speaker,
        greeting,
        follow,
    }
}

/// Reference IDs available to dialogue behavior tests.
#[derive(Clone, Copy)]
struct DialogueIds {
    /// NPC speaker reference.
    speaker: FormId,

    /// Greeting topic form.
    greeting: FormId,

    /// Follow-up topic form.
    follow: FormId,
}

/// Builds a session and its dialogue reference IDs.
fn fixture_session(flags: u16, next_topic: bool) -> (crate::Session, DialogueIds) {
    let fixture = dialogue_world(flags, next_topic);
    let session = crate::Session::new(fixture.world, fixture.cell, 0).expect("session");
    let ids = DialogueIds {
        speaker: fixture.speaker,
        greeting: fixture.greeting,
        follow: fixture.follow,
    };

    (session, ids)
}
