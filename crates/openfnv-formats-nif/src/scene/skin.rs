//! Skin-instance and skin-data parsing for skinned NIF shapes.

use crate::prelude::*;
use crate::refs::REFERENCE_BYTES;
use crate::scene::shape::Shape;

/// One bone influence on a skinned vertex.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SkinWeight {
    /// Index into [`MeshSkin::bones`].
    pub bone: u16,

    /// Influence weight between zero and one.
    pub weight: f32,
}

/// One skin bone binding in a NIF mesh.
#[derive(Debug, Clone, PartialEq)]
pub struct SkinBone {
    /// Node name from the skin instance bone list, when present.
    pub name: Option<String>,

    /// Bone-space transform from the skin data, used as the inverse bind.
    pub inverse_bind: TransformMatrix,
}

/// Skinning data attached to one NIF mesh.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MeshSkin {
    /// Bones influencing the mesh.
    pub bones: Vec<SkinBone>,

    /// Per-vertex bone weights in geometry vertex order.
    pub weights: Vec<Vec<SkinWeight>>,
}

impl Nif {
    /// Parses skinning data for one shape, or returns `None` for unskinned shapes.
    pub(crate) fn parse_skin(
        &self,
        shape: &Shape,
        vertex_count: usize,
    ) -> Result<Option<MeshSkin>> {
        let Some(skin_index) = shape.skin else {
            return Ok(None);
        };
        let block = *self
            .blocks()
            .get(skin_index as usize)
            .ok_or(NifError::InvalidReference { index: skin_index })?;

        if !matches!(
            self.block_kind(block),
            Some(BlockKind::SkinInstance | BlockKind::DismemberSkinInstance)
        ) {
            return Ok(None);
        }

        let mut cursor = Cursor::start(self.block_body(block));
        let data_ref = optional_ref(&mut cursor, self)?;
        let _partition = optional_ref(&mut cursor, self)?;
        let _skeleton_root = optional_ref(&mut cursor, self)?;
        let bone_count = cursor.u32()? as usize;
        cursor.ensure_count(bone_count, REFERENCE_BYTES)?;

        let mut names = Vec::with_capacity(bone_count);

        for _ in 0..bone_count {
            let Some(index) = optional_ref(&mut cursor, self)? else {
                names.push(None);

                continue;
            };
            let bone = *self
                .blocks()
                .get(index as usize)
                .ok_or(NifError::InvalidReference { index })?;
            names.push(
                self.parse_node(bone)?
                    .and_then(|node| node.object.name.clone()),
            );
        }

        let Some(data_index) = data_ref else {
            return Ok(None);
        };
        let data_block = *self
            .blocks()
            .get(data_index as usize)
            .ok_or(NifError::InvalidReference { index: data_index })?;

        if self.block_kind(data_block) != Some(BlockKind::SkinData) {
            return Ok(None);
        }

        self.parse_skin_data(
            Cursor::start(self.block_body(data_block)),
            names,
            vertex_count,
        )
        .map(Some)
    }

    /// Parses the `NiSkinData` bone list and per-vertex weight tables.
    fn parse_skin_data(
        &self,
        mut cursor: Cursor<'_>,
        names: Vec<Option<String>>,
        vertex_count: usize,
    ) -> Result<MeshSkin> {
        let _skin_transform = read_transform(&mut cursor)?;
        let num_bones = cursor.u32()? as usize;
        let has_weights = cursor.u8()? != 0;
        let mut bones = Vec::with_capacity(num_bones);
        let mut weights = vec![Vec::new(); vertex_count];

        for index in 0..num_bones {
            let inverse_bind = read_transform(&mut cursor)?;
            let name = names.get(index).cloned().flatten();

            bones.push(SkinBone { name, inverse_bind });

            let _bound = cursor.take(16)?;
            let count = usize::from(cursor.u16()?);

            if !has_weights {
                continue;
            }

            let bone = u16::try_from(index).map_err(|_| NifError::InvalidReference {
                index: u32::try_from(index).unwrap_or(u32::MAX),
            })?;

            for _ in 0..count {
                let vertex = usize::from(cursor.u16()?);
                let weight = cursor.f32()?;

                if let Some(entry) = weights.get_mut(vertex)
                    && weight.is_finite()
                    && weight > 0.0
                {
                    entry.push(SkinWeight { bone, weight });
                }
            }
        }

        Ok(MeshSkin { bones, weights })
    }
}

/// Reads one 52-byte `NiTransform` block.
fn read_transform(cursor: &mut Cursor<'_>) -> Result<TransformMatrix> {
    let row = |cursor: &mut Cursor<'_>| -> Result<RotationRow> {
        Ok(RotationRow::new(
            cursor.f32()?,
            cursor.f32()?,
            cursor.f32()?,
        ))
    };
    let rotation = RotationMatrix::new(row(cursor)?, row(cursor)?, row(cursor)?);
    let translation = Offset::new(cursor.f32()?, cursor.f32()?, cursor.f32()?);
    let scale = cursor.f32()?;

    Ok(TransformMatrix::from_rotation_scale(
        rotation,
        translation,
        scale,
    ))
}
