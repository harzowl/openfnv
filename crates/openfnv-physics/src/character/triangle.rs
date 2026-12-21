//! Closest points between a capsule axis segment and a triangle.

use rapier3d::parry::shape::Triangle;
use rapier3d::prelude::*;

/// Threshold for treating a segment as degenerate.
const SEGMENT_EPSILON: f32 = 1.0e-12;

/// Returns the closest point on a triangle to `point`.
fn closest_point_on_triangle(point: Vector, a: Vector, b: Vector, c: Vector) -> Vector {
    let ab = b - a;
    let ac = c - a;
    let ap = point - a;
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);

    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }

    let bp = point - b;
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);

    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }

    let vc = d1 * d4 - d3 * d2;

    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a + ab * (d1 / (d1 - d3));
    }

    let cp = point - c;
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);

    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }

    let vb = d5 * d2 - d1 * d6;

    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a + ac * (d2 / (d2 - d6));
    }

    let va = d3 * d6 - d5 * d4;
    let edge_d3 = d4 - d3;
    let edge_d5 = d5 - d6;

    if va <= 0.0 && edge_d3 >= 0.0 && edge_d5 >= 0.0 {
        return b + (c - b) * (edge_d3 / (edge_d3 + edge_d5));
    }

    let inverse = 1.0 / (va + vb + vc);

    a + ab * (vb * inverse) + ac * (vc * inverse)
}

/// The closest pair of points on two line segments.
struct ClosestPoints {
    /// Point on the first segment nearest the second segment.
    first: Vector,

    /// Point on the second segment nearest the first segment.
    second: Vector,
}

/// The closest points between a capsule axis segment and a triangle.
pub(crate) struct SegmentTriangleClosest {
    /// Point on the capsule axis segment nearest the triangle.
    pub(crate) on_segment: Vector,

    /// Point on the triangle nearest the capsule axis segment.
    pub(crate) on_triangle: Vector,
}

impl SegmentTriangleClosest {
    /// Returns the closest points on a segment and a triangle.
    ///
    /// The first point is on the segment; the second is on the triangle.
    pub(crate) fn closest(start: Vector, end: Vector, triangle: &Triangle) -> Self {
        let a = triangle.a;
        let b = triangle.b;
        let c = triangle.c;
        let mut best = Self {
            on_segment: start,
            on_triangle: closest_point_on_triangle(start, a, b, c),
        };
        let mut best_distance = (best.on_segment - best.on_triangle).length_squared();

        for point in [start, end] {
            let candidate = closest_point_on_triangle(point, a, b, c);
            let distance = (point - candidate).length_squared();

            if distance < best_distance {
                best = Self {
                    on_segment: point,
                    on_triangle: candidate,
                };
                best_distance = distance;
            }
        }

        for (edge_start, edge_end) in [(a, b), (b, c), (c, a)] {
            let candidate = closest_points_on_segments(start, end, edge_start, edge_end);
            let distance = (candidate.first - candidate.second).length_squared();

            if distance < best_distance {
                best = Self {
                    on_segment: candidate.first,
                    on_triangle: candidate.second,
                };
                best_distance = distance;
            }
        }

        best
    }
}

/// Returns the closest points on two line segments.
///
/// The inputs are the endpoints `p1..q1` and `p2..q2`; parallel and degenerate
/// segments fall back to an endpoint on the other segment.
fn closest_points_on_segments(p1: Vector, q1: Vector, p2: Vector, q2: Vector) -> ClosestPoints {
    let d1 = q1 - p1;
    let d2 = q2 - p2;
    let r = p1 - p2;
    let a = d1.dot(d1);
    let e = d2.dot(d2);
    let f = d2.dot(r);
    let (s, t);

    if a <= SEGMENT_EPSILON && e <= SEGMENT_EPSILON {
        s = 0.0;
        t = 0.0;
    } else if a <= SEGMENT_EPSILON {
        s = 0.0;
        t = (f / e).clamp(0.0, 1.0);
    } else {
        let c = d1.dot(r);

        if e <= SEGMENT_EPSILON {
            t = 0.0;
            s = (-c / a).clamp(0.0, 1.0);
        } else {
            let b = d1.dot(d2);
            let denominator = a * e - b * b;
            let mut parameter = if denominator.abs() > SEGMENT_EPSILON {
                ((b * f - c * e) / denominator).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut other = (b * parameter + f) / e;

            if other < 0.0 {
                other = 0.0;
                parameter = (-c / a).clamp(0.0, 1.0);
            } else if other > 1.0 {
                other = 1.0;
                parameter = ((b - c) / a).clamp(0.0, 1.0);
            }

            s = parameter;
            t = other;
        }
    }

    ClosestPoints {
        first: p1 + d1 * s,
        second: p2 + d2 * t,
    }
}
