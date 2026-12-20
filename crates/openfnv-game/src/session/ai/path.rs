//! Deterministic grid navigation fallback for package travel.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use openfnv_core::Position;
use openfnv_physics::{Character, PhysicsWorld};

/// Minimum navigation grid cell size in game units.
// TODO(#545): replace the provisional navigation grid with parsed retail navmesh data.
const NAV_CELL_SIZE: f32 = 8.0;

/// Margin added around the actor and target bounds for navigation search.
// TODO(#545): replace the provisional navigation corridor with parsed retail navmesh data.
const NAV_BOUNDS_MARGIN: f32 = 72.0;

/// Maximum navigation grid cells along either axis.
const NAV_MAX_CELLS: usize = 128;

/// One rectangular 2D navigation grid.
struct NavGrid {
    /// Minimum X of the grid's world-space corridor.
    min_x: f32,

    /// Minimum Y of the grid's world-space corridor.
    min_y: f32,

    /// Probe height for collision checks.
    probe_z: f32,

    /// Cell edge length in game units.
    cell: f32,

    /// Number of grid columns.
    columns: usize,

    /// Number of grid rows.
    rows: usize,
}

impl NavGrid {
    /// Builds a corridor covering both endpoints plus the given margin.
    fn new(character_center: Position, target_center: Position, margin: f32) -> Self {
        let min_x = character_center.x.min(target_center.x) - margin;
        let max_x = character_center.x.max(target_center.x) + margin;
        let min_y = character_center.y.min(target_center.y) - margin;
        let max_y = character_center.y.max(target_center.y) + margin;
        let span_x = (max_x - min_x).max(NAV_CELL_SIZE);
        let span_y = (max_y - min_y).max(NAV_CELL_SIZE);
        let cell = NAV_CELL_SIZE
            .max(span_x / (NAV_MAX_CELLS - 1) as f32)
            .max(span_y / (NAV_MAX_CELLS - 1) as f32);
        let columns = ((span_x / cell).ceil() as usize + 1).clamp(2, NAV_MAX_CELLS);
        let rows = ((span_y / cell).ceil() as usize + 1).clamp(2, NAV_MAX_CELLS);

        Self {
            min_x,
            min_y,
            probe_z: character_center.z,
            cell,
            columns,
            rows,
        }
    }

    /// Returns the world-space probe point for one grid cell.
    fn point(&self, column: usize, row: usize) -> Position {
        Position::new(
            self.min_x + column as f32 * self.cell,
            self.min_y + row as f32 * self.cell,
            self.probe_z,
        )
    }

    /// Returns the number of grid cells.
    fn len(&self) -> usize {
        self.columns * self.rows
    }
}

/// Plans a deterministic collision-aware 2D route between two feet positions.
pub(super) fn plan_path(
    physics: &PhysicsWorld,
    character: &Character,
    character_center: Position,
    target: Position,
) -> Vec<Position> {
    // Plan with the capsule lifted by its climbable step height so resting
    // floor and low steps do not block the navigation corridor.
    let clearance = character.config().step_height + 0.5;
    let probe_center = Position::new(
        character_center.x,
        character_center.y,
        character_center.z + clearance,
    );
    let target_center = Position::new(target.x, target.y, probe_center.z);

    if physics.capsule_path_clear(character, probe_center, target_center) {
        return vec![target];
    }

    for attempt in 0..=3 {
        let margin = NAV_BOUNDS_MARGIN * (1u32 << attempt) as f32;

        if let Some(path) = plan_grid_path(
            physics,
            character,
            probe_center,
            target_center,
            target,
            margin,
        ) {
            return path;
        }
    }

    // TODO(#545): report an unreachable package target once retail navmesh
    // data and failure states are decoded.
    vec![target]
}

/// Searches one rectangular navigation corridor for a collision-free route.
fn plan_grid_path(
    physics: &PhysicsWorld,
    character: &Character,
    character_center: Position,
    target_center: Position,
    target: Position,
    margin: f32,
) -> Option<Vec<Position>> {
    let grid = NavGrid::new(character_center, target_center, margin);
    let passable = grid_passable(physics, character, &grid);
    let start = nearest_passable(&grid, &passable, character_center)?;
    let goal = nearest_passable(&grid, &passable, target_center)?;
    let cells = search_grid(&grid, &passable, start, goal)?;
    let mut points = cell_points(&grid, &cells, target);

    if let Some(last) = points.last().copied() {
        let last_probe = Position::new(last.x, last.y, grid.probe_z);

        if (last.x - target.x).hypot(last.y - target.y) > 0.5
            && physics.capsule_path_clear(character, last_probe, target_center)
        {
            points.push(target);
        }
    }

    let reach = points.last().copied().unwrap_or(character_center);
    let limit = (character.config().radius * 1.5).max(grid.cell * 2.0);

    if (reach.x - target.x).hypot(reach.y - target.y) > limit {
        return None;
    }

    Some(smooth_path(
        physics,
        character,
        character_center,
        &grid,
        &points,
    ))
}

/// Marks every grid cell whose probe capsule does not overlap world geometry.
fn grid_passable(physics: &PhysicsWorld, character: &Character, grid: &NavGrid) -> Vec<bool> {
    let mut passable = Vec::with_capacity(grid.len());

    for row in 0..grid.rows {
        for column in 0..grid.columns {
            let blocked = physics.capsule_overlaps(character, grid.point(column, row));

            passable.push(!blocked);
        }
    }

    passable
}

/// Returns the passable cell nearest to one planar position.
fn nearest_passable(grid: &NavGrid, passable: &[bool], point: Position) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;

    for (index, open) in passable.iter().enumerate() {
        if !open {
            continue;
        }

        let cell = grid.point(index % grid.columns, index / grid.columns);
        let dx = cell.x - point.x;
        let dy = cell.y - point.y;
        let distance = dx * dx + dy * dy;

        if best.is_none_or(|(_, current)| distance.total_cmp(&current).is_lt()) {
            best = Some((index, distance));
        }
    }

    best.map(|(index, _)| index)
}

/// Runs A* over passable cells between two grid indices.
fn search_grid(grid: &NavGrid, passable: &[bool], start: usize, goal: usize) -> Option<Vec<usize>> {
    let mut g_score = vec![u32::MAX; passable.len()];
    let mut parent = vec![usize::MAX; passable.len()];
    let mut open = BinaryHeap::new();
    g_score[start] = 0;
    open.push(Reverse((heuristic(grid, start, goal), start)));

    while let Some(Reverse((_, current))) = open.pop() {
        if current == goal {
            break;
        }

        for (next, step_cost) in neighbors(grid, passable, current) {
            let tentative = g_score[current].saturating_add(step_cost);

            if tentative < g_score[next] {
                g_score[next] = tentative;
                parent[next] = current;
                open.push(Reverse((tentative + heuristic(grid, next, goal), next)));
            }
        }
    }

    if parent[goal] == usize::MAX && goal != start {
        return None;
    }

    let mut cells = Vec::new();
    let mut cursor = goal;

    while cursor != start {
        cells.push(cursor);
        cursor = parent[cursor];
    }

    cells.push(start);
    cells.reverse();

    Some(cells)
}

/// Returns passable neighboring cells and their movement costs.
fn neighbors(grid: &NavGrid, passable: &[bool], current: usize) -> Vec<(usize, u32)> {
    let column = current % grid.columns;
    let row = current / grid.columns;
    let mut result = Vec::new();

    for (dc, dr) in [
        (-1isize, 0isize),
        (1, 0),
        (0, -1),
        (0, 1),
        (-1, -1),
        (1, -1),
        (-1, 1),
        (1, 1),
    ] {
        let next_column = column as isize + dc;
        let next_row = row as isize + dr;

        if !grid_inside(grid, next_column, next_row) {
            continue;
        }

        let next_column = next_column as usize;
        let next = next_row as usize * grid.columns + next_column;
        let diagonal = dc != 0 && dr != 0;

        if neighbor_passable(
            grid,
            passable,
            next,
            diagonal,
            row,
            next_column,
            next_row as usize,
        ) {
            result.push((next, if diagonal { 14 } else { 10 }));
        }
    }

    result
}

/// Returns whether a cell coordinate lies inside the navigation grid.
fn grid_inside(grid: &NavGrid, column: isize, row: isize) -> bool {
    column >= 0 && row >= 0 && column < grid.columns as isize && row < grid.rows as isize
}

/// Returns whether one neighbor cell and any diagonal corner cuts are passable.
fn neighbor_passable(
    grid: &NavGrid,
    passable: &[bool],
    next: usize,
    diagonal: bool,
    row: usize,
    next_column: usize,
    next_row: usize,
) -> bool {
    if !passable[next] {
        return false;
    }

    if !diagonal {
        return true;
    }

    let side_a = row * grid.columns + next_column;
    let side_b = next_row * grid.columns + next % grid.columns;

    passable[side_a] && passable[side_b]
}

/// Returns the octile distance heuristic between two cells.
fn heuristic(grid: &NavGrid, current: usize, goal: usize) -> u32 {
    let dx = (current % grid.columns).abs_diff(goal % grid.columns);
    let dy = (current / grid.columns).abs_diff(goal / grid.columns);

    10 * dx.max(dy) as u32 + 4 * dx.min(dy) as u32
}

/// Converts grid cells into feet-space waypoints.
fn cell_points(grid: &NavGrid, cells: &[usize], target: Position) -> Vec<Position> {
    cells
        .iter()
        .map(|index| {
            let position = grid.point(index % grid.columns, index / grid.columns);

            Position::new(position.x, position.y, target.z)
        })
        .collect()
}

/// Greedily removes intermediate waypoints that remain visible from the anchor.
fn smooth_path(
    physics: &PhysicsWorld,
    character: &Character,
    start: Position,
    grid: &NavGrid,
    points: &[Position],
) -> Vec<Position> {
    let mut path = Vec::new();
    let mut anchor = start;
    let mut index = 0;

    while index < points.len() {
        let mut farthest = index;

        for candidate in (index..points.len()).rev() {
            let probe = Position::new(points[candidate].x, points[candidate].y, grid.probe_z);

            if physics.capsule_path_clear(character, anchor, probe) {
                farthest = candidate;
                break;
            }
        }

        path.push(points[farthest]);
        anchor = Position::new(points[farthest].x, points[farthest].y, grid.probe_z);

        if farthest + 1 >= points.len() {
            break;
        }

        index = farthest + 1;
    }

    path
}
