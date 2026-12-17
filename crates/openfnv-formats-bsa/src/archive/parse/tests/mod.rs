use std::io::Cursor;

use super::*;

const ARCHIVE: &str = "synthetic.bsa";

fn folder_header() -> Header {
    Header {
        version: 0x68,
        archive_flags: 0x1,
        content_flags: 0,
        folder_count: 1,
        file_count: 1,
        folder_name_bytes: 1,
        file_name_bytes: 0,
    }
}

#[test]
fn empty_folder_name_is_accepted() {
    let mut input = Cursor::new(vec![0u8]);

    let name = read_folder_name(&mut input, Path::new(ARCHIVE), &folder_header())
        .expect("empty folder name");

    assert_eq!(name.as_deref(), Some(""));
}

#[test]
fn file_names_stop_at_the_declared_count() {
    let bytes = b"first.dds\0second.dds\0\0\0";

    let names = split_file_names(Path::new(ARCHIVE), bytes, 2).expect("split names");

    assert_eq!(
        names,
        vec![b"first.dds".as_slice(), b"second.dds".as_slice()]
    );
}

#[test]
fn file_names_reject_data_past_the_padding() {
    let bytes = b"first.dds\0extra";

    let error = split_file_names(Path::new(ARCHIVE), bytes, 1).expect_err("extra data");

    assert!(error.to_string().contains("after the last name"));
}

#[test]
fn file_names_reject_a_truncated_table() {
    let bytes = b"first.dds";

    let error = split_file_names(Path::new(ARCHIVE), bytes, 1).expect_err("truncated");

    assert!(error.to_string().contains("truncated"));
}

#[test]
fn file_names_reject_a_count_larger_than_the_table() {
    let error =
        split_file_names(Path::new(ARCHIVE), b"a\0", u32::MAX).expect_err("oversized count");

    assert!(error.to_string().contains("truncated"));
}
