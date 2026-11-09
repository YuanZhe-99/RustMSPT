use crate::error::{Result, RustMsptError};
use crate::geometry::closest::closest_on_triangle;
use rand::{Rng, SeedableRng};
use rayon::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const FLAT: f64 = 1e-30;
const JOINT_TRIES: usize = 20000;
const PENALTY: f64 = 1e6;

// AI-FUNC-SUMMARY: Parameters of one repair: the aspect-ratio limit, flip sweeps, how far a wall or layer node may slide, the padding density, the joint pass's tolerance and seed, the optional smallest dihedral angle (degrees) and smallest height (3 V over the largest face) a cell may have, the optional region (cells, grown by `rings` rings of node neighbours) outside which nothing changes, whether a node move must also leave the worst score round the node no higher (`no_worse`), whether edges may be collapsed (`collapse`; a node on a wall or the outer surface only along it and within `collapse_tol` of the surface left), and whether edges may be split at their middle before the other passes (`split`, with `size` the wanted edge length at each input node and `split_ratio` how much longer an edge may be); carries no behaviour.
#[derive(Debug, Clone)]
pub struct RepairParams {
    pub limit: f64,
    pub sweeps: usize,
    pub wall_tol: f64,
    pub padding: Option<i64>,
    pub joint_tol: Option<f64>,
    pub seed: u64,
    pub min_dihedral: Option<f64>,
    pub min_height: Option<f64>,
    pub region: Option<Vec<u32>>,
    pub rings: usize,
    pub no_worse: bool,
    pub collapse: bool,
    pub collapse_tol: f64,
    pub split: bool,
    pub size: Option<Vec<f64>>,
    pub split_ratio: f64,
}

impl Default for RepairParams {
    // AI-FUNC-SUMMARY: The defaults of the tet-repair subcommand: limit 10, 20 sweeps, nothing slides, no padding, seed 0, no dihedral or height threshold, the whole mesh, no splits (ratio 1.5 when on); returns RepairParams; side effects: none.
    fn default() -> Self {
        RepairParams {
            limit: 10.0,
            sweeps: 20,
            wall_tol: 0.0,
            padding: None,
            joint_tol: None,
            seed: 0,
            min_dihedral: None,
            min_height: None,
            region: None,
            rings: 1,
            no_worse: false,
            collapse: false,
            collapse_tol: 0.0,
            split: false,
            size: None,
            split_ratio: 1.5,
        }
    }
}

// AI-FUNC-SUMMARY: One flip taken: its kind ("2-3", "3-2", "4-4"), where (mean of the first replaced cell's corners) and the worst ratio before and after; carries no behaviour.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Flip {
    pub kind: String,
    pub at: [f64; 3],
    pub worst: [f64; 2],
}

// AI-FUNC-SUMMARY: One node moved: which, whether along a wall or a layer, how far, the excess before (None: inverted) and after, and whether by the joint pass; carries no behaviour.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Moved {
    pub node: u32,
    pub on_wall: bool,
    pub on_layer: bool,
    pub by: f64,
    pub excess: [Option<f64>; 2],
    pub joint: bool,
}

// AI-FUNC-SUMMARY: One edge collapsed: the node removed, the node it went onto, whether the removed node was on a wall or the outer surface, where it was and the worst score round it before and after; carries no behaviour.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Collapse {
    pub removed: u32,
    pub onto: u32,
    pub on_surface: bool,
    pub at: [f64; 3],
    pub worst: [f64; 2],
}

// AI-FUNC-SUMMARY: One edge split: its two nodes, the node added at its middle, how long it was and the length wanted there; carries no behaviour.
#[derive(Debug, Clone, serde::Serialize)]
pub struct Split {
    pub edge: [u32; 2],
    pub node: u32,
    pub length: f64,
    pub wanted: f64,
}

// AI-FUNC-SUMMARY: A cell given to the padding before the repair (flat, touching the padding): its index, former density and centre; carries no behaviour.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ToPadding {
    pub cell: u32,
    pub from: i64,
    pub at: [f64; 3],
}

// AI-FUNC-SUMMARY: What a repair did and left: the cells bad before, cells given to the padding, edges split, flips, edges collapsed, nodes moved, and the cells inverted or bad (over the limit, or under a dihedral or height threshold) after, with the worst aspect ratio, the smallest dihedral angle and the smallest height; carries no behaviour.
#[derive(Debug, Clone, serde::Serialize)]
pub struct RepairReport {
    pub bad_before: usize,
    pub to_padding: Vec<ToPadding>,
    pub splits: Vec<Split>,
    pub flips: Vec<Flip>,
    pub collapses: Vec<Collapse>,
    pub nodes_moved: Vec<Moved>,
    pub inverted_after: usize,
    pub over_limit_after: usize,
    pub ratio_max_after: f64,
    pub dihedral_min_after: f64,
    pub height_min_after: f64,
}

// AI-FUNC-SUMMARY: The repaired mesh: points (the input ones in order, then the nodes splits added), cells, densities, and the report; carries no behaviour.
pub struct Repaired {
    pub points: Vec<[f64; 3]>,
    pub tets: Vec<[u32; 4]>,
    pub density: Vec<i64>,
    pub report: RepairReport,
}

// AI-FUNC-SUMMARY: a - b; returns the 3-vector; side effects: none.
fn sub(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

// AI-FUNC-SUMMARY: a x b; returns the 3-vector; side effects: none.
fn cross(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

// AI-FUNC-SUMMARY: a . b; returns f64; side effects: none.
fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

// AI-FUNC-SUMMARY: |a|; returns f64; side effects: none.
fn norm(a: &[f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

// AI-FUNC-SUMMARY:
// Purpose: YAFEQ's aspect ratio of a tetrahedron (circumradius over three times the inradius; 1 for a regular cell) and its signed volume.
// Inputs: the four corners.
// Returns: (ratio, volume); the ratio is infinite when |volume| <= FLAT.
// Side effects: None.
// Notes: The same formula as simHelper's `yafeq_aspect_ratio` and YAFEQ's MESH_verification.
pub fn aspect_ratio(q: &[[f64; 3]; 4]) -> (f64, f64) {
    let (a, b, c, d) = (&q[0], &q[1], &q[2], &q[3]);
    let volume = dot(&cross(&sub(b, a), &sub(c, a)), &sub(d, a)) / 6.0;
    let mut area = 0.0;
    for (i, j, k) in [(0, 1, 2), (0, 1, 3), (0, 2, 3), (1, 2, 3)] {
        area += 0.5 * norm(&cross(&sub(&q[j], &q[i]), &sub(&q[k], &q[i])));
    }
    if volume.abs() <= FLAT {
        return (f64::INFINITY, volume);
    }
    let (u, v, w) = (sub(a, d), sub(b, d), sub(c, d));
    let (vw, wu, uv) = (cross(&v, &w), cross(&w, &u), cross(&u, &v));
    let (su, sv, sw) = (dot(&u, &u), dot(&v, &v), dot(&w, &w));
    let num = [
        su * vw[0] + sv * wu[0] + sw * uv[0],
        su * vw[1] + sv * wu[1] + sw * uv[1],
        su * vw[2] + sv * wu[2] + sw * uv[2],
    ];
    let circum = norm(&num) / (12.0 * volume.abs());
    let inner = 3.0 * volume.abs() / area;
    (circum / (3.0 * inner), volume)
}

// AI-FUNC-SUMMARY:
// Purpose: The smallest of the six dihedral angles of a tetrahedron, in degrees.
// Inputs: the four corners.
// Returns: the angle; 0 for a cell with a degenerate face.
// Side effects: None.
pub fn min_dihedral(q: &[[f64; 3]; 4]) -> f64 {
    let mut out = 180.0f64;
    for (i, j, k, l) in [(0, 1, 2, 3), (0, 2, 1, 3), (0, 3, 1, 2), (1, 2, 0, 3), (1, 3, 0, 2), (2, 3, 0, 1)] {
        let e = sub(&q[j], &q[i]);
        let le = norm(&e);
        if le <= 0.0 {
            return 0.0;
        }
        let e = [e[0] / le, e[1] / le, e[2] / le];
        let mut u = sub(&q[k], &q[i]);
        let mut v = sub(&q[l], &q[i]);
        let (du, dv) = (dot(&u, &e), dot(&v, &e));
        for d in 0..3 {
            u[d] -= du * e[d];
            v[d] -= dv * e[d];
        }
        let (nu, nv) = (norm(&u), norm(&v));
        if nu <= 0.0 || nv <= 0.0 {
            return 0.0;
        }
        out = out.min((dot(&u, &v) / (nu * nv)).clamp(-1.0, 1.0).acos().to_degrees());
    }
    out
}

// AI-FUNC-SUMMARY:
// Purpose: The smallest height of a tetrahedron: three times its volume over its largest face (the length an explicit solver's stable time step scales with).
// Inputs: the four corners.
// Returns: the height (non-negative); 0 for a cell of no volume.
// Side effects: None.
pub fn min_height(q: &[[f64; 3]; 4]) -> f64 {
    let volume = dot(&cross(&sub(&q[1], &q[0]), &sub(&q[2], &q[0])), &sub(&q[3], &q[0])) / 6.0;
    let mut face: f64 = 0.0;
    for (i, j, k) in [(0, 1, 2), (0, 1, 3), (0, 2, 3), (1, 2, 3)] {
        face = face.max(0.5 * norm(&cross(&sub(&q[j], &q[i]), &sub(&q[k], &q[i]))));
    }
    if face <= 0.0 {
        0.0
    } else {
        3.0 * volume.abs() / face
    }
}

// AI-FUNC-SUMMARY:
// Purpose: A cell's score: its aspect ratio, raised to limit x (threshold / value) when its smallest dihedral angle or smallest height is under the given threshold, so one number orders cells, decides which are bad (score over the limit) and measures their excess.
// Inputs: the four corners, the limit, the optional dihedral (degrees) and height thresholds.
// Returns: (score, signed volume); the score is infinite when |volume| <= FLAT.
// Side effects: None.
// Notes: With neither threshold the score is the aspect ratio, so a repair without them is the one without this function.
pub fn cell_score(q: &[[f64; 3]; 4], limit: f64, dihedral: Option<f64>, height: Option<f64>) -> (f64, f64) {
    let (r, v) = aspect_ratio(q);
    if !r.is_finite() {
        return (r, v);
    }
    let mut s = r;
    if let Some(d) = dihedral {
        s = s.max(limit * d / min_dihedral(q).max(1e-300));
    }
    if let Some(h) = height {
        s = s.max(limit * h / min_height(q).max(1e-300));
    }
    (s, v)
}

// AI-FUNC-SUMMARY: Distance from x to the nearest of the triangles; returns f64 (infinite for none); side effects: none.
fn distance_to_triangles(x: &[f64; 3], tri: &[[[f64; 3]; 3]]) -> f64 {
    tri.iter()
        .map(|t| norm(&sub(x, &closest_on_triangle(x, &t[0], &t[1], &t[2]))))
        .fold(f64::INFINITY, f64::min)
}

// AI-FUNC-SUMMARY: numpy's isclose with its defaults (rtol 1e-5, atol 1e-8); returns bool; side effects: none.
fn isclose(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-8 + 1e-5 * b.abs()
}

// AI-FUNC-SUMMARY:
// Purpose: Nelder-Mead minimisation as scipy's (non-adaptive: reflection 1, expansion 2, contraction 0.5, shrink 0.5; initial simplex 5 % per coordinate, 0.00025 for a zero coordinate).
// Inputs: objective, start, xatol, fatol, maxiter.
// Returns: (best point, its value).
// Side effects: Calls the objective.
// Notes: Stops when every vertex is within xatol of the best and every value within fatol, or after maxiter iterations.
pub fn nelder_mead(f: &mut dyn FnMut(&[f64]) -> f64, x0: &[f64], xatol: f64, fatol: f64, maxiter: usize) -> (Vec<f64>, f64) {
    let n = x0.len();
    let mut sim: Vec<Vec<f64>> = vec![x0.to_vec()];
    for k in 0..n {
        let mut y = x0.to_vec();
        y[k] = if y[k] != 0.0 { 1.05 * y[k] } else { 0.00025 };
        sim.push(y);
    }
    let mut fsim: Vec<f64> = sim.iter().map(|x| f(x)).collect();
    let sort = |sim: &mut Vec<Vec<f64>>, fsim: &mut Vec<f64>| {
        let mut ind: Vec<usize> = (0..fsim.len()).collect();
        ind.sort_by(|&a, &b| fsim[a].total_cmp(&fsim[b]));
        *sim = ind.iter().map(|&i| sim[i].clone()).collect();
        *fsim = ind.iter().map(|&i| fsim[i]).collect();
    };
    sort(&mut sim, &mut fsim);
    let mut iterations = 1;
    while iterations < maxiter {
        let xspread = sim[1..].iter().flat_map(|v| v.iter().zip(&sim[0]).map(|(a, b)| (a - b).abs())).fold(0.0, f64::max);
        let fspread = fsim[1..].iter().map(|v| (fsim[0] - v).abs()).fold(0.0, f64::max);
        if xspread <= xatol && fspread <= fatol {
            break;
        }
        let xbar: Vec<f64> = (0..n).map(|d| sim[..n].iter().map(|v| v[d]).sum::<f64>() / n as f64).collect();
        let last = sim[n].clone();
        let at = |s: f64| -> Vec<f64> { (0..n).map(|d| (1.0 + s) * xbar[d] - s * last[d]).collect() };
        let xr = at(1.0);
        let fxr = f(&xr);
        let mut shrink = false;
        if fxr < fsim[0] {
            let xe = at(2.0);
            let fxe = f(&xe);
            if fxe < fxr {
                sim[n] = xe;
                fsim[n] = fxe;
            } else {
                sim[n] = xr;
                fsim[n] = fxr;
            }
        } else if fxr < fsim[n - 1] {
            sim[n] = xr;
            fsim[n] = fxr;
        } else if fxr < fsim[n] {
            let xc = at(0.5);
            let fxc = f(&xc);
            if fxc <= fxr {
                sim[n] = xc;
                fsim[n] = fxc;
            } else {
                shrink = true;
            }
        } else {
            let xcc: Vec<f64> = (0..n).map(|d| 0.5 * xbar[d] + 0.5 * last[d]).collect();
            let fxcc = f(&xcc);
            if fxcc < fsim[n] {
                sim[n] = xcc;
                fsim[n] = fxcc;
            } else {
                shrink = true;
            }
        }
        if shrink {
            for j in 1..=n {
                sim[j] = (0..n).map(|d| sim[0][d] + 0.5 * (sim[j][d] - sim[0][d])).collect();
                fsim[j] = f(&sim[j]);
            }
        }
        iterations += 1;
        sort(&mut sim, &mut fsim);
    }
    (sim[0].clone(), fsim[0])
}

// AI-FUNC-SUMMARY: One standard normal draw by Box-Muller; returns f64; side effects: advances the generator.
fn normal(rng: &mut rand_chacha::ChaCha8Rng) -> f64 {
    let u1: f64 = 1.0 - rng.gen::<f64>();
    let u2: f64 = rng.gen::<f64>();
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

struct State<'a> {
    p: Vec<[f64; 3]>,
    cells: Vec<[u32; 4]>,
    dens: Vec<i64>,
    alive: Vec<bool>,
    by_node: Vec<Vec<u32>>,
    pinned: Vec<bool>,
    size: Vec<f64>,
    on_layer: HashMap<u32, Vec<[u32; 3]>>,
    lo: [f64; 3],
    hi: [f64; 3],
    prm: &'a RepairParams,
    allowed: Option<Vec<bool>>,
    watch: BTreeSet<u32>,
    flips: Vec<Flip>,
    collapses: Vec<Collapse>,
    splits: Vec<Split>,
    moved: Vec<Moved>,
}

impl State<'_> {
    // AI-FUNC-SUMMARY: Score (cell_score: the aspect ratio, raised under a dihedral or height threshold) and signed volume of corners q; returns (f64, f64); side effects: none.
    fn score_of(&self, q: &[[f64; 3]; 4]) -> (f64, f64) {
        cell_score(q, self.prm.limit, self.prm.min_dihedral, self.prm.min_height)
    }

    // AI-FUNC-SUMMARY: Score (infinite for no volume) and signed volume of cell corners t; returns (f64, f64); side effects: none.
    fn quality(&self, t: &[u32; 4]) -> (f64, f64) {
        let q = [self.p[t[0] as usize], self.p[t[1] as usize], self.p[t[2] as usize], self.p[t[3] as usize]];
        let (r, v) = self.score_of(&q);
        (if v > FLAT { r } else { f64::INFINITY }, v)
    }

    // AI-FUNC-SUMMARY: Whether cell j lies in the region the repair may change (always, without a region); returns bool; side effects: none.
    fn may_change(&self, j: u32) -> bool {
        self.allowed.as_ref().is_none_or(|a| a[j as usize])
    }

    // AI-FUNC-SUMMARY: Signed volume of cell corners t; returns f64; side effects: none.
    fn svol(&self, t: &[u32; 4]) -> f64 {
        let p = |i: usize| &self.p[t[i] as usize];
        dot(&cross(&sub(p(1), p(0)), &sub(p(2), p(0))), &sub(p(3), p(0))) / 6.0
    }

    // AI-FUNC-SUMMARY: Live cells holding every node of `nodes`, ascending; returns Vec<u32>; side effects: none.
    fn holding(&self, nodes: &[u32]) -> Vec<u32> {
        let mut out: Vec<u32> = self.by_node[nodes[0] as usize]
            .iter()
            .copied()
            .filter(|&j| self.alive[j as usize] && nodes[1..].iter().all(|&n| self.cells[j as usize].contains(&n)))
            .collect();
        out.sort_unstable();
        out
    }

    // AI-FUNC-SUMMARY: Live cells round node n, ascending; returns Vec<u32>; side effects: none.
    fn star(&self, n: u32) -> Vec<u32> {
        self.holding(&[n])
    }

    // AI-FUNC-SUMMARY: Whether every node of a face is held fixed; returns bool; side effects: none.
    fn pinned_face(&self, f: &[u32]) -> bool {
        f.iter().all(|&n| self.pinned[n as usize])
    }

    // AI-FUNC-SUMMARY: Whether nodes a and b lie on one face of the bounding box (the edge between them lies in it); returns bool; side effects: none.
    fn on_box_face(&self, a: u32, b: u32) -> bool {
        let (x, y) = (self.p[a as usize], self.p[b as usize]);
        (0..3).any(|d| (isclose(x[d], self.lo[d]) && isclose(y[d], self.lo[d])) || (isclose(x[d], self.hi[d]) && isclose(y[d], self.hi[d])))
    }

    // AI-FUNC-SUMMARY: Whether node n lies on the bounding box of the mesh as given; returns bool; side effects: none.
    fn on_box(&self, n: u32) -> bool {
        let x = self.p[n as usize];
        (0..3).any(|d| isclose(x[d], self.lo[d]) || isclose(x[d], self.hi[d]))
    }

    // AI-FUNC-SUMMARY:
    // Purpose: The flips available for cell i, as (replaced cells, new cells): 2-3 through each face shared with one cell of its density, 3-2 and 4-4 round each edge whose ring is all of its density.
    // Inputs: the cell.
    // Returns: the candidates, in the order simHelper's flip_repair yields them.
    // Side effects: None.
    // Notes: Never through a face whose nodes are all fixed, round an edge whose two nodes are fixed, or removing a face of the edge and a ring node that is all fixed.
    fn options(&self, i: u32) -> Vec<(Vec<u32>, Vec<[u32; 4]>)> {
        let t = self.cells[i as usize];
        let di = self.dens[i as usize];
        let mut out = Vec::new();
        for f in [[t[0], t[1], t[2]], [t[0], t[1], t[3]], [t[0], t[2], t[3]], [t[1], t[2], t[3]]] {
            let nb: Vec<u32> = self.holding(&f).into_iter().filter(|&j| j != i).collect();
            if nb.len() != 1 || self.dens[nb[0] as usize] != di || self.pinned_face(&f) {
                continue;
            }
            let j = nb[0];
            if !self.may_change(j) {
                continue;
            }
            let a = *t.iter().find(|n| !f.contains(n)).unwrap();
            let b = *self.cells[j as usize].iter().find(|n| !f.contains(n)).unwrap();
            out.push((vec![i, j], vec![[a, b, f[0], f[1]], [a, b, f[1], f[2]], [a, b, f[2], f[0]]]));
        }
        for e in [[t[0], t[1]], [t[0], t[2]], [t[0], t[3]], [t[1], t[2]], [t[1], t[3]], [t[2], t[3]]] {
            let ring = self.holding(&e);
            if !(ring.len() == 3 || ring.len() == 4) || ring.iter().any(|&j| self.dens[j as usize] != di || !self.may_change(j)) {
                continue;
            }
            if self.pinned[e[0] as usize] && self.pinned[e[1] as usize] {
                continue;
            }
            let rest: Vec<u32> = ring
                .iter()
                .flat_map(|&j| self.cells[j as usize].iter().copied().filter(|n| !e.contains(n)))
                .collect::<BTreeSet<u32>>()
                .into_iter()
                .collect();
            if rest.iter().any(|&o| self.pinned_face(&[e[0], e[1], o])) {
                continue;
            }
            if ring.len() == 3 && rest.len() == 3 {
                out.push((ring.clone(), vec![[e[0], rest[0], rest[1], rest[2]], [e[1], rest[0], rest[1], rest[2]]]));
            } else if ring.len() == 4 && rest.len() == 4 {
                let mut adj: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
                for &j in &ring {
                    let o: Vec<u32> = self.cells[j as usize].iter().copied().filter(|n| !e.contains(n)).collect();
                    adj.entry(o[0]).or_default().insert(o[1]);
                    adj.entry(o[1]).or_default().insert(o[0]);
                }
                if adj.values().any(|s| s.len() != 2) {
                    continue;
                }
                let mut cycle = vec![rest[0], *adj[&rest[0]].iter().next().unwrap()];
                while cycle.len() < 4 {
                    let prev = cycle[cycle.len() - 2];
                    let next = *adj[&cycle[cycle.len() - 1]].iter().find(|&&n| n != prev).unwrap();
                    cycle.push(next);
                }
                for s in 0..2 {
                    let c: Vec<u32> = (0..4).map(|k| cycle[(s + k) % 4]).collect();
                    out.push((
                        ring.clone(),
                        vec![[e[0], c[0], c[1], c[2]], [e[0], c[0], c[2], c[3]], [e[1], c[0], c[1], c[2]], [e[1], c[0], c[2], c[3]]],
                    ));
                }
            }
        }
        out
    }

    // AI-FUNC-SUMMARY: Cell corners wound to positive volume (first two swapped otherwise); returns [u32; 4]; side effects: none.
    fn oriented(&self, t: [u32; 4]) -> [u32; 4] {
        if self.quality(&t).1 > 0.0 {
            t
        } else {
            [t[1], t[0], t[2], t[3]]
        }
    }

    // AI-FUNC-SUMMARY: Retire cells `old` and add `new` of density `d`, keeping the node index and the watch list; returns nothing; side effects: mutates the mesh state.
    fn replace(&mut self, old: &[u32], new: &[[u32; 4]], d: i64) {
        for &j in old {
            self.alive[j as usize] = false;
            for &n in &self.cells[j as usize] {
                self.by_node[n as usize].retain(|&c| c != j);
            }
        }
        for x in new {
            let k = self.cells.len() as u32;
            self.cells.push(*x);
            self.dens.push(d);
            self.alive.push(true);
            if let Some(a) = self.allowed.as_mut() {
                a.push(true);
            }
            for &n in x {
                self.by_node[n as usize].push(k);
            }
            self.watch.insert(k);
        }
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Sweeps of flips, worst watched cell first, each taking the candidate with the lowest worst new ratio when every new cell is positive, the signed volume is kept and the worst ratio drops.
    // Inputs: none (the state).
    // Returns: whether any flip was taken.
    // Side effects: Flips cells, extends the watch list and the flip log.
    fn flip_pass(&mut self) -> bool {
        let mut any = false;
        for _ in 0..self.prm.sweeps {
            let mut order: Vec<(f64, u32)> = self
                .watch
                .iter()
                .map(|&i| (if self.alive[i as usize] { -self.quality(&self.cells[i as usize]).0 } else { 0.0 }, i))
                .collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let mut changed = false;
            for (_, i) in order {
                if !self.alive[i as usize] || self.quality(&self.cells[i as usize]).0 <= self.prm.limit {
                    continue;
                }
                let mut best: Option<(f64, Vec<u32>, Vec<[u32; 4]>, f64)> = None;
                for (old, new) in self.options(i) {
                    let new: Vec<[u32; 4]> = new.into_iter().map(|x| self.oriented(x)).collect();
                    if new.iter().any(|x| self.quality(x).1 <= FLAT) {
                        continue;
                    }
                    let before: f64 = old.iter().map(|&j| self.svol(&self.cells[j as usize])).sum();
                    let after: f64 = new.iter().map(|x| self.svol(x)).sum();
                    if (after - before).abs() > 1e-9 * before.abs().max(1e-12) + 1e-15 {
                        continue;
                    }
                    let worst_old = old.iter().map(|&j| self.quality(&self.cells[j as usize]).0).fold(f64::NEG_INFINITY, f64::max);
                    let worst_new = new.iter().map(|x| self.quality(x).0).fold(f64::NEG_INFINITY, f64::max);
                    if worst_new < worst_old && best.as_ref().is_none_or(|b| worst_new < b.0) {
                        best = Some((worst_new, old, new, worst_old));
                    }
                }
                let Some((worst_new, old, new, worst_old)) = best else { continue };
                let c = self.cells[old[0] as usize];
                let at = std::array::from_fn(|d| (0..4).map(|k| self.p[c[k] as usize][d]).sum::<f64>() / 4.0);
                let d = self.dens[i as usize];
                self.replace(&old, &new, d);
                self.flips.push(Flip { kind: format!("{}-{}", old.len(), new.len()), at, worst: [worst_old, worst_new] });
                changed = true;
                any = true;
            }
            if !changed {
                break;
            }
        }
        any
    }

    // AI-FUNC-SUMMARY: The faces round node n between its two densities, as corner coordinates; returns the triangles; side effects: none.
    fn wall_faces(&self, n: u32, star: &[u32]) -> Vec<[[f64; 3]; 3]> {
        let mut seen: BTreeMap<[u32; 3], BTreeSet<i64>> = BTreeMap::new();
        for &j in star {
            let c = self.cells[j as usize];
            for f in [[c[0], c[1], c[2]], [c[0], c[1], c[3]], [c[0], c[2], c[3]], [c[1], c[2], c[3]]] {
                if f.contains(&n) {
                    let mut k = f;
                    k.sort_unstable();
                    seen.entry(k).or_default().insert(self.dens[j as usize]);
                }
            }
        }
        seen.into_iter().filter(|(_, d)| d.len() == 2).map(|(f, _)| self.corners(&f)).collect()
    }

    // AI-FUNC-SUMMARY: Corner coordinates of a face; returns three points; side effects: none.
    fn corners(&self, f: &[u32; 3]) -> [[f64; 3]; 3] {
        [self.p[f[0] as usize], self.p[f[1] as usize], self.p[f[2] as usize]]
    }

    // AI-FUNC-SUMMARY: Worst score of the cells round node n with n at x (infinite when one has no volume); returns f64; side effects: none.
    fn worst_at(&self, x: &[f64; 3], n: u32, star: &[u32]) -> f64 {
        star.iter()
            .map(|&j| {
                let c = self.cells[j as usize];
                let q: [[f64; 3]; 4] = std::array::from_fn(|k| if c[k] == n { *x } else { self.p[c[k] as usize] });
                let (r, v) = self.score_of(&q);
                if v <= FLAT { f64::INFINITY } else { r }
            })
            .fold(0.0, f64::max)
    }

    // AI-FUNC-SUMMARY: Total excess over the limit of the cells round node n with n at x (PENALTY when one is inverted or n is farther than wall_tol off `wall`); returns f64; side effects: none.
    fn excess(&self, x: &[f64; 3], n: u32, star: &[u32], wall: Option<&[[[f64; 3]; 3]]>) -> f64 {
        if let Some(w) = wall {
            if distance_to_triangles(x, w) > self.prm.wall_tol {
                return PENALTY;
            }
        }
        let mut total = 0.0;
        for &j in star {
            let c = self.cells[j as usize];
            let q: [[f64; 3]; 4] = std::array::from_fn(|k| if c[k] == n { *x } else { self.p[c[k] as usize] });
            let (r, v) = self.score_of(&q);
            if v <= FLAT {
                return PENALTY;
            }
            total += (r - self.prm.limit).max(0.0);
        }
        total
    }

    // AI-FUNC-SUMMARY:
    // Purpose: For each watched cell still bad, move one of its nodes (free; or with wall_tol > 0 along its wall, or a fixed layer node along its layer) to where the cells round it are all positive and their total excess is least, by Nelder-Mead from the node and from the mean of its neighbours.
    // Inputs: none (the state).
    // Returns: whether any node moved.
    // Side effects: Moves nodes, extends the watch list and the move log.
    fn move_pass(&mut self) -> bool {
        let mut any = false;
        let watched: Vec<u32> = self.watch.iter().copied().collect();
        for i in watched {
            if !self.alive[i as usize] || self.quality(&self.cells[i as usize]).0 <= self.prm.limit {
                continue;
            }
            for n in self.cells[i as usize] {
                let star = self.star(n);
                if star.iter().any(|&j| !self.may_change(j)) {
                    continue;
                }
                let kinds = star.iter().map(|&j| self.dens[j as usize]).collect::<BTreeSet<_>>().len();
                let slide = self.pinned[n as usize] && kinds == 1 && self.on_layer.contains_key(&n);
                if (self.pinned[n as usize] && !slide) || !(kinds == 1 || (kinds == 2 && self.prm.wall_tol > 0.0)) {
                    continue;
                }
                if self.on_box(n) {
                    continue;
                }
                let start = self.p[n as usize];
                let wall: Option<Vec<[[f64; 3]; 3]>> = if slide {
                    Some(self.on_layer[&n].iter().map(|f| self.corners(f)).collect())
                } else if kinds == 2 {
                    Some(self.wall_faces(n, &star))
                } else {
                    None
                };
                let now = self.excess(&start, n, &star, wall.as_deref());
                let mut centre = [0.0; 3];
                let mut count = 0.0;
                for &j in &star {
                    for &m in &self.cells[j as usize] {
                        if m != n {
                            for d in 0..3 {
                                centre[d] += self.p[m as usize][d];
                            }
                            count += 1.0;
                        }
                    }
                }
                let centre = centre.map(|c| c / count);
                let mut best = (now, start);
                for s0 in [start, centre] {
                    let mut f = |x: &[f64]| self.excess(&[x[0], x[1], x[2]], n, &star, wall.as_deref());
                    let (x1, _) = nelder_mead(&mut f, &s0, 1e-6, 1e-6, 4000);
                    let (x2, f2) = nelder_mead(&mut f, &x1, 1e-7, 1e-7, 4000);
                    if f2 < best.0 {
                        best = (f2, [x2[0], x2[1], x2[2]]);
                    }
                }
                let worse = self.prm.no_worse && self.worst_at(&best.1, n, &star) > self.worst_at(&start, n, &star);
                if best.0 < now - 1e-9 && best.0 < 1e5 && !worse {
                    self.p[n as usize] = best.1;
                    self.watch.extend(star.iter().copied());
                    self.moved.push(Moved {
                        node: n,
                        on_wall: wall.is_some() && !slide,
                        on_layer: slide,
                        by: norm(&sub(&best.1, &start)),
                        excess: [if now >= 1e5 { None } else { Some(now) }, Some(best.0)],
                        joint: false,
                    });
                    any = true;
                }
                if self.quality(&self.cells[i as usize]).0 <= self.prm.limit {
                    break;
                }
            }
        }
        any
    }

    // AI-FUNC-SUMMARY: The faces round node n on a surface -- between two densities, or held by one cell (the outer surface) -- each with the kind of surface it is on (the two densities, or the one and -1); returns Vec<(face, kind)>; side effects: none.
    fn surface_faces(&self, n: u32, star: &[u32]) -> Vec<([u32; 3], (i64, i64))> {
        let mut seen: BTreeMap<[u32; 3], Vec<i64>> = BTreeMap::new();
        for &j in star {
            let c = self.cells[j as usize];
            for f in [[c[0], c[1], c[2]], [c[0], c[1], c[3]], [c[0], c[2], c[3]], [c[1], c[2], c[3]]] {
                if f.contains(&n) {
                    let mut k = f;
                    k.sort_unstable();
                    seen.entry(k).or_default().push(self.dens[j as usize]);
                }
            }
        }
        seen.into_iter()
            .filter_map(|(f, d)| match d.len() {
                1 => Some((f, (d[0], -1))),
                2 if d[0] != d[1] => Some((f, (d[0].min(d[1]), d[0].max(d[1])))),
                _ => None,
            })
            .collect()
    }

    // AI-FUNC-SUMMARY: Nodes sharing a cell with node n, n excluded; returns BTreeSet<u32>; side effects: none.
    fn neighbours(&self, n: u32) -> BTreeSet<u32> {
        self.star(n).iter().flat_map(|&j| self.cells[j as usize]).filter(|&m| m != n).collect()
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Whether node r may be collapsed onto node k, and if so the cells that replace the star of r and the worst score round r before and after.
    // Inputs: the node removed, the node kept (it stays where it is).
    // Returns: Some((old cells, new cells with their densities, worst old, worst new, on a surface)), or None when the collapse is not allowed or not better.
    // Side effects: None.
    // Notes: r must be unfixed, off the box and off any layer, with its whole star in the region. A node inside one density goes onto any neighbour (the
    //   star is re-made as a cone from k, every density's volume kept); a node on a wall or the outer surface only along one kind of surface, onto a node
    //   of a surface face round it, and only when it lies within collapse_tol of the surface left. The cells holding the edge go; every other cell of the
    //   star keeps its density with r replaced by k, and must be positive. Refused when the link condition fails (a node next to both r and k that is not
    //   on a cell of the edge), when a face would be held by three cells or a cell would repeat one round k, or when the worst score does not drop.
    fn collapse_option(&self, r: u32, k: u32) -> Option<(Vec<u32>, Vec<([u32; 4], i64)>, f64, f64, bool)> {
        if self.pinned[r as usize] || self.on_box(r) || self.on_layer.contains_key(&r) {
            return None;
        }
        let star = self.star(r);
        if star.iter().any(|&j| !self.may_change(j)) {
            return None;
        }
        let kinds = star.iter().map(|&j| self.dens[j as usize]).collect::<BTreeSet<_>>().len();
        let surf = self.surface_faces(r, &star);
        let on_surface = !surf.is_empty();
        if on_surface {
            let types: BTreeSet<(i64, i64)> = surf.iter().map(|s| s.1).collect();
            if self.prm.collapse_tol <= 0.0 || kinds > 2 || types.len() != 1 || !surf.iter().any(|s| s.0.contains(&k)) {
                return None;
            }
        }
        let ring: Vec<u32> = star.iter().copied().filter(|&j| self.cells[j as usize].contains(&k)).collect();
        if ring.is_empty() {
            return None;
        }
        // link condition: the nodes next to both r and k are those on the cells of the edge
        let common: BTreeSet<u32> = self.neighbours(r).intersection(&self.neighbours(k)).copied().collect();
        let on_edge: BTreeSet<u32> = ring.iter().flat_map(|&j| self.cells[j as usize]).filter(|&m| m != r && m != k).collect();
        if common != on_edge {
            return None;
        }
        let mut new = Vec::new();
        for &j in &star {
            if ring.contains(&j) {
                continue;
            }
            let c = self.cells[j as usize].map(|m| if m == r { k } else { m });
            if self.quality(&c).1 <= FLAT {
                return None;
            }
            new.push((c, self.dens[j as usize]));
        }
        // no face held by three cells and no repeated cell round k
        let mut faces: HashMap<[u32; 3], usize> = HashMap::new();
        let mut seen_cells: BTreeSet<[u32; 4]> = BTreeSet::new();
        let others: Vec<[u32; 4]> = self.star(k).into_iter().filter(|j| !ring.contains(j)).map(|j| self.cells[j as usize]).collect();
        for c in new.iter().map(|x| x.0).chain(others) {
            let mut key = c;
            key.sort_unstable();
            if !seen_cells.insert(key) {
                return None;
            }
            for f in [[c[0], c[1], c[2]], [c[0], c[1], c[3]], [c[0], c[2], c[3]], [c[1], c[2], c[3]]] {
                let mut fk = f;
                fk.sort_unstable();
                let e = faces.entry(fk).or_insert(0);
                *e += 1;
                if *e > 2 {
                    return None;
                }
            }
        }
        if on_surface {
            let left: Vec<[[f64; 3]; 3]> = surf
                .iter()
                .filter(|s| !s.0.contains(&k))
                .map(|s| self.corners(&s.0.map(|m| if m == r { k } else { m })))
                .collect();
            if left.is_empty() || distance_to_triangles(&self.p[r as usize], &left) > self.prm.collapse_tol {
                return None;
            }
        } else {
            let before: f64 = star.iter().map(|&j| self.svol(&self.cells[j as usize])).sum();
            let after: f64 = new.iter().map(|x| self.svol(&x.0)).sum();
            if (after - before).abs() > 1e-9 * before.abs().max(1e-12) + 1e-15 {
                return None;
            }
        }
        let worst_old = star.iter().map(|&j| self.quality(&self.cells[j as usize]).0).fold(f64::NEG_INFINITY, f64::max);
        let worst_new = new.iter().map(|x| self.quality(&x.0).0).fold(f64::NEG_INFINITY, f64::max);
        if worst_new >= worst_old {
            return None;
        }
        Some((star, new, worst_old, worst_new, on_surface))
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Sweeps of edge collapses, worst watched cell first: for a cell still bad, every edge both ways (collapse_option), taking the one with the lowest worst new score.
    // Inputs: none (the state).
    // Returns: whether any edge was collapsed.
    // Side effects: Retires the removed node's star and adds its replacement cells, extends the watch list and the collapse log; the removed node is left unused.
    fn collapse_pass(&mut self) -> bool {
        let mut any = false;
        for _ in 0..self.prm.sweeps {
            let mut order: Vec<(f64, u32)> = self
                .watch
                .iter()
                .filter(|&&i| self.alive[i as usize])
                .map(|&i| (-self.quality(&self.cells[i as usize]).0, i))
                .collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let mut changed = false;
            for (_, i) in order {
                if !self.alive[i as usize] || self.quality(&self.cells[i as usize]).0 <= self.prm.limit {
                    continue;
                }
                let t = self.cells[i as usize];
                type Candidate = (u32, u32, Vec<u32>, Vec<([u32; 4], i64)>, f64, f64, bool);
                let mut best: Option<Candidate> = None;
                for (a, b) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
                    for (r, k) in [(t[a], t[b]), (t[b], t[a])] {
                        if let Some((old, new, wo, wn, surf)) = self.collapse_option(r, k) {
                            if best.as_ref().is_none_or(|x| wn < x.5) {
                                best = Some((r, k, old, new, wo, wn, surf));
                            }
                        }
                    }
                }
                let Some((r, k, old, new, wo, wn, surf)) = best else { continue };
                let at = self.p[r as usize];
                for &j in &old {
                    self.alive[j as usize] = false;
                    for &n in &self.cells[j as usize] {
                        self.by_node[n as usize].retain(|&c| c != j);
                    }
                }
                for (x, d) in new {
                    let idx = self.cells.len() as u32;
                    self.cells.push(x);
                    self.dens.push(d);
                    self.alive.push(true);
                    if let Some(al) = self.allowed.as_mut() {
                        al.push(true);
                    }
                    for &n in &x {
                        self.by_node[n as usize].push(idx);
                    }
                    self.watch.insert(idx);
                }
                self.collapses.push(Collapse { removed: r, onto: k, on_surface: surf, at, worst: [wo, wn] });
                changed = true;
                any = true;
            }
            if !changed {
                break;
            }
        }
        any
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Split the region's edges that are the longest edge of one of their cells and over split_ratio times the size wanted there (the
    //   smaller of their two nodes'), longest relative to that size first, sweep after sweep until none is left: a node at the middle, every cell
    //   holding the edge cut in two (longest-edge bisection).
    // Inputs: none (the state).
    // Returns: whether any edge was split.
    // Side effects: Adds nodes (unfixed, size the mean of the edge's two) and cells, retires the cut ones, extends the watch list and the split log.
    // Notes: Only edges whose cells are all in the region; never one with both nodes fixed, one lying in a face of the box (a new node there
    //   would miss the boundary node sets) or a node on a layer. A cut keeps each cell's density and sign, and a middle node of a wall or outer-surface edge lies on
    //   that surface, so faces between densities and the outer surface keep their shape.
    fn split_pass(&mut self) -> bool {
        let mut any = false;
        for _ in 0..self.prm.sweeps.max(1) * 4 {
            // longest-edge bisection: only the longest edge of a cell is a candidate, so an edge that may not be split
            // never drives splits of the edges round it
            let mut edges: BTreeMap<[u32; 2], ()> = BTreeMap::new();
            for (j, c) in self.cells.iter().enumerate() {
                if !self.alive[j] || !self.may_change(j as u32) {
                    continue;
                }
                let (a, b) = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]
                    .into_iter()
                    .max_by(|x, y| {
                        let l = |e: &(usize, usize)| norm(&sub(&self.p[c[e.0] as usize], &self.p[c[e.1] as usize]));
                        l(x).total_cmp(&l(y))
                    })
                    .unwrap();
                edges.insert([c[a].min(c[b]), c[a].max(c[b])], ());
            }
            let mut todo: Vec<(f64, [u32; 2], f64, f64)> = edges
                .into_keys()
                .filter_map(|e| {
                    let (a, b) = (e[0], e[1]);
                    if (self.pinned[a as usize] && self.pinned[b as usize]) || self.on_box_face(a, b)
                        || self.on_layer.contains_key(&a) || self.on_layer.contains_key(&b)
                    {
                        return None;
                    }
                    let want = self.size[a as usize].min(self.size[b as usize]);
                    let len = norm(&sub(&self.p[a as usize], &self.p[b as usize]));
                    (want.is_finite() && want > 0.0 && len > self.prm.split_ratio * want).then_some((-len / want, e, len, want))
                })
                .collect();
            todo.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            let mut changed = false;
            for (_, e, len, want) in todo {
                let ring = self.holding(&e);
                if ring.is_empty() || ring.iter().any(|&j| !self.may_change(j)) {
                    continue;
                }
                let (a, b) = (e[0], e[1]);
                let m = self.p.len() as u32;
                let mid = std::array::from_fn(|d| 0.5 * (self.p[a as usize][d] + self.p[b as usize][d]));
                self.p.push(mid);
                self.pinned.push(false);
                self.size.push(0.5 * (self.size[a as usize] + self.size[b as usize]));
                self.by_node.push(Vec::new());
                for j in ring {
                    let c = self.cells[j as usize];
                    let d = self.dens[j as usize];
                    let halves = [c.map(|v| if v == b { m } else { v }), c.map(|v| if v == a { m } else { v })];
                    self.replace(&[j], &halves, d);
                }
                self.splits.push(Split { edge: e, node: m, length: len, wanted: want });
                changed = true;
                any = true;
            }
            if !changed {
                break;
            }
        }
        any
    }

    // AI-FUNC-SUMMARY: Live cells of no or negative volume, ascending; returns Vec<u32>; side effects: none.
    fn inverted(&self) -> Vec<u32> {
        (0..self.cells.len() as u32)
            .into_par_iter()
            .filter(|&i| self.alive[i as usize] && self.quality(&self.cells[i as usize]).1 <= 0.0)
            .collect()
    }

    // AI-FUNC-SUMMARY: Whether node n may move in the joint pass, and the face sets it must stay within the joint tolerance of (its wall, its layer faces, or both); returns (bool, Vec<triangles>); side effects: none.
    fn constraint(&self, n: u32, tol: f64) -> (bool, Vec<Vec<[[f64; 3]; 3]>>) {
        let star = self.star(n);
        let kinds = star.iter().map(|&j| self.dens[j as usize]).collect::<BTreeSet<_>>().len();
        if self.on_box(n) || kinds > 2 || star.iter().any(|&j| !self.may_change(j)) {
            return (false, vec![]);
        }
        let mut keep = Vec::new();
        if kinds == 2 {
            if tol <= 0.0 {
                return (false, vec![]);
            }
            keep.push(self.wall_faces(n, &star));
        }
        if self.pinned[n as usize] {
            let Some(faces) = self.on_layer.get(&n).filter(|_| tol > 0.0) else {
                return (false, vec![]);
            };
            keep.push(faces.iter().map(|f| self.corners(f)).collect());
        }
        (true, keep)
    }

    // AI-FUNC-SUMMARY: (inverted cells, total excess) of cells `star` with the nodes `free` at `xyz`; returns (usize, f64); side effects: none.
    fn score(&self, xyz: &[f64], free: &[u32], star: &[u32]) -> (usize, f64) {
        let mut bad = 0;
        let mut total = 0.0;
        for &j in star {
            let c = self.cells[j as usize];
            let q: [[f64; 3]; 4] = std::array::from_fn(|k| match free.iter().position(|&m| m == c[k]) {
                Some(s) => [xyz[3 * s], xyz[3 * s + 1], xyz[3 * s + 2]],
                None => self.p[c[k] as usize],
            });
            let (r, v) = self.score_of(&q);
            if v <= FLAT {
                bad += 1;
            } else {
                total += (r - self.prm.limit).max(0.0);
            }
        }
        (bad, total)
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Cells still inverted, in groups sharing nodes: move every node of a group the constraint allows at once (random search shrinking from 0.4 of the group's mean edge, then Nelder-Mead) to where none round them is inverted and their total excess is least.
    // Inputs: none (the state).
    // Returns: whether any group moved.
    // Side effects: Moves nodes, extends the watch list and the move log.
    // Notes: The draws come from a ChaCha8 generator seeded with params.seed, so a run is reproducible.
    fn joint_pass(&mut self) -> bool {
        let tol = self.prm.joint_tol.unwrap_or(self.prm.wall_tol);
        let mut groups: Vec<BTreeSet<u32>> = Vec::new();
        for i in self.inverted() {
            let nodes: BTreeSet<u32> = self.cells[i as usize].iter().copied().collect();
            let (hit, mut rest): (Vec<_>, Vec<_>) = groups.into_iter().partition(|g| !g.is_disjoint(&nodes));
            let mut merged = nodes;
            for g in hit {
                merged.extend(g);
            }
            rest.push(merged);
            groups = rest;
        }
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(self.prm.seed);
        let mut any = false;
        for nodes in groups {
            let mut free = Vec::new();
            let mut keeps = Vec::new();
            for &n in &nodes {
                let (ok, keep) = self.constraint(n, tol);
                if ok {
                    free.push(n);
                    keeps.push(keep);
                }
            }
            if free.is_empty() {
                continue;
            }
            let star: Vec<u32> = free.iter().flat_map(|&n| self.star(n)).collect::<BTreeSet<_>>().into_iter().collect();
            let start: Vec<f64> = free.iter().flat_map(|&n| self.p[n as usize]).collect();
            let allowed = |xyz: &[f64]| -> bool {
                keeps.iter().enumerate().all(|(s, keep)| {
                    let x = [xyz[3 * s], xyz[3 * s + 1], xyz[3 * s + 2]];
                    keep.iter().all(|w| distance_to_triangles(&x, w) <= tol)
                })
            };
            let mut edges = 0.0;
            let mut count = 0.0;
            for &j in &star {
                let c = self.cells[j as usize];
                for (a, b) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
                    edges += norm(&sub(&self.p[c[a] as usize], &self.p[c[b] as usize]));
                    count += 1.0;
                }
            }
            let edge = edges / count;
            let at_start = self.score(&start, &free, &star);
            let mut best = (at_start, start.clone());
            for k in 0..JOINT_TRIES {
                let sigma = edge * (0.4 * (1.0 - k as f64 / JOINT_TRIES as f64) + 0.02);
                let trial: Vec<f64> = best.1.iter().map(|x| x + sigma * normal(&mut rng)).collect();
                if !allowed(&trial) {
                    continue;
                }
                let s = self.score(&trial, &free, &star);
                if s.0 < best.0 .0 || (s.0 == best.0 .0 && s.1 < best.0 .1) {
                    best = (s, trial);
                }
            }
            if best.0 .0 == 0 {
                let mut f = |x: &[f64]| {
                    let s = self.score(x, &free, &star);
                    s.1 + if s.0 > 0 || !allowed(x) { PENALTY } else { 0.0 }
                };
                let (x, fx) = nelder_mead(&mut f, &best.1, 1e-7, 1e-7, 4000);
                if fx < best.0 .1 {
                    best = (self.score(&x, &free, &star), x);
                }
            }
            let better = best.0 .0 < at_start.0 || (best.0 .0 == at_start.0 && best.0 .1 < at_start.1);
            if better && best.0 .0 == 0 {
                for (s, &n) in free.iter().enumerate() {
                    let x = [best.1[3 * s], best.1[3 * s + 1], best.1[3 * s + 2]];
                    let x0 = self.p[n as usize];
                    self.p[n as usize] = x;
                    let kinds = self.star(n).iter().map(|&j| self.dens[j as usize]).collect::<BTreeSet<_>>().len();
                    self.moved.push(Moved {
                        node: n,
                        on_wall: kinds == 2,
                        on_layer: self.pinned[n as usize],
                        by: norm(&sub(&x, &x0)),
                        excess: [None, Some(best.0 .1)],
                        joint: true,
                    });
                }
                self.watch.extend(star.iter().copied());
                any = true;
            }
        }
        any
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Repair inverted cells and cells over the aspect-ratio limit by simHelper's flip_repair rule: padding flats first, then flips, edge collapses (with `collapse`) and single-node moves alternating (at most four times), then a joint pass for cells still inverted and flips, collapses and moves again.
// Inputs: points, cells, densities, fixed nodes (a cohesive layer's), optional layer faces, parameters.
// Returns: Repaired (points -- a collapsed node stays, unused --, live cells in order, densities, report), or an error for ragged inputs or an index out of range.
// Side effects: None.
// Notes: Never removes a face or edge whose nodes are all fixed, never flips between densities, never leaves a cell over the limit it was not over. Ties in the order cells are visited go to the lower index, so a run is deterministic; simHelper's Python visits tied cells in set order, so the two may take different but equally valid repairs.
pub fn repair(points: &[f64], tets: &[u32], density: &[i64], fixed: &[bool], layer: &[u32], prm: &RepairParams) -> Result<Repaired> {
    let n = points.len() / 3;
    let m = tets.len() / 4;
    if points.len() % 3 != 0 || tets.len() % 4 != 0 || density.len() != m || fixed.len() != n || layer.len() % 3 != 0 {
        return Err(RustMsptError::InvalidConfig("tet-repair needs points (n,3), tets (m,4), density (m), fixed (n), layer (k,3)".into()));
    }
    if tets.iter().chain(layer).any(|&v| v as usize >= n) {
        return Err(RustMsptError::InvalidConfig("a node index is out of range".into()));
    }
    let p: Vec<[f64; 3]> = points.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    let cells: Vec<[u32; 4]> = tets.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
    let mut by_node: Vec<Vec<u32>> = vec![Vec::new(); n];
    for (i, c) in cells.iter().enumerate() {
        for &v in c {
            by_node[v as usize].push(i as u32);
        }
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for x in &p {
        for d in 0..3 {
            lo[d] = lo[d].min(x[d]);
            hi[d] = hi[d].max(x[d]);
        }
    }
    let mut on_layer: HashMap<u32, Vec<[u32; 3]>> = HashMap::new();
    if prm.wall_tol > 0.0 {
        for f in layer.chunks_exact(3) {
            for &v in f {
                on_layer.entry(v).or_default().push([f[0], f[1], f[2]]);
            }
        }
    }
    if prm.split && prm.size.as_ref().is_none_or(|s| s.len() != n) {
        return Err(RustMsptError::InvalidConfig("split needs a size for every node".into()));
    }
    if prm.region.as_ref().is_some_and(|r| r.iter().any(|&c| c as usize >= m)) {
        return Err(RustMsptError::InvalidConfig("a region cell index is out of range".into()));
    }
    let allowed: Option<Vec<bool>> = prm.region.as_ref().map(|r| {
        let mut a = vec![false; m];
        for &c in r {
            a[c as usize] = true;
        }
        for _ in 0..prm.rings {
            let nodes: BTreeSet<u32> = (0..m).filter(|&j| a[j]).flat_map(|j| cells[j]).collect();
            for v in nodes {
                for &j in &by_node[v as usize] {
                    a[j as usize] = true;
                }
            }
        }
        a
    });
    let mut st = State {
        p,
        cells,
        dens: density.to_vec(),
        alive: vec![true; m],
        by_node,
        pinned: fixed.to_vec(),
        size: prm.size.clone().unwrap_or_default(),
        on_layer,
        lo,
        hi,
        prm,
        allowed,
        watch: BTreeSet::new(),
        flips: Vec::new(),
        collapses: Vec::new(),
        splits: Vec::new(),
        moved: Vec::new(),
    };
    let first: Vec<(f64, f64)> = st.cells.par_iter().map(|c| {
        let q = [st.p[c[0] as usize], st.p[c[1] as usize], st.p[c[2] as usize], st.p[c[3] as usize]];
        st.score_of(&q)
    }).collect();
    let bad0: Vec<u32> = (0..m as u32).filter(|&i| first[i as usize].0 > prm.limit || first[i as usize].1 <= 0.0).collect();
    let mut to_padding = Vec::new();
    if let Some(pad) = prm.padding {
        for &i in &bad0 {
            let c = st.cells[i as usize];
            let mut size: f64 = 0.0;
            for (a, b) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
                size = size.max(norm(&sub(&st.p[c[a] as usize], &st.p[c[b] as usize])));
            }
            if st.dens[i as usize] == pad || first[i as usize].1.abs() > 1e-9 * size.powi(3) {
                continue;
            }
            let touching = [[c[0], c[1], c[2]], [c[0], c[1], c[3]], [c[0], c[2], c[3]], [c[1], c[2], c[3]]]
                .iter()
                .flat_map(|f| st.holding(f))
                .filter(|&j| j != i)
                .any(|j| st.dens[j as usize] == pad);
            // every corner on the padding too: a flat cell reaching into the body by a corner
            // would leave, once given away, a slit of no thickness in the body's outer surface
            let on_padding = c.iter().all(|&v| st.by_node[v as usize].iter().any(|&j| st.dens[j as usize] == pad));
            if touching && on_padding {
                let at = std::array::from_fn(|d| (0..4).map(|k| st.p[c[k] as usize][d]).sum::<f64>() / 4.0);
                to_padding.push(ToPadding { cell: i, from: st.dens[i as usize], at });
                st.dens[i as usize] = pad;
            }
        }
    }
    st.watch = bad0
        .iter()
        .copied()
        .filter(|&i| prm.padding.is_none_or(|pad| st.dens[i as usize] != pad) && st.may_change(i))
        .collect();
    if prm.split {
        st.split_pass();
    }
    for _ in 0..4 {
        let flipped = st.flip_pass();
        let collapsed = prm.collapse && st.collapse_pass();
        let shifted = st.move_pass();
        if !(flipped || collapsed || shifted) {
            break;
        }
    }
    if !st.inverted().is_empty() && st.joint_pass() {
        for _ in 0..4 {
            let flipped = st.flip_pass();
            let collapsed = prm.collapse && st.collapse_pass();
            let shifted = st.move_pass();
            if !(flipped || collapsed || shifted) {
                break;
            }
        }
    }
    let keep: Vec<usize> = (0..st.cells.len()).filter(|&i| st.alive[i]).collect();
    let tets_out: Vec<[u32; 4]> = keep.iter().map(|&i| st.cells[i]).collect();
    let dens_out: Vec<i64> = keep.iter().map(|&i| st.dens[i]).collect();
    let after: Vec<(f64, f64, f64, f64, f64)> = tets_out
        .par_iter()
        .zip(dens_out.par_iter())
        .filter(|(_, &d)| prm.padding.is_none_or(|pad| d != pad))
        .map(|(c, _)| {
            let q = [st.p[c[0] as usize], st.p[c[1] as usize], st.p[c[2] as usize], st.p[c[3] as usize]];
            let (r, v) = aspect_ratio(&q);
            (r, v, st.score_of(&q).0, min_dihedral(&q), min_height(&q))
        })
        .collect();
    let report = RepairReport {
        bad_before: bad0.len(),
        to_padding,
        splits: st.splits,
        flips: st.flips,
        collapses: st.collapses,
        nodes_moved: st.moved,
        inverted_after: after.iter().filter(|q| q.1 <= 0.0).count(),
        over_limit_after: after.iter().filter(|q| q.2 > prm.limit).count(),
        ratio_max_after: after.iter().map(|q| q.0).fold(0.0, f64::max),
        dihedral_min_after: after.iter().map(|q| q.3).fold(180.0, f64::min),
        height_min_after: after.iter().map(|q| q.4).fold(f64::INFINITY, f64::min),
    };
    Ok(Repaired { points: st.p, tets: tets_out, density: dens_out, report })
}

#[cfg(test)]
mod tests {
    use super::*;

    // AI-FUNC-SUMMARY: A cube of 6 Kuhn tetrahedra per voxel, n per side, each wound positive; returns (points, tets).
    fn cube(n: usize) -> (Vec<f64>, Vec<u32>) {
        let mut pts = Vec::new();
        for k in 0..=n {
            for j in 0..=n {
                for i in 0..=n {
                    pts.extend_from_slice(&[i as f64, j as f64, k as f64]);
                }
            }
        }
        let id = |i: usize, j: usize, k: usize| ((k * (n + 1) + j) * (n + 1) + i) as u32;
        let mut tets = Vec::new();
        for k in 0..n {
            for j in 0..n {
                for i in 0..n {
                    for path in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                        let mut s = [i, j, k];
                        let mut walk = vec![id(s[0], s[1], s[2])];
                        for a in path {
                            s[a] += 1;
                            walk.push(id(s[0], s[1], s[2]));
                        }
                        let q: [[f64; 3]; 4] = std::array::from_fn(|c| {
                            let v = walk[c] as usize;
                            [pts[3 * v], pts[3 * v + 1], pts[3 * v + 2]]
                        });
                        if aspect_ratio(&q).1 < 0.0 {
                            walk.swap(0, 1);
                        }
                        tets.extend_from_slice(&walk);
                    }
                }
            }
        }
        (pts, tets)
    }

    // AI-FUNC-SUMMARY: Verify the ratio is 1 for a regular tetrahedron and infinite for a flat one.
    #[test]
    fn regular_cell_has_ratio_one() {
        let s = 1.0 / 2f64.sqrt();
        let q = [[1.0, 0.0, -s], [-1.0, 0.0, -s], [0.0, 1.0, s], [0.0, -1.0, s]];
        let (r, v) = aspect_ratio(&q);
        assert!((r - 1.0).abs() < 1e-12 && v.abs() > 0.0);
        let flat = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [1.0, 1.0, 0.0]];
        assert!(aspect_ratio(&flat).0.is_infinite());
    }

    // AI-FUNC-SUMMARY: Verify Nelder-Mead finds the minimum of a shifted quadratic.
    #[test]
    fn nelder_mead_finds_a_quadratic_minimum() {
        let mut f = |x: &[f64]| (x[0] - 1.0).powi(2) + 2.0 * (x[1] + 0.5).powi(2) + (x[2] - 3.0).powi(2);
        let (x, fx) = nelder_mead(&mut f, &[0.0, 0.0, 0.0], 1e-9, 1e-12, 4000);
        assert!(fx < 1e-12 && (x[0] - 1.0).abs() < 1e-5 && (x[1] + 0.5).abs() < 1e-5);
    }

    // AI-FUNC-SUMMARY: Verify a node pushed through its neighbours (cells inverted round it) is moved back so no cell is inverted or over the limit, and fixed nodes and the box stay.
    #[test]
    fn an_inverted_node_is_moved_back() {
        let (mut pts, tets) = cube(3);
        let n = (pts.len() / 3) as u32;
        let centre = 21usize;
        assert_eq!(&pts[3 * centre..3 * centre + 3], &[1.0, 1.0, 1.0]);
        pts[3 * centre] = 2.3;
        let density = vec![1001i64; tets.len() / 4];
        let fixed = vec![false; n as usize];
        let prm = RepairParams { limit: 10.0, sweeps: 20, wall_tol: 0.0, padding: None, joint_tol: None, seed: 0, ..RepairParams::default() };
        let out = repair(&pts, &tets, &density, &fixed, &[], &prm).unwrap();
        assert!(out.report.bad_before > 0);
        assert_eq!(out.report.inverted_after, 0);
        assert_eq!(out.report.over_limit_after, 0);
        for (k, p) in out.points.iter().enumerate() {
            if k != centre {
                assert_eq!(p, &[pts[3 * k], pts[3 * k + 1], pts[3 * k + 2]]);
            }
        }
    }

    // AI-FUNC-SUMMARY: The faces between two densities, as sorted node triples; returns the set.
    fn interface(tets: &[[u32; 4]], density: &[i64]) -> BTreeSet<[u32; 3]> {
        let mut seen: BTreeMap<[u32; 3], Vec<i64>> = BTreeMap::new();
        for (c, &d) in tets.iter().zip(density) {
            for f in [[c[0], c[1], c[2]], [c[0], c[1], c[3]], [c[0], c[2], c[3]], [c[1], c[2], c[3]]] {
                let mut k = f;
                k.sort_unstable();
                seen.entry(k).or_default().push(d);
            }
        }
        seen.into_iter().filter(|(_, d)| d.len() == 2 && d[0] != d[1]).map(|(f, _)| f).collect()
    }

    // AI-FUNC-SUMMARY: Area of the faces between two densities and volume of each density, for a mesh; returns (area, BTreeMap density -> volume).
    fn interface_area_and_volumes(pts: &[[f64; 3]], tets: &[[u32; 4]], density: &[i64]) -> (f64, BTreeMap<i64, f64>) {
        let area: f64 = interface(tets, density)
            .iter()
            .map(|f| 0.5 * norm(&cross(&sub(&pts[f[1] as usize], &pts[f[0] as usize]), &sub(&pts[f[2] as usize], &pts[f[0] as usize]))))
            .sum();
        let mut vol: BTreeMap<i64, f64> = BTreeMap::new();
        for (c, &d) in tets.iter().zip(density) {
            let q: [[f64; 3]; 4] = std::array::from_fn(|k| pts[c[k] as usize]);
            *vol.entry(d).or_default() += aspect_ratio(&q).1;
        }
        (area, vol)
    }

    // AI-FUNC-SUMMARY: Verify splitting a two-density cube to a small size leaves no long edge off the box, keeps every cell positive, each density's volume and the area between the densities, and adds the new nodes after the given ones.
    #[test]
    fn long_edges_are_split_keeping_volumes_and_the_interface() {
        let (pts, tets) = cube(2);
        let n = pts.len() / 3;
        let cells: Vec<[u32; 4]> = tets.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let density: Vec<i64> = cells.iter().map(|c| if c.iter().map(|&v| pts[3 * v as usize]).sum::<f64>() < 4.0 { 1 } else { 1000 }).collect();
        let p0: Vec<[f64; 3]> = pts.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        let (area0, vol0) = interface_area_and_volumes(&p0, &cells, &density);
        let fixed = vec![false; n];
        let prm = RepairParams { limit: 1e9, split: true, size: Some(vec![0.6; n]), split_ratio: 1.5, ..RepairParams::default() };
        let out = repair(&pts, &tets, &density, &fixed, &[], &prm).unwrap();
        assert!(!out.report.splits.is_empty());
        assert_eq!(out.points.len(), n + out.report.splits.len());
        assert_eq!(&out.points[..n], &p0[..]);
        let (area1, vol1) = interface_area_and_volumes(&out.points, &out.tets, &out.density);
        assert!((area1 - area0).abs() < 1e-9 * area0);
        for (d, v) in &vol0 {
            assert!((vol1[d] - v).abs() < 1e-9 * v);
        }
        let in_face = |x: &[f64; 3], y: &[f64; 3]| (0..3).any(|d| (x[d].abs() < 1e-12 && y[d].abs() < 1e-12) || ((x[d] - 2.0).abs() < 1e-12 && (y[d] - 2.0).abs() < 1e-12));
        for c in &out.tets {
            let q: [[f64; 3]; 4] = std::array::from_fn(|k| out.points[c[k] as usize]);
            assert!(aspect_ratio(&q).1 > 0.0);
            for (a, b) in [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
                let (x, y) = (&out.points[c[a] as usize], &out.points[c[b] as usize]);
                if !in_face(x, y) {
                    assert!(norm(&sub(x, y)) <= 1.5 * 0.6 + 1e-12, "edge {} left", norm(&sub(x, y)));
                }
            }
        }
    }

    // AI-FUNC-SUMMARY: Verify splits stay inside the region, never cut an edge of two fixed nodes, and that a split without a size for every node is refused.
    #[test]
    fn splits_stay_in_the_region_and_off_fixed_edges() {
        let (pts, tets) = cube(3);
        let n = pts.len() / 3;
        let density = vec![1000i64; tets.len() / 4];
        let mut fixed = vec![false; n];
        for (k, f) in fixed.iter_mut().enumerate() {
            *f = pts[3 * k + 2] > 2.5;
        }
        let region: Vec<u32> = (0..(tets.len() / 4) as u32).filter(|&j| {
            let c = &tets[4 * j as usize..4 * j as usize + 4];
            c.iter().all(|&v| pts[3 * v as usize] <= 1.0 && pts[3 * v as usize + 1] <= 1.0)
        }).collect();
        let prm = RepairParams { limit: 1e9, split: true, size: Some(vec![0.4; n]), region: Some(region), rings: 0, ..RepairParams::default() };
        let out = repair(&pts, &tets, &density, &fixed, &[], &prm).unwrap();
        assert!(!out.report.splits.is_empty());
        for s in &out.report.splits {
            let (a, b) = (s.edge[0] as usize, s.edge[1] as usize);
            assert!(!(fixed[a] && fixed[b]));
            for v in [a, b] {
                assert!(pts[3 * v] <= 1.0 && pts[3 * v + 1] <= 1.0);
            }
        }
        let bad = RepairParams { split: true, size: Some(vec![0.4; n - 1]), ..RepairParams::default() };
        assert!(repair(&pts, &tets, &density, &fixed, &[], &bad).is_err());
    }

    // AI-FUNC-SUMMARY: Verify a repair across a two-density mesh leaves the faces between the densities exactly as they were, and that two runs agree.
    #[test]
    fn repair_keeps_the_faces_between_densities_and_is_deterministic() {
        let (mut pts, tets) = cube(4);
        let m = tets.len() / 4;
        let cells: Vec<[u32; 4]> = tets.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let density: Vec<i64> = cells
            .iter()
            .map(|c| if c.iter().map(|&v| pts[3 * v as usize]).sum::<f64>() < 8.0 { 1 } else { 1001 })
            .collect();
        for v in [31usize, 37, 81] {
            pts[3 * v + 1] += 0.93;
        }
        let fixed = vec![false; pts.len() / 3];
        let prm = RepairParams { limit: 10.0, sweeps: 20, wall_tol: 0.0, padding: None, joint_tol: None, seed: 3, ..RepairParams::default() };
        let a = repair(&pts, &tets, &density, &fixed, &[], &prm).unwrap();
        let b = repair(&pts, &tets, &density, &fixed, &[], &prm).unwrap();
        assert!(a.report.bad_before > 0, "the fixture must need repair");
        assert_eq!(a.tets, b.tets);
        assert_eq!(a.points, b.points);
        assert_eq!(interface(&cells, &density), interface(&a.tets, &a.density));
        assert_eq!(a.density.iter().filter(|&&d| d == 1).count() + a.density.iter().filter(|&&d| d == 1001).count(), a.tets.len());
        assert!(m > 0);
    }

    // AI-FUNC-SUMMARY: Verify a flat cell with a face and every corner on the padding is given to it, and one reaching into the body by a corner is not (simHelper's tests of the same rule).
    #[test]
    fn a_flat_cell_goes_to_the_padding_only_with_every_corner_on_it() {
        let prm = RepairParams { limit: 10.0, sweeps: 20, wall_tol: 0.0, padding: Some(1000), joint_tol: None, seed: 0, ..RepairParams::default() };
        let pts = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.5, 0.5, 1.0, 0.5, 0.5, -1.0];
        let tets = [0, 1, 2, 3, 0, 1, 2, 4, 1, 3, 2, 4, 0, 2, 3, 5, 0, 3, 1, 5];
        let r = repair(&pts, &tets, &[1001, 1000, 1000, 1001, 1001], &[false; 6], &[], &prm).unwrap();
        assert_eq!(r.report.to_padding.len(), 1);
        assert_eq!(r.report.to_padding[0].from, 1001);
        // corner 6 lies in the plane of the flat cell, under the body only
        let pts = [
            0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 0.5, 0.5, 1.0, 0.5, 0.5, -1.0, -1.0, -1.0, 0.0,
        ];
        let tets = [6, 1, 2, 3, 1, 3, 2, 4, 6, 2, 3, 5, 6, 3, 1, 5, 0, 6, 1, 5];
        let r = repair(&pts, &tets, &[1001, 1000, 1001, 1001, 1001], &[false; 7], &[], &prm).unwrap();
        assert!(r.report.to_padding.is_empty());
        assert_eq!(r.density.iter().filter(|&&d| d == 1000).count(), 1);
    }

    // AI-FUNC-SUMMARY: Verify the score is the aspect ratio without thresholds and is raised by a dihedral or height threshold a cell breaks.
    #[test]
    fn the_score_is_the_ratio_unless_a_threshold_is_broken() {
        let q = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.3, 0.3, 0.05]];
        let (r, _) = aspect_ratio(&q);
        assert_eq!(cell_score(&q, 10.0, None, None).0, r);
        let d = min_dihedral(&q);
        let h = min_height(&q);
        assert!(d > 0.0 && d < 20.0 && h > 0.0);
        assert!((cell_score(&q, 10.0, Some(2.0 * d), None).0 - r.max(20.0)).abs() < 1e-9);
        assert!((cell_score(&q, 10.0, None, Some(4.0 * h)).0 - r.max(40.0)).abs() < 1e-9);
        let s = 1.0 / 2f64.sqrt();
        let reg = [[1.0, 0.0, -s], [-1.0, 0.0, -s], [0.0, 1.0, s], [0.0, -1.0, s]];
        assert!((min_dihedral(&reg) - (1.0f64 / 3.0).acos().to_degrees()).abs() < 1e-9);
    }

    // AI-FUNC-SUMMARY: Verify a dihedral threshold makes a flattened but low-ratio neighbourhood bad and the repair raises its smallest angle, while the same mesh without the threshold is left alone.
    #[test]
    fn a_dihedral_threshold_is_repaired() {
        let (mut pts, tets) = cube(3);
        let centre = 21usize;
        pts[3 * centre + 2] += 0.45;
        let density = vec![1001i64; tets.len() / 4];
        let fixed = vec![false; pts.len() / 3];
        let plain = RepairParams { limit: 10.0, ..RepairParams::default() };
        let r0 = repair(&pts, &tets, &density, &fixed, &[], &plain).unwrap();
        let cells: Vec<[[f64; 3]; 4]> = tets
            .chunks_exact(4)
            .map(|c| std::array::from_fn(|k| [pts[3 * c[k] as usize], pts[3 * c[k] as usize + 1], pts[3 * c[k] as usize + 2]]))
            .collect();
        let before = cells.iter().map(min_dihedral).fold(180.0, f64::min);
        let want = before + 5.0;
        let strict = RepairParams { limit: 10.0, min_dihedral: Some(want), ..RepairParams::default() };
        let r1 = repair(&pts, &tets, &density, &fixed, &[], &strict).unwrap();
        assert_eq!(r0.report.bad_before, 0, "no cell is over the ratio limit");
        assert!(r1.report.bad_before > 0, "the threshold makes cells bad");
        assert!(r1.report.dihedral_min_after > before + 1.0, "{} -> {}", before, r1.report.dihedral_min_after);
        assert_eq!(r1.report.inverted_after, 0);
    }

    // AI-FUNC-SUMMARY: Verify a repair given a region changes no node and no cell outside the region grown by its rings.
    #[test]
    fn nothing_changes_outside_the_region() {
        let (mut pts, tets) = cube(4);
        for v in [31usize, 81] {
            pts[3 * v + 1] += 0.93;
        }
        let m = tets.len() / 4;
        let density = vec![1001i64; m];
        let fixed = vec![false; pts.len() / 3];
        let cells: Vec<[u32; 4]> = tets.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let region: Vec<u32> = (0..m as u32).filter(|&j| cells[j as usize].contains(&31)).collect();
        let prm = RepairParams { limit: 10.0, region: Some(region.clone()), rings: 1, ..RepairParams::default() };
        let out = repair(&pts, &tets, &density, &fixed, &[], &prm).unwrap();
        let mut grown: BTreeSet<u32> = region.iter().copied().collect();
        let nodes: BTreeSet<u32> = grown.iter().flat_map(|&j| cells[j as usize]).collect();
        for (j, c) in cells.iter().enumerate() {
            if c.iter().any(|v| nodes.contains(v)) {
                grown.insert(j as u32);
            }
        }
        let inside: BTreeSet<u32> = grown.iter().flat_map(|&j| cells[j as usize]).collect();
        for (k, p) in out.points.iter().enumerate() {
            if !inside.contains(&(k as u32)) {
                assert_eq!(p, &[pts[3 * k], pts[3 * k + 1], pts[3 * k + 2]], "node {k} outside the region moved");
            }
        }
        let kept: BTreeSet<[u32; 4]> = out.tets.iter().copied().collect();
        for (j, c) in cells.iter().enumerate() {
            if !grown.contains(&(j as u32)) {
                assert!(kept.contains(c), "cell {j} outside the region changed");
            }
        }
        let p81 = &out.points[81];
        assert_eq!(p81, &[pts[243], pts[244], pts[245]], "the bad node outside the region stays");
    }

    // AI-FUNC-SUMMARY: Verify a node pushed onto its neighbour inside one density is collapsed away with `collapse`: the volume is kept, no cell is inverted, the collapse is logged, and without `collapse` the same mesh has none.
    #[test]
    fn a_squeezed_node_is_collapsed_inside_one_density() {
        let (mut pts, tets) = cube(3);
        // node 21 (1,1,1) almost onto node 22 (2,1,1); 22 is fixed so only 21 can go
        pts[3 * 21] = 1.97;
        let density = vec![1001i64; tets.len() / 4];
        let mut fixed = vec![false; pts.len() / 3];
        fixed[22] = true;
        let vol = |p: &[[f64; 3]], t: &[[u32; 4]]| -> f64 {
            t.iter().map(|c| aspect_ratio(&[p[c[0] as usize], p[c[1] as usize], p[c[2] as usize], p[c[3] as usize]]).1).sum()
        };
        let p0: Vec<[f64; 3]> = pts.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
        let c0: Vec<[u32; 4]> = tets.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let fixed21 = { let mut f = fixed.clone(); f[21] = true; f };
        let base = RepairParams { limit: 10.0, ..RepairParams::default() };
        let plain = repair(&pts, &tets, &density, &fixed21, &[], &base).unwrap();
        let with = repair(&pts, &tets, &density, &fixed, &[], &RepairParams { collapse: true, ..base.clone() }).unwrap();
        assert!(plain.report.collapses.is_empty());
        assert!(plain.report.over_limit_after > 0, "with both nodes fixed the squeeze stays");
        assert!(!with.report.collapses.is_empty(), "the squeezed node is collapsed");
        assert!(with.report.collapses.iter().all(|c| !c.on_surface));
        assert_eq!(with.report.inverted_after, 0);
        assert!((vol(&with.points, &with.tets) - vol(&p0, &c0)).abs() < 1e-9);
        assert!(with.tets.iter().all(|c| !c.contains(&with.report.collapses[0].removed)));
    }

    // AI-FUNC-SUMMARY: Verify a node on the wall between two densities is collapsed only with collapse_tol > 0, only along the wall, and the wall stays the plane it was.
    #[test]
    fn a_wall_node_is_collapsed_only_along_the_wall() {
        let (mut pts, tets) = cube(4);
        let cells: Vec<[u32; 4]> = tets.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let density: Vec<i64> = cells
            .iter()
            .map(|c| if c.iter().map(|&v| pts[3 * v as usize]).sum::<f64>() < 8.0 { 1 } else { 1001 })
            .collect();
        // node 32 (2,1,1) on the wall x = 2, pushed along it almost onto node 37 (2,2,1)
        assert_eq!(&pts[3 * 32..3 * 32 + 3], &[2.0, 1.0, 1.0]);
        pts[3 * 32 + 1] = 1.96;
        let fixed = vec![false; pts.len() / 3];
        let base = RepairParams { limit: 10.0, collapse: true, ..RepairParams::default() };
        let off = repair(&pts, &tets, &density, &fixed, &[], &base).unwrap();
        assert!(off.report.collapses.iter().all(|c| !c.on_surface), "collapse_tol 0 keeps every wall node");
        let on = repair(&pts, &tets, &density, &fixed, &[], &RepairParams { collapse_tol: 1e-6, ..base }).unwrap();
        assert!(on.report.collapses.iter().any(|c| c.on_surface), "the wall node is collapsed along the wall");
        assert_eq!(on.report.inverted_after, 0);
        for f in interface(&on.tets, &on.density) {
            assert!(f.iter().all(|&v| on.points[v as usize][0] == 2.0), "a wall face left the plane x = 2");
        }
    }

    // AI-FUNC-SUMMARY: Verify ragged inputs and out-of-range indices are refused.
    #[test]
    fn refuses_bad_inputs() {
        let prm = RepairParams { limit: 10.0, sweeps: 20, wall_tol: 0.0, padding: None, joint_tol: None, seed: 0, ..RepairParams::default() };
        assert!(repair(&[0.0; 12], &[0, 1, 2, 4], &[1], &[false; 4], &[], &prm).is_err());
        assert!(repair(&[0.0; 12], &[0, 1, 2, 3], &[1, 2], &[false; 4], &[], &prm).is_err());
    }
}
