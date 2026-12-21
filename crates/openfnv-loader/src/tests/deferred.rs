//! Lazy cell payload tests against synthetic plugins.

use openfnv_core::FormId;
use openfnv_data::RecordKind;
use openfnv_formats_esm::{PluginLibrary, PluginSet};
use openfnv_world::World;

use crate::{DeferredLoad, LoadStats};

/// Writes a synthetic plugin, opens its library and loads deferred cells.
pub(super) fn deferred_fixture(
    name: &str,
    bytes: &[u8],
) -> (tempfile::TempDir, World, crate::DeferredCells) {
    let openfnv_test_support::TempFile { directory, path } =
        openfnv_test_support::write_temp(name, bytes);
    let library = PluginLibrary::open([path]).expect("library");
    let mut world = World::new();
    let loaded = DeferredLoad::load_library(library, &mut world).expect("deferred load");

    (directory, world, loaded.cells)
}

pub(super) fn tag(signature: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(payload.len() + 6);
    bytes.extend_from_slice(signature);
    bytes.extend_from_slice(&(payload.len() as u16).to_le_bytes());
    bytes.extend_from_slice(payload);

    bytes
}

pub(super) fn record(signature: &[u8; 4], form_id: u32, flags: u32, payload: Vec<u8>) -> Vec<u8> {
    let mut header = flags.to_le_bytes().to_vec();
    header.extend_from_slice(&form_id.to_le_bytes());
    header.extend_from_slice(&[0u8; 4]);
    header.extend_from_slice(&2u16.to_le_bytes());
    header.extend_from_slice(&[0u8; 2]);

    let mut bytes = Vec::with_capacity(payload.len() + 24);
    bytes.extend_from_slice(signature);
    bytes.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&header);
    bytes.extend_from_slice(&payload);

    bytes
}

pub(super) fn group(kind: i32, label: u32, children: Vec<u8>) -> Vec<u8> {
    let size = children.len() + 24;
    let mut bytes = Vec::with_capacity(size);
    bytes.extend_from_slice(b"GRUP");
    bytes.extend_from_slice(&(size as u32).to_le_bytes());
    bytes.extend_from_slice(&label.to_le_bytes());
    bytes.extend_from_slice(&kind.to_le_bytes());
    bytes.extend_from_slice(&[0u8; 8]);
    bytes.extend_from_slice(&children);

    bytes
}

pub(super) fn header() -> Vec<u8> {
    let mut hed = 1.0f32.to_le_bytes().to_vec();
    hed.extend_from_slice(&0u32.to_le_bytes());
    hed.extend_from_slice(&0x1000u32.to_le_bytes());

    record(b"TES4", 0, 0, tag(b"HEDR", &hed))
}

pub(super) fn xclc(x: i32, y: i32) -> Vec<u8> {
    let mut data = x.to_le_bytes().to_vec();
    data.extend_from_slice(&y.to_le_bytes());

    tag(b"XCLC", &data)
}

fn landscape_data() -> Vec<u8> {
    let mut heights = Vec::with_capacity(1096);
    heights.extend_from_slice(&100.0f32.to_le_bytes());
    heights.extend_from_slice(&[0u8; 1089]);
    heights.extend_from_slice(&[0, 0, 0]);

    tag(b"VHGT", &heights)
}

pub(super) fn reference_data(base: u32, x: f32) -> Vec<u8> {
    let mut transform = Vec::new();

    for value in [x, 2.0f32, 3.0, 0.0, 0.0, 0.0] {
        transform.extend_from_slice(&value.to_le_bytes());
    }

    let mut data = Vec::new();
    data.extend_from_slice(&tag(b"NAME", &base.to_le_bytes()));
    data.extend_from_slice(&tag(b"DATA", &transform));

    data
}

/// Builds a plugin with two exterior cells, one landscape and one reference.
fn plugin_bytes(override_reference: bool) -> Vec<u8> {
    let stat = record(b"STAT", 0x801, 0, {
        let mut data = tag(b"EDID", b"Rock\0");
        data.extend_from_slice(&tag(b"MODL", b"rocks\\rock.nif\0"));

        data
    });
    let worldspace = record(b"WRLD", 0x800, 0, tag(b"EDID", b"Wasteland\0"));
    let first_cell = record(b"CELL", 0x900, 0, {
        let mut data = xclc(0, 0);
        data.extend_from_slice(&tag(b"EDID", b"First\0"));

        data
    });
    let second_cell = record(b"CELL", 0x902, 0, {
        let mut data = xclc(1, 0);
        data.extend_from_slice(&tag(b"EDID", b"Second\0"));

        data
    });
    let land = record(b"LAND", 0x901, 0, landscape_data());
    let reference = record(b"REFR", 0xa00, 0, reference_data(0x801, 10.0));
    let override_ref = record(b"REFR", 0xa00, 0, reference_data(0x801, 20.0));
    let mut cell_groups = vec![
        first_cell.clone(),
        second_cell,
        group(6, 0x900, [land, group(9, 0x900, reference)].concat()),
    ];

    if override_reference {
        cell_groups.push(group(6, 0x902, group(9, 0x902, override_ref)));
    }

    let children = group(1, 0x800, cell_groups.concat());

    [
        header(),
        stat,
        group(
            0,
            u32::from_le_bytes(*b"WRLD"),
            [worldspace, children].concat(),
        ),
    ]
    .concat()
}

/// Builds a square exterior grid with one landscape and reference per cell.
fn grid_plugin_bytes(half: i32) -> Vec<u8> {
    let stat = record(b"STAT", 0x801, 0, tag(b"MODL", b"rocks\\rock.nif\0"));
    let worldspace = record(b"WRLD", 0x800, 0, tag(b"EDID", b"Wasteland\0"));
    let mut cell_groups = Vec::new();
    let mut raw = 0x900u32;

    for x in -half..=half {
        for y in -half..=half {
            let cell_id = raw;
            let land_id = raw + 0x1000;
            let ref_id = raw + 0x2000;
            raw += 1;

            let cell = record(b"CELL", cell_id, 0, xclc(x, y));
            let land = record(b"LAND", land_id, 0, landscape_data());
            let reference = record(
                b"REFR",
                ref_id,
                0,
                reference_data(0x801, x as f32 * 4096.0 + 100.0),
            );
            cell_groups.push(group(
                6,
                cell_id,
                [land, group(9, cell_id, reference)].concat(),
            ));
            cell_groups.insert(cell_groups.len() - 1, cell);
        }
    }

    [
        header(),
        stat,
        group(
            0,
            u32::from_le_bytes(*b"WRLD"),
            [worldspace, group(1, 0x800, cell_groups.concat())].concat(),
        ),
    ]
    .concat()
}

/// Builds a plugin whose exterior cell contains one placed actor and creature.
fn actor_reference_plugin_bytes() -> Vec<u8> {
    let actor_base = record(
        b"NPC_",
        0x801,
        0,
        [tag(b"EDID", b"TestNpc\0"), tag(b"ACBS", &[0u8; 24])].concat(),
    );
    let creature_base = record(
        b"CREA",
        0x802,
        0,
        [tag(b"EDID", b"TestCreature\0"), tag(b"ACBS", &[0u8; 24])].concat(),
    );
    let worldspace = record(b"WRLD", 0x800, 0, tag(b"EDID", b"Wasteland\0"));
    let cell = record(b"CELL", 0x900, 0, xclc(0, 0));
    let actor = record(b"ACHR", 0xa00, 0, reference_data(0x801, 10.0));
    let creature = record(b"ACRE", 0xa01, 0, reference_data(0x802, 20.0));
    let children = group(
        1,
        0x800,
        [
            cell,
            group(6, 0x900, group(9, 0x900, [actor, creature].concat())),
        ]
        .concat(),
    );

    [
        header(),
        actor_base,
        creature_base,
        group(
            0,
            u32::from_le_bytes(*b"WRLD"),
            [worldspace, children].concat(),
        ),
    ]
    .concat()
}

#[test]
fn deferred_loads_placed_actor_and_creature_references() {
    let bytes = actor_reference_plugin_bytes();
    let (_dir, mut world, mut cells) = deferred_fixture("actor-refs.esp", &bytes);
    let cell = world
        .cell_by_id(FormId::from_raw(0x900))
        .expect("cell metadata eager");
    cells.ensure_window(&mut world, cell, 0).expect("window");

    for (raw, base, kind, type_id, signature) in [
        (0xa00, 0x801, RecordKind::ActorReference, 59, "ACHR"),
        (0xa01, 0x802, RecordKind::CreatureReference, 60, "ACRE"),
    ] {
        let form = world.form(FormId::from_raw(raw)).expect("reference form");
        assert_eq!(world.form_data(form).map(|data| data.kind()), Some(kind));
        assert_eq!(world.form_type_id(FormId::from_raw(raw)), Some(type_id));
        assert_eq!(
            world.form_type_signature(FormId::from_raw(raw)),
            Some(signature)
        );

        let handle = world.reference_by_form(form).expect("placed reference");
        assert_eq!(
            world.reference(handle).expect("reference").base(),
            world.form(FormId::from_raw(base)).expect("base form")
        );
    }

    assert_eq!(cells.stats().references, 2);
}

#[test]
fn deferred_window_loads_only_needed_cells_within_budget() {
    let half = 4i32;
    let bytes = grid_plugin_bytes(half);
    let (_dir, mut world, mut cells) = deferred_fixture("grid.esp", &bytes);
    let total_cells = ((2 * half + 1) * (2 * half + 1)) as usize;
    let total_records = total_cells * 2;

    assert_eq!(world.cells().count(), total_cells);
    assert_eq!(cells.pending_records(), total_records);
    assert_eq!(cells.loaded_cell_count(), 0);

    let center = world
        .cell_by_id(FormId::from_raw(0x900 + 2 * half as u32 + half as u32))
        .expect("centre");
    let begin = std::time::Instant::now();
    cells.ensure_window(&mut world, center, 1).expect("window");

    let elapsed = begin.elapsed();

    assert_eq!(cells.loaded_cell_count(), 12);
    assert_eq!(cells.pending_records(), total_records - 24);
    assert_eq!(cells.stats().landscapes, 12);
    assert_eq!(cells.stats().references, 12);
    assert!(elapsed < std::time::Duration::from_secs(1), "{elapsed:?}");

    let stats_after_first = cells.stats();
    cells
        .ensure_window(&mut world, center, 1)
        .expect("repeat window");

    assert_eq!(cells.loaded_cell_count(), 12);
    assert_eq!(cells.pending_records(), total_records - 24);
    assert_eq!(cells.stats(), stats_after_first);
}

#[test]
fn deferred_cells_match_eager_world_after_window_load() {
    let bytes = plugin_bytes(false);
    let fixture = openfnv_test_support::write_temp("lazy.esp", &bytes);
    let set = PluginSet::open([fixture.path]).expect("eager set");
    let mut eager = World::new();
    let eager_stats = LoadStats::load_set(&set, &mut eager).expect("eager load");
    let (_dir, mut lazy, mut cells) = deferred_fixture("lazy.esp", &bytes);
    let initial_stats = cells.stats();

    let cell_id = FormId::from_raw(0x900);
    let cell = lazy.cell_by_id(cell_id).expect("cell metadata eager");
    assert!(lazy.landscape(cell).is_none());
    assert!(lazy.references().next().is_none());
    assert_eq!(initial_stats.references, 0);
    assert_eq!(initial_stats.landscapes, 0);
    assert!(cells.pending_records() > 0);
    assert_eq!(cells.loaded_cell_count(), 0);

    let loaded = cells
        .ensure_window(&mut lazy, cell, 0)
        .expect("window load");

    assert!(cells.loaded_cell_count() >= 1);
    assert_eq!(loaded.landscapes, eager_stats.landscapes);
    assert_eq!(loaded.references, eager_stats.references);

    let eager_cell = eager.cell_by_id(cell_id).expect("eager cell");
    assert_eq!(
        lazy.landscape(cell)
            .and_then(|value| value.heights.as_ref())
            .map(|h| h.height(0, 0)),
        eager
            .landscape(eager_cell)
            .and_then(|value| value.heights.as_ref())
            .map(|h| h.height(0, 0)),
    );
    assert_eq!(
        lazy.cell(cell).expect("cell").references().len(),
        eager
            .cell(eager_cell)
            .expect("eager cell")
            .references()
            .len(),
    );

    let form = lazy.form(FormId::from_raw(0xa00)).expect("reference form");
    let handle = lazy.reference_by_form(form).expect("placed reference");
    let reference = lazy.reference(handle).expect("reference");
    assert_eq!(
        reference.base(),
        lazy.form(FormId::from_raw(0x801)).expect("stat")
    );
    assert_eq!(reference.data().transform.position.x, 10.0);
}

#[test]
fn deferred_cells_keep_only_the_latest_reference_override() {
    let bytes = plugin_bytes(true);
    let (_dir, mut world, mut cells) = deferred_fixture("override.esp", &bytes);
    let first = world.cell_by_id(FormId::from_raw(0x900)).expect("first");
    cells
        .ensure_window(&mut world, first, 0)
        .expect("first load");

    let reference_form = world.form(FormId::from_raw(0xa00)).expect("reference form");
    assert!(world.reference_by_form(reference_form).is_none());
    assert_eq!(
        cells.reference_cell(FormId::from_raw(0xa00)),
        Some(FormId::from_raw(0x902))
    );

    let second = world.cell_by_id(FormId::from_raw(0x902)).expect("second");
    cells
        .ensure_window(&mut world, second, 0)
        .expect("second load");

    let handle = world
        .reference_by_form(reference_form)
        .expect("latest reference");
    let reference = world.reference(handle).expect("reference");
    assert_eq!(reference.cell(), second);
    assert_eq!(reference.data().transform.position.x, 20.0);
}

#[test]
fn deferred_cells_still_load_eager_components_and_headers() {
    let bytes = plugin_bytes(false);
    let (_dir, mut world, mut cells) = deferred_fixture("components.esp", &bytes);

    let stat = world.form(FormId::from_raw(0x801)).expect("stat header");
    assert_eq!(
        world.form_data(stat).map(|value| value.kind()),
        Some(RecordKind::Static)
    );
    assert_eq!(
        world
            .static_data(stat)
            .and_then(|value| value.model.as_deref()),
        Some("rocks\\rock.nif")
    );
    assert_eq!(world.cells().count(), 2);

    // Loading one cell leaves the other cell's records deferred.
    let first = world.cell_by_id(FormId::from_raw(0x900)).expect("first");
    let before = cells.pending_records();
    cells.ensure_window(&mut world, first, 0).expect("load");
    assert!(cells.pending_records() < before);
}

#[test]
fn deferred_worker_materialises_a_window_off_the_main_thread() {
    use std::sync::{Arc, RwLock};
    use std::time::{Duration, Instant};

    let half = 2i32;
    let bytes = grid_plugin_bytes(half);
    let (_dir, world, cells) = deferred_fixture("worker-grid.esp", &bytes);
    let center = world
        .cell_by_id(FormId::from_raw(0x900 + 2 * half as u32 + half as u32))
        .expect("centre");
    let world = Arc::new(RwLock::new(world));
    let mut worker =
        crate::DeferredCellWorker::start(Arc::clone(&world), cells).expect("worker start");

    worker.request_window(center, 1);

    let deadline = Instant::now() + Duration::from_secs(2);
    let stats = loop {
        if let Some(result) = worker.poll() {
            break result.expect("deferred window");
        }

        assert!(Instant::now() < deadline, "deferred worker timed out");
        std::thread::sleep(Duration::from_millis(1));
    };

    assert_eq!(stats.landscapes, 9);
    assert_eq!(stats.references, 9);
    assert_eq!(worker.loaded_cell_count(), 9);
    assert_eq!(worker.revision(), 1);
    assert!(!worker.is_window_pending());
    assert!(world.read().expect("world").landscape(center).is_some());

    worker.request_window(center, 1);
    assert!(!worker.is_window_pending());
    assert_eq!(worker.revision(), 1);
}

#[test]
fn deferred_decode_failure_leaves_world_and_stats_unchanged() {
    let mut bytes = plugin_bytes(false);
    let data_signature = b"DATA";
    let data_offset = bytes
        .windows(data_signature.len())
        .rposition(|window| window == data_signature)
        .expect("reference DATA subrecord");
    bytes[data_offset + 4..data_offset + 6].copy_from_slice(&u16::MAX.to_le_bytes());

    let (_dir, mut world, mut cells) = deferred_fixture("corrupt-ref.esp", &bytes);
    let cell = world.cell_by_id(FormId::from_raw(0x900)).expect("cell");
    let pending_before = cells.pending_records();
    let stats_before = cells.stats();

    assert!(cells.ensure_window(&mut world, cell, 0).is_err());
    assert!(world.landscape(cell).is_none());
    assert_eq!(cells.pending_records(), pending_before);
    assert_eq!(cells.stats(), stats_before);
    assert_eq!(cells.loaded_cell_count(), 0);
}
