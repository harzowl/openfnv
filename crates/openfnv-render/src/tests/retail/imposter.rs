//! Region imposter reference decoding, scene metadata and visibility tests.

use bevy::prelude::{App, Entity, Visibility};
use openfnv_core::{FormId, Position};
use openfnv_data::{CellGrid, Rotation, Transform};
use openfnv_game::Session;
use openfnv_save::{Header, LoadedSave, Place, SaveState};

use super::{GOODSPRINGS, goodsprings_world};
use crate::SessionHost;
use crate::scene::chunk::ChunkKey;
use crate::scene::chunk_snapshot::ChunkSnapshot;
use crate::scene::imposter::{SceneImposter, update_scene_imposters};

/// Freeside cell FormID from the report.
const FREESIDE: u32 = 0x000d_ad3b;

/// Camera position from the Freeside screenshot.
const CAMERA_POSITION: Position = Position {
    x: -45_531.9,
    y: 72_145.8,
    z: 4_586.0,
};

/// Imposter references around the reported Freeside screenshot pose.
#[derive(Clone, Copy)]
enum ImposterRef {
    /// Strip building that formed the wall near Freeside.
    Strip,

    /// Close Strip imposter listed by `StripImposterClose`.
    Close,

    /// Freeside sign imposter listed by `FreesideSignImposter`.
    Sign,
}

impl ImposterRef {
    /// Returns the reference FormID for one test imposter.
    fn form(self) -> FormId {
        FormId::from_raw(match self {
            Self::Strip => 0x0015_efc3,
            Self::Close => 0x0016_ade8,
            Self::Sign => 0x0017_5c29,
        })
    }
}

/// Returns the retail world, assets and Freeside cell handle.
fn freeside() -> Option<(
    openfnv_world::World,
    openfnv_assets::AssetSource,
    openfnv_world::CellHandle,
)> {
    let (world, assets, _cell) = goodsprings_world()?;
    let cell = world.cell_by_id(FormId::from_raw(FREESIDE))?;

    Some((world, assets, cell))
}

/// Builds a save restoring a session to the Freeside screenshot pose.
fn freeside_save(world: &openfnv_world::World) -> Option<LoadedSave> {
    let cell = world.cell_by_id(FormId::from_raw(FREESIDE))?;
    let space = world.cell(cell)?.worldspace()?;
    let worldspace = world.form_data(space)?.id();
    let place = Place::Exterior {
        worldspace,
        grid: CellGrid { x: -12, y: 17 },
    };
    let transform = Transform::new(CAMERA_POSITION, Rotation::default());
    let state = SaveState {
        place,
        transform,
        globals: Vec::new(),
        inventory: Default::default(),
        opening: Default::default(),
        script: Default::default(),
        character: Default::default(),
    };

    Some(LoadedSave {
        header: Header::builder()
            .save_number(1)
            .player_name("Test")
            .location("Freeside")
            .play_time_seconds(0)
            .build(),
        state,
        plugins: Vec::new(),
    })
}

#[test]
fn marks_freeside_strip_imposters_and_active_regions() {
    let Some((world, _assets, cell)) = freeside() else {
        return;
    };
    let strip = ImposterRef::Strip.form();
    let form = world.form(strip).expect("form");
    let handle = world.reference_by_form(form).expect("reference");
    let reference = world.reference(handle).expect("placed reference");
    let space = world
        .cell(cell)
        .and_then(openfnv_world::Cell::worldspace)
        .expect("worldspace");

    assert!(reference.data().is_imposter());
    assert!(
        world
            .region_data(world.form(FormId::from_raw(0x0015_d226)).expect("region"))
            .expect("StripImposter")
            .imposter_refs
            .contains(&strip)
    );

    let active = world.cell_imposter_refs_at(cell, space, CAMERA_POSITION);
    assert!(active.contains(&ImposterRef::Close.form()));
    assert!(active.contains(&ImposterRef::Sign.form()));
    assert!(!active.contains(&strip));
}

#[test]
fn freeside_window_prepares_inactive_imposter_without_fade() {
    let Some((world, assets, _cell)) = freeside() else {
        return;
    };
    let strip = ImposterRef::Strip.form();
    let snapshots =
        ChunkSnapshot::window(&world, FormId::from_raw(FREESIDE), 1).expect("snapshots");
    let snapshot = snapshots
        .into_iter()
        .find(|snapshot| snapshot.key == ChunkKey::Reference { reference: strip })
        .expect("Strip imposter chunk in Freeside window");
    let models = openfnv_models::ModelCache::default();
    let chunk = snapshot
        .build(&assets, &models, &|| false)
        .expect("Strip imposter chunk");

    assert!(!chunk.contents.meshes.is_empty());
    assert!(
        chunk
            .contents
            .imposters
            .iter()
            .all(|imposter| *imposter == Some(strip))
    );
    assert!(chunk.contents.fades.iter().all(Option::is_none));
}

#[test]
fn session_imposter_visibility_tracks_active_regions() {
    let Some((world, _assets, _cell)) = freeside() else {
        return;
    };
    let save = freeside_save(&world).expect("Freeside save");
    let mut session = Session::builder()
        .world(world)
        .cell_id(FormId::from_raw(GOODSPRINGS))
        .cell_radius(1)
        .build()
        .expect("session");
    session.restore(&save).expect("restore");

    assert!(session.is_imposter_active(ImposterRef::Close.form()));
    assert!(session.is_imposter_active(ImposterRef::Sign.form()));
    assert!(!session.is_imposter_active(ImposterRef::Strip.form()));

    let mut app = App::new();
    app.init_resource::<bevy::prelude::Time>()
        .insert_resource(bevy::asset::Assets::<crate::material::world::WorldMaterial>::default())
        .insert_resource(SessionHost::new(session))
        .add_systems(bevy::prelude::Update, update_scene_imposters);

    let strip = app
        .world_mut()
        .spawn((
            SceneImposter::new(ImposterRef::Strip.form()),
            Visibility::Hidden,
        ))
        .id();

    let close = app
        .world_mut()
        .spawn((
            SceneImposter::new(ImposterRef::Close.form()),
            Visibility::Hidden,
        ))
        .id();

    app.world_mut()
        .resource_mut::<bevy::prelude::Time>()
        .advance_by(std::time::Duration::from_secs_f32(1.0));
    app.update();

    assert_eq!(visibility(&app, strip), Visibility::Hidden);
    assert_eq!(visibility(&app, close), Visibility::Inherited);
}

/// Reads one entity's visibility component.
fn visibility(app: &App, entity: Entity) -> Visibility {
    *app.world()
        .entity(entity)
        .get::<Visibility>()
        .expect("visibility")
}
