//! Synthetic conversion tests for NIF, DDS, and terrain.

mod support;

use bevy::image::{ImageAddressMode, ImageSampler};
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use openfnv_engine::{
    AssetConversion, LandscapeTextures, TerrainMaterial, TextureUse, image_from_dds,
};
use openfnv_formats::FormId;
use openfnv_formats::asset::AssetSource;
use openfnv_formats::dds::{DdsFormat, DdsImage, DdsLevel};
use openfnv_formats::nif::{AlphaState, CullMode, NifMaterial, NifScene};
use openfnv_formats::terrain::Quadrant;

use support::{TempData, asset_path, checker_dds, flat_terrain, quad_scene};

const DDS_IMAGE_SIDE: u32 = 2;
const DDS_IMAGE_BYTES: usize = (DDS_IMAGE_SIDE * DDS_IMAGE_SIDE * 4) as usize;

const QUADRANT_VERTICES: usize = 17 * 17;
const QUADRANT_INDICES: usize = 16 * 16 * 6;

const BASE_TEXTURE: &str = "textures\\base.dds";
const NORMAL_TEXTURE: &str = "textures\\normal.dds";
const TERRAIN_TEXTURE: &str = "textures\\terrain.dds";
const LANDSCAPE_TEXTURE: u32 = 0x0000_0300;

#[test]
fn nif_references_share_mesh_and_material_handles() {
    let data = TempData::new();
    let scene = nif_scene(None, None);
    let (world, first, second) = two_references(&scene, &data);

    assert_eq!(first.mesh, second.mesh);
    assert_eq!(first.material.handle, second.material.handle);
    assert_eq!(world.meshes.len(), 1);
    assert_eq!(world.materials.len(), 1);
}

#[test]
fn nif_converts_axis_and_surface_state() {
    let data = TempData::new();
    let source = data.source();
    let scene = nif_scene(None, None);
    let mut conversion = AssetConversion::default();
    let mut world = WorldAssets::default();
    let converted = convert(&mut conversion, &mut world, &source, &scene);
    let shaped = converted.roots[0].mesh.as_ref().expect("shape has a mesh");
    let mesh = world.meshes.get(&shaped.mesh).expect("mesh is stored");
    let Some(bevy::mesh::VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        panic!("positions should be Float32x3");
    };

    assert_eq!(positions[0], [-2.0, -2.0, 0.0]);
    assert_eq!(shaped.bounds.min, Vec3A::new(-2.0, -2.0, 0.0));
    assert_eq!(shaped.material.surface.alpha_mode, AlphaMode::Mask(1.0));
    assert_eq!(shaped.material.surface.cull_mode, None);
    assert!(shaped.material.surface.depth_test);
    assert!(!shaped.material.surface.depth_write);
}

#[test]
fn tangents_are_generated_only_for_normal_maps() {
    let data = TempData::new();
    let source = data.source();
    let mut conversion = AssetConversion::default();
    let mut world = WorldAssets::default();

    let plain = nif_scene(None, None);
    let plain = convert(&mut conversion, &mut world, &source, &plain);
    let plain = plain.roots[0].mesh.as_ref().expect("shape has a mesh");
    let plain_mesh = world.meshes.get(&plain.mesh).expect("mesh is stored");
    assert!(plain_mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_none());

    let mut conversion = AssetConversion::default();
    let mapped = nif_scene(None, Some(NORMAL_TEXTURE.to_string()));
    let mapped = convert(&mut conversion, &mut world, &source, &mapped);
    let mapped = mapped.roots[0].mesh.as_ref().expect("shape has a mesh");
    let mapped_mesh = world.meshes.get(&mapped.mesh).expect("mesh is stored");
    assert!(mapped_mesh.attribute(Mesh::ATTRIBUTE_TANGENT).is_some());
}

#[test]
fn repeated_texture_path_reuses_one_image() {
    let data = TempData::new();
    data.write(BASE_TEXTURE, &checker_dds(16));

    let scene = nif_scene(Some(BASE_TEXTURE.to_string()), None);
    let (world, first, second) = two_references(&scene, &data);
    let first_texture = world
        .materials
        .get(&first.material.handle)
        .and_then(|material| material.base_color_texture.clone())
        .expect("material has a base texture");
    let second_texture = world
        .materials
        .get(&second.material.handle)
        .and_then(|material| material.base_color_texture.clone())
        .expect("material has a base texture");

    assert_eq!(first_texture, second_texture);
    assert_eq!(world.images.len(), 1);
}

#[test]
fn dds_slots_choose_srgb_or_linear() {
    let image = synthetic_image();
    let srgb = [
        TextureUse::Colour,
        TextureUse::Glow,
        TextureUse::Environment,
    ];
    let linear = [
        TextureUse::NormalGloss,
        TextureUse::Height,
        TextureUse::EnvironmentMask,
        TextureUse::Specular,
    ];

    for use_kind in srgb {
        let converted = image_from_dds(&image, use_kind).expect("image converts");
        assert_eq!(
            converted.texture_descriptor.format,
            TextureFormat::Rgba8UnormSrgb
        );
    }

    for use_kind in linear {
        let converted = image_from_dds(&image, use_kind).expect("image converts");
        assert_eq!(
            converted.texture_descriptor.format,
            TextureFormat::Rgba8Unorm
        );
    }
}

#[test]
fn compressed_images_upload_the_stored_blocks() {
    let block = vec![0x5A; 8];
    let image = DdsImage {
        width: 4,
        height: 4,
        format: DdsFormat::Bc1,
        has_alpha: false,
        levels: vec![DdsLevel {
            width: 4,
            height: 4,
            data: block.clone(),
        }],
    };

    let colour = image_from_dds(&image, TextureUse::Colour).expect("colour image");
    let normal = image_from_dds(&image, TextureUse::NormalGloss).expect("normal image");

    assert_eq!(
        colour.texture_descriptor.format,
        TextureFormat::Bc1RgbaUnormSrgb
    );
    assert_eq!(
        normal.texture_descriptor.format,
        TextureFormat::Bc1RgbaUnorm
    );
    assert_eq!(colour.data.as_deref(), Some(block.as_slice()));
}

#[test]
fn dds_images_repeat_uvs() {
    let image = synthetic_image();

    let converted = image_from_dds(&image, TextureUse::Colour).expect("image converts");
    let ImageSampler::Descriptor(descriptor) = converted.sampler else {
        panic!("DDS images should set an explicit sampler");
    };

    assert_eq!(descriptor.address_mode_u, ImageAddressMode::Repeat);
    assert_eq!(descriptor.address_mode_v, ImageAddressMode::Repeat);
    assert_eq!(descriptor.address_mode_w, ImageAddressMode::Repeat);
}

#[test]
fn terrain_builds_four_quadrants_and_shares_textures() {
    let (converted, world) = convert_flat_terrain(0);

    assert_eq!(converted.quadrants.len(), 4);
    assert_eq!(converted.quadrants[0].quadrant, Quadrant::BottomLeft);
    assert_eq!(converted.quadrants[0].weights.len(), 2);
    assert_eq!(world.meshes.len(), 4);
    assert_eq!(world.terrain_materials.len(), 4);
    assert_eq!(world.images.len(), 9);
    assert_eq!(
        converted.quadrants[0].bounds.min,
        Vec3A::new(-2048.0, 0.0, 0.0)
    );

    let mesh = world
        .meshes
        .get(&converted.quadrants[0].mesh)
        .expect("quadrant mesh is stored");
    assert_eq!(mesh.count_vertices(), QUADRANT_VERTICES);
    assert_eq!(
        mesh.indices().expect("quadrant has indices").len(),
        QUADRANT_INDICES
    );

    let uvs = mesh
        .attribute(Mesh::ATTRIBUTE_UV_0)
        .expect("quadrant has uvs");
    let VertexAttributeValues::Float32x2(values) = uvs else {
        panic!("quadrant uvs should be two floats");
    };
    let max = values.iter().flatten().copied().fold(f32::MIN, f32::max);
    assert!(max > 1.0, "landscape uvs should tile, max was {max}");
}

#[test]
fn hidden_quadrants_are_not_converted() {
    let (converted, world) = convert_flat_terrain(Quadrant::BottomLeft.hidden_flag());

    assert_eq!(converted.quadrants.len(), 3);
    assert_eq!(world.terrain_materials.len(), 3);
}

/// Converts one textured flat cell with optional hidden quadrants.
fn convert_flat_terrain(hidden: u32) -> (openfnv_engine::ConvertedTerrain, WorldAssets) {
    let data = TempData::new();
    data.write(TERRAIN_TEXTURE, &checker_dds(16));

    let source = data.source();
    let terrain = flat_terrain(FormId::from_raw(LANDSCAPE_TEXTURE));
    let mut textures = LandscapeTextures::default();
    textures.insert(FormId::from_raw(LANDSCAPE_TEXTURE), TERRAIN_TEXTURE);

    let mut conversion = AssetConversion::default();
    let mut world = WorldAssets::default();
    let converted = conversion.convert_terrain(
        &terrain,
        &textures,
        &source,
        hidden,
        openfnv_engine::TerrainAssets {
            meshes: &mut world.meshes,
            materials: &mut world.terrain_materials,
            images: &mut world.images,
        },
    );

    (converted, world)
}

fn two_references(
    scene: &NifScene,
    data: &TempData,
) -> (
    WorldAssets,
    openfnv_engine::ConvertedMesh,
    openfnv_engine::ConvertedMesh,
) {
    let source = data.source();
    let mut conversion = AssetConversion::default();
    let mut world = WorldAssets::default();
    let first = convert(&mut conversion, &mut world, &source, scene);
    let second = convert(&mut conversion, &mut world, &source, scene);
    let first = first.roots[0].mesh.clone().expect("shape has a mesh");
    let second = second.roots[0].mesh.clone().expect("shape has a mesh");

    (world, first, second)
}

fn convert(
    conversion: &mut AssetConversion,
    world: &mut WorldAssets,
    source: &AssetSource,
    scene: &NifScene,
) -> openfnv_engine::ConvertedNif {
    conversion.convert_nif(
        &asset_path(BASE_TEXTURE),
        scene,
        source,
        &mut world.meshes,
        &mut world.materials,
        &mut world.images,
    )
}

#[derive(Default)]
struct WorldAssets {
    meshes: Assets<Mesh>,
    materials: Assets<StandardMaterial>,
    terrain_materials: Assets<TerrainMaterial>,
    images: Assets<Image>,
}

fn nif_scene(base_texture: Option<String>, normal_texture: Option<String>) -> NifScene {
    let material = NifMaterial {
        base_texture,
        normal_texture,
        alpha_state: AlphaState {
            alpha_test: true,
            threshold: 255,
            ..default()
        },
        cull_mode: CullMode::None,
        depth_state: openfnv_formats::nif::DepthState {
            test: true,
            write: false,
            ..default()
        },
        unlit: true,
        ..default()
    };

    quad_scene(material, 0.0)
}

fn synthetic_image() -> DdsImage {
    DdsImage {
        width: DDS_IMAGE_SIDE,
        height: DDS_IMAGE_SIDE,
        format: DdsFormat::Rgba8,
        has_alpha: true,
        levels: vec![DdsLevel {
            width: DDS_IMAGE_SIDE,
            height: DDS_IMAGE_SIDE,
            data: vec![64; DDS_IMAGE_BYTES],
        }],
    }
}
