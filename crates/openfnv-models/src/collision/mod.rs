//! Static collision geometry from a runtime cell.

mod cache;
pub(crate) mod shapes;

pub use cache::{CollisionCache, CollisionCacheMetrics};

use openfnv_assets::AssetSource;
use openfnv_core::{FormId, Position, TransformMatrix, Triangle};
use openfnv_formats_nif::Radius;
use openfnv_world::{CellHandle, World};

use crate::cache::ModelCache;
use crate::collision::shapes::LocalShape;
use crate::placement::{ModelPlacement, WorldPlacementExt};

/// One cell or persistent-reference chunk in a collision window snapshot.
#[derive(Debug, Clone, PartialEq)]
pub struct CollisionChunkSnapshot {
    /// Cell FormID when this chunk covers a cell's references.
    pub cell: Option<FormId>,

    /// Persistent reference FormID for an outside-cell chunk.
    pub reference: Option<FormId>,

    /// Model placements in reference and collection order.
    pub placements: Vec<ModelPlacement>,
}

/// World-derived collision inputs captured under a short read lock.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CollisionWindowSnapshot {
    /// Cell chunks in window order followed by persistent-reference chunks.
    pub chunks: Vec<CollisionChunkSnapshot>,
}

#[bon::bon]
impl CollisionWindowSnapshot {
    /// Captures the placements needed by a cell window without loading any model.
    ///
    /// Callers take a short read lock, copy this snapshot, then extract collision
    /// geometry and parse models outside the lock.
    #[must_use]
    #[builder(start_fn = builder, finish_fn = build)]
    pub fn from_world(
        world: &World,
        center: CellHandle,
        radius: i32,
        cancelled: &dyn Fn() -> bool,
    ) -> Option<Self> {
        world.cell(center)?;

        let mut in_cells = std::collections::HashSet::new();

        let mut chunks = Vec::new();

        for handle in world.cells_around(center, radius) {
            chunks.push(snapshot_cell(world, handle, &mut in_cells, cancelled)?);
        }

        for reference_handle in world.references_in_window(center, radius) {
            if in_cells.contains(&reference_handle) {
                continue;
            }

            if let Some(chunk) = snapshot_reference(world, reference_handle, cancelled) {
                chunks.push(chunk);
            }
        }

        Some(Self { chunks })
    }
}

/// World-space collision geometry for one placed reference.
#[derive(Debug, Clone, PartialEq)]
pub struct StaticCollider {
    /// FormID of the placed reference that owns this collider.
    pub owner: FormId,

    /// World-space shape placed from the reference's model.
    pub shape: ColliderShape,
}

/// One world-space collision shape.
#[derive(Debug, Clone, PartialEq)]
pub enum ColliderShape {
    /// Convex hull built from the collider vertices.
    Hull {
        /// Hull vertices in game space.
        vertices: Vec<Position>,
    },

    /// A triangle mesh.
    Trimesh {
        /// Mesh vertices in game space.
        vertices: Vec<Position>,

        /// Triangle indices into `vertices`.
        indices: Vec<Triangle>,
    },

    /// An analytic sphere.
    Sphere {
        /// Sphere centre in game space.
        center: Position,

        /// Sphere radius in game units.
        radius: Radius,
    },

    /// An analytic capsule segment.
    Capsule {
        /// First segment endpoint in game space.
        first: Position,

        /// Second segment endpoint in game space.
        second: Position,

        /// Capsule radius in game units.
        radius: Radius,
    },
}

/// World collision extraction helpers attached to the loaded world.
pub trait WorldCollisionExt {
    /// Builds world-space collision geometry for a cell's static references.
    #[must_use]
    fn static_colliders(&self, cell: CellHandle, assets: &AssetSource) -> Vec<StaticCollider>;

    /// Builds world-space collision geometry for an exterior cell window.
    #[must_use]
    fn static_colliders_around(
        &self,
        cell: CellHandle,
        radius: i32,
        assets: &AssetSource,
    ) -> Vec<StaticCollider>;

    /// Builds the world-space colliders of one static reference.
    #[must_use]
    fn colliders_for_reference(
        &self,
        reference: &openfnv_world::Reference,
        assets: &AssetSource,
        cache: &ModelCache,
    ) -> Vec<StaticCollider>;
}

impl WorldCollisionExt for World {
    /// Builds world-space collision geometry for a cell's static references.
    ///
    /// Covers `STAT` and `MSTT` models plus `SCOL` parts with their body offsets
    /// and wrapper transforms.
    fn static_colliders(&self, cell: CellHandle, assets: &AssetSource) -> Vec<StaticCollider> {
        self.static_colliders_around(cell, 0, assets)
    }

    /// Builds world-space collision geometry for an exterior cell window.
    ///
    /// `radius` counts cells outward from `cell`, so zero is the cell alone.
    fn static_colliders_around(
        &self,
        cell: CellHandle,
        radius: i32,
        assets: &AssetSource,
    ) -> Vec<StaticCollider> {
        let models = ModelCache::default();

        let mut cache = CollisionCache::default();

        cache
            .colliders_in_window(self, cell, radius, assets, &models, &|| false)
            .unwrap_or_default()
    }

    /// Builds the world-space colliders of one static reference.
    ///
    /// Other record kinds and references without a model contribute nothing.
    fn colliders_for_reference(
        &self,
        reference: &openfnv_world::Reference,
        assets: &AssetSource,
        cache: &ModelCache,
    ) -> Vec<StaticCollider> {
        let mut placements = Vec::new();

        self.reference_placements(reference, &mut placements);

        colliders_from_placements(&placements, assets, cache, &|| false).unwrap_or_default()
    }
}

impl ModelCache {
    /// Builds world-space collision geometry for a window, reusing parsed models.
    ///
    /// The cache is shared with scene extraction, so a model already parsed for
    /// rendering does not reopen or reparse the NIF for collision.
    #[must_use]
    pub fn static_colliders_around_cached(
        &self,
        world: &World,
        cell: CellHandle,
        radius: i32,
        assets: &AssetSource,
    ) -> Vec<StaticCollider> {
        self.static_colliders_around_cancellable(world, cell, radius, assets, || false)
            .unwrap_or_default()
    }

    /// Builds a window's colliders, stopping when `cancelled` becomes true.
    ///
    /// Returns `None` when cancellation was observed before the build completed,
    /// so a superseded streaming request does not finish or report stale output.
    #[must_use]
    pub fn static_colliders_around_cancellable(
        &self,
        world: &World,
        cell: CellHandle,
        radius: i32,
        assets: &AssetSource,
        cancelled: impl Fn() -> bool,
    ) -> Option<Vec<StaticCollider>> {
        let mut chunks = CollisionCache::default();

        chunks.colliders_in_window(world, cell, radius, assets, self, &cancelled)
    }
}

/// Snapshots one cell's enabled reference placements.
fn snapshot_cell(
    world: &World,
    handle: CellHandle,
    in_cells: &mut std::collections::HashSet<openfnv_world::ReferenceHandle>,
    cancelled: &dyn Fn() -> bool,
) -> Option<CollisionChunkSnapshot> {
    if cancelled() {
        return None;
    }

    let cell = world.cell(handle)?;
    let cell_form = world.form_data(cell.form()).map(openfnv_world::Form::id)?;
    let mut placements = Vec::new();

    in_cells.extend(cell.references().iter().copied());

    if !world.cell_reference_placements(cell, &mut placements, cancelled) {
        return None;
    }

    Some(CollisionChunkSnapshot {
        cell: Some(cell_form),
        reference: None,
        placements,
    })
}

/// Snapshots one persistent reference outside the window cell lists.
fn snapshot_reference(
    world: &World,
    handle: openfnv_world::ReferenceHandle,
    cancelled: &dyn Fn() -> bool,
) -> Option<CollisionChunkSnapshot> {
    if cancelled() {
        return None;
    }

    let reference = world.reference(handle)?;
    let form = world
        .form_data(reference.form())
        .map(openfnv_world::Form::id)?;
    let mut placements = Vec::new();
    world.reference_placements(reference, &mut placements);

    Some(CollisionChunkSnapshot {
        cell: None,
        reference: Some(form),
        placements,
    })
}

/// Builds collision geometry for already-captured placements outside the lock.
fn colliders_from_placements(
    placements: &[ModelPlacement],
    assets: &AssetSource,
    cache: &ModelCache,
    cancelled: &dyn Fn() -> bool,
) -> Option<Vec<StaticCollider>> {
    let mut result = Vec::new();

    for placement in placements {
        if cancelled() {
            return None;
        }

        if placement.model.is_actor() {
            continue;
        }

        let Some(model) = cache.model(assets, placement.model.path()) else {
            continue;
        };
        let Some(local_colliders) = model.colliders() else {
            continue;
        };

        for collider in local_colliders.as_slice() {
            let world = placement.transform.multiply(&collider.transform);
            result.push(StaticCollider::place_shape(
                placement.owner,
                &collider.shape,
                &world,
            ));
        }
    }

    Some(result)
}

impl StaticCollider {
    /// Transforms one local shape into world space under its owning reference.
    pub(crate) fn place_shape(
        owner: FormId,
        shape: &LocalShape,
        world_matrix: &TransformMatrix,
    ) -> Self {
        let shape = match shape {
            LocalShape::Hull { vertices } => ColliderShape::Hull {
                vertices: world_matrix.transform_points(vertices),
            },
            LocalShape::Mesh { vertices, indices } => ColliderShape::Trimesh {
                vertices: world_matrix.transform_points(vertices),
                indices: indices.clone(),
            },
            LocalShape::Sphere { center, radius } => ColliderShape::Sphere {
                center: world_matrix.transform_point(*center),
                radius: radius.scaled(matrix_scale(world_matrix)),
            },
            LocalShape::Capsule {
                first,
                second,
                radius,
            } => ColliderShape::Capsule {
                first: world_matrix.transform_point(*first),
                second: world_matrix.transform_point(*second),
                radius: radius.scaled(matrix_scale(world_matrix)),
            },
        };

        Self { owner, shape }
    }
}

/// Returns the uniform scale component of a world matrix.
fn matrix_scale(matrix: &TransformMatrix) -> f32 {
    let column = |x: f32, y: f32, z: f32| (x * x + y * y + z * z).sqrt();
    let x = column(matrix.first_row.x, matrix.second_row.x, matrix.third_row.x);
    let y = column(matrix.first_row.y, matrix.second_row.y, matrix.third_row.y);
    let z = column(matrix.first_row.z, matrix.second_row.z, matrix.third_row.z);

    (x * y * z).cbrt()
}
