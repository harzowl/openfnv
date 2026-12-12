//! Hanging skirts that hide the gaps between terrain LOD chunks.

use std::collections::BTreeMap;

use super::bevy_prelude::*;

/// Appends double-sided skirts along the mesh's outer perimeter.
pub(super) fn add_skirts(mesh: &mut Mesh, depth: f32) {
    if depth <= 0.0 {
        return;
    }

    let Some(Indices::U32(source_indices)) = mesh.indices() else {
        return;
    };
    let source_indices = source_indices.clone();
    let Some(VertexAttributeValues::Float32x3(positions)) =
        mesh.attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return;
    };
    let positions = positions.clone();
    let edges = boundary_edges(&source_indices, &positions);
    let base = positions.len() as u32;
    let mut added = Vec::new();
    let mut added_indices = Vec::new();

    for (offset, &(a, b)) in edges.iter().enumerate() {
        let bottom_a = base + (offset as u32 * 2);
        let bottom_b = bottom_a + 1;

        added.push(a);
        added.push(b);
        added_indices.extend_from_slice(&[
            a, b, bottom_b, a, bottom_b, bottom_a, b, a, bottom_a, b, bottom_a, bottom_b,
        ]);
    }

    if added.is_empty() {
        return;
    }

    if let Some(VertexAttributeValues::Float32x3(values)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_POSITION)
    {
        for &index in &added {
            let mut position = positions[index as usize];
            position[1] -= depth;

            values.push(position);
        }
    }

    append_attribute(mesh, Mesh::ATTRIBUTE_NORMAL, &added);
    level_skirt_normals(mesh, base as usize);
    append_attribute(mesh, Mesh::ATTRIBUTE_UV_0, &added);
    append_attribute(mesh, Mesh::ATTRIBUTE_UV_1, &added);
    append_attribute(mesh, Mesh::ATTRIBUTE_COLOR, &added);
    append_attribute(mesh, Mesh::ATTRIBUTE_TANGENT, &added);

    if let Some(Indices::U32(indices)) = mesh.indices_mut() {
        indices.extend(added_indices);
    }
}

/// Lights skirt vertices as a continuation of the ground.
///
/// A skirt is a gap filler, not a wall. Copying the perimeter normal can leave
/// a dark vertical band along every LOD chunk edge.
fn level_skirt_normals(mesh: &mut Mesh, base: usize) {
    let Some(VertexAttributeValues::Float32x3(normals)) =
        mesh.attribute_mut(Mesh::ATTRIBUTE_NORMAL)
    else {
        return;
    };

    for normal in &mut normals[base..] {
        *normal = [0.0, 1.0, 0.0];
    }
}

/// Collects the open boundary edges of a triangle list.
///
/// This includes the chunk perimeter and the holes cut out for full-detail
/// cells; skirts on both keep a coarse chunk from floating over finer terrain.
fn boundary_edges(indices: &[u32], positions: &[[f32; 3]]) -> Vec<(u32, u32)> {
    let mut welded = BTreeMap::new();
    let mut edges: BTreeMap<(u32, u32), (u32, u32, u32)> = BTreeMap::new();

    for triangle in indices.chunks_exact(3) {
        for pair in [(0, 1), (1, 2), (2, 0)] {
            let a = triangle[pair.0];
            let b = triangle[pair.1];
            let wa = weld(&mut welded, positions, a);
            let wb = weld(&mut welded, positions, b);

            if wa == wb {
                continue;
            }

            let key = (wa.min(wb), wa.max(wb));
            let entry = edges.entry(key).or_insert((a, b, 0));
            entry.2 += 1;
        }
    }

    edges
        .into_values()
        .filter(|&(_, _, count)| count == 1)
        .map(|(a, b, _)| (a, b))
        .collect()
}

/// Welds positions that share the same quantized location.
fn weld(welded: &mut BTreeMap<(i64, i64, i64), u32>, positions: &[[f32; 3]], index: u32) -> u32 {
    let position = positions[index as usize];
    let key = (
        (position[0] * 16.0).round() as i64,
        (position[1] * 16.0).round() as i64,
        (position[2] * 16.0).round() as i64,
    );

    *welded.entry(key).or_insert(index)
}

/// Copies one typed vertex attribute array.
macro_rules! copy_attribute {
    ($mesh:expr, $attribute:expr, $added:expr, $variant:ident) => {{
        let values = match $mesh.attribute($attribute) {
            Some(VertexAttributeValues::$variant(values)) => values.clone(),
            _ => return,
        };
        let Some(VertexAttributeValues::$variant(destination)) = $mesh.attribute_mut($attribute)
        else {
            return;
        };

        for &index in $added {
            destination.push(values[index as usize]);
        }
    }};
}

/// Copies one attribute from the top vertices onto the skirt vertices.
fn append_attribute(mesh: &mut Mesh, attribute: MeshVertexAttribute, added: &[u32]) {
    if matches!(
        mesh.attribute(attribute),
        Some(VertexAttributeValues::Float32x2(_))
    ) {
        copy_attribute!(mesh, attribute, added, Float32x2);
    } else if matches!(
        mesh.attribute(attribute),
        Some(VertexAttributeValues::Float32x3(_))
    ) {
        copy_attribute!(mesh, attribute, added, Float32x3);
    } else if matches!(
        mesh.attribute(attribute),
        Some(VertexAttributeValues::Float32x4(_))
    ) {
        copy_attribute!(mesh, attribute, added, Float32x4);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad() -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        mesh.insert_attribute(
            Mesh::ATTRIBUTE_POSITION,
            vec![
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 0.0, 1.0],
                [0.0, 0.0, 1.0],
            ],
        );
        mesh.insert_indices(Indices::U32(vec![0, 1, 2, 0, 2, 3]));

        mesh
    }

    #[test]
    fn skirts_hang_from_the_perimeter() {
        let mut mesh = quad();

        add_skirts(&mut mesh, 10.0);

        let Some(VertexAttributeValues::Float32x3(positions)) =
            mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!("positions");
        };
        let Some(Indices::U32(indices)) = mesh.indices() else {
            panic!("indices");
        };

        assert_eq!(positions.len(), 12);
        assert_eq!(indices.len(), 6 + 4 * 12);

        let bottom = positions
            .iter()
            .filter(|position| position[1] < 0.0)
            .count();

        assert_eq!(bottom, 8);
    }
}
