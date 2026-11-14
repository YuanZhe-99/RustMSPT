// Clean-up of one patch (tet-repair mode: local): short-edge collapses, collapses and flips of the worst cells,
// node moves along the node's own surface, rescue bisection. Surface nodes (region interfaces, free faces) sit on the
// reference surface of the input (refsurf) and their triangles keep its geometry (geom_ok); the best state seen is returned. Port of the --no-merge path of merge_seam in
// Cohesive-Layer-Simulation code/mesh/seam_local_cut.py.

use super::patch::{Crit, LocalPatch, LFACES};
use super::refsurf::{RefSurface, VOID};
use crate::geometry::closest::closest_on_triangle;
use crate::geometry::tet_smooth::quality::{cross, exact, norm, sub, EDGES};
use std::time::Instant;

// AI-FUNC-SUMMARY: Parameters of one patch's clean-up (the prototype's defaults scaled to the AR limit); carries no behaviour.
#[derive(Clone, Copy, Debug)]
pub struct CleanParams {
    pub qlimit: f64,
    pub qbad: f64,
    pub qfloor: f64,
    pub qsmooth: f64,
    pub qhard: f64,
    pub min_dihedral: f64,
    pub min_height: f64,
    pub beta: f64,
    pub hmax: f64,
    pub rescue: usize,
    // how far from the cells below qbad the clean-up acts: nodes within this many rings of cells (0: the bad cells' own nodes;
    // usize::MAX: the whole patch, as v2). Short-edge collapses and node moves outside are not tried.
    pub rings: usize,
    // largest ring of cells round an edge that edge removal takes (4: off, only the 3-2 and 4-4 flips; at most 7)
    pub max_ring: usize,
    // hold the nodes of seams (faces between two non-matrix regions) as v2 did
    pub hold_seams: bool,
    pub passes: usize,
    pub tol_wall: f64,
    pub tol_free: f64,
    // tolerance of free triangles at a fold of the free surface (<= tol_free: no extra room)
    pub tol_fold: f64,
    pub surface_swap: bool,
    // factor (<= 1; 1: off) on the thresholds of matrix cells at a free-face fold
    pub fold_factor: f64,
    pub seconds: f64,
    pub max_growth: f64,
    pub matrix: i64,
}

impl CleanParams {
    // AI-FUNC-SUMMARY: The prototype's clean-up parameters for an AR limit, a hard AR ceiling and the two optional thresholds (qbad = qfloor = 1.05 / limit, qsmooth = 1.65 / limit, beta 0.3, hmax 0.6, 6 rescue rounds, 30 passes, surface and free-face tolerance 0.0002); returns CleanParams; side effects: none.
    pub fn new(limit: f64, ceiling: f64, min_dihedral: f64, min_height: f64) -> Self {
        let ql = 1.0 / limit;
        CleanParams {
            qlimit: ql,
            qbad: 1.05 * ql,
            qfloor: 1.05 * ql,
            qsmooth: 1.65 * ql,
            qhard: 1.0 / ceiling,
            min_dihedral,
            min_height,
            beta: 0.3,
            hmax: 0.6,
            rescue: 6,
            rings: usize::MAX,
            max_ring: 7,
            hold_seams: false,
            passes: 30,
            tol_wall: 0.0002,
            tol_free: 0.0002,
            tol_fold: 0.0,
            surface_swap: false,
            fold_factor: 1.0,
            seconds: 600.0,
            max_growth: 6.0,
            matrix: 1000,
        }
    }
}

// AI-FUNC-SUMMARY: One clean-up pass as reported: cells, operations, worst values, whether it counted as an improvement; carries no behaviour.
#[derive(Clone, Debug, serde::Serialize)]
pub struct PassInfo {
    pub pass: usize,
    pub cells: usize,
    pub collapses: usize,
    pub flips: usize,
    pub smooth_moves: usize,
    pub over_limit: usize,
    pub ar_max: Option<f64>,
    pub dihedral_min: f64,
    pub height_min: f64,
    pub improved: bool,
}

// AI-FUNC-SUMMARY: What one patch's clean-up did: passes, rescue rounds, operation counts, size reference, the per-pass trend, seconds, whether the time cap stopped it; carries no behaviour.
#[derive(Clone, Debug, serde::Serialize)]
pub struct CleanInfo {
    pub passes: usize,
    pub rescue_rounds: usize,
    pub collapses: usize,
    pub flips: usize,
    pub splits: usize,
    pub smooth_moves: usize,
    pub surface_swaps: usize,
    pub h0: f64,
    pub cells_in: usize,
    pub cells_out: usize,
    pub wall_faces: usize,
    pub wall_nodes: usize,
    pub interface_nodes_fixed: usize,
    #[serde(skip)]
    pub new_free_nodes: Vec<bool>,
    #[serde(skip)]
    pub new_gaps: Vec<f64>,
    #[serde(skip)]
    pub new_folds: Vec<bool>,
    pub trend: Vec<PassInfo>,
    pub seconds: f64,
    pub stopped_by_time: bool,
    pub stopped_by_growth: bool,
}

// AI-FUNC-SUMMARY: A cleaned patch: positions, cells, region per cell and the clean-up's info; carries no behaviour.
pub type Cleaned = (Vec<[f64; 3]>, Vec<[u32; 4]>, Vec<i64>, CleanInfo);

// AI-FUNC-SUMMARY: The 26 unit directions of the pattern search, in the prototype's order (x, y, z each over -1, 0, 1); returns Vec<[f64; 3]>; side effects: none.
fn dirs() -> Vec<[f64; 3]> {
    let mut out = Vec::with_capacity(26);
    for x in [-1.0, 0.0, 1.0f64] {
        for y in [-1.0, 0.0, 1.0f64] {
            for z in [-1.0, 0.0, 1.0f64] {
                if x != 0.0 || y != 0.0 || z != 0.0 {
                    let l = (x * x + y * y + z * z).sqrt();
                    out.push([x / l, y / l, z / l]);
                }
            }
        }
    }
    out
}

// AI-FUNC-SUMMARY:
// Purpose: Find the surface nodes of a fresh patch: a node with a face between two regions or a free face is a wall node. A wall node is
//   fixed when its surface triangles do not form a manifold fan; a node on more than one kind of surface (a triple line) is a line node
//   (v3: not moved, collapsed only along the line; with hold_seams it is fixed as in v2).
//   A node inside a seam (faces between the same two non-matrix regions only) is free to move on the seam (v3).
// Inputs: the patch, the matrix region label.
// Returns: (wall nodes, nodes newly fixed).
// Side effects: Sets wall and fix flags on the patch.
pub fn tag_walls(p: &mut LocalPatch, matrix: i64, hold_seams: bool) -> (usize, usize) {
    let (mut walls, mut fixed) = (0, 0);
    for n in 0..p.x.len() as u32 {
        if p.n2t[n as usize].is_empty() {
            continue;
        }
        let pairs = p.node_pairs(n);
        if pairs.is_empty() {
            continue;
        }
        p.wall[n as usize] = true;
        walls += 1;
        if p.fix[n as usize] {
            continue;
        }
        let seam = hold_seams && pairs.iter().any(|q| q.0 != VOID && q.0 != matrix && q.1 != matrix);
        if pairs.len() > 1 && !hold_seams {
            // a line node: never moved (smooth skips it), collapsed only along an edge that lies in every surface it is on
            p.line[n as usize] = true;
            fixed += 1;
        } else if pairs.len() > 1 || seam || !p.fan(&[n], matrix).2 {
            p.fix[n as usize] = true;
            fixed += 1;
        }
    }
    (walls, fixed)
}

type Tri = [[f64; 3]; 3];

// AI-FUNC-SUMMARY: Surface triangles at the given nodes as positions, with their free flags and the manifold flag (see LocalPatch::fan); returns (Vec<Tri>, Vec<bool>, bool); side effects: none.
fn fan_pts(p: &LocalPatch, nodes: &[u32], matrix: i64) -> (Vec<Tri>, Vec<bool>, bool) {
    let (g, f, m) = p.fan(nodes, matrix);
    (g.iter().map(|t| [p.x[t[0] as usize], p.x[t[1] as usize], p.x[t[2] as usize]]).collect(), f, m)
}

// AI-FUNC-SUMMARY: Unit normal of a triangle (zero for a degenerate one); returns [f64; 3]; side effects: none.
fn tri_normal(t: &Tri) -> [f64; 3] {
    let n = cross(&sub(&t[1], &t[0]), &sub(&t[2], &t[0]));
    let l = norm(&n);
    if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { n }
}

// AI-FUNC-SUMMARY: Unit mean normal of triangles, area weighted (None when it vanishes); returns Option<[f64; 3]>; side effects: none.
fn mean_normal(tris: &[Tri]) -> Option<[f64; 3]> {
    let mut s = [0.0; 3];
    for t in tris {
        let n = cross(&sub(&t[1], &t[0]), &sub(&t[2], &t[0]));
        for d in 0..3 {
            s[d] += n[d];
        }
    }
    let l = norm(&s);
    (l > 0.0).then(|| [s[0] / l, s[1] / l, s[2] / l])
}

// AI-FUNC-SUMMARY: Largest distance of the triangles' probes (centre, edge midpoints, three inner points) to the smooth reference surface (inf when a probe finds none); returns f64; side effects: none.
fn deviation(refs: &RefSurface, tris: &[Tri], free: &[bool]) -> f64 {
    const W: [[f64; 3]; 7] = [
        [1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0],
        [0.5, 0.5, 0.0],
        [0.0, 0.5, 0.5],
        [0.5, 0.0, 0.5],
        [2.0 / 3.0, 1.0 / 6.0, 1.0 / 6.0],
        [1.0 / 6.0, 2.0 / 3.0, 1.0 / 6.0],
        [1.0 / 6.0, 1.0 / 6.0, 2.0 / 3.0],
    ];
    let mut worst = 0.0f64;
    for (t, &fr) in tris.iter().zip(free) {
        let n = tri_normal(t);
        for w in &W {
            let q = [
                w[0] * t[0][0] + w[1] * t[1][0] + w[2] * t[2][0],
                w[0] * t[0][1] + w[1] * t[1][1] + w[2] * t[2][1],
                w[0] * t[0][2] + w[1] * t[1][2] + w[2] * t[2][2],
            ];
            match refs.project(&q, fr, Some(&n)) {
                Some(r) => worst = worst.max(r.1),
                None => return f64::INFINITY,
            }
        }
    }
    worst
}

// AI-FUNC-SUMMARY: Distance of a point to a set of triangles (inf for none); returns f64; side effects: none.
fn dist_tris(q: &[f64; 3], tris: &[Tri]) -> f64 {
    let mut best = f64::INFINITY;
    for t in tris {
        let c = closest_on_triangle(q, &t[0], &t[1], &t[2]);
        best = best.min(norm(&sub(q, &c)));
    }
    best
}

// AI-FUNC-SUMMARY:
// Purpose: Decide whether replacing the surface triangles `old` by `new` (same outline) keeps the geometry.
// Inputs: the reference surface, the triangles before and after with their free flags, the tolerance.
// Returns: true when (forward) the new triangles' probes are within max(tol, the old triangles' worst) of the smooth reference surface and
//   (reverse) every reference node in the triangles' box is within max(tol, its distance to the old triangles) of the new ones.
// Side effects: None.
// Notes: Both tests are "no worse than before or within tol", so repeated changes cannot add up. The reverse test is what keeps a bump of
//   a rough surface: its apex is a reference node and the new triangles may not leave it.
fn geom_ok(refs: &RefSurface, old: &(Vec<Tri>, Vec<bool>), new: &(Vec<Tri>, Vec<bool>), prm: &CleanParams) -> bool {
    // a fan is of one kind (a node on both an interface and a free face is fixed); a mixed one gets the tighter tolerance
    let all_free = old.1.iter().chain(&new.1).all(|&f| f);
    let mut tol = if all_free { prm.tol_free } else { prm.tol_wall.min(prm.tol_free) };
    if new.0.is_empty() || old.0.is_empty() {
        return new.0.is_empty() && old.0.is_empty();
    }
    if all_free && prm.tol_fold > tol && !refs.fold_pts.is_empty() {
        // free triangles at a fold of the free surface get the fold tolerance (a kink there is the mesh's, it may be flattened)
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for q in old.0.iter().chain(&new.0).flatten() {
            for d in 0..3 {
                lo[d] = lo[d].min(q[d]);
                hi[d] = hi[d].max(q[d]);
            }
        }
        if refs.fold_in(&lo, &hi) {
            tol = prm.tol_fold;
        }
    }
    let d_old = deviation(refs, &old.0, &old.1);
    let d_new = deviation(refs, &new.0, &new.1);
    if !(d_new <= tol.max(d_old * (1.0 + 1e-9))) {
        return false;
    }
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for t in old.0.iter().chain(&new.0) {
        for q in t {
            for d in 0..3 {
                lo[d] = lo[d].min(q[d] - tol);
                hi[d] = hi[d].max(q[d] + tol);
            }
        }
    }
    for kind in [false, true] {
        let o: Vec<Tri> = old.0.iter().zip(&old.1).filter(|e| *e.1 == kind).map(|e| *e.0).collect();
        let n: Vec<Tri> = new.0.iter().zip(&new.1).filter(|e| *e.1 == kind).map(|e| *e.0).collect();
        if o.is_empty() && n.is_empty() {
            continue;
        }
        for r in refs.nodes_in(kind, &lo, &hi) {
            let (a, b) = (dist_tris(&r, &o), dist_tris(&r, &n));
            if !(b <= tol.max(a * (1.0 + 1e-9) + 1e-12)) {
                return false;
            }
        }
    }
    true
}

// AI-FUNC-SUMMARY: Median edge length of the matrix cells of the patch (every cell's six edges; all cells when there is no matrix cell); returns f64; side effects: none.
pub fn size_reference(p: &LocalPatch, matrix: i64) -> f64 {
    let collect = |only: bool| {
        let mut l = Vec::new();
        for (i, t) in p.tets.iter().enumerate() {
            if p.alive[i] && (!only || p.reg[i] == matrix) {
                for e in &EDGES {
                    l.push(p.length(t[e[0]], t[e[1]]));
                }
            }
        }
        l
    };
    let mut l = collect(true);
    if l.is_empty() {
        l = collect(false);
    }
    if l.is_empty() {
        return 0.0;
    }
    l.sort_unstable_by(f64::total_cmp);
    let n = l.len();
    if n % 2 == 1 { l[n / 2] } else { 0.5 * (l[n / 2 - 1] + l[n / 2]) }
}

// AI-FUNC-SUMMARY:
// Purpose: Decide a collapse u -> v from the cells it moved.
// Inputs: the patch after the collapse, the moved cells, (worst q of the surviving cells, of the whole star) before, parameters,
//   improve (true: the worst cell of the star must get better; false: it may not fall below min(0.9 x before, qfloor)),
//   the node v, the surface triangles at u and v before the collapse (None when u is not a wall node), the reference surface.
// Returns: true to keep the collapse.
// Side effects: None.
// Notes: Refuses a face shared by more than two cells, a face between two regions whose nodes are not all wall nodes, a face at v between
//   two non-matrix regions unless the removed node was on that seam (`upairs`, its region pairs before), and, for a wall node u, surface triangles at v that are not a manifold fan or do not keep the geometry (geom_ok).
#[allow(clippy::too_many_arguments)]
fn check(p: &LocalPatch, moved: &[u32], qold: (f64, f64), prm: &CleanParams, improve: bool, v: u32, pre: Option<&(Vec<Tri>, Vec<bool>)>, refs: &RefSurface, upairs: &[(i64, i64)]) -> bool {
    let mut qn = f64::INFINITY;
    for &i in moved {
        qn = qn.min(p.q(&p.tets[i as usize], p.reg[i as usize]));
    }
    if moved.is_empty() {
        qn = 1.0;
    }
    if improve {
        if qn <= qold.1 || qn.is_nan() {
            return false;
        }
    } else if qn < (0.9 * qold.0).min(prm.qfloor) {
        return false;
    }
    for &i in moved {
        let t = p.tets[i as usize];
        let r = p.reg[i as usize];
        for f in &LFACES {
            let g = [t[f[0]], t[f[1]], t[f[2]]];
            let other = p.across(i, &g);
            if other.len() > 1 {
                return false;
            }
            if let Some(&j) = other.first() {
                let r2 = p.reg[j as usize];
                // a face between two non-matrix regions is kept only where the removed node was on that seam already (a film is never closed)
                let seam_new = r != prm.matrix && r2 != prm.matrix && g.contains(&v) && !upairs.contains(&if r < r2 { (r, r2) } else { (r2, r) });
                if r2 != r && (seam_new || !g.iter().all(|&n| p.wall[n as usize])) {
                    return false;
                }
            }
        }
    }
    if let Some(old) = pre {
        let (tris, free, manifold) = fan_pts(p, &[v], prm.matrix);
        if !manifold || !geom_ok(refs, old, &(tris, free), prm) {
            return false;
        }
    }
    true
}

// AI-FUNC-SUMMARY: Try the surface edge swap u-v (LocalPatch::surface_swap) and keep it only when the two new surface triangles form manifold fans and keep the geometry (geom_ok against the two old ones); returns true when done; side effects: edits the patch on success.
fn try_surface_swap(p: &mut LocalPatch, u: u32, v: u32, prm: &CleanParams, refs: &RefSurface) -> bool {
    if !(p.wall[u as usize] && p.wall[v as usize]) {
        return false;
    }
    let on = |p: &LocalPatch, x: u32, y: u32| -> (Vec<Tri>, Vec<bool>) {
        let (g, f, _) = p.fan(&[x], prm.matrix);
        let keep: Vec<usize> = (0..g.len()).filter(|&k| g[k].contains(&y)).collect();
        (keep.iter().map(|&k| [p.x[g[k][0] as usize], p.x[g[k][1] as usize], p.x[g[k][2] as usize]]).collect(), keep.iter().map(|&k| f[k]).collect())
    };
    let old = on(p, u, v);
    if old.0.len() != 2 {
        return false;
    }
    p.surface_swap(u, v, |q, a, b| {
        let new = on(q, a, b);
        new.0.len() == 2 && q.fan(&[u, v, a, b], prm.matrix).2 && geom_ok(refs, &old, &new, prm)
    })
}

// AI-FUNC-SUMMARY: Try the collapse a -> b with the quality, topology and geometry checks of `check`; returns true when done; side effects: edits the patch on success.
fn try_collapse(p: &mut LocalPatch, a: u32, b: u32, prm: &CleanParams, improve: bool, refs: &RefSurface) -> bool {
    if p.fix[a as usize] || (p.wall[a as usize] && !p.wall[b as usize]) {
        return false;
    }
    let pre = p.wall[a as usize].then(|| {
        let (t, f, _) = fan_pts(p, &[a, b], prm.matrix);
        (t, f)
    });
    let upairs = p.node_pairs(a);
    p.collapse(a, b, |q, m, qo| check(q, m, qo, prm, improve, b, pre.as_ref(), refs, &upairs))
}

// AI-FUNC-SUMMARY:
// Purpose: Move the nodes of poor stars towards the mean of their neighbours when that raises the star's worst q; a wall node is put on the
//   smooth reference surface and moves only when its surface triangles keep the geometry (geom_ok).
// Inputs: the patch, the reference surface, parameters, the pattern-search directions.
// Returns: number of nodes moved.
// Side effects: Moves nodes (never a fixed one, and with `active` only the flagged ones and nodes added since); counts them in ops.smooth.
// Notes: Nodes in index order, each seeing the moves before it. A star whose worst q stays below qbad is searched by a shrinking
//   pattern (26 directions, steps 0.3 / 0.15 / 0.07 / 0.03 of the mean neighbour distance, up to three moves per step).
fn smooth(p: &mut LocalPatch, refs: &RefSurface, prm: &CleanParams, dirs: &[[f64; 3]], active: Option<&[bool]>) -> usize {
    let mut n_moved = 0;
    for n in 0..p.x.len() {
        if p.n2t[n].is_empty() || p.fix[n] || p.line[n] || active.is_some_and(|a| n < a.len() && !a[n]) {
            continue;
        }
        let star: Vec<([u32; 4], i64)> = p.star(n as u32).iter().map(|&i| (p.tets[i as usize], p.reg[i as usize])).collect();
        let qb = p.min_q(&star, 1.0);
        if qb >= prm.qsmooth {
            continue;
        }
        let on_wall = p.wall[n];
        let free = p.bnd[n];
        let fan = if on_wall { p.fan(&[n as u32], prm.matrix) } else { (Vec::new(), Vec::new(), true) };
        let fan_now = |p: &LocalPatch| -> (Vec<Tri>, Vec<bool>) {
            (fan.0.iter().map(|t| [p.x[t[0] as usize], p.x[t[1] as usize], p.x[t[2] as usize]]).collect(), fan.1.clone())
        };
        let hint = if on_wall { mean_normal(&fan_now(p).0) } else { None };
        if on_wall && hint.is_none() {
            continue;
        }
        let mut nbr = p.neighbours(n as u32);
        if on_wall {
            let w: Vec<u32> = nbr.iter().copied().filter(|&m| p.wall[m as usize]).collect();
            if !w.is_empty() {
                nbr = w;
            }
        }
        let mut tgt = [0.0; 3];
        for &m in &nbr {
            for (a, b) in tgt.iter_mut().zip(&p.x[m as usize]) {
                *a += b;
            }
        }
        for a in tgt.iter_mut() {
            *a /= nbr.len() as f64;
        }
        let old = p.x[n];
        let trial = |p: &mut LocalPatch, cands: &[[f64; 3]], mut best: f64| -> (f64, Option<[f64; 3]>) {
            let back = p.x[n];
            let old = if on_wall { Some(fan_now(p)) } else { None };
            let mut pbest = None;
            for c in cands {
                let c = if on_wall {
                    match refs.project(c, free, hint.as_ref()) {
                        Some(w) => w.0,
                        None => continue,
                    }
                } else {
                    *c
                };
                p.x[n] = c;
                let qn = p.min_q(&star, 1.0);
                if qn > best {
                    if let Some(o) = &old {
                        if !geom_ok(refs, o, &fan_now(p), prm) {
                            continue;
                        }
                    }
                    best = qn;
                    pbest = Some(c);
                }
            }
            p.x[n] = pbest.unwrap_or(back);
            (best, pbest)
        };
        let cands: Vec<[f64; 3]> = [1.0, 0.5, 0.25].iter().map(|f| [old[0] + f * (tgt[0] - old[0]), old[1] + f * (tgt[1] - old[1]), old[2] + f * (tgt[2] - old[2])]).collect();
        let (mut best, mut pbest) = trial(p, &cands, qb + 0.02 * qb.abs());
        if best < prm.qbad {
            let mut d = 0.0;
            for &m in &nbr {
                d += norm(&sub(&p.x[m as usize], &old));
            }
            d /= nbr.len() as f64;
            'steps: for f in [0.3, 0.15, 0.07, 0.03] {
                for _ in 0..3 {
                    let here = p.x[n];
                    let cands: Vec<[f64; 3]> = dirs.iter().map(|e| [here[0] + f * d * e[0], here[1] + f * d * e[1], here[2] + f * d * e[2]]).collect();
                    let floor = best.max(qb);
                    let (b2, p2) = trial(p, &cands, floor + 0.01 * floor.abs());
                    if p2.is_none() {
                        continue 'steps;
                    }
                    best = b2;
                    pbest = p2;
                }
            }
        }
        if pbest.is_some() {
            n_moved += 1;
        }
    }
    p.ops.smooth += n_moved;
    n_moved
}

// Lateral size wanted in a thin film, as a multiple of the film's thickness.
pub const FILM_SIZE: f64 = 3.0;

// AI-FUNC-SUMMARY: Size reference of an edge: h0, lowered to FILM_SIZE x the matrix thickness at its ends in a thin film; returns f64; side effects: none.
#[inline]
fn local_size(p: &LocalPatch, u: u32, v: u32, h0: f64) -> f64 {
    h0.min(FILM_SIZE * p.gap[u as usize].min(p.gap[v as usize]))
}

// AI-FUNC-SUMMARY: Worst values over the live cells: cells over a threshold (an inverted cell is over any), AR max (inf with an inverted cell), dihedral min (deg), height min; returns (usize, f64, f64, f64); side effects: none.
pub fn region_quality(p: &LocalPatch, prm: &CleanParams) -> (usize, f64, f64, f64) {
    let (mut over, mut ar, mut dm, mut h) = (0usize, 0.0f64, f64::INFINITY, f64::INFINITY);
    for (i, t) in p.tets.iter().enumerate() {
        if !p.alive[i] {
            continue;
        }
        let e = exact(&p.pts(t));
        let a = if e.v > 0.0 { e.ar } else { f64::INFINITY };
        let s = p.strict_of(t, p.reg[i]);
        if a > s / prm.qlimit || !a.is_finite() || (prm.min_dihedral > 0.0 && s * e.dmin < prm.min_dihedral) || (prm.min_height > 0.0 && s * e.h < p.height_target(t, p.reg[i], prm.min_height)) {
            over += 1;
        }
        ar = ar.max(a);
        dm = dm.min(e.dmin);
        h = h.min(e.h);
    }
    (over, ar, dm, h)
}

// AI-FUNC-SUMMARY: Per node whether it is within prm.rings rings of cells of a live cell with q < qbad (None for the whole patch, rings = usize::MAX); returns Option<Vec<bool>>; side effects: none.
fn active_nodes(p: &LocalPatch, prm: &CleanParams) -> Option<Vec<bool>> {
    if prm.rings == usize::MAX {
        return None;
    }
    let mut on = vec![false; p.x.len()];
    for (i, t) in p.tets.iter().enumerate() {
        if p.alive[i] && p.q(t, p.reg[i]) < prm.qbad {
            for &n in t {
                on[n as usize] = true;
            }
        }
    }
    for _ in 0..prm.rings {
        let prev = on.clone();
        for (i, t) in p.tets.iter().enumerate() {
            if p.alive[i] && t.iter().any(|&n| prev[n as usize]) {
                for &n in t {
                    on[n as usize] = true;
                }
            }
        }
    }
    Some(on)
}

// AI-FUNC-SUMMARY: Number of live cells over the hard AR ceiling or not positive; returns usize; side effects: none.
fn hard_count(p: &LocalPatch, prm: &CleanParams) -> usize {
    (0..p.tets.len()).filter(|&i| p.alive[i] && !(p.q_ar(&p.tets[i]) >= prm.qhard)).count()
}

// AI-FUNC-SUMMARY: Live cells as (q, id), worst first (ties by id); returns Vec<(f64, u32)>; side effects: none.
fn worst_first(p: &LocalPatch) -> Vec<(f64, u32)> {
    let mut v: Vec<(f64, u32)> = (0..p.tets.len()).filter(|&i| p.alive[i]).map(|i| (p.q(&p.tets[i], p.reg[i]), i as u32)).collect();
    v.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    v
}

// AI-FUNC-SUMMARY: What a patch knows of the mesh's surfaces: the reference triangles near it, per node whether it lies on a free face of the whole mesh, and the faces that only look free inside the patch; carries no behaviour.
#[derive(Clone, Debug, Default)]
pub struct PatchSurface {
    pub refs: RefSurface,
    pub bnd: Vec<bool>,
    pub closed: Vec<[u32; 3]>,
    pub gap: Vec<f64>,
    // per node: on a fold of a free face (empty: none)
    pub fold: Vec<bool>,
}

impl PatchSurface {
    // AI-FUNC-SUMMARY: A patch with no free face: the reference surface is built from the patch's own region interfaces; returns PatchSurface; side effects: none.
    pub fn closed_patch(x: &[[f64; 3]], tets: &[[u32; 4]], reg: &[i64], matrix: i64) -> Self {
        let (all, _) = RefSurface::build(x, tets, reg, matrix, 30.0, 0.0002, 0.0002);
        let refs = RefSurface::new(all.tris.into_iter().filter(|t| !t.free).collect());
        PatchSurface { refs, bnd: vec![false; x.len()], closed: Vec::new(), gap: vec![f64::INFINITY; x.len()], fold: Vec::new() }
    }
}

// AI-FUNC-SUMMARY: Renumber a patch so that added nodes no live cell uses are gone (input nodes keep their rows); returns LocalPatch; side effects: none.
fn drop_unused(p: LocalPatch, n_in: usize) -> LocalPatch {
    let mut map = vec![u32::MAX; p.x.len()];
    let mut q = LocalPatch::new(&[], &[], &[], &[]);
    q.crit = p.crit;
    q.ops = p.ops;
    q.closed = p.closed.clone();
    q.film = p.film;
    q.strict = p.strict;
    for n in 0..p.x.len() {
        if n < n_in || !p.n2t[n].is_empty() {
            map[n] = q.x.len() as u32;
            q.x.push(p.x[n]);
            q.n2t.push(Vec::new());
            q.fix.push(p.fix[n]);
            q.wall.push(p.wall[n]);
            q.bnd.push(p.bnd[n]);
            q.gap.push(p.gap[n]);
            q.fold.push(p.fold[n]);
            q.keep.push(p.keep[n]);
            q.line.push(p.line[n]);
        }
    }
    for i in 0..p.tets.len() {
        if p.alive[i] {
            q.add(p.tets[i].map(|n| map[n as usize]), p.reg[i]);
        }
    }
    q
}

// AI-FUNC-SUMMARY:
// Purpose: Bisect the edge a-b; on a surface (interface or free face) the new node is put on the smooth reference surface.
// Inputs: the patch, the edge, the reference surface, parameters.
// Returns: true when split; false when the surface point cannot be found or a new cell would not be positive (nothing is changed then).
// Side effects: Adds a node and cells on success.
fn split_edge(p: &mut LocalPatch, a: u32, b: u32, refs: &RefSurface, prm: &CleanParams) -> bool {
    let (xa, xb) = (p.x[a as usize], p.x[b as usize]);
    let mut mid = [0.5 * (xa[0] + xb[0]), 0.5 * (xa[1] + xb[1]), 0.5 * (xa[2] + xb[2])];
    let pairs = p.face_pairs(a, b);
    if pairs.len() > 1 {
        return false;
    }
    if let Some(pr) = pairs.first() {
        let free = pr.0 == VOID;
        let (g, _, _) = p.fan(&[a], prm.matrix);
        let on_edge: Vec<Tri> = g.iter().filter(|t| t.contains(&b)).map(|t| [p.x[t[0] as usize], p.x[t[1] as usize], p.x[t[2] as usize]]).collect();
        let Some(hint) = mean_normal(&on_edge) else {
            return false;
        };
        let Some(q) = refs.project(&mid, free, Some(&hint)) else {
            return false;
        };
        mid = q.0;
        for i in p.around(a, b) {
            let t = p.tets[i as usize];
            for gone in [a, b] {
                let mut c = p.pts(&t);
                for (k, &n) in t.iter().enumerate() {
                    if n == gone {
                        c[k] = mid;
                    }
                }
                let v = crate::geometry::tet_smooth::quality::volume(&c);
                if !(v > 0.0) {
                    return false;
                }
            }
        }
    }
    p.split(a, b, mid);
    true
}

// AI-FUNC-SUMMARY:
// Purpose: Repair one patch by local operations only: per pass, collapse every edge shorter than beta x h0 (shortest first, the freer node goes),
//   collapse an edge of each cell with q < qbad when the star's worst cell gets better, flip (3-2, 2-3, 4-4, edge removal for rings up to max_ring) round those cells, then move nodes
//   (with `rings` set, short edges and node moves only within that many rings of the cells with q < qbad, so good cells elsewhere in the patch stay as they are);
//   when a pass removes no node and gains nothing measurable, bisect the longest edge (longer than hmax x h0) of the cells still below a threshold, up to `rescue` times
//   (a node added that way is not collapsed again; on a surface it is put on the reference surface).
// Inputs: local node positions, cells, region label per cell (the matrix label marks the film phase), fixed flag per node, what the patch knows of the surfaces, parameters.
// Returns: Ok((positions, cells, regions, info)) with the best state seen (fewest cells over the hard ceiling, then fewest over a threshold, then lowest AR max): input nodes keep their rows, new nodes follow (those no cell uses are dropped).
// Side effects: None beyond the returned arrays.
// Notes: A pass counts when it collapsed an edge or reached a better state. Stops after `passes`, `seconds`, or when the patch grew past max_growth
//   (the patch is a valid mesh after every pass). Deterministic unless the time cap stops it. Never returns Err (kept for the caller's interface).
pub fn clean_patch(x: &[[f64; 3]], tets: &[[u32; 4]], reg: &[i64], fixed: &[bool], surf: &PatchSurface, prm: &CleanParams) -> std::result::Result<Cleaned, String> {
    let t0 = Instant::now();
    let mut p = LocalPatch::new(x, tets, reg, fixed);
    p.bnd = surf.bnd.clone();
    p.closed = surf.closed.clone();
    p.closed.sort_unstable();
    p.gap = surf.gap.clone();
    if surf.fold.len() == x.len() {
        p.fold = surf.fold.clone();
        p.strict = prm.fold_factor.clamp(0.05, 1.0);
    }
    p.film = prm.matrix;
    let refs = &surf.refs;
    let n_in = tets.len();
    p.crit = Some(Crit { min_dihedral: prm.min_dihedral, min_height: prm.min_height, qlimit: prm.qlimit, qhard: prm.qhard });
    let (wall_nodes, seam_fixed) = tag_walls(&mut p, prm.matrix, prm.hold_seams);
    let h0 = size_reference(&p, prm.matrix);
    let dirs = dirs();
    let rank = |p: &LocalPatch, n: u32| usize::from(p.wall[n as usize]) + if p.fix[n as usize] { 10 } else if p.line[n as usize] { 5 } else { 0 };
    let mut best = region_quality(&p, prm);
    let mut best_hard = hard_count(&p, prm);
    let mut best_state = p.clone();
    let mut trend = Vec::new();
    let (mut passes, mut rescue) = (0, 0);
    let mut stopped_by_time = false;
    let mut stopped_by_growth = false;
    for pass in 1..=prm.passes {
        passes = pass;
        let (c0, f0, s0) = (p.ops.collapse, p.ops.flip, p.ops.smooth);
        let active = active_nodes(&p, prm);
        let act = |n: u32| active.as_ref().is_none_or(|a| a[n as usize]);
        let mut short: Vec<(f64, u32, u32)> = p.edges().into_iter().filter(|e| act(e.0) && act(e.1)).map(|(u, v)| (p.length(u, v), u, v)).filter(|e| e.0 < prm.beta * local_size(&p, e.1, e.2, h0)).collect();
        short.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
        for (_, u, v) in short {
            if !p.has_edge(u, v) {
                continue;
            }
            let (a, b) = if rank(&p, v) < rank(&p, u) { (v, u) } else { (u, v) };
            if !try_collapse(&mut p, a, b, prm, false, refs) {
                try_collapse(&mut p, b, a, prm, false, refs);
            }
        }
        for (qv, i) in worst_first(&p) {
            if qv >= prm.qbad {
                break;
            }
            if !p.alive[i as usize] {
                continue;
            }
            let t = p.tets[i as usize];
            let mut es: Vec<(f64, u32, u32)> = EDGES.iter().map(|e| (p.length(t[e[0]], t[e[1]]), t[e[0]], t[e[1]])).collect();
            es.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
            for (_, a, b) in es {
                if try_collapse(&mut p, a, b, prm, true, refs) || try_collapse(&mut p, b, a, prm, true, refs) {
                    break;
                }
            }
        }
        for (qv, i) in worst_first(&p) {
            if qv >= prm.qbad {
                break;
            }
            if !p.alive[i as usize] {
                continue;
            }
            let t = p.tets[i as usize];
            let _ = EDGES.iter().any(|e| p.flip32(t[e[0]], t[e[1]]))
                || LFACES.iter().any(|f| p.flip23(t[f[0]], t[f[1]], t[f[2]]))
                || EDGES.iter().any(|e| p.flip44(t[e[0]], t[e[1]]))
                || (prm.max_ring > 4 && EDGES.iter().any(|e| p.remove_edge(t[e[0]], t[e[1]], prm.max_ring)))
                || (prm.surface_swap && EDGES.iter().any(|e| try_surface_swap(&mut p, t[e[0]], t[e[1]], prm, refs)));
        }
        smooth(&mut p, refs, prm, &dirs, active.as_deref());
        let now = region_quality(&p, prm);
        let n_col = p.ops.collapse - c0;
        let hard = hard_count(&p, prm);
        // cells over the hard ceiling count first, then cells over a threshold, then AR max
        let better = hard < best_hard || (hard == best_hard && (now.0 < best.0 || (now.0 == best.0 && now.0 > 0 && now.1 < 0.99 * best.1)));
        if better {
            best = now;
            best_hard = hard;
            best_state = p.clone();
        }
        trend.push(PassInfo {
            pass,
            cells: p.live,
            collapses: n_col,
            flips: p.ops.flip - f0,
            smooth_moves: p.ops.smooth - s0,
            over_limit: now.0,
            ar_max: now.1.is_finite().then_some(now.1),
            dihedral_min: now.2,
            height_min: now.3,
            improved: better,
        });
        if n_col == 0 && !better {
            let left: Vec<u32> = (0..p.tets.len()).filter(|&i| p.alive[i] && p.q(&p.tets[i], p.reg[i]) < prm.qlimit).map(|i| i as u32).collect();
            if left.is_empty() || rescue >= prm.rescue {
                break;
            }
            rescue += 1;
            // the longest edge of every cell still bad, when longer than hmax x h0 (a thin film is not refined to its thickness)
            let mut n_sp = 0;
            for i in left {
                if !p.alive[i as usize] {
                    continue;
                }
                let t = p.tets[i as usize];
                let mut e = (f64::NEG_INFINITY, 0u32, 0u32);
                for k in &EDGES {
                    let c = (p.length(t[k[0]], t[k[1]]), t[k[0]], t[k[1]]);
                    if c.0.total_cmp(&e.0).then((c.1, c.2).cmp(&(e.1, e.2))).is_gt() {
                        e = c;
                    }
                }
                if e.0 > prm.hmax * h0 && !(p.fix[e.1 as usize] && p.fix[e.2 as usize]) && split_edge(&mut p, e.1, e.2, refs, prm) {
                    n_sp += 1;
                }
            }
            if n_sp == 0 {
                break;
            }
        }
        if t0.elapsed().as_secs_f64() > prm.seconds {
            stopped_by_time = true;
            break;
        }
        if p.live as f64 > prm.max_growth * n_in as f64 {
            // grown past the cap: stop here, the best state seen is what is returned
            stopped_by_growth = true;
            break;
        }
    }
    // the best state seen is returned (a refinement that did not pay off is dropped with its nodes)
    let (ops, last, last_hard) = (p.ops, region_quality(&p, prm), hard_count(&p, prm));
    if last_hard > best_hard || (last_hard == best_hard && (last.0 > best.0 || (last.0 == best.0 && last.1 > best.1))) {
        p = best_state;
    }
    let n_keep = (0..p.x.len()).filter(|&n| n < x.len() || !p.n2t[n].is_empty()).count();
    if n_keep < p.x.len() {
        p = drop_unused(p, x.len());
    }
    let (xo, to, ro) = p.arrays();
    let info = CleanInfo {
        passes,
        rescue_rounds: rescue,
        collapses: ops.collapse,
        flips: ops.flip,
        splits: ops.split,
        smooth_moves: ops.smooth,
        surface_swaps: ops.swap,
        h0,
        cells_in: n_in,
        cells_out: to.len(),
        wall_faces: refs.len(),
        wall_nodes,
        new_free_nodes: p.bnd[x.len()..].to_vec(),
        new_gaps: p.gap[x.len()..].to_vec(),
        new_folds: p.fold[x.len()..].to_vec(),
        interface_nodes_fixed: seam_fixed,
        trend,
        seconds: t0.elapsed().as_secs_f64(),
        stopped_by_time,
        stopped_by_growth,
    };
    Ok((xo, to, ro, info))
}
