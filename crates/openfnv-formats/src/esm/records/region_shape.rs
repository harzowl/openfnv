//! Region polygon points, containment and edge fall-off weights.

/// One point in a region polygon, in world X/Y.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RegionPoint {
    /// World X.
    pub x: f32,

    /// World Y.
    pub y: f32,
}

/// One polygon of a region.
#[derive(Debug, Clone, PartialEq)]
pub struct RegionShape {
    /// Distance from the border over which generated content tapers in.
    pub edge_falloff: u32,

    /// Polygon points in file order.
    pub points: Vec<RegionPoint>,
}

impl RegionShape {
    /// Returns whether a point lies inside this polygon.
    ///
    /// Uses the even-odd crossing rule with a bounds reject, like the
    /// original `TESRegionPointList::IsInsideRegion`.
    #[must_use]
    pub fn contains(&self, point: RegionPoint) -> bool {
        if self.points.len() < 3 {
            return false;
        }

        let (min_x, max_x, min_y, max_y) = self.bounds();

        if point.x < min_x || point.x > max_x || point.y < min_y || point.y > max_y {
            return false;
        }

        let mut inside = false;
        let mut previous = self.points.len() - 1;

        for current in 0..self.points.len() {
            let a = self.points[current];
            let b = self.points[previous];

            if (a.y > point.y) != (b.y > point.y)
                && point.x < (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x
            {
                inside = !inside;
            }

            previous = current;
        }

        inside
    }

    /// Returns the region weight at a point, from `0` at the border to `1`
    /// at the edge fall-off distance and beyond.
    #[must_use]
    pub fn weight(&self, point: RegionPoint) -> f32 {
        if !self.contains(point) {
            return 0.0;
        }

        if self.edge_falloff < 1 {
            return 1.0;
        }

        let falloff = self.edge_falloff as f32;
        let distance = self.distance_to_edge(point);

        if distance >= falloff {
            1.0
        } else {
            distance / falloff
        }
    }

    /// Returns the polygon bounds as `(min_x, max_x, min_y, max_y)`.
    fn bounds(&self) -> (f32, f32, f32, f32) {
        self.points.iter().fold(
            (
                f32::INFINITY,
                f32::NEG_INFINITY,
                f32::INFINITY,
                f32::NEG_INFINITY,
            ),
            |(min_x, max_x, min_y, max_y), point| {
                (
                    min_x.min(point.x),
                    max_x.max(point.x),
                    min_y.min(point.y),
                    max_y.max(point.y),
                )
            },
        )
    }

    /// Returns the shortest distance from a point to a polygon edge.
    fn distance_to_edge(&self, point: RegionPoint) -> f32 {
        let mut shortest = f32::INFINITY;
        let mut previous = self.points.len() - 1;

        for current in 0..self.points.len() {
            let distance = segment_distance(point, self.points[previous], self.points[current]);

            if distance < shortest {
                shortest = distance;
            }

            previous = current;
        }

        shortest
    }
}

/// Returns the distance from `point` to the segment `a`-`b`.
fn segment_distance(point: RegionPoint, a: RegionPoint, b: RegionPoint) -> f32 {
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length_squared = dx * dx + dy * dy;

    if length_squared <= f32::EPSILON {
        return (point.x - a.x).hypot(point.y - a.y);
    }

    let projection = ((point.x - a.x) * dx + (point.y - a.y) * dy) / length_squared;
    let clamped = projection.clamp(0.0, 1.0);
    let nearest = RegionPoint {
        x: a.x + clamped * dx,
        y: a.y + clamped * dy,
    };

    (point.x - nearest.x).hypot(point.y - nearest.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square() -> RegionShape {
        RegionShape {
            edge_falloff: 10,
            points: vec![
                RegionPoint { x: 0.0, y: 0.0 },
                RegionPoint { x: 20.0, y: 0.0 },
                RegionPoint { x: 20.0, y: 20.0 },
                RegionPoint { x: 0.0, y: 20.0 },
            ],
        }
    }

    #[test]
    fn containment_uses_even_odd_crossing() {
        let shape = square();

        assert!(shape.contains(RegionPoint { x: 10.0, y: 10.0 }));
        assert!(!shape.contains(RegionPoint { x: 30.0, y: 10.0 }));
    }

    #[test]
    fn weight_tapers_from_the_border() {
        let shape = square();

        assert!((shape.weight(RegionPoint { x: 10.0, y: 10.0 }) - 1.0).abs() < 0.001);
        assert!((shape.weight(RegionPoint { x: 5.0, y: 10.0 }) - 0.5).abs() < 0.001);
        assert_eq!(shape.weight(RegionPoint { x: 0.0, y: 10.0 }), 0.0);
        assert_eq!(shape.weight(RegionPoint { x: 30.0, y: 10.0 }), 0.0);
    }
}
