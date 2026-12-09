//! Static world collision extraction from the NIF block table.
//!
//! Only the usable static chain is exported:
//! `bhkCollisionObject` -> `bhkRigidBody`/`bhkRigidBodyT` -> shape. Phantom
//! objects, constraints, actions, ragdolls, and MOPP acceleration data are not
//! part of this model. The block table and its raw bodies are reused, so the
//! NIF header and container are never parsed a second time.

mod body;
mod filter;
mod shape;
mod transform;
mod types;

/// Common NIF types used by the collision readers.
pub(crate) mod prelude {
    pub(crate) use super::super::block::BlockType;
    pub(crate) use super::super::error::Result;
    pub(crate) use super::super::math::{Matrix3, Transform, Vector3};
    pub(crate) use super::super::reader::Cursor;
    pub(crate) use super::super::table::BlockTable;
    pub(crate) use super::super::types::{BlockId, NifScene};
}

use super::error::Result;
use super::reader::Cursor;
use super::table::BlockTable;
use super::types::{BlockId, NifScene};
pub use filter::CollisionFilter;
pub use types::{
    CollisionBody, CollisionMotion, CollisionPart, CollisionShape, CollisionWarning, SkipReason,
    Triangle,
};

/// Bit 0 of `bhkNiCollisionObject` flags: the collision object is active.
const ACTIVE_FLAG: u16 = 0x0001;

/// Opens a block body as a cursor at its absolute file offset.
pub(crate) fn open_block(table: &BlockTable, id: BlockId) -> Option<Cursor<'_>> {
    let body = table.raw_body(id)?;
    let offset = table.block_offset(id).unwrap_or(0);

    Some(Cursor::new(body, offset))
}

/// Static collision extracted from one NIF file.
#[derive(Debug, Clone, Default)]
pub struct NifCollision {
    /// Exported static collision bodies in block order.
    pub bodies: Vec<CollisionBody>,

    /// Recoverable collision problems.
    pub warnings: Vec<CollisionWarning>,
}

impl NifCollision {
    /// Parses every static collision body reachable from the block table.
    ///
    /// The scene supplies node world transforms. Bodies whose target is absent
    /// use the identity transform.
    pub fn parse(table: &BlockTable, scene: &NifScene) -> Result<Self> {
        let mut collision = Self::default();

        for object in table.raw_blocks_named("bhkCollisionObject") {
            if object.skipped {
                continue;
            }

            parse_object(
                table,
                scene,
                &mut collision,
                object.id,
                object.body,
                object.offset,
            )?;
        }

        Ok(collision)
    }
}

/// Parses one collision object and appends its body when it qualifies.
fn parse_object(
    table: &BlockTable,
    scene: &NifScene,
    collision: &mut NifCollision,
    id: BlockId,
    body: &[u8],
    offset: usize,
) -> Result<()> {
    let mut cursor = Cursor::new(body, offset);
    let target = cursor.read_ref()?;
    let flags = cursor.read_u16()?;
    let body = cursor.read_ref()?;

    if flags & ACTIVE_FLAG == 0 {
        collision.warnings.push(CollisionWarning::SkippedObject {
            block: id,
            type_name: "bhkCollisionObject".to_string(),
            reason: SkipReason::Inactive,
        });
        return Ok(());
    }

    let Some(body) = body else {
        collision.warnings.push(CollisionWarning::SkippedObject {
            block: id,
            type_name: "bhkCollisionObject".to_string(),
            reason: SkipReason::MissingReference,
        });
        return Ok(());
    };

    if let Some(parsed) = body::parse(table, scene, id, target, body, &mut collision.warnings)? {
        collision.bodies.push(parsed);
    }

    Ok(())
}
