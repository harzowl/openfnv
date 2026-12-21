//! Main-thread terrain LOD spawning, morph/fade updates and retirement.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use bevy::pbr::Material;
use bevy::prelude::*;
use openfnv_core::FormId;

use super::extract::PreparedLodChunk;
use super::material::TerrainLodMaterial;
use super::settings::DlodSettings;
use super::tree::{LodNodeKey, TextureCorner};

mod objects;
mod update;

#[cfg(test)]
pub(crate) use objects::ObjectBlockSegments;
pub(crate) use objects::{ObjectLodStream, stream_object_lod};
pub(crate) use update::{
    TerrainLodNoise, load_terrain_lod_noise, poll_terrain_lod, stream_terrain_lod,
};

#[cfg(test)]
pub(crate) use update::high_detail_uniform;

/// Meshes spawned per frame for later distant-land windows.
const LOD_SPAWN_PER_FRAME: usize = 4;

/// Meshes spawned per frame for the first distant-land window.
const INITIAL_LOD_SPAWN_PER_FRAME: usize = 16;

/// Retired chunks processed per frame.
const LOD_RETIRE_PER_FRAME: usize = 4;

/// Maximum hidden chunks and retiring image batches kept waiting.
const MAX_RETIRING_CHUNKS: usize = 64;

/// Extra seconds retired chunk images remain alive after their texture fade.
///
/// A quarter's texture fade runs for `uTerrainTextureFadeTime` and the retired
/// parent's images are still bound while that fade runs.
pub(super) const RETIRED_IMAGE_LINGER_PADDING_SECONDS: f32 = 0.5;

/// One spawned distant-land chunk and its asset handles.
struct SpawnedLodChunk {
    /// Quadtree node represented by this entity.
    node: LodNodeKey,

    /// Mesh entity.
    entity: Entity,

    /// Mesh asset handle.
    mesh: Handle<Mesh>,

    /// Material asset handle.
    material: Handle<TerrainLodMaterial>,

    /// Diffuse texture handle owned by this chunk.
    diffuse: Option<Handle<Image>>,

    /// Normal texture handle owned by this chunk.
    normal: Option<Handle<Image>>,

    /// Whether the entity is currently visible.
    visible: bool,

    /// Active fade from this node's parent chunk, when one is running.
    fade: Option<FadeState>,

    /// Whether this material currently has parent texture handles bound.
    parent_textures_active: bool,
}

/// One quarter's fade from its parent chunk's textures.
struct FadeState {
    /// Wall-clock start time in seconds.
    since: f32,

    /// Corner of this quarter in its parent's texture.
    offset: TextureCorner,

    /// Parent diffuse map sampled while the quarter fades in.
    parent_diffuse: Option<Handle<Image>>,

    /// Parent normal map sampled while the quarter fades in.
    parent_normal: Option<Handle<Image>>,
}

/// One prepared window being spawned under the per-frame budget.
struct TargetWindow {
    /// Requested leaf nodes that have terrain geometry.
    nodes: HashSet<LodNodeKey>,

    /// Prepared chunks that still need spawning.
    pending: VecDeque<Arc<PreparedLodChunk>>,
}

/// A hidden chunk waiting for budgeted entity/asset release.
struct RetiredLodChunk {
    /// Entity to despawn.
    entity: Entity,

    /// Mesh asset to remove.
    mesh: Handle<Mesh>,

    /// Material asset to remove.
    material: Handle<TerrainLodMaterial>,

    /// Texture handles released after the fade linger time.
    images: Vec<Handle<Image>>,
}

/// Texture handles waiting until fading quarters no longer sample them.
struct RetiringImages {
    /// Handles to remove from the image asset collection.
    handles: Vec<Handle<Image>>,

    /// Wall-clock time when removal is safe.
    release_at: f32,
}

/// Spawns one hidden mesh entity for a streamed scene chunk.
pub(super) fn spawn_hidden_mesh<M: Material>(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    material: Handle<M>,
) -> Entity {
    commands
        .spawn((
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::IDENTITY,
            Visibility::Hidden,
        ))
        .id()
}

/// Visible, spawning and retiring terrain LOD chunks.
#[derive(Resource, Default)]
pub(crate) struct TerrainLodStream {
    /// Worldspace owning the currently spawned chunks.
    worldspace: Option<FormId>,

    /// Spawned chunks by quadtree node.
    spawned: HashMap<LodNodeKey, SpawnedLodChunk>,

    /// Nodes currently visible from the last applied window.
    visible: HashSet<LodNodeKey>,

    /// New requested window being spawned.
    target: Option<TargetWindow>,

    /// Hidden chunks waiting for budgeted release.
    retiring: Vec<RetiredLodChunk>,

    /// Texture handles waiting for their fade readers to finish.
    retiring_images: Vec<RetiringImages>,

    /// Noise map handle last applied to materials.
    applied_noise: Option<Handle<Image>>,
}

impl TerrainLodStream {
    /// Replaces the requested window with a freshly prepared one.
    ///
    /// Returns the number of chunks that need spawning.
    fn set_target(
        &mut self,
        commands: &mut Commands,
        worldspace: Option<FormId>,
        chunks: Vec<Arc<PreparedLodChunk>>,
    ) -> usize {
        if worldspace != self.worldspace {
            let nodes: Vec<LodNodeKey> = self.spawned.keys().copied().collect();

            for node in nodes {
                self.retire_chunk(commands, node);
            }

            self.visible.clear();
            self.worldspace = worldspace;
        }

        let mut nodes = HashSet::new();
        let mut pending = VecDeque::new();

        for chunk in chunks {
            if chunk.is_empty() {
                continue;
            }

            nodes.insert(chunk.node);

            if !self.spawned.contains_key(&chunk.node) {
                pending.push_back(chunk);
            }
        }

        let entering = pending.len();
        self.target = Some(TargetWindow { nodes, pending });

        entering
    }

    /// Spawns prepared chunks for the pending target under the frame budget.
    fn spawn_pending(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<TerrainLodMaterial>,
        images: &mut Assets<Image>,
        noise: Option<Handle<Image>>,
    ) {
        let budget = if self.spawned.is_empty() && self.visible.is_empty() {
            INITIAL_LOD_SPAWN_PER_FRAME
        } else {
            LOD_SPAWN_PER_FRAME
        };
        let mut spawned = 0;

        while spawned < budget {
            let Some(chunk) = self
                .target
                .as_mut()
                .and_then(|target| target.pending.pop_front())
            else {
                break;
            };
            let node = chunk.node;
            let Some(mesh) = chunk.mesh.as_ref() else {
                continue;
            };
            let mesh_handle = meshes.add(mesh.clone());
            let diffuse = chunk
                .diffuse
                .as_ref()
                .map(|image| images.add(image.clone()));
            let normal = chunk.normal.as_ref().map(|image| images.add(image.clone()));
            let material_handle = materials.add(TerrainLodMaterial::new(
                diffuse.clone(),
                normal.clone(),
                noise.clone(),
            ));
            let entity = spawn_hidden_mesh(commands, mesh_handle.clone(), material_handle.clone());
            self.spawned.insert(
                node,
                SpawnedLodChunk {
                    node,
                    entity,
                    mesh: mesh_handle,
                    material: material_handle,
                    diffuse,
                    normal,
                    visible: false,
                    fade: None,
                    parent_textures_active: false,
                },
            );
            spawned += 1;
        }
    }

    /// Applies a fully spawned target window and starts quarter texture fades.
    fn apply_target(
        &mut self,
        commands: &mut Commands,
        settings: Option<&DlodSettings>,
        now: f32,
        keep_low_detail_terrain: bool,
    ) {
        let Some(target) = self.target.take() else {
            return;
        };

        if !target.pending.is_empty() {
            self.target = Some(target);

            return;
        }

        let new_visible: HashSet<LodNodeKey> = target
            .nodes
            .into_iter()
            .filter(|node| self.spawned.contains_key(node))
            .collect();
        let old_visible = self.visible.clone();
        let mut fades = Vec::new();

        for &node in &new_visible {
            if old_visible.contains(&node) {
                continue;
            }

            let Some(settings) = settings else {
                continue;
            };
            let Some(parent) = node.parent(settings) else {
                continue;
            };

            if !old_visible.contains(&parent) || new_visible.contains(&parent) {
                continue;
            }

            let Some(parent_chunk) = self.spawned.get(&parent) else {
                continue;
            };
            fades.push((
                node,
                node.offset_in_parent(parent),
                parent_chunk.diffuse.clone(),
                parent_chunk.normal.clone(),
            ));
        }

        for &node in &new_visible {
            let Some(chunk) = self.spawned.get_mut(&node) else {
                continue;
            };

            if !old_visible.contains(&node) {
                commands.entity(chunk.entity).insert(Visibility::Visible);
                chunk.visible = true;
                chunk.fade = None;
            }
        }

        for (node, offset, parent_diffuse, parent_normal) in fades {
            if let Some(chunk) = self.spawned.get_mut(&node) {
                chunk.fade = Some(FadeState {
                    since: now,
                    offset,
                    parent_diffuse,
                    parent_normal,
                });
            }
        }

        let keys: Vec<LodNodeKey> = self.spawned.keys().copied().collect();

        for node in keys {
            if new_visible.contains(&node) {
                continue;
            }

            let keep_hidden = keep_low_detail_terrain
                && settings.is_some_and(|settings| node.level == settings.max_level);

            if keep_hidden {
                if let Some(chunk) = self.spawned.get_mut(&node) {
                    if chunk.visible {
                        commands.entity(chunk.entity).insert(Visibility::Hidden);
                        chunk.visible = false;
                    }

                    chunk.fade = None;
                }

                continue;
            }

            self.retire_chunk(commands, node);
        }

        self.visible = new_visible;
    }

    /// Hides one spawned chunk and queues its assets for release.
    fn retire_chunk(&mut self, commands: &mut Commands, node: LodNodeKey) {
        let Some(chunk) = self.spawned.remove(&node) else {
            return;
        };
        commands.entity(chunk.entity).insert(Visibility::Hidden);

        let mut images = Vec::new();

        if let Some(handle) = chunk.diffuse {
            images.push(handle);
        }

        if let Some(handle) = chunk.normal {
            images.push(handle);
        }

        self.retiring.push(RetiredLodChunk {
            entity: chunk.entity,
            mesh: chunk.mesh,
            material: chunk.material,
            images,
        });
    }

    /// Releases hidden chunks under the retire budget.
    fn retire_pending(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<TerrainLodMaterial>,
        images: &mut Assets<Image>,
        now: f32,
        image_linger_seconds: f32,
    ) {
        while self.retiring.len() > MAX_RETIRING_CHUNKS {
            let chunk = self.retiring.remove(0);
            commands.entity(chunk.entity).despawn();
            meshes.remove(chunk.mesh.id());
            materials.remove(chunk.material.id());

            for handle in chunk.images {
                images.remove(handle.id());
            }
        }

        let count = self.retiring.len().min(LOD_RETIRE_PER_FRAME);
        let retired: Vec<_> = self.retiring.drain(..count).collect();

        for chunk in retired {
            commands.entity(chunk.entity).despawn();
            meshes.remove(chunk.mesh.id());
            materials.remove(chunk.material.id());

            if !chunk.images.is_empty() {
                self.retiring_images.push(RetiringImages {
                    handles: chunk.images,
                    release_at: now + image_linger_seconds,
                });
            }
        }

        while self.retiring_images.len() > MAX_RETIRING_CHUNKS {
            let batch = self.retiring_images.remove(0);

            for handle in batch.handles {
                images.remove(handle.id());
            }
        }

        self.retiring_images.retain(|batch| {
            if now < batch.release_at {
                return true;
            }

            for handle in &batch.handles {
                images.remove(handle.id());
            }

            false
        });
    }

    /// Returns whether the given node is currently visible (diagnostics/tests).
    #[cfg(test)]
    pub(crate) fn visible_nodes(&self) -> &HashSet<LodNodeKey> {
        &self.visible
    }

    /// Returns spawned nodes for diagnostics and tests.
    #[cfg(test)]
    pub(crate) fn spawned_nodes(&self) -> impl Iterator<Item = LodNodeKey> + '_ {
        self.spawned.keys().copied()
    }
}
