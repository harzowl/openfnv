//! Opening checkpoint assertions for inventory and modal coverage.

use openfnv_core::FormId;

use crate::Session;

use super::Checkpoints;

/// Counts starting items carried by the player after the opening.
pub(super) fn assert_starting_inventory(session: &mut Session) {
    let player = FormId::from_raw(0x0000_0014);
    let stacks = session.inventory(player);
    let count = |item: u32| {
        stacks
            .iter()
            .filter(|stack| stack.item.raw() == item)
            .map(|stack| stack.count)
            .sum::<i32>()
    };

    assert_eq!(count(0x0001_5038), 1, "Pip-Boy");
    assert_eq!(count(0x0002_5b83), 1, "Pip-Boy glove");
    assert_eq!(count(0x0010_4184), 1, "Vault 21 jumpsuit");
    assert_eq!(count(0x0010_5bcd), 1, "Courier note");
    assert_eq!(count(0x0001_5169), 4, "Stimpaks");
    assert_eq!(count(0x0000_000f), 18, "caps");
    assert_eq!(count(0x0000_000a), 6, "lockpicks");
}

/// Asserts every character-creation screen and the Hardcore prompt appeared.
pub(super) fn assert_modal_sequence(checkpoints: &Checkpoints) {
    for expected in [
        "NAME MODAL",
        "APPEARANCE MODAL",
        "SPECIAL MODAL",
        "TAGS MODAL",
        "TRAITS MODAL",
        "MESSAGE: Hardcore Mode buttons=[\"No (Recommended)\", \"Yes\"]",
    ] {
        assert!(
            checkpoints
                .dialogue_text
                .iter()
                .any(|line| line.starts_with(expected)),
            "missing {expected:?} in {:?}",
            checkpoints.dialogue_text
        );
    }
}
