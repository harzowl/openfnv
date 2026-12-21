//! Main-thread distant-object block spawning, segment hiding and retirement.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use bevy::ecs::system::SystemParam;
use bevy::image::Image;
use bevy::mesh::Mesh;
use bevy::prelude::*;
use openfnv_core::FormId;

use super::super::objects::{CellCoordinate, ObjectBlockKey, PreparedObjectBlock};
use crate::SessionHost;
use crate::material::world::WorldMaterial;
use crate::scene::fade::AlphaFade;
use crate::settings::RenderSettings;
use assets::release_object_block;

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
    cell: Option<CellCoordinate>,

    /// Whether the entity is currently visible.
    visible: bool,
}

/// Segment entities and owned assets shared by spawned and retiring blocks.
struct ObjectBlockRecord {
    /// Entities for the block's segments.
    segments: Vec<SpawnedObjectSegment>,

    /// Segment mesh handles.
    meshes: Vec<Handle<Mesh>>,

    /// Shared shape materials in prepared-material order.
    materials: Vec<Handle<WorldMaterial>>,

    /// Shape atlas images in prepared-material order.
    images: Vec<Option<Handle<Image>>>,

    /// Short fade state for appearing or leaving the block window.
    fade: AlphaFade,
}

impl ObjectBlockRecord {
    /// Builds a block record from its spawned entities and owned assets.
    fn new(
        segments: Vec<SpawnedObjectSegment>,
        meshes: Vec<Handle<Mesh>>,
        materials: Vec<Handle<WorldMaterial>>,
        images: Vec<Option<Handle<Image>>>,
        fade: AlphaFade,
    ) -> Self {
        Self {
            segments,
            meshes,
            materials,
            images,
            fade,
        }
    }
}

/// One spawned distant-object block and its shared assets.
struct SpawnedObjectBlock {
    /// Segment entities and owned assets.
    record: ObjectBlockRecord,
}

/// One hidden distant-object block waiting for asset release.
struct RetiredObjectBlock {
    /// Segment entities and owned assets awaiting release.
    record: ObjectBlockRecord,
}

impl SpawnedObjectBlock {
    /// Converts a spawned block into its retirement record.
    fn into_retired(self) -> RetiredObjectBlock {
        RetiredObjectBlock {
            record: self.record,
        }
    }
}

/// Segment cell and visibility state exposed to stream tests.
#[cfg(test)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ObjectBlockSegment {
    /// Cell whose loaded statics mask this segment, or `None` when unsegmented.
    pub(crate) cell: Option<CellCoordinate>,

    /// Whether the spawned segment entity is currently visible.
    pub(crate) visible: bool,
}

/// Segment-cell visibility states returned by the test accessor.
#[cfg(test)]
pub(crate) type ObjectBlockSegments = Vec<ObjectBlockSegment>;

/// Active, staged, pending and retiring distant-object blocks.
#[derive(Resource, Default)]
pub(crate) struct ObjectLodStream {
    /// Worldspace owning the current blocks.
    worldspace: Option<FormId>,

    /// Spawned blocks currently visible or covered by loaded cells.
    current: HashMap<ObjectBlockKey, SpawnedObjectBlock>,

    /// Spawned replacement blocks waiting for the target window to finish.
    staged: HashMap<ObjectBlockKey, SpawnedObjectBlock>,

    /// Block keys wanted by the latest target.
    desired: HashSet<ObjectBlockKey>,

    /// Prepared blocks waiting for the spawn budget.
    pending: VecDeque<Arc<PreparedObjectBlock>>,

    /// Hidden blocks waiting for the retire budget.
    retiring: VecDeque<RetiredObjectBlock>,

    /// Whether a target is waiting to be applied once its pending blocks spawn.
    target_pending: bool,
}

impl ObjectLodStream {
    /// Installs a new distant-object block window.
    ///
    /// Leaving blocks stay visible until every newly requested block is spawned,
    /// then the stream swaps the visible set in one frame. This mirrors the
    /// retail streamer keeping the old block attached while a replacement loads.
    pub(super) fn set_target(
        &mut self,
        commands: &mut Commands,
        worldspace: Option<FormId>,
        blocks: Vec<Arc<PreparedObjectBlock>>,
    ) {
        if worldspace != self.worldspace {
            let current = std::mem::take(&mut self.current);
            let staged = std::mem::take(&mut self.staged);

            for (_, block) in current {
                self.retire_block(commands, block);
            }

            for (_, block) in staged {
                self.retire_block(commands, block);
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

        let stale_staged: Vec<ObjectBlockKey> = self
            .staged
            .keys()
            .copied()
            .filter(|key| !desired.contains(key))
            .collect();

        for key in stale_staged {
            if let Some(block) = self.staged.remove(&key) {
                self.retire_block(commands, block);
            }
        }

        let mut queued: HashSet<ObjectBlockKey> =
            self.pending.iter().map(|block| block.key).collect();

        for block in blocks {
            if block.is_empty() {
                continue;
            }

            let key = block.key;

            if self.current.contains_key(&key)
                || self.staged.contains_key(&key)
                || queued.contains(&key)
            {
                continue;
            }

            queued.insert(key);
            self.pending.push_back(block);
        }

        self.desired = desired;
        self.target_pending = true;
    }

    /// Starts a leaving block's fade and queues it for delayed release.
    fn retire_block(&mut self, commands: &mut Commands, mut block: SpawnedObjectBlock) {
        block.record.fade.set_target(0.0);

        if block.record.fade.is_hidden() {
            for segment in &block.record.segments {
                commands.entity(segment.entity).insert(Visibility::Hidden);
            }
        }

        self.retiring.push_back(block.into_retired());
    }

    /// Spawns pending blocks under the frame budget and swaps a completed target.
    fn spawn_pending(
        &mut self,
        commands: &mut Commands,
        meshes: &mut Assets<Mesh>,
        materials: &mut Assets<WorldMaterial>,
        images: &mut Assets<Image>,
        coverage: bool,
    ) {
        let budget = if self.current.is_empty() && self.staged.is_empty() {
            INITIAL_OBJECT_BLOCK_SPAWN_PER_FRAME
        } else {
            OBJECT_BLOCK_SPAWN_PER_FRAME
        };
        let mut spawned = 0;

        while spawned < budget {
            let Some(block) = self.pending.pop_front() else {
                break;
            };

            if !self.desired.contains(&block.key)
                || self.current.contains_key(&block.key)
                || self.staged.contains_key(&block.key)
            {
                continue;
            }

            if block.materials.is_empty() {
                continue;
            }

            let spawned_block =
                SpawnedObjectBlock::spawn(commands, meshes, materials, images, &block, coverage);
            self.staged.insert(block.key, spawned_block);
            spawned += 1;
        }

        if self.target_pending && self.pending.is_empty() {
            self.apply_target(commands);
        }
    }

    /// Swaps the staged blocks into the visible set and retires leaving blocks.
    fn apply_target(&mut self, commands: &mut Commands) {
        let leaving: Vec<ObjectBlockKey> = self
            .current
            .keys()
            .copied()
            .filter(|key| !self.desired.contains(key))
            .collect();

        for key in leaving {
            if let Some(block) = self.current.remove(&key) {
                self.retire_block(commands, block);
            }
        }

        let staged = std::mem::take(&mut self.staged);

        for (key, mut block) in staged {
            if self.desired.contains(&key) && !self.current.contains_key(&key) {
                block.record.fade.set_target(1.0);
                self.current.insert(key, block);
            } else {
                self.retire_block(commands, block);
            }
        }

        self.target_pending = false;
    }

    /// Shows segments over unloaded cells and hides those over loaded cells.
    fn update_visibility(
        &mut self,
        commands: &mut Commands,
        loaded: Option<&HashSet<CellCoordinate>>,
    ) {
        for block in self.current.values_mut() {
            for segment in &mut block.record.segments {
                let show = !segment
                    .cell
                    .is_some_and(|cell| loaded.is_some_and(|loaded| loaded.contains(&cell)));

                if show != segment.visible {
                    commands.entity(segment.entity).insert(if show {
                        Visibility::Visible
                    } else {
                        Visibility::Hidden
                    });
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
            let Some(index) = self
                .retiring
                .iter()
                .position(|block| block.record.fade.is_hidden())
            else {
                break;
            };
            let Some(block) = self.retiring.remove(index) else {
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
                .record
                .segments
                .iter()
                .map(|segment| ObjectBlockSegment {
                    cell: segment.cell,
                    visible: segment.visible,
                })
                .collect()
        })
    }

    /// Returns the number of stored segment entities for tests.
    #[cfg(test)]
    pub(crate) fn segment_count(&self) -> usize {
        self.current
            .values()
            .map(|block| block.record.segments.len())
            .sum()
    }

    /// Returns whether a block key still owns a shared material handle.
    #[cfg(test)]
    pub(crate) fn block_material(&self, key: ObjectBlockKey) -> Option<Handle<WorldMaterial>> {
        self.current
            .get(&key)
            .and_then(|block| block.record.materials.first().cloned())
    }

    /// Returns how many materials one current block owns for tests.
    #[cfg(test)]
    pub(crate) fn block_material_count(&self, key: ObjectBlockKey) -> usize {
        self.current
            .get(&key)
            .map_or(0, |block| block.record.materials.len())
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
    time: Res<Time>,
    mut stream: ResMut<ObjectLodStream>,
    mut assets: ObjectLodAssets,
    settings: Option<Res<RenderSettings>>,
    host: Option<Res<SessionHost>>,
    scene: Option<Res<crate::scene::stream::SceneStream>>,
) {
    let coverage = settings
        .as_deref()
        .is_some_and(RenderSettings::transparency_coverage);
    let loaded = CellCoordinate::loaded(host.as_deref(), scene.as_deref());

    stream.spawn_pending(
        &mut commands,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
        coverage,
    );
    stream.update_fades(time.delta_secs(), &mut assets.materials);
    stream.update_visibility(&mut commands, loaded.as_ref());
    stream.retire_pending(
        &mut commands,
        &mut assets.meshes,
        &mut assets.materials,
        &mut assets.images,
    );
}

mod assets;
mod cells;
mod fade;

#[cfg(test)]
mod tests;
