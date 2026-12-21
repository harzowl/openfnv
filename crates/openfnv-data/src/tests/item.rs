//! Item, container and form-list decoder tests.

use openfnv_core::FormId;
use openfnv_formats_esm::Signature;

use super::fields;
use crate::{ContainerEntry, DataError, FormList, Item, ItemKind, RecordKind};

fn slot_data(value: i32, health: i32, weight: f32) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&value.to_le_bytes());
    data.extend_from_slice(&health.to_le_bytes());
    data.extend_from_slice(&weight.to_le_bytes());

    data
}

fn armor_dnam(rating: i16, dt: f32) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&rating.to_le_bytes());
    data.extend_from_slice(&0u16.to_le_bytes());
    data.extend_from_slice(&dt.to_le_bytes());
    data.extend_from_slice(&[0u8; 4]);

    data
}

fn biped(slots: u32, flags: u8) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&slots.to_le_bytes());
    data.push(flags);
    data.extend_from_slice(&[0u8; 3]);

    data
}

fn weapon_dnam(flags: u8) -> Vec<u8> {
    let mut data = vec![0u8; 15];
    data[12] = flags;

    data
}

#[test]
fn decodes_armor_stats_and_legacy_dnam() {
    let armor_data = slot_data(350, 150, 12.5);
    let dnam = armor_dnam(1250, 18.0);
    let bmdt = biped(0x0000_0005, 0xE0);
    let etyp = (-1i32).to_le_bytes();
    let armor = Item::builder()
        .kind(ItemKind::Armor)
        .fields(fields([
            (b"EDID", b"TestArmor\0"),
            (b"FULL", b"Test Armor\0"),
            (b"DATA", &armor_data),
            (b"DNAM", &dnam),
            (b"BMDT", &bmdt),
            (b"ETYP", &etyp),
        ]))
        .build()
        .expect("armor");

    assert_eq!(armor.editor_id.as_deref(), Some("TestArmor"));
    assert_eq!(armor.name.as_deref(), Some("Test Armor"));
    assert_eq!(armor.value, 350);
    assert_eq!(armor.health, 150);
    assert_eq!(armor.weight, 12.5);
    assert!((armor.armor_rating - 12.5).abs() < 1e-6);
    assert_eq!(armor.armor_dt, 18.0);
    assert_eq!(armor.biped_slots, 5);
    assert!(armor.heavy_armor);
    assert!(armor.power_armor);
    assert!(armor.non_playable);
    assert_eq!(armor.equip_type, Some(-1));

    let mut legacy_dnam = 1250i16.to_le_bytes().to_vec();
    legacy_dnam.extend_from_slice(&[1, 0]);

    let legacy = Item::builder()
        .kind(ItemKind::Armor)
        .fields(fields([(b"DNAM", &legacy_dnam)]))
        .build()
        .expect("four-byte armor DNAM");

    assert!((legacy.armor_rating - 12.5).abs() < 1e-6);
    assert_eq!(legacy.armor_dt, 0.0);
}

#[test]
fn decodes_weapon_stats() {
    let weapon_data = slot_data(900, 120, 4.5);
    let dnam = weapon_dnam(0x80);
    let weapon = Item::builder()
        .kind(ItemKind::Weapon)
        .fields(fields([(b"DATA", &weapon_data), (b"DNAM", &dnam)]))
        .build()
        .expect("weapon");

    assert_eq!(weapon.value, 900);
    assert_eq!(weapon.health, 120);
    assert_eq!(weapon.weight, 4.5);
    assert!(weapon.non_playable);
}

#[test]
fn decodes_book_misc_and_ammo_item_data_layouts() {
    let book_data = [0x02, 0x06, 25, 0, 0, 0, 0, 0, 0x80, 0x3f];
    let book = Item::builder()
        .kind(ItemKind::Book)
        .fields(fields([(b"DATA", &book_data)]))
        .build()
        .expect("book");
    assert_eq!(book.value, 25);
    assert_eq!(book.weight, 1.0);

    let misc_data = [42i32.to_le_bytes().to_vec(), 2.5f32.to_le_bytes().to_vec()].concat();
    let misc = Item::builder()
        .kind(ItemKind::Miscellaneous)
        .fields(fields([(b"DATA", &misc_data)]))
        .build()
        .expect("misc");
    assert_eq!(misc.value, 42);
    assert_eq!(misc.weight, 2.5);

    let ammo_data = [0u8; 12];
    let dat2 = {
        let mut data = vec![0u8; 12];
        data[8..12].copy_from_slice(&0.02f32.to_le_bytes());

        data
    };
    let ammo = Item::builder()
        .kind(ItemKind::Ammo)
        .fields(fields([(b"DATA", &ammo_data), (b"DAT2", &dat2)]))
        .build()
        .expect("ammo");
    assert_eq!(ammo.value, 0);
    assert_eq!(ammo.weight, 0.02);
}

#[test]
fn decodes_note_chip_and_caravan_money_layouts() {
    let note = Item::builder()
        .kind(ItemKind::Note)
        .fields(fields([(b"DATA", &[1])]))
        .build()
        .expect("note");
    assert_eq!(note.kind, ItemKind::Note);

    let chip = Item::builder()
        .kind(ItemKind::Chip)
        .fields(fields([]))
        .build()
        .expect("chip");
    assert_eq!(chip.value, 0);

    let money = Item::builder()
        .kind(ItemKind::CaravanMoney)
        .fields(fields([(b"DATA", &5000u32.to_le_bytes())]))
        .build()
        .expect("money");
    assert_eq!(money.value, 5000);
}

#[test]
fn decodes_consumable_enit_layouts() {
    let weight = 0.5f32.to_le_bytes();
    let enit = 15i32.to_le_bytes();

    for kind in [ItemKind::Ingredient, ItemKind::Ingestible] {
        let item = Item::builder()
            .kind(kind)
            .fields(fields([(b"DATA", &weight), (b"ENIT", &enit)]))
            .build()
            .expect("consumable");
        assert_eq!(item.weight, 0.5);
        assert_eq!(item.value, 15);
    }

    let mut long_enit = 25i32.to_le_bytes().to_vec();
    long_enit.extend_from_slice(&[0u8; 16]);

    let ingestible = Item::builder()
        .kind(ItemKind::Ingestible)
        .fields(fields([(b"DATA", &weight), (b"ENIT", &long_enit)]))
        .build()
        .expect("long ingestible ENIT");
    assert_eq!(ingestible.value, 25);

    let mut ingredient_enit = 30i32.to_le_bytes().to_vec();
    ingredient_enit.extend_from_slice(&[0u8; 4]);

    let ingredient = Item::builder()
        .kind(ItemKind::Ingredient)
        .fields(fields([(b"DATA", &weight), (b"ENIT", &ingredient_enit)]))
        .build()
        .expect("eight-byte ingredient ENIT");
    assert_eq!(ingredient.value, 30);
}

#[test]
fn decodes_compact_container_data() {
    let mut compact = vec![0x02];
    compact.extend_from_slice(&12.0f32.to_le_bytes());

    let container = Item::builder()
        .kind(ItemKind::Container)
        .fields(fields([(b"DATA", &compact)]))
        .build()
        .expect("compact");
    assert!(container.respawns);
    assert_eq!(container.weight, 12.0);
}

fn container_with_entries() -> Item {
    let data = {
        let mut data = vec![0x02, 0, 0, 0];
        data.extend_from_slice(&50.0f32.to_le_bytes());

        data
    };
    let mut first = 0x0100_0800u32.to_le_bytes().to_vec();
    first.extend_from_slice(&3i32.to_le_bytes());

    let mut second = 0x0100_0801u32.to_le_bytes().to_vec();
    second.extend_from_slice(&1i32.to_le_bytes());

    let mut coed = 0x0100_0802u32.to_le_bytes().to_vec();
    coed.extend_from_slice(&7u32.to_le_bytes());
    coed.extend_from_slice(&0.75f32.to_le_bytes());

    Item::builder()
        .kind(ItemKind::Container)
        .fields(fields([
            (b"FULL", b"Crate\0"),
            (b"DATA", &data),
            (b"CNTO", &first),
            (b"COED", &coed),
            (b"CNTO", &second),
        ]))
        .build()
        .expect("container")
}

#[test]
fn decodes_container_entries_and_extra_data() {
    let container = container_with_entries();

    assert_eq!(container.name.as_deref(), Some("Crate"));
    assert!(container.respawns);
    assert_eq!(container.weight, 50.0);
    assert_eq!(
        container.contained_items,
        vec![
            ContainerEntry {
                item: FormId::from_raw(0x0100_0800),
                values: crate::ContainerEntryValues { count: 3, extra: 7 },
                owner: Some(FormId::from_raw(0x0100_0802)),
                condition: Some(0.75),
            },
            ContainerEntry {
                item: FormId::from_raw(0x0100_0801),
                values: crate::ContainerEntryValues { count: 1, extra: 0 },
                owner: None,
                condition: None,
            },
        ]
    );
}

#[test]
fn decodes_light_and_rejects_short_item_payloads() {
    let mut light_data = vec![0u8; 32];
    light_data[24..28].copy_from_slice(&77u32.to_le_bytes());
    light_data[28..32].copy_from_slice(&1.25f32.to_le_bytes());

    let light = Item::builder()
        .kind(ItemKind::Light)
        .fields(fields([(b"DATA", &light_data)]))
        .build()
        .expect("light");
    assert_eq!(light.value, 77);
    assert_eq!(light.weight, 1.25);

    for (kind, signature, data) in [
        (ItemKind::Armor, b"DATA", vec![0u8; 11]),
        (ItemKind::Book, b"DATA", vec![0u8; 9]),
        (ItemKind::Ammo, b"DATA", vec![0u8; 11]),
        (ItemKind::Container, b"DATA", vec![0u8; 4]),
        (ItemKind::Ingestible, b"ENIT", vec![0u8; 3]),
        (ItemKind::Armor, b"DNAM", vec![0u8; 3]),
        (ItemKind::Armor, b"DNAM", vec![0u8; 7]),
        (ItemKind::Armor, b"BMDT", vec![0u8; 4]),
        (ItemKind::Ammo, b"DAT2", vec![0u8; 11]),
        (ItemKind::Container, b"CNTO", vec![0u8; 7]),
        (ItemKind::Container, b"COED", vec![0u8; 11]),
    ] {
        let error = Item::builder()
            .kind(kind)
            .fields(fields([(signature, &data)]))
            .build()
            .expect_err("short data");
        assert!(matches!(error, DataError::WrongSize { .. }));
    }
}

#[test]
fn decodes_form_lists_and_maps_item_signatures() {
    let list = FormList::decode(fields([
        (b"EDID", b"TestList\0"),
        (b"LNAM", &0x0100_0800u32.to_le_bytes()),
        (b"LNAM", &0x0100_0801u32.to_le_bytes()),
    ]))
    .expect("form list");

    assert_eq!(list.editor_id.as_deref(), Some("TestList"));
    assert_eq!(list.forms.len(), 2);
    assert!(list.contains(FormId::from_raw(0x0100_0801)));

    for (signature, kind, form_type) in [
        (b"ARMO", ItemKind::Armor, 24),
        (b"BOOK", ItemKind::Book, 25),
        (b"CONT", ItemKind::Container, 27),
        (b"INGR", ItemKind::Ingredient, 29),
        (b"MISC", ItemKind::Miscellaneous, 31),
        (b"WEAP", ItemKind::Weapon, 40),
        (b"AMMO", ItemKind::Ammo, 41),
        (b"KEYM", ItemKind::Key, 46),
        (b"ALCH", ItemKind::Ingestible, 47),
        (b"NOTE", ItemKind::Note, 49),
        (b"IMOD", ItemKind::WeaponMod, 103),
        (b"CCRD", ItemKind::CaravanCard, 115),
        (b"CMNY", ItemKind::CaravanMoney, 116),
        (b"LIGH", ItemKind::Light, 30),
        (b"CHIP", ItemKind::Chip, 108),
    ] {
        let signature = Signature::new(signature[0], signature[1], signature[2], signature[3]);
        assert_eq!(
            RecordKind::from_signature(signature),
            Some(RecordKind::Item)
        );
        assert_eq!(ItemKind::from_signature(signature), Some(kind));
        assert_eq!(ItemKind::from_form_type(form_type), Some(kind));
        assert_eq!(kind.form_type(), form_type);
        assert_eq!(kind.signature(), signature);
    }

    assert_eq!(
        RecordKind::from_signature(Signature::new(b'F', b'L', b'S', b'T')),
        Some(RecordKind::FormList)
    );
}
