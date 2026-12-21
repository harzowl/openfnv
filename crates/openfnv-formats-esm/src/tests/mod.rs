//! Tests for the plugin reader.
//!
//! Synthetic plugins exercise the container without game files. The retail
//! tests run only when `OPENFNV_GAME_DATA_DIR` points at an owned install.

mod container;
mod discovery;
mod hardening;
mod load_order;
mod retail;

pub(crate) mod synthetic;

use tempfile::TempDir;

use self::synthetic::{HeaderSpec, header};
use crate::plugin::Plugin;
use crate::record::header::PluginHeader;
use crate::record::signature::{RecordFlags, Signature};
use openfnv_core::{FormId, ObjectId, PluginId};

fn signature(value: &[u8; 4]) -> Signature {
    let [first, second, third, fourth] = *value;

    Signature::new(first, second, third, fourth)
}

fn flags(raw: u32) -> RecordFlags {
    RecordFlags::from_raw(raw)
}

#[test]
fn reads_the_reference_initial_disabled_flag() {
    assert!(flags(0x0000_0800).is_initially_disabled());
    assert!(!flags(0).is_initially_disabled());
    assert!(!flags(0x0000_0400).is_initially_disabled());
}

fn form(raw: u32) -> FormId {
    FormId::from_raw(raw)
}

fn open(name: &str, bytes: Vec<u8>) -> (TempDir, Plugin) {
    let temp = openfnv_test_support::write_temp(name, &bytes);
    let plugin = Plugin::open(&temp.path).expect("open plugin");

    (temp.directory, plugin)
}

fn spec(flags_raw: u32) -> HeaderSpec {
    HeaderSpec {
        flags: flags(flags_raw),
        version: 1.34,
        record_count: 0,
        next_object_id: 0,
        form_version: 2,
        masters: Vec::new(),
        author: None,
        description: None,
    }
}

fn hdr(flags_raw: u32, record_count: u32, next_object_id: u32) -> Vec<u8> {
    let mut value = spec(flags_raw);
    value.record_count = record_count;
    value.next_object_id = next_object_id;

    header(value)
}

fn with_masters(masters: &[&str]) -> HeaderSpec {
    HeaderSpec {
        masters: masters
            .iter()
            .map(|name| ((*name).to_string(), 0))
            .collect(),
        ..spec(0)
    }
}

fn assert_retail_header(header: &PluginHeader) {
    assert!((header.hedr.version - 1.34).abs() < 1e-5);
    assert_eq!(header.hedr.record_count, 542_016);
    assert_eq!(header.hedr.next_object_id, 0xff17_ba48);
    assert_eq!(header.tail.form_version, 2);
    assert_eq!(header.author.as_deref(), Some("ipely"));
    assert!(header.masters.is_empty());
    assert!(header.is_master());
}

fn open_header(value: HeaderSpec) -> (TempDir, Plugin) {
    open("test.esp", header(value))
}

fn open_body(body: Vec<u8>) -> (TempDir, Plugin) {
    open("test.esp", [hdr(0, 0, 0), body].concat())
}
