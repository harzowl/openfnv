use super::*;

#[test]
fn splits_and_recombines_a_form_id() {
    let id = FormId::from_raw(0x12ab_cdef);

    assert_eq!(id.plugin_id(), PluginId::from_raw(0x12));
    assert_eq!(id.object_id(), ObjectId::from_raw(0x00ab_cdef));
    assert_eq!(id.raw(), 0x12ab_cdef);
    assert_eq!(FormId::from_parts(id.plugin_id(), id.object_id()), id);
}

#[test]
fn masks_the_object_id_to_24_bits() {
    assert_eq!(ObjectId::from_raw(0xffff_ffff).raw(), 0x00ff_ffff);

    let id = FormId::from_parts(PluginId::from_raw(1), ObjectId::from_raw(0xffff_ffff));

    assert_eq!(id.raw(), 0x01ff_ffff);
}

#[test]
fn resolved_ids_use_the_same_layout() {
    let id = ResolvedFormId::from_parts(PluginId::from_raw(3), ObjectId::from_raw(0x0000_0800));

    assert_eq!(id.raw(), 0x0300_0800);
    assert_eq!(id.object_id(), ObjectId::from_raw(0x0000_0800));
}
