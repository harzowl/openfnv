//! Distant-object block asset spawning and release.

use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::prelude::*;

use super::super::spawn_hidden_mesh;
use super::{ObjectBlockRecord, RetiredObjectBlock, SpawnedObjectBlock, SpawnedObjectSegment};
use crate::material::world::WorldMaterial;
use crate::scene::fade::AlphaFade;
use crate::terrain_lod::objects::PreparedObjectBlock;

impl SpawnedObjectBlock {
    /// Spawns one prepared block's materials and segment entities.
    pub(super) fn spawn(
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<WorldMaterial>,
        images: &mut Assets<Image>,
        block: &PreparedObjectBlock,
        coverage: bool,
    ) -> Self {
        let mut block_materials = Vec::with_capacity(block.materials.len());
        let mut block_images = Vec::with_capacity(block.materials.len());

        for prepared in &block.materials {
            let mut material = prepared.material.clone();
            let image = prepared
                .image
                .as_ref()
                .map(|image| images.add(image.clone()));

            if let Some(image) = image.as_ref() {
                material.base_mut().base_color_texture = Some(image.clone());
                material.set_base_color(Color::WHITE);
            }

            material.set_coverage_enabled(coverage);
            material.set_fade_alpha(0.0);
            block_materials.push(materials.add(material));
            block_images.push(image);
        }

        let mut segments = Vec::with_capacity(block.segments.len());
        let mut segment_meshes = Vec::with_capacity(block.segments.len());

        for segment in &block.segments {
            let Some(material_handle) = block_materials.get(segment.material.index()) else {
                continue;
            };
            let mesh_handle = meshes.add(segment.mesh.clone());
            let entity = spawn_hidden_mesh(commands, mesh_handle.clone(), material_handle.clone());
            segments.push(SpawnedObjectSegment {
                entity,
                cell: segment.cell,
                visible: false,
            });
            segment_meshes.push(mesh_handle);
        }

        Self {
            record: ObjectBlockRecord::new(
                segments,
                segment_meshes,
                block_materials,
                block_images,
                AlphaFade::hidden(),
            ),
        }
    }
}

/// Despawns one hidden block and removes every asset it owns.
pub(super) fn release_object_block(
    commands: &mut Commands,
    block: RetiredObjectBlock,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<WorldMaterial>,
    images: &mut Assets<Image>,
) {
    for segment in block.record.segments {
        commands.entity(segment.entity).despawn();
    }

    for handle in block.record.meshes {
        meshes.remove(handle.id());
    }

    for handle in block.record.materials {
        materials.remove(handle.id());
    }

    for handle in block.record.images.into_iter().flatten() {
        images.remove(handle.id());
    }
}
