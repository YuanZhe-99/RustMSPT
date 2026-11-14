// tet-repair mode: local. Rounds of disjoint patches round the densest clusters of bad cells, each repaired by local
// operations only (cleanup::clean_patch) with its border fixed, the patches of a round in parallel.
// v3 (2026-11-13): one repair for free surfaces, matrix films and seams between two non-matrix regions. Seam faces are part of the
// reference surface and seam nodes move on it (v2 held them); a patch's clean-up acts only near its bad cells (active_rings), so good
// cells in the patch stay; edge removal for rings of 5 to 7 cells; a patch that made progress may be seeded again.
// v2 (2026-11-12): material interfaces and free faces keep their geometry. A reference surface (refsurf) is built once
// from the input; interface and free-face nodes sit on it, and a move or collapse of such a node is kept only when the
// surface triangles stay within the tolerance of it both ways. Free-face nodes may slide (slide_boundary). In a film
// thinner than min_height the height wanted of a matrix cell follows the film's thickness (it cannot be higher).
// Port of bad_cells / auto_repair / the --auto branch of main of Cohesive-Layer-Simulation code/mesh/seam_local_cut.py
// (seam_local_cut.py DECK OUT --raw RAW --no-merge --auto --keep-rows).

pub mod cleanup;
pub mod patch;
pub mod refsurf;

use crate::error::{Result, RustMsptError};
use crate::geometry::tet_smooth::quality::{exact, Exact, Limits};
use cleanup::{clean_patch, CleanInfo, CleanParams, PatchSurface};
use refsurf::RefSurface;
use rayon::prelude::*;
use std::collections::{BTreeMap, HashMap};
use std::time::Instant;

// AI-FUNC-SUMMARY: Parameters of the local repair: thresholds, hard AR ceiling, patch radius, round / patch / time / growth caps, surface tolerance (interfaces), matrix density, feature angle, whether free-face nodes slide, largest bulge of the smooth patch, free-face tolerance; carries no behaviour.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct LocalRepairParams {
    pub lim: Limits,
    pub ar_ceiling: f64,
    pub radius: f64,
    pub max_rounds: usize,
    pub max_patches: usize,
    pub patch_seconds: f64,
    pub total_seconds: f64,
    pub max_growth: f64,
    pub surface_tol: f64,
    pub matrix_density: i64,
    pub feature_deg: f64,
    pub slide_boundary: bool,
    pub curve_max: f64,
    pub boundary_tol: f64,
    pub surface_swap: bool,
    // free-face fold guard: an edge whose two free faces differ by more than fold_deg marks its nodes (0: off) ...
    pub fold_deg: f64,
    // ... and a matrix cell at such a node (away from thin films) must pass the thresholds tightened by fold_factor (< 1)
    pub fold_factor: f64,
    // ... and free triangles at a fold may leave the reference surface by fold_tol (when larger than boundary_tol)
    pub fold_tol: f64,
    // v3: the clean-up of a patch acts within this many rings of cells of its bad cells (usize::MAX: the whole patch)
    pub active_rings: usize,
    // v3: how many times a stalled patch may bisect the longest edges of its bad cells (0: the repair never adds a node)
    pub rescue_rounds: usize,
    // v3: largest ring of cells round an edge that edge removal takes (4: off)
    pub edge_ring: usize,
    // v3: hold seam nodes (as v2); seed again where a patch made progress
    pub hold_seams: bool,
    pub retry: bool,
}

impl LocalRepairParams {
    // AI-FUNC-SUMMARY: Defaults for the given thresholds (ceiling 2 x limit, radius 0.5, 12 rounds, 64 patches a round, 600 s a patch, 5400 s in all, growth 6, surface / free-face tolerance and largest patch bulge 0.0002, matrix density 1000, feature angle 30 deg, free-face nodes held); returns LocalRepairParams; side effects: none.
    pub fn new(lim: Limits) -> Self {
        LocalRepairParams {
            lim,
            ar_ceiling: 2.0 * lim.limit,
            radius: 0.5,
            max_rounds: 12,
            max_patches: 64,
            patch_seconds: 600.0,
            total_seconds: 5400.0,
            max_growth: 6.0,
            surface_tol: 0.0002,
            matrix_density: 1000,
            feature_deg: 30.0,
            slide_boundary: false,
            curve_max: 0.0002,
            boundary_tol: 0.0002,
            surface_swap: false,
            fold_deg: 0.0,
            fold_factor: 0.6,
            fold_tol: 0.0,
            active_rings: 1,
            rescue_rounds: 6,
            edge_ring: 7,
            hold_seams: false,
            retry: true,
        }
    }

    // AI-FUNC-SUMMARY: The clean-up parameters of one patch that follow from these; returns CleanParams; side effects: none.
    pub fn clean(&self) -> CleanParams {
        let mut c = CleanParams::new(self.lim.limit, self.ar_ceiling, self.lim.min_dihedral, self.lim.min_height);
        c.tol_wall = self.surface_tol;
        c.tol_free = self.boundary_tol;
        c.surface_swap = self.surface_swap;
        c.fold_factor = if self.fold_deg > 0.0 { self.fold_factor } else { 1.0 };
        c.tol_fold = if self.fold_deg > 0.0 { self.fold_tol } else { 0.0 };
        c.seconds = self.patch_seconds;
        c.max_growth = self.max_growth;
        c.matrix = self.matrix_density;
        c.rings = self.active_rings;
        c.rescue = self.rescue_rounds;
        c.max_ring = self.edge_ring;
        c.hold_seams = self.hold_seams;
        c
    }
}

// AI-FUNC-SUMMARY: Whole-mesh numbers: cells, bad, inverted, cells over the hard ceiling (or inverted), and AR max / dihedral min / height min over the positive cells; carries no behaviour.
#[derive(Clone, Debug, serde::Serialize)]
pub struct MeshSummary {
    pub cells: usize,
    pub bad: usize,
    // cells that pass the plain thresholds and are bad only by the tightened ones at a free-face fold (counted in bad)
    pub fold_guard: usize,
    // cells below min_height only because the film they sit in is thinner (not counted in bad)
    pub thin_film: usize,
    pub over_limit: usize,
    pub dihedral_under: usize,
    pub inverted: usize,
    pub over_ceiling: usize,
    pub ar_max: f64,
    pub dihedral_min: f64,
    pub height_min: f64,
}

// AI-FUNC-SUMMARY: One patch as reported: name, centre, cells and bad cells in and out, the clean-up's info, or why it failed (the patch was then left as it was); carries no behaviour.
#[derive(Clone, Debug, serde::Serialize)]
pub struct PatchReport {
    pub name: String,
    pub centre: [f64; 3],
    pub cells_in: usize,
    pub cells_out: usize,
    pub bad_in: usize,
    pub bad_out: usize,
    pub failed: Option<String>,
    pub info: Option<CleanInfo>,
}

// AI-FUNC-SUMMARY: One round as reported: bad cells (not counting cells with four held nodes) before and after, how many could seed a patch, the patches, seconds since the start; carries no behaviour.
#[derive(Clone, Debug, serde::Serialize)]
pub struct RoundReport {
    pub round: usize,
    pub bad_before: usize,
    pub bad_after: usize,
    pub can_seed: usize,
    pub patch_cells: usize,
    pub patches: Vec<PatchReport>,
    pub seconds_wall: f64,
}

// AI-FUNC-SUMMARY: Report of the local repair: parameters, rounds, whole mesh before and after, the validity checks, volume per density, why it stopped; carries no behaviour.
#[derive(Clone, Debug, serde::Serialize)]
pub struct LocalReport {
    pub params: LocalRepairParams,
    pub held_nodes: usize,
    pub rounds: Vec<RoundReport>,
    pub before: MeshSummary,
    pub after: MeshSummary,
    pub nodes_in: usize,
    pub nodes_out: usize,
    pub input_nodes_moved: usize,
    pub nonmanifold_faces: usize,
    pub boundary_faces_in: usize,
    pub boundary_faces: usize,
    pub cells_replaced: usize,
    pub cells_new: usize,
    pub volume_before: BTreeMap<i64, f64>,
    pub volume_after: BTreeMap<i64, f64>,
    pub stop: String,
    pub seconds: f64,
}

// AI-FUNC-SUMMARY: Repaired mesh (input nodes keep their rows, new nodes follow; untouched cells first in input order, then each patch's cells), per-cell old flag, and the report; carries no behaviour.
pub struct LocalRepaired {
    pub points: Vec<[f64; 3]>,
    pub tets: Vec<[u32; 4]>,
    pub density: Vec<i64>,
    pub is_old: Vec<bool>,
    pub report: LocalReport,
}

// AI-FUNC-SUMMARY: Corner positions of a cell; returns P4; side effects: none.
#[inline]
fn pts(x: &[[f64; 3]], c: &[u32; 4]) -> [[f64; 3]; 4] {
    [x[c[0] as usize], x[c[1] as usize], x[c[2] as usize], x[c[3] as usize]]
}

// AI-FUNC-SUMMARY: Whether a cell is bad for the local repair: AR over the limit, not positive, AR not finite, or below a dihedral / height threshold that is set (> 0); returns bool; side effects: none.
#[inline]
pub fn bad_cell(e: &Exact, lim: &Limits) -> bool {
    e.ar > lim.limit || e.v <= 0.0 || !e.ar.is_finite() || (lim.min_dihedral > 0.0 && e.dmin < lim.min_dihedral) || (lim.min_height > 0.0 && e.h < lim.min_height)
}

// AI-FUNC-SUMMARY: bad_cell, for a matrix cell (`film`) with the height threshold lowered to HEIGHT_SHARE x the matrix thickness at the cell's nodes (a cell in a film thinner than min_height cannot reach it); returns bool; side effects: none.
#[inline]
fn bad_at(e: &Exact, c: &[u32; 4], film: bool, gap: &[f64], fold: &Fold, lim: &Limits) -> bool {
    if !film {
        return bad_cell(e, lim);
    }
    let g = gap[c[0] as usize].min(gap[c[1] as usize]).min(gap[c[2] as usize]).min(gap[c[3] as usize]);
    if fold.factor < 1.0 && g.is_infinite() && c.iter().any(|&n| fold.node[n as usize]) {
        let s = fold.factor;
        return bad_cell(e, &Limits { limit: s * lim.limit, min_dihedral: lim.min_dihedral / s, min_height: lim.min_height / s });
    }
    let l = Limits { limit: lim.limit, min_dihedral: lim.min_dihedral, min_height: lim.min_height.min(patch::HEIGHT_SHARE * g) };
    bad_cell(e, &l)
}

// AI-FUNC-SUMMARY: The free-face fold guard: per node whether it lies on a fold, and the factor on the thresholds of matrix cells there (1: off); carries no behaviour.
struct Fold {
    node: Vec<bool>,
    factor: f64,
}

// AI-FUNC-SUMMARY: Exact criteria of every cell, in cell order (parallel); returns Vec<Exact>; side effects: none.
fn all_exact(x: &[[f64; 3]], t: &[[u32; 4]]) -> Vec<Exact> {
    t.par_iter().map(|c| exact(&pts(x, c))).collect()
}

// AI-FUNC-SUMMARY: Whole-mesh summary from the per-cell criteria; returns MeshSummary; side effects: none.
fn summary(q: &[Exact], t: &[[u32; 4]], d: &[i64], gap: &[f64], fold: &Fold, prm: &LocalRepairParams) -> MeshSummary {
    let mut s = MeshSummary { cells: q.len(), bad: 0, fold_guard: 0, thin_film: 0, over_limit: 0, dihedral_under: 0, inverted: 0, over_ceiling: 0, ar_max: 0.0, dihedral_min: f64::INFINITY, height_min: f64::INFINITY };
    for ((e, c), r) in q.iter().zip(t).zip(d) {
        let b = bad_at(e, c, *r == prm.matrix_density, gap, fold, &prm.lim);
        s.bad += usize::from(b);
        s.fold_guard += usize::from(b && !bad_cell(e, &prm.lim));
        s.thin_film += usize::from(!b && bad_cell(e, &prm.lim));
        s.over_limit += usize::from(e.v > 0.0 && e.ar > prm.lim.limit);
        s.dihedral_under += usize::from(e.v > 0.0 && prm.lim.min_dihedral > 0.0 && e.dmin < prm.lim.min_dihedral);
        if e.v > 0.0 {
            s.ar_max = s.ar_max.max(e.ar);
            s.dihedral_min = s.dihedral_min.min(e.dmin);
            s.height_min = s.height_min.min(e.h);
            s.over_ceiling += usize::from(e.ar > prm.ar_ceiling);
        } else {
            s.inverted += 1;
            s.over_ceiling += 1;
        }
    }
    s
}

// AI-FUNC-SUMMARY: Signed volume per density label, summed in cell order; returns BTreeMap<i64, f64>; side effects: none.
fn volumes(q: &[Exact], density: &[i64]) -> BTreeMap<i64, f64> {
    let mut m = BTreeMap::new();
    for (e, d) in q.iter().zip(density) {
        *m.entry(*d).or_insert(0.0) += e.v;
    }
    m
}

// AI-FUNC-SUMMARY: The four faces of every cell as ascending node triples, sorted (parallel sort); returns Vec<[u32; 3]>; side effects: none.
fn sorted_faces(t: &[[u32; 4]]) -> Vec<[u32; 3]> {
    let mut f: Vec<[u32; 3]> = Vec::with_capacity(t.len() * 4);
    for c in t {
        for k in 0..4 {
            let mut g = [c[(k + 1) % 4], c[(k + 2) % 4], c[(k + 3) % 4]];
            g.sort_unstable();
            f.push(g);
        }
    }
    f.par_sort_unstable();
    f
}

// AI-FUNC-SUMMARY: From sorted faces: (faces in one cell only, faces in more than two cells, a flag per node on a one-cell face); returns (usize, usize, Vec<bool>); side effects: none.
fn face_counts(f: &[[u32; 3]], n: usize) -> (usize, usize, Vec<bool>) {
    let (mut boundary, mut nonmanifold) = (0, 0);
    let mut on = vec![false; n];
    let mut k = 0;
    while k < f.len() {
        let mut e = k;
        while e < f.len() && f[e] == f[k] {
            e += 1;
        }
        if e - k == 1 {
            boundary += 1;
            for &v in &f[k] {
                on[v as usize] = true;
            }
        } else if e - k > 2 {
            nonmanifold += 1;
        }
        k = e;
    }
    (boundary, nonmanifold, on)
}

// AI-FUNC-SUMMARY: Points binned in a uniform grid of the given cell size, for ball queries; carries the bins.
struct Grid {
    h: f64,
    bins: HashMap<[i64; 3], Vec<u32>>,
}

impl Grid {
    // AI-FUNC-SUMMARY: Bin the points (indices ascending inside a bin); returns Grid; side effects: none.
    fn new(p: &[[f64; 3]], h: f64) -> Self {
        let mut bins: HashMap<[i64; 3], Vec<u32>> = HashMap::new();
        for (i, q) in p.iter().enumerate() {
            bins.entry(Self::cell(q, h)).or_default().push(i as u32);
        }
        Grid { h, bins }
    }

    // AI-FUNC-SUMMARY: Grid cell of a point; returns [i64; 3]; side effects: none.
    #[inline]
    fn cell(q: &[f64; 3], h: f64) -> [i64; 3] {
        [(q[0] / h).floor() as i64, (q[1] / h).floor() as i64, (q[2] / h).floor() as i64]
    }

    // AI-FUNC-SUMMARY: Indices of the points within r (<=) of c, ascending; returns Vec<u32>; side effects: none.
    // Notes: The map is only looked up, never iterated, so the answer does not depend on hash order.
    fn ball(&self, p: &[[f64; 3]], c: &[f64; 3], r: f64) -> Vec<u32> {
        let lo = Self::cell(&[c[0] - r, c[1] - r, c[2] - r], self.h);
        let hi = Self::cell(&[c[0] + r, c[1] + r, c[2] + r], self.h);
        let mut out = Vec::new();
        for i in lo[0]..=hi[0] {
            for j in lo[1]..=hi[1] {
                for k in lo[2]..=hi[2] {
                    if let Some(b) = self.bins.get(&[i, j, k]) {
                        for &n in b {
                            let q = &p[n as usize];
                            let d2 = (q[0] - c[0]).powi(2) + (q[1] - c[1]).powi(2) + (q[2] - c[2]).powi(2);
                            if d2 <= r * r {
                                out.push(n);
                            }
                        }
                    }
                }
            }
        }
        out.sort_unstable();
        out
    }
}

// AI-FUNC-SUMMARY: One patch cut out of the mesh: its cells and nodes (global numbers, ascending), the local arrays, the centre and the bad cells in it; carries no behaviour.
struct Job {
    cells: Vec<u32>,
    nodes: Vec<u32>,
    x: Vec<[f64; 3]>,
    t: Vec<[u32; 4]>,
    reg: Vec<i64>,
    fixed: Vec<bool>,
    surf: PatchSurface,
    centre: [f64; 3],
    bad_in: usize,
}

// AI-FUNC-SUMMARY:
// Purpose: Choose the patches of one round: seeds are the eligible bad cells with the most eligible bad cells within the radius, taken greedily
//   (ties by cell index) while their patches (cells with a node within the radius of the seed's centroid) share no cell.
// Inputs: positions, cells, density, held nodes, bad flags, eligible bad cells, parameters, the reference surface, free-face flag and matrix thickness per node.
// Returns: the jobs, in the order chosen.
// Side effects: None.
// Notes: A patch's fixed nodes are its nodes that also belong to a cell outside it, and the held nodes.
#[allow(clippy::too_many_arguments)]
fn choose_patches(x: &[[f64; 3]], t: &[[u32; 4]], density: &[i64], hold: &[bool], bad: &[bool], elig: &[u32], prm: &LocalRepairParams, refs: &RefSurface, on_free: &[bool], gap: &[f64], fold: &Fold) -> Vec<Job> {
    let r = prm.radius;
    let cen = |c: u32| {
        let p = pts(x, &t[c as usize]);
        [(p[0][0] + p[1][0] + p[2][0] + p[3][0]) / 4.0, (p[0][1] + p[1][1] + p[2][1] + p[3][1]) / 4.0, (p[0][2] + p[1][2] + p[2][2] + p[3][2]) / 4.0]
    };
    let ec: Vec<[f64; 3]> = elig.iter().map(|&c| cen(c)).collect();
    let egrid = Grid::new(&ec, r);
    let cnt: Vec<usize> = ec.par_iter().map(|c| egrid.ball(&ec, c, r).len()).collect();
    let mut order: Vec<usize> = (0..elig.len()).collect();
    order.sort_by(|&a, &b| cnt[b].cmp(&cnt[a]).then(a.cmp(&b)));
    let ngrid = Grid::new(x, r);
    let mut start = vec![0usize; x.len() + 1];
    for c in t {
        for &n in c {
            start[n as usize + 1] += 1;
        }
    }
    for i in 0..x.len() {
        start[i + 1] += start[i];
    }
    let mut fill = start.clone();
    let mut n2c = vec![0u32; t.len() * 4];
    for (i, c) in t.iter().enumerate() {
        for &n in c {
            n2c[fill[n as usize]] = i as u32;
            fill[n as usize] += 1;
        }
    }
    let mut taken = vec![false; t.len()];
    let mut covered = vec![false; elig.len()];
    let mut stamp = vec![u32::MAX; t.len()];
    let mut loc = vec![u32::MAX; x.len()];
    let mut jobs: Vec<Job> = Vec::new();
    for k in order {
        if covered[k] || jobs.len() >= prm.max_patches {
            continue;
        }
        let c = ec[k];
        let mut cells: Vec<u32> = ngrid.ball(x, &c, r).iter().flat_map(|&n| n2c[start[n as usize]..start[n as usize + 1]].iter().copied()).collect();
        cells.sort_unstable();
        cells.dedup();
        if cells.iter().any(|&i| taken[i as usize]) {
            continue;
        }
        let id = jobs.len() as u32;
        for &i in &cells {
            taken[i as usize] = true;
            stamp[i as usize] = id;
        }
        for j in egrid.ball(&ec, &c, r) {
            covered[j as usize] = true;
        }
        let mut nodes: Vec<u32> = cells.iter().flat_map(|&i| t[i as usize]).collect();
        nodes.sort_unstable();
        nodes.dedup();
        for (l, &n) in nodes.iter().enumerate() {
            loc[n as usize] = l as u32;
        }
        let fixed: Vec<bool> = nodes.iter().map(|&n| hold[n as usize] || n2c[start[n as usize]..start[n as usize + 1]].iter().any(|&i| stamp[i as usize] != id)).collect();
        // faces of the patch whose three nodes are free-face nodes but which have a cell outside the patch
        let mut closed: Vec<[u32; 3]> = Vec::new();
        for &i in &cells {
            let c = t[i as usize];
            for k in 0..4 {
                let g = [c[(k + 1) % 4], c[(k + 2) % 4], c[(k + 3) % 4]];
                if g.iter().all(|&n| on_free[n as usize])
                    && n2c[start[g[0] as usize]..start[g[0] as usize + 1]].iter().any(|&j| stamp[j as usize] != id && t[j as usize].contains(&g[1]) && t[j as usize].contains(&g[2]))
                {
                    let mut l = g.map(|n| loc[n as usize]);
                    l.sort_unstable();
                    closed.push(l);
                }
            }
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for &n in &nodes {
            for d in 0..3 {
                lo[d] = lo[d].min(x[n as usize][d] - 0.05 * r);
                hi[d] = hi[d].max(x[n as usize][d] + 0.05 * r);
            }
        }
        let surf = PatchSurface { refs: refs.subset(&lo, &hi), bnd: nodes.iter().map(|&n| on_free[n as usize]).collect(), closed, gap: nodes.iter().map(|&n| gap[n as usize]).collect(), fold: if fold.factor < 1.0 { nodes.iter().map(|&n| fold.node[n as usize]).collect() } else { Vec::new() } };
        jobs.push(Job {
            surf,
            x: nodes.iter().map(|&n| x[n as usize]).collect(),
            t: cells.iter().map(|&i| t[i as usize].map(|n| loc[n as usize])).collect(),
            reg: cells.iter().map(|&i| density[i as usize]).collect(),
            fixed,
            centre: c,
            bad_in: cells.iter().filter(|&&i| bad[i as usize]).count(),
            cells,
            nodes,
        });
    }
    jobs
}

// AI-FUNC-SUMMARY:
// Purpose: Local repair of a tet mesh (tet-repair mode: local): rounds of disjoint patches round the densest clusters of bad cells, each cleaned by
//   local operations with its border fixed, in parallel; a later round is centred on what is left, so cells a border cut through become interior.
// Inputs: points (n x 3 flat), tets (m x 4 flat), density per cell (the region label; prm.matrix_density marks the film phase), fixed flag per node, parameters.
// Returns: LocalRepaired; an error for ragged arrays or an index out of range.
// Side effects: Prints one progress line per round to stderr. Uses the current Rayon pool.
// Notes: Held nodes (on a face that belongs to one cell only, or fixed) never move and are never removed. A bad cell within half a radius
//   of the centre of an earlier patch that removed no bad cell does not seed again (v3; v2: of any earlier patch). Stops when no bad cell can seed, after max_rounds, or after total_seconds (checked
//   between rounds). Deterministic for a given input unless a time cap stops a patch or the run.
pub fn repair_local(points: &[f64], tets: &[u32], density: &[i64], fixed: &[bool], prm: &LocalRepairParams) -> Result<LocalRepaired> {
    let t0 = Instant::now();
    let bad_input = |m: &str| RustMsptError::InvalidConfig(format!("tet-repair local: {m}"));
    if !points.len().is_multiple_of(3) || !tets.len().is_multiple_of(4) {
        return Err(bad_input("points must be (n, 3) and tets (m, 4)"));
    }
    let n_in = points.len() / 3;
    let m_in = tets.len() / 4;
    if density.len() != m_in || fixed.len() != n_in {
        return Err(bad_input("density must have one value per cell and fixed one per node"));
    }
    if tets.iter().any(|&v| v as usize >= n_in) {
        return Err(bad_input("a cell refers to a node out of range"));
    }
    let positive = |v: f64| v > 0.0 && v.is_finite();
    if !positive(prm.radius) || !positive(prm.lim.limit) || !positive(prm.ar_ceiling) {
        return Err(bad_input("radius, limit and ar_ceiling must be positive"));
    }
    let x0: Vec<[f64; 3]> = points.as_chunks::<3>().0.to_vec();
    let t_in: Vec<[u32; 4]> = tets.as_chunks::<4>().0.to_vec();
    let (boundary_in, _, on_boundary) = face_counts(&sorted_faces(&t_in), n_in);
    let (mut refs, mut on_free) = RefSurface::build(&x0, &t_in, density, prm.matrix_density, prm.feature_deg, prm.curve_max, prm.curve_max.max(prm.boundary_tol));
    let mut gap = if prm.lim.min_height > 0.0 { refs.node_gaps(n_in, 4.0 * prm.lim.min_height) } else { vec![f64::INFINITY; n_in] };
    let mut fold = Fold { node: refs.fold_nodes(n_in, prm.fold_deg), factor: if prm.fold_deg > 0.0 { prm.fold_factor.clamp(0.05, 1.0) } else { 1.0 } };
    refs.set_folds(&fold.node);
    let mut hold: Vec<bool> = (0..n_in).map(|i| (on_boundary[i] && !prm.slide_boundary) || fixed[i]).collect();
    let held_nodes = hold.iter().filter(|&&h| h).count();
    let q0 = all_exact(&x0, &t_in);
    let before = summary(&q0, &t_in, density, &gap, &fold, prm);
    let volume_before = volumes(&q0, density);
    let clean = prm.clean();

    let mut x = x0.clone();
    let mut t = t_in.clone();
    let mut d = density.to_vec();
    let mut centres: Vec<[f64; 3]> = Vec::new();
    let mut rounds: Vec<RoundReport> = Vec::new();
    let mut stop = format!("max_rounds ({})", prm.max_rounds);
    for rnd in 1..=prm.max_rounds {
        let q = all_exact(&x, &t);
        let bad: Vec<bool> = q.iter().zip(&t).zip(&d).map(|((e, c), r)| bad_at(e, c, *r == prm.matrix_density, &gap, &fold, &prm.lim) && !c.iter().all(|&n| hold[n as usize])).collect();
        let n_bad = bad.iter().filter(|&&b| b).count();
        let half2 = (0.5 * prm.radius).powi(2);
        let elig: Vec<u32> = (0..t.len())
            .filter(|&i| {
                if !bad[i] {
                    return false;
                }
                let p = pts(&x, &t[i]);
                let c = [(p[0][0] + p[1][0] + p[2][0] + p[3][0]) / 4.0, (p[0][1] + p[1][1] + p[2][1] + p[3][1]) / 4.0, (p[0][2] + p[1][2] + p[2][2] + p[3][2]) / 4.0];
                centres.iter().all(|e| (e[0] - c[0]).powi(2) + (e[1] - c[1]).powi(2) + (e[2] - c[2]).powi(2) > half2)
            })
            .map(|i| i as u32)
            .collect();
        if elig.is_empty() {
            stop = if n_bad == 0 { "no bad cell left".into() } else { format!("{n_bad} bad cells left, none can seed a patch") };
            eprintln!("[tet-repair local] round {rnd}: {stop}");
            break;
        }
        let jobs = choose_patches(&x, &t, &d, &hold, &bad, &elig, prm, &refs, &on_free, &gap, &fold);
        let patch_cells: usize = jobs.iter().map(|j| j.cells.len()).sum();
        eprintln!("[tet-repair local] round {rnd}: {n_bad} bad cells ({} can seed), {} patches, {patch_cells} cells in them", elig.len(), jobs.len());
        let results: Vec<_> = jobs.par_iter().map(|j| clean_patch(&j.x, &j.t, &j.reg, &j.fixed, &j.surf, &clean)).collect();
        let mut keep = vec![true; t.len()];
        let mut new_t: Vec<[u32; 4]> = Vec::new();
        let mut new_d: Vec<i64> = Vec::new();
        let mut reports = Vec::with_capacity(jobs.len());
        for (k, (job, res)) in jobs.iter().zip(results).enumerate() {
            let name = format!("r{rnd}p{}", k + 1);
            let (xn, tn, rn, info) = match res {
                Ok(v) => v,
                Err(why) => {
                    centres.push(job.centre);
                    eprintln!("[tet-repair local]   {name}: FAILED {why}; patch left as it was");
                    reports.push(PatchReport { name, centre: job.centre, cells_in: job.cells.len(), cells_out: job.cells.len(), bad_in: job.bad_in, bad_out: job.bad_in, failed: Some(why), info: None });
                    continue;
                }
            };
            if job.fixed.iter().enumerate().any(|(l, &f)| f && xn[l] != job.x[l]) {
                return Err(RustMsptError::InvalidConfig(format!("tet-repair local: a border node of patch {name} moved")));
            }
            let base = x.len() as u32;
            let n_loc = job.nodes.len();
            for (l, &n) in job.nodes.iter().enumerate() {
                x[n as usize] = xn[l];
            }
            x.extend_from_slice(&xn[n_loc..]);
            hold.resize(x.len(), false);
            on_free.extend_from_slice(&info.new_free_nodes);
            gap.extend_from_slice(&info.new_gaps);
            fold.node.extend_from_slice(&info.new_folds);
            let glob = |l: u32| if (l as usize) < n_loc { job.nodes[l as usize] } else { base + (l - n_loc as u32) };
            let mut bad_out = 0;
            for (c, r) in tn.iter().zip(&rn) {
                let cg = c.map(glob);
                bad_out += usize::from(bad_at(&exact(&pts(&xn, c)), &cg, *r == prm.matrix_density, &gap, &fold, &prm.lim));
                new_t.push(cg);
                new_d.push(*r);
            }
            for &i in &job.cells {
                keep[i as usize] = false;
            }
            // a patch that removed no bad cell is not seeded there again; one that did may be (v3: retry while it pays)
            if !prm.retry || bad_out >= job.bad_in {
                centres.push(job.centre);
            }
            reports.push(PatchReport { name, centre: job.centre, cells_in: job.cells.len(), cells_out: tn.len(), bad_in: job.bad_in, bad_out, failed: None, info: Some(info) });
        }
        let mut t2: Vec<[u32; 4]> = Vec::with_capacity(t.len() + new_t.len());
        let mut d2: Vec<i64> = Vec::with_capacity(t.len() + new_t.len());
        for i in 0..t.len() {
            if keep[i] {
                t2.push(t[i]);
                d2.push(d[i]);
            }
        }
        t2.extend(new_t);
        d2.extend(new_d);
        t = t2;
        d = d2;
        let qa = all_exact(&x, &t);
        let bad_after = qa.iter().zip(&t).zip(&d).filter(|((e, c), r)| bad_at(e, c, **r == prm.matrix_density, &gap, &fold, &prm.lim) && !c.iter().all(|&n| hold[n as usize])).count();
        let wall = t0.elapsed().as_secs_f64();
        eprintln!("[tet-repair local] round {rnd} done: bad cells {n_bad} -> {bad_after}; wall {wall:.1} s");
        rounds.push(RoundReport { round: rnd, bad_before: n_bad, bad_after, can_seed: elig.len(), patch_cells, patches: reports, seconds_wall: wall });
        if wall > prm.total_seconds {
            stop = format!("total_seconds ({})", prm.total_seconds);
            eprintln!("[tet-repair local] stopped by the total time cap ({} s)", prm.total_seconds);
            break;
        }
    }

    let q1 = all_exact(&x, &t);
    let after = summary(&q1, &t, &d, &gap, &fold, prm);
    let volume_after = volumes(&q1, &d);
    let (boundary, nonmanifold, _) = face_counts(&sorted_faces(&t), x.len());
    let moved: Vec<bool> = (0..x.len()).map(|i| i >= n_in || x[i] != x0[i]).collect();
    let mut old_keys: Vec<[u32; 4]> = t_in
        .iter()
        .map(|c| {
            let mut k = *c;
            k.sort_unstable();
            k
        })
        .collect();
    old_keys.par_sort_unstable();
    let is_old: Vec<bool> = t
        .par_iter()
        .map(|c| {
            let mut k = *c;
            k.sort_unstable();
            !c.iter().any(|&n| moved[n as usize]) && old_keys.binary_search(&k).is_ok()
        })
        .collect();
    let n_old = is_old.iter().filter(|&&o| o).count();
    let report = LocalReport {
        params: *prm,
        held_nodes,
        rounds,
        before,
        after,
        nodes_in: n_in,
        nodes_out: x.len(),
        input_nodes_moved: moved[..n_in].iter().filter(|&&m| m).count(),
        nonmanifold_faces: nonmanifold,
        boundary_faces_in: boundary_in,
        boundary_faces: boundary,
        cells_replaced: m_in - n_old,
        cells_new: t.len() - n_old,
        volume_before,
        volume_after,
        stop,
        seconds: t0.elapsed().as_secs_f64(),
    };
    Ok(LocalRepaired { points: x, tets: t, density: d, is_old, report })
}
