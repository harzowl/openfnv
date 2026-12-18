//! Main-thread distant-object block spawning, segment hiding and retirement.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::prelude::*;
use openfnv_core::FormId;

use super::super::objects::{ObjectBlockKey, PreparedObjectBlock};
use super::spawn_hidden_mesh;
use crate::SessionHost;
use crate::material::world::WorldMaterial;
use crate::settings::RenderSettings;

/// Distant-object blocks spawned per frame after the first window.
const OBJECT_BLOCK_SPAWN_PER_FRAME: usize = 1;

/// Distant-object blocks spawned per frame for the first window.
const INITIAL_OBJECT_BLOCK_SPAWN_PER_FRAME: usize = 8;

/// Retired distant-object blocks released per frame.
const OBJECT_BLOCK_RETIRE_PER_FRAME: usize = 2;

/// Maximum hidden object blocks allowed to wait for retirement.
const MAX_RETIRING_OBJECT_BLOCKS: usize = 64;

/// One spawned segment entity of a distant-object block.
struct SpawnedObjectSegment {
    /// Mesh entity.
    entity: Entity,

    /// Cell replaced by loaded statics, or `None` for an unsegmented shape.
    cell: Option<(i32, i32)>,

    /// Whether the entity is currently visible.
    visible: bool,
}

/// One spawned distant-object block and its shared assets.
struct SpawnedObjectBlock {
    /// Entities for the block's segments.
    segments: Vec<SpawnedObjectSegment>,

    /// Segment mesh handles.
    meshes: Vec<Handle<Mesh>>,

    /// Shared block material.
    material: Handle<WorldMaterial>,

    /// Shared building-atlas image.
    image: Option<Handle<Image>>,
}

/// One hidden distant-object block waiting for asset release.
struct RetiredObjectBlock {
    /// Entities to despawn.
    segments: Vec<SpawnedObjectSegment>,

    /// Mesh handles to release.
    meshes: Vec<Handle<Mesh>>,

    /// Material handle to release.
    material: Handle<WorldMaterial>,

    /// Atlas image handle to release.
    image: Option<Handle<Image>>,
}

impl SpawnedObjectBlock {
    /// Converts a spawned block into its retirement record.
    fn into_retired(self) -> RetiredObjectBlock {
        RetiredObjectBlock {
            segments: self.segments,
            meshes: self.meshes,
            material: self.material,
            image: self.image,
        }
    }
}

/// Segment-cell visibility tuples returned by the test accessor.
#[cfg(test)]
type ObjectBlockSegments = Vec<(Option<(i32, i32)>, bool)>;

/// Loaded full-detail cell square used to hide object-block segments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct LoadedWindow {
    /// Player cell grid X.
    cell_x: i32,

    /// Player cell grid Y.
    cell_y: i32,

    /// Loaded cell radius around the player cell.
    radius: i32,
}

impl LoadedWindow {
    /// Returns whether a segment cell is covered by loaded full-detail cells.
    fn contains(self, cell: (i32, i32)) -> bool {
        (cell.0 - self.cell_x).abs() <= self.radius && (cell.1 - self.cell_y).abs() <= self.radius
    }
}

/// Despawns one hidden block and removes every asset it owns.
fn release_object_block(
    commands: &mut Commands,
    block: RetiredObjectBlock,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<WorldMaterial>,
    images: &mut Assets<Image>,
) {
    for segment in block.segments {
        commands.entity(segment.entity).despawn();
    }

    for handle in block.meshes {
        meshes.remove(handle.id());
    }

    materials.remove(block.material.id());

    if let Some(handle) = block.image {
        images.remove(handle.id());
    }
}

/// Active, pending and retiring distant-object blocks.
#[derive(Resource, Default)]
pub(crate) struct ObjectLodStream {
    /// Worldspace owning the current blocks.
    worldspace: Option<FormId>,

    /// Spawned blocks by key.
    current: HashMap<ObjectBlockKey, SpawnedObjectBlock>,

    /// Block keys wanted by the latest target.
    desired: HashSet<ObjectBlockKey>,

    /// Prepared blocks waiting for the spawn budget.
    pending: VecDeque<Arc<PreparedObjectBlock>>,

    /// Hidden blocks waiting for the retire budget.
    retiring: VecDeque<RetiredObjectBlock>,
}

impl ObjectLodStream {
    /// Installs a new distant-object block window.
    pub(super) fn set_target(
        &mut self,
        worldspace: Option<FormId>,
        blocks: Vec<Arc<PreparedObjectBlock>>,
    ) {
        if worldspace != self.worldspace {
            let current = std::mem::take(&mut self.current);

            for (_, block) in current {
                self.retiring.push_back(block.into_retired());
            }

            self.pending.clear();
            self.desired.clear();
            self.worldspace = worldspace;
        }

        let desired: HashSet<ObjectBlockKey> = blocks
            .iter()
            .filter(|block| !block.is_empty())
            .map(|block| block.key)
            .collect();
        self.pending.retain(|block| desired.contains(&block.key));

        let mut queued: HashSet<ObjectBlockKey> =
            self.pending.iter().map(|block| block.key).collect();

        for block in blocks {
            if block.is_empty() {
                continue;
            }

            let key = block.key;

            if self.current.contains_key(&key) || queued.contains(&key) {
                continue;
            }

            queued.insert(key);
            self.pending.push_back(block);
        }

        let remove: Vec<ObjectBlockKey> = self
            .current
            .keys()
            .copied()
            .filter(|key| !desired.contains(key))
            .collect();

        for key in remove {
            if let Some(block) = self.current.remove(&key) {
                self.retiring.push_back(block.into_retired());
            }
        }

        self.desired = desired;
    }

    /// Spawns pending blocks under the frame budget.
    fn spawn_pending(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<WorldMaterial>,
        images: &mut Assets<Image>,
        coverage: bool,
    ) {
        let budget = if self.current.is_empty() {
            INITIAL_OBJECT_BLOCK_SPAWN_PER_FRAME
        } else {
            OBJECT_BLOCK_SPAWN_PER_FRAME
        };
        let mut spawned = 0;

        while spawned < budget {
            let Some(block) = self.pending.pop_front() else {
                break;
            };

            if !self.desired.contains(&block.key) {
                continue;
            }

            let Some(mut material) = block.material.clone() else {
                continue;
            };
            let image = block.image.as_ref().map(|image| images.add(image.clone()));

            if let Some(image) = image.as_ref() {
                material.base_mut().base_color_texture = Some(image.clone());
                material.set_base_color(Color::WHITE);
            }

            material.set_coverage_enabled(coverage);

            let material_handle = materials.add(material);
            let mut segments = Vec::with_capacity(block.segments.len());
            let mut segment_meshes = Vec::with_capacity(block.segments.len());

            for segment in &block.segments {
                let mesh_handle = meshes.add(segment.mesh.clone());
                let entity =
                    spawn_hidden_mesh(commands, mesh_handle.clone(), material_handle.clone());
                segments.push(SpawnedObjectSegment {
                    entity,
                    cell: segment.cell,
                    visible: false,
                });
                segment_meshes.push(mesh_handle);
            }

            self.current.insert(
                block.key,
                SpawnedObjectBlock {
                    segments,
                    meshes: segment_meshes,
                    material: material_handle,
                    image,
                },
            );
            spawned += 1;
        }
    }

    /// Shows segments over unloaded cells and hides those over loaded cells.
    fn update_visibility(
        &mut self,
        host: Option<&SessionHost>,
        radius: i32,
        visibility: &mut Query<&mut Visibility>,
    ) {
        let loaded = host.and_then(|host| {
            let session = host.session.as_ref()?;
            let grid = session.with_world(|world| world.cell(session.cell())?.grid())?;

            Some(LoadedWindow {
                cell_x: grid.x,
                cell_y: grid.y,
                radius,
            })
        });

        for block in self.current.values_mut() {
            for segment in &mut block.segments {
                let show = !segment
                    .cell
                    .is_some_and(|cell| loaded.is_some_and(|window| window.contains(cell)));

                if show != segment.visible
                    && let Ok(mut visibility) = visibility.get_mut(segment.entity)
                {
                    *visibility = if show {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    };
                    segment.visible = show;
                }
            }
        }
    }

    /// Releases retired blocks under the frame budget.
    fn retire_pending(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<WorldMaterial>,
        images: &mut Assets<Image>,
    ) {
        while self.retiring.len() > MAX_RETIRING_OBJECT_BLOCKS {
            if let Some(block) = self.retiring.pop_front() {
                release_object_block(commands, block, meshes, materials, images);
            }
        }

        for _ in 0..OBJECT_BLOCK_RETIRE_PER_FRAME {
            let Some(block) = self.retiring.pop_front() else {
                break;
            };

            release_object_block(commands, block, meshes, materials, images);
        }
    }

    /// Returns spawned block keys for tests.
    #[cfg(test)]
    pub(crate) fn spawned_blocks(&self) -> HashSet<ObjectBlockKey> {
        self.current.keys().copied().collect()
    }

    /// Returns one block's segment cells and current visibility for tests.
    #[cfg(test)]
    pub(crate) fn block_segments(&self, key: ObjectBlockKey) -> Option<ObjectBlockSegments> {
        self.current.get(&key).map(|block| {
            block
                .segments
                .iter()
                .map(|segment| (segment.cell, segment.visible))
                .collect()
        })
    }

    /// Returns the number of stored segment entities for tests.
    #[cfg(test)]
    pub(crate) fn segment_count(&self) -> usize {
        self.current
            .values()
            .map(|block| block.segments.len())
            .sum()
    }

    /// Returns whether a block key still owns a shared material handle.
    #[cfg(test)]
    pub(crate) fn block_material(&self, key: ObjectBlockKey) -> Option<Handle<WorldMaterial>> {
        self.current.get(&key).map(|block| block.material.clone())
    }
}

/// Mesh, material and image assets touched while streaming object blocks.
#[derive(SystemParam)]
pub(crate) struct ObjectLodAssets<'w> {
    /// Object block segment meshes.
    pub(crate) meshes: ResMut<'w, Assets<Mesh>>,

    /// Object block shared materials.
    pub(crate) materials: ResMut<'w, Assets<WorldMaterial>>,

    /// Object block atlas images.
    pub(crate) images: ResMut<'w, Assets<Image>>,
}

/// Spawns, updates visibility of and retires distant-object blocks.
pub(crate) fn stream_object_lod(
    mut commands: Commands,
    mut stream: ResMut<ObjectLodStream>,
    mut assets: ObjectLodAssets,
    mut visibility: Query<&mut Visibility>,
    settings: Option<Res<RenderSettings>>,
    host: Option<Res<SessionHost>>,
) {
    let coverage = settings
        .as_deref()
        .is_some_and(RenderSettings::transparency_coverage);
    let radius = settings.as_deref().map_or(2, RenderSettings::cell_radius);

    stream.spawn_pending(
        &mut commands,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
        coverage,
    );
    stream.update_visibility(host.as_deref(), radius, &mut visibility);
    stream.retire_pending(
        &mut commands,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
    );
}
