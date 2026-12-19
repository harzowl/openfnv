//! Packaged actor movement, facing and idle presentation tests.

use openfnv_core::{FormId, Position, Seconds};
use openfnv_obscript::ScriptAction;

use crate::Session;

use super::doc_session;

/// Returns Doc Mitchell's reference form and chair reference.
fn doc_and_chair(session: &Session) -> (FormId, FormId) {
    let doc = FormId::from_raw(0x0010_4c0f);
    let chair = session
        .with_world(|world| world.reference_by_editor_id("DocMitchellChairREF"))
        .expect("chair reference");

    (doc, chair)
}

/// Assigns the first-position package and returns its marker position.
fn assign_first_position(session: &mut Session, doc: FormId) -> Position {
    let package = session
        .with_world(|world| world.package_form_by_editor_id("VCG01DocMitchellFirstPosition"))
        .expect("first position package");
    let marker = session
        .with_world(|world| {
            world
                .package_by_form(package)
                .and_then(|package| package.location.reference())
        })
        .expect("package location reference");
    let marker_position = session
        .actor_world_transform(marker)
        .expect("marker transform")
        .position;

    session.handle_ai_action(&ScriptAction::AddScriptPackage {
        actor: doc,
        package,
    });

    marker_position
}

#[test]
fn opening_doc_packages_move_and_face_their_targets() {
    let Some((mut session, _cell)) = doc_session() else {
        return;
    };
    let (doc, chair) = doc_and_chair(&session);
    let start = session
        .actor_world_transform(doc)
        .expect("doc start")
        .position;
    let marker = assign_first_position(&mut session, doc);
    let target = session.actor_package_target(doc).expect("package target");
    let chair_position = session
        .actor_world_transform(chair)
        .expect("chair transform")
        .position;

    assert!((target.x - marker.x).abs() < 1.0 && (target.y - marker.y).abs() < 1.0);
    assert_eq!(
        session.active_actor_idle_model(doc).as_deref(),
        Some(r"Characters\_Male\IdleAnims\SmokingStanding.kf")
    );
    assert!(session.active_actor_idle_looping(doc));
    assert!(session.actor_is_moving(doc));

    session.update_ai_packages(Seconds::new(0.1));

    let moved = session
        .actor_world_transform(doc)
        .expect("doc moved")
        .position;
    let start_distance = (target.x - start.x).hypot(target.y - start.y);
    let moved_distance = (target.x - moved.x).hypot(target.y - moved.y);

    assert!(moved_distance < start_distance && moved_distance > 0.0);

    for _ in 0..40 {
        session.update_ai_packages(Seconds::new(1.0));
    }

    assert!(!session.actor_is_moving(doc));

    let arrived = session
        .actor_world_transform(doc)
        .expect("doc arrived")
        .position;

    assert!((target.x - arrived.x).hypot(target.y - arrived.y) <= 16.5);

    session.handle_ai_action(&ScriptAction::LookAt {
        actor: doc,
        target: chair,
    });
    session.update_ai_packages(Seconds::new(0.001));

    assert_faces(
        session.actor_world_transform(doc).expect("doc transform"),
        chair_position,
    );
}

/// Asserts the actor transform faces a target position in the X/Y plane.
fn assert_faces(transform: openfnv_data::Transform, target: Position) {
    let facing = (-transform.rotation.yaw.sin(), transform.rotation.yaw.cos());
    let dx = target.x - transform.position.x;
    let dy = target.y - transform.position.y;
    let length = dx.hypot(dy);

    if length > 1.0 {
        let alignment = (facing.0 * dx + facing.1 * dy) / length;

        assert!(alignment > 0.99, "alignment {alignment}");
    }
}
