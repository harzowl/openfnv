//! Retail terrain LOD quadtree selection and morph distances.

use openfnv_data::CellGrid;

use super::settings::DlodSettings;

/// Identity of one terrain LOD chunk in a worldspace quadtree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct LodNodeKey {
    /// Node level in cells per side.
    pub(crate) level: u32,

    /// South-west cell X of the node.
    pub(crate) x: i16,

    /// South-west cell Y of the node.
    pub(crate) y: i16,
}

/// Corner offset in the parent's distant-land texture.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct TextureCorner {
    /// Horizontal offset in parent texture turns.
    pub(crate) x: f32,

    /// Vertical offset in parent texture turns.
    pub(crate) y: f32,
}

impl TextureCorner {
    /// Origin corner at the bottom-left of the parent texture.
    pub(crate) const ZERO: Self = Self::new(0.0, 0.0);

    /// Builds a corner offset from its named turn fractions.
    #[must_use]
    pub(crate) const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// Four child nodes of one quadtree node in retail traversal order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LodChildren {
    /// South-west quarter.
    southwest: LodNodeKey,

    /// North-west quarter.
    northwest: LodNodeKey,

    /// South-east quarter.
    southeast: LodNodeKey,

    /// North-east quarter.
    northeast: LodNodeKey,
}

impl LodChildren {
    /// Returns the number of child nodes in retail quadrant order.
    #[cfg(test)]
    pub(crate) const fn len(&self) -> usize {
        4
    }

    /// Iterates child nodes in retail traversal order.
    pub(crate) fn into_iter(self) -> impl DoubleEndedIterator<Item = LodNodeKey> {
        [
            self.southwest,
            self.northwest,
            self.southeast,
            self.northeast,
        ]
        .into_iter()
    }
}

impl LodNodeKey {
    /// Width of the node's square in world units.
    pub(crate) fn size(self) -> f32 {
        self.level as f32 * CellGrid::world_size().value()
    }

    /// Half extent of the node's square in world units.
    fn half_extent(self) -> f32 {
        self.size() * 0.5
    }

    /// Centre of the node's square in world units, as the retail constructor
    /// computes it in double precision.
    #[cfg(test)]
    pub(crate) fn center(self) -> (f32, f32) {
        let half = f64::from(self.size()) * 0.5;
        let cell_size = f64::from(CellGrid::world_size().value());
        let x = half + f64::from(self.x) * cell_size;
        let y = half + f64::from(self.y) * cell_size;

        (x as f32, y as f32)
    }

    /// Corner radius of the node's square: the distance from its centre to
    /// its south-west corner, used for split and morph distances.
    pub(crate) fn radius(self) -> f32 {
        let half = self.half_extent();

        (half * half + half * half).sqrt()
    }

    /// Returns the node's parent in the quadtree, or `None` for the root.
    pub(crate) fn parent(self, settings: &DlodSettings) -> Option<Self> {
        if self.level >= settings.root_level {
            return None;
        }

        let level = self.level.saturating_mul(2);
        let step = i32::try_from(level).ok()?;
        let root_x = i32::from(settings.min_x);
        let root_y = i32::from(settings.min_y);
        let snap = |coordinate: i16, root: i32| {
            let offset = i32::from(coordinate) - root;

            root + offset.div_euclid(step) * step
        };
        let x = snap(self.x, root_x);
        let y = snap(self.y, root_y);

        Some(Self {
            level,
            x: i16::try_from(x).ok()?,
            y: i16::try_from(y).ok()?,
        })
    }

    /// Returns the node's four quarters in retail order: south-west,
    /// north-west, south-east, north-east.
    pub(crate) fn children(self) -> LodChildren {
        let level = self.level >> 1;
        let half = level as i16;
        let x = self.x;
        let y = self.y;

        LodChildren {
            southwest: Self { level, x, y },
            northwest: Self {
                level,
                x,
                y: y.wrapping_add(half),
            },
            southeast: Self {
                level,
                x: x.wrapping_add(half),
                y,
            },
            northeast: Self {
                level,
                x: x.wrapping_add(half),
                y: y.wrapping_add(half),
            },
        }
    }

    /// Flat distance from `(x, y)` to the node's square, zero inside it.
    ///
    /// This is the retail `DistToSquare` value: the square root of the
    /// squared axis gaps, not the squared distance itself.
    pub(crate) fn distance(self, x: f32, y: f32) -> f32 {
        let size = self.size();
        let cell_size = CellGrid::world_size().value();
        let min_x = f32::from(self.x) * cell_size;
        let min_y = f32::from(self.y) * cell_size;
        let max_x = min_x + size;
        let max_y = min_y + size;
        let gap_x = if x < min_x {
            min_x - x
        } else if x > max_x {
            x - max_x
        } else {
            0.0
        };
        let gap_y = if y < min_y {
            min_y - y
        } else if y > max_y {
            y - max_y
        } else {
            0.0
        };

        (gap_x * gap_x + gap_y * gap_y).sqrt()
    }

    /// Returns this quarter's corner in its parent's texture.
    ///
    /// The distant-land textures run east to west, so western quarters start
    /// half way across and northern quarters half way up.
    pub(crate) fn offset_in_parent(self, parent: Self) -> TextureCorner {
        let west = self.x == parent.x;
        let north = self.y != parent.y;

        TextureCorner::new(if west { 0.5 } else { 0.0 }, if north { 0.5 } else { 0.0 })
    }
}

/// Maximum selected nodes or queued descendants accepted from one settings
/// record, bounding derived work on hostile or malformed files.
const MAX_SELECTED_NODES: usize = 16_384;

/// Maximum quadtree descent depth, independent of file-supplied levels.
const MAX_SELECTION_DEPTH: usize = 32;

impl DlodSettings {
    /// Returns every quadtree node at `level`, coarsest-first traversal order.
    ///
    /// Levels that are not powers of two divide the root exactly and produce no
    /// nodes. Nodes below the requested level are descended into.
    #[must_use]
    pub(crate) fn nodes_at(&self, level: u32) -> Vec<LodNodeKey> {
        let mut out = Vec::new();
        let mut stack = vec![(
            LodNodeKey {
                level: self.root_level,
                x: self.min_x,
                y: self.min_y,
            },
            0usize,
        )];

        while let Some((node, depth)) = stack.pop() {
            if out.len() >= MAX_SELECTED_NODES || depth >= MAX_SELECTION_DEPTH {
                break;
            }

            if node.level == level {
                out.push(node);
            } else if node.level > level && node.level > 1 {
                stack.extend(
                    node.children()
                        .into_iter()
                        .rev()
                        .map(|child| (child, depth + 1)),
                );
            }
        }

        out
    }
}

/// View inputs used by the retail terrain LOD quadtree.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LodView {
    /// View position X in world units.
    pub(crate) x: f32,

    /// View position Y in world units.
    pub(crate) y: f32,

    /// Loaded cell-window centre grid X.
    pub(crate) cell_x: i32,

    /// Loaded cell-window centre grid Y.
    pub(crate) cell_y: i32,

    /// Loaded cell-window side in cells.
    pub(crate) grid_size: i32,

    /// Split-distance multiplier from `fSplitDistanceMult`.
    pub(crate) split_distance_mult: f32,

    /// Parent-radius start distance for geomorphing.
    pub(crate) morph_start_distance_mult: f32,

    /// Parent-radius end distance for geomorphing.
    pub(crate) morph_end_distance_mult: f32,
}

impl Default for LodView {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            cell_x: 0,
            cell_y: 0,
            grid_size: 5,
            split_distance_mult: super::settings::DEFAULT_SPLIT_DISTANCE_MULT,
            morph_start_distance_mult: super::settings::MORPH_START_DISTANCE_MULT,
            morph_end_distance_mult: super::settings::MORPH_END_DISTANCE_MULT,
        }
    }
}

impl DlodSettings {
    /// Selects the leaf terrain LOD nodes visible around one view position.
    ///
    /// The root starts at the `.DLODSettings` minimum cell and root level. A node
    /// splits while it is above the maximum LOD level, while it intersects the
    /// loaded full-detail cell range, or while the flat distance from the view to
    /// its cell square is below its split distance. Nodes at the minimum level
    /// never split. Children are emitted in the retail order: south-west,
    /// north-west, south-east, north-east.
    #[must_use]
    pub(crate) fn select_nodes(&self, view: LodView) -> Vec<LodNodeKey> {
        let mut nodes = Vec::new();
        let root = LodNodeKey {
            level: self.root_level,
            x: self.min_x,
            y: self.min_y,
        };
        select_node(&mut nodes, self, root, view, 0);

        nodes
    }
}

/// Recursively selects leaf nodes below one node within the derived-work
/// node and depth limits.
fn select_node(
    out: &mut Vec<LodNodeKey>,
    settings: &DlodSettings,
    node: LodNodeKey,
    view: LodView,
    depth: usize,
) {
    if out.len() >= MAX_SELECTED_NODES || depth >= MAX_SELECTION_DEPTH {
        return;
    }

    if !should_split(settings, node, view) {
        out.push(node);

        return;
    }

    for child in node.children().into_iter() {
        select_node(out, settings, child, view, depth + 1);
    }
}

/// Returns whether one node splits into four children.
fn should_split(settings: &DlodSettings, node: LodNodeKey, view: LodView) -> bool {
    if node.level <= settings.min_level {
        return false;
    }

    if intersects_loaded_range(node, view) {
        return true;
    }

    if node.level > settings.max_level {
        return true;
    }

    let split_distance = node.radius() * view.split_distance_mult;

    node.distance(view.x, view.y) < split_distance
}

/// Returns whether a node's cell square touches the loaded full-detail range.
fn intersects_loaded_range(node: LodNodeKey, view: LodView) -> bool {
    let range_x = view.cell_x - (view.grid_size >> 1);
    let range_y = view.cell_y - (view.grid_size >> 1);
    let node_x = i32::from(node.x);
    let node_y = i32::from(node.y);
    let node_span = node.level as i32;

    range_x + view.grid_size >= node_x
        && range_x <= node_x + node_span
        && range_y + view.grid_size >= node_y
        && range_y <= node_y + node_span
}

impl DlodSettings {
    /// Computes a drawn node's geomorph factor for the view.
    ///
    /// The root always draws its own heights. Child nodes morph from their
    /// `NiAdditionalGeometryData` heights to their own heights between the
    /// parent's radius times the end and start morph multipliers.
    pub(crate) fn morph_factor(&self, node: LodNodeKey, view: LodView) -> f32 {
        let Some(parent) = node.parent(self) else {
            return 1.0;
        };

        let parent_radius = parent.radius();
        let start = parent_radius * view.morph_start_distance_mult;
        let end = parent_radius * view.morph_end_distance_mult;
        let distance = node.distance(view.x, view.y);

        if distance < end {
            return 1.0;
        }

        if distance > start {
            return 0.0;
        }

        let span = start - end;

        if span <= f32::EPSILON {
            return 0.0;
        }

        1.0 - (distance - end) / span
    }
}
