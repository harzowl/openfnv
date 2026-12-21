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
    let dot_ab_ap = ab.dot(ap);
    let dot_ac_ap = ac.dot(ap);

    if dot_ab_ap <= 0.0 && dot_ac_ap <= 0.0 {
        return a;
    }

    let bp = point - b;
    let dot_ab_bp = ab.dot(bp);
    let dot_ac_bp = ac.dot(bp);

    if dot_ab_bp >= 0.0 && dot_ac_bp <= dot_ab_bp {
        return b;
    }

    let vc = dot_ab_ap * dot_ac_bp - dot_ab_bp * dot_ac_ap;

    if vc <= 0.0 && dot_ab_ap >= 0.0 && dot_ab_bp <= 0.0 {
        return a + ab * (dot_ab_ap / (dot_ab_ap - dot_ab_bp));
    }

    let cp = point - c;
    let dot_ab_cp = ab.dot(cp);
    let dot_ac_cp = ac.dot(cp);

    if dot_ac_cp >= 0.0 && dot_ab_cp <= dot_ac_cp {
        return c;
    }

    let vb = dot_ab_cp * dot_ac_ap - dot_ab_ap * dot_ac_cp;

    if vb <= 0.0 && dot_ac_ap >= 0.0 && dot_ac_cp <= 0.0 {
        return a + ac * (dot_ac_ap / (dot_ac_ap - dot_ac_cp));
    }

    let va = dot_ab_bp * dot_ac_cp - dot_ab_cp * dot_ac_bp;
    let bc_bp_dot = dot_ac_bp - dot_ab_bp;
    let cb_cp_dot = dot_ab_cp - dot_ac_cp;

    if va <= 0.0 && bc_bp_dot >= 0.0 && cb_cp_dot >= 0.0 {
        return b + (c - b) * (bc_bp_dot / (bc_bp_dot + cb_cp_dot));
    }

    triangle_interior_point(a, ab, ac, va, vb, vc)
}

/// Returns the barycentric interior point inside the nearest triangle region.
fn triangle_interior_point(a: Vector, ab: Vector, ac: Vector, va: f32, vb: f32, vc: f32) -> Vector {
    let inverse = 1.0 / (va + vb + vc);

    a + ab * (vb * inverse) + ac * (vc * inverse)
}

/// Parameters locating the closest points along two line segments.
struct SegmentParameters {
    /// Parameter along the first segment.
    first: f32,

    /// Parameter along the second segment.
    second: f32,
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
/// The inputs are the endpoints of the first and second segments; parallel and
/// degenerate segments fall back to an endpoint on the other segment.
fn closest_points_on_segments(
    first_start: Vector,
    first_end: Vector,
    second_start: Vector,
    second_end: Vector,
) -> ClosestPoints {
    let first_edge = first_end - first_start;
    let second_edge = second_end - second_start;
    let r = first_start - second_start;
    let a = first_edge.dot(first_edge);
    let e = second_edge.dot(second_edge);
    let f = second_edge.dot(r);
    let parameters = if a <= SEGMENT_EPSILON && e <= SEGMENT_EPSILON {
        SegmentParameters {
            first: 0.0,
            second: 0.0,
        }
    } else if a <= SEGMENT_EPSILON {
        SegmentParameters {
            first: 0.0,
            second: (f / e).clamp(0.0, 1.0),
        }
    } else {
        segment_parameters(first_edge, second_edge, r, a, e, f)
    };

    ClosestPoints {
        first: first_start + first_edge * parameters.first,
        second: second_start + second_edge * parameters.second,
    }
}

/// Returns closest-point parameters for two non-degenerate segment starts.
fn segment_parameters(
    first_edge: Vector,
    second_edge: Vector,
    r: Vector,
    a: f32,
    e: f32,
    f: f32,
) -> SegmentParameters {
    let c = first_edge.dot(r);

    if e <= SEGMENT_EPSILON {
        return SegmentParameters {
            first: (-c / a).clamp(0.0, 1.0),
            second: 0.0,
        };
    }

    let b = first_edge.dot(second_edge);
    let denominator = a * e - b * b;
    let mut first = if denominator.abs() > SEGMENT_EPSILON {
        ((b * f - c * e) / denominator).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut second = (b * first + f) / e;

    if second < 0.0 {
        second = 0.0;
        first = (-c / a).clamp(0.0, 1.0);
    } else if second > 1.0 {
        second = 1.0;
        first = ((b - c) / a).clamp(0.0, 1.0);
    }

    SegmentParameters { first, second }
}
