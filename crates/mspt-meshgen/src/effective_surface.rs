//! Plan LS-2/LS-3 (first piece): the effective surface `G_eff` and its two-sided error certificate.
//!
//! `simplify` reduces a reference surface (`G_ref`: a labelled triangle soup, as S2 leaves it) by
//! quadric-ordered edge collapses inside smooth patches only. Every vertex on a locked edge - a
//! crease sharper than the feature angle, a label boundary, a rim or a non-manifold edge - is
//! fixed, so corners, sharp edges, intersection curves and contacts keep their identity and
//! position exactly (geometry §15A). A collapse is committed only when the resulting faces are
//! certified within `delta` of the reference in BOTH directions against the immutable reference
//! (no drift: each check is against `G_ref`, never against the previous effective surface), keep
//! the link condition, flip no face, intersect no other face, and keep each closed label's signed
//! volume within its budget. The quadric only orders the queue; it proves nothing.
//!
//! `certify_triangle` is numerics §6A's certificate: a triangle is within `delta` of a target set
//! when the distance from a representative point plus the radius of the triangle about that point
//! is within `delta` (the distance function is 1-Lipschitz); otherwise it is split at its longest
//! edge, under a work budget. UNKNOWN is never accepted.
//!
//! Not wired into the pipeline: contracts §5.1 keeps `fidelity.strategy: feature_envelope` refused
//! until the effective surface is certified end to end (plan LS-3) and every consumer from S3 to S9
//! reads it.

use mspt_geom::closest::closest_on_triangle;
use crate::predicates::{best_projection_axis, orient2d_axis, orient3d};
use mspt_core::types::Vec3;
use std::cmp::Reverse;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap};

/// What `simplify` is allowed to do.
#[derive(Debug, Clone, Copy)]
pub struct EffectiveOptions {
    /// The two-sided distance bound against the reference, in model units (numerics §6A `δ_eff`).
    pub delta: f64,
    /// Edges whose faces' normals differ by more than this are locked creases.
    pub feature_angle_deg: f64,
    /// Per closed label: the relative signed-volume change allowed.
    pub volume_error_rel: f64,
    /// Subdivisions one certificate may spend before it answers UNKNOWN.
    pub certificate_budget: usize,
    /// Reference faces one effective face may stand for; a collapse past it is refused.
    pub max_footprint: usize,
    /// Plan §3.2 rule 6: near another wall - a face of another label, or one facing the
    /// collapse's faces - the bound is `separation / gap_factor`, the separation measured by exact
    /// triangle distance; a wall in contact locks the neighbourhood. Walls beyond
    /// `gap_factor * delta` leave `delta` as it is.
    pub gap_factor: f64,
    /// Each label's bound is also at most this share of its own bounding-box diagonal (0: off), so
    /// a body small against the domain is not simplified by a bound sized for the domain (plan
    /// §4: "a small body needs a constraint relative to its own scale").
    pub body_frac: f64,
}

impl Default for EffectiveOptions {
    // AI-FUNC-SUMMARY: Defaults: delta 0 (nothing simplifies until a bound is given), 45 deg features, 1 % volume, 128 subdivisions (p1: 512 gave 5,344 faces in 296 s, 128 8,048 in 40 s, 64 8,996 in 38 s), 512-face footprints, gap factor 10; returns EffectiveOptions; side effects: none.
    fn default() -> Self {
        Self { delta: 0.0, feature_angle_deg: 45.0, volume_error_rel: 0.01, certificate_budget: 128, max_footprint: 512, gap_factor: 10.0, body_frac: 0.0 }
    }
}

/// The certificate's answer (numerics §6A rule 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Certificate {
    Accept,
    Reject,
    Unknown,
}

/// Why `simplify` refused a collapse, counted for the report.
#[derive(Debug, Clone, Default)]
pub struct EffectiveStats {
    pub faces_before: usize,
    pub faces_after: usize,
    pub collapses: usize,
    pub locked_vertices: usize,
    pub refused_link: usize,
    pub refused_flip: usize,
    pub refused_certificate: usize,
    pub refused_unknown: usize,
    pub refused_intersection: usize,
    pub refused_volume: usize,
    pub refused_footprint: usize,
    pub refused_gap: usize,
    /// Collapses certified at a bound tightened by a nearby wall (rule 6).
    pub tightened_by_gap: usize,
    /// Wall time per check (gap, intersection, certificate, the rest), for the diagnostic.
    pub seconds: [f64; 4],
}

/// `G_eff`: the simplified surface, every face's label, and the reference faces it stands for.
#[derive(Debug, Clone)]
pub struct EffectiveSurface {
    /// The reference's vertices; a collapse removes a vertex from use, never moves one.
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[u32; 3]>,
    pub labels: Vec<u32>,
    /// Per effective face: the reference faces whose area it stands for (many-to-many, sorted).
    pub sources: Vec<Vec<u32>>,
    pub stats: EffectiveStats,
}

// AI-FUNC-SUMMARY: Euclidean length of a vector; returns f64; side effects: none.
fn norm(v: Vec3) -> f64 {
    v.dot(v).sqrt()
}

// AI-FUNC-SUMMARY: Distance from a point to a triangle (closest point by Voronoi regions); returns f64; side effects: none.
fn point_triangle_distance(p: Vec3, t: &[Vec3; 3]) -> f64 {
    let a = |v: Vec3| [v.x, v.y, v.z];
    let q = closest_on_triangle(&a(p), &a(t[0]), &a(t[1]), &a(t[2]));
    norm(p.sub(Vec3::new(q[0], q[1], q[2])))
}

// AI-FUNC-SUMMARY:
// Purpose: Numerics §6A's certificate - is every point of triangle `t` within `delta` of the union of `targets`?
// Inputs: the triangle, the target triangles, the bound, and the subdivision budget.
// Returns: Accept (proved), Reject (a point of `t` is proved farther than `delta`), or Unknown (the budget ran out).
// Side effects: None.
// Notes: The distance to one convex target triangle is convex, so over a sub-triangle it peaks at a
//   corner: Accept the sub-triangle when one target is within delta of all three corners, or when
//   its centroid's distance to the union plus its radius is (the distance is 1-Lipschitz); Reject
//   when the lower bound of its centroid's distance to every target exceeds delta, else split at
//   the longest edge (ties by corner order) and recurse. The f64 distance carries a relative and an absolute
//   margin scaled by the triangle's own size, so a rounding error widens the bracket and can only
//   cost an Accept, never fake one. An empty target set rejects.
pub fn certify_triangle(t: [Vec3; 3], targets: &[[Vec3; 3]], delta: f64, budget: usize) -> Certificate {
    if targets.is_empty() {
        return Certificate::Reject;
    }
    let scale = t.iter().chain(targets.iter().flatten()).map(|p| p.x.abs().max(p.y.abs()).max(p.z.abs())).fold(1.0f64, f64::max);
    let margin = 64.0 * f64::EPSILON * scale;
    let boxes: Vec<(Vec3, Vec3)> = targets.iter().map(bbox).collect();
    // Distance from a point to a box: a lower bound on its distance to anything inside.
    let to_box = |p: Vec3, b: &(Vec3, Vec3)| {
        let d = |x: f64, lo: f64, hi: f64| if x < lo { lo - x } else if x > hi { x - hi } else { 0.0 };
        let v = Vec3::new(d(p.x, b.0.x, b.1.x), d(p.y, b.0.y, b.1.y), d(p.z, b.0.z, b.1.z));
        norm(v)
    };
    let mut stack: Vec<[Vec3; 3]> = vec![t];
    let mut spent = 0usize;
    while let Some(tri) = stack.pop() {
        // The distance to one convex target is a convex function, so its maximum over a triangle is
        // at a corner: one target within `delta` of all three corners covers the whole triangle.
        // A target can cover the sub-triangle only if its box is within `delta` of every corner.
        let covered = targets.iter().zip(&boxes).any(|(g, b)| {
            tri.iter().all(|v| to_box(*v, b) <= delta)
                && tri.iter().map(|v| point_triangle_distance(*v, g)).fold(0.0f64, f64::max) * (1.0 + 1e-12) + margin
                    <= delta
        });
        if covered {
            continue;
        }
        let c = tri[0].add(tri[1]).add(tri[2]).scale(1.0 / 3.0);
        let mut d = f64::INFINITY;
        for (g, b) in targets.iter().zip(&boxes) {
            if to_box(c, b) < d {
                d = d.min(point_triangle_distance(c, g));
            }
        }
        let d_lo = d * (1.0 - 1e-12) - margin;
        if d_lo > delta {
            return Certificate::Reject;
        }
        // The Lipschitz bound: every point is within d(c) + rho of the union of the targets. It is
        // what certifies a face lying across the shared edge of two targets - no single target
        // holds all three corners of a sub-triangle straddling it until the split is vanishingly
        // small (a1's mesh against its frozen effective surface: 19 faces UNKNOWN without it).
        let rho = tri.iter().map(|v| norm(v.sub(c))).fold(0.0f64, f64::max);
        if d * (1.0 + 1e-12) + margin + rho * (1.0 + 1e-12) + margin <= delta {
            continue;
        }
        spent += 1;
        if spent > budget {
            return Certificate::Unknown;
        }
        let edges = [(0usize, 1usize), (1, 2), (2, 0)];
        let (i, j) = edges
            .iter()
            .copied()
            .max_by(|a, b| {
                norm(tri[a.1].sub(tri[a.0])).total_cmp(&norm(tri[b.1].sub(tri[b.0]))).then(b.0.cmp(&a.0))
            })
            .unwrap_or((0, 1));
        let k = 3 - i - j;
        let m = tri[i].add(tri[j]).scale(0.5);
        stack.push([tri[i], m, tri[k]]);
        stack.push([m, tri[j], tri[k]]);
    }
    Certificate::Accept
}

// AI-FUNC-SUMMARY: Sign of an exact orientation determinant as -1, 0 or 1; returns i32; side effects: none.
fn sgn(v: f64) -> i32 {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Conservative segment-triangle contact test on exact orientation signs.
// Inputs: the segment's ends and the triangle.
// Returns: true when the segment crosses or touches the triangle, or may (coplanar with overlapping boxes).
// Side effects: None.
// Notes: Conservative on purpose: a touch is a new contact the reference does not have, so a
//   collapse that makes one is refused like a crossing.
fn segment_meets_triangle(p: Vec3, q: Vec3, t: &[Vec3; 3]) -> bool {
    let s1 = sgn(orient3d(t[0], t[1], t[2], p));
    let s2 = sgn(orient3d(t[0], t[1], t[2], q));
    if s1 * s2 > 0 {
        return false;
    }
    if s1 == 0 && s2 == 0 {
        // Coplanar: decide in the plane with exact 2D signs. A box overlap is no answer here - two
        // coplanar neighbours sharing a corner always overlap in their boxes, and p1's flat faces
        // made that most of its 8,600 intersection refusals.
        let axis = best_projection_axis(t[0], t[1], t[2]);
        let o = |a: Vec3, b: Vec3, c: Vec3| sgn(orient2d_axis(a, b, c, axis));
        let turn = o(t[0], t[1], t[2]);
        if turn == 0 {
            return true;
        }
        let inside = |x: Vec3| (0..3).all(|k| o(t[k], t[(k + 1) % 3], x) * turn >= 0);
        if inside(p) || inside(q) {
            return true;
        }
        let on = |a: Vec3, b: Vec3, x: Vec3| {
            x.x >= a.x.min(b.x) && x.x <= a.x.max(b.x) && x.y >= a.y.min(b.y) && x.y <= a.y.max(b.y) && x.z >= a.z.min(b.z) && x.z <= a.z.max(b.z)
        };
        return (0..3).any(|k| {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let (d1, d2, d3, d4) = (o(a, b, p), o(a, b, q), o(p, q, a), o(p, q, b));
            (d1 * d2 < 0 && d3 * d4 < 0)
                || (d1 == 0 && on(a, b, p))
                || (d2 == 0 && on(a, b, q))
                || (d3 == 0 && on(p, q, a))
                || (d4 == 0 && on(p, q, b))
        });
    }
    let e = [sgn(orient3d(p, q, t[0], t[1])), sgn(orient3d(p, q, t[1], t[2])), sgn(orient3d(p, q, t[2], t[0]))];
    !(e.iter().any(|s| *s > 0) && e.iter().any(|s| *s < 0))
}

// AI-FUNC-SUMMARY:
// Purpose: Whether two triangles meet anywhere they are not allowed to.
// Inputs: the two triangles by node id and the vertex table.
// Returns: true when they share no vertex and meet, or share one vertex and meet away from it; false for triangles sharing an edge.
// Side effects: None.
fn triangles_meet(a: [u32; 3], b: [u32; 3], vertices: &[Vec3]) -> bool {
    let shared: Vec<u32> = a.iter().copied().filter(|x| b.contains(x)).collect();
    if shared.len() >= 2 {
        return false;
    }
    let (ta, tb) = (a.map(|x| vertices[x as usize]), b.map(|x| vertices[x as usize]));
    let edges = |t: [u32; 3]| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])];
    let check = |e: (u32, u32), tri: &[Vec3; 3]| {
        if shared.len() == 1 && (e.0 == shared[0] || e.1 == shared[0]) {
            return false;
        }
        segment_meets_triangle(vertices[e.0 as usize], vertices[e.1 as usize], tri)
    };
    edges(a).iter().any(|e| check(*e, &tb)) || edges(b).iter().any(|e| check(*e, &ta))
}

// AI-FUNC-SUMMARY: `triangles_meet` with positions read through a function (a candidate moves one node); returns bool; side effects: none.
fn triangles_meet_at(a: [u32; 3], b: [u32; 3], at: &dyn Fn(u32) -> Vec3) -> bool {
    let mut ids: Vec<u32> = a.iter().chain(b.iter()).copied().collect();
    ids.sort_unstable();
    ids.dedup();
    let local: Vec<Vec3> = ids.iter().map(|x| at(*x)).collect();
    let map = |t: [u32; 3]| t.map(|x| ids.binary_search(&x).unwrap_or(0) as u32);
    triangles_meet(map(a), map(b), &local)
}

// AI-FUNC-SUMMARY:
// Purpose: The point minimising a plane quadric, when its 3x3 part is well conditioned.
// Inputs: the quadric's 10 upper-triangular entries.
// Returns: Some(point), or None when the determinant is tiny against the matrix's scale (a flat or creased neighbourhood, where the optimum is a line or plane).
// Side effects: None.
fn quadric_optimum(q: &[f64; 10]) -> Option<Vec3> {
    let a = [[q[0], q[1], q[2]], [q[1], q[4], q[5]], [q[2], q[5], q[7]]];
    let b = [-q[3], -q[6], -q[8]];
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    let scale = a.iter().flatten().map(|x| x.abs()).fold(0.0f64, f64::max);
    if !(det.abs() > 1e-9 * scale.powi(3)) {
        return None;
    }
    let solve = |col: usize| {
        let mut m = a;
        for r in 0..3 {
            m[r][col] = b[r];
        }
        (m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1]) - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
            + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))
            / det
    };
    let p = Vec3::new(solve(0), solve(1), solve(2));
    (p.x.is_finite() && p.y.is_finite() && p.z.is_finite()).then_some(p)
}

// AI-FUNC-SUMMARY: Distance between two segments (clamped closest points, Ericson 5.1.9); returns f64; side effects: none.
fn segment_distance(p1: Vec3, q1: Vec3, p2: Vec3, q2: Vec3) -> f64 {
    let (d1, d2, r) = (q1.sub(p1), q2.sub(p2), p1.sub(p2));
    let (a, e, f) = (d1.dot(d1), d2.dot(d2), d2.dot(r));
    let (s, t) = if a <= f64::MIN_POSITIVE && e <= f64::MIN_POSITIVE {
        (0.0, 0.0)
    } else if a <= f64::MIN_POSITIVE {
        (0.0, (f / e).clamp(0.0, 1.0))
    } else {
        let c = d1.dot(r);
        if e <= f64::MIN_POSITIVE {
            ((-c / a).clamp(0.0, 1.0), 0.0)
        } else {
            let b = d1.dot(d2);
            let denom = a * e - b * b;
            let mut s = if denom > 0.0 { ((b * f - c * e) / denom).clamp(0.0, 1.0) } else { 0.0 };
            let mut t = (b * s + f) / e;
            if t < 0.0 {
                t = 0.0;
                s = (-c / a).clamp(0.0, 1.0);
            } else if t > 1.0 {
                t = 1.0;
                s = ((b - c) / a).clamp(0.0, 1.0);
            }
            (s, t)
        }
    };
    norm(p1.add(d1.scale(s)).sub(p2.add(d2.scale(t))))
}

// AI-FUNC-SUMMARY: Distance between two triangles that do not cross (min of vertex-triangle and edge-edge distances); returns f64; side effects: none.
fn triangle_distance(a: [Vec3; 3], b: [Vec3; 3]) -> f64 {
    let mut d = f64::INFINITY;
    for p in &a {
        d = d.min(point_triangle_distance(*p, &b));
    }
    for p in &b {
        d = d.min(point_triangle_distance(*p, &a));
    }
    for i in 0..3 {
        for j in 0..3 {
            d = d.min(segment_distance(a[i], a[(i + 1) % 3], b[j], b[(j + 1) % 3]));
        }
    }
    d
}

// AI-FUNC-SUMMARY: Unit normal of a triangle (zero for a degenerate one); returns Vec3; side effects: none.
fn unit_normal(t: [Vec3; 3]) -> Vec3 {
    let n = t[1].sub(t[0]).cross(t[2].sub(t[0]));
    let l = norm(n);
    if l > 0.0 {
        n.scale(1.0 / l)
    } else {
        n
    }
}

// AI-FUNC-SUMMARY: Signed volume contribution of one triangle about the origin; returns f64; side effects: none.
fn tri_volume(t: [Vec3; 3]) -> f64 {
    t[0].dot(t[1].cross(t[2])) / 6.0
}

// AI-FUNC-SUMMARY: Area-weighted plane quadric (10 upper-triangular entries of p p^T) of one triangle; returns [f64; 10]; side effects: none.
fn face_quadric(t: [Vec3; 3]) -> [f64; 10] {
    let n = t[1].sub(t[0]).cross(t[2].sub(t[0]));
    let area = 0.5 * norm(n);
    let u = unit_normal(t);
    let p = [u.x, u.y, u.z, -u.dot(t[0])];
    let mut q = [0.0; 10];
    let mut k = 0;
    for i in 0..4 {
        for j in i..4 {
            q[k] = area * p[i] * p[j];
            k += 1;
        }
    }
    q
}

// AI-FUNC-SUMMARY: v^T Q v for the homogeneous point (v, 1); returns f64; side effects: none.
fn quadric_cost(q: &[f64; 10], v: Vec3) -> f64 {
    let x = [v.x, v.y, v.z, 1.0];
    let mut s = 0.0;
    let mut k = 0;
    for i in 0..4 {
        for j in i..4 {
            s += if i == j { q[k] * x[i] * x[j] } else { 2.0 * q[k] * x[i] * x[j] };
            k += 1;
        }
    }
    s
}

/// A uniform bucket grid over face boxes, for the intersection broad phase.
struct FaceGrid {
    cell: f64,
    buckets: HashMap<(i64, i64, i64), Vec<u32>>,
}

impl FaceGrid {
    // AI-FUNC-SUMMARY: Bucket coordinates a box covers; returns the inclusive integer ranges; side effects: none.
    fn range(&self, lo: Vec3, hi: Vec3) -> [(i64, i64); 3] {
        let f = |a: f64, b: f64| ((a / self.cell).floor() as i64, (b / self.cell).floor() as i64);
        [f(lo.x, hi.x), f(lo.y, hi.y), f(lo.z, hi.z)]
    }

    // AI-FUNC-SUMMARY: Register a face under every bucket its box covers; returns nothing; side effects: grows the grid.
    fn insert(&mut self, id: u32, t: [Vec3; 3]) {
        let (lo, hi) = bbox(&t);
        let r = self.range(lo, hi);
        for x in r[0].0..=r[0].1 {
            for y in r[1].0..=r[1].1 {
                for z in r[2].0..=r[2].1 {
                    self.buckets.entry((x, y, z)).or_default().push(id);
                }
            }
        }
    }

    // AI-FUNC-SUMMARY: Unregister a face from every bucket its (old) triangle's box covers; returns nothing; side effects: shrinks the grid.
    fn remove(&mut self, id: u32, t: [Vec3; 3]) {
        let (lo, hi) = bbox(&t);
        let r = self.range(lo, hi);
        for x in r[0].0..=r[0].1 {
            for y in r[1].0..=r[1].1 {
                for z in r[2].0..=r[2].1 {
                    if let Some(list) = self.buckets.get_mut(&(x, y, z)) {
                        list.retain(|f| *f != id);
                    }
                }
            }
        }
    }

    // AI-FUNC-SUMMARY: Faces registered under any bucket a box covers, sorted and unique; returns Vec<u32>; side effects: none.
    fn near(&self, lo: Vec3, hi: Vec3) -> Vec<u32> {
        let r = self.range(lo, hi);
        let mut out = Vec::new();
        for x in r[0].0..=r[0].1 {
            for y in r[1].0..=r[1].1 {
                for z in r[2].0..=r[2].1 {
                    if let Some(v) = self.buckets.get(&(x, y, z)) {
                        out.extend_from_slice(v);
                    }
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }
}

// AI-FUNC-SUMMARY: Axis-aligned bounding box of a triangle; returns (lo, hi); side effects: none.
fn bbox(t: &[Vec3; 3]) -> (Vec3, Vec3) {
    let lo = Vec3::new(t[0].x.min(t[1].x).min(t[2].x), t[0].y.min(t[1].y).min(t[2].y), t[0].z.min(t[1].z).min(t[2].z));
    let hi = Vec3::new(t[0].x.max(t[1].x).max(t[2].x), t[0].y.max(t[1].y).max(t[2].y), t[0].z.max(t[1].z).max(t[2].z));
    (lo, hi)
}

// AI-FUNC-SUMMARY:
// Purpose: Plan LS-2's constrained simplification of a reference surface into `G_eff`.
// Inputs: the reference's vertices, faces and per-face labels (one label per patch identity: a
//   component set and side), and the options.
// Returns: EffectiveSurface - faces over the same vertex ids, their labels and reference sources,
//   with the refusal counts.
// Side effects: None.
// Notes: Deterministic: the queue orders by (quadric cost, u, v) with `total_cmp`, and stale entries
//   are skipped by per-vertex stamps. A vertex is free only if every edge around it is shared by
//   exactly two faces of one label meeting within the feature angle and its faces form a closed fan;
//   only a free vertex `u` is removed, onto a neighbour `v`, so no locked vertex ever moves and no
//   locked edge is ever collapsed. When `v` is free too it is first tried at the quadric optimum
//   (`quadric_optimum`), then at its own position: collapsing only onto existing vertices cuts a
//   convex surface inward every time, and on a1's sphere the 1 % volume budget then bound before
//   the distance did (1,280 -> 874 faces at 1e-2; with the optimum 640, and 936 at 2e-3 where
//   vertex-only collapses managed none). `delta <= 0` returns the reference unchanged.
pub fn simplify(vertices: &[Vec3], faces: &[[u32; 3]], labels: &[u32], opts: &EffectiveOptions) -> EffectiveSurface {
    simplify_locked(vertices, faces, labels, &[], opts)
}

// AI-FUNC-SUMMARY:
// Purpose: `simplify` with vertices the caller fixes on top of the ones it detects (S2's locked curves and corners).
// Inputs: as `simplify`, plus the extra fixed vertex ids.
// Returns: EffectiveSurface.
// Side effects: None.
// Notes: The detected locks (creases, label boundaries, rims, non-manifold edges, pinched fans) cover
//   S2's curves in principle; passing the curves' nodes too means a curve the detection would miss
//   - a crease just under the feature angle that S1 still chained - is fixed all the same.
pub fn simplify_locked(vertices: &[Vec3], faces: &[[u32; 3]], labels: &[u32], extra_locked: &[u32], opts: &EffectiveOptions) -> EffectiveSurface {
    let n = vertices.len();
    let reference: Vec<[Vec3; 3]> = faces.iter().map(|f| f.map(|x| vertices[x as usize])).collect();
    let mut out = EffectiveSurface {
        vertices: vertices.to_vec(),
        faces: faces.to_vec(),
        labels: labels.to_vec(),
        sources: (0..faces.len() as u32).map(|i| vec![i]).collect(),
        stats: EffectiveStats { faces_before: faces.len(), faces_after: faces.len(), ..Default::default() },
    };
    if opts.delta <= 0.0 || faces.is_empty() {
        return out;
    }
    let mut alive = vec![true; faces.len()];
    let mut vertex_faces: Vec<Vec<u32>> = vec![Vec::new(); n];
    for (i, f) in faces.iter().enumerate() {
        for x in f {
            vertex_faces[*x as usize].push(i as u32);
        }
    }
    // Locked edges: not exactly two faces, two labels, or a crease.
    let mut edge_faces: BTreeMap<[u32; 2], Vec<u32>> = BTreeMap::new();
    for (i, f) in faces.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (f[k], f[(k + 1) % 3]);
            edge_faces.entry([a.min(b), a.max(b)]).or_default().push(i as u32);
        }
    }
    let crease_cos = opts.feature_angle_deg.to_radians().cos();
    let mut locked = vec![false; n];
    for (e, list) in &edge_faces {
        let lock = list.len() != 2
            || labels[list[0] as usize] != labels[list[1] as usize]
            || unit_normal(reference[list[0] as usize]).dot(unit_normal(reference[list[1] as usize])) < crease_cos;
        if lock {
            locked[e[0] as usize] = true;
            locked[e[1] as usize] = true;
        }
    }
    // A vertex whose faces are not one closed fan (a pinch) is locked too.
    for (v, list) in vertex_faces.iter().enumerate() {
        if locked[v] || list.is_empty() {
            continue;
        }
        let mut next: BTreeMap<u32, u32> = BTreeMap::new();
        for f in list {
            let t = faces[*f as usize];
            let k = t.iter().position(|x| *x as usize == v).unwrap_or(0);
            next.insert(t[(k + 1) % 3], t[(k + 2) % 3]);
        }
        let start = *next.keys().next().unwrap_or(&0);
        let (mut at, mut steps) = (start, 0usize);
        while let Some(nx) = next.get(&at) {
            at = *nx;
            steps += 1;
            if at == start || steps > list.len() {
                break;
            }
        }
        if at != start || steps != list.len() || next.len() != list.len() {
            locked[v] = true;
        }
    }
    for x in extra_locked {
        if let Some(l) = locked.get_mut(*x as usize) {
            *l = true;
        }
    }
    out.stats.locked_vertices = locked.iter().filter(|l| **l).count();
    let mut quadric: Vec<[f64; 10]> = vec![[0.0; 10]; n];
    for (i, f) in faces.iter().enumerate() {
        let q = face_quadric(reference[i]);
        for x in f {
            for k in 0..10 {
                quadric[*x as usize][k] += q[k];
            }
        }
    }
    let mut volume: BTreeMap<u32, f64> = BTreeMap::new();
    for (i, t) in reference.iter().enumerate() {
        *volume.entry(labels[i]).or_default() += tri_volume(*t);
    }
    let initial_volume = volume.clone();
    // Per label: the bound its own size allows (`body_frac` of its bounding-box diagonal).
    let mut label_box: BTreeMap<u32, (Vec3, Vec3)> = BTreeMap::new();
    for (i, t) in reference.iter().enumerate() {
        let (lo, hi) = bbox(t);
        let e = label_box.entry(labels[i]).or_insert((lo, hi));
        e.0 = Vec3::new(e.0.x.min(lo.x), e.0.y.min(lo.y), e.0.z.min(lo.z));
        e.1 = Vec3::new(e.1.x.max(hi.x), e.1.y.max(hi.y), e.1.z.max(hi.z));
    }
    let label_delta: BTreeMap<u32, f64> = label_box
        .iter()
        .map(|(l, (lo, hi))| (*l, if opts.body_frac > 0.0 { opts.delta.min(opts.body_frac * norm(hi.sub(*lo))) } else { opts.delta }))
        .collect();
    let mean_edge = edge_faces.keys().map(|e| norm(vertices[e[1] as usize].sub(vertices[e[0] as usize]))).sum::<f64>()
        / edge_faces.len().max(1) as f64;
    let mut grid = FaceGrid { cell: (mean_edge * 2.0).max(f64::MIN_POSITIVE), buckets: HashMap::new() };
    for (i, t) in reference.iter().enumerate() {
        grid.insert(i as u32, *t);
    }
    let mut stamp = vec![0u32; n];
    let neighbours = |v: usize, vf: &Vec<Vec<u32>>, fs: &Vec<[u32; 3]>, alive: &Vec<bool>| -> BTreeSet<u32> {
        vf[v].iter().filter(|f| alive[**f as usize]).flat_map(|f| fs[*f as usize]).filter(|x| *x as usize != v).collect()
    };
    // Where the surviving end `v` goes: when it is free too, first the quadric optimum (a new
    // position, so the surface is not only ever cut inward), then its own; a locked `v` stays put.
    let candidates = |u: usize, v: usize, quadric: &Vec<[f64; 10]>, verts: &Vec<Vec3>, locked: &Vec<bool>| -> Vec<Vec3> {
        if locked[v] {
            return vec![verts[v]];
        }
        let mut q = quadric[u];
        for k in 0..10 {
            q[k] += quadric[v][k];
        }
        match quadric_optimum(&q) {
            Some(p) => vec![p, verts[v]],
            None => vec![verts[u].add(verts[v]).scale(0.5), verts[v]],
        }
    };
    let mut heap: BinaryHeap<Reverse<(OrdF64, u32, u32, u32, u32)>> = BinaryHeap::new();
    let push = |heap: &mut BinaryHeap<_>, u: u32, v: u32, quadric: &Vec<[f64; 10]>, verts: &Vec<Vec3>, stamp: &Vec<u32>, locked: &Vec<bool>| {
        let mut q = quadric[u as usize];
        for k in 0..10 {
            q[k] += quadric[v as usize][k];
        }
        let p = candidates(u as usize, v as usize, quadric, verts, locked)[0];
        let cost = quadric_cost(&q, p);
        heap.push(Reverse((OrdF64(cost), u, v, stamp[u as usize], stamp[v as usize])));
    };
    for u in 0..n {
        if locked[u] || vertex_faces[u].is_empty() {
            continue;
        }
        for v in neighbours(u, &vertex_faces, &out.faces, &alive) {
            push(&mut heap, u as u32, v, &quadric, &out.vertices, &stamp, &locked);
        }
    }
    while let Some(Reverse((_, u, v, su, sv))) = heap.pop() {
        let (ui, vi) = (u as usize, v as usize);
        if stamp[ui] != su || stamp[vi] != sv || locked[ui] || vertex_faces[vi].is_empty() {
            continue;
        }
        let star_u: Vec<u32> = vertex_faces[ui].iter().copied().filter(|f| alive[*f as usize]).collect();
        if star_u.is_empty() {
            continue;
        }
        let gone: Vec<u32> = star_u.iter().copied().filter(|f| out.faces[*f as usize].contains(&v)).collect();
        if gone.len() != 2 {
            out.stats.refused_link += 1;
            continue;
        }
        // Link condition: the only common neighbours of u and v are the apexes of the two faces on uv.
        let apexes: BTreeSet<u32> =
            gone.iter().flat_map(|f| out.faces[*f as usize]).filter(|x| *x != u && *x != v).collect();
        let nu = neighbours(ui, &vertex_faces, &out.faces, &alive);
        let nv = neighbours(vi, &vertex_faces, &out.faces, &alive);
        let common: BTreeSet<u32> = nu.intersection(&nv).copied().collect();
        if common != apexes || apexes.len() != 2 {
            out.stats.refused_link += 1;
            continue;
        }
        // The faces the collapse changes: u's, and v's too only when v moves. A locked v (on a
        // curve, where other labels meet) stays put, so the faces around it of OTHER labels are not
        // touched - widening the star to them once overwrote their reference sources with this
        // label's, and a12's sphere came out carrying the cube's tags (`[V9]` 46, `[V6]` 50).
        let mut star: Vec<u32> = star_u.clone();
        if !locked[vi] {
            star.extend(vertex_faces[vi].iter().copied().filter(|f| alive[*f as usize]));
        }
        star.sort_unstable();
        star.dedup();
        let label = out.labels[star_u[0] as usize];
        if star.iter().any(|f| out.labels[*f as usize] != label) {
            out.stats.refused_link += 1;
            continue;
        }
        let changed: Vec<u32> = star.iter().copied().filter(|f| !gone.contains(f)).collect();
        // Sources and certificate targets are this label's reference faces only: a face of the
        // sphere is certified against the sphere, never against the cube beside it.
        let mut footprint: Vec<u32> = star
            .iter()
            .flat_map(|f| out.sources[*f as usize].iter().copied())
            .filter(|r| labels[*r as usize] == label)
            .collect();
        footprint.sort_unstable();
        footprint.dedup();
        if footprint.len() > opts.max_footprint {
            out.stats.refused_footprint += 1;
            continue;
        }
        let targets: Vec<[Vec3; 3]> = footprint.iter().map(|f| reference[*f as usize]).collect();
        let reference_normal = {
            let sum = targets.iter().fold(Vec3::new(0.0, 0.0, 0.0), |acc, t| acc.add(t[1].sub(t[0]).cross(t[2].sub(t[0]))));
            let l = norm(sum);
            if l > 0.0 { sum.scale(1.0 / l) } else { sum }
        };
        let mut collar: BTreeSet<u32> = BTreeSet::new();
        for x in nu.iter().chain(nv.iter()) {
            for f in &vertex_faces[*x as usize] {
                if alive[*f as usize] && star.binary_search(f).is_err() {
                    collar.insert(*f);
                }
            }
        }
        let label_bound = label_delta[&out.labels[star_u[0] as usize]];
        let mut local_delta = label_bound;
        let clock = std::time::Instant::now();
        // Rule 6: another wall within reach locks the neighbourhood. Faces two rings out on the
        // same sheet are neighbours, not walls; a same-label face counts as a wall only when it
        // faces the collapse (a fold or the far side of a thin part).
        {
            let mut ring: BTreeSet<u32> = BTreeSet::new();
            for f in star.iter().chain(collar.iter()) {
                for x in out.faces[*f as usize] {
                    ring.insert(x);
                }
            }
            let reach = opts.gap_factor * opts.delta;
            let normals: Vec<Vec3> = star.iter().map(|f| unit_normal(out.faces[*f as usize].map(|x| out.vertices[x as usize]))).collect();
            let (mut lo, mut hi) = (out.vertices[ui], out.vertices[ui]);
            for f in &star {
                let (a, b) = bbox(&out.faces[*f as usize].map(|x| out.vertices[x as usize]));
                lo = Vec3::new(lo.x.min(a.x), lo.y.min(a.y), lo.z.min(a.z));
                hi = Vec3::new(hi.x.max(b.x), hi.y.max(b.y), hi.z.max(b.z));
            }
            let pad = Vec3::new(reach, reach, reach);
            let mut separation = f64::INFINITY;
            for other in grid.near(lo.sub(pad), hi.add(pad)) {
                if !alive[other as usize] || star.binary_search(&other).is_ok() {
                    continue;
                }
                let t = out.faces[other as usize];
                if t.iter().any(|x| ring.contains(x)) {
                    continue;
                }
                let tri = t.map(|x| out.vertices[x as usize]);
                let (a, b) = bbox(&tri);
                let gap = |l1: f64, h1: f64, l2: f64, h2: f64| (l2 - h1).max(l1 - h2).max(0.0);
                if norm(Vec3::new(gap(lo.x, hi.x, a.x, b.x), gap(lo.y, hi.y, a.y, b.y), gap(lo.z, hi.z, a.z, b.z))) > reach.min(separation) {
                    continue;
                }
                if !(out.labels[other as usize] != label || normals.iter().any(|n| n.dot(unit_normal(tri)) < -0.5)) {
                    continue;
                }
                // The box only screens: a curved star's box reaches far inside the body.
                for f in &star {
                    separation = separation.min(triangle_distance(out.faces[*f as usize].map(|x| out.vertices[x as usize]), tri));
                }
            }
            // Rule 6: the local bound is a tenth of the measured separation, so two walls moving
            // toward each other spend at most a fifth of the gap between them; a wall in contact
            // (no separation to speak of) locks the neighbourhood.
            local_delta = label_bound.min(separation / opts.gap_factor * (1.0 - 1e-12));
            if !(local_delta > 0.0) || local_delta < label_bound * 1e-3 {
                out.stats.refused_gap += 1;
                continue;
            }
            if local_delta < label_bound {
                out.stats.tightened_by_gap += 1;
            }
        }
        out.stats.seconds[0] += clock.elapsed().as_secs_f64();
        let mut committed: Option<(Vec3, Vec<[u32; 3]>, f64)> = None;
        let mut last_refusal = 0u8;
        for p in candidates(ui, vi, &quadric, &out.vertices, &locked) {
            let at = |x: u32| if x == v { p } else { out.vertices[x as usize] };
            let pts_old = |f: [u32; 3]| f.map(|x| out.vertices[x as usize]);
            let new_faces: Vec<[u32; 3]> =
                changed.iter().map(|f| out.faces[*f as usize].map(|x| if x == u { v } else { x })).collect();
            let pts_new = |g: [u32; 3]| g.map(at);
            // No flip and no degeneracy - against the step before AND against the reference the face
            // stands for: a sliver can turn a little per collapse, each step passing the first test,
            // until it faces inward while staying within `delta` (a1 at 1e-2 did, which the
            // distance certificate cannot see).
            if changed.iter().zip(&new_faces).any(|(f, g)| {
                let (a, b) = (unit_normal(pts_old(out.faces[*f as usize])), unit_normal(pts_new(*g)));
                norm(b) == 0.0 || a.dot(b) <= 0.0 || reference_normal.dot(b) < crease_cos
            }) {
                last_refusal = 1;
                continue;
            }
            // Volume of the label, signed and running, against its starting value.
            let dv: f64 = new_faces.iter().map(|g| tri_volume(pts_new(*g))).sum::<f64>()
                - star.iter().map(|f| tri_volume(pts_old(out.faces[*f as usize]))).sum::<f64>();
            let v0 = initial_volume[&label];
            if v0.abs() > 0.0 && (volume[&label] + dv - v0).abs() > opts.volume_error_rel * v0.abs() {
                last_refusal = 2;
                continue;
            }
            let clock = std::time::Instant::now();
            // Two-sided certificate against the immutable reference. A one-point screen first (a
            // centroid farther than the bound from the other side rejects outright), then every
            // triangle in parallel; the verdict is the worst answer, so it does not depend on the
            // thread count.
            let new_tris: Vec<[Vec3; 3]> = new_faces.iter().map(|g| pts_new(*g)).collect();
            let mut near: Vec<[Vec3; 3]> = new_tris.clone();
            near.extend(collar.iter().map(|f| pts_new(out.faces[*f as usize])));
            let centroid = |t: &[Vec3; 3]| t[0].add(t[1]).add(t[2]).scale(1.0 / 3.0);
            let far = |q: Vec3, set: &[[Vec3; 3]]| {
                set.iter().map(|g| point_triangle_distance(q, g)).fold(f64::INFINITY, f64::min) > local_delta * (1.0 + 1e-9)
            };
            let screened = new_tris.iter().any(|t| far(centroid(t), &targets)) || targets.iter().any(|t| far(centroid(t), &near));
            let verdict = if screened {
                Certificate::Reject
            } else {
                let worst = |answers: Vec<Certificate>| {
                    if answers.contains(&Certificate::Reject) {
                        Certificate::Reject
                    } else if answers.contains(&Certificate::Unknown) {
                        Certificate::Unknown
                    } else {
                        Certificate::Accept
                    }
                };
                let forward = worst(
                    new_tris.par_iter().map(|t| certify_triangle(*t, &targets, local_delta, opts.certificate_budget)).collect(),
                );
                if forward == Certificate::Accept {
                    worst(targets.par_iter().map(|t| certify_triangle(*t, &near, local_delta, opts.certificate_budget)).collect())
                } else {
                    forward
                }
            };
            out.stats.seconds[2] += clock.elapsed().as_secs_f64();
            match verdict {
                Certificate::Accept => {}
                Certificate::Reject => {
                    last_refusal = 4;
                    continue;
                }
                Certificate::Unknown => {
                    last_refusal = 5;
                    continue;
                }
            }
            // Intersections last: they almost never refuse (p1: 8 of ~60,000 candidates) and cost
            // the most per candidate, so only a certified candidate pays for them.
            // Intersections with every other effective face near the new ones.
            let clock = std::time::Instant::now();
            let mut hit = false;
            'faces: for g in &new_faces {
                let (lo, hi) = bbox(&pts_new(*g));
                for other in grid.near(lo, hi) {
                    if !alive[other as usize] || star.binary_search(&other).is_ok() {
                        continue;
                    }
                    if triangles_meet_at(*g, out.faces[other as usize], &at) {
                        if std::env::var_os("RUSTMSPT_EFF_DIAG").is_some() && out.stats.refused_intersection < 3 {
                            let o = out.faces[other as usize];
                            let (lg, lo) = (label, out.labels[other as usize]);
                            eprintln!(
                                "[EFF-HIT] u {u} v {v} new {g:?} {:?} label {lg} | other {other} {o:?} {:?} label {lo} | shared {}",
                                g.map(&at),
                                o.map(&at),
                                g.iter().filter(|x| o.contains(x)).count()
                            );
                        }
                        hit = true;
                        break 'faces;
                    }
                }
            }
            out.stats.seconds[1] += clock.elapsed().as_secs_f64();
            if hit {
                last_refusal = 3;
                continue;
            }
            committed = Some((p, new_faces, dv));
            break;
        }
        let Some((p, new_faces, dv)) = committed else {
            match last_refusal {
                1 => out.stats.refused_flip += 1,
                2 => out.stats.refused_volume += 1,
                3 => out.stats.refused_intersection += 1,
                5 => out.stats.refused_unknown += 1,
                _ => out.stats.refused_certificate += 1,
            }
            continue;
        };
        // Commit. The grid forgets every face of the star at its old place first, so dead and moved
        // faces stop costing the broad phase (p1: intersection checks 17.4 s before this).
        for f in &star {
            grid.remove(*f, out.faces[*f as usize].map(|x| out.vertices[x as usize]));
        }
        for f in &gone {
            alive[*f as usize] = false;
        }
        out.vertices[vi] = p;
        // Each new face keeps only the reference faces that can lie within `delta` of it (box
        // test), and a reference face no new face's box reaches goes to the nearest one - so every
        // reference face stays tracked by some effective face, and the next collapse around it
        // certifies it again, while footprints stay local instead of growing with every collapse.
        let new_boxes: Vec<(Vec3, Vec3)> = new_faces.iter().map(|g| bbox(&g.map(|x| out.vertices[x as usize]))).collect();
        let gap = |a: &(Vec3, Vec3), b: &(Vec3, Vec3)| {
            let d = |lo1: f64, hi1: f64, lo2: f64, hi2: f64| (lo2 - hi1).max(lo1 - hi2).max(0.0);
            norm(Vec3::new(d(a.0.x, a.1.x, b.0.x, b.1.x), d(a.0.y, a.1.y, b.0.y, b.1.y), d(a.0.z, a.1.z, b.0.z, b.1.z)))
        };
        let mut local: Vec<Vec<u32>> = vec![Vec::new(); new_faces.len()];
        for r in &footprint {
            let rb = bbox(&reference[*r as usize]);
            let mut placed = false;
            let mut nearest = (f64::INFINITY, 0usize);
            for (k, nb) in new_boxes.iter().enumerate() {
                let d = gap(&rb, nb);
                if d <= opts.delta {
                    local[k].push(*r);
                    placed = true;
                }
                if d < nearest.0 {
                    nearest = (d, k);
                }
            }
            if !placed {
                local[nearest.1].push(*r);
            }
        }
        for (k, (f, g)) in changed.iter().zip(&new_faces).enumerate() {
            out.faces[*f as usize] = *g;
            out.sources[*f as usize] = std::mem::take(&mut local[k]);
            if !vertex_faces[vi].contains(f) {
                vertex_faces[vi].push(*f);
            }
            grid.insert(*f, g.map(|x| out.vertices[x as usize]));
        }
        vertex_faces[ui].clear();
        *volume.get_mut(&label).unwrap_or(&mut 0.0) += dv;
        for k in 0..10 {
            let add = quadric[ui][k];
            quadric[vi][k] += add;
        }
        out.stats.collapses += 1;
        locked[ui] = true;
        let touched: BTreeSet<u32> = nu.iter().chain(nv.iter()).copied().chain(std::iter::once(v)).filter(|x| *x != u).collect();
        for x in &touched {
            stamp[*x as usize] += 1;
        }
        for x in &touched {
            let xi = *x as usize;
            if locked[xi] {
                continue;
            }
            for y in neighbours(xi, &vertex_faces, &out.faces, &alive) {
                push(&mut heap, *x, y, &quadric, &out.vertices, &stamp, &locked);
            }
        }
    }
    let keep: Vec<usize> = (0..out.faces.len()).filter(|i| alive[*i]).collect();
    out.faces = keep.iter().map(|i| out.faces[*i]).collect();
    out.labels = keep.iter().map(|i| out.labels[*i]).collect();
    out.sources = keep.iter().map(|i| out.sources[*i].clone()).collect();
    out.stats.faces_after = out.faces.len();
    out
}

// AI-FUNC-SUMMARY:
// Purpose: Plan LS-2's hand-over: the S2 arrangement with its faces replaced by `G_eff`, for every consumer from S3 to S9.
// Inputs: the reference arrangement and the effective surface simplified from its faces (same vertex ids).
// Returns: an ArrangedSurface whose faces are the effective ones, each carrying the components, tag
//   orientations and box flag of the reference face it stands for; corner and point-feature nodes
//   no face uses any more are dropped.
// Side effects: None.
// Notes: Every face of a star carries one label (a collapse never crosses a label), so any one of
//   its sources gives the right tags. Curves are kept as they are: their nodes are fixed and every
//   locked edge survives. The registry, coincidence events and degraded neighbourhoods are the
//   reference's - S2's record of how the arrangement was made, not geometry a later stage cuts.
pub fn effective_arranged(
    reference: &crate::arrange::ArrangedSurface,
    eff: &EffectiveSurface,
) -> crate::arrange::ArrangedSurface {
    let mut out = reference.clone();
    out.vertices = eff.vertices.clone();
    out.faces = eff
        .faces
        .iter()
        .zip(&eff.sources)
        .map(|(t, src)| {
            let mut face = reference.faces[src[0] as usize].clone();
            face.nodes = t.map(|x| x as usize);
            face
        })
        .collect();
    let mut used = vec![false; out.vertices.len()];
    for f in &out.faces {
        for x in f.nodes {
            used[x] = true;
        }
    }
    out.corner_nodes.retain(|x| used[*x]);
    out.point_features.retain(|p| used[p.node]);
    out
}

/// `f64` ordered by `total_cmp`, for the deterministic queue.
#[derive(Debug, Clone, Copy, PartialEq)]
struct OrdF64(f64);

impl Eq for OrdF64 {}

impl PartialOrd for OrdF64 {
    // AI-FUNC-SUMMARY: Total order on f64 via total_cmp; returns Some(Ordering); side effects: none.
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for OrdF64 {
    // AI-FUNC-SUMMARY: Total order on f64 via total_cmp; returns Ordering; side effects: none.
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.total_cmp(&other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mspt_io::load_stl;
    use std::path::Path;

    fn soup(path: &str) -> (Vec<Vec3>, Vec<[u32; 3]>) {
        let full = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(path);
        let mesh = load_stl(&full).expect("fixture loads");
        (mesh.vertices.clone(), mesh.faces.iter().map(|f| [f.a as u32, f.b as u32, f.c as u32]).collect())
    }

    #[test]
    fn the_certificate_accepts_coincident_and_rejects_far_triangles() {
        let t = [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)];
        assert_eq!(certify_triangle(t, &[t], 1e-9, 64), Certificate::Accept);
        let lifted = t.map(|p| p.add(Vec3::new(0.0, 0.0, 0.1)));
        assert_eq!(certify_triangle(lifted, &[t], 0.05, 64), Certificate::Reject);
        assert_eq!(certify_triangle(lifted, &[t], 0.1 + 1e-9, 64), Certificate::Accept);
        // Two targets that only together cover a triangle need subdivision; none is allowed here.
        let halves = [
            [Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.5, 0.5, 0.0)],
            [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.5, 0.5, 0.0), Vec3::new(0.0, 1.0, 0.0)],
        ];
        assert_eq!(certify_triangle(t, &halves, 1e-9, 0), Certificate::Unknown);
        assert_eq!(certify_triangle(t, &halves, 1e-9, 64), Certificate::Accept);
    }

    #[test]
    fn a_sphere_loses_faces_and_stays_within_delta_both_ways() {
        let (v, f) = soup("data/fixtures/meshgen/acceptance/a1_sphere.stl");
        let labels = vec![1u32; f.len()];
        // At 2e-3 removing a vertex onto a neighbour moves the surface by about e^2 / 2R = 2.7e-3,
        // so only collapses to the quadric optimum (between the two ends) can pass.
        let tight = simplify(&v, &f, &labels, &EffectiveOptions { delta: 2e-3, ..Default::default() });
        eprintln!("[EFF-TEST] delta 2e-3: {} -> {} {:?}", f.len(), tight.faces.len(), tight.stats);
        assert!(tight.stats.collapses > 0 && tight.faces.len() < f.len());
        let delta = 1e-2;
        let opts = EffectiveOptions { delta, ..Default::default() };
        let eff = simplify(&v, &f, &labels, &opts);
        eprintln!("[EFF-TEST] delta 1e-2: {} -> {} {:?}", f.len(), eff.faces.len(), eff.stats);
        // Vertex-subset collapses only cut volume away, so the 1 % volume budget binds first.
        assert!(eff.faces.len() * 4 < f.len() * 3, "{} -> {} {:?}", f.len(), eff.faces.len(), eff.stats);
        assert_eq!(eff.stats.locked_vertices, 0);
        let reference: Vec<[Vec3; 3]> = f.iter().map(|t| t.map(|x| v[x as usize])).collect();
        let effective: Vec<[Vec3; 3]> = eff.faces.iter().map(|t| t.map(|x| eff.vertices[x as usize])).collect();
        for t in &effective {
            assert_eq!(certify_triangle(*t, &reference, delta, 100_000), Certificate::Accept);
        }
        for t in &reference {
            assert_eq!(certify_triangle(*t, &effective, delta, 100_000), Certificate::Accept);
        }
        // Closed and manifold: every edge on exactly two faces.
        let mut uses: BTreeMap<[u32; 2], usize> = BTreeMap::new();
        for t in &eff.faces {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *uses.entry([a.min(b), a.max(b)]).or_default() += 1;
            }
        }
        assert!(uses.values().all(|c| *c == 2));
        // No fold: every face faces the way the reference faces it stands for do.
        for (t, src) in eff.faces.iter().zip(&eff.sources) {
            let n = unit_normal(t.map(|x| eff.vertices[x as usize]));
            let m = src.iter().fold(Vec3::new(0.0, 0.0, 0.0), |a, r| a.add(unit_normal(reference[*r as usize])));
            assert!(n.dot(m) > 0.0, "face {t:?} folded against its sources");
        }
        // Deterministic.
        assert_eq!(simplify(&v, &f, &labels, &opts).faces, eff.faces);
    }

    #[test]
    fn coplanar_neighbours_sharing_a_corner_do_not_meet() {
        let v = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.6, 0.6, 0.0),
            Vec3::new(0.2, 0.2, 0.0),
        ];
        // Side by side in the plane z = 0, sharing corner 1 and nothing else.
        assert!(!triangles_meet([0, 1, 2], [1, 3, 4], &v));
        // Sharing corner 1 but reaching into the other's interior.
        assert!(triangles_meet([0, 1, 2], [1, 3, 5], &v));
    }

    #[test]
    fn a_wall_within_reach_tightens_the_bound() {
        let (v, f) = soup("data/fixtures/meshgen/acceptance/a1_sphere.stl");
        let centre = v.iter().fold(Vec3::new(0.0, 0.0, 0.0), |a, p| a.add(*p)).scale(1.0 / v.len() as f64);
        let radius = v.iter().map(|p| norm(p.sub(centre))).fold(0.0f64, f64::max);
        // A second sphere inside the first, `shrink` of its radius, as another label.
        let pair = |shrink: f64| {
            let mut verts = v.clone();
            verts.extend(v.iter().map(|p| centre.add(p.sub(centre).scale(shrink))));
            let off = v.len() as u32;
            let mut faces = f.clone();
            faces.extend(f.iter().map(|t| [t[0] + off, t[2] + off, t[1] + off]));
            let labels: Vec<u32> = (0..faces.len()).map(|i| if i < f.len() { 1 } else { 2 }).collect();
            (verts, faces, labels)
        };
        let delta = 2e-3;
        // Gap 0.03 R: well inside 10 delta, so nothing may move.
        let (verts, faces, labels) = pair(0.97);
        let close = simplify(&verts, &faces, &labels, &EffectiveOptions { delta, ..Default::default() });
        assert!(radius * 0.03 < 10.0 * delta);
        // Every collapse there is held to a tenth of the gap, so the walls keep at least 80 % of it.
        assert!(close.stats.collapses == 0 || close.stats.tightened_by_gap > 0, "{:?}", close.stats);
        let side = |label: u32| -> Vec<[Vec3; 3]> {
            close.faces.iter().zip(&close.labels).filter(|(_, l)| **l == label).map(|(t, _)| t.map(|x| close.vertices[x as usize])).collect()
        };
        let (outer, inner) = (side(1), side(2));
        let gap = inner.iter().flat_map(|a| outer.iter().map(move |b| triangle_distance(*a, *b))).fold(f64::INFINITY, f64::min);
        assert!(gap >= 0.8 * radius * 0.03 * 0.99, "gap {gap} of {}", radius * 0.03);
        // Gap 0.5 R: far beyond reach, so both spheres simplify.
        eprintln!("[EFF-TEST] far case");
        let (verts, faces, labels) = pair(0.5);
        let far = simplify(&verts, &faces, &labels, &EffectiveOptions { delta, ..Default::default() });
        assert!(far.stats.collapses > 0 && far.stats.refused_gap == 0 && far.stats.tightened_by_gap == 0, "{:?}", far.stats);
    }

    #[test]
    fn a_cube_keeps_every_corner_and_edge() {
        let (v, f) = soup("data/fixtures/meshgen/acceptance/a2_cube.stl");
        let labels = vec![1u32; f.len()];
        let eff = simplify(&v, &f, &labels, &EffectiveOptions { delta: 1e-2, ..Default::default() });
        assert_eq!(eff.faces, f, "every vertex of a cube is a corner");
        assert_eq!(eff.stats.collapses, 0);
    }

    #[test]
    fn a_label_boundary_is_locked() {
        let (v, f) = soup("data/fixtures/meshgen/acceptance/a1_sphere.stl");
        // Two labels split by the sign of each face's centroid z: the equator ring must survive.
        let labels: Vec<u32> = f
            .iter()
            .map(|t| if t.iter().map(|x| v[*x as usize].z).sum::<f64>() > 3.0 * 0.5 { 1 } else { 2 })
            .collect();
        let eff = simplify(&v, &f, &labels, &EffectiveOptions { delta: 1e-2, ..Default::default() });
        let mut boundary_before: BTreeSet<[u32; 2]> = BTreeSet::new();
        let mut boundary_after: BTreeSet<[u32; 2]> = BTreeSet::new();
        for (set, faces, labels) in [(&mut boundary_before, &f, &labels), (&mut boundary_after, &eff.faces, &eff.labels)] {
            let mut by_edge: BTreeMap<[u32; 2], BTreeSet<u32>> = BTreeMap::new();
            for (t, l) in faces.iter().zip(labels.iter()) {
                for k in 0..3 {
                    let (a, b) = (t[k], t[(k + 1) % 3]);
                    by_edge.entry([a.min(b), a.max(b)]).or_default().insert(*l);
                }
            }
            set.extend(by_edge.into_iter().filter(|(_, l)| l.len() > 1).map(|(e, _)| e));
        }
        assert!(!boundary_before.is_empty());
        assert_eq!(boundary_before, boundary_after);
        assert!(eff.faces.len() < f.len());
    }
}
