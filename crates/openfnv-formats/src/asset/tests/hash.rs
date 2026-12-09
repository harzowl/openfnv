use crate::asset::hash::{file_hash, folder_hash};

#[test]
fn matches_known_folder_and_file_hashes() {
    // Values cross-checked with the separate UESP reference implementation.
    assert_eq!(folder_hash("textures\\effects"), 0x6dc9_e1b3_7410_7473);
    assert_eq!(file_hash("foo.dds"), Some(0x8ddb_a9c5_6603_efef));
    assert_eq!(file_hash("foo.nif"), Some(0x92cd_45fd_6603_ef6f));
    assert_eq!(file_hash("foo.kf"), Some(0x1711_e3e9_6603_6fef));
    assert_eq!(file_hash("foo.wav"), Some(0x9733_cf9e_e603_6f6f));
    assert_eq!(file_hash("doortemplate01.hkx"), Some(0x4e8c_8353_640e_3031));
    assert_eq!(file_hash("race_sex_menu.xml"), Some(0xfd13_78d6_720d_6e75));
}

#[test]
fn rejects_names_with_unusable_hashes() {
    assert_eq!(file_hash(""), None);
    assert_eq!(file_hash(&"a".repeat(260)), None);
    assert_eq!(file_hash(&format!("a.{}", "d".repeat(15))), None);
}
