//! LOD planning tests.

use std::sync::Arc;

use super::*;

fn drawn(coord: CellCoord) -> Arc<DrawnCells> {
    let radius = super::super::ring::DEFAULT_RADIUS;
    let cells = (coord.x - radius..=coord.x + radius)
        .flat_map(|x| (coord.y - radius..=coord.y + radius).map(move |y| (x, y)));

    Arc::new(DrawnCells::new(cells))
}

#[test]
fn drawn_cells_cover_the_ring() {
    let cells = drawn(CellCoord::new(-18, 0));

    assert!(cells.contains(-21, -3));
    assert!(cells.contains(-15, 3));
    assert!(!cells.contains(-22, 0));
}

#[test]
fn object_requests_do_not_add_the_block_translation() {
    let drawn = drawn(CellCoord::new(-14, 9));
    let request = object_request(
        "wastelandnv",
        4,
        Block {
            x: -16,
            y: 8,
            high: false,
        },
        &drawn,
    );

    assert_eq!(request.extra.x, 0.0);
    assert_eq!(request.extra.z, 0.0);
    assert!(request.extra.y < 0.0);
}

#[test]
fn long_range_blocks_are_only_a_fallback() {
    let coord = CellCoord::new(0, 0);
    let drawn = drawn(coord);
    let sets = BlockSets {
        full: BTreeSet::new(),
        high: BTreeSet::from([(16, 0)]),
    };
    let requests = object_requests("wastelandnv", 4, &drawn, coord, &sets);

    assert_eq!(requests.len(), 1);
    assert!(requests[0].path.contains(".high."));
}

#[test]
fn object_blocks_load_to_the_object_distance() {
    let coord = CellCoord::new(0, 0);
    let sets = BlockSets {
        full: BTreeSet::from([(24, 0)]),
        high: BTreeSet::new(),
    };
    let loaded = drawn(coord);
    let requests = object_requests("wastelandnv", 4, &loaded, coord, &sets);

    assert_eq!(requests.len(), 1);
    assert!(requests[0].path.contains("x24.y0"));
}

#[test]
fn object_blocks_stop_loading_past_the_far_distance() {
    let coord = CellCoord::new(0, 0);
    let drawn = drawn(coord);
    let sets = BlockSets {
        full: BTreeSet::from([(64, 0)]),
        high: BTreeSet::new(),
    };
    let requests = object_requests("wastelandnv", 4, &drawn, coord, &sets);

    assert!(requests.is_empty());
}

#[test]
fn full_block_wins_over_the_long_range_variant() {
    let sets = BlockSets {
        full: BTreeSet::from([(0, 0)]),
        high: BTreeSet::from([(0, 0)]),
    };
    let coord = CellCoord::new(0, 0);
    let drawn = drawn(coord);
    let requests = object_requests("wastelandnv", 4, &drawn, coord, &sets);

    assert_eq!(requests.len(), 1);
    assert!(!requests[0].path.contains(".high."));
}

#[test]
fn parses_object_block_coordinates() {
    assert_eq!(
        block_coord("wastelandnv.level4.high.x-8.y20.nif"),
        Some((-8, 20))
    );
    assert_eq!(block_coord("wastelandnv.level4.x4.y-4.nif"), Some((4, -4)));
}
