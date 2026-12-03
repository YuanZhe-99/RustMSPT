//! S9 (plan M-5.4): quality improvement of the cut mesh without moving its geometry.
//!
//! The cut leaves needles - a short edge between a cut node and a lattice node a few percent of an
//! element away, or two cut nodes close together on one trace - and the owner's FEM gate (minimum
//! dihedral 10 deg, aspect ratio below 10) fails on them. Every one measured so far is removable by
//! collapsing its short edge, and the collapse is allowed only where it cannot move the geometry:
//! a node is classified by the surfaces, curves and box planes it lies on, and `u` collapses onto
//! `v` only if `v` lies on every one of them, the surfaces through `u` are locally flat, and a curve
//! through `u` is straight there with `uv` one of its edges. Each collapse must keep every tet
//! positively oriented, make the worst aspect ratio of `u`'s star strictly better, leave no face on
//! three tets, and keep "this face separates two materials or partitions" equal to "this face is
//! tagged". The search is the serial one in a fixed order; each pass evaluates its candidates in
//! parallel first and re-evaluates serially only a candidate an earlier move in the pass touched
//! (`Mesh::dirty`), so the result is the serial search's on any thread count (R-P2).

use crate::io::vtu::{ArrayData, DataArray, VtuDoc};
use crate::meshgen::predicates::orient3d;
use crate::types::Vec3;
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

const VTK_TRIANGLE: u8 = 5;
const VTK_TETRA: u8 = 10;
const VTK_LINE: u8 = 3;
const VTK_POLY_LINE: u8 = 4;

/// What S9 is asked to reach.
#[derive(Debug, Clone, Copy)]
pub struct ImproveOptions {
    /// A tet is bad at or above this aspect ratio (longest edge over shortest altitude, scaled so
    /// a regular tet reads 1).
    pub ar_target: f64,
    /// ... or below this minimum dihedral angle, in degrees.
    pub min_dihedral_deg: f64,
    /// Passes over the bad tets; a pass that collapses nothing ends the loop early.
    pub max_passes: usize,
    /// The weld quantum in the document's units (Invariant M1, `0.1 eps`): four surface points
    /// within it of one plane are one facet, as `merge_coplanar` already treated them. 0 uses the
    /// arithmetic tolerance only.
    pub weld: f64,
}

impl Default for ImproveOptions {
    // AI-FUNC-SUMMARY: The owner's FEM gate (AR < 10, dihedral >= 10 deg) and six passes; returns ImproveOptions; side effects: none.
    fn default() -> Self {
        Self { ar_target: 10.0, min_dihedral_deg: 10.0, max_passes: 6, weld: 0.0 }
    }
}

/// What S9 did.
#[derive(Debug, Clone, Default)]
pub struct ImproveStats {
    pub tets_before: usize,
    pub tets_after: usize,
    pub bad_before: usize,
    pub bad_after: usize,
    pub collapses: usize,
    pub smoothed: usize,
    pub flips: usize,
    pub passes: usize,
    pub worst_ar_before: f64,
    pub worst_ar_after: f64,
}

// AI-FUNC-SUMMARY: Longest edge of a triangle; returns f64; side effects: none.
fn longest_edge(t: [Vec3; 3]) -> f64 {
    let [a, b, c] = t;
    [b.sub(a), c.sub(b), a.sub(c)].iter().map(|e| e.dot(*e).sqrt()).fold(0.0f64, f64::max)
}

// AI-FUNC-SUMMARY: Aspect ratio of a tet, longest edge over shortest altitude scaled so a regular tet is 1 (the Abaqus convention the owner's gate uses); returns f64, infinity when degenerate; side effects: none.
pub fn aspect_ratio(p: [Vec3; 4]) -> f64 {
    let v6 = p[1].sub(p[0]).dot(p[2].sub(p[0]).cross(p[3].sub(p[0]))).abs();
    if v6 <= 0.0 {
        return f64::INFINITY;
    }
    let mut longest = 0.0f64;
    for a in 0..4 {
        for b in (a + 1)..4 {
            let d = p[b].sub(p[a]);
            longest = longest.max(d.dot(d));
        }
    }
    let mut largest_area2 = 0.0f64;
    for skip in 0..4 {
        let f: Vec<Vec3> = (0..4).filter(|k| *k != skip).map(|k| p[k]).collect();
        let n = f[1].sub(f[0]).cross(f[2].sub(f[0]));
        largest_area2 = largest_area2.max(n.dot(n));
    }
    // shortest altitude = 3V / largest area = v6 / |n|max
    let altitude = v6 / largest_area2.sqrt();
    longest.sqrt() / altitude * (2.0f64 / 3.0).sqrt()
}

// AI-FUNC-SUMMARY: Smallest dihedral angle of a tet in degrees; returns f64 (0 when degenerate); side effects: none.
pub fn min_dihedral_deg(p: [Vec3; 4]) -> f64 {
    let mut best = 180.0f64;
    for (a, b) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
        let others: Vec<usize> = (0..4).filter(|k| *k != a && *k != b).collect();
        let (c, d) = (others[0], others[1]);
        let e = p[b].sub(p[a]);
        let n1 = e.cross(p[c].sub(p[a]));
        let n2 = e.cross(p[d].sub(p[a]));
        let l = (n1.dot(n1) * n2.dot(n2)).sqrt();
        if l <= 0.0 {
            return 0.0;
        }
        best = best.min((n1.dot(n2) / l).clamp(-1.0, 1.0).acos().to_degrees());
    }
    best
}

fn sorted3(mut f: [u32; 3]) -> [u32; 3] {
    f.sort_unstable();
    f
}

fn sorted4(mut t: [u32; 4]) -> [u32; 4] {
    t.sort_unstable();
    t
}

const TET_FACES: [[usize; 3]; 4] = [[0, 1, 2], [0, 1, 3], [0, 2, 3], [1, 2, 3]];

fn i32_cells(doc: &VtuDoc, name: &str) -> Option<Vec<i32>> {
    match &doc.cell_array(name)?.data {
        ArrayData::I32(v) => Some(v.clone()),
        ArrayData::I64(v) => Some(v.iter().map(|x| *x as i32).collect()),
        _ => None,
    }
}

fn field<'a>(doc: &'a VtuDoc, name: &str) -> Option<&'a ArrayData> {
    doc.field_data.iter().find(|a| a.name == name).map(|a| &a.data)
}

fn as_i64(data: &ArrayData) -> Vec<i64> {
    match data {
        ArrayData::I64(v) => v.clone(),
        ArrayData::I32(v) => v.iter().map(|x| *x as i64).collect(),
        ArrayData::U8(v) => v.iter().map(|x| *x as i64).collect(),
        ArrayData::U32(v) => v.iter().map(|x| *x as i64).collect(),
        ArrayData::U64(v) => v.iter().map(|x| *x as i64).collect(),
        ArrayData::F32(v) => v.iter().map(|x| *x as i64).collect(),
        ArrayData::F64(v) => v.iter().map(|x| *x as i64).collect(),
    }
}

struct Mesh {
    points: Vec<Vec3>,
    tets: Vec<[u32; 4]>,
    alive: Vec<bool>,
    /// region_key and partition_id per tet: a face between two tets that differ in either is a
    /// boundary the mesh must declare.
    material: Vec<(i32, i32)>,
    /// The document cell each tet takes its per-cell row from (itself, or the tet a flip replaced).
    source: Vec<usize>,
    node_tets: Vec<Vec<u32>>,
    /// Tagged faces by sorted node triple -> index into `faces`.
    faces: Vec<[u32; 3]>,
    face_alive: Vec<bool>,
    face_index: BTreeMap<[u32; 3], usize>,
    node_faces: Vec<Vec<u32>>,
    /// Surface identity per tagged face (component set + kind, interned).
    face_surface: Vec<u32>,
    curves: Vec<Vec<u32>>,
    /// Per node: the surfaces (tagged-face identities and box planes, the latter offset by
    /// `BOX_BASE`) and the curves it lies on.
    surfaces: Vec<BTreeSet<u32>>,
    curve_ids: Vec<BTreeSet<i32>>,
    /// Curve edges (sorted) -> curve id.
    curve_edges: BTreeMap<[u32; 2], i32>,
    tol: f64,
    approx: Option<Approx>,
    /// Print-only (`RUSTMSPT_S9_DIAG`): how often each refusal site fired, keyed by source line
    /// (9xx: the guards of `try_unfold`, in order).
    refusals: std::sync::Mutex<BTreeMap<usize, usize>>,
    /// `RUSTMSPT_S9_DIAG` is set: refusals are counted (and every move is evaluated serially, so
    /// the counts are those of the serial search).
    diag: bool,
    /// Per node: whether a move applied since the last `clear_dirty` changed anything a move
    /// evaluated at that node reads (its star, its tagged faces, its curve edges, a neighbour's
    /// position). The speculative passes trust a result computed before the batch only where
    /// every node of the candidate is still clean.
    dirty: Vec<bool>,
    dirty_list: Vec<u32>,
    /// `ImproveOptions::weld`, at least `tol`: the coplanarity bound of `try_unfold`.
    weld: f64,
    /// Per tet slot: its aspect ratio and whether it misses the gate, valid where `fresh` is set.
    /// Every write to a slot's nodes or to a node's position clears `fresh` for the tets it
    /// touches, so `bad_list` recomputes only what changed and returns what a full scan would.
    quality: Vec<(f64, bool)>,
    fresh: Vec<bool>,
    /// Per node: the document node whose per-point row it takes (itself, or for a node an edge
    /// split added, the endpoint it was split from).
    point_source: Vec<usize>,
    /// Per tagged face: the index of the document face it descends from (itself, or the face an
    /// edge split cut), `usize::MAX` for a virtual face - which is never written back.
    face_origin: Vec<usize>,
}

const BOX_BASE: u32 = u32::MAX - 16;

/// Candidates S9 evaluates in parallel at a time before walking them in order. Only moves applied
/// inside the chunk can make a precomputed answer stale, so a smaller chunk re-evaluates less
/// serially and a larger one amortises the fork/join; the result is the serial search's either way.
const SPECULATION_CHUNK: usize = 4096;

// AI-FUNC-SUMMARY: Closest point to `p` on triangle (a, b, c) (Ericson's region test); returns Vec3; side effects: none.
fn closest_on_triangle(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let (ab, ac, ap) = (b.sub(a), c.sub(a), p.sub(a));
    let (d1, d2) = (ab.dot(ap), ac.dot(ap));
    if d1 <= 0.0 && d2 <= 0.0 {
        return a;
    }
    let bp = p.sub(b);
    let (d3, d4) = (ab.dot(bp), ac.dot(bp));
    if d3 >= 0.0 && d4 <= d3 {
        return b;
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        return a.add(ab.scale(d1 / (d1 - d3)));
    }
    let cp = p.sub(c);
    let (d5, d6) = (ab.dot(cp), ac.dot(cp));
    if d6 >= 0.0 && d5 <= d6 {
        return c;
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        return a.add(ac.scale(d2 / (d2 - d6)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        return b.add(c.sub(b).scale((d4 - d3) / ((d4 - d3) + (d5 - d6))));
    }
    let denom = 1.0 / (va + vb + vc);
    a.add(ab.scale(vb * denom)).add(ac.scale(vc * denom))
}

/// An input surface (world frame) bucketed on a uniform grid, for S9's approximate mode: how far a
/// point is from it, and where its nearest point is.
pub struct InputSurface {
    tris: Vec<[Vec3; 3]>,
    cell: f64,
    grid: BTreeMap<(i64, i64, i64), Vec<u32>>,
}

impl InputSurface {
    // AI-FUNC-SUMMARY: Bucket triangles on a grid of cell `max(mean edge, tolerance)`; returns InputSurface; side effects: none.
    pub fn new(tris: Vec<[Vec3; 3]>, tolerance: f64) -> Self {
        let mut mean = 0.0;
        for t in &tris {
            for k in 0..3 {
                let d = t[(k + 1) % 3].sub(t[k]);
                mean += d.dot(d).sqrt();
            }
        }
        let cell = (mean / (3.0 * tris.len().max(1) as f64)).max(tolerance).max(f64::MIN_POSITIVE);
        let mut grid: BTreeMap<(i64, i64, i64), Vec<u32>> = BTreeMap::new();
        for (i, t) in tris.iter().enumerate() {
            let lo = |k: usize| t.iter().map(|p| [p.x, p.y, p.z][k]).fold(f64::INFINITY, f64::min);
            let hi = |k: usize| t.iter().map(|p| [p.x, p.y, p.z][k]).fold(f64::NEG_INFINITY, f64::max);
            let r = |k: usize| ((lo(k) / cell).floor() as i64, (hi(k) / cell).floor() as i64);
            let (x, y, z) = (r(0), r(1), r(2));
            for a in x.0..=x.1 {
                for b in y.0..=y.1 {
                    for c in z.0..=z.1 {
                        grid.entry((a, b, c)).or_default().push(i as u32);
                    }
                }
            }
        }
        Self { tris, cell, grid }
    }

    // AI-FUNC-SUMMARY: The nearest point of the surface within `radius` of `p`, with its distance; returns Option<(Vec3, f64)>; side effects: none.
    pub fn nearest(&self, p: Vec3, radius: f64) -> Option<(Vec3, f64)> {
        let span = (radius / self.cell).ceil() as i64;
        let c = ((p.x / self.cell).floor() as i64, (p.y / self.cell).floor() as i64, (p.z / self.cell).floor() as i64);
        let mut best: Option<(Vec3, f64)> = None;
        let mut seen: BTreeSet<u32> = BTreeSet::new();
        for a in (c.0 - span)..=(c.0 + span) {
            for b in (c.1 - span)..=(c.1 + span) {
                for z in (c.2 - span)..=(c.2 + span) {
                    for i in self.grid.get(&(a, b, z)).into_iter().flatten() {
                        if !seen.insert(*i) {
                            continue;
                        }
                        let [x, y, w] = self.tris[*i as usize];
                        let q = closest_on_triangle(p, x, y, w);
                        let d = q.sub(p).dot(q.sub(p)).sqrt();
                        if d <= radius && best.is_none_or(|(_, bd)| d < bd) {
                            best = Some((q, d));
                        }
                    }
                }
            }
        }
        best
    }
}

/// S9's approximate mode: smooth surface parts may move within `tol` of the input.
struct Approx {
    tol: f64,
    feature_cos: f64,
    by_surface: BTreeMap<u32, InputSurface>,
}

/// A collapse `plan_collapse` has checked and `apply_collapse` carries out.
struct CollapsePlan {
    u: u32,
    v: u32,
    gone: Vec<u32>,
    keep: Vec<u32>,
    new_tets: Vec<[u32; 4]>,
    remapped_faces: Vec<(usize, [u32; 3])>,
}

// AI-FUNC-SUMMARY: The six edges of a tet as (squared length, low node, high node), shortest first, ties by node ids; returns Vec; side effects: none.
fn shortest_edges(mesh: &Mesh, tet: [u32; 4]) -> Vec<(f64, u32, u32)> {
    let mut edges: Vec<(f64, u32, u32)> = Vec::with_capacity(6);
    for a in 0..4 {
        for b in (a + 1)..4 {
            let (x, y) = (tet[a].min(tet[b]), tet[a].max(tet[b]));
            let d = mesh.points[y as usize].sub(mesh.points[x as usize]);
            edges.push((d.dot(d), x, y));
        }
    }
    edges.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    edges
}

impl Mesh {
    fn refused(&self, line: usize) {
        if self.diag {
            if let Ok(mut map) = self.refusals.lock() {
                *map.entry(line).or_insert(0) += 1;
            }
        }
    }

    fn tet_points(&self, t: [u32; 4]) -> [Vec3; 4] {
        t.map(|n| self.points[n as usize])
    }

    // AI-FUNC-SUMMARY: Mark one tet slot's cached quality stale; returns nothing; side effects: clears `fresh[slot]`.
    fn stale(&mut self, slot: u32) {
        if let Some(f) = self.fresh.get_mut(slot as usize) {
            *f = false;
        }
    }

    // AI-FUNC-SUMMARY: Mark a node as changed since the last `clear_dirty`; returns nothing; side effects: sets `dirty[x]`.
    fn mark(&mut self, x: u32) {
        if let Some(d) = self.dirty.get_mut(x as usize) {
            if !*d {
                *d = true;
                self.dirty_list.push(x);
            }
        }
    }

    // AI-FUNC-SUMMARY: Start a speculative batch: every node clean again; returns nothing; side effects: resets `dirty`.
    fn clear_dirty(&mut self) {
        for x in std::mem::take(&mut self.dirty_list) {
            self.dirty[x as usize] = false;
        }
    }

    // AI-FUNC-SUMMARY: Whether every node of `t` is unchanged since the batch began; returns bool; side effects: none.
    fn clean(&self, t: [u32; 4]) -> bool {
        t.iter().all(|x| !self.dirty[*x as usize])
    }

    // AI-FUNC-SUMMARY:
    // Purpose: The alive tets missing the gate, recomputing only the slots a move has touched since
    //   the last call.
    // Inputs: the gate.
    // Returns: (aspect ratio, tet) for every alive tet missing the gate, ascending by tet - exactly
    //   what a full scan of every alive tet returns.
    // Side effects: refreshes `quality`/`fresh`.
    // Notes: The stale slots are evaluated in parallel (`aspect_ratio`, `min_dihedral_deg`).
    fn bad_list(&mut self, opts: &ImproveOptions) -> Vec<(f64, u32)> {
        let n = self.tets.len();
        self.quality.resize(n, (0.0, false));
        self.fresh.resize(n, false);
        let stale: Vec<u32> = (0..n as u32)
            .filter(|i| self.alive[*i as usize] && !self.fresh[*i as usize])
            .collect();
        let (points, tets) = (&self.points, &self.tets);
        let computed: Vec<(f64, bool)> = stale
            .par_iter()
            .map(|i| {
                let p = tets[*i as usize].map(|x| points[x as usize]);
                let ar = aspect_ratio(p);
                (ar, ar >= opts.ar_target || min_dihedral_deg(p) < opts.min_dihedral_deg)
            })
            .collect();
        for (i, q) in stale.iter().zip(computed) {
            self.quality[*i as usize] = q;
            self.fresh[*i as usize] = true;
        }
        (0..n)
            .filter(|i| self.alive[*i] && self.quality[*i].1)
            .map(|i| (self.quality[i].0, i as u32))
            .collect()
    }

    // AI-FUNC-SUMMARY: The worst aspect ratio over alive tets from the cache `bad_list` keeps fresh; returns f64 (0 when empty); side effects: none.
    fn worst_ar(&self) -> f64 {
        (0..self.tets.len())
            .filter(|i| self.alive[*i])
            .map(|i| self.quality[i].0)
            .fold(0.0f64, f64::max)
    }

    fn bad(&self, t: [u32; 4], opts: &ImproveOptions) -> bool {
        let p = self.tet_points(t);
        aspect_ratio(p) >= opts.ar_target || min_dihedral_deg(p) < opts.min_dihedral_deg
    }

    // Tets (alive) containing all of `nodes`.
    fn tets_with(&self, nodes: &[u32]) -> Vec<u32> {
        self.node_tets[nodes[0] as usize]
            .iter()
            .copied()
            .filter(|t| self.alive[*t as usize] && nodes.iter().all(|n| self.tets[*t as usize].contains(n)))
            .collect()
    }

    // The distinct planes the faces of `u` tagged with surface `s` lie in - one where the surface
    // is flat at `u`, two along a crease of the input's faceting (a faceted sphere's edges), where
    // `u` may still slide along the crease line without moving the surface. None at three or
    // more (an input vertex, a corner): `u` is pinned.
    fn surface_planes(&self, u: u32, s: u32) -> Option<Vec<Vec3>> {
        if s >= BOX_BASE {
            let axis = ((s - BOX_BASE) / 2) as usize;
            return Some(vec![[Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)][axis]]);
        }
        let origin = self.points[u as usize];
        let mut planes: Vec<Vec3> = Vec::new();
        for f in &self.node_faces[u as usize] {
            let f = *f as usize;
            if !self.face_alive[f] || self.face_surface[f] != s {
                continue;
            }
            let [a, b, c] = self.faces[f].map(|n| self.points[n as usize]);
            let n = b.sub(a).cross(c.sub(a));
            let l = n.dot(n).sqrt();
            // A face whose corners lie within the weld of one line (a11's sheet: 9e-9 over 0.044)
            // has no plane worth the name - its normal is noise and reads as a third plane, which
            // pins u and keeps the flat tets on it. It constrains nothing; a collapse along it
            // removes it, and the collapse's own checks still hold every other face.
            if l <= self.weld * longest_edge([a, b, c]) {
                continue;
            }
            let n = n.scale(1.0 / l);
            // u is a vertex of the face, so every plane passes through it; a plane is new when
            // its normal differs or the face's far corners leave the matched plane.
            let matched = planes.iter().any(|m| {
                m.dot(n).abs() >= 1.0 - 1.0e-12
                    && [a, b, c].iter().all(|q| m.dot(q.sub(origin)).abs() <= self.tol)
            });
            if !matched {
                planes.push(n);
                if planes.len() > 2 {
                    return None;
                }
            }
        }
        Some(planes)
    }

    // Whether `uv` is an edge of a tagged face of surface `s`.
    fn surface_edge(&self, u: u32, v: u32, s: u32) -> bool {
        self.node_faces[u as usize].iter().any(|f| {
            let f = *f as usize;
            self.face_alive[f] && self.face_surface[f] == s && self.faces[f].contains(&v)
        })
    }

    // Approximate mode only: the faces of `u` on surface `s` all face within the feature angle of
    // one another, so `s` is smooth at `u` and `u` may slide within the tolerance.
    fn smooth_at(&self, u: u32, s: u32) -> bool {
        self.smooth_at_without(u, s, u32::MAX)
    }

    // AI-FUNC-SUMMARY: `smooth_at` judged only on u's faces that do not contain `v` - the faces a collapse of u onto v keeps (the others vanish with it, so their orientation does not bound the slide); returns bool; side effects: none.
    fn smooth_at_without(&self, u: u32, s: u32, v: u32) -> bool {
        let Some(approx) = &self.approx else { return false };
        if s >= BOX_BASE || !approx.by_surface.contains_key(&s) {
            return false;
        }
        let normals: Vec<Vec3> = self.node_faces[u as usize]
            .iter()
            .map(|f| *f as usize)
            .filter(|f| self.face_alive[*f] && self.face_surface[*f] == s && !self.faces[*f].contains(&v))
            .filter_map(|f| {
                let [a, b, c] = self.faces[f].map(|n| self.points[n as usize]);
                let n = b.sub(a).cross(c.sub(a));
                let l = n.dot(n).sqrt();
                // As in `surface_planes`: a face within the weld of a line has no normal.
                (l > self.weld * longest_edge([a, b, c])).then(|| n.scale(1.0 / l))
            })
            .collect();
        !normals.is_empty()
            && normals.iter().all(|n| normals.iter().all(|m| n.dot(*m).abs() >= approx.feature_cos))
    }

    // Approximate mode: every sample of face (a, b, c) - corners, edge midpoints, centroid - within
    // the tolerance of surface `s` of the input.
    fn face_within(&self, s: u32, f: [Vec3; 3]) -> bool {
        self.face_within_by(s, f, self.approx.as_ref().map_or(0.0, |a| a.tol))
    }

    // AI-FUNC-SUMMARY: The largest distance from the input of surface `s` over a face's samples (corners, edge midpoints, centroid), searched within the approximate tolerance; returns Some(distance), or None when a sample has no input within the tolerance or there is no approximate mode; side effects: none.
    fn face_deviation(&self, s: u32, f: [Vec3; 3]) -> Option<f64> {
        let approx = self.approx.as_ref()?;
        let input = approx.by_surface.get(&s)?;
        let samples = [
            f[0],
            f[1],
            f[2],
            f[0].add(f[1]).scale(0.5),
            f[1].add(f[2]).scale(0.5),
            f[2].add(f[0]).scale(0.5),
            f[0].add(f[1]).add(f[2]).scale(1.0 / 3.0),
        ];
        let mut worst = 0.0f64;
        for q in samples {
            worst = worst.max(input.nearest(q, approx.tol)?.1);
        }
        Some(worst)
    }

    // AI-FUNC-SUMMARY: Whether moving u onto v moves each tagged face u drags (those not containing v) at most eps further from the input than it already is - the guard of the approximate 2 eps merge and curve-end collapse; returns bool; side effects: none.
    fn drag_within_eps(&self, u: u32, v: u32) -> bool {
        let eps = 10.0 * self.weld;
        self.node_faces[u as usize].iter().all(|f| {
            let f = *f as usize;
            if !self.face_alive[f] || self.faces[f].contains(&v) {
                return true;
            }
            let s = self.face_surface[f];
            let old = self.faces[f].map(|x| self.points[x as usize]);
            let new = self.faces[f].map(|x| if x == u { self.points[v as usize] } else { self.points[x as usize] });
            match (self.face_deviation(s, old), self.face_deviation(s, new)) {
                (Some(a), Some(b)) => b <= a + eps,
                _ => false,
            }
        })
    }

    // AI-FUNC-SUMMARY: `face_within` at an explicit distance bound; returns bool; side effects: none.
    fn face_within_by(&self, s: u32, f: [Vec3; 3], bound: f64) -> bool {
        let Some(approx) = &self.approx else { return false };
        let Some(input) = approx.by_surface.get(&s) else { return false };
        let samples = [
            f[0],
            f[1],
            f[2],
            f[0].add(f[1]).scale(0.5),
            f[1].add(f[2]).scale(0.5),
            f[2].add(f[0]).scale(0.5),
            f[0].add(f[1]).add(f[2]).scale(1.0 / 3.0),
        ];
        samples.iter().all(|q| input.nearest(*q, bound).is_some())
    }

    // AI-FUNC-SUMMARY: Whether a tet with all four corners on tagged surfaces risks being read as the wrong material - true in exact mode; in approximate mode true unless every corner is held by exactly one flat plane on each of its surfaces (a flat surface has no chord sag for the centroid to fall into; a7a's plate gap is all such tets); returns bool; side effects: none.
    fn sag_risk(&self, t: [u32; 4]) -> bool {
        if !t.iter().all(|x| self.surfaces[*x as usize].iter().any(|s| *s < BOX_BASE)) {
            return false;
        }
        // Approximate mode only: in exact mode the same relaxation measured neutral (AR>10
        // 45,028 -> 45,038) with scattered small losses.
        if self.approx.is_none() {
            return true;
        }
        !t.iter().all(|x| {
            self.curve_ids[*x as usize].is_empty()
                && self.surfaces[*x as usize].iter().all(|s| {
                    *s >= BOX_BASE || self.surface_planes(*x, *s).is_some_and(|p| p.len() == 1)
                })
        })
    }

    fn allowed(&self, u: u32, v: u32) -> bool {
        // Approximate mode only: within the coincidence tolerance (`eps`, ten weld quanta) v may
        // stand for u even where the exact rules below would not let u slide there. a7a/a8's
        // bottom faces cross lattice edges 1.6e-4 (0.9 eps) inside a plate's sharp edge, and the
        // tagged faces joining that point to the side face form a sub-eps chamfer that pins every
        // node along the crease. The mode already accepts surface motion up to its tolerance, far
        // above eps; in exact mode the same merges left a faceted sphere (a1: 324 -> 504 bad tets,
        // `[V13]` WARN). u must lie on no curve: merging two curve nodes made a duplicate curve
        // edge (p1, `[V1]`). `plan_collapse` keeps every curve node's labels.
        let d = self.points[u as usize].sub(self.points[v as usize]);
        // Below the weld quantum u and v are one point to the mesher; when v carries every surface
        // and curve u does the merge changes nothing it can tell apart (p1: two nodes 6e-7 apart on
        // curve 401 under a 2e-6 weld, refused by the plane test and holding AR 2.8e3). Both modes.
        if self.weld > 0.0
            && d.dot(d).sqrt() <= self.weld
            && self.surfaces[u as usize].is_subset(&self.surfaces[v as usize])
            && self.curve_ids[u as usize].is_subset(&self.curve_ids[v as usize])
        {
            return true;
        }
        // Nor near an intersection curve (a node on a curve and on two or more surfaces): the merges
        // removed material a curve node's `[V9]` within-eps exemption relied on (a9: WARN -> FAIL).
        // Between eps and 5 eps only where no tagged face u drags along ends more than eps further
        // from the input than it was (2026-11-08: 2 eps -> 5 eps, AR>10 2,342 -> 2,034; 10 eps
        // added little and cost a3/a9 a few tets) (a6_r/a8_r: pairs 1.6-1.9e-4 apart by an intersection curve; unguarded, the wider
        // merge moved a8's boundary 0.5 % off the input).
        let dist = d.dot(d).sqrt();
        let near = dist <= 10.0 * self.weld
            || (dist <= 50.0 * self.weld && self.drag_within_eps(u, v));
        if self.approx.is_some()
            && self.weld > 0.0
            && near
            && self.curve_ids[u as usize].is_empty()
            && (self.surfaces[u as usize].is_subset(&self.surfaces[v as usize])
                || !self.node_tets[u as usize].iter().any(|t| {
                    self.alive[*t as usize]
                        && self.tets[*t as usize].iter().any(|w| {
                            !self.curve_ids[*w as usize].is_empty() && self.surfaces[*w as usize].len() >= 2
                        })
                }))
        {
            return true;
        }
        // A curve chain whose segments carry different ids (a3's intersection polyline: one id per
        // segment): u with exactly two curve edges in all, one of them (u, v), straight within the
        // coincidence tolerance, may go to v along the chain - v takes the other segment's id. The
        // per-id rule below would refuse it, since u and v never share their whole id sets.
        let chain_edges: Vec<([u32; 2], i32)> = if self.curve_ids[u as usize].is_empty() {
            Vec::new()
        } else {
            self.curve_edges.iter().filter(|(e, _)| e.contains(&u)).map(|(e, c)| (*e, *c)).collect()
        };
        // ... unless v and u's other neighbour w already share a curve edge: remapping (u, w) onto
        // it would write that curve cell twice (p1, `[V1]` duplicate cell).
        let chain = chain_edges.len() == 2
            && chain_edges.iter().any(|(e, _)| e.contains(&v))
            && chain_edges.iter().all(|(e, _)| {
                let w = if e[0] == u { e[1] } else { e[0] };
                w == v || !self.curve_edges.contains_key(&if v < w { [v, w] } else { [w, v] })
            })
            && {
                let other = |e: &[u32; 2]| if e[0] == u { e[1] } else { e[0] };
                let (a, b, p) = (
                    self.points[other(&chain_edges[0].0) as usize],
                    self.points[other(&chain_edges[1].0) as usize],
                    self.points[u as usize],
                );
                let d = b.sub(a);
                let l = d.dot(d).sqrt();
                l > 0.0 && d.cross(p.sub(a)).dot(d.cross(p.sub(a))).sqrt() / l <= self.tol.max(10.0 * self.weld)
            };
        // Approximate mode: two curve pieces that stop short of each other (a3's sphere-cube
        // intersection curve: pieces 16 and 22 end 2.35e-4 apart, joined by a mesh edge that is
        // no curve edge) - u and v each the single-edge end of a different curve, within the
        // tolerance. Joining u onto v closes the gap; v takes u's curve.
        let join = self.approx.as_ref().is_some_and(|approx| {
            let ends = |x: u32| self.curve_edges.iter().filter(|(e, _)| e.contains(&x)).map(|(_, c)| *c).collect::<Vec<i32>>();
            let (eu, ev) = (ends(u), ends(v));
            let d = self.points[u as usize].sub(self.points[v as usize]);
            // Intersection curves only (u on two or more surfaces): joining one body's own sharp
            // edges left a7b_r a misattributed cell.
            let open = eu.len() == 1 && ev.len() == 1 && !self.curve_edges.contains_key(&if u < v { [u, v] } else { [v, u] });
            // Two pieces of one body's sharp edge (or of one curve id) that stop short of each
            // other: within 5 eps and only where the dragged faces stay within eps of where they
            // were (a6a_r: curve 6 broken 5.5e-4 apart; unguarded this once mislabelled a cell on
            // a7b_r).
            let near_gap = open && d.dot(d).sqrt() <= 50.0 * self.weld && self.drag_within_eps(u, v);
            (self.surfaces[u as usize].len() >= 2 && open && eu[0] != ev[0] && d.dot(d).sqrt() <= approx.tol) || near_gap
        });
        let chain = chain || join;
        let (su, sv) = (&self.surfaces[u as usize], &self.surfaces[v as usize]);
        if !su.is_subset(sv) || (!chain && !self.curve_ids[u as usize].is_subset(&self.curve_ids[v as usize])) {
            { self.refused(226); return false; }
        }
        let (pu, pv) = (self.points[u as usize], self.points[v as usize]);
        for s in su {
            // Approximate mode: on a smooth surface the facet planes do not bind - u may go to any
            // neighbour on it, and `try_collapse` holds the faces it drags to the input.
            if self.smooth_at_without(u, *s, v) {
                if !self.surface_edge(u, v, *s) {
                    self.refused(234);
                    return false;
                }
                continue;
            }
            let Some(planes) = self.surface_planes(u, *s) else {
                // Approximate mode: a smooth surface lets u go to any neighbour on it; the faces
                // it drags along are checked against the input in `try_collapse`.
                if self.smooth_at_without(u, *s, v) && self.surface_edge(u, v, *s) {
                    continue;
                }
                self.refused(230);
                return false;
            };
            // v must lie in every plane u is held to, so sliding u to it moves no surface.
            if planes.iter().any(|n| n.dot(pv.sub(pu)).abs() > self.tol) {
                self.refused(231);
                return false;
            }
            if *s < BOX_BASE && !self.surface_edge(u, v, *s) {
                { self.refused(233); return false; }
            }
        }
        if chain {
            return true;
        }
        // A curve through u: uv must be one of its edges and the curve straight at u.
        for c in &self.curve_ids[u as usize] {
            let key = if u < v { [u, v] } else { [v, u] };
            if self.curve_edges.get(&key) != Some(c) {
                { self.refused(240); return false; }
            }
            let neighbours: Vec<u32> = self
                .curve_edges
                .iter()
                .filter(|(e, id)| *id == c && e.contains(&u))
                .map(|(e, _)| if e[0] == u { e[1] } else { e[0] })
                .collect();
            // The end of a curve piece within the coincidence tolerance of its only neighbour v:
            // the collapse shortens the curve by less than eps (a9: 4.2e-5 against 1.7e-4).
            if neighbours.len() == 1 && neighbours[0] == v {
                let d = self.points[u as usize].sub(self.points[v as usize]);
                let dist = d.dot(d).sqrt();
                // Approximate mode: up to 2 eps where every tagged face u drags stays within eps of
                // the input (a12: a 2.4e-4 stub of the box-clip curve held AR 349).
                let guarded = self.approx.is_some() && dist <= 50.0 * self.weld && self.drag_within_eps(u, v);
                if dist <= 10.0 * self.weld || guarded {
                    continue;
                }
            }
            if neighbours.len() != 2 {
                { self.refused(249); return false; }
            }
            let (a, b, p) = (
                self.points[neighbours[0] as usize],
                self.points[neighbours[1] as usize],
                self.points[u as usize],
            );
            let d = b.sub(a);
            let l = d.dot(d).sqrt();
            // Straight within the coincidence tolerance: removing a curve vertex moves the curve by
            // its sagitta, and below eps that is the mesher's own identity scale (owner,
            // 2026-11-06). a3's sphere-cube intersection polyline has vertices 3.5e-4 apart on a
            // radius-0.2 circle - a 3e-7 sagitta - and the tets on them reached AR 313.
            let straight = self.tol.max(10.0 * self.weld);
            if l <= 0.0 || d.cross(p.sub(a)).dot(d.cross(p.sub(a))).sqrt() / l > straight {
                { self.refused(259); return false; }
            }
        }
        true
    }

    // The planes a node must stay in: each flat surface through it, and each box plane. None
    // when it may not move at all (a curve node, a node on a curved surface).
    fn constraint_planes(&self, u: u32) -> Option<(Vec<Vec3>, Option<u32>)> {
        if !self.curve_ids[u as usize].is_empty() {
            // A node on a straight curve (exactly two curve edges, collinear within `tol`) may
            // slide along it: the two planes perpendicular to the curve's direction leave only
            // that direction free, and a straight crease lies in both of its faces' planes, so no
            // surface moves (a16's cube edges near a corner kept AR 11 tets otherwise).
            let ends: Vec<u32> = self
                .curve_edges
                .keys()
                .filter(|e| e.contains(&u))
                .map(|e| if e[0] == u { e[1] } else { e[0] })
                .collect();
            if ends.len() != 2 {
                return None;
            }
            let (a, b, p) = (self.points[ends[0] as usize], self.points[ends[1] as usize], self.points[u as usize]);
            let d = b.sub(a);
            let l = d.dot(d).sqrt();
            if l <= 0.0 || d.cross(p.sub(a)).dot(d.cross(p.sub(a))).sqrt() / l > self.tol {
                return None;
            }
            let t = d.scale(1.0 / l);
            let seed = if t.x.abs() < 0.9 { Vec3::new(1.0, 0.0, 0.0) } else { Vec3::new(0.0, 1.0, 0.0) };
            let n1 = t.cross(seed);
            let n1 = n1.scale(1.0 / n1.dot(n1).sqrt());
            let n2 = t.cross(n1);
            return Some((vec![n1, n2], None));
        }
        let mut normals: Vec<Vec3> = Vec::new();
        let mut smooth: Option<u32> = None;
        for s in &self.surfaces[u as usize] {
            if self.smooth_at(u, *s) {
                if smooth.is_some() {
                    return None;
                }
                smooth = Some(*s);
                continue;
            }
            normals.extend(self.surface_planes(u, *s)?);
        }
        // A smooth surface is followed by projection, which knows nothing of other planes.
        if smooth.is_some() && !normals.is_empty() {
            return None;
        }
        Some((normals, smooth))
    }

    // Project a displacement onto the space the constraint planes leave free (Gram-Schmidt on the
    // normals, then remove each component). Returns None when nothing is free.
    fn project(normals: &[Vec3], d: Vec3) -> Option<Vec3> {
        let mut basis: Vec<Vec3> = Vec::new();
        for n in normals {
            let mut m = *n;
            for b in &basis {
                m = m.sub(b.scale(m.dot(*b)));
            }
            let l = m.dot(m).sqrt();
            if l > 1.0e-9 {
                basis.push(m.scale(1.0 / l));
            }
        }
        if basis.len() >= 3 {
            return None;
        }
        let mut out = d;
        for b in &basis {
            out = out.sub(b.scale(out.dot(*b)));
        }
        Some(out)
    }

    // Move u towards the mean of its neighbours (within its constraint planes) when that makes the
    // worst aspect ratio of its star strictly better and keeps every tet positive by a margin.
    fn plan_smooth(&self, u: u32) -> Option<Vec3> {
        let Some((normals, smooth)) = self.constraint_planes(u) else { return None };
        let star: Vec<u32> = self.node_tets[u as usize]
            .iter()
            .copied()
            .filter(|t| self.alive[*t as usize])
            .collect();
        if star.is_empty() {
            return None;
        }
        let mut neighbours: BTreeSet<u32> = BTreeSet::new();
        for t in &star {
            for x in self.tets[*t as usize] {
                if x != u {
                    neighbours.insert(x);
                }
            }
        }
        let origin = self.points[u as usize];
        // On a smooth surface (approximate mode) the node follows its neighbours ON that surface
        // and is then put back onto the input; elsewhere it follows all its neighbours within
        // its planes.
        if let Some(s) = smooth {
            neighbours = self.node_faces[u as usize]
                .iter()
                .map(|f| *f as usize)
                .filter(|f| self.face_alive[*f] && self.face_surface[*f] == s)
                .flat_map(|f| self.faces[f])
                .filter(|x| *x != u)
                .collect();
            if neighbours.is_empty() {
                return None;
            }
        }
        let mut mean = Vec3::new(0.0, 0.0, 0.0);
        for x in &neighbours {
            mean = mean.add(self.points[*x as usize]);
        }
        let mean = mean.scale(1.0 / neighbours.len() as f64);
        let Some(step) = Self::project(&normals, mean.sub(origin)) else { return None };
        let onto_surface = |mesh: &Mesh, q: Vec3| -> Option<Vec3> {
            let Some(s) = smooth else { return Some(q) };
            let approx = mesh.approx.as_ref()?;
            let input = approx.by_surface.get(&s)?;
            let reach = q.sub(origin).dot(q.sub(origin)).sqrt() + approx.tol;
            let (q, _) = input.nearest(q, reach)?;
            let faces_ok = mesh.node_faces[u as usize]
                .iter()
                .map(|f| *f as usize)
                .filter(|f| mesh.face_alive[*f] && mesh.face_surface[*f] == s)
                .all(|f| mesh.face_within(s, mesh.faces[f].map(|n| if n == u { q } else { mesh.points[n as usize] })));
            faces_ok.then_some(q)
        };
        let worst_at = |mesh: &Mesh, q: Vec3| -> Option<f64> {
            let mut worst = 0.0f64;
            for t in &star {
                let p = mesh.tets[*t as usize].map(|n| if n == u { q } else { mesh.points[n as usize] });
                let mut longest = 0.0f64;
                for a in 0..4 {
                    for b in (a + 1)..4 {
                        let d = p[b].sub(p[a]);
                        longest = longest.max(d.dot(d));
                    }
                }
                if orient3d(p[0], p[1], p[2], p[3]) <= longest * mesh.tol {
                    return None;
                }
                worst = worst.max(aspect_ratio(p));
            }
            Some(worst)
        };
        let Some(before) = worst_at(self, origin) else { return None };
        let mut best: Option<(f64, Vec3)> = None;
        for fraction in [1.0, 0.5, 0.25] {
            let Some(q) = onto_surface(self, origin.add(step.scale(fraction))) else { continue };
            if let Some(w) = worst_at(self, q) {
                if w < before && best.is_none_or(|(b, _)| w < b) {
                    best = Some((w, q));
                }
            }
        }
        // **Then a pattern search from there** (plan M-5.4, "optimisation-based smoothing for the
        // worst AR"): the neighbour mean is one direction and, beside a node pinned on a curved
        // surface, rarely the one that opens a sliver. Each free direction (the coordinate axes
        // projected into the node's constraint planes) is tried both ways at a step shrinking from
        // a quarter of the star's shortest edge, and a move is kept only if it strictly lowers the
        // star's worst aspect ratio with every tet positive by the margin. The planes are the same
        // ones the mean step obeys, so no surface, crease, box plane or curve moves. Not on a smooth
        // surface in approximate mode, where a move must also be projected back onto the input.
        // A tet with all four corners on tagged surfaces lies along the interface, where its
        // centroid can sit in a chord's sag and read as the wrong material - the rule flips obey
        // (`plan_replace`); moving a node of such a tet is left to the mean step alone (a4: five
        // such slivers, 2.8e-11 of volume, `[V5]` PASS -> WARN, before this guard).
        let interface_tet = star
            .iter()
            .any(|t| self.sag_risk(self.tets[*t as usize]));
        // Interior nodes only: a node on a surface, crease, curve or box plane keeps the mean step
        // alone, so no surface triangulation changes through this search (the first version let
        // it reach surface nodes and moved P3 by 1e-6 both ways on several cases).
        // (Extending this search to plane-held surface nodes was measured on 2026-11-07: exact
        // AR>10 46,839 -> 47,889, a1 324 -> 510 - kept off.)
        if smooth.is_none() && !interface_tet && self.surfaces[u as usize].is_empty() {
            let mut at = best.map(|(_, q)| q).unwrap_or(origin);
            let mut value = best.map(|(w, _)| w).unwrap_or(before);
            let shortest = star
                .iter()
                .flat_map(|t| {
                    let n = self.tets[*t as usize];
                    let p = n.map(|x| self.points[x as usize]);
                    let mut s = f64::INFINITY;
                    for a in 0..4 {
                        for b in (a + 1)..4 {
                            let d = p[b].sub(p[a]);
                            s = s.min(d.dot(d).sqrt());
                        }
                    }
                    [s]
                })
                .fold(f64::INFINITY, f64::min);
            let axes: Vec<Vec3> = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0)]
                .iter()
                .filter_map(|e| Self::project(&normals, *e))
                .filter(|d| d.dot(*d) > 1e-12)
                .collect();
            if shortest.is_finite() && shortest > 0.0 && !axes.is_empty() {
                let mut h = 0.25 * shortest;
                for _ in 0..12 {
                    let mut improved = false;
                    for d in &axes {
                        let len = d.dot(*d).sqrt();
                        for sign in [1.0, -1.0] {
                            let q = at.add(d.scale(sign * h / len));
                            if let Some(w) = worst_at(self, q) {
                                if w < value * (1.0 - 1e-12) {
                                    value = w;
                                    at = q;
                                    improved = true;
                                }
                            }
                        }
                    }
                    if !improved {
                        h *= 0.5;
                    }
                }
                if value < before && at.sub(origin).dot(at.sub(origin)) > 0.0 {
                    best = Some((value, at));
                }
            }
        }
        best.map(|(_, q)| q)
    }

    // AI-FUNC-SUMMARY: Move node `u` to `q` (a result of `plan_smooth`); returns nothing; side effects: moves the point, stales its star, marks `u` and every node whose evaluation reads its position dirty.
    fn apply_smooth(&mut self, u: u32, q: Vec3) {
        self.points[u as usize] = q;
        let star: Vec<u32> = self.node_tets[u as usize].clone();
        for t in &star {
            if let Some(f) = self.fresh.get_mut(*t as usize) {
                *f = false;
            }
            for x in self.tets[*t as usize] {
                self.mark(x);
            }
        }
        let faces: Vec<u32> = self.node_faces[u as usize].clone();
        for f in faces {
            for x in self.faces[f as usize] {
                self.mark(x);
            }
        }
        self.mark(u);
    }

    fn try_smooth(&mut self, u: u32) -> bool {
        match self.plan_smooth(u) {
            Some(q) => {
                self.apply_smooth(u, q);
                true
            }
            None => false,
        }
    }


    fn oriented(&self, t: [u32; 4]) -> Option<([u32; 4], f64)> {
        let p = self.tet_points(t);
        let v = orient3d(p[0], p[1], p[2], p[3]);
        let mut longest = 0.0f64;
        for a in 0..4 {
            for b in (a + 1)..4 {
                let d = p[b].sub(p[a]);
                longest = longest.max(d.dot(d));
            }
        }
        if v.abs() <= longest * self.tol {
            return None;
        }
        Some(if v > 0.0 { (t, v) } else { ([t[1], t[0], t[2], t[3]], -v) })
    }

    // Replace the tets `old` (all alive, one material) by `new` when the new ones are valid, fill
    // exactly the same volume, and make the worst aspect ratio strictly better. Interior only:
    // the caller has checked that every face removed is untagged.
    fn plan_replace(&self, old: &[u32], new: &[[u32; 4]]) -> Option<Vec<[u32; 4]>> {
        let material = self.material[old[0] as usize];
        if old.iter().any(|t| self.material[*t as usize] != material) {
            return None;
        }
        let mut before_volume = 0.0;
        let mut before_worst = 0.0f64;
        for t in old {
            let p = self.tet_points(self.tets[*t as usize]);
            before_volume += orient3d(p[0], p[1], p[2], p[3]).abs();
            before_worst = before_worst.max(aspect_ratio(p));
        }
        let mut made: Vec<[u32; 4]> = Vec::new();
        let mut after_volume = 0.0;
        let mut after_worst = 0.0f64;
        for t in new {
            // A tet with all four corners on tagged surfaces lies along the interface, where its
            // centroid can sit between a chord and the curved surface it approximates and read as
            // the wrong material (a3: two such slivers, `[V5]` PASS -> WARN). Flips may not make one.
            if self.sag_risk(*t) {
                return None;
            }
            let Some((o, v)) = self.oriented(*t) else { return None };
            after_volume += v;
            after_worst = after_worst.max(aspect_ratio(self.tet_points(o)));
            made.push(o);
        }
        if (after_volume - before_volume).abs() > 1.0e-10 * before_volume || after_worst >= before_worst {
            return None;
        }
        Some(made)
    }

    // AI-FUNC-SUMMARY: Replace tets `old` by `made` (a result of `plan_replace`); returns nothing; side effects: rewrites slots and stars, marks every node of the old tets dirty.
    fn apply_replace(&mut self, old: &[u32], made: Vec<[u32; 4]>) {
        let material = self.material[old[0] as usize];
        let mut touched: BTreeSet<u32> = BTreeSet::new();
        for t in old {
            touched.extend(self.tets[*t as usize]);
        }
        let old_set: BTreeSet<u32> = old.iter().copied().collect();
        for x in &touched {
            self.node_tets[*x as usize].retain(|t| !old_set.contains(t));
        }
        let source = self.source[old[0] as usize];
        let mut slots: Vec<u32> = old.to_vec();
        for (k, t) in made.iter().enumerate() {
            let slot = if k < slots.len() {
                slots[k]
            } else {
                self.tets.push(*t);
                self.alive.push(true);
                self.material.push(material);
                self.source.push(source);
                let id = (self.tets.len() - 1) as u32;
                slots.push(id);
                id
            };
            self.tets[slot as usize] = *t;
            self.alive[slot as usize] = true;
            self.stale(slot);
            for x in t {
                self.node_tets[*x as usize].push(slot);
            }
        }
        for slot in slots.iter().skip(made.len()) {
            self.alive[*slot as usize] = false;
        }
        for x in touched {
            self.mark(x);
        }
    }

    // 3-2: an interior edge with exactly three tets around it, none of its faces tagged, not a
    // curve edge, becomes the two tets on the triangle of its three ring nodes.
    fn try_flip32(&mut self, a: u32, b: u32) -> bool {
        match self.plan_flip32(a, b) {
            Some((ring, made)) => {
                self.apply_replace(&ring, made);
                true
            }
            None => false,
        }
    }

    // AI-FUNC-SUMMARY: `try_flip32` without applying; returns (the ring, the new tets) or None; side effects: none.
    fn plan_flip32(&self, a: u32, b: u32) -> Option<(Vec<u32>, Vec<[u32; 4]>)> {
        let key = if a < b { [a, b] } else { [b, a] };
        if self.curve_edges.contains_key(&key) {
            return None;
        }
        let ring = self.tets_with(&[a, b]);
        if ring.len() != 3 {
            return None;
        }
        let mut others: BTreeSet<u32> = BTreeSet::new();
        for t in &ring {
            for x in self.tets[*t as usize] {
                if x != a && x != b {
                    others.insert(x);
                }
            }
        }
        if others.len() != 3 {
            return None;
        }
        let o: Vec<u32> = others.into_iter().collect();
        for x in &o {
            if self.face_index.contains_key(&sorted3([a, b, *x])) {
                return None;
            }
        }
        // The ring must close: each face (a, b, x) is shared by two of the three tets.
        for x in &o {
            if ring.iter().filter(|t| self.tets[**t as usize].contains(x)).count() != 2 {
                return None;
            }
        }
        let made = self.plan_replace(&ring, &[[o[0], o[1], o[2], a], [o[0], o[1], o[2], b]])?;
        Some((ring, made))
    }

    // A flat tet lying IN a tagged surface is a fold: the material side carries the quad (a, b, c, d)
    // on one diagonal (a, c) and the other side on the other (b, d). When the two material tets
    // over (a, c) share an apex q, they become (q, a, b, d), (q, c, b, d), the flat tet goes, and
    // the two tagged face records move onto its other two faces - the same plane within `tol`, so
    // no surface moves and no node does. The worst elements S9 left on the rotated plates
    // (a7a_r, AR 5.3e7) are exactly this.
    fn try_unfold(&mut self, t: u32, flat: f64) -> bool {
        let tet = self.tets[t as usize];
        let p = self.tet_points(tet);
        let mut longest = 0.0f64;
        for a in 0..4 {
            for b in (a + 1)..4 {
                let d = p[b].sub(p[a]);
                longest = longest.max(d.dot(d).sqrt());
            }
        }
        // Coplanar within `flat`: every corner that close to the plane of the other three.
        let six_v = orient3d(p[0], p[1], p[2], p[3]).abs();
        for slots in TET_FACES {
            let [a, b, c] = slots.map(|k| p[k]);
            let area2 = b.sub(a).cross(c.sub(a));
            let area2 = area2.dot(area2).sqrt();
            if area2 <= 0.0 || six_v / area2 > flat {
                { self.refused(901); return false; }
            }
        }
        let tagged: Vec<(usize, [u32; 3])> = TET_FACES
            .iter()
            .filter_map(|slots| {
                let face = [tet[slots[0]], tet[slots[1]], tet[slots[2]]];
                self.face_index.get(&sorted3(face)).map(|f| (*f, face))
            })
            .collect();
        if tagged.len() == 4 {
            return self.try_unfold_sheet(t, &tagged);
        }
        if tagged.len() != 2 || self.face_surface[tagged[0].0] != self.face_surface[tagged[1].0] {
            { self.refused(902); return false; }
        }
        let (f1, f2) = (tagged[0].0, tagged[1].0);
        let shared: Vec<u32> = tagged[0].1.iter().copied().filter(|x| tagged[1].1.contains(x)).collect();
        let [a, c] = [shared[0], shared[1]];
        let key = if a < c { [a, c] } else { [c, a] };
        if self.curve_edges.contains_key(&key) {
            { self.refused(903); return false; }
        }
        let Some(b) = tagged[0].1.iter().copied().find(|x| *x != a && *x != c) else { return false };
        let Some(d) = tagged[1].1.iter().copied().find(|x| *x != a && *x != c) else { return false };
        let ring = self.tets_with(&[a, c]);
        if ring.len() != 3 || !ring.contains(&t) {
            { self.refused(904); return false; }
        }
        let others: Vec<u32> = ring.iter().copied().filter(|x| *x != t).collect();
        let x1 = *others.iter().find(|x| self.tets[**x as usize].contains(&b)).unwrap_or(&u32::MAX);
        let x2 = *others.iter().find(|x| self.tets[**x as usize].contains(&d)).unwrap_or(&u32::MAX);
        if x1 == u32::MAX || x2 == u32::MAX || x1 == x2 {
            { self.refused(905); return false; }
        }
        let apex = |x: u32| self.tets[x as usize].iter().copied().find(|n| ![a, b, c, d].contains(n));
        let (Some(q), Some(q2)) = (apex(x1), apex(x2)) else { return false };
        let material = self.material[x1 as usize];
        if q != q2 || self.material[x2 as usize] != material || self.material[t as usize] == material {
            { self.refused(906); return false; }
        }
        // The far side of each new tagged face must be of another material, or it is no boundary.
        for face in [[a, b, d], [c, b, d]] {
            let far: Vec<u32> = self.tets_with(&face).into_iter().filter(|x| *x != t).collect();
            if far.len() != 1 || self.material[far[0] as usize] == material || self.face_index.contains_key(&sorted3(face)) {
                { self.refused(907); return false; }
            }
        }
        let new = [[q, a, b, d], [q, c, b, d]];
        if new.iter().any(|n| n.iter().all(|x| self.surfaces[*x as usize].iter().any(|s| *s < BOX_BASE))) {
            { self.refused(908); return false; }
        }
        let volume = |n: [u32; 4]| {
            let p = self.tet_points(n);
            orient3d(p[0], p[1], p[2], p[3])
        };
        // The two new tets fill exactly the ring of (a, c): both material tets and the flat one.
        let before: f64 =
            volume(self.tets[x1 as usize]).abs() + volume(self.tets[x2 as usize]).abs() + volume(tet).abs();
        let mut made: Vec<[u32; 4]> = Vec::new();
        let mut after = 0.0;
        let mut after_worst = 0.0f64;
        for n in new {
            let Some((o, v)) = self.oriented(n) else { return false };
            after += v;
            after_worst = after_worst.max(aspect_ratio(self.tet_points(o)));
            made.push(o);
        }
        let before_worst = [t, x1, x2]
            .iter()
            .map(|x| aspect_ratio(self.tet_points(self.tets[*x as usize])))
            .fold(0.0f64, f64::max);
        if (after - before).abs() > 1.0e-9 * before || after_worst >= before_worst {
            { self.refused(909); return false; }
        }
        // Apply: the two material tets take the other diagonal, the flat tet goes, the tagged
        // records move with their winding (normal sense) kept.
        for x in tet.iter().chain(self.tets[x1 as usize].iter()).chain(self.tets[x2 as usize].iter()).copied().collect::<Vec<u32>>() {
            self.mark(x);
        }
        self.mark(q);
        for x in tet {
            self.node_tets[x as usize].retain(|y| *y != t);
        }
        self.alive[t as usize] = false;
        for (slot, n) in [x1, x2].into_iter().zip(made) {
            for x in self.tets[slot as usize] {
                self.node_tets[x as usize].retain(|y| *y != slot);
            }
            self.tets[slot as usize] = n;
            self.stale(slot);
            for x in n {
                self.node_tets[x as usize].push(slot);
            }
        }
        for (f, face) in [(f1, [a, b, d]), (f2, [c, b, d])] {
            let old = self.faces[f];
            let normal = |g: [u32; 3]| {
                let [u, v, w] = g.map(|n| self.points[n as usize]);
                v.sub(u).cross(w.sub(u))
            };
            let sense = normal(old);
            let g = if normal(face).dot(sense) >= 0.0 { face } else { [face[0], face[2], face[1]] };
            self.face_index.remove(&sorted3(old));
            for x in old {
                self.node_faces[x as usize].retain(|y| *y != f as u32);
            }
            self.faces[f] = g;
            self.face_index.insert(sorted3(g), f);
            for x in g {
                self.node_faces[x as usize].push(f as u32);
            }
        }
        true
    }

    // AI-FUNC-SUMMARY:
    // Purpose: remove a flat tet lying IN a tagged surface whose two tagged sides both carry the
    //   quad (a, b, c, d) - one on each diagonal (a sheet, a11: AR 1e7). The tets around one
    //   diagonal (a, c) other than the flat one form a fan from b to d; that ring polygon
    //   (b, q1 .. qm, d) is re-triangulated by its best vertex fan and each triangle gives two tets
    //   with a and c (edge removal). The flat tet goes, the two records on (a, c)'s faces are
    //   retired, and the sheet is carried once, by the records already on (b, d)'s.
    // Inputs: the flat tet `t` (already flat within the caller's bound) and its four tagged faces.
    // Returns: true when applied.
    // Side effects: replaces the ring's tets, kills two face records, marks touched nodes dirty.
    // Notes: no node moves. Which edge is the quad's diagonal is not decided by geometry: every
    //   edge is tried, and only a true diagonal keeps the ring's volume (1e-9 relative). The ring's
    //   other faces on (a, c) must be untagged, and every replaced tet must carry one label (the
    //   flat tet holds no volume, so its own label is not material).
    fn try_unfold_sheet(&mut self, t: u32, tagged: &[(usize, [u32; 3])]) -> bool {
        let surface = self.face_surface[tagged[0].0];
        if tagged.iter().any(|(f, _)| self.face_surface[*f] != surface) {
            self.refused(910);
            return false;
        }
        let tet = self.tets[t as usize];
        let mut best: Option<(f64, Vec<u32>, Vec<[u32; 4]>, [[u32; 3]; 2])> = None;
        for i in 0..4 {
            for j in (i + 1)..4 {
                let (a, c) = (tet[i], tet[j]);
                let rest: Vec<u32> = tet.iter().copied().filter(|x| *x != a && *x != c).collect();
                let (b, d) = (rest[0], rest[1]);
                let key = if a < c { [a, c] } else { [c, a] };
                if self.curve_edges.contains_key(&key) {
                    self.refused(912);
                    continue;
                }
                let gone = [sorted3([a, b, c]), sorted3([a, c, d])];
                let kept = [sorted3([a, b, d]), sorted3([c, b, d])];
                if !kept.iter().all(|k| self.face_index.contains_key(k)) || !gone.iter().all(|k| self.face_index.contains_key(k)) {
                    self.refused(914);
                    continue;
                }
                let ring = self.tets_with(&[a, c]);
                let others: Vec<u32> = ring.iter().copied().filter(|x| *x != t).collect();
                if others.is_empty() || others.iter().any(|x| self.material[*x as usize] != self.material[others[0] as usize]) {
                    self.refused(916);
                    continue;
                }
                // Walk the fan from b to d through faces (a, c, x).
                let mut polygon = vec![b];
                let mut used: Vec<u32> = Vec::new();
                let mut cur = b;
                let mut ok = true;
                while cur != d {
                    let Some(next_tet) = others
                        .iter()
                        .copied()
                        .find(|x| !used.contains(x) && self.tets[*x as usize].contains(&cur))
                    else {
                        ok = false;
                        break;
                    };
                    used.push(next_tet);
                    let Some(next) = self.tets[next_tet as usize].iter().copied().find(|n| *n != a && *n != c && *n != cur) else {
                        ok = false;
                        break;
                    };
                    if next != d && self.face_index.contains_key(&sorted3([a, c, next])) {
                        ok = false;
                        break;
                    }
                    polygon.push(next);
                    cur = next;
                }
                if !ok || used.len() != others.len() || polygon.len() < 3 {
                    self.refused(915);
                    continue;
                }
                let volume = |n: [u32; 4]| {
                    let p = self.tet_points(n);
                    orient3d(p[0], p[1], p[2], p[3]).abs()
                };
                let before: f64 = others.iter().map(|x| volume(self.tets[*x as usize])).sum::<f64>() + volume(tet);
                let before_worst = ring
                    .iter()
                    .map(|x| aspect_ratio(self.tet_points(self.tets[*x as usize])))
                    .fold(0.0f64, f64::max);
                let n = polygon.len();
                for apex in 0..n {
                    let mut made: Vec<[u32; 4]> = Vec::new();
                    let mut after = 0.0;
                    let mut worst = 0.0f64;
                    let mut valid = true;
                    for k in 1..(n - 1) {
                        let tri = [polygon[apex], polygon[(apex + k) % n], polygon[(apex + k + 1) % n]];
                        for e in [a, c] {
                            let cand = [e, tri[0], tri[1], tri[2]];
                            if cand.iter().all(|x| self.surfaces[*x as usize].iter().any(|s| *s < BOX_BASE)) && !tri.contains(&b) && !tri.contains(&d) {
                                valid = false;
                            }
                            match self.oriented(cand) {
                                Some((o, v)) => {
                                    after += v;
                                    worst = worst.max(aspect_ratio(self.tet_points(o)));
                                    made.push(o);
                                }
                                None => valid = false,
                            }
                        }
                    }
                    if !valid {
                        self.refused(918);
                        continue;
                    }
                    if (after - before).abs() > 1.0e-9 * before {
                        self.refused(919);
                        continue;
                    }
                    if worst >= before_worst {
                        self.refused(920);
                        continue;
                    }
                    if best.as_ref().is_none_or(|(w, ..)| worst < *w) {
                        let mut old = others.clone();
                        old.push(t);
                        best = Some((worst, old, made, gone));
                    }
                }
            }
        }
        let Some((_, old, made, gone)) = best else {
            self.refused(911);
            return false;
        };
        // `apply_replace` labels the new tets after `old[0]`, a real tet of the ring.
        self.apply_replace(&old, made);
        for k in gone {
            if let Some(f) = self.face_index.remove(&k) {
                self.face_alive[f] = false;
                for x in self.faces[f] {
                    self.node_faces[x as usize].retain(|y| *y != f as u32);
                }
            }
        }
        true
    }

    // AI-FUNC-SUMMARY:
    // Purpose: edge removal - the tets around an interior edge (a, b) are replaced by the best
    //   vertex fan of the ring polygon, each triangle giving one tet with a and one with b.
    // Inputs: the edge.
    // Returns: true when applied.
    // Side effects: replaces the ring's tets (fewer or as many as before), marks nodes dirty.
    // Notes: refused on a curve edge, a ring that does not close, a tagged face through the edge,
    //   or ring tets of different labels (a tet flat within `tol` is not material and is ignored
    //   for that test). Like every S9 move: exact volume (1e-10 relative), strictly better worst
    //   AR, and no new tet with all four corners on tagged surfaces. The ring's outer faces are
    //   all kept, since every fan contains every polygon edge, so no tagged face moves.
    fn try_remove_edge(&mut self, a: u32, b: u32) -> bool {
        let key = if a < b { [a, b] } else { [b, a] };
        if self.curve_edges.contains_key(&key) {
            self.refused(1301);
            return false;
        }
        let ring = self.tets_with(&[a, b]);
        if ring.len() < 3 || ring.len() > 7 {
            self.refused(1302);
            return false;
        }
        let flat = |t: u32| {
            let n = self.tets[t as usize];
            let p = self.tet_points(n);
            self.oriented(n).is_none() || orient3d(p[0], p[1], p[2], p[3]).abs() == 0.0
        };
        let solid: Vec<u32> = ring.iter().copied().filter(|t| !flat(*t)).collect();
        if solid.is_empty() || solid.iter().any(|t| self.material[*t as usize] != self.material[solid[0] as usize]) {
            self.refused(1303);
            return false;
        }
        // Walk the ring: consecutive tets share a face (a, b, x).
        let others = |t: u32| -> Vec<u32> { self.tets[t as usize].iter().copied().filter(|x| *x != a && *x != b).collect() };
        let first = others(ring[0]);
        let mut polygon = vec![first[0], first[1]];
        let mut used = vec![ring[0]];
        while used.len() < ring.len() {
            let cur = *polygon.last().unwrap_or(&u32::MAX);
            let Some(next) = ring.iter().copied().find(|t| !used.contains(t) && self.tets[*t as usize].contains(&cur)) else {
                self.refused(1304);
                return false;
            };
            used.push(next);
            let Some(x) = others(next).into_iter().find(|x| *x != cur) else {
                self.refused(1304);
                return false;
            };
            if used.len() < ring.len() {
                polygon.push(x);
            } else if x != polygon[0] {
                self.refused(1304);
                return false;
            }
        }
        if polygon.len() != ring.len() {
            self.refused(1304);
            return false;
        }
        for k in 0..polygon.len() {
            if self.face_index.contains_key(&sorted3([a, b, polygon[k]])) {
                self.refused(1305);
                return false;
            }
        }
        let volume = |n: [u32; 4]| {
            let p = self.tet_points(n);
            orient3d(p[0], p[1], p[2], p[3]).abs()
        };
        let before: f64 = ring.iter().map(|t| volume(self.tets[*t as usize])).sum();
        let before_worst = ring.iter().map(|t| aspect_ratio(self.tet_points(self.tets[*t as usize]))).fold(0.0f64, f64::max);
        let n = polygon.len();
        let mut best: Option<(f64, Vec<[u32; 4]>)> = None;
        for apex in 0..n {
            let mut made: Vec<[u32; 4]> = Vec::new();
            let mut after = 0.0;
            let mut worst = 0.0f64;
            let mut valid = true;
            for k in 1..(n - 1) {
                let tri = [polygon[apex], polygon[(apex + k) % n], polygon[(apex + k + 1) % n]];
                for e in [a, b] {
                    let cand = [e, tri[0], tri[1], tri[2]];
                    if self.sag_risk(cand) {
                        valid = false;
                        break;
                    }
                    match self.oriented(cand) {
                        Some((o, v)) => {
                            after += v;
                            worst = worst.max(aspect_ratio(self.tet_points(o)));
                            made.push(o);
                        }
                        None => {
                            valid = false;
                            break;
                        }
                    }
                }
                if !valid {
                    break;
                }
            }
            if !valid || (after - before).abs() > 1.0e-10 * before || worst >= before_worst {
                continue;
            }
            if best.as_ref().is_none_or(|(w, _)| worst < *w) {
                best = Some((worst, made));
            }
        }
        let Some((_, made)) = best else {
            self.refused(1306);
            return false;
        };
        // `apply_replace` labels the new tets after `old[0]`: put a solid tet first.
        let mut old = solid.clone();
        old.extend(ring.iter().copied().filter(|t| !solid.contains(t)));
        self.apply_replace(&old, made);
        true
    }

    // AI-FUNC-SUMMARY:
    // Purpose: flip a tagged edge (a, b) whose two tagged triangles (a, b, c), (a, b, d) lie in one
    //   plane: the surface becomes (c, d, a), (c, d, b) - the same quad, so no geometry moves - and
    //   on each side the tets around (a, b) are re-triangulated by the best vertex fan of that
    //   side's ring polygon (c .. d, closed by the new edge), a tet with a and one with b per
    //   triangle. Removes the needle interface triangles inside escalated cells (a3: ~70 of its
    //   92 needles are interior to one cell, so J1 does not bind them).
    // Inputs: the edge.
    // Returns: true when applied.
    // Side effects: replaces both sides' ring tets, moves the two tagged face records (normal sense
    //   kept), marks touched nodes dirty.
    // Notes: refused on a curve or box edge, when the edge does not carry exactly two records of
    //   one surface, when the quad is not coplanar within `tol` (approximate mode: unless the
    //   surface is smooth at all four corners and both new triangles are within the tolerance of
    //   the input, and then only the two sides' total volume is kept) or not strictly convex, when (c, d)
    //   is already an edge, or when a side's tets disagree on their label. Each side's volume is
    //   kept (1e-10 relative), and the worst AR over the ring must strictly fall.
    fn try_surface_flip(&mut self, a: u32, b: u32) -> bool {
        let key = if a < b { [a, b] } else { [b, a] };
        if self.curve_edges.contains_key(&key) {
            self.refused(1401);
            return false;
        }
        let records: Vec<usize> = self.node_faces[a as usize]
            .iter()
            .map(|f| *f as usize)
            .filter(|f| self.face_alive[*f] && self.faces[*f].contains(&b))
            .collect();
        if records.len() != 2 || self.face_surface[records[0]] != self.face_surface[records[1]] || self.face_surface[records[0]] >= BOX_BASE {
            self.refused(1402);
            return false;
        }
        let third = |f: usize| self.faces[f].iter().copied().find(|x| *x != a && *x != b);
        let (Some(c), Some(d)) = (third(records[0]), third(records[1])) else { return false };
        if c == d || !self.tets_with(&[c, d]).is_empty() {
            self.refused(1403);
            return false;
        }
        let [pa, pb, pc, pd] = [a, b, c, d].map(|n| self.points[n as usize]);
        let n = pb.sub(pa).cross(pc.sub(pa));
        let nl = n.dot(n).sqrt();
        if nl <= 0.0 {
            self.refused(1404);
            return false;
        }
        // Approximate mode: on a smooth surface the quad may bend, as long as both new triangles
        // stay within the tolerance of the input; the volume between the two triangulations then
        // moves from one side to the other, so only the total is conserved.
        let surface = self.face_surface[records[0]];
        let bent = (pd.sub(pa).dot(n) / nl).abs() > self.tol;
        if bent
            && !([a, b, c, d].iter().all(|x| self.smooth_at(*x, surface))
                && self.face_within(surface, [pc, pd, pa])
                && self.face_within(surface, [pc, pd, pb]))
        {
            self.refused(1404);
            return false;
        }
        // Strictly convex quad: ab separates c from d, and cd separates a from b, in the plane.
        let side = |o: Vec3, e: Vec3, q: Vec3| e.sub(o).cross(q.sub(o)).dot(n);
        if side(pa, pb, pc) * side(pa, pb, pd) >= 0.0 || side(pc, pd, pa) * side(pc, pd, pb) >= 0.0 {
            self.refused(1405);
            return false;
        }
        // The ring around (a, b) as a cycle of nodes, each consecutive pair one tet.
        let ring = self.tets_with(&[a, b]);
        let others = |t: u32| -> Vec<u32> { self.tets[t as usize].iter().copied().filter(|x| *x != a && *x != b).collect() };
        let mut cycle: Vec<u32> = vec![c];
        let mut cycle_tets: Vec<u32> = Vec::new();
        let mut cur = c;
        loop {
            let Some(t) = ring.iter().copied().find(|t| !cycle_tets.contains(t) && self.tets[*t as usize].contains(&cur)) else {
                self.refused(1406);
                return false;
            };
            cycle_tets.push(t);
            let Some(x) = others(t).into_iter().find(|x| *x != cur) else { return false };
            if x == c {
                break;
            }
            cycle.push(x);
            cur = x;
            if cycle.len() > ring.len() {
                self.refused(1406);
                return false;
            }
        }
        if cycle_tets.len() != ring.len() {
            self.refused(1406);
            return false;
        }
        let Some(id) = cycle.iter().position(|x| *x == d) else {
            self.refused(1406);
            return false;
        };
        // Side one: cycle[0..=id] with tets 0..id; side two: cycle[id..] + c with tets id..m.
        let sides: [(Vec<u32>, Vec<u32>); 2] = [
            (cycle[..=id].to_vec(), cycle_tets[..id].to_vec()),
            ({
                let mut v = cycle[id..].to_vec();
                v.push(c);
                v
            }, cycle_tets[id..].to_vec()),
        ];
        let volume = |t: [u32; 4]| {
            let p = self.tet_points(t);
            orient3d(p[0], p[1], p[2], p[3]).abs()
        };
        let before_worst = ring.iter().map(|t| aspect_ratio(self.tet_points(self.tets[*t as usize]))).fold(0.0f64, f64::max);
        let mut plans: Vec<(Vec<u32>, Vec<[u32; 4]>)> = Vec::new();
        let mut worst_after = 0.0f64;
        let (mut total_before, mut total_after) = (0.0f64, 0.0f64);
        for (polygon, tets) in &sides {
            if polygon.len() < 3 || tets.is_empty() || tets.iter().any(|t| self.material[*t as usize] != self.material[tets[0] as usize]) {
                self.refused(1407);
                return false;
            }
            let before: f64 = tets.iter().map(|t| volume(self.tets[*t as usize])).sum();
            let k = polygon.len();
            let mut best: Option<(f64, Vec<[u32; 4]>, f64)> = None;
            for apex in 0..k {
                let mut made: Vec<[u32; 4]> = Vec::new();
                let mut after = 0.0;
                let mut worst = 0.0f64;
                let mut valid = true;
                'fan: for j in 1..(k - 1) {
                    let tri = [polygon[apex], polygon[(apex + j) % k], polygon[(apex + j + 1) % k]];
                    for e in [a, b] {
                        let cand = [e, tri[0], tri[1], tri[2]];
                        if self.sag_risk(cand) {
                            valid = false;
                            break 'fan;
                        }
                        match self.oriented(cand) {
                            Some((o, v)) => {
                                after += v;
                                worst = worst.max(aspect_ratio(self.tet_points(o)));
                                made.push(o);
                            }
                            None => {
                                valid = false;
                                break 'fan;
                            }
                        }
                    }
                }
                if !valid || (!bent && (after - before).abs() > 1.0e-10 * before) {
                    continue;
                }
                if best.as_ref().is_none_or(|(w, _, _)| worst < *w) {
                    best = Some((worst, made, after));
                }
            }
            let Some((worst, made, after)) = best else {
                self.refused(1408);
                return false;
            };
            worst_after = worst_after.max(worst);
            total_before += before;
            total_after += after;
            plans.push((tets.clone(), made));
        }
        if (total_after - total_before).abs() > 1.0e-10 * total_before {
            self.refused(1410);
            return false;
        }
        if worst_after >= before_worst {
            self.refused(1409);
            return false;
        }
        for (old, made) in plans {
            self.apply_replace(&old, made);
        }
        for (f, g) in [(records[0], [c, d, a]), (records[1], [c, d, b])] {
            let old = self.faces[f];
            let normal = |h: [u32; 3]| {
                let [u, v, w] = h.map(|x| self.points[x as usize]);
                v.sub(u).cross(w.sub(u))
            };
            let sense = normal(old);
            let g = if normal(g).dot(sense) >= 0.0 { g } else { [g[0], g[2], g[1]] };
            self.face_index.remove(&sorted3(old));
            for x in old {
                self.node_faces[x as usize].retain(|y| *y != f as u32);
            }
            self.faces[f] = g;
            self.face_index.insert(sorted3(g), f);
            for x in g {
                self.node_faces[x as usize].push(f as u32);
                self.mark(x);
            }
        }
        true
    }

    // AI-FUNC-SUMMARY:
    // Purpose: split edge (a, b) at its midpoint: every tet around it becomes two, every tagged face
    //   on it becomes two, and the new node lies on the mesh's own faces, so no geometry moves.
    // Inputs: the edge.
    // Returns: true when applied.
    // Side effects: adds a node (per-point row copied from an endpoint), tets and face records.
    // Notes: refused on a curve edge, or unless the worst AR over the ring strictly falls with
    //   every new tet positive by the `oriented` margin. a7a: the last tet over the plate gap has a
    //   0.064 lateral edge across a 0.006 gap; no flip or node move can bring it under 10, one
    //   midpoint does. Not a refinement pass: only an edge of a tet still bad after everything else.
    fn try_split_edge(&mut self, a: u32, b: u32) -> bool {
        let key = if a < b { [a, b] } else { [b, a] };
        if self.curve_edges.contains_key(&key) {
            self.refused(1601);
            return false;
        }
        let ring = self.tets_with(&[a, b]);
        if ring.is_empty() {
            return false;
        }
        let m = self.points[a as usize].add(self.points[b as usize]).scale(0.5);
        let before = ring.iter().map(|t| aspect_ratio(self.tet_points(self.tets[*t as usize]))).fold(0.0f64, f64::max);
        let id = self.points.len() as u32;
        let mut plans: Vec<(u32, [u32; 4], [u32; 4])> = Vec::new();
        let mut after = 0.0f64;
        for t in &ring {
            let tet = self.tets[*t as usize];
            let one = tet.map(|x| if x == b { id } else { x });
            let two = tet.map(|x| if x == a { id } else { x });
            for half in [one, two] {
                let p = half.map(|x| if x == id { m } else { self.points[x as usize] });
                let mut longest = 0.0f64;
                for i in 0..4 {
                    for j in (i + 1)..4 {
                        let d = p[j].sub(p[i]);
                        longest = longest.max(d.dot(d));
                    }
                }
                if orient3d(p[0], p[1], p[2], p[3]) <= longest * self.tol {
                    self.refused(1602);
                    return false;
                }
                after = after.max(aspect_ratio(p));
            }
            plans.push((*t, one, two));
        }
        let gate = ImproveOptions::default();
        let bad_before = ring.iter().filter(|t| self.bad(self.tets[**t as usize], &gate)).count();
        let bad_after = plans
            .iter()
            .flat_map(|(_, one, two)| [*one, *two])
            .filter(|h| {
                let p = h.map(|x| if x == id { m } else { self.points[x as usize] });
                aspect_ratio(p) >= gate.ar_target || min_dihedral_deg(p) < gate.min_dihedral_deg
            })
            .count();
        if after >= before || bad_after >= bad_before {
            self.refused(1603);
            return false;
        }
        // The new node: on every surface whose tagged face contains the edge, and on every box
        // plane both endpoints share.
        let records: Vec<usize> = self.node_faces[a as usize]
            .iter()
            .map(|f| *f as usize)
            .filter(|f| self.face_alive[*f] && self.faces[*f].contains(&b))
            .collect();
        let mut surfaces: BTreeSet<u32> = records.iter().map(|f| self.face_surface[*f]).collect();
        for s in self.surfaces[a as usize].intersection(&self.surfaces[b as usize]) {
            if *s >= BOX_BASE {
                surfaces.insert(*s);
            }
        }
        let source = if self.surfaces[a as usize].len() <= self.surfaces[b as usize].len() { a } else { b };
        self.points.push(m);
        self.node_tets.push(Vec::new());
        self.node_faces.push(Vec::new());
        self.surfaces.push(surfaces);
        self.curve_ids.push(BTreeSet::new());
        self.dirty.push(false);
        self.point_source.push(self.point_source[source as usize]);
        for (t, one, two) in plans {
            self.apply_replace(&[t], vec![one, two]);
        }
        for f in records {
            let old = self.faces[f];
            let one = old.map(|x| if x == b { id } else { x });
            let two = old.map(|x| if x == a { id } else { x });
            self.face_index.remove(&sorted3(old));
            for x in old {
                self.node_faces[x as usize].retain(|y| *y != f as u32);
            }
            self.faces[f] = one;
            self.face_index.insert(sorted3(one), f);
            for x in one {
                self.node_faces[x as usize].push(f as u32);
            }
            let g = self.faces.len();
            self.faces.push(two);
            self.face_alive.push(true);
            self.face_surface.push(self.face_surface[f]);
            self.face_origin.push(self.face_origin[f]);
            self.face_index.insert(sorted3(two), g);
            for x in two {
                self.node_faces[x as usize].push(g as u32);
            }
            for x in old {
                self.mark(x);
            }
        }
        self.mark(id);
        true
    }

    // 2-3: an untagged interior face shared by two tets of one material becomes three tets
    // around the segment joining the two apexes.
    fn try_flip23(&mut self, f: [u32; 3]) -> bool {
        match self.plan_flip23(f) {
            Some((pair, made)) => {
                self.apply_replace(&pair, made);
                true
            }
            None => false,
        }
    }

    // AI-FUNC-SUMMARY: `try_flip23` without applying; returns (the pair, the new tets) or None; side effects: none.
    fn plan_flip23(&self, f: [u32; 3]) -> Option<(Vec<u32>, Vec<[u32; 4]>)> {
        if self.face_index.contains_key(&sorted3(f)) {
            return None;
        }
        let pair = self.tets_with(&f);
        if pair.len() != 2 {
            return None;
        }
        let apex = |t: u32| self.tets[t as usize].iter().copied().find(|x| !f.contains(x));
        let (Some(d), Some(e)) = (apex(pair[0]), apex(pair[1])) else { return None };
        let [a, b, c] = f;
        let made = self.plan_replace(&pair, &[[a, b, d, e], [b, c, d, e], [c, a, d, e]])?;
        Some((pair, made))
    }

    // AI-FUNC-SUMMARY:
    // Purpose: The flip pass's search for one bad tet, without applying: 3-2 on its edges, then 2-3 on its faces (the fold `try_unfold` is not included - it runs for real first).
    // Inputs: the tet slot and the gate.
    // Returns: (the tets replaced, the new tets) of the first flip that passes, or None.
    // Side effects: None.
    fn plan_flip_tet(&self, t: u32, opts: &ImproveOptions) -> Option<(Vec<u32>, Vec<[u32; 4]>)> {
        if !self.alive[t as usize] {
            return None;
        }
        let tet = self.tets[t as usize];
        if !self.bad(tet, opts) {
            return None;
        }
        for (i, j) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
            if let Some(found) = self.plan_flip32(tet[i], tet[j]) {
                return Some(found);
            }
        }
        for slots in TET_FACES {
            if let Some(found) = self.plan_flip23([tet[slots[0]], tet[slots[1]], tet[slots[2]]]) {
                return Some(found);
            }
        }
        None
    }

    // AI-FUNC-SUMMARY:
    // Purpose: The collapse pass's search for one bad tet, without applying: its three shortest edges, each both ways.
    // Inputs: the tet slot and the gate.
    // Returns: the first collapse that passes, or None.
    // Side effects: None.
    fn plan_collapse_tet(&self, t: u32, opts: &ImproveOptions) -> Option<CollapsePlan> {
        if !self.alive[t as usize] {
            return None;
        }
        let tet = self.tets[t as usize];
        if !self.bad(tet, opts) {
            return None;
        }
        for (_, x, y) in shortest_edges(self, tet).into_iter().take(3) {
            for (u, v) in [(x, y), (y, x)] {
                if let Some(plan) = self.plan_collapse(u, v) {
                    return Some(plan);
                }
            }
        }
        None
    }

    // Try to collapse u onto v; apply it and return true when every check passes.
    // AI-FUNC-SUMMARY:
    // Purpose: approximate mode - contract edge (u, v) to its midpoint: v moves to the midpoint, then
    //   u collapses onto it. Collapsing onto an endpoint can invert a neighbour that the midpoint
    //   does not (a8_r: both directions of a 4.2e-4 curve edge refused, 304 and 343).
    // Inputs: the edge.
    // Returns: true when applied.
    // Side effects: moves v and collapses u; on refusal v is restored exactly.
    // Notes: v's move keeps every tet around it positive by the `oriented` margin and every tagged
    //   face it drags within eps of where it was (`drag_within_eps` from v's side); the collapse runs
    //   every usual check.
    fn try_midpoint_collapse(&mut self, u: u32, v: u32) -> bool {
        // Exact mode: interior edges only (neither end on a surface or curve), so no geometry moves.
        if self.approx.is_none()
            && (!self.surfaces[u as usize].is_empty() || !self.surfaces[v as usize].is_empty() || !self.curve_ids[u as usize].is_empty() || !self.curve_ids[v as usize].is_empty())
        {
            return false;
        }
        // The midpoint must keep v's own constraints: u on every surface and curve v is on (so a
        // box plane or flat face both share holds it), and a curve through v runs along (u, v).
        let key = if u < v { [u, v] } else { [v, u] };
        if !self.surfaces[v as usize].is_subset(&self.surfaces[u as usize])
            || !self.curve_ids[v as usize].is_subset(&self.curve_ids[u as usize])
            || (!self.curve_ids[v as usize].is_empty() && !self.curve_edges.contains_key(&key))
        {
            self.refused(1700);
            return false;
        }
        let old = self.points[v as usize];
        let mid = old.add(self.points[u as usize]).scale(0.5);
        // v's own move: valid tets, none of v's tets that the collapse will not re-check (those
        // without u) worse than the worst of the two stars now, and a small surface change.
        let star_worst = self.node_tets[u as usize]
            .iter()
            .chain(self.node_tets[v as usize].iter())
            .filter(|t| self.alive[**t as usize])
            .map(|t| aspect_ratio(self.tet_points(self.tets[*t as usize])))
            .fold(0.0f64, f64::max);
        for t in self.node_tets[v as usize].iter().copied().filter(|t| self.alive[*t as usize]).collect::<Vec<u32>>() {
            let tet = self.tets[t as usize];
            let p = tet.map(|x| if x == v { mid } else { self.points[x as usize] });
            if !tet.contains(&u) && aspect_ratio(p) >= star_worst {
                self.refused(1704);
                return false;
            }
            let mut longest = 0.0f64;
            for i in 0..4 {
                for j in (i + 1)..4 {
                    let d = p[j].sub(p[i]);
                    longest = longest.max(d.dot(d));
                }
            }
            if orient3d(p[0], p[1], p[2], p[3]) <= longest * self.tol {
                self.refused(1701);
                return false;
            }
        }
        let eps = 10.0 * self.weld;
        for f in if self.approx.is_some() { self.node_faces[v as usize].clone() } else { Vec::new() } {
            let f = f as usize;
            if !self.face_alive[f] {
                continue;
            }
            let s = self.face_surface[f];
            let before = self.faces[f].map(|x| self.points[x as usize]);
            let after = self.faces[f].map(|x| if x == v { mid } else { self.points[x as usize] });
            match (self.face_deviation(s, before), self.face_deviation(s, after)) {
                (Some(a), Some(b)) if b <= a + eps => {}
                _ => {
                    self.refused(1702);
                    return false;
                }
            }
        }
        self.points[v as usize] = mid;
        // The collapse is judged against the stars as they were, not against v's moved position.
        let plan = self.plan_collapse(u, v).filter(|plan| {
            plan.new_tets.iter().all(|n| aspect_ratio(self.tet_points(*n)) < star_worst)
        });
        match plan {
            Some(plan) => {
                self.apply_smooth(v, mid);
                self.apply_collapse(plan);
                true
            }
            None => {
                self.points[v as usize] = old;
                self.refused(1703);
                false
            }
        }
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Slide a node of a straight curve along that curve, to the position between its two
    //   curve neighbours that most lowers the worst aspect ratio of its star.
    // Inputs: the node.
    // Returns: true when moved.
    // Side effects: moves the node (`apply_smooth`) and marks its neighbourhood dirty.
    // Notes: The node and both curve neighbours are collinear within `tol` (`constraint_planes`),
    //   and the node stays strictly between them, so the curve's shape does not change. Every tagged
    //   face the node drags stays within eps of where it was (approximate mode) or keeps the curve
    //   in its plane (exact mode). The mean step rarely helps such a node: beside a point where a
    //   curve meets a crease at a shallow angle (a3: the sphere crossing a cube edge) the node sits
    //   one short step from the point and every tet with its base on the crease's face is flat.
    fn try_curve_slide(&mut self, u: u32) -> bool {
        if self.curve_ids[u as usize].is_empty() || self.constraint_planes(u).is_none() {
            return false;
        }
        let ends: Vec<u32> = self.curve_edges.keys().filter(|e| e.contains(&u)).map(|e| if e[0] == u { e[1] } else { e[0] }).collect();
        if ends.len() != 2 {
            return false;
        }
        let origin = self.points[u as usize];
        let star: Vec<u32> = self.node_tets[u as usize].iter().copied().filter(|t| self.alive[*t as usize]).collect();
        let worst_at = |mesh: &Mesh, q: Vec3| -> Option<f64> {
            let mut worst = 0.0f64;
            for t in &star {
                let p = mesh.tets[*t as usize].map(|n| if n == u { q } else { mesh.points[n as usize] });
                let mut longest = 0.0f64;
                for a in 0..4 {
                    for b in (a + 1)..4 {
                        let d = p[b].sub(p[a]);
                        longest = longest.max(d.dot(d));
                    }
                }
                if orient3d(p[0], p[1], p[2], p[3]) <= longest * mesh.tol {
                    return None;
                }
                worst = worst.max(aspect_ratio(p));
            }
            Some(worst)
        };
        let Some(before) = worst_at(self, origin) else { return false };
        let dir = self.points[ends[1] as usize].sub(self.points[ends[0] as usize]);
        let dl = dir.dot(dir).sqrt();
        if dl <= 0.0 {
            return false;
        }
        let dir = dir.scale(1.0 / dl);
        let eps = 10.0 * self.weld;
        let faces_ok = |mesh: &Mesh, q: Vec3| -> bool {
            mesh.node_faces[u as usize].iter().all(|f| {
                let f = *f as usize;
                if !mesh.face_alive[f] {
                    return true;
                }
                let before = mesh.faces[f].map(|x| mesh.points[x as usize]);
                if mesh.approx.is_some() {
                    let s = mesh.face_surface[f];
                    let after = mesh.faces[f].map(|x| if x == u { q } else { mesh.points[x as usize] });
                    matches!((mesh.face_deviation(s, before), mesh.face_deviation(s, after)), (Some(a), Some(b)) if b <= a + eps)
                } else {
                    let n = before[1].sub(before[0]).cross(before[2].sub(before[0]));
                    let l = n.dot(n).sqrt();
                    l > 0.0 && (n.dot(dir) / l).abs() <= 1e-9
                }
            })
        };
        let mut best: Option<(f64, Vec3)> = None;
        for end in &ends {
            let to = self.points[*end as usize].sub(origin);
            for k in 1..8 {
                let q = origin.add(to.scale(k as f64 / 8.0));
                if let Some(w) = worst_at(self, q) {
                    if w < before * (1.0 - 1e-12) && best.is_none_or(|(b, _)| w < b) && faces_ok(self, q) {
                        best = Some((w, q));
                    }
                }
            }
        }
        match best {
            Some((_, q)) => {
                self.apply_smooth(u, q);
                true
            }
            None => false,
        }
    }

    fn try_collapse(&mut self, u: u32, v: u32) -> bool {
        match self.plan_collapse(u, v) {
            Some(plan) => {
                self.apply_collapse(plan);
                true
            }
            None => false,
        }
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Every check of collapsing `u` onto `v`, without applying it.
    // Inputs: the two nodes.
    // Returns: the plan `apply_collapse` carries out, or None.
    // Side effects: counts the refusal under `RUSTMSPT_S9_DIAG`.
    // Notes: Reads the stars and tagged faces of `u` and `v`, the curve edges at `u` and the
    //   positions of their neighbours - exactly what an applied move marks dirty at those nodes,
    //   which is what makes a plan computed before a batch reusable at a clean candidate.
    fn plan_collapse(&self, u: u32, v: u32) -> Option<CollapsePlan> {
        if !self.allowed(u, v) {
            { self.refused(268); return None; }
        }
        let star: Vec<u32> = self.node_tets[u as usize]
            .iter()
            .copied()
            .filter(|t| self.alive[*t as usize])
            .collect();
        let (gone, keep): (Vec<u32>, Vec<u32>) =
            star.iter().partition(|t| self.tets[**t as usize].contains(&v));
        if gone.is_empty() {
            { self.refused(278); return None; }
        }
        // No curve node may lose the last tet of a label: `[V9]` asks every node on a curve for the
        // components meeting there, and a collapse that removes the only tet of one around such a
        // node takes that component away from it (a9, once weld-scale merges were allowed).
        for t in &gone {
            for w in self.tets[*t as usize] {
                if w == u || w == v || self.curve_ids[w as usize].is_empty() {
                    continue;
                }
                let around: Vec<u32> = self.node_tets[w as usize].iter().copied().filter(|x| self.alive[*x as usize]).collect();
                let before: BTreeSet<(i32, i32)> = around.iter().map(|x| self.material[*x as usize]).collect();
                let after: BTreeSet<(i32, i32)> = around.iter().filter(|x| !gone.contains(x)).map(|x| self.material[*x as usize]).collect();
                if before != after {
                    { self.refused(279); return None; }
                }
            }
        }
        let old_worst = star
            .iter()
            .map(|t| aspect_ratio(self.tet_points(self.tets[*t as usize])))
            .fold(0.0f64, f64::max);
        let mut new_tets: Vec<[u32; 4]> = Vec::with_capacity(keep.len());
        let mut new_worst = 0.0f64;
        for t in &keep {
            let mut n = self.tets[*t as usize];
            for x in &mut n {
                if *x == u {
                    *x = v;
                }
            }
            let p = self.tet_points(n);
            let mut longest = 0.0f64;
            for a in 0..4 {
                for b in (a + 1)..4 {
                    let d = p[b].sub(p[a]);
                    longest = longest.max(d.dot(d));
                }
            }
            // Positive, and by more than a node moving within `tol` could undo (the written file
            // is denormalised, so a tet a few ULP from flat comes out inverted).
            if orient3d(p[0], p[1], p[2], p[3]) <= longest * self.tol {
                { self.refused(304); return None; }
            }
            new_worst = new_worst.max(aspect_ratio(p));
            new_tets.push(n);
        }
        if new_worst >= old_worst {
            { self.refused(310); return None; }
        }
        // No duplicate tet, no face on three tets, and every face through v that separates two
        // materials (or partitions) is a tagged face after the collapse - and vice versa.
        let star_set: BTreeSet<u32> = star.iter().copied().collect();
        let around_v: Vec<u32> = self.node_tets[v as usize]
            .iter()
            .copied()
            .filter(|t| self.alive[*t as usize] && !star_set.contains(t))
            .collect();
        let existing: BTreeSet<[u32; 4]> = around_v.iter().map(|t| sorted4(self.tets[*t as usize])).collect();
        if new_tets.iter().any(|n| existing.contains(&sorted4(*n))) {
            { self.refused(322); return None; }
        }
        // Tagged faces after the collapse: u's faces remapped, those carrying both u and v gone.
        let mut tagged_after: BTreeSet<[u32; 3]> = BTreeSet::new();
        let mut remapped_faces: Vec<(usize, [u32; 3])> = Vec::new();
        for f in &self.node_faces[u as usize] {
            let f = *f as usize;
            if !self.face_alive[f] {
                continue;
            }
            if self.faces[f].contains(&v) {
                remapped_faces.push((f, [u32::MAX; 3]));
                continue;
            }
            let g = self.faces[f].map(|x| if x == u { v } else { x });
            // Not flipped or flattened: the remapped face keeps its normal's direction.
            let [a, b, c] = self.faces[f].map(|n| self.points[n as usize]);
            let [a2, b2, c2] = g.map(|n| self.points[n as usize]);
            let n1 = b.sub(a).cross(c.sub(a));
            let n2 = b2.sub(a2).cross(c2.sub(a2));
            if n1.dot(n2) <= 0.0 || n2.dot(n2).sqrt() <= self.tol * self.tol {
                { self.refused(343); return None; }
            }
            if self.smooth_at_without(u, self.face_surface[f], v)
                && !self.face_within(self.face_surface[f], [a2, b2, c2])
            {
                return None;
            }
            if let Some(existing) = self.face_index.get(&sorted3(g)) {
                // The remapped face is already a record of the same surface: the surface was
                // carried twice here, across a flat tet the collapse removes (a11's sheet folds),
                // so the two records become one. Any other coincidence is refused, and the owner
                // checks below still require the merged face to have one tet on each side.
                if self.face_surface[*existing] != self.face_surface[f] {
                    { self.refused(346); return None; }
                }
                tagged_after.insert(sorted3(g));
                remapped_faces.push((f, [u32::MAX; 3]));
                continue;
            }
            tagged_after.insert(sorted3(g));
            remapped_faces.push((f, g));
        }
        for f in &self.node_faces[v as usize] {
            let f = *f as usize;
            if self.face_alive[f] && !self.faces[f].contains(&u) {
                tagged_after.insert(sorted3(self.faces[f]));
            }
        }
        let mut owners: BTreeMap<[u32; 3], Vec<(i32, i32, f64)>> = BTreeMap::new();
        let note = |tet: [u32; 4], material: (i32, i32), owners: &mut BTreeMap<[u32; 3], Vec<(i32, i32, f64)>>| {
            for slots in TET_FACES {
                let face = [tet[slots[0]], tet[slots[1]], tet[slots[2]]];
                if !face.contains(&v) {
                    continue;
                }
                let apex = tet.iter().copied().find(|x| !face.contains(x)).unwrap_or(v);
                let key = sorted3(face);
                let [a, b, c] = key.map(|n| self.points[n as usize]);
                let side = orient3d(a, b, c, self.points[apex as usize]);
                owners.entry(key).or_default().push((material.0, material.1, side));
            }
        };
        for (t, n) in keep.iter().zip(new_tets.iter()) {
            note(*n, self.material[*t as usize], &mut owners);
        }
        for t in &around_v {
            note(self.tets[*t as usize], self.material[*t as usize], &mut owners);
        }
        for (face, list) in &owners {
            if list.len() > 2 {
                { self.refused(379); return None; }
            }
            if list.len() == 2 {
                if list[0].2 * list[1].2 >= 0.0 {
                    { self.refused(383); return None; }
                }
                let differs = list[0].0 != list[1].0 || list[0].1 != list[1].1;
                if differs != tagged_after.contains(face) {
                    { self.refused(387); return None; }
                }
            } else {
                // One owner: the face is on the mesh boundary, which is the domain box; a tagged
                // face there would be half an interface.
                if tagged_after.contains(face) {
                    { self.refused(393); return None; }
                }
                let on_box = (0..3).any(|k| {
                    let c = |n: u32| {
                        let p = self.points[n as usize];
                        [p.x, p.y, p.z][k]
                    };
                    (c(face[0]) - c(face[1])).abs() <= self.tol && (c(face[0]) - c(face[2])).abs() <= self.tol
                });
                if !on_box {
                    { self.refused(403); return None; }
                }
            }
        }
        Some(CollapsePlan { u, v, gone, keep, new_tets, remapped_faces })
    }

    // AI-FUNC-SUMMARY: Carry out a `plan_collapse` result; returns true; side effects: kills, rewrites and re-stars tets, moves tagged faces and curve edges onto `v`, marks every node whose evaluation the change affects dirty.
    fn apply_collapse(&mut self, plan: CollapsePlan) -> bool {
        let CollapsePlan { u, v, gone, keep, new_tets, remapped_faces } = plan;
        for t in gone.iter().chain(keep.iter()) {
            for x in self.tets[*t as usize] {
                self.mark(x);
            }
        }
        for (f, g) in &remapped_faces {
            for x in self.faces[*f] {
                self.mark(x);
            }
            if g[0] != u32::MAX {
                for x in g {
                    self.mark(*x);
                }
            }
        }
        if !self.curve_ids[u as usize].is_empty() {
            for (e, _) in self.curve_edges.iter().filter(|(e, _)| e.contains(&u)).map(|(e, c)| (*e, *c)).collect::<Vec<_>>() {
                self.mark(e[0]);
                self.mark(e[1]);
            }
        }
        self.mark(u);
        self.mark(v);
        for t in &gone {
            self.alive[*t as usize] = false;
        }
        for (t, n) in keep.iter().zip(new_tets.iter()) {
            self.tets[*t as usize] = *n;
            self.stale(*t);
            self.node_tets[v as usize].push(*t);
        }
        self.node_tets[u as usize].clear();
        for (f, g) in remapped_faces {
            self.face_index.remove(&sorted3(self.faces[f]));
            if g[0] == u32::MAX {
                self.face_alive[f] = false;
                continue;
            }
            self.faces[f] = g;
            self.face_index.insert(sorted3(g), f);
            self.node_faces[v as usize].push(f as u32);
        }
        self.node_faces[u as usize].clear();
        // A weld-scale merge carries u's surfaces over to v (a no-op for an ordinary collapse,
        // where `allowed` required them to be v's already; a weld merge never has a curve at u).
        let us = self.surfaces[u as usize].clone();
        self.surfaces[v as usize].extend(us);
        // A chain collapse hands v the ids of u's other segment (a no-op otherwise).
        let uc = self.curve_ids[u as usize].clone();
        self.curve_ids[v as usize].extend(uc);
        if !self.curve_ids[u as usize].is_empty() {
            let edges: Vec<([u32; 2], i32)> = self
                .curve_edges
                .iter()
                .filter(|(e, _)| e.contains(&u))
                .map(|(e, c)| (*e, *c))
                .collect();
            for (e, c) in edges {
                self.curve_edges.remove(&e);
                let other = if e[0] == u { e[1] } else { e[0] };
                if other != v {
                    let key = if other < v { [other, v] } else { [v, other] };
                    self.curve_edges.insert(key, c);
                }
            }
            for poly in &mut self.curves {
                for x in poly.iter_mut() {
                    if *x == u {
                        *x = v;
                    }
                }
                poly.dedup();
            }
        }
        true
    }
}

// AI-FUNC-SUMMARY:
// Purpose: S9 - collapse short edges of bad tets in a stage-8/11 contract document wherever doing so
//   moves no geometry and strictly improves the worst aspect ratio around the collapsed node.
// Inputs: the document (tets first, then tagged faces and curve cells, as `cut_to_doc` writes it)
//   and the quality target.
// Returns: ImproveStats.
// Side effects: rewrites the document's points, cells, per-point and per-cell arrays and the
//   face-tag tables (side elements recomputed from the geometry; orientations carried, since a
//   collapse never flips a face).
// Notes: The serial search in a deterministic order (bad tets by worst aspect ratio, ties by index;
//   edges by length, ties by node ids), each pass's moves evaluated in parallel beforehand and
//   reused wherever no earlier move of the pass touched the candidate's nodes - byte-identical to
//   evaluating them one by one. Nodes on curved surfaces never move (their faces are not coplanar);
//   letting them slide within a tolerance is M-4.5b's optional approximate mode.
pub fn improve_doc(doc: &mut VtuDoc, opts: &ImproveOptions) -> ImproveStats {
    improve_doc_with(doc, opts, None)
}

/// Approximate mode's inputs: the tolerance (world units), the feature angle, and each
/// component's input triangles in the document's frame.
pub struct ApproximateInputs<'a> {
    pub tolerance: f64,
    pub feature_angle_deg: f64,
    pub components: &'a [(i32, Vec<[Vec3; 3]>)],
}


// AI-FUNC-SUMMARY:
// Purpose: `improve_doc`, optionally in approximate mode (plan M-4.5b): smooth surface nodes may
//   also move, each face they touch held within the tolerance of the input surface.
// Inputs: the document, the target, and the approximate-mode inputs or None for exact.
// Returns: ImproveStats.
// Side effects: as `improve_doc`.
pub fn improve_doc_with(doc: &mut VtuDoc, opts: &ImproveOptions, approximate: Option<ApproximateInputs>) -> ImproveStats {
    let mut stats = ImproveStats::default();
    let timing = std::env::var_os("RUSTMSPT_TIME_STAGES").is_some();
    let mut clock = std::time::Instant::now();
    let mut lap = |label: &str| {
        if timing {
            println!("[S9-TIME] {} {:?}", label, clock.elapsed());
        }
        clock = std::time::Instant::now();
    };
    let cells = doc.num_cells();
    let region = i32_cells(doc, "region_key").unwrap_or_else(|| vec![0; cells]);
    let partition = i32_cells(doc, "partition_id").unwrap_or_else(|| vec![0; cells]);
    let face_key = i32_cells(doc, "face_tag_key").unwrap_or_else(|| vec![-1; cells]);
    let curve_id = i32_cells(doc, "curve_id").unwrap_or_else(|| vec![-1; cells]);
    let tag_offsets = field(doc, "FaceTagOffsets").map(as_i64).unwrap_or_default();
    let tag_components = field(doc, "FaceTagComponents").map(as_i64).unwrap_or_default();
    let tag_kind = field(doc, "FaceTagKind").map(as_i64).unwrap_or_default();

    let n = doc.points.len();
    let lo = doc.points.iter().fold(Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY), |m, p| {
        Vec3::new(m.x.min(p.x), m.y.min(p.y), m.z.min(p.z))
    });
    let hi = doc.points.iter().fold(Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY), |m, p| {
        Vec3::new(m.x.max(p.x), m.y.max(p.y), m.z.max(p.z))
    });
    let diag = hi.sub(lo).dot(hi.sub(lo)).sqrt().max(f64::MIN_POSITIVE);
    let mut mesh = Mesh {
        points: doc.points.clone(),
        tets: Vec::new(),
        alive: Vec::new(),
        material: Vec::new(),
        source: Vec::new(),
        node_tets: vec![Vec::new(); n],
        faces: Vec::new(),
        face_alive: Vec::new(),
        face_index: BTreeMap::new(),
        node_faces: vec![Vec::new(); n],
        face_surface: Vec::new(),
        curves: Vec::new(),
        surfaces: vec![BTreeSet::new(); n],
        curve_ids: vec![BTreeSet::new(); n],
        curve_edges: BTreeMap::new(),
        tol: 1.0e-9 * diag,
        weld: opts.weld.max(1.0e-9 * diag),
        refusals: std::sync::Mutex::new(BTreeMap::new()),
        diag: std::env::var_os("RUSTMSPT_S9_DIAG").is_some(),
        dirty: vec![false; n],
        dirty_list: Vec::new(),
        approx: None,
        quality: Vec::new(),
        fresh: Vec::new(),
        point_source: (0..n).collect(),
        face_origin: Vec::new(),
    };
    let mut tet_cell: Vec<usize> = Vec::new();
    let mut face_cell: Vec<usize> = Vec::new();
    let mut curve_cell: Vec<usize> = Vec::new();
    let mut surface_ids: BTreeMap<(Vec<i64>, i64), u32> = BTreeMap::new();
    for c in 0..cells {
        let nodes: Vec<u32> = doc.cell(c).iter().map(|x| *x as u32).collect();
        match doc.types[c] {
            VTK_TETRA if nodes.len() == 4 => {
                let t = [nodes[0], nodes[1], nodes[2], nodes[3]];
                let index = mesh.tets.len() as u32;
                for x in t {
                    mesh.node_tets[x as usize].push(index);
                }
                mesh.tets.push(t);
                mesh.alive.push(true);
                mesh.material.push((region[c], partition[c]));
                mesh.source.push(c);
                tet_cell.push(c);
            }
            VTK_TRIANGLE if nodes.len() == 3 => {
                let f = [nodes[0], nodes[1], nodes[2]];
                let key = face_key[c];
                let identity = if key >= 0 && (key as usize) < tag_offsets.len() {
                    let start = if key == 0 { 0 } else { tag_offsets[key as usize - 1] as usize };
                    let end = tag_offsets[key as usize] as usize;
                    let mut comps: Vec<i64> = tag_components[start..end].to_vec();
                    comps.sort_unstable();
                    (comps, tag_kind.get(key as usize).copied().unwrap_or(0))
                } else {
                    (Vec::new(), -1)
                };
                let next = surface_ids.len() as u32;
                let s = *surface_ids.entry(identity).or_insert(next);
                let index = mesh.faces.len();
                for x in f {
                    mesh.node_faces[x as usize].push(index as u32);
                    mesh.surfaces[x as usize].insert(s);
                }
                mesh.face_index.insert(sorted3(f), index);
                mesh.faces.push(f);
                mesh.face_alive.push(true);
                mesh.face_surface.push(s);
                mesh.face_origin.push(index);
                face_cell.push(c);
            }
            VTK_LINE | VTK_POLY_LINE => {
                let id = curve_id[c];
                for w in nodes.windows(2) {
                    let key = if w[0] < w[1] { [w[0], w[1]] } else { [w[1], w[0]] };
                    mesh.curve_edges.insert(key, id);
                }
                for x in &nodes {
                    mesh.curve_ids[*x as usize].insert(id);
                }
                mesh.curves.push(nodes);
                curve_cell.push(c);
            }
            _ => {}
        }
    }
    lap("read");
    // A material boundary the document did not tag (a3r: 1,193 faces where a lower-priority surface
    // ends inside a higher one) is geometry all the same: it joins the classification as a virtual
    // face, so its nodes obey the same plane rules and the "tagged" check sees it. Virtual faces
    // are never written back - `rebuild` walks the document's own face cells only.
    {
        // Every (face, tet) pair, sorted: the same faces in the same order, with each face's
        // tets ascending, as a map built by one serial scan would give.
        let mut pairs: Vec<([u32; 3], usize)> = mesh
            .tets
            .par_iter()
            .enumerate()
            .flat_map_iter(|(i, t)| TET_FACES.iter().map(move |slots| (sorted3([t[slots[0]], t[slots[1]], t[slots[2]]]), i)))
            .collect();
        pairs.par_sort_unstable();
        let mut start = 0usize;
        while start < pairs.len() {
            let face = pairs[start].0;
            let mut end = start + 1;
            while end < pairs.len() && pairs[end].0 == face {
                end += 1;
            }
            let list: Vec<usize> = pairs[start..end].iter().map(|p| p.1).collect();
            start = end;
            if list.len() != 2 || mesh.material[list[0]] == mesh.material[list[1]] || mesh.face_index.contains_key(&face) {
                continue;
            }
            let (m0, m1) = (mesh.material[list[0]], mesh.material[list[1]]);
            let pair = if m0 <= m1 { (m0, m1) } else { (m1, m0) };
            let identity = (vec![-1 - pair.0 .0 as i64, -1 - pair.1 .0 as i64, pair.0 .1 as i64, pair.1 .1 as i64], -2i64);
            let next = surface_ids.len() as u32;
            let s = *surface_ids.entry(identity).or_insert(next);
            let index = mesh.faces.len();
            for x in face {
                mesh.node_faces[x as usize].push(index as u32);
                mesh.surfaces[x as usize].insert(s);
            }
            mesh.face_index.insert(face, index);
            mesh.faces.push(face);
            mesh.face_alive.push(true);
            mesh.face_surface.push(s);
            mesh.face_origin.push(usize::MAX);
        }
    }
    lap("untagged-boundaries");
    for (i, p) in mesh.points.iter().enumerate() {
        for (k, (l, h)) in [(lo.x, hi.x), (lo.y, hi.y), (lo.z, hi.z)].iter().enumerate() {
            let c = [p.x, p.y, p.z][k];
            if (c - l).abs() <= mesh.tol {
                mesh.surfaces[i].insert(BOX_BASE + 2 * k as u32);
            }
            if (c - h).abs() <= mesh.tol {
                mesh.surfaces[i].insert(BOX_BASE + 2 * k as u32 + 1);
            }
        }
    }

    if let Some(inputs) = approximate {
        let mut by_surface: BTreeMap<u32, InputSurface> = BTreeMap::new();
        for ((comps, kind), id) in &surface_ids {
            // A sheet's or a solid's own surface; box caps (kind 2) stay exact.
            if *kind == 2 || *kind == -2 || comps.is_empty() {
                continue;
            }
            let tris: Vec<[Vec3; 3]> = inputs
                .components
                .iter()
                .filter(|(x, _)| comps.contains(&(*x as i64)))
                .flat_map(|(_, t)| t.iter().copied())
                .collect();
            if !tris.is_empty() {
                by_surface.insert(*id, InputSurface::new(tris, inputs.tolerance));
            }
        }
        mesh.approx = Some(Approx {
            tol: inputs.tolerance,
            feature_cos: inputs.feature_angle_deg.to_radians().cos(),
            by_surface,
        });
    }
    // A maximum is an element of the input, so it does not depend on the order it is taken in.
    let count_bad = |mesh: &mut Mesh| -> (usize, f64) {
        let bad = mesh.bad_list(opts).len();
        (bad, mesh.worst_ar())
    };
    stats.tets_before = mesh.tets.len();
    (stats.bad_before, stats.worst_ar_before) = count_bad(&mut mesh);
    lap("setup");
    let mut move_time = [std::time::Duration::ZERO; 5];
    let mut move_count = [[0usize; 2]; 5];
    macro_rules! timed {
        ($slot:expr, $call:expr) => {{
            let started = std::time::Instant::now();
            let ok = $call;
            move_time[$slot] += started.elapsed();
            move_count[$slot][0] += 1;
            move_count[$slot][1] += usize::from(ok);
            ok
        }};
    }
    // Each pass evaluates every candidate's move in parallel against the mesh as it stands, then
    // walks the candidates in the serial order: a candidate none of whose nodes an earlier move
    // in the walk has touched takes its precomputed answer, any other is re-evaluated on the spot.
    // That is exactly the serial search, so the result does not depend on the thread count
    // (R-P2). Under `RUSTMSPT_S9_DIAG` every move is evaluated serially, so its refusal counts
    // are the serial search's.
    let speculate = !mesh.diag;
    // The final rounds add nodes and change connectivity the passes never saw: run the whole
    // sequence twice, the second time only if the first round of final moves changed anything.
    let mut last_final = usize::MAX;
    for _outer in 0..2 {
    if last_final == 0 {
        break;
    }
    for _ in 0..opts.max_passes {
        let mut order: Vec<(f64, u32)> = mesh.bad_list(opts);
        order.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        let mut done = 0usize;
        let mut planned: Vec<Option<CollapsePlan>> = Vec::new();
        let (mut chunk_start, mut chunk_end) = (0usize, 0usize);
        for k in 0..order.len() {
            let t = order[k].1;
            if speculate && k >= chunk_end {
                (chunk_start, chunk_end) = (k, (k + SPECULATION_CHUNK).min(order.len()));
                mesh.clear_dirty();
                let shared = &mesh;
                planned = order[chunk_start..chunk_end].par_iter().map(|(_, t)| shared.plan_collapse_tet(*t, opts)).collect();
            }
            if !mesh.alive[t as usize] {
                continue;
            }
            let tet = mesh.tets[t as usize];
            if speculate && mesh.clean(tet) {
                if let Some(plan) = planned[k - chunk_start].take() {
                    mesh.apply_collapse(plan);
                    move_count[0][1] += 1;
                    done += 1;
                }
                continue;
            }
            if !mesh.bad(tet, opts) {
                continue;
            }
            let edges = shortest_edges(&mesh, tet);
            'edge: for (_, x, y) in edges.into_iter().take(3) {
                for (u, v) in [(x, y), (y, x)] {
                    if timed!(0, mesh.try_collapse(u, v)) {
                        done += 1;
                        break 'edge;
                    }
                }
            }
        }
        lap("collapse-walk");
        // Then flip around what is still bad: 3-2 on its edges, 2-3 on its faces.
        let mut flipped = 0usize;
        let bad_now: Vec<u32> =
            mesh.bad_list(opts).into_iter().map(|(_, t)| t).collect();
        let mut planned: Vec<Option<(Vec<u32>, Vec<[u32; 4]>)>> = Vec::new();
        let (mut chunk_start, mut chunk_end) = (0usize, 0usize);
        for k in 0..bad_now.len() {
            let t = bad_now[k];
            if speculate && k >= chunk_end {
                (chunk_start, chunk_end) = (k, (k + SPECULATION_CHUNK).min(bad_now.len()));
                mesh.clear_dirty();
                let shared = &mesh;
                planned = bad_now[chunk_start..chunk_end].par_iter().map(|t| shared.plan_flip_tet(*t, opts)).collect();
            }
            if !mesh.alive[t as usize] {
                continue;
            }
            let tet = mesh.tets[t as usize];
            if !mesh.bad(tet, opts) {
                continue;
            }
            let mut done_here = timed!(1, mesh.try_unfold(t, mesh.tol));
            if !done_here && speculate && mesh.clean(tet) {
                if let Some((old, made)) = planned[k - chunk_start].take() {
                    mesh.apply_replace(&old, made);
                    move_count[2][1] += 1;
                    done_here = true;
                }
                flipped += usize::from(done_here);
                continue;
            }
            for (i, j) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
                if done_here {
                    break;
                }
                if timed!(2, mesh.try_flip32(tet[i], tet[j])) {
                    done_here = true;
                    break;
                }
            }
            if !done_here {
                for slots in TET_FACES {
                    if timed!(3, mesh.try_flip23([tet[slots[0]], tet[slots[1]], tet[slots[2]]])) {
                        done_here = true;
                        break;
                    }
                }
            }
            flipped += usize::from(done_here);
        }
        stats.flips += flipped;
        lap("collapse+flip");
        // Then smooth the nodes of whatever is still bad, in node order.
        let mut nodes: BTreeSet<u32> = BTreeSet::new();
        for (_, t) in mesh.bad_list(opts) {
            nodes.extend(mesh.tets[t as usize].iter().copied());
        }
        let mut moved = 0usize;
        let nodes: Vec<u32> = nodes.into_iter().collect();
        let mut planned: Vec<Option<Vec3>> = Vec::new();
        let (mut chunk_start, mut chunk_end) = (0usize, 0usize);
        for k in 0..nodes.len() {
            let u = nodes[k];
            if speculate && k >= chunk_end {
                (chunk_start, chunk_end) = (k, (k + SPECULATION_CHUNK).min(nodes.len()));
                mesh.clear_dirty();
                let shared = &mesh;
                planned = nodes[chunk_start..chunk_end].par_iter().map(|u| shared.plan_smooth(*u)).collect();
            }
            if speculate && !mesh.dirty[u as usize] {
                if let Some(q) = planned[k - chunk_start].take() {
                    mesh.apply_smooth(u, q);
                    move_count[4][1] += 1;
                    moved += 1;
                }
                continue;
            }
            moved += usize::from(timed!(4, mesh.try_smooth(u)));
        }
        lap("smooth");
        stats.passes += 1;
        stats.collapses += done;
        stats.smoothed += moved;
        if done == 0 && moved == 0 && flipped == 0 {
            break;
        }
    }
    if timing {
        for (name, (time, count)) in ["collapse", "unfold", "flip32", "flip23", "smooth"]
            .iter()
            .zip(move_time.iter().zip(move_count.iter()))
        {
            println!("[S9-TIME] move {name}: {time:?} over {} attempt(s), {} taken", count[0], count[1]);
        }
    }
    (stats.bad_after, stats.worst_ar_after) = count_bad(&mut mesh);
    if std::env::var_os("RUSTMSPT_S9_DIAG").is_some() {
        if let Some(approx) = &mesh.approx {
            let smooth = (0..mesh.points.len() as u32)
                .filter(|u| mesh.surfaces[*u as usize].iter().any(|s| mesh.smooth_at(*u, *s)))
                .count();
            println!(
                "[S9-DIAG] approximate: {} surface(s) indexed of {}, {} node(s) smooth, tol {:.3e}",
                approx.by_surface.len(),
                surface_ids.len(),
                smooth,
                approx.tol
            );
        }
        println!("[S9-DIAG] refusals by improve.rs line: {:?}", mesh.refusals.lock().map(|m| m.clone()).unwrap_or_default());
        // `RUSTMSPT_S9_PROBE=x,y,z;x,y,z` (diagnostic, written-file coordinates): which check
        // refuses collapsing the node nearest the first point onto the one nearest the second.
        if let Some(probe) = std::env::var("RUSTMSPT_S9_PROBE").ok() {
            let nearest = |q: &str| {
                let c: Vec<f64> = q.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                if c.len() != 3 {
                    return None;
                }
                let q = Vec3::new(c[0], c[1], c[2]);
                (0..mesh.points.len() as u32)
                    .filter(|n| !mesh.node_tets[*n as usize].is_empty())
                    .min_by(|a, b| {
                        let (da, db) = (mesh.points[*a as usize].sub(q), mesh.points[*b as usize].sub(q));
                        da.dot(da).total_cmp(&db.dot(db))
                    })
            };
            let ids: Vec<u32> = probe.split(';').filter_map(nearest).collect();
            if let [u, v] = ids[..] {
                for (x, y) in [(u, v), (v, u)] {
                    let before = mesh.refusals.lock().map(|m| m.clone()).unwrap_or_default();
                    let ok = mesh.plan_collapse(x, y).is_some();
                    let after = mesh.refusals.lock().map(|m| m.clone()).unwrap_or_default();
                    let new: Vec<_> = after.iter().filter(|(k, n)| before.get(*k) != Some(*n)).collect();
                    println!("[S9-PROBE] collapse {x} -> {y}: {} {:?} surfaces {:?} / {:?} curves {:?} / {:?} distance {:.3e} weld {:.3e}", if ok { "allowed" } else { "refused" }, new, mesh.surfaces[x as usize], mesh.surfaces[y as usize], mesh.curve_ids[x as usize], mesh.curve_ids[y as usize], mesh.points[x as usize].sub(mesh.points[y as usize]).dot(mesh.points[x as usize].sub(mesh.points[y as usize])).sqrt(), mesh.weld);
                    let ce: Vec<_> = mesh.curve_edges.iter().filter(|(e, _)| e.contains(&x)).map(|(e, c)| (*e, *c, mesh.points[if e[0] == x { e[1] } else { e[0] } as usize])).collect();
                    println!("[S9-PROBE]   curve edges at {x}: {ce:?}");
                    for f in &mesh.node_faces[x as usize] {
                        let f = *f as usize;
                        if !mesh.face_alive[f] {
                            continue;
                        }
                        let [a, b, c] = mesh.faces[f].map(|n| mesh.points[n as usize]);
                        let n = b.sub(a).cross(c.sub(a));
                        let l = n.dot(n).sqrt();
                        println!("[S9-PROBE]   face {:?} surface {} normal ({:.4}, {:.4}, {:.4}) |n| {:.3e} longest {:.3e} smooth {}", mesh.faces[f], mesh.face_surface[f], n.x / l, n.y / l, n.z / l, l, longest_edge([a, b, c]), mesh.smooth_at(x, mesh.face_surface[f]));
                    }
                }
            }
        }
    }
    // Last, the folds that are flat only to the weld quantum (a float32 input's inclined plane is
    // flat to ~1e-7, which `tol` refuses). Not inside the passes: the moved tags are then
    // coplanar to the weld only, which gives their nodes a further plane and pins them against
    // every later move (p1: 165 more bad tets when this ran in the passes).
    if mesh.weld > mesh.tol {
        let weld = mesh.weld;
        for (_, t) in mesh.bad_list(opts) {
            if mesh.alive[t as usize] && mesh.try_unfold(t, weld) {
                stats.flips += 1;
            }
        }
        (stats.bad_after, stats.worst_ar_after) = count_bad(&mut mesh);
        if std::env::var_os("RUSTMSPT_S9_DIAG").is_some() {
            println!("[S9-DIAG] refusals after the weld-scale unfold sweep: {:?}", mesh.refusals.lock().map(|m| m.clone()).unwrap_or_default());
        }
    }
    // Last of all, edge removal on what is still bad (a7a_r: a flat tet with one tagged face; 2
    // degree slivers whose shortest edge cannot collapse). Serial and in `bad_list` order.
    let mut removed = 0usize;
    let mut final_collapses = 0usize;
    // Up to three rounds, since a flip often pays off only through the collapse it enables.
    for _round in 0..3 {
        let removed_before = removed + final_collapses;
        for (_, t) in mesh.bad_list(opts) {
            if !mesh.alive[t as usize] {
                continue;
            }
            if let Some(plan) = mesh.plan_collapse_tet(t, opts) {
                if mesh.apply_collapse(plan) {
                    final_collapses += 1;
                    continue;
                }
            }
            let tet = mesh.tets[t as usize];
            'edges: for i in 0..4 {
                for j in (i + 1)..4 {
                    if mesh.try_remove_edge(tet[i], tet[j]) {
                        removed += 1;
                        break 'edges;
                    }
                }
            }
        }
        // Then coplanar surface flips under what is still bad: a needle interface triangle inside
        // one cell (a3) is the base of most of what edge removal cannot fix.
        for (_, t) in mesh.bad_list(opts) {
            if !mesh.alive[t as usize] {
                continue;
            }
            let tet = mesh.tets[t as usize];
            let mut edges: Vec<(u32, u32)> = Vec::new();
            for slots in TET_FACES {
                let face = [tet[slots[0]], tet[slots[1]], tet[slots[2]]];
                if mesh.face_index.contains_key(&sorted3(face)) {
                    for (x, y) in [(face[0], face[1]), (face[1], face[2]), (face[2], face[0])] {
                        if !edges.contains(&(x, y)) && !edges.contains(&(y, x)) {
                            edges.push((x, y));
                        }
                    }
                }
            }
            for (x, y) in edges {
                if mesh.try_surface_flip(x, y) {
                    removed += 1;
                    break;
                }
            }
        }
        // Then contract the shortest edge of what is still bad to its midpoint (approximate mode).
        for (_, t) in mesh.bad_list(opts) {
            if !mesh.alive[t as usize] {
                continue;
            }
            let tet = mesh.tets[t as usize];
            let mut edges: Vec<(f64, u32, u32)> = Vec::new();
            for i in 0..4 {
                for j in (i + 1)..4 {
                    let d = mesh.points[tet[i] as usize].sub(mesh.points[tet[j] as usize]);
                    edges.push((d.dot(d), tet[i], tet[j]));
                }
            }
            edges.sort_by(|p, q| p.0.total_cmp(&q.0).then(p.1.cmp(&q.1)).then(p.2.cmp(&q.2)));
            for (_, x, y) in edges.iter().copied() {
                if mesh.try_midpoint_collapse(x, y) || mesh.try_midpoint_collapse(y, x) {
                    final_collapses += 1;
                    break;
                }
            }
        }
        // Then slide the curve nodes of what is still bad along their straight curves.
        for (_, t) in mesh.bad_list(opts) {
            if !mesh.alive[t as usize] {
                continue;
            }
            for x in mesh.tets[t as usize] {
                if mesh.try_curve_slide(x) {
                    removed += 1;
                    break;
                }
            }
        }
        // Last resort for what is still bad: split its longest edge at the midpoint.
        for (_, t) in mesh.bad_list(opts) {
            if !mesh.alive[t as usize] {
                continue;
            }
            let tet = mesh.tets[t as usize];
            let mut edges: Vec<(f64, u32, u32)> = Vec::new();
            for i in 0..4 {
                for j in (i + 1)..4 {
                    let d = mesh.points[tet[i] as usize].sub(mesh.points[tet[j] as usize]);
                    edges.push((d.dot(d), tet[i], tet[j]));
                }
            }
            edges.sort_by(|p, q| q.0.total_cmp(&p.0).then(p.1.cmp(&q.1)).then(p.2.cmp(&q.2)));
            for (_, x, y) in edges.iter().take(3) {
                if mesh.try_split_edge(*x, *y) {
                    removed += 1;
                    break;
                }
            }
        }
        if removed + final_collapses == removed_before {
            break;
        }
    }
    if removed + final_collapses > 0 {
        stats.flips += removed;
        stats.collapses += final_collapses;
        (stats.bad_after, stats.worst_ar_after) = count_bad(&mut mesh);
    }
    if std::env::var_os("RUSTMSPT_S9_DIAG").is_some() {
        println!("[S9-DIAG] final rounds: {removed} edge removal(s)/surface flip(s), {final_collapses} collapse(s); refusals now {:?}", mesh.refusals.lock().map(|m| m.clone()).unwrap_or_default());
    }
    last_final = removed + final_collapses;
    }
    stats.tets_after = mesh.alive.iter().filter(|a| **a).count();
    lap("count");
    // Any move changes the document: a flip replaces tets and a smoothing step moves a node, so
    // writing back only after a collapse dropped every flip-only or smoothing-only run.
    if stats.collapses + stats.flips + stats.smoothed > 0 {
        rebuild(doc, &mesh, &tet_cell, &face_cell, &curve_cell);
    }
    lap("rebuild");
    stats
}

// Write the improved mesh back into the document: kept cells in their original order, points
// compacted, per-point and per-cell arrays filtered, face-tag tables rebuilt row by row.
fn rebuild(doc: &mut VtuDoc, mesh: &Mesh, tet_cell: &[usize], face_cell: &[usize], curve_cell: &[usize]) {
    let cells = doc.num_cells();
    let _ = tet_cell;
    // The output cells: every live tet first, in index order (a flipped tet copies its per-cell
    // row from the tet it replaced), then the original non-tet cells in their order.
    let mut entries: Vec<(Vec<u32>, u8, usize)> = Vec::new();
    for (i, t) in mesh.tets.iter().enumerate() {
        if mesh.alive[i] {
            entries.push((t.to_vec(), VTK_TETRA, mesh.source[i]));
        }
    }
    let mut replaced: Vec<Option<Option<Vec<u32>>>> = vec![None; cells];
    for (i, c) in face_cell.iter().enumerate() {
        replaced[*c] = Some(mesh.face_alive[i].then(|| mesh.faces[i].to_vec()));
    }
    // A collapse can map one curve edge onto another that already exists (a sub-weld curve
    // triangle on p1); the second copy is dropped, or the cell would be written twice (`[V1]`).
    let mut seen: BTreeSet<Vec<u32>> = BTreeSet::new();
    for (i, c) in curve_cell.iter().enumerate() {
        let poly = &mesh.curves[i];
        let keep = poly.len() >= 2 && {
            let mut key = poly.clone();
            if key.first() > key.last() {
                key.reverse();
            }
            seen.insert(key)
        };
        replaced[*c] = Some(keep.then(|| poly.clone()));
    }
    for c in 0..cells {
        if doc.types[c] == VTK_TETRA {
            continue;
        }
        let nodes = match &replaced[c] {
            Some(Some(n)) => n.clone(),
            Some(None) => continue,
            None => doc.cell(c).iter().map(|x| *x as u32).collect(),
        };
        entries.push((nodes, doc.types[c], c));
    }
    // Faces an edge split cut off a document face: written after the document's cells, each
    // taking its per-cell row and face-tag row from the face it came from.
    for i in face_cell.len()..mesh.faces.len() {
        if mesh.face_alive[i] && mesh.face_origin[i] < face_cell.len() {
            entries.push((mesh.faces[i].to_vec(), VTK_TRIANGLE, face_cell[mesh.face_origin[i]]));
        }
    }
    let mut used = vec![false; mesh.points.len()];
    for (cell, _, _) in &entries {
        for x in cell {
            used[*x as usize] = true;
        }
    }
    let mut remap = vec![u32::MAX; mesh.points.len()];
    let mut points = Vec::new();
    for (i, u) in used.iter().enumerate() {
        if *u {
            remap[i] = points.len() as u32;
            points.push(mesh.points[i]);
        }
    }
    let kept_points: Vec<usize> = (0..used.len()).filter(|i| used[*i]).map(|i| mesh.point_source[i]).collect();
    let kept_cells: Vec<usize> = entries.iter().map(|e| e.2).collect();
    let mut connectivity = Vec::new();
    let mut offsets = Vec::new();
    let mut types = Vec::new();
    for (nodes, kind, _) in &entries {
        for x in nodes {
            connectivity.push(remap[*x as usize] as i64);
        }
        offsets.push(connectivity.len() as i64);
        types.push(*kind);
    }
    fn filter(data: &ArrayData, comps: usize, keep: &[usize]) -> ArrayData {
        macro_rules! pick {
            ($v:expr, $variant:ident) => {{
                let mut out = Vec::with_capacity(keep.len() * comps);
                for k in keep {
                    out.extend_from_slice(&$v[k * comps..(k + 1) * comps]);
                }
                ArrayData::$variant(out)
            }};
        }
        match data {
            ArrayData::U8(v) => pick!(v, U8),
            ArrayData::I32(v) => pick!(v, I32),
            ArrayData::I64(v) => pick!(v, I64),
            ArrayData::U32(v) => pick!(v, U32),
            ArrayData::U64(v) => pick!(v, U64),
            ArrayData::F32(v) => pick!(v, F32),
            ArrayData::F64(v) => pick!(v, F64),
        }
    }
    for a in &mut doc.point_data {
        a.data = filter(&a.data, a.components, &kept_points);
    }
    for a in &mut doc.cell_data {
        a.data = filter(&a.data, a.components, &kept_cells);
    }
    // Face-tag rows: keep each surviving face's own row, renumber its key, recompute side elems.
    let old_offsets = field(doc, "FaceTagOffsets").map(as_i64).unwrap_or_default();
    let old_components = match field(doc, "FaceTagComponents") {
        Some(ArrayData::I32(v)) => v.clone(),
        _ => Vec::new(),
    };
    let old_orientation = match field(doc, "FaceTagOrientation") {
        Some(ArrayData::I32(v)) => v.clone(),
        _ => Vec::new(),
    };
    let old_kind = match field(doc, "FaceTagKind") {
        Some(ArrayData::U8(v)) => v.clone(),
        _ => Vec::new(),
    };
    let old_keys = i32_cells_from(&doc.cell_data, "face_tag_key");
    let tets_new: Vec<[u32; 4]> = entries
        .iter()
        .enumerate()
        .filter(|(slot, _)| types[*slot] == VTK_TETRA)
        .map(|(_, e)| {
            let t = &e.0;
            [remap[t[0] as usize], remap[t[1] as usize], remap[t[2] as usize], remap[t[3] as usize]]
        })
        .collect();
    // Every (face, new tet) pair, built and sorted in parallel (plan LS-7): a face's tets come out
    // in ascending order exactly as the per-tet BTreeMap pushes gave them, so the side elements are
    // unchanged - only tagged faces are ever looked up, and the map cost a9 seconds.
    let mut face_tets: Vec<([u32; 3], u32)> = tets_new
        .par_iter()
        .enumerate()
        .flat_map_iter(|(i, t)| TET_FACES.iter().map(move |f| (sorted3([t[f[0]], t[f[1]], t[f[2]]]), i as u32)))
        .collect();
    face_tets.par_sort_unstable();
    let owners_of = |key: [u32; 3]| -> &[([u32; 3], u32)] {
        let lo = face_tets.partition_point(|p| p.0 < key);
        let hi = face_tets.partition_point(|p| p.0 <= key);
        &face_tets[lo..hi]
    };
    let mut tag_offsets = Vec::new();
    let mut tag_components = Vec::new();
    let mut tag_orientation = Vec::new();
    let mut tag_kind = Vec::new();
    let mut side = Vec::new();
    let mut new_keys = vec![-1i32; kept_cells.len()];
    let mut next_key = 0i32;
    for (slot, _) in kept_cells.iter().enumerate() {
        let key = old_keys.get(slot).copied().unwrap_or(-1);
        if types[slot] != VTK_TRIANGLE || key < 0 || key as usize >= old_offsets.len() {
            continue;
        }
        let start = if key == 0 { 0 } else { old_offsets[key as usize - 1] as usize };
        let end = old_offsets[key as usize] as usize;
        tag_components.extend_from_slice(&old_components[start..end]);
        tag_orientation.extend_from_slice(&old_orientation[start..end.min(old_orientation.len())]);
        tag_offsets.push(tag_components.len() as i64);
        tag_kind.push(old_kind.get(key as usize).copied().unwrap_or(0));
        let f: Vec<u32> = {
            let start = if slot == 0 { 0 } else { offsets[slot - 1] as usize };
            connectivity[start..offsets[slot] as usize].iter().map(|x| *x as u32).collect()
        };
        let [a, b, c] = [f[0], f[1], f[2]].map(|x| points[x as usize]);
        let owners: Vec<u32> = owners_of(sorted3([f[0], f[1], f[2]])).iter().map(|p| p.1).collect();
        let mut plus = -1i32;
        let mut minus = -1i32;
        for t in owners {
            let apex = tets_new[t as usize].iter().copied().find(|x| !f.contains(x)).unwrap();
            if orient3d(a, b, c, points[apex as usize]) > 0.0 {
                plus = t as i32;
            } else {
                minus = t as i32;
            }
        }
        side.push(plus);
        side.push(minus);
        new_keys[slot] = next_key;
        next_key += 1;
    }
    if let Some(a) = doc.cell_data.iter_mut().find(|a| a.name == "face_tag_key") {
        a.data = ArrayData::I32(new_keys);
    }
    let set = |doc: &mut VtuDoc, name: &str, comps: usize, data: ArrayData| {
        if let Some(a) = doc.field_data.iter_mut().find(|a| a.name == name) {
            a.data = data;
        } else {
            doc.field_data.push(DataArray { name: name.to_string(), components: comps, data });
        }
    };
    set(doc, "FaceTagOffsets", 1, ArrayData::I64(tag_offsets));
    set(doc, "FaceTagComponents", 1, ArrayData::I32(tag_components));
    set(doc, "FaceTagOrientation", 1, ArrayData::I32(tag_orientation));
    set(doc, "FaceTagKind", 1, ArrayData::U8(tag_kind));
    set(doc, "FaceTagSideElems", 2, ArrayData::I32(side));
    doc.points = points;
    doc.connectivity = connectivity;
    doc.offsets = offsets;
    doc.types = types;
}

fn i32_cells_from(cell_data: &[DataArray], name: &str) -> Vec<i32> {
    match cell_data.iter().find(|a| a.name == name).map(|a| &a.data) {
        Some(ArrayData::I32(v)) => v.clone(),
        Some(ArrayData::I64(v)) => v.iter().map(|x| *x as i32).collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // AI-FUNC-SUMMARY: The quality measures read 1 and arccos(1/3) on a regular tet and blow up on a needle; returns nothing; side effects: none.
    #[test]
    fn aspect_ratio_and_dihedral_on_regular_and_needle_tets() {
        let regular = [
            Vec3::new(1.0, 1.0, 1.0),
            Vec3::new(1.0, -1.0, -1.0),
            Vec3::new(-1.0, 1.0, -1.0),
            Vec3::new(-1.0, -1.0, 1.0),
        ];
        assert!((aspect_ratio(regular) - 1.0).abs() < 1e-12);
        assert!((min_dihedral_deg(regular) - (1.0f64 / 3.0).acos().to_degrees()).abs() < 1e-9);
        let needle = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.001, 0.001, 0.001),
        ];
        assert!(aspect_ratio(needle) > 10.0);
    }

    // AI-FUNC-SUMMARY: A cube of tets with one interior node nearly on a corner's neighbour (a needle star) is improved - the needle goes, the cube's volume and its boundary are untouched, every tet stays positive; returns nothing; side effects: none.
    #[test]
    fn a_needle_star_is_collapsed_without_moving_the_boundary() {
        // Cube corners 0..8, centre 8, and node 9 a hair away from the centre: the twelve tets
        // coning each boundary triangle to the centre are split again through node 9.
        let mut points: Vec<Vec3> = Vec::new();
        for i in 0..8 {
            points.push(Vec3::new((i & 1) as f64, ((i >> 1) & 1) as f64, ((i >> 2) & 1) as f64));
        }
        points.push(Vec3::new(0.5, 0.5, 0.5));
        points.push(Vec3::new(0.5, 0.5, 0.5005));
        let quads = [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]];
        let mut tets: Vec<[u32; 4]> = Vec::new();
        for q in quads {
            for tri in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
                // The face nearer node 9 (z = 1) cones to 9, the rest to 8, and the lid between
                // them is split through both.
                let apex = 8u32;
                tets.push([tri[0], tri[1], tri[2], apex]);
            }
        }
        // Split the tet (4,6,7,8)'s apex region: replace every tet touching the top face by two.
        let mut split: Vec<[u32; 4]> = Vec::new();
        for t in tets {
            if t[..3].iter().all(|n| points[*n as usize].z == 1.0) {
                split.push([t[0], t[1], t[2], 9]);
                split.push([t[0], t[1], 9, 8]);
                split.push([t[1], t[2], 9, 8]);
                split.push([t[2], t[0], 9, 8]);
            } else {
                split.push(t);
            }
        }
        let orient = |t: [u32; 4]| {
            let p = t.map(|n| points[n as usize]);
            if orient3d(p[0], p[1], p[2], p[3]) < 0.0 { [t[1], t[0], t[2], t[3]] } else { t }
        };
        let split: Vec<[u32; 4]> = split.into_iter().map(orient).collect();
        let mut doc = VtuDoc {
            points: points.clone(),
            connectivity: split.iter().flatten().map(|n| *n as i64).collect(),
            offsets: (1..=split.len()).map(|k| 4 * k as i64).collect(),
            types: vec![VTK_TETRA; split.len()],
            point_data: Vec::new(),
            cell_data: vec![DataArray::scalar("region_key", ArrayData::I32(vec![0; split.len()]))],
            field_data: Vec::new(),
        };
        let volume = |doc: &VtuDoc| -> f64 {
            (0..doc.num_cells())
                .map(|c| {
                    let n: Vec<Vec3> = doc.cell(c).iter().map(|x| doc.points[*x as usize]).collect();
                    orient3d(n[0], n[1], n[2], n[3]) / 6.0
                })
                .sum()
        };
        assert!((volume(&doc) - 1.0).abs() < 1e-12);
        let stats = improve_doc(&mut doc, &ImproveOptions::default());
        assert!(stats.bad_before > 0, "the fixture has needles");
        assert!(stats.bad_after < stats.bad_before, "{stats:?}");
        assert!((volume(&doc) - 1.0).abs() < 1e-12, "the cube's volume is unchanged");
        for c in 0..doc.num_cells() {
            let n: Vec<Vec3> = doc.cell(c).iter().map(|x| doc.points[*x as usize]).collect();
            assert!(orient3d(n[0], n[1], n[2], n[3]) > 0.0);
        }
        // Every cube corner is still a node, where it was.
        for i in 0..8 {
            assert!(doc.points.iter().any(|p| p.sub(points[i]).dot(p.sub(points[i])) == 0.0));
        }
    }
}
