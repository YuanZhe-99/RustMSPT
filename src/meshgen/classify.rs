//! S6 - Classification: which solid component owns each lattice vertex, the
//! ownership records that seeds, and the active-patch filter
//! (PLAN §10.8 and §5.2, SPEC_meshgen_numerics §2/§6.1, SPEC_meshgen_geometry §9
//! and its arbitration entries ARB-8/ARB-9).
//!
//! The decision is a **parity count**: shoot a ray from the vertex along a fixed
//! direction and count how many of the component's faces it crosses; odd means
//! inside. Every crossing test is exact - five `orient3d` calls per candidate
//! triangle, each through the §6.1 static filter with an exact fallback - so the
//! answer is a topological fact, not a tolerance.
//!
//! **What makes it robust is the degeneracy handling, not the arithmetic.** A ray
//! that grazes an edge or a vertex makes some `orient3d` exactly zero, and a
//! parity count is then meaningless rather than merely imprecise. Any zero
//! therefore abandons the whole ray and re-shoots down a **fixed direction
//! sequence** (ARB-9); only when all of them degenerate does the vertex fall
//! through to the generalized winding number with a WARN. Because the sequence is
//! fixed and the tests are exact, two runs - and two machines - take the same
//! branch.
//!
//! Three component kinds are treated differently, and the difference is
//! normative: a `SolidClosed` component is classified by parity, a
//! `SolidDefective` one (S2b could not certify its closure) goes straight to the
//! winding number, and a `Sheet` **never claims volume at all** regardless of any
//! winding evidence - the hard guard of PLAN §10.4, restated in
//! SPEC_meshgen_geometry §9.1 row 10.

use crate::io::vtu::{ArrayData, DataArray, VtuDoc, VTK_TETRA};
use crate::meshgen::arrange::{ArrangeComponent, ArrangedFace, ArrangedSurface};
use crate::meshgen::lattice::Lattice;
use crate::meshgen::predicates::orient3d_filtered;
use crate::meshgen::topo::{generalized_winding_number, ComponentClassification, RebuiltTopology};
use crate::types::Vec3;
use rayon::prelude::*;
use smallvec::SmallVec;
use std::collections::BTreeMap;

/// The frozen ray-direction sequence (ARB-9). The components are deliberately
/// arbitrary and mutually unrelated, so a feature that degenerates one direction is
/// not aligned with the next; the first is the plan's "fixed irrational ray" and the
/// rest are its re-shoots. Normalization is not required - only the direction
/// matters. They are *not* digits of any named constant: a recognisable constant
/// invites someone to "tidy" it into `std::f64::consts::…`, and a direction that
/// happens to be a simple ratio is exactly the kind that lines up with lattice
/// diagonals and face normals.
pub const RAY_DIRECTIONS: [[f64; 3]; 5] = [
    [0.713_250_410_236_1, 0.394_719_638_517_3, 0.172_306_891_402_7],
    [0.284_193_726_508_9, -0.619_374_205_831_6, 0.450_723_189_647_2],
    [-0.193_748_260_147_3, 0.437_291_058_426_9, 0.879_416_302_753_1],
    [0.824_105_396_718_4, 0.157_384_920_635_8, -0.506_274_819_360_2],
    [-0.458_391_702_463_5, -0.253_640_817_529_4, 0.629_473_158_074_6],
];

/// Grid cells per axis in the projection plane used to find candidate triangles.
const PROJECTION_GRID_DIM: i64 = 512;

/// How far off a face to probe when asking whether it is buried inside its own
/// self-intersecting component. Scaled by the square root of the triangle's own size, so
/// the probe stays local to the face at any resolution while clearing the surface itself.
const ACTIVE_FACE_PROBE: f64 = 1.0e-3;

// AI-FUNC-SUMMARY:
// Purpose: Which side of a component a tet (or vertex) is on, for the sparse ownership record.
// Notes: `Outside` is the *absent* state of PLAN §5.2's record - it is stored here only so a
//   diagnostic can tell "known outside" from "never asked". `Ambiguous` means the lattice cell
//   straddles the surface: S8's cut resolves it, and `resolve()` refuses to run on it
//   (SPEC_meshgen_geometry §9.2 row 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    Outside,
    Inside,
    Ambiguous,
}

// AI-FUNC-SUMMARY: Where a record entry came from; matches the contract's `provenance` cell array; side effects: none.
// Notes: `Lattice` is the default because S6 is where every record starts; later stages overwrite
//   it as they take ownership of a cell.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum Provenance {
    #[default]
    Lattice = 0,
    Cut = 1,
    Arbitrated = 2,
    Junction = 3,
    Band = 4,
}

// AI-FUNC-SUMMARY:
// Purpose: One tet's sparse ownership record (PLAN §5.2).
// Notes: Entries are sorted by component and hold only components the tet is *not* plainly outside
//   of - absent is outside, which is what keeps the record sparse on a lattice where almost every
//   cell is background.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct OwnershipRecord {
    pub entries: SmallVec<[(i32, Side); 2]>,
    pub provenance: Provenance,
}

impl OwnershipRecord {
    // AI-FUNC-SUMMARY: The side this record records for one component (absent = Outside); returns Side; side effects: none.
    pub fn side_of(&self, component: i32) -> Side {
        self.entries
            .iter()
            .find(|(x, _)| *x == component)
            .map(|(_, side)| *side)
            .unwrap_or(Side::Outside)
    }

    // AI-FUNC-SUMMARY: Whether any entry is still unresolved, which S10 must refuse; returns bool; side effects: none.
    pub fn is_ambiguous(&self) -> bool {
        self.entries.iter().any(|(_, side)| *side == Side::Ambiguous)
    }
}

// AI-FUNC-SUMMARY: How the classification was reached, per vertex-component decision; side effects: none.
#[derive(Debug, Clone, Default)]
pub struct ClassifyStats {
    pub n_vertices: usize,
    pub n_solid_components: usize,
    pub n_sheet_components: usize,
    pub n_defective_components: usize,
    /// Decisions taken by the first ray of the sequence.
    pub n_first_ray: usize,
    /// Decisions that needed a re-shoot because a ray hit a degenerate feature (ARB-9).
    pub n_reshoots: usize,
    /// Decisions routed to the winding number **by design**, because the component
    /// is one S2b could not certify closed. Expected, not a warning.
    pub n_defective_gwn: usize,
    /// Decisions that exhausted the whole ray sequence and fell through to the
    /// winding number. This one *is* a warning.
    pub n_gwn_fallback: usize,
    /// Crossing tests where the §6.1 static filter could not certify the f64 sign
    /// and the exact predicate had to run.
    pub n_filter_uncertain: usize,
    pub n_inside_pairs: usize,
    pub n_tets_background: usize,
    pub n_tets_owned: usize,
    pub n_tets_ambiguous: usize,
    pub n_inactive_faces: usize,
}

// AI-FUNC-SUMMARY:
// Purpose: The S6 result: per-vertex ownership, the seeded per-tet records, resolved region keys,
//   and the active-patch mask.
// Notes: `region_key` indexes `region_sets`, which is the contract's region-set table. It is the
//   *preliminary* label - a tet still marked `Ambiguous` for some component resolves to what its
//   definite entries say, and S8's cut is what makes it final.
#[derive(Debug, Clone)]
pub struct Classification {
    pub solid_components: Vec<i32>,
    pub vertex_inside: Vec<bool>,
    pub records: Vec<OwnershipRecord>,
    pub region_sets: Vec<Vec<i32>>,
    pub region_key: Vec<i32>,
    pub active_face: Vec<bool>,
    pub warnings: Vec<String>,
    pub stats: ClassifyStats,
}

impl Classification {
    // AI-FUNC-SUMMARY: Whether lattice vertex `vertex` is inside solid component slot `slot`; returns bool; side effects: none.
    pub fn is_inside(&self, vertex: usize, slot: usize) -> bool {
        self.vertex_inside[vertex * self.solid_components.len() + slot]
    }
}

// ---------------------------------------------------------------------------
// resolve() - SPEC_meshgen_geometry §9
// ---------------------------------------------------------------------------

// AI-FUNC-SUMMARY:
// Purpose: The frozen label rule (SPEC_meshgen_geometry §9.1): the inside set, reduced to its
//   minimum-priority members.
// Inputs: a record and the priority of each component.
// Returns: the sorted region key; `{0}` (background) when nothing owns the tet.
// Side effects: None.
// Notes: Integer set operations only (predicate class **I**) - no geometry is consulted here, which
//   is why the truth table can be frozen. `Ambiguous` entries do not enter `S`: at S6 they mean
//   "the cut will decide", and S10 must refuse a record that still carries one.
pub fn resolve(record: &OwnershipRecord, priority_of: &BTreeMap<i32, u32>) -> Vec<i32> {
    let inside: Vec<i32> = record
        .entries
        .iter()
        .filter(|(_, side)| *side == Side::Inside)
        .map(|(x, _)| *x)
        .collect();
    let Some(minimum) = inside
        .iter()
        .filter_map(|x| priority_of.get(x).copied())
        .min()
    else {
        return vec![0];
    };
    let mut key: Vec<i32> = inside
        .into_iter()
        .filter(|x| priority_of.get(x).copied() == Some(minimum))
        .collect();
    key.sort_unstable();
    key.dedup();
    if key.is_empty() {
        vec![0]
    } else {
        key
    }
}

// ---------------------------------------------------------------------------
// The projected candidate grid
// ---------------------------------------------------------------------------

/// Triangles bucketed by their footprint in the plane perpendicular to one ray
/// direction, so a ray from any point reduces to a 2D point lookup.
struct ProjectionGrid {
    axis_u: Vec3,
    axis_v: Vec3,
    origin: [f64; 2],
    cell: f64,
    dims: [i64; 2],
    buckets: Vec<Vec<u32>>,
}

impl ProjectionGrid {
    // AI-FUNC-SUMMARY:
    // Purpose: Bucket triangles by their footprint perpendicular to `direction`.
    // Inputs: the triangles' corner points and the ray direction.
    // Returns: ProjectionGrid.
    // Side effects: None.
    // Notes: A ray along `direction` is a single point in this plane, so the candidate set is one
    //   bucket lookup - no traversal. The grid is only ever a *superset* filter; every candidate
    //   still goes through the exact test, so its resolution affects speed and nothing else.
    fn build(triangles: &[[Vec3; 3]], direction: Vec3) -> ProjectionGrid {
        let axis_u = if direction.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let axis_u = {
            let projected = axis_u.sub(direction.scale(axis_u.dot(direction) / direction.dot(direction)));
            let norm = projected.dot(projected).sqrt();
            projected.scale(1.0 / norm)
        };
        let axis_v = {
            let cross = direction.cross(axis_u);
            let norm = cross.dot(cross).sqrt();
            cross.scale(1.0 / norm)
        };
        let project = |p: Vec3| -> [f64; 2] { [p.dot(axis_u), p.dot(axis_v)] };

        let mut lo = [f64::INFINITY; 2];
        let mut hi = [f64::NEG_INFINITY; 2];
        for triangle in triangles {
            for corner in triangle {
                let q = project(*corner);
                for axis in 0..2 {
                    lo[axis] = lo[axis].min(q[axis]);
                    hi[axis] = hi[axis].max(q[axis]);
                }
            }
        }
        if triangles.is_empty() {
            lo = [0.0, 0.0];
            hi = [1.0, 1.0];
        }
        let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(f64::MIN_POSITIVE);
        let side = (triangles.len() as f64).sqrt().ceil().max(1.0) as i64;
        let side = side.clamp(1, PROJECTION_GRID_DIM);
        let cell = span / side as f64;
        let dims = [
            (((hi[0] - lo[0]) / cell).floor() as i64 + 1).clamp(1, side),
            (((hi[1] - lo[1]) / cell).floor() as i64 + 1).clamp(1, side),
        ];
        let mut grid = ProjectionGrid {
            axis_u,
            axis_v,
            origin: lo,
            cell,
            dims,
            buckets: vec![Vec::new(); (dims[0] * dims[1]) as usize],
        };
        for (index, triangle) in triangles.iter().enumerate() {
            let mut tlo = [f64::INFINITY; 2];
            let mut thi = [f64::NEG_INFINITY; 2];
            for corner in triangle {
                let q = project(*corner);
                for axis in 0..2 {
                    tlo[axis] = tlo[axis].min(q[axis]);
                    thi[axis] = thi[axis].max(q[axis]);
                }
            }
            let (u0, v0) = grid.cell_of(tlo);
            let (u1, v1) = grid.cell_of(thi);
            for v in v0..=v1 {
                for u in u0..=u1 {
                    grid.buckets[(v * grid.dims[0] + u) as usize].push(index as u32);
                }
            }
        }
        grid
    }

    // AI-FUNC-SUMMARY: Grid coordinates of a projected point, clamped into the grid; returns (i64, i64); side effects: none.
    fn cell_of(&self, q: [f64; 2]) -> (i64, i64) {
        let axis = |value: f64, base: f64, dim: i64| -> i64 {
            (((value - base) / self.cell).floor() as i64).clamp(0, dim - 1)
        };
        (
            axis(q[0], self.origin[0], self.dims[0]),
            axis(q[1], self.origin[1], self.dims[1]),
        )
    }

    // AI-FUNC-SUMMARY: Candidate triangle indices whose footprint covers the ray from `point`; returns a slice; side effects: none.
    fn candidates(&self, point: Vec3) -> &[u32] {
        &self.buckets[self.bucket_of(point) as usize]
    }

    // AI-FUNC-SUMMARY: Index of the bucket `candidates` reads for `point`, computed in f64; returns u32; side effects: none.
    fn bucket_of(&self, point: Vec3) -> u32 {
        let (u, v) = self.cell_of([point.dot(self.axis_u), point.dot(self.axis_v)]);
        (v * self.dims[0] + u) as u32
    }

    // AI-FUNC-SUMMARY: The buckets as CSR (offsets, items) for upload to the GPU; returns the two arrays; side effects: none.
    #[allow(dead_code)]
    fn csr(&self) -> (Vec<u32>, Vec<u32>) {
        let mut start = Vec::with_capacity(self.buckets.len() + 1);
        let mut items = Vec::new();
        start.push(0u32);
        for bucket in &self.buckets {
            items.extend_from_slice(bucket);
            start.push(items.len() as u32);
        }
        (start, items)
    }
}

// ---------------------------------------------------------------------------
// The exact crossing test
// ---------------------------------------------------------------------------

/// One ray-triangle test: crossed, missed, or degenerate (a zero `orient3d`,
/// meaning the ray grazes an edge, a vertex, or the triangle's plane).
enum Crossing {
    Miss,
    Hit,
    Degenerate,
}

// AI-FUNC-SUMMARY:
// Purpose: The exact side of a triangle's plane a point is on, with an infinitesimal offset along
//   the ray direction resolving an exact zero.
// Returns: Some(+1/-1), or None when even the offset cannot decide.
// Side effects: Counts filter escalations.
// Notes: This is what makes the stage usable on axis-aligned input. A lattice vertex sitting
//   *exactly* on a face plane - `z = 0.4` on a grid whose nodes include `z = 0.4`, which is the
//   common case, not the corner case - makes `orient3d(a, b, c, p)` exactly zero, and **no
//   re-shoot can help**, because the plane test does not depend on the ray direction at all.
//   Treating it as a degeneracy sent 1.1% of all decisions to the winding number on the review
//   scene.
//
//   The fix is the standard symbolic perturbation: classify `p + delta*direction` for an
//   infinitesimal `delta > 0`. `orient3d(a, b, c, .)` is affine in its last argument with gradient
//   the triangle normal, so the perturbed sign is `sign(n . direction)`. The whole ray shares one
//   `direction`, so the perturbed point is a single consistent point just off the surface and the
//   parity count stays well-defined. When `n . direction` is not certifiably nonzero - the ray lies
//   in the plane - there is nothing to decide and the caller re-shoots, which *does* help there.
fn plane_side(
    triangle: [Vec3; 3],
    point: Vec3,
    direction: Vec3,
    uncertain: &mut usize,
) -> Option<i8> {
    let (a, b, c) = (triangle[0], triangle[1], triangle[2]);
    let (sign, certified, _, _) = orient3d_filtered(a, b, c, point);
    if !certified {
        *uncertain += 1;
    }
    if sign != 0 {
        return Some(sign);
    }
    let normal = b.sub(a).cross(c.sub(a));
    let dot = normal.dot(direction);
    // Static filter on the dot product: three products and two sums, so an error
    // bound of 3u on the sum of magnitudes certifies the sign.
    let magnitude = (normal.x * direction.x).abs()
        + (normal.y * direction.y).abs()
        + (normal.z * direction.z).abs();
    if dot.abs() > 4.0 * f64::EPSILON * magnitude {
        Some(if dot > 0.0 { 1 } else { -1 })
    } else {
        None
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Exact segment-triangle crossing test for the parity count.
// Inputs: the segment `p -> q`, its direction, the triangle, and a counter for filter escalations.
// Returns: Crossing.
// Side effects: Increments `uncertain` when the §6.1 static filter could not certify a sign.
// Notes: Five `orient3d` calls: two decide whether the segment straddles the triangle's plane,
//   three whether the *line* passes through the triangle's interior (all three of the same nonzero
//   sign). A zero in the *plane* tests is resolved by `plane_side`'s perturbation; a zero in the
//   *line* tests is a real degeneracy - the ray passes exactly through an edge or a vertex - and it
//   abandons the ray, because perturbing along the direction does not move the line and so cannot
//   resolve it. Rounding such a hit either way silently corrupts the count for the whole vertex,
//   which is what the re-shoot sequence exists for.
fn segment_crosses_triangle(
    p: Vec3,
    q: Vec3,
    direction: Vec3,
    triangle: [Vec3; 3],
    uncertain: &mut usize,
) -> Crossing {
    let (a, b, c) = (triangle[0], triangle[1], triangle[2]);
    let Some(plane_p) = plane_side(triangle, p, direction, uncertain) else {
        return Crossing::Degenerate;
    };
    let Some(plane_q) = plane_side(triangle, q, direction, uncertain) else {
        return Crossing::Degenerate;
    };
    if plane_p == plane_q {
        return Crossing::Miss;
    }
    let mut sign_of = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| -> i8 {
        let (sign, certified, _, _) = orient3d_filtered(a, b, c, d);
        if !certified {
            *uncertain += 1;
        }
        sign
    };
    let s0 = sign_of(p, q, a, b);
    let s1 = sign_of(p, q, b, c);
    let s2 = sign_of(p, q, c, a);
    if s0 == 0 || s1 == 0 || s2 == 0 {
        return Crossing::Degenerate;
    }
    if s0 == s1 && s1 == s2 {
        Crossing::Hit
    } else {
        Crossing::Miss
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Parity of one point against one component's faces along one direction.
// Returns: Some(true/false) for inside/outside, or None when the ray hit a degenerate feature.
// Side effects: Counts filter escalations.
// Notes: The far endpoint is `p + reach * direction` with `reach` past the whole scene, so the
//   segment test *is* the ray test. Rounding that endpoint perturbs the direction by an ulp, which
//   is harmless - the direction only has to avoid degeneracies, and when it fails to, the caller
//   re-shoots rather than trusting it.
fn parity_along(
    point: Vec3,
    direction: Vec3,
    reach: f64,
    triangles: &[[Vec3; 3]],
    grid: &ProjectionGrid,
    uncertain: &mut usize,
) -> Option<bool> {
    let far = point.add(direction.scale(reach));
    let mut crossings = 0usize;
    for index in grid.candidates(point) {
        match segment_crosses_triangle(
            point,
            far,
            direction,
            triangles[*index as usize],
            uncertain,
        ) {
            Crossing::Hit => crossings += 1,
            Crossing::Miss => {}
            Crossing::Degenerate => return None,
        }
    }
    Some(crossings % 2 == 1)
}

/// One solid's geometry for S6's accelerated parity pass (plan M-7, GK-1): triangles and the first
/// ray direction's projection-grid buckets, flattened for upload.
pub struct ParityGeometry<'a> {
    /// Triangles as nine f32 each (a, b, c).
    pub triangles: &'a [f32],
    /// CSR offsets into `items`, one more than the bucket count.
    pub bucket_start: &'a [u32],
    /// Triangle indices per bucket.
    pub items: &'a [u32],
    /// The ray direction and the far-endpoint distance (at least the domain diagonal).
    pub direction: [f32; 3],
    pub reach: f32,
}

/// A device that answers S6's first-ray parity for many points at once, certified: code 0 outside,
/// 1 inside, 2 uncertain. Uncertain points are decided by the CPU, so the result is the CPU's.
pub trait ParityAccelerator: Sync {
    // AI-FUNC-SUMMARY: Certified parity codes for the points (each with its f64-computed bucket); returns codes or an error; side effects: device work.
    fn codes(&self, geometry: &ParityGeometry, points: &[f32], buckets: &[u32]) -> Result<Vec<u32>, String>;
    // AI-FUNC-SUMMARY: A one-line name of the device for the stage log; returns String; side effects: none.
    fn describe(&self) -> String;
}

// AI-FUNC-SUMMARY:
// Purpose: `parity_along` as the S6 GPU kernel (plan M-7, GK-1) evaluates it: the same candidates,
//   every orient3d in f32 under certificate G1 rev 1.4, the far endpoint computed in f32.
// Inputs: the point, the direction, the reach, the component's triangles and the grid's candidates.
// Returns: Some(inside) only when every test was certified - then it equals `parity_along`'s
//   answer for the same direction; None when any test was uncertain, which sends the vertex to the
//   CPU path (re-shoots and the symbolic perturbation stay there).
// Side effects: None.
// Notes: The CPU reference the shader is held to. No far endpoint is formed: orient3d(p, q, x, y)
//   with q = p + reach·dir is reach·det[p - y, dir, x - y], and the far side of a triangle's plane is
//   the sign of det[dir, b - a, c - a] - so the only operand errors are the conversions and the
//   subtractions, never a reach-scaled endpoint. A plane the ray crosses only beyond the box (where
//   the CPU's finite ray would see no crossing) is a miss either way, because the triangle lies in
//   the box. `_reach` is kept for the signature the shader's host shares.
pub(crate) fn parity_f32_certified(
    point: Vec3,
    direction: Vec3,
    _reach: f64,
    triangles: &[[Vec3; 3]],
    candidates: &[u32],
) -> Option<bool> {
    use crate::meshgen::predicates::{orient3d_f32_certified_inputs, UNIT_ROUNDOFF_F32 as U};
    let f = |v: Vec3| [v.x as f32, v.y as f32, v.z as f32];
    let conv = |v: [f32; 3]| v.map(|x| U * (x as f64).abs() / (1.0 - U));
    // A difference of two operands with their bounds: the f32 result, and its distance from the
    // true difference (both operands' bounds plus the subtraction's own rounding).
    let sub = |x: [f32; 3], ex: [f64; 3], y: [f32; 3], ey: [f64; 3]| {
        let d = [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
        let e = [0, 1, 2].map(|k| ex[k] + ey[k] + U * (d[k] as f64).abs() / (1.0 - U));
        (d, e)
    };
    let zero = [0.0f32; 3];
    let exact = [0.0f64; 3];
    // sign of det[x, y, z] as `orient3d(x, y, z, 0)` reports it.
    let det3 = |x: ([f32; 3], [f64; 3]), y: ([f32; 3], [f64; 3]), z: ([f32; 3], [f64; 3])| {
        orient3d_f32_certified_inputs([x.0, y.0, z.0, zero], [x.1, y.1, z.1, exact])
    };
    let p = f(point);
    let ep = conv(p);
    let dir = (f(direction), conv(f(direction)));
    let mut crossings = 0usize;
    for index in candidates {
        let t = triangles[*index as usize];
        let (a, b, c) = (f(t[0]), f(t[1]), f(t[2]));
        let (ea, eb, ec) = (conv(a), conv(b), conv(c));
        // Which side of the plane the point is on, and which side the ray ends on beyond the box:
        // orient3d(a, b, c, p + t·dir) tends to t·det[dir, b - a, c - a].
        let side_p = orient3d_f32_certified_inputs([a, b, c, p], [ea, eb, ec, ep])?;
        let side_far = det3(dir, sub(b, eb, a, ea), sub(c, ec, a, ea))?;
        if side_p == side_far {
            continue;
        }
        // orient3d(p, q, x, y) = reach·det[p - y, dir, x - y]: the line tests need no far point.
        let s0 = det3(sub(p, ep, b, eb), dir, sub(a, ea, b, eb))?;
        let s1 = det3(sub(p, ep, c, ec), dir, sub(b, eb, c, ec))?;
        let s2 = det3(sub(p, ep, a, ea), dir, sub(c, ec, a, ea))?;
        if s0 == s1 && s1 == s2 {
            crossings += 1;
        }
    }
    Some(crossings % 2 == 1)
}

// ---------------------------------------------------------------------------
// The stage
// ---------------------------------------------------------------------------

// AI-FUNC-SUMMARY: Inputs to S6; side effects: none.
#[derive(Debug, Clone)]
pub struct ClassifyOptions {
    pub domain_min: Vec3,
    pub domain_max: Vec3,
}

impl Default for ClassifyOptions {
    // AI-FUNC-SUMMARY: The unit domain; returns ClassifyOptions; side effects: none.
    fn default() -> Self {
        ClassifyOptions {
            domain_min: Vec3::new(0.0, 0.0, 0.0),
            domain_max: Vec3::new(1.0, 1.0, 1.0),
        }
    }
}

/// One component's faces, gathered once and shared by every vertex query.
struct ComponentGeometry {
    x: i32,
    triangles: Vec<[Vec3; 3]>,
    /// The same faces as `triangles`, kept in arranged form for the winding-number
    /// fallback, which needs the surface's own indexing.
    faces: Vec<ArrangedFace>,
    grids: Vec<ProjectionGrid>,
    defective: bool,
    /// Closed (every edge used an even number of times, consistently) but meeting itself: parity
    /// is undefined, and the winding number equals the SIGNED ray-crossing count, which the grids
    /// answer in a few tests instead of a sum over every face (`signed_inside`).
    signed: bool,
    /// Index into the arranged surface's faces of each entry of `triangles`.
    face_ids: Vec<usize>,
    /// The triangles S8 cuts along once the active mask is known: `triangles` minus faces S6
    /// found buried inside the component's own union (`restrict_to_active`). `None` until then.
    active_triangles: Option<Vec<[Vec3; 3]>>,
    /// R-A4 precedence: a lower number wins the overlap.
    priority: u32,
}

// AI-FUNC-SUMMARY:
// Purpose: The per-solid-component geometry S6 classifies against, kept so a later stage can ask
//   the same inside/outside question at a point the lattice has no vertex at.
// Notes: Built once and shared. S8 needs it for `SPEC_meshgen_geometry.md` §7.5 - a junction cell's
//   pieces are classified at an interior sample, because the pieces do not exist until S8 makes
//   them and so have no S6 answer to inherit. Before 2026-08-07 they inherited the parent's record
//   verbatim, and a straddling parent's record is `Ambiguous` for every component crossing it;
//   `resolve()` drops `Ambiguous` entries, so those pieces resolved to `{0}` and the material was
//   **lost to background**, not merely chamfered. Rebuilding this from scratch in S8 would double
//   the projection grids, hence one build shared by both stages.
pub struct PointClassifier {
    solids: Vec<ComponentGeometry>,
    /// Each sheet component's triangles (plan M-4.4, A-11). A sheet owns no volume, so it has no
    /// slot and no inside test; S8 still has to cut along it, so its geometry is kept here.
    sheets: Vec<(i32, Vec<[Vec3; 3]>)>,
    /// Arranged-surface vertices, for the winding-number fallback's indexing.
    vertices: Vec<Vec3>,
    reach: f64,
    n_sheets: usize,
    n_defective: usize,
    /// Each component's surface as merged coplanar convex polygons (`merge_coplanar`), what S8
    /// cuts along; empty until merged, when `polygons_of` hands back the triangles themselves.
    polygons: Vec<(i32, Vec<Vec<Vec3>>)>,
    /// A uniform grid over each entry of `polygons`, for `polygons_near`.
    polygon_grids: Vec<PolygonGrid>,
}

/// A bucket grid over one component's polygons, by bounding box. S8 asks for the polygons near one
/// lattice face millions of times; scanning the whole surface each time was most of S8 on a4.
struct PolygonGrid {
    boxes: Vec<[Vec3; 2]>,
    lo: Vec3,
    cell: [f64; 3],
    n: usize,
    buckets: Vec<Vec<u32>>,
}

impl PolygonGrid {
    // AI-FUNC-SUMMARY: Bucket polygons by bounding box on an n^3 grid (n ~ cube root of the count, at most 64); returns the grid; side effects: none.
    fn build(polygons: &[Vec<Vec3>]) -> PolygonGrid {
        let boxes: Vec<[Vec3; 2]> = polygons
            .iter()
            .map(|p| {
                let mut lo = p[0];
                let mut hi = p[0];
                for v in p {
                    lo = Vec3::new(lo.x.min(v.x), lo.y.min(v.y), lo.z.min(v.z));
                    hi = Vec3::new(hi.x.max(v.x), hi.y.max(v.y), hi.z.max(v.z));
                }
                [lo, hi]
            })
            .collect();
        let mut lo = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut hi = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for b in &boxes {
            lo = Vec3::new(lo.x.min(b[0].x), lo.y.min(b[0].y), lo.z.min(b[0].z));
            hi = Vec3::new(hi.x.max(b[1].x), hi.y.max(b[1].y), hi.z.max(b[1].z));
        }
        let n = ((boxes.len() as f64).cbrt().round() as usize).clamp(1, 64);
        let span = |a: f64, b: f64| ((b - a) / n as f64).max(f64::MIN_POSITIVE);
        let cell = if boxes.is_empty() {
            [1.0; 3]
        } else {
            [span(lo.x, hi.x), span(lo.y, hi.y), span(lo.z, hi.z)]
        };
        let mut grid = PolygonGrid { boxes: Vec::new(), lo, cell, n, buckets: vec![Vec::new(); n * n * n] };
        for (i, b) in boxes.iter().enumerate() {
            let (r0, r1) = grid.range(b[0], b[1]);
            for x in r0[0]..=r1[0] {
                for y in r0[1]..=r1[1] {
                    for z in r0[2]..=r1[2] {
                        grid.buckets[(x * n + y) * n + z].push(i as u32);
                    }
                }
            }
        }
        grid.boxes = boxes;
        grid
    }

    // AI-FUNC-SUMMARY: The bucket index range a box covers, clamped to the grid; returns (low, high) per axis; side effects: none.
    fn range(&self, lo: Vec3, hi: Vec3) -> ([usize; 3], [usize; 3]) {
        let at = |v: f64, o: f64, c: f64| -> usize {
            let k = ((v - o) / c).floor();
            if k.is_nan() || k < 0.0 {
                0
            } else {
                (k as usize).min(self.n - 1)
            }
        };
        (
            [at(lo.x, self.lo.x, self.cell[0]), at(lo.y, self.lo.y, self.cell[1]), at(lo.z, self.lo.z, self.cell[2])],
            [at(hi.x, self.lo.x, self.cell[0]), at(hi.y, self.lo.y, self.cell[1]), at(hi.z, self.lo.z, self.cell[2])],
        )
    }

    // AI-FUNC-SUMMARY: Indices of the polygons whose bounding box meets [lo, hi], ascending; returns a Vec; side effects: none.
    fn near(&self, lo: Vec3, hi: Vec3) -> Vec<u32> {
        let (r0, r1) = self.range(lo, hi);
        let n = self.n;
        let mut out: Vec<u32> = Vec::new();
        for x in r0[0]..=r1[0] {
            for y in r0[1]..=r1[1] {
                for z in r0[2]..=r1[2] {
                    out.extend_from_slice(&self.buckets[(x * n + y) * n + z]);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out.retain(|i| {
            let b = &self.boxes[*i as usize];
            b[0].x <= hi.x && b[1].x >= lo.x && b[0].y <= hi.y && b[1].y >= lo.y && b[0].z <= hi.z && b[1].z >= lo.z
        });
        out
    }
}

impl PointClassifier {
    // AI-FUNC-SUMMARY:
    // Purpose: Gather each closed solid component's faces and its five ray-projection grids.
    // Inputs: the clipped arranged surface, the S2b topology, and the domain.
    // Returns: PointClassifier.
    // Side effects: None.
    // Notes: Sheets are skipped - they never own volume (SPEC §9.1 row 10). A component is routed
    //   to the winding number when S2b could not certify its closure **or** when it intersects
    //   itself, because ray parity counts every shell crossing and flips on the extra faces.
    pub fn build(
        surface: &ArrangedSurface,
        topo: &RebuiltTopology,
        options: &ClassifyOptions,
    ) -> Self {
        // Which components meet *themselves*: an S2 intersection curve whose component set
        // is a single component is that component's own shells interpenetrating.
        let mut self_intersecting: std::collections::BTreeSet<i32> =
            std::collections::BTreeSet::new();
        for curve in &surface.curves {
            if curve.kind != crate::meshgen::arrange::ArrangedCurveKind::Intersection {
                continue;
            }
            let mut components: SmallVec<[i32; 2]> = curve.components.clone();
            components.sort_unstable();
            components.dedup();
            if components.len() == 1 {
                self_intersecting.insert(components[0]);
            }
        }
        // Coplanar self-overlap looks like it belongs here too - parity is equally undefined
        // on a coincident face pair, and S2 reports 144 overlays against 72 proper
        // intersections on the strut lattice. Extending the rule to any self-coincidence
        // event was tried (2026-08-06) and is **not** an improvement: the lattice is unchanged
        // at 8,680 (its overlays are already covered by the intersection rule, same
        // components) while a touching cube-and-limb goes 251 -> 324. Reverted.

        let mut solids: Vec<ComponentGeometry> = Vec::new();
        let mut sheets: Vec<(i32, Vec<[Vec3; 3]>)> = Vec::new();
        let mut n_sheets = 0usize;
        let mut n_defective = 0usize;
        for component in &surface.components {
            let classification = topo
                .classifications
                .get(&component.x)
                .copied()
                .unwrap_or(ComponentClassification::Sheet);
            match classification {
                ComponentClassification::Sheet => {
                    n_sheets += 1;
                    let triangles: Vec<[Vec3; 3]> = surface
                        .faces
                        .iter()
                        .filter(|face| face.components.contains(&component.x))
                        .map(|face| face.nodes.map(|n| surface.vertices[n]))
                        .collect();
                    if !triangles.is_empty() {
                        sheets.push((component.x, triangles));
                    }
                    continue;
                }
                ComponentClassification::SolidDefective => n_defective += 1,
                ComponentClassification::SolidClosed => {}
            }
            let face_ids: Vec<usize> = surface
                .faces
                .iter()
                .enumerate()
                .filter(|(_, face)| face.components.contains(&component.x))
                .map(|(id, _)| id)
                .collect();
            let faces: Vec<ArrangedFace> =
                face_ids.iter().map(|id| surface.faces[*id].clone()).collect();
            let closed_oriented = oriented_closed(&faces);
            let triangles: Vec<[Vec3; 3]> = faces
                .iter()
                .map(|face| {
                    [
                        surface.vertices[face.nodes[0]],
                        surface.vertices[face.nodes[1]],
                        surface.vertices[face.nodes[2]],
                    ]
                })
                .collect();
            if triangles.is_empty() {
                continue;
            }
            let grids: Vec<ProjectionGrid> = RAY_DIRECTIONS
                .iter()
                .map(|direction| {
                    ProjectionGrid::build(
                        &triangles,
                        Vec3::new(direction[0], direction[1], direction[2]),
                    )
                })
                .collect();
            solids.push(ComponentGeometry {
                x: component.x,
                priority: component.priority,
                triangles,
                faces,
                face_ids,
                active_triangles: None,
                grids,
                // GWN is required for a **self-intersecting** component as well as an
                // uncertifiable one. Ray parity counts every shell crossing, so where a
                // component's own shells interpenetrate a ray picks up the extra faces and the
                // parity flips on them: measured on a lattice of 15 overlapping boxes, 202 of
                // 300 sampled edges carried an "Inside" verdict for a point outside the
                // component's own bounding box. S2b certifies such an input `1 closed, 0
                // defective` - true in the every-edge-used-twice sense and badly misleading -
                // so the existing gate never fired and the fast path answered nonsense.
                defective: classification == ComponentClassification::SolidDefective
                    || self_intersecting.contains(&component.x),
                signed: classification == ComponentClassification::SolidClosed
                    && self_intersecting.contains(&component.x)
                    && closed_oriented,
            });
        }
        let extent = options.domain_max.sub(options.domain_min);
        let reach = 4.0 * extent.dot(extent).sqrt().max(f64::MIN_POSITIVE);
        PointClassifier {
            solids,
            sheets,
            vertices: surface.vertices.clone(),
            reach,
            n_sheets,
            n_defective,
            polygons: Vec::new(),
            polygon_grids: Vec::new(),
        }
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Merge every component's coplanar neighbouring triangles into convex polygons, the
    //   facets S8 traces and clips (`cdt::merge_coplanar_convex`).
    // Inputs: the planarity tolerance (normalized length) and the edges never merged across (the
    //   arrangement's locked curves).
    // Side effects: replaces the stored polygons; call after `restrict_to_active`.
    // Notes: The inside tests keep reading the triangles; only what the cut is constrained by
    //   changes, so a flat face's file triangulation no longer becomes edges of the mesh.
    pub fn merge_coplanar(&mut self, tol: f64, barriers: &[[Vec3; 2]]) {
        let mut ids: Vec<i32> = Vec::new();
        let mut sets: Vec<&[[Vec3; 3]]> = Vec::new();
        for slot in 0..self.solids.len() {
            ids.push(self.solids[slot].x);
            sets.push(self.triangles_of(slot));
        }
        for (x, t) in &self.sheets {
            ids.push(*x);
            sets.push(t.as_slice());
        }
        let merged = crate::meshgen::cdt::merge_coplanar_convex(&sets, tol, barriers);
        self.polygons = ids.into_iter().zip(merged).collect();
        self.polygon_grids = self.polygons.iter().map(|(_, p)| PolygonGrid::build(p)).collect();
    }

    // AI-FUNC-SUMMARY:
    // Purpose: The polygons of `polygons_of` whose bounding box meets the box [lo, hi], in the
    //   order `polygons_of` lists them.
    // Inputs: the component and the query box (the caller inflates it by its own tolerance).
    // Returns: borrowed polygons, ascending by index; every triangle when no merge ran.
    // Side effects: None.
    // Notes: A subset in the original order, so a caller whose result depends only on which
    //   polygons touch its region (`trace_on_face`, `fragment_facets_in_cell`) gets the same answer
    //   as from the whole surface.
    pub fn polygons_near(&self, component: i32, lo: Vec3, hi: Vec3) -> Vec<&[Vec3]> {
        if let Some(k) = self.polygons.iter().position(|(x, _)| *x == component) {
            let polygons = &self.polygons[k].1;
            return self.polygon_grids[k].near(lo, hi).into_iter().map(|i| polygons[i as usize].as_slice()).collect();
        }
        self.surface_of(component).iter().map(|t| t.as_slice()).collect()
    }

    // AI-FUNC-SUMMARY: A component's surface as the polygons S8 cuts along - merged when `merge_coplanar` ran, its triangles otherwise; returns a Cow of polygons, empty for an unknown component; side effects: none.
    pub fn polygons_of(&self, component: i32) -> std::borrow::Cow<'_, [Vec<Vec3>]> {
        if let Some((_, p)) = self.polygons.iter().find(|(x, _)| *x == component) {
            return std::borrow::Cow::Borrowed(p.as_slice());
        }
        std::borrow::Cow::Owned(self.surface_of(component).iter().map(|t| t.to_vec()).collect())
    }

    // AI-FUNC-SUMMARY: How many solid components own a slot here; returns usize; side effects: none.
    pub fn slots(&self) -> usize {
        self.solids.len()
    }

    // AI-FUNC-SUMMARY: How many components S2b classified as sheets, for the S6 stats line; returns usize; side effects: none.
    pub fn n_sheets(&self) -> usize {
        self.n_sheets
    }

    // AI-FUNC-SUMMARY: How many solid components S2b could not certify closed, for the S6 stats line; returns usize; side effects: none.
    pub fn n_defective(&self) -> usize {
        self.n_defective
    }

    // AI-FUNC-SUMMARY: A component's surface - a solid's material-bounding triangles or a sheet's - for callers that cut along it without asking inside/outside; returns a slice, empty for an unknown component; side effects: none.
    pub fn surface_of(&self, component: i32) -> &[[Vec3; 3]] {
        if let Some(slot) = self.slot_of(component) {
            return self.triangles_of(slot);
        }
        self.sheets
            .iter()
            .find(|(x, _)| *x == component)
            .map(|(_, t)| t.as_slice())
            .unwrap_or(&[])
    }

    // AI-FUNC-SUMMARY: The component id at one slot; returns i32; side effects: none.
    pub fn component_at(&self, slot: usize) -> i32 {
        self.solids[slot].x
    }

    // AI-FUNC-SUMMARY: The slot a component id occupies, if it is a classified solid; returns Option<usize>; side effects: none.
    // AI-FUNC-SUMMARY:
    // Purpose: One component's surface triangles, for callers that need the geometry itself rather
    //   than an inside/outside answer.
    // Inputs: the component's slot.
    // Returns: its triangles, or an empty slice for a slot that is not a closed solid.
    // Side effects: None.
    // Notes: `SPEC_meshgen_geometry.md` §7.2's mesher takes "the cell's tet, its clipped surface
    //   fragments, and its curve segments" — so something has to hand it the surface, and the
    //   classifier is already holding exactly that. Exposing it here rather than threading the
    //   arranged surface through `CutOptions` keeps one owner for the geometry and keeps the two
    //   consistent by construction: a fragment cut from these triangles cannot disagree with the
    //   `inside` answers used to label the pieces it produces.
    pub fn triangles_of(&self, slot: usize) -> &[[Vec3; 3]] {
        self.solids
            .get(slot)
            .map(|solid| solid.active_triangles.as_deref().unwrap_or(solid.triangles.as_slice()))
            .unwrap_or(&[])
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Make `triangles_of` return only the faces that bound material, once S6 knows them.
    // Inputs: S6's `active_face` mask over the arranged surface's faces.
    // Returns: None.
    // Side effects: fills each solid's `active_triangles`; the inside test keeps using every face.
    // Notes: A self-intersecting component (a8's strut lattice) carries faces buried inside its own
    //   union. They are needed for the winding number and are not material boundaries: S7 already
    //   drops them (`active_face`), and S8's face traces and fragment clips must too, or a cell is
    //   cut along a wall with the same material on both sides.
    pub fn restrict_to_active(&mut self, active_face: &[bool]) {
        for solid in &mut self.solids {
            let kept: Vec<[Vec3; 3]> = solid
                .face_ids
                .iter()
                .zip(solid.triangles.iter())
                .filter(|(id, _)| active_face.get(**id).copied().unwrap_or(true))
                .map(|(_, t)| *t)
                .collect();
            solid.active_triangles = Some(kept);
        }
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Whether a point lies inside another solid of strictly higher precedence (lower
    //   priority number, R-A4) than the one in `slot` - where `slot`'s surface is inactive and its
    //   side decides nothing.
    // Inputs: the point, the solid slot, the uncertain-predicate counter.
    // Returns: bool.
    // Side effects: adds to `uncertain`.
    // Notes: Equal priorities preserve the overlap (R-A3), so they never hide each other.
    pub fn hidden_by_precedence(&self, point: Vec3, slot: usize, uncertain: &mut usize) -> bool {
        let own = self.solids[slot].priority;
        (0..self.solids.len())
            .any(|other| other != slot && self.solids[other].priority < own && self.inside(point, other, uncertain))
    }

    pub fn slot_of(&self, component: i32) -> Option<usize> {
        self.solids.iter().position(|solid| solid.x == component)
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Whether `point` lies inside the solid component at `slot`.
    // Inputs: the point, the slot, and a counter for filter escalations.
    // Returns: bool.
    // Side effects: increments `uncertain` per exact-predicate escalation.
    // Notes: The five-ray sequence of PLAN §10.5 with the winding number as the fallback, which is
    //   the same decision procedure S6 runs per lattice vertex - deliberately the same code, so a
    //   piece sampled here and a vertex classified there cannot disagree about the same point.
    pub fn inside(&self, point: Vec3, slot: usize, uncertain: &mut usize) -> bool {
        let solid = &self.solids[slot];
        if solid.defective {
            return defective_inside(point, solid, &self.vertices, self.reach, uncertain);
        }
        for (attempt, direction) in RAY_DIRECTIONS.iter().enumerate() {
            let direction = Vec3::new(direction[0], direction[1], direction[2]);
            if let Some(inside) = parity_along(
                point,
                direction,
                self.reach,
                &solid.triangles,
                &solid.grids[attempt],
                uncertain,
            ) {
                return inside;
            }
        }
        winding_inside(point, &solid.faces, &self.vertices)
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Run S6 - classify every lattice vertex against every solid component, seed the ownership
//   records, resolve preliminary region keys, and mark inactive surface patches.
// Inputs: the S5 lattice, the clipped arranged surface, the S2b topology, and the domain.
// Returns: Classification.
// Side effects: None (warnings are collected into the result, not printed).
// Notes: Parallel over vertices in the permitted shape (PLAN §12.5) - each vertex writes its own
//   slice of a pre-sized buffer and reads only shared immutable geometry, so nothing depends on
//   scheduling. The per-vertex filter-escalation counts are summed by a serial fold afterwards for
//   the same reason.
pub fn classify_lattice(
    lattice: &Lattice,
    surface: &ArrangedSurface,
    topo: &RebuiltTopology,
    options: &ClassifyOptions,
) -> Classification {
    let classifier = PointClassifier::build(surface, topo, options);
    classify_lattice_with(lattice, &classifier, surface, options)
}

// AI-FUNC-SUMMARY:
// Purpose: `classify_lattice` against a `PointClassifier` the caller already built.
// Inputs: the S5 lattice, the shared classifier, the clipped arranged surface, and the domain.
// Returns: Classification.
// Side effects: None (warnings are collected into the result, not printed).
// Notes: The pipeline uses this form because S8 needs the same classifier (§7.5) and building the
//   projection grids twice is pure waste. `classify_lattice` is the four-argument wrapper.
pub fn classify_lattice_with(
    lattice: &Lattice,
    classifier: &PointClassifier,
    surface: &ArrangedSurface,
    options: &ClassifyOptions,
) -> Classification {
    classify_lattice_memo(lattice, classifier, surface, options, &mut VertexMemo::default(), None)
}

/// Per-vertex S6 answers keyed by the vertex's exact coordinates: the inside bit per solid slot
/// and the vertex's own diagnostic counts, so a reused answer reproduces the same statistics.
pub type VertexMemo = std::collections::HashMap<[u64; 3], (SmallVec<[bool; 4]>, [usize; 5])>;

// AI-FUNC-SUMMARY:
// Purpose: `classify_lattice_with`, reusing per-vertex answers from earlier calls on the same
//   classifier and surface.
// Inputs: as `classify_lattice_with`, plus the memo (empty on the first call).
// Returns: Classification - identical to `classify_lattice_with`'s.
// Side effects: adds this lattice's new vertices to the memo.
// Notes: A vertex's answer is a pure function of its position, the classifier and the ray
//   sequence, so a lattice vertex the K1 loop did not move is not re-shot. The memo is only valid
//   for one classifier; never share it across surfaces. It is looked up, never iterated.
pub fn classify_lattice_memo(
    lattice: &Lattice,
    classifier: &PointClassifier,
    surface: &ArrangedSurface,
    options: &ClassifyOptions,
    memo: &mut VertexMemo,
    accelerator: Option<&dyn ParityAccelerator>,
) -> Classification {
    let s6_timing = std::env::var_os("RUSTMSPT_TIME_STAGES").is_some();
    let mut s6_clock = std::time::Instant::now();
    let mut s6_lap = |label: &str| {
        if s6_timing {
            println!("[S6-TIME] {} {:?}", label, s6_clock.elapsed());
        }
        s6_clock = std::time::Instant::now();
    };
    let priority_of: BTreeMap<i32, u32> = surface
        .components
        .iter()
        .map(|component| (component.x, component.priority))
        .collect();
    let kind_of: BTreeMap<i32, ArrangeComponent> = surface
        .components
        .iter()
        .map(|component| (component.x, *component))
        .collect();

    // Only solids may own volume; a sheet never enters `S` (SPEC §9.1 row 10).
    let solids = &classifier.solids;
    let n_sheets = classifier.n_sheets();
    let n_defective = classifier.n_defective();

    let extent = options.domain_max.sub(options.domain_min);
    let reach = 4.0 * extent.dot(extent).sqrt().max(f64::MIN_POSITIVE);
    let slots = solids.len();
    let mut vertex_inside = vec![false; lattice.nodes.len() * slots.max(1)];

    // GK-1: the first ray's parity for every vertex the memo does not hold, on the accelerator; a
    // certified code is the CPU's answer for that ray, an uncertain one (2) leaves the vertex to the
    // CPU below. A device error falls back to the CPU for the whole solid.
    let asked = std::sync::atomic::AtomicUsize::new(0);
    let accelerated: Vec<Option<Vec<u32>>> = solids
        .iter()
        .map(|solid| {
            let accelerator = accelerator?;
            if solid.defective {
                return None;
            }
            let misses: Vec<usize> = (0..lattice.nodes.len())
                .filter(|i| {
                    let p = lattice.nodes[*i];
                    !memo.contains_key(&[p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
                })
                .collect();
            if misses.is_empty() {
                return None;
            }
            let grid = &solid.grids[0];
            let (bucket_start, items) = grid.csr();
            let flat: Vec<f32> = solid
                .triangles
                .iter()
                .flat_map(|t| t.iter().flat_map(|p| [p.x as f32, p.y as f32, p.z as f32]))
                .collect();
            let direction = RAY_DIRECTIONS[0];
            let geometry = ParityGeometry {
                triangles: &flat,
                bucket_start: &bucket_start,
                items: &items,
                direction: [direction[0] as f32, direction[1] as f32, direction[2] as f32],
                reach: (1.25 * extent.dot(extent).sqrt()) as f32,
            };
            let points: Vec<f32> = misses
                .iter()
                .flat_map(|i| {
                    let p = lattice.nodes[*i];
                    [p.x as f32, p.y as f32, p.z as f32]
                })
                .collect();
            let buckets: Vec<u32> = misses.iter().map(|i| grid.bucket_of(lattice.nodes[*i])).collect();
            asked.fetch_add(misses.len(), std::sync::atomic::Ordering::Relaxed);
            match accelerator.codes(&geometry, &points, &buckets) {
                Ok(codes) => {
                    let mut all = vec![2u32; lattice.nodes.len()];
                    for (i, code) in misses.iter().zip(codes) {
                        all[*i] = code;
                    }
                    Some(all)
                }
                Err(error) => {
                    eprintln!("[S6/GK-1] {} failed, the CPU decides: {error}", accelerator.describe());
                    None
                }
            }
        })
        .collect();
    if let Some(accelerator) = accelerator {
        let done: usize = accelerated.iter().flatten().map(|codes| codes.iter().filter(|c| **c < 2).count()).sum();
        let asked = asked.load(std::sync::atomic::Ordering::Relaxed);
        println!("[S6/GK-1] {}: {done} of {asked} vertex-solid first rays certified on the device", accelerator.describe());
    }

    // Per-vertex work into disjoint slots; the diagnostics come back as an
    // indexed buffer and are folded serially.
    let per_vertex: Vec<(usize, usize, usize, usize, usize)> = if slots == 0 {
        Vec::new()
    } else {
        vertex_inside
            .par_chunks_mut(slots)
            .zip(lattice.nodes.par_iter())
            .enumerate()
            .map(|(vertex, (row, point))| {
                let key = [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()];
                if let Some((bits, counts)) = memo.get(&key) {
                    row.copy_from_slice(bits);
                    return (counts[0], counts[1], counts[2], counts[3], counts[4]);
                }
                let mut first = 0usize;
                let mut reshoots = 0usize;
                let mut defective = 0usize;
                let mut fallbacks = 0usize;
                let mut uncertain = 0usize;
                for (slot, solid) in solids.iter().enumerate() {
                    if let Some(code) = accelerated[slot].as_ref().map(|codes| codes[vertex]) {
                        if code < 2 {
                            row[slot] = code == 1;
                            first += 1;
                            continue;
                        }
                    }
                    if solid.defective {
                        // S2b could not certify this component's closure, so parity
                        // is not defined for it; the winding number is (§10.4).
                        row[slot] =
                            defective_inside(*point, solid, &surface.vertices, reach, &mut uncertain);
                        defective += 1;
                        continue;
                    }
                    let mut decided = None;
                    for (attempt, direction) in RAY_DIRECTIONS.iter().enumerate() {
                        let direction = Vec3::new(direction[0], direction[1], direction[2]);
                        if let Some(inside) = parity_along(
                            *point,
                            direction,
                            reach,
                            &solid.triangles,
                            &solid.grids[attempt],
                            &mut uncertain,
                        ) {
                            decided = Some(inside);
                            if attempt == 0 {
                                first += 1;
                            } else {
                                reshoots += 1;
                            }
                            break;
                        }
                    }
                    row[slot] = match decided {
                        Some(inside) => inside,
                        None => {
                            fallbacks += 1;
                            winding_inside(*point, &solid.faces, &surface.vertices)
                        }
                    };
                }
                (first, reshoots, defective, fallbacks, uncertain)
            })
            .collect()
    };
    if slots > 0 {
        for ((point, row), counts) in lattice
            .nodes
            .iter()
            .zip(vertex_inside.chunks(slots))
            .zip(per_vertex.iter())
        {
            let key = [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()];
            memo.entry(key).or_insert_with(|| {
                (
                    row.iter().copied().collect(),
                    [counts.0, counts.1, counts.2, counts.3, counts.4],
                )
            });
        }
    }

    s6_lap("vertex parity");
    let mut stats = ClassifyStats {
        n_vertices: lattice.nodes.len(),
        n_solid_components: slots,
        n_sheet_components: n_sheets,
        n_defective_components: n_defective,
        ..Default::default()
    };
    for (first, reshoots, defective, fallbacks, uncertain) in per_vertex {
        stats.n_first_ray += first;
        stats.n_reshoots += reshoots;
        stats.n_defective_gwn += defective;
        stats.n_gwn_fallback += fallbacks;
        stats.n_filter_uncertain += uncertain;
    }
    stats.n_inside_pairs = vertex_inside.iter().filter(|inside| **inside).count();

    let mut warnings = Vec::new();
    if stats.n_reshoots > 0 {
        warnings.push(format!(
            "[CLS-RESHOOT] {} vertex-component decision(s) needed a re-shoot after a ray hit a degenerate feature",
            stats.n_reshoots
        ));
    }
    if stats.n_gwn_fallback > 0 {
        warnings.push(format!(
            "[CLS-BAND] {} vertex-component decision(s) exhausted the ray sequence and fell through to the winding number",
            stats.n_gwn_fallback
        ));
    }

    // Seed one record per tet (`from_lattice`): a component owns the tet when all
    // four vertices are inside it, is absent when all four are outside, and is
    // Ambiguous when the cell straddles the surface - which is exactly the set of
    // cells S8 has to cut.
    let records: Vec<OwnershipRecord> = lattice
        .tets
        .par_iter()
        .map(|tet| {
            let mut entries: SmallVec<[(i32, Side); 2]> = SmallVec::new();
            for (slot, solid) in solids.iter().enumerate() {
                let inside = tet
                    .iter()
                    .filter(|node| vertex_inside[**node as usize * slots + slot])
                    .count();
                let side = match inside {
                    0 => continue,
                    4 => Side::Inside,
                    _ => Side::Ambiguous,
                };
                entries.push((solid.x, side));
            }
            OwnershipRecord {
                entries,
                provenance: Provenance::Lattice,
            }
        })
        .collect();

    for record in &records {
        if record.is_ambiguous() {
            stats.n_tets_ambiguous += 1;
        } else if record.entries.is_empty() {
            stats.n_tets_background += 1;
        } else {
            stats.n_tets_owned += 1;
        }
    }

    // Preliminary region keys. Collected as a canonical set so the contract's
    // region-set table has one row per distinct key.
    let keys: Vec<Vec<i32>> = records
        .par_iter()
        .map(|record| resolve(record, &priority_of))
        .collect();
    let mut region_sets: Vec<Vec<i32>> = keys.clone();
    region_sets.par_sort_unstable();
    region_sets.dedup();
    let index_of: BTreeMap<Vec<i32>, i32> = region_sets
        .iter()
        .enumerate()
        .map(|(index, key)| (key.clone(), index as i32))
        .collect();
    let region_key: Vec<i32> = keys.iter().map(|key| index_of[key]).collect();

    s6_lap("records");
    // Active-patch filter (PLAN §5.2): a face strictly inside a strictly
    // higher-priority solid has the same resolved label on both sides, so it
    // separates nothing and is skipped by refinement, snap and cut. A sheet is
    // always active - it is a feature in its own right, not a material boundary.
    let active_face: Vec<bool> = surface
        .faces
        .par_iter()
        .map(|face| {
            let own_priority = face
                .components
                .iter()
                .filter_map(|x| priority_of.get(x).copied())
                .min();
            let is_sheet = face
                .components
                .iter()
                .any(|x| kind_of.get(x).map(|c| c.kind == 1).unwrap_or(false));
            if is_sheet {
                return true;
            }
            let Some(own_priority) = own_priority else {
                return true;
            };
            let centroid = surface.vertices[face.nodes[0]]
                .add(surface.vertices[face.nodes[1]])
                .add(surface.vertices[face.nodes[2]])
                .scale(1.0 / 3.0);
            let mut uncertain = 0usize;
            for solid in solids {
                if face.components.contains(&solid.x) {
                    continue;
                }
                let Some(other) = priority_of.get(&solid.x).copied() else {
                    continue;
                };
                if other >= own_priority {
                    continue;
                }
                let inside = if solid.defective {
                    defective_inside(centroid, solid, &surface.vertices, reach, &mut uncertain)
                } else {
                    RAY_DIRECTIONS
                        .iter()
                        .enumerate()
                        .find_map(|(attempt, direction)| {
                            parity_along(
                                centroid,
                                Vec3::new(direction[0], direction[1], direction[2]),
                                reach,
                                &solid.triangles,
                                &solid.grids[attempt],
                                &mut uncertain,
                            )
                        })
                        .unwrap_or_else(|| {
                            winding_inside(centroid, &solid.faces, &surface.vertices)
                        })
                };
                if inside {
                    return false;
                }
            }
            // A face buried in its **own** component's overlap separates nothing either,
            // and until 2026-08-07 nothing suppressed it: the loop above skips a face's
            // own components by construction, so only a *higher-priority other* solid
            // could deactivate one. A self-intersecting input has interior triangles by
            // definition - A-8's struts overlap at every junction - and S7 dutifully found
            // crossings on them while S6, labelling by winding number, correctly reported
            // both endpoints of the edge inside. That mismatch is `[S67-SITE]
            // no-ambiguous-component`, **2,184 of A-8's 2,478 escalations**, every one of
            // them fanned and chamfered: the 4.15 % it loses.
            //
            // The union's boundary is where insideness changes, so the test is exactly
            // that: step off both faces of the triangle and ask whether the component
            // contains both. `winding_inside` is the right instrument here - it is what
            // S6 already trusts on a defective component, and it varies smoothly enough
            // near the surface for a small offset to be decisive. A clean closed solid
            // never trips this, because one side of every boundary face is outside it.
            for solid in solids {
                if !solid.defective || !face.components.contains(&solid.x) {
                    continue;
                }
                let edge = surface.vertices[face.nodes[1]].sub(surface.vertices[face.nodes[0]]);
                let other = surface.vertices[face.nodes[2]].sub(surface.vertices[face.nodes[0]]);
                let normal = edge.cross(other);
                let scale = normal.dot(normal).sqrt();
                if scale <= 0.0 {
                    continue;
                }
                let step = normal.scale(ACTIVE_FACE_PROBE / scale.sqrt());
                // Sample the whole triangle, not just its centroid. S2 does **not**
                // corefine a component against itself, so a self-intersecting solid's
                // triangle can be partly buried and partly on the union boundary; a
                // single centroid probe would deactivate the whole of it and throw the
                // boundary part away. Requiring every sample to agree keeps a mixed
                // triangle active, which is the conservative direction - cutting on a
                // partly-interior face costs an escalation, dropping a boundary face
                // costs material.
                const BARYCENTRIC: [[f64; 3]; 4] = [
                    [1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0],
                    [0.6, 0.2, 0.2],
                    [0.2, 0.6, 0.2],
                    [0.2, 0.2, 0.6],
                ];
                let buried = BARYCENTRIC.iter().all(|weights| {
                    let sample = surface.vertices[face.nodes[0]]
                        .scale(weights[0])
                        .add(surface.vertices[face.nodes[1]].scale(weights[1]))
                        .add(surface.vertices[face.nodes[2]].scale(weights[2]));
                    let mut probes = 0usize;
                    defective_inside(sample.add(step), solid, &surface.vertices, reach, &mut probes)
                        && defective_inside(sample.sub(step), solid, &surface.vertices, reach, &mut probes)
                });
                if buried {
                    return false;
                }
            }
            true
        })
        .collect();
    s6_lap("active faces");
    stats.n_inactive_faces = active_face.iter().filter(|active| !**active).count();

    Classification {
        solid_components: solids.iter().map(|solid| solid.x).collect(),
        vertex_inside,
        records,
        region_sets,
        region_key,
        active_face,
        warnings,
        stats,
    }
}

// AI-FUNC-SUMMARY:
// Purpose: The winding-number fallback (PLAN §10.4, ARB-8/ARB-9).
// Returns: whether the point is inside the (possibly defective) component.
// Side effects: None.
// Notes: Used for a component S2b could not certify closed, and for a vertex whose whole ray
//   sequence degenerated. It is a *classifier*, not a predicate - `atan2` is transcendental - which
//   is why it is a fallback and never the primary path.
fn winding_inside(point: Vec3, faces: &[ArrangedFace], vertices: &[Vec3]) -> bool {
    let (w, _) = generalized_winding_number(point, faces, vertices);
    w.abs() > 0.5
}

// AI-FUNC-SUMMARY: Whether every directed edge of the faces is matched by as many uses in reverse - the closure under which a signed ray count IS the winding number (an every-edge-used-twice closure is not enough: a8's struts pass that and fail this); returns bool; side effects: none.
fn oriented_closed(faces: &[ArrangedFace]) -> bool {
    let mut balance: std::collections::HashMap<(usize, usize), i64> = std::collections::HashMap::new();
    for face in faces {
        let n = face.nodes;
        for k in 0..3 {
            let (a, b) = (n[k], n[(k + 1) % 3]);
            if a < b {
                *balance.entry((a, b)).or_insert(0) += 1;
            } else {
                *balance.entry((b, a)).or_insert(0) -= 1;
            }
        }
    }
    balance.values().all(|v| *v == 0)
}

// AI-FUNC-SUMMARY:
// Purpose: The winding number of a closed, self-intersecting component at a point, as the signed
//   count of ray crossings along one direction.
// Returns: Some(winding number) or None when the ray hit a degenerate feature.
// Side effects: Counts filter escalations.
// Notes: Each crossing counts +1 when the ray leaves through the face's front (the point on its
//   back, `plane_side` -1) and -1 when it enters. On a surface where every edge is used an even
//   number of times with consistent orientation - a union of closed shells cut along their
//   intersection curves - that sum is the winding number exactly, at any point off the surface:
//   the same integer `generalized_winding_number` approximates by summing solid angles over every
//   face. Same exact tests and perturbation as `parity_along`.
fn signed_along(
    point: Vec3,
    direction: Vec3,
    reach: f64,
    triangles: &[[Vec3; 3]],
    grid: &ProjectionGrid,
    uncertain: &mut usize,
) -> Option<i64> {
    let far = point.add(direction.scale(reach));
    let mut winding = 0i64;
    for index in grid.candidates(point) {
        let triangle = triangles[*index as usize];
        match segment_crosses_triangle(point, far, direction, triangle, uncertain) {
            Crossing::Hit => {
                let side = plane_side(triangle, point, direction, uncertain)?;
                winding -= side as i64;
            }
            Crossing::Miss => {}
            Crossing::Degenerate => return None,
        }
    }
    Some(winding)
}

// AI-FUNC-SUMMARY: Inside test for a component routed off parity - the signed crossing count over the ray sequence when it is closed (`signed`), the generalized winding number otherwise or when every ray degenerates; returns bool; side effects: counts filter escalations.
fn defective_inside(
    point: Vec3,
    solid: &ComponentGeometry,
    vertices: &[Vec3],
    reach: f64,
    uncertain: &mut usize,
) -> bool {
    if solid.signed {
        for (attempt, direction) in RAY_DIRECTIONS.iter().enumerate() {
            let direction = Vec3::new(direction[0], direction[1], direction[2]);
            if let Some(w) =
                signed_along(point, direction, reach, &solid.triangles, &solid.grids[attempt], uncertain)
            {
                return w != 0;
            }
        }
    }
    winding_inside(point, &solid.faces, vertices)
}

// ---------------------------------------------------------------------------
// s06_classified
// ---------------------------------------------------------------------------

// AI-FUNC-SUMMARY:
// Purpose: Encode the classified lattice as the `s06_classified` snapshot VTU.
// Inputs: the lattice, the classification, and the run's components.
// Returns: VtuDoc of `VTK_TETRA` cells carrying `region_key`, `provenance` and the region-set table.
// Side effects: None.
// Notes: The region key is **preliminary** - a tet still straddling a surface resolves to what its
//   definite entries say, and S8's cut is what settles it. `RegionSetPriority` carries the single
//   `Y` every X in a key shares, with `0xFFFFFFFF` for background, which is what [V6] checks.
pub fn classified_to_doc(
    lattice: &Lattice,
    classification: &Classification,
    components: &[ArrangeComponent],
) -> VtuDoc {
    let mut doc = VtuDoc {
        points: lattice.nodes.clone(),
        ..Default::default()
    };
    for tet in &lattice.tets {
        doc.connectivity.extend(tet.iter().map(|node| *node as i64));
        doc.offsets.push(doc.connectivity.len() as i64);
        doc.types.push(VTK_TETRA);
    }
    let cells = lattice.tets.len();
    let priority_of: BTreeMap<i32, u32> = components
        .iter()
        .map(|component| (component.x, component.priority))
        .collect();

    doc.cell_data
        .push(DataArray::scalar("cell_kind", ArrayData::U8(vec![0; cells])));
    doc.cell_data.push(DataArray::scalar(
        "region_key",
        ArrayData::I32(classification.region_key.clone()),
    ));
    doc.cell_data.push(DataArray::scalar(
        "partition_id",
        ArrayData::I32(vec![0; cells]),
    ));
    doc.cell_data
        .push(DataArray::scalar("regime", ArrayData::U8(vec![0; cells])));
    doc.cell_data.push(DataArray::scalar(
        "face_tag_key",
        ArrayData::I32(vec![-1; cells]),
    ));
    doc.cell_data.push(DataArray::scalar(
        "curve_id",
        ArrayData::I32(vec![-1; cells]),
    ));
    doc.cell_data.push(DataArray::scalar(
        "provenance",
        ArrayData::U8(
            classification
                .records
                .iter()
                .map(|record| record.provenance as u8)
                .collect(),
        ),
    ));
    doc.cell_data.push(DataArray::scalar(
        "arbitrated",
        ArrayData::U8(
            classification
                .records
                .iter()
                .map(|record| u8::from(record.is_ambiguous()))
                .collect(),
        ),
    ));

    let points = doc.points.len();
    doc.point_data.push(DataArray::scalar(
        "n_id_key",
        ArrayData::I32(vec![0; points]),
    ));
    doc.point_data.push(DataArray::scalar(
        "constraint_kind",
        ArrayData::U8(vec![0; points]),
    ));
    doc.point_data.push(DataArray::scalar(
        "constraint_ref",
        ArrayData::I32(vec![-1; points]),
    ));

    let mut offsets: Vec<i64> = Vec::with_capacity(classification.region_sets.len());
    let mut flat: Vec<i32> = Vec::new();
    let mut priorities: Vec<u32> = Vec::with_capacity(classification.region_sets.len());
    for key in &classification.region_sets {
        flat.extend(key.iter().copied());
        offsets.push(flat.len() as i64);
        // Background carries the "not applicable" priority; every other key's X
        // values share one Y, which is what [V6] enforces.
        priorities.push(if key == &[0] {
            u32::MAX
        } else {
            key.iter()
                .filter_map(|x| priority_of.get(x).copied())
                .min()
                .unwrap_or(u32::MAX)
        });
    }
    push_field(&mut doc, "RegionSetOffsets", 1, ArrayData::I64(offsets));
    push_field(&mut doc, "RegionSetComponents", 1, ArrayData::I32(flat));
    push_field(&mut doc, "RegionSetPriority", 1, ArrayData::U32(priorities));
    push_field(&mut doc, "NIdSetOffsets", 1, ArrayData::I64(vec![1]));
    push_field(&mut doc, "NIdSetComponents", 1, ArrayData::I32(vec![0]));
    push_field(&mut doc, "FaceTagOffsets", 1, ArrayData::I64(Vec::new()));
    push_field(&mut doc, "FaceTagComponents", 1, ArrayData::I32(Vec::new()));
    push_field(&mut doc, "FaceTagOrientation", 1, ArrayData::I32(Vec::new()));
    push_field(&mut doc, "FaceTagKind", 1, ArrayData::U8(Vec::new()));
    push_field(&mut doc, "FaceTagSideElems", 2, ArrayData::I32(Vec::new()));
    push_field(
        &mut doc,
        "ComponentX",
        1,
        ArrayData::I32(components.iter().map(|c| c.x).collect()),
    );
    push_field(
        &mut doc,
        "ComponentY",
        1,
        ArrayData::U32(components.iter().map(|c| c.priority).collect()),
    );
    push_field(
        &mut doc,
        "ComponentKind",
        1,
        ArrayData::U8(components.iter().map(|c| c.kind).collect()),
    );
    push_field(
        &mut doc,
        "ComponentClosed",
        1,
        ArrayData::U8(components.iter().map(|c| u8::from(c.closed)).collect()),
    );
    push_field(&mut doc, "CurveKind", 1, ArrayData::U8(Vec::new()));
    push_field(&mut doc, "CurveCompOffsets", 1, ArrayData::I64(Vec::new()));
    push_field(
        &mut doc,
        "CurveCompComponents",
        1,
        ArrayData::I32(Vec::new()),
    );
    doc
}

// AI-FUNC-SUMMARY: Append one field-data array with an explicit component count; side effects: mutates VtuDoc field_data.
fn push_field(doc: &mut VtuDoc, name: &str, components: usize, data: ArrayData) {
    doc.field_data.push(DataArray {
        name: name.to_string(),
        components,
        data,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// GK-1: the WGSL kernel on whatever adapter wgpu finds (llvmpipe on the development host) agrees
    /// with the CPU wherever it certifies. Skips when no adapter is available.
    #[cfg(feature = "gpu")]
    #[test]
    fn the_s6_parity_shader_agrees_with_the_cpu_wherever_it_certifies() {
        let gpu = match crate::gpu::GpuParityPipeline::new() {
            Ok(gpu) => gpu,
            Err(error) => {
                eprintln!("SKIP: GPU unavailable: {error}");
                return;
            }
        };
        let (tris, c) = test_sphere();
        let direction = Vec3::new(RAY_DIRECTIONS[0][0], RAY_DIRECTIONS[0][1], RAY_DIRECTIONS[0][2]);
        let grid = ProjectionGrid::build(&tris, direction);
        let (start, items) = grid.csr();
        let flat: Vec<f32> = tris.iter().flat_map(|t| t.iter().flat_map(|p| [p.x as f32, p.y as f32, p.z as f32])).collect();
        let reach = 4.0 * 3f64.sqrt();
        let geometry = crate::gpu::ParityGeometry {
            triangles: &flat,
            bucket_start: &start,
            items: &items,
            direction: [direction.x as f32, direction.y as f32, direction.z as f32],
            reach: (1.25 * 3f64.sqrt()) as f32,
        };
        let points = test_points(c, 4000);
        let p32: Vec<f32> = points.iter().flat_map(|p| [p.x as f32, p.y as f32, p.z as f32]).collect();
        let buckets: Vec<u32> = points.iter().map(|p| grid.bucket_of(*p)).collect();
        let codes = gpu.classify(&geometry, &p32, &buckets).expect("dispatch");
        let mut certified = 0usize;
        for (k, (p, code)) in points.iter().zip(&codes).enumerate() {
            if *code == 2 {
                continue;
            }
            certified += 1;
            let mut uncertain = 0usize;
            let cpu = parity_along(*p, direction, reach, &tris, &grid, &mut uncertain);
            assert_eq!(Some(*code == 1), cpu, "point {k}: {p:?} on {}", gpu.adapter());
        }
        eprintln!("[GK-1] {certified} of {} points certified on {}", points.len(), gpu.adapter());
        assert!(certified * 2 >= points.len(), "{certified} of {} certified on {}", points.len(), gpu.adapter());
    }

    fn test_sphere() -> (Vec<[Vec3; 3]>, Vec3) {
        let c = Vec3::new(0.5, 0.5, 0.5);
        let corners = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
        ];
        let faces = [[0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4], [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5]];
        let unit = |v: Vec3| v.scale(1.0 / v.dot(v).sqrt());
        let mut level: Vec<[Vec3; 3]> =
            faces.iter().map(|f| [corners[f[0]], corners[f[1]], corners[f[2]]]).collect();
        for _ in 0..3 {
            let mut next = Vec::new();
            for [a, b, d] in level {
                let (ab, bd, da) = (unit(a.add(b)), unit(b.add(d)), unit(d.add(a)));
                next.extend([[a, ab, da], [ab, b, bd], [da, bd, d], [ab, bd, da]]);
            }
            level = next;
        }
        let tris = level
            .into_iter()
            .map(|[a, b, d]| [c.add(a.scale(0.3)), c.add(b.scale(0.3)), c.add(d.scale(0.3))])
            .collect();
        (tris, c)
    }

    // Uniform points in the unit box; every other one pulled to within 1e-7..1e-12 of the sphere.
    fn test_points(c: Vec3, n: usize) -> Vec<Vec3> {
        let mut state = 0x2545f4914f6cdd1du64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        (0..n)
            .map(|k| {
                let p = Vec3::new(next(), next(), next());
                if k % 2 == 0 {
                    let r = p.sub(c);
                    let off = 10f64.powf(-7.0 - 5.0 * next()) * if next() < 0.5 { -1.0 } else { 1.0 };
                    c.add(r.scale((0.3 + off) / r.dot(r).sqrt()))
                } else {
                    p
                }
            })
            .collect()
    }

    /// GK-1's reference: wherever the f32 kernel certifies a vertex, it agrees with the CPU parity
    /// for the same direction - on points spread through a faceted sphere's box and points pulled
    /// to within 1e-7..1e-12 of its surface.
    #[test]
    fn the_f32_parity_kernel_agrees_with_the_cpu_wherever_it_certifies() {
        let c = Vec3::new(0.5, 0.5, 0.5);
        let corners = [
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, -1.0),
        ];
        let faces = [[0, 2, 4], [2, 1, 4], [1, 3, 4], [3, 0, 4], [2, 0, 5], [1, 2, 5], [3, 1, 5], [0, 3, 5]];
        let unit = |v: Vec3| v.scale(1.0 / v.dot(v).sqrt());
        let mut level: Vec<[Vec3; 3]> =
            faces.iter().map(|f| [corners[f[0]], corners[f[1]], corners[f[2]]]).collect();
        for _ in 0..3 {
            let mut next = Vec::new();
            for [a, b, d] in level {
                let (ab, bd, da) = (unit(a.add(b)), unit(b.add(d)), unit(d.add(a)));
                next.extend([[a, ab, da], [ab, b, bd], [da, bd, d], [ab, bd, da]]);
            }
            level = next;
        }
        let tris: Vec<[Vec3; 3]> = level
            .into_iter()
            .map(|[a, b, d]| [c.add(a.scale(0.3)), c.add(b.scale(0.3)), c.add(d.scale(0.3))])
            .collect();
        let direction = Vec3::new(RAY_DIRECTIONS[0][0], RAY_DIRECTIONS[0][1], RAY_DIRECTIONS[0][2]);
        let grid = ProjectionGrid::build(&tris, direction);
        let reach = 4.0 * 3f64.sqrt();
        let short = 1.25 * 3f64.sqrt();
        let mut state = 0x2545f4914f6cdd1du64;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let (mut certified, mut total, mut far_certified, mut far_total) = (0usize, 0usize, 0usize, 0usize);
        for k in 0..20_000 {
            let mut p = Vec3::new(next(), next(), next());
            let near = k % 2 == 0;
            if near {
                let r = p.sub(c);
                let off = 10f64.powf(-7.0 - 5.0 * next()) * if next() < 0.5 { -1.0 } else { 1.0 };
                p = c.add(r.scale((0.3 + off) / r.dot(r).sqrt()));
            }
            total += 1;
            let mut uncertain = 0usize;
            let cpu = parity_along(p, direction, reach, &tris, &grid, &mut uncertain);
            let gpu = parity_f32_certified(p, direction, short, &tris, grid.candidates(p));
            if !near {
                far_total += 1;
            }
            if let Some(gpu) = gpu {
                certified += 1;
                if !near {
                    far_certified += 1;
                }
                assert_eq!(Some(gpu), cpu, "point {k}: {p:?}");
            }
        }
        // Points well off the surface are nearly all certified on the f32 path.
        eprintln!("[GK-1 ref] {certified} of {total} certified, {far_certified} of {far_total} far points");
        assert!(far_certified * 100 >= far_total * 95, "{far_certified} of {far_total} far points certified");
        assert!(certified > 0, "{certified} of {total}");
    }

    /// LS-7: on two overlapping outward cubes - closed, self-intersecting, parity undefined - the
    /// signed ray count is the number of cubes containing the point, which is the winding number.
    #[test]
    fn the_signed_ray_count_is_the_winding_number_of_overlapping_shells() {
        let cube = |lo: Vec3, hi: Vec3| -> Vec<[Vec3; 3]> {
            let c = |i: usize| {
                Vec3::new(
                    if i & 1 == 0 { lo.x } else { hi.x },
                    if i & 2 == 0 { lo.y } else { hi.y },
                    if i & 4 == 0 { lo.z } else { hi.z },
                )
            };
            // Outward quads (corner bits x=1, y=2, z=4).
            let quads = [[0, 2, 3, 1], [4, 5, 7, 6], [0, 1, 5, 4], [2, 6, 7, 3], [0, 4, 6, 2], [1, 3, 7, 5]];
            quads.iter().flat_map(|q| [[c(q[0]), c(q[1]), c(q[2])], [c(q[0]), c(q[2]), c(q[3])]]).collect()
        };
        let (a_lo, a_hi) = (Vec3::new(0.1, 0.1, 0.1), Vec3::new(0.6, 0.6, 0.6));
        let (b_lo, b_hi) = (Vec3::new(0.35, 0.3, 0.25), Vec3::new(0.9, 0.85, 0.8));
        let mut tris = cube(a_lo, a_hi);
        tris.extend(cube(b_lo, b_hi));
        let volume: f64 = tris.iter().map(|t| t[0].dot(t[1].cross(t[2]))).sum::<f64>() / 6.0;
        assert!(volume > 0.0, "fixture must be outward, got {volume}");
        let within = |p: Vec3, lo: Vec3, hi: Vec3| {
            p.x > lo.x && p.x < hi.x && p.y > lo.y && p.y < hi.y && p.z > lo.z && p.z < hi.z
        };
        let reach = 4.0 * 3f64.sqrt();
        let grids: Vec<ProjectionGrid> = RAY_DIRECTIONS
            .iter()
            .map(|d| ProjectionGrid::build(&tris, Vec3::new(d[0], d[1], d[2])))
            .collect();
        let mut checked = 0usize;
        for p in test_points(Vec3::new(0.5, 0.5, 0.5), 3000) {
            let expected = i64::from(within(p, a_lo, a_hi)) + i64::from(within(p, b_lo, b_hi));
            let mut uncertain = 0usize;
            let w = RAY_DIRECTIONS.iter().enumerate().find_map(|(k, d)| {
                signed_along(p, Vec3::new(d[0], d[1], d[2]), reach, &tris, &grids[k], &mut uncertain)
            });
            if let Some(w) = w {
                assert_eq!(w, expected, "at {p:?}");
                checked += 1;
            }
        }
        assert!(checked > 2900, "{checked} of 3000 decided");
    }
}
