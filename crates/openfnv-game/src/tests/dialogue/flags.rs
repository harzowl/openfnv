//! Dialogue flag and topic bit accessor tests.

use openfnv_data::{DialogueInfo, DialogueInfoData, DialogueTopic};

#[test]
fn dialogue_flag_accessors_use_retail_info_and_topic_bits() {
    assert!(DialogueInfoData::decode(&[0, 0, 1, 0]).flags & 1 != 0);

    let goodbye = DialogueInfo {
        data: DialogueInfoData::decode(&[0, 0, 1, 0]),
        ..DialogueInfo::default()
    };
    let random = DialogueInfo {
        data: DialogueInfoData::decode(&[0, 0, 2, 0]),
        ..DialogueInfo::default()
    };
    let darken = DialogueInfo {
        data: DialogueInfoData::decode(&[0, 0, 0, 2]),
        ..DialogueInfo::default()
    };

    assert!(goodbye.is_goodbye());
    assert!(!goodbye.is_random());
    assert!(random.is_random());
    assert!(!random.is_goodbye());
    assert!(!darken.is_random());
    assert!(!darken.is_goodbye());

    let top_level = DialogueTopic {
        flags: 0x0002,
        ..DialogueTopic::default()
    };
    let rumors = DialogueTopic {
        flags: 0x0001,
        ..DialogueTopic::default()
    };

    assert!(top_level.is_top_level());
    assert!(!top_level.is_remapped_rumors());
    assert!(rumors.is_remapped_rumors());
    assert!(!rumors.is_top_level());
}
