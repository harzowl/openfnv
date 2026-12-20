//! Retail material and texture alpha checks.

use super::goodsprings_world;

#[test]
fn hair_texture_alpha_has_cut_and_kept_fragments() {
    let Some((_world, assets, _cell)) = goodsprings_world() else {
        return;
    };
    let bytes = assets
        .read_archive_path(r"textures\characters\hair\HairBalding.dds")
        .expect("HairBalding texture");
    let dds = openfnv_formats_dds::Dds::from_shared_bytes(bytes).expect("hair DDS");
    let image = dds.decode_base_rgba8().expect("decode hair alpha");
    let mut cut = 0usize;
    let mut kept = 0usize;

    for pixel in image.pixels().as_chunks::<4>().0 {
        if pixel[3] <= 0x80 {
            cut += 1;
        } else {
            kept += 1;
        }
    }

    assert!(cut > 50_000, "hair alpha cut {cut}");
    assert!(kept > 50_000, "hair alpha kept {kept}");
}
