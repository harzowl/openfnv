//! Group lookup and retail loading tests.

use openfnv_core::FormId;
use openfnv_data::RecordKind;
use openfnv_formats_esm::{Group, GroupKind, GroupLabel, PluginSet};
use openfnv_world::World;

use crate::{Loader, group};

fn id(raw: u32) -> FormId {
    FormId::from_raw(raw)
}

fn group(kind: GroupKind, form_id: FormId, parent: Option<usize>) -> Group {
    Group {
        kind,
        label: GroupLabel::FormId { form_id },
        offset: 0,
        size: 24,
        depth: 0,
        parent,
    }
}

#[test]
fn finds_the_nearest_cell_label() {
    let groups = [
        group(GroupKind::TopLevel, id(0x800), None),
        group(GroupKind::CellChildren, id(0x900), Some(0)),
        group(GroupKind::CellTemporaryChildren, id(0x900), Some(1)),
    ];

    assert_eq!(group::cell(&groups, Some(2)), Some(id(0x900)));
    assert_eq!(group::cell(&groups, Some(1)), Some(id(0x900)));
    assert_eq!(group::cell(&groups, None), None);
}

#[test]
fn finds_the_enclosing_worldspace_label() {
    let groups = [
        group(GroupKind::TopLevel, id(0x800), None),
        group(GroupKind::WorldChildren, id(0x801), Some(0)),
        group(GroupKind::ExteriorCellBlock, id(0x802), Some(1)),
    ];

    assert_eq!(group::worldspace(&groups, Some(2)), Some(id(0x801)));
    assert_eq!(group::worldspace(&groups, Some(0)), None);
}

#[test]
fn loads_the_base_plugin() {
    let Some(path) = openfnv_test_support::game_data_file("FalloutNV.esm") else {
        return;
    };
    let set = PluginSet::open([path]).expect("open plugin set");
    let mut world = World::new();

    let stats = Loader::load_set(&set, &mut world).expect("load plugin set");

    assert!(stats.references > 0);
    assert!(!world.cells().next().is_none());
    assert!(!world.references().next().is_none());

    let static_form = world
        .forms()
        .find(|(_, form)| form.kind() == RecordKind::Static)
        .map(|(form, _)| form)
        .expect("static");
    let static_data = world.static_data(static_form).expect("static data");

    assert!(static_data.model.is_some());

    let (_, reference) = world.references().next().expect("reference");

    assert!(world.form_data(reference.base()).is_some());
    assert!(world.cell(reference.cell()).is_some());
}
