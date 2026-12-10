//! NIF 20.2.0.7 geometry reader.
//!
//! The reader has three layers. [`BlockTable`] keeps the header tables and the
//! raw body of every block, including collision bodies that it does not parse.
//! The scene builder turns the supported render blocks into a Bevy-free
//! [`NifScene`]. [`collision`] reads the static collision chain from the same
//! raw bodies. [`NifFile`] wires them together and keeps the table reachable.
//!
//! Version checks happen before any block body is read. Unknown block types and
//! reference damage become [`NifWarning`]s; malformed structure returns a
//! [`NifError`] with a byte offset.

mod block;
pub mod collision;
mod error;
mod header;
mod math;
mod reader;
mod scene;
mod table;
mod types;

pub use block::{
    BlockType, MaterialKind, NodeKind, ShapeDataKind, ShapeKind, StateKind, TextureKind,
};
pub use collision::{
    CollisionBody, CollisionFilter, CollisionMotion, CollisionPart, CollisionShape,
    CollisionWarning, NifCollision, SkipReason, Triangle,
};
pub use error::{NifError, NifWarning, Result};
pub use header::NifHeader;
pub use math::{Aabb, Color, Matrix3, Tangent, Transform, Vector2, Vector3};
pub use table::{BlockTable, RawBlock};
pub use types::{
    AlphaFunction, AlphaMode, AlphaState, BlockId, CompareFunction, CullMode, DepthState, DrawMode,
    MaterialId, MeshId, NifMaterial, NifMesh, NifNode, NifScene, NifSegment, NifShape, ShadeMode,
    StencilState,
};

/// A parsed NIF together with its reusable block table.
#[derive(Debug)]
pub struct NifFile {
    header: NifHeader,
    table: BlockTable,
    scene: NifScene,
}

impl NifFile {
    /// Parses a NIF from its bytes.
    ///
    /// The table is built first so callers can still reach raw block bodies.
    /// Block bodies are then parsed into the render scene. Per-shape problems
    /// are recorded in [`NifScene::warnings`].
    pub fn parse(bytes: Vec<u8>) -> Result<Self> {
        let (header, table) = BlockTable::open(bytes)?;
        let scene = scene::build(&header, &table)?;

        Ok(Self {
            header,
            table,
            scene,
        })
    }

    /// Returns the validated header.
    #[must_use]
    pub const fn header(&self) -> &NifHeader {
        &self.header
    }

    /// Returns the block table, including raw collision bodies.
    #[must_use]
    pub const fn table(&self) -> &BlockTable {
        &self.table
    }

    /// Returns the render scene.
    #[must_use]
    pub const fn scene(&self) -> &NifScene {
        &self.scene
    }

    /// Parses the static collision chain from the table and scene.
    pub fn collision(&self) -> Result<NifCollision> {
        NifCollision::parse(&self.table, &self.scene)
    }
}
