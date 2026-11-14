// Tets of one patch with the local operations of the local-cut repair (tet-repair mode: local):
// edge split, edge collapse with checks, flips 3-2 / 4-4 / 2-3 and edge removal (rings of 5 to 7) inside one region, and the quality q.
// Port of class Patch of Cohesive-Layer-Simulation code/mesh/seam_local_cut.py.

use super::refsurf::VOID;
use crate::geometry::tet_smooth::quality::{cross, dot, norm, sub, P4, EDGES};

// Faces of a cell in the prototype's order (only the order of the flip attempts depends on it).
pub const LFACES: [[usize; 3]; 4] = [[0, 1, 2], [0, 3, 1], [1, 3, 2], [2, 3, 0]];

// AI-FUNC-SUMMARY: What q carries besides 1 / AR: smallest dihedral (deg) and height wanted, the 1 / AR limit they are scaled to, and 1 / (hard AR ceiling); carries no behaviour.
#[derive(Clone, Copy, Debug)]
pub struct Crit {
    pub min_dihedral: f64,
    pub min_height: f64,
    pub qlimit: f64,
    pub qhard: f64,
}

// Share of the local matrix thickness a cell's height must reach where the film is thinner than min_height / HEIGHT_SHARE
// (a cell between two walls cannot be higher than their distance).
pub const HEIGHT_SHARE: f64 = 0.7;

// AI-FUNC-SUMMARY: Counters of the operations done on a patch; carries no behaviour.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ops {
    pub split: usize,
    pub collapse: usize,
    pub flip: usize,
    pub smooth: usize,
    // surface edge swaps (also counted in flip)
    pub swap: usize,
}

// AI-FUNC-SUMMARY:
// Purpose: Quality q of one cell: 1 / aspect ratio (YAFEQ: circumradius / (3 x inradius), regular tet 1), lowered to the dihedral and height ratios when `crit` is given.
// Inputs: corner positions; optional criteria.
// Returns: q > 0 for a positive cell (qlimit x dihedral / min_dihedral and qlimit x height / min_height enter as a minimum; below 1 / ceiling
//   q is 0.01 / AR, so a cell over the hard ceiling is never traded for the other two); V / L^3 (at most -1e-12) for an inverted or flat cell.
// Side effects: None.
// Notes: A threshold of 0 drops its term. Same numbers as seam_local_cut.Patch.q with signed = True.
pub fn quality_q(p: &P4, crit: Option<&Crit>) -> f64 {
    let u = sub(&p[1], &p[0]);
    let v = sub(&p[2], &p[0]);
    let w = sub(&p[3], &p[0]);
    let vw = cross(&v, &w);
    let vol = dot(&u, &vw) / 6.0;
    if vol <= 0.0 || vol.is_nan() {
        let mut l = norm(&u).max(norm(&v)).max(norm(&w));
        l = l.max(norm(&sub(&p[2], &p[1]))).max(norm(&sub(&p[3], &p[1]))).max(norm(&sub(&p[3], &p[2])));
        let s = vol / (l * l * l);
        return if s < -1e-12 { s } else { -1e-12 };
    }
    let wu = cross(&w, &u);
    let uv = cross(&u, &v);
    let n = [[-vw[0] - wu[0] - uv[0], -vw[1] - wu[1] - uv[1], -vw[2] - wu[2] - uv[2]], vw, wu, uv];
    let af = [0.5 * norm(&n[0]), 0.5 * norm(&n[1]), 0.5 * norm(&n[2]), 0.5 * norm(&n[3])];
    let (u2, v2, w2) = (dot(&u, &u), dot(&v, &v), dot(&w, &w));
    let num = norm(&[u2 * vw[0] + v2 * wu[0] + w2 * uv[0], u2 * vw[1] + v2 * wu[1] + w2 * uv[1], u2 * vw[2] + v2 * wu[2] + w2 * uv[2]]);
    let amin = af[0].min(af[1]).min(af[2]).min(af[3]);
    if num <= 0.0 || amin <= 0.0 || num.is_nan() || amin.is_nan() {
        return -1e-12;
    }
    let mut qv = 9.0 * vol / (af[0] + af[1] + af[2] + af[3]) / (num / (12.0 * vol));
    if qv.is_nan() {
        return -1e-12;
    }
    if let Some(c) = crit {
        if qv < c.qhard {
            return 0.01 * qv;
        }
        if c.min_dihedral > 0.0 {
            let mut cmin = f64::INFINITY;
            for i in 0..4 {
                for j in (i + 1)..4 {
                    cmin = cmin.min(dot(&n[i], &n[j]) / (4.0 * af[i] * af[j]));
                }
            }
            let dih = (-cmin).clamp(-1.0, 1.0).acos().to_degrees();
            qv = qv.min(c.qlimit * dih / c.min_dihedral);
        }
        if c.min_height > 0.0 {
            let amax = af[0].max(af[1]).max(af[2]).max(af[3]);
            qv = qv.min(c.qlimit * 3.0 * vol / amax / c.min_height);
        }
    }
    qv
}

// AI-FUNC-SUMMARY: Unordered pair of region labels, smaller first; returns (i64, i64); side effects: none.
#[inline]
fn pair(a: i64, b: i64) -> (i64, i64) {
    if a < b { (a, b) } else { (b, a) }
}

// AI-FUNC-SUMMARY: The four nodes of a cell, ascending (its identity whatever the orientation); returns [u32; 4]; side effects: none.
#[inline]
fn key(t: &[u32; 4]) -> [u32; 4] {
    let mut k = *t;
    k.sort_unstable();
    k
}

// AI-FUNC-SUMMARY: Cells of one patch (dead cells keep their slot, ids only grow), cells at every node, fixed and wall flags, and operation counters; carries the mesh the local operations edit.
#[derive(Clone)]
pub struct LocalPatch {
    pub x: Vec<[f64; 3]>,
    pub tets: Vec<[u32; 4]>,
    pub reg: Vec<i64>,
    pub alive: Vec<bool>,
    pub live: usize,
    pub n2t: Vec<Vec<u32>>,
    pub fix: Vec<bool>,
    pub wall: Vec<bool>,
    // node on a free face of the whole mesh (not merely of this patch)
    pub bnd: Vec<bool>,
    // faces (ascending nodes, sorted) that have a cell outside the patch although all three nodes are free-face nodes
    pub closed: Vec<[u32; 3]>,
    // matrix thickness at the node (inf away from a thin film); a cell's height target is min(min_height, HEIGHT_SHARE x the smallest of its nodes)
    pub gap: Vec<f64>,
    // node on a fold of a free face (an edge whose two free faces differ by more than the fold angle); empty: none
    pub fold: Vec<bool>,
    // factor (<= 1) on q of a matrix cell at a fold node away from thin films: such a cell passes at AR <= factor x limit, dihedral >= min / factor, height >= min / factor
    pub strict: f64,
    // node added by a split of this clean-up: never collapsed away (a refinement must not be undone one node at a time)
    pub keep: Vec<bool>,
    // node on a line where surfaces of different kinds meet (v3): never moved, but it may be collapsed along the line
    pub line: Vec<bool>,
    // region whose cells get the thin-film height target (the matrix); i64::MAX: none
    pub film: i64,
    pub crit: Option<Crit>,
    pub ops: Ops,
}

impl LocalPatch {
    // AI-FUNC-SUMMARY:
    // Purpose: Build a patch from local arrays.
    // Inputs: node positions, cells (local node numbers), region label per cell, fixed flag per node.
    // Returns: LocalPatch with no wall flag set and no criteria.
    // Side effects: None.
    pub fn new(x: &[[f64; 3]], tets: &[[u32; 4]], reg: &[i64], fixed: &[bool]) -> Self {
        let mut p = LocalPatch {
            x: x.to_vec(),
            tets: Vec::with_capacity(tets.len() * 2),
            reg: Vec::with_capacity(tets.len() * 2),
            alive: Vec::with_capacity(tets.len() * 2),
            live: 0,
            n2t: vec![Vec::new(); x.len()],
            fix: fixed.to_vec(),
            wall: vec![false; x.len()],
            bnd: vec![false; x.len()],
            closed: Vec::new(),
            gap: vec![f64::INFINITY; x.len()],
            fold: vec![false; x.len()],
            strict: 1.0,
            keep: vec![false; x.len()],
            line: vec![false; x.len()],
            film: i64::MAX,
            crit: None,
            ops: Ops::default(),
        };
        for (t, &r) in tets.iter().zip(reg) {
            p.add(*t, r);
        }
        p
    }

    // AI-FUNC-SUMMARY: Append a live cell and register it at its nodes; returns its id; side effects: mutates the patch.
    pub fn add(&mut self, t: [u32; 4], r: i64) -> u32 {
        let i = self.tets.len() as u32;
        self.tets.push(t);
        self.reg.push(r);
        self.alive.push(true);
        self.live += 1;
        for &n in &t {
            self.n2t[n as usize].push(i);
        }
        i
    }

    // AI-FUNC-SUMMARY: Remove a live cell from the node lists (its slot stays); returns nothing; side effects: mutates the patch.
    pub fn kill(&mut self, i: u32) {
        debug_assert!(self.alive[i as usize]);
        self.alive[i as usize] = false;
        self.live -= 1;
        for &n in &self.tets[i as usize] {
            let l = &mut self.n2t[n as usize];
            if let Some(k) = l.iter().position(|&c| c == i) {
                l.remove(k);
            }
        }
    }

    // AI-FUNC-SUMMARY: Bring a killed cell back under its old id; returns nothing; side effects: mutates the patch.
    fn revive(&mut self, i: u32) {
        self.alive[i as usize] = true;
        self.live += 1;
        for &n in &self.tets[i as usize] {
            self.n2t[n as usize].push(i);
        }
    }

    // AI-FUNC-SUMMARY: Drop every cell with id >= mark (the cells added since); returns nothing; side effects: mutates the patch.
    fn rollback(&mut self, mark: usize) {
        for i in (mark..self.tets.len()).rev() {
            if self.alive[i] {
                self.kill(i as u32);
            }
        }
        self.tets.truncate(mark);
        self.reg.truncate(mark);
        self.alive.truncate(mark);
    }

    // AI-FUNC-SUMMARY: Corner positions of a cell; returns P4; side effects: none.
    #[inline]
    pub fn pts(&self, t: &[u32; 4]) -> P4 {
        [self.x[t[0] as usize], self.x[t[1] as usize], self.x[t[2] as usize], self.x[t[3] as usize]]
    }

    // AI-FUNC-SUMMARY: Signed volume of a cell; returns f64; side effects: none.
    #[inline]
    pub fn vol(&self, t: &[u32; 4]) -> f64 {
        crate::geometry::tet_smooth::quality::volume(&self.pts(t))
    }

    // AI-FUNC-SUMMARY: Quality q of a cell of region r with the patch's criteria (see quality_q; the height term uses height_target); returns f64; side effects: none.
    #[inline]
    pub fn q(&self, t: &[u32; 4], r: i64) -> f64 {
        match self.crit {
            Some(mut c) => {
                c.min_height = self.height_target(t, r, c.min_height);
                self.strict_of(t, r) * quality_q(&self.pts(t), Some(&c))
            }
            None => quality_q(&self.pts(t), None),
        }
    }

    // AI-FUNC-SUMMARY: Factor on the thresholds of a cell of region r: `strict` for a matrix cell with a node on a free-face fold and no node in a thin film, else 1; returns f64; side effects: none.
    #[inline]
    pub fn strict_of(&self, t: &[u32; 4], r: i64) -> f64 {
        if self.strict < 1.0 && r == self.film && t.iter().any(|&n| self.fold[n as usize]) && t.iter().all(|&n| self.gap[n as usize].is_infinite()) {
            self.strict
        } else {
            1.0
        }
    }

    // AI-FUNC-SUMMARY: Height wanted of a cell of region r: min_height, for a matrix cell lowered to HEIGHT_SHARE x the smallest matrix thickness at its nodes in a thinner film; returns f64; side effects: none.
    #[inline]
    pub fn height_target(&self, t: &[u32; 4], r: i64, min_height: f64) -> f64 {
        if r != self.film {
            return min_height;
        }
        let g = self.gap[t[0] as usize].min(self.gap[t[1] as usize]).min(self.gap[t[2] as usize]).min(self.gap[t[3] as usize]);
        min_height.min(HEIGHT_SHARE * g)
    }

    // AI-FUNC-SUMMARY: 1 / aspect ratio of a cell alone (negative when inverted); returns f64; side effects: none.
    #[inline]
    pub fn q_ar(&self, t: &[u32; 4]) -> f64 {
        quality_q(&self.pts(t), None)
    }

    // AI-FUNC-SUMMARY: Smallest q over the given cells (`default` for none); returns f64; side effects: none.
    pub fn min_q(&self, cells: &[([u32; 4], i64)], default: f64) -> f64 {
        let mut m = f64::INFINITY;
        for (t, r) in cells {
            m = m.min(self.q(t, *r));
        }
        if cells.is_empty() { default } else { m }
    }

    // AI-FUNC-SUMMARY: Length of the edge u-v; returns f64; side effects: none.
    #[inline]
    pub fn length(&self, u: u32, v: u32) -> f64 {
        norm(&sub(&self.x[u as usize], &self.x[v as usize]))
    }

    // AI-FUNC-SUMMARY: Every edge of the live cells as (lower node, higher node), sorted; returns Vec<(u32, u32)>; side effects: none.
    pub fn edges(&self) -> Vec<(u32, u32)> {
        let mut out = Vec::with_capacity(self.live * 6);
        for (i, t) in self.tets.iter().enumerate() {
            if !self.alive[i] {
                continue;
            }
            for e in &EDGES {
                let (a, b) = (t[e[0]], t[e[1]]);
                out.push(if a < b { (a, b) } else { (b, a) });
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    // AI-FUNC-SUMMARY: Ids of the cells round the edge u-v, ascending; returns Vec<u32>; side effects: none.
    pub fn around(&self, u: u32, v: u32) -> Vec<u32> {
        let mut out: Vec<u32> = self.n2t[u as usize].iter().copied().filter(|&i| self.tets[i as usize].contains(&v)).collect();
        out.sort_unstable();
        out
    }

    // AI-FUNC-SUMMARY: Whether a live cell has the edge u-v; returns bool; side effects: none.
    pub fn has_edge(&self, u: u32, v: u32) -> bool {
        self.n2t[u as usize].iter().any(|&i| self.tets[i as usize].contains(&v))
    }

    // AI-FUNC-SUMMARY: Ids of the cells at a node, ascending; returns Vec<u32>; side effects: none.
    pub fn star(&self, n: u32) -> Vec<u32> {
        let mut s = self.n2t[n as usize].clone();
        s.sort_unstable();
        s
    }

    // AI-FUNC-SUMMARY: The cells other than `i` that have the three nodes of a face (one in a manifold mesh, none on the border); returns Vec<u32>; side effects: none.
    pub fn across(&self, i: u32, g: &[u32; 3]) -> Vec<u32> {
        self.n2t[g[0] as usize]
            .iter()
            .copied()
            .filter(|&j| j != i && self.tets[j as usize].contains(&g[1]) && self.tets[j as usize].contains(&g[2]))
            .collect()
    }

    // AI-FUNC-SUMMARY: Nodes sharing a cell with n, ascending, without n; returns Vec<u32>; side effects: none.
    pub fn neighbours(&self, n: u32) -> Vec<u32> {
        let mut out: Vec<u32> = self.n2t[n as usize].iter().flat_map(|&i| self.tets[i as usize]).filter(|&m| m != n).collect();
        out.sort_unstable();
        out.dedup();
        out
    }

    // AI-FUNC-SUMMARY: Region pairs separated by the faces that contain the edge u-v, sorted; returns Vec<(i64, i64)>; side effects: none.
    pub fn face_pairs(&self, u: u32, v: u32) -> Vec<(i64, i64)> {
        let mut by: Vec<(u32, i64)> = Vec::new();
        for i in self.around(u, v) {
            for &w in &self.tets[i as usize] {
                if w != u && w != v {
                    by.push((w, self.reg[i as usize]));
                }
            }
        }
        by.sort_unstable();
        let mut out = Vec::new();
        let mut k = 0;
        while k < by.len() {
            let mut e = k;
            while e < by.len() && by[e].0 == by[k].0 {
                e += 1;
            }
            if e - k == 2 && by[k].1 != by[k + 1].1 {
                out.push(pair(by[k].1, by[k + 1].1));
            } else if e - k == 1 && self.is_free(&[u, v, by[k].0]) {
                out.push(pair(by[k].1, VOID));
            }
            k = e;
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    // AI-FUNC-SUMMARY: Region pairs separated by the faces at node u, sorted; returns Vec<(i64, i64)>; side effects: none.
    pub fn node_pairs(&self, u: u32) -> Vec<(i64, i64)> {
        let mut by: Vec<([u32; 3], i64)> = Vec::new();
        for &i in &self.n2t[u as usize] {
            let t = &self.tets[i as usize];
            for f in &LFACES {
                let mut g = [t[f[0]], t[f[1]], t[f[2]]];
                if g.contains(&u) {
                    g.sort_unstable();
                    by.push((g, self.reg[i as usize]));
                }
            }
        }
        by.sort_unstable();
        let mut out = Vec::new();
        let mut k = 0;
        while k < by.len() {
            let mut e = k;
            while e < by.len() && by[e].0 == by[k].0 {
                e += 1;
            }
            if e - k == 2 && by[k].1 != by[k + 1].1 {
                out.push(pair(by[k].1, by[k + 1].1));
            } else if e - k == 1 && self.is_free(&by[k].0) {
                out.push(pair(by[k].1, VOID));
            }
            k = e;
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    // AI-FUNC-SUMMARY: Whether a face that has one cell in the patch is a free face of the whole mesh: its three nodes are free-face nodes and no cell outside the patch has it; returns bool; side effects: none.
    pub fn is_free(&self, g: &[u32; 3]) -> bool {
        if !g.iter().all(|&n| self.bnd[n as usize]) {
            return false;
        }
        let mut k = *g;
        k.sort_unstable();
        self.closed.binary_search(&k).is_err()
    }

    // AI-FUNC-SUMMARY:
    // Purpose: The surface triangles at the given nodes: faces between two regions and free faces, each once, oriented out of the
    //   non-matrix cell (into the matrix; a seam between two non-matrix regions: out of the one with the smaller label) or out of the mesh.
    // Inputs: the nodes, the matrix label.
    // Returns: (triangles as node triples, free flag of each, manifold): manifold is false when an edge at one of the nodes (not both ends fixed) has other than two of these
    //   triangles of one kind (region pair), unless it joins two line nodes and has one triangle of each of three or more kinds (an edge of the line).
    // Side effects: None. Triangles in ascending order of their sorted nodes.
    pub fn fan(&self, nodes: &[u32], matrix: i64) -> (Vec<[u32; 3]>, Vec<bool>, bool) {
        let mut by: Vec<([u32; 3], u32, usize)> = Vec::new();
        let mut seen: Vec<u32> = Vec::new();
        for &u in nodes {
            for &i in &self.n2t[u as usize] {
                if seen.contains(&i) {
                    continue;
                }
                seen.push(i);
                let t = &self.tets[i as usize];
                for (fi, f) in LFACES.iter().enumerate() {
                    let mut g = [t[f[0]], t[f[1]], t[f[2]]];
                    if g.iter().any(|n| nodes.contains(n)) {
                        g.sort_unstable();
                        by.push((g, i, fi));
                    }
                }
            }
        }
        by.sort_unstable();
        let (mut tris, mut free) = (Vec::new(), Vec::new());
        let mut kinds: Vec<(i64, i64)> = Vec::new();
        let oriented = |i: u32, fi: usize| -> [u32; 3] {
            // LFACES point into the cell for a positive cell: reverse to point out of it
            let t = &self.tets[i as usize];
            let f = &LFACES[fi];
            [t[f[0]], t[f[2]], t[f[1]]]
        };
        let mut k = 0;
        while k < by.len() {
            let mut e = k;
            while e < by.len() && by[e].0 == by[k].0 {
                e += 1;
            }
            if e - k == 2 {
                let (ra, rb) = (self.reg[by[k].1 as usize], self.reg[by[k + 1].1 as usize]);
                if ra != rb {
                    let s = if ra == matrix || (rb != matrix && rb < ra) { k + 1 } else { k };
                    tris.push(oriented(by[s].1, by[s].2));
                    free.push(false);
                    kinds.push(pair(ra, rb));
                }
            } else if e - k == 1 && self.is_free(&by[k].0) {
                tris.push(oriented(by[k].1, by[k].2));
                free.push(true);
                kinds.push(pair(self.reg[by[k].1 as usize], VOID));
            }
            k = e;
        }
        let mut edges: Vec<((u32, u32), (i64, i64))> = Vec::new();
        for (g, kd) in tris.iter().zip(&kinds) {
            for (a, b) in [(g[0], g[1]), (g[1], g[2]), (g[2], g[0])] {
                if nodes.contains(&a) || nodes.contains(&b) {
                    edges.push((if a < b { (a, b) } else { (b, a) }, *kd));
                }
            }
        }
        edges.sort_unstable();
        let mut manifold = true;
        let mut k = 0;
        while k < edges.len() {
            let mut e = k;
            while e < edges.len() && edges[e].0 == edges[k].0 {
                e += 1;
            }
            // an edge with both ends fixed may have cells outside the patch: not judged
            let (a, b) = edges[k].0;
            // two triangles of one kind, or (an edge of a line between two line nodes) one triangle of each of several kinds
            let one_kind = edges[k..e].iter().all(|q| q.1 == edges[k].1);
            let on_line = self.line[a as usize] && self.line[b as usize] && e - k > 2 && edges[k..e].windows(2).all(|w| w[0].1 != w[1].1);
            if !((one_kind && e - k == 2) || on_line) && !(self.fix[a as usize] && self.fix[b as usize]) {
                manifold = false;
            }
            k = e;
        }
        (tris, free, manifold)
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Split the edge u-v at point p: every cell round the edge is bisected, so the mesh stays conforming.
    // Inputs: the edge, the new node's position (the new node is a wall node when the edge lies in a region interface or a free face, a free-face node when in a free face).
    // Returns: the new node's number.
    // Side effects: Adds a node and replaces the cells round the edge by twice as many.
    pub fn split(&mut self, u: u32, v: u32, p: [f64; 3]) -> u32 {
        let w = self.x.len() as u32;
        let pairs = self.face_pairs(u, v);
        self.x.push(p);
        self.n2t.push(Vec::new());
        self.fix.push(false);
        self.keep.push(true);
        self.line.push(false);
        let around = self.around(u, v);
        self.wall.push(!pairs.is_empty());
        self.bnd.push(pairs.iter().any(|q| q.0 == VOID || q.1 == VOID));
        self.gap.push(if pairs.is_empty() { f64::INFINITY } else { self.gap[u as usize].min(self.gap[v as usize]) });
        self.fold.push(self.fold[u as usize] && self.fold[v as usize] && self.bnd[w as usize]);
        for i in around {
            let (t, r) = (self.tets[i as usize], self.reg[i as usize]);
            self.kill(i);
            self.add(t.map(|n| if n == v { w } else { n }), r);
            self.add(t.map(|n| if n == u { w } else { n }), r);
        }
        self.ops.split += 1;
        w
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Try the collapse u -> v (u disappears, v stays where it is).
    // Inputs: the edge; check(patch, ids of the cells that moved to v, (worst q of the surviving cells before, worst q of the whole star before)) decides.
    // Returns: true when done.
    // Side effects: On success removes u's star and adds the moved cells; otherwise the patch is exactly as before (ids included).
    // Notes: Refused without calling check when u is fixed, u is a wall node and v is not, the edge does not run in every region interface
    //   u is on, the link condition fails, a moved cell would not be positive, or a moved cell would duplicate a cell at v.
    pub fn collapse<F: FnMut(&LocalPatch, &[u32], (f64, f64)) -> bool>(&mut self, u: u32, v: u32, mut check: F) -> bool {
        if self.fix[u as usize] || self.keep[u as usize] || (self.wall[u as usize] && !self.wall[v as usize]) {
            return false;
        }
        let need = self.node_pairs(u);
        if !need.is_empty() {
            let have = self.face_pairs(u, v);
            if !need.iter().all(|p| have.contains(p)) {
                return false;
            }
        }
        let dying = self.around(u, v);
        if dying.is_empty() {
            return false;
        }
        let mut link: Vec<u32> = dying.iter().flat_map(|&i| self.tets[i as usize]).filter(|&n| n != u && n != v).collect();
        link.sort_unstable();
        link.dedup();
        let (nu, nv) = (self.neighbours(u), self.neighbours(v));
        let common: Vec<u32> = nu.iter().copied().filter(|n| nv.binary_search(n).is_ok()).collect();
        if common != link {
            return false;
        }
        let star = self.star(u);
        let mut q_surv = f64::INFINITY;
        let mut q_all = f64::INFINITY;
        let mut any_surv = false;
        let mut moved_t: Vec<([u32; 4], i64)> = Vec::new();
        for &i in &star {
            let t = self.tets[i as usize];
            let q = self.q(&t, self.reg[i as usize]);
            q_all = q_all.min(q);
            if t.contains(&v) {
                continue;
            }
            any_surv = true;
            q_surv = q_surv.min(q);
            moved_t.push((t.map(|n| if n == u { v } else { n }), self.reg[i as usize]));
        }
        if !any_surv {
            q_surv = 1.0;
        }
        if moved_t.iter().any(|(t, _)| self.vol(t) <= 0.0 || self.vol(t).is_nan()) {
            return false;
        }
        for &i in &star {
            self.kill(i);
        }
        let mark = self.tets.len();
        let moved: Vec<u32> = moved_t.iter().map(|&(t, r)| self.add(t, r)).collect();
        let mut keys: Vec<[u32; 4]> = self.n2t[v as usize].iter().map(|&i| key(&self.tets[i as usize])).collect();
        keys.sort_unstable();
        let unique = keys.windows(2).all(|w| w[0] != w[1]);
        if !(unique && check(self, &moved, (q_surv, q_all))) {
            self.rollback(mark);
            for &i in &star {
                self.revive(i);
            }
            return false;
        }
        self.ops.collapse += 1;
        true
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Replace old cells by new ones when the new ones fill the same volume and the worst cell gets better.
    // Inputs: ids of the old cells, the new cells (re-oriented here when negative), their region.
    // Returns: true when done.
    // Side effects: On success replaces the cells; otherwise none.
    // Notes: Refused when the volumes differ by more than 1e-9 relative, the worst q does not rise, or a new cell exists already.
    fn swap(&mut self, old: &[u32], new: &[[u32; 4]], r: i64) -> bool {
        let mut vo = 0.0;
        let mut qo = f64::INFINITY;
        for &i in old {
            let t = self.tets[i as usize];
            vo += self.vol(&t);
            qo = qo.min(self.q(&t, self.reg[i as usize]));
        }
        let mut fixed: Vec<[u32; 4]> = Vec::with_capacity(new.len());
        let mut vn = 0.0;
        let mut qn = f64::INFINITY;
        for t in new {
            let mut t = *t;
            if self.vol(&t) < 0.0 {
                t.swap(0, 1);
            }
            vn += self.vol(&t);
            qn = qn.min(self.q(&t, r));
            fixed.push(t);
        }
        if (vn - vo).abs() > 1e-9 * vo.abs() || qn <= qo || qn.is_nan() || qo.is_nan() {
            return false;
        }
        for t in &fixed {
            let k = key(t);
            if self.n2t[t[0] as usize].iter().any(|i| !old.contains(i) && key(&self.tets[*i as usize]) == k) {
                return false;
            }
        }
        for &i in old {
            self.kill(i);
        }
        for t in fixed {
            self.add(t, r);
        }
        self.ops.flip += 1;
        true
    }

    // AI-FUNC-SUMMARY: Whether the cells all have one region; returns bool; side effects: none.
    fn one_region(&self, ids: &[u32]) -> bool {
        ids.iter().all(|&i| self.reg[i as usize] == self.reg[ids[0] as usize])
    }

    // AI-FUNC-SUMMARY: Flip 3-2: the three cells round the edge u-v (one region) become two on the ring's triangle; returns true when done; side effects: edits the patch on success.
    pub fn flip32(&mut self, u: u32, v: u32) -> bool {
        let ids = self.around(u, v);
        if ids.len() != 3 || !self.one_region(&ids) {
            return false;
        }
        let mut ring: Vec<u32> = ids.iter().flat_map(|&i| self.tets[i as usize]).filter(|&n| n != u && n != v).collect();
        ring.sort_unstable();
        ring.dedup();
        if ring.len() != 3 {
            return false;
        }
        let (a, b, c) = (ring[0], ring[1], ring[2]);
        let r = self.reg[ids[0] as usize];
        self.swap(&ids, &[[a, b, c, u], [a, b, c, v]], r)
    }

    // AI-FUNC-SUMMARY: Flip 4-4: the four cells round the edge u-v (one region) become four round one of the two diagonals of their ring; returns true when done; side effects: edits the patch on success.
    pub fn flip44(&mut self, u: u32, v: u32) -> bool {
        let ids = self.around(u, v);
        if ids.len() != 4 || !self.one_region(&ids) {
            return false;
        }
        let pairs: Vec<[u32; 2]> = ids
            .iter()
            .map(|&i| {
                let o: Vec<u32> = self.tets[i as usize].iter().copied().filter(|&n| n != u && n != v).collect();
                [o[0], o[1]]
            })
            .collect();
        let mut ring = vec![pairs[0][0], pairs[0][1]];
        let mut left: Vec<[u32; 2]> = pairs[1..].to_vec();
        while !left.is_empty() {
            let last = *ring.last().unwrap();
            let Some(k) = left.iter().position(|q| q.contains(&last)) else {
                return false;
            };
            let nxt = left.remove(k);
            ring.push(if nxt[1] == last { nxt[0] } else { nxt[1] });
        }
        if ring.len() != 5 || ring[0] != ring[4] {
            return false;
        }
        let (a, b, c, d) = (ring[0], ring[1], ring[2], ring[3]);
        let r = self.reg[ids[0] as usize];
        for (x, y, m, n) in [(a, c, b, d), (b, d, a, c)] {
            if !self.has_edge(x, y) && self.swap(&ids, &[[x, y, u, m], [x, y, m, v], [x, y, v, n], [x, y, n, u]], r) {
                return true;
            }
        }
        false
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Remove the edge u-v when 5 to max_ring cells of one region surround it: the cells are replaced by the cells on the best
    //   triangulation of their ring (each ring triangle joined to u and to v), 2 (n - 2) cells for n.
    // Inputs: the edge, the largest ring taken (at most 7: 42 triangulations).
    // Returns: true when done.
    // Side effects: On success replaces the cells; otherwise none.
    // Notes: A triangulation is skipped when one of its diagonals is an edge already or a new cell is not positive; the one with the best
    //   worst cell is taken, and only when that beats the worst cell before (swap). No node is added, moved or removed; the edge must be
    //   interior to its region (a closed ring). Rings of 3 and 4 are flip32 and flip44.
    pub fn remove_edge(&mut self, u: u32, v: u32, max_ring: usize) -> bool {
        let ids = self.around(u, v);
        let n = ids.len();
        if n < 5 || n > max_ring.min(7) || !self.one_region(&ids) {
            return false;
        }
        let mut left: Vec<[u32; 2]> = ids
            .iter()
            .map(|&i| {
                let o: Vec<u32> = self.tets[i as usize].iter().copied().filter(|&m| m != u && m != v).collect();
                [o[0], o[1]]
            })
            .collect();
        let first = left.remove(0);
        let mut ring = vec![first[0], first[1]];
        while !left.is_empty() {
            let last = *ring.last().unwrap();
            let Some(k) = left.iter().position(|q| q.contains(&last)) else {
                return false;
            };
            let nxt = left.remove(k);
            ring.push(if nxt[1] == last { nxt[0] } else { nxt[1] });
        }
        if ring.len() != n + 1 || ring[0] != ring[n] {
            return false;
        }
        ring.pop();
        let r = self.reg[ids[0] as usize];
        let mut qo = f64::INFINITY;
        for &i in &ids {
            qo = qo.min(self.q(&self.tets[i as usize], r));
        }
        // triangulations of the chain i..=j of ring positions (the polygon closed by the chord j-i)
        fn fill(i: usize, j: usize) -> Vec<Vec<[usize; 3]>> {
            if j < i + 2 {
                return vec![Vec::new()];
            }
            let mut out = Vec::new();
            for k in (i + 1)..j {
                for a in fill(i, k) {
                    for b in fill(k, j) {
                        let mut t = a.clone();
                        t.push([i, k, j]);
                        t.extend(b);
                        out.push(t);
                    }
                }
            }
            out
        }
        let mut best: Option<(f64, Vec<[u32; 4]>)> = None;
        'opt: for opt in fill(0, n - 1) {
            let mut cells = Vec::with_capacity(2 * (n - 2));
            let mut q = f64::INFINITY;
            for g in &opt {
                for (a, b) in [(g[0], g[1]), (g[1], g[2]), (g[0], g[2])] {
                    let d = b - a;
                    if d != 1 && d != n - 1 && self.has_edge(ring[a], ring[b]) {
                        continue 'opt;
                    }
                }
                for apex in [u, v] {
                    let mut t = [ring[g[0]], ring[g[1]], ring[g[2]], apex];
                    if self.vol(&t) < 0.0 {
                        t.swap(0, 1);
                    }
                    if !(self.vol(&t) > 0.0) {
                        continue 'opt;
                    }
                    q = q.min(self.q(&t, r));
                    if !(q > qo) {
                        continue 'opt;
                    }
                    cells.push(t);
                }
            }
            if best.as_ref().is_none_or(|b| q > b.0) {
                best = Some((q, cells));
            }
        }
        let Some((_, cells)) = best else {
            return false;
        };
        self.swap(&ids, &cells, r)
    }

    // AI-FUNC-SUMMARY: Flip 2-3: the two cells on the face a-b-c (one region) become three round the edge joining their apexes; returns true when done; side effects: edits the patch on success.
    pub fn flip23(&mut self, a: u32, b: u32, c: u32) -> bool {
        let mut ids: Vec<u32> = self.n2t[a as usize]
            .iter()
            .copied()
            .filter(|&i| self.tets[i as usize].contains(&b) && self.tets[i as usize].contains(&c))
            .collect();
        ids.sort_unstable();
        if ids.len() != 2 || !self.one_region(&ids) {
            return false;
        }
        let apex = |i: u32| self.tets[i as usize].iter().copied().find(|&n| n != a && n != b && n != c);
        let (Some(u), Some(v)) = (apex(ids[0]), apex(ids[1])) else {
            return false;
        };
        if self.has_edge(u, v) {
            return false;
        }
        let r = self.reg[ids[0] as usize];
        self.swap(&ids, &[[u, v, a, b], [u, v, b, c], [u, v, c, a]], r)
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Swap a surface edge u-v (an edge of a region interface or of the free surface, with two surface triangles u-v-a and u-v-b):
    //   the cells round it are replaced, region by region, by cells round the new surface edge a-b, so the surface triangles become a-b-u and a-b-v.
    // Inputs: the edge; check(patch after the swap, a, b) decides (geometry of the new surface triangles).
    // Returns: true when done.
    // Side effects: On success replaces the cells round the edge; otherwise the patch is exactly as before (ids included).
    // Notes: Refused when both ends are fixed, the edge is not in exactly one kind of surface, a-b is an edge already, a region has one cell or more
    //   than three round the edge, a new cell is not positive or exists already, or the worst q of the cells does not rise. No node moves;
    //   each region's volume changes by the volume between the old and the new pair of triangles (zero for a flat pair).
    pub fn surface_swap<F: FnMut(&LocalPatch, u32, u32) -> bool>(&mut self, u: u32, v: u32, mut check: F) -> bool {
        if self.fix[u as usize] && self.fix[v as usize] {
            return false;
        }
        if self.face_pairs(u, v).len() != 1 {
            return false;
        }
        let ids = self.around(u, v);
        // third nodes of the faces at the edge, with the regions on them
        let mut by: Vec<(u32, i64)> = Vec::new();
        for &i in &ids {
            for &w in &self.tets[i as usize] {
                if w != u && w != v {
                    by.push((w, self.reg[i as usize]));
                }
            }
        }
        by.sort_unstable();
        let mut ends: Vec<u32> = Vec::new();
        let mut k = 0;
        while k < by.len() {
            let mut e = k;
            while e < by.len() && by[e].0 == by[k].0 {
                e += 1;
            }
            if (e - k == 2 && by[k].1 != by[k + 1].1) || (e - k == 1 && self.is_free(&[u, v, by[k].0])) {
                ends.push(by[k].0);
            } else if e - k != 2 {
                return false;
            }
            k = e;
        }
        if ends.len() != 2 {
            return false;
        }
        let (a, b) = (ends[0], ends[1]);
        if self.has_edge(a, b) {
            return false;
        }
        let mut regs: Vec<i64> = ids.iter().map(|&i| self.reg[i as usize]).collect();
        regs.sort_unstable();
        regs.dedup();
        let mut qo = f64::INFINITY;
        let mut new: Vec<([u32; 4], i64)> = Vec::new();
        for &r in &regs {
            let sector: Vec<u32> = ids.iter().copied().filter(|&i| self.reg[i as usize] == r).collect();
            if sector.len() < 2 || sector.len() > 3 {
                return false;
            }
            let mut left: Vec<[u32; 2]> = Vec::new();
            for &i in &sector {
                let t = self.tets[i as usize];
                qo = qo.min(self.q(&t, r));
                let o: Vec<u32> = t.iter().copied().filter(|&n| n != u && n != v).collect();
                left.push([o[0], o[1]]);
            }
            // the ring from a to b through this region
            let mut ring = vec![a];
            while !left.is_empty() {
                let last = *ring.last().unwrap();
                let Some(j) = left.iter().position(|q| q.contains(&last)) else {
                    return false;
                };
                let nxt = left.remove(j);
                ring.push(if nxt[1] == last { nxt[0] } else { nxt[1] });
            }
            if *ring.last().unwrap() != b {
                return false;
            }
            let tris: Vec<Vec<[u32; 3]>> = if ring.len() == 3 {
                vec![vec![[ring[0], ring[1], ring[2]]]]
            } else {
                vec![vec![[ring[0], ring[1], ring[2]], [ring[0], ring[2], ring[3]]], vec![[ring[0], ring[1], ring[3]], [ring[1], ring[2], ring[3]]]]
            };
            // the better of the (at most two) ways to fill the ring
            let mut best: Option<(f64, Vec<[u32; 4]>)> = None;
            for opt in &tris {
                let mut cells = Vec::new();
                let mut q = f64::INFINITY;
                let mut ok = true;
                for g in opt {
                    for apex in [u, v] {
                        let mut t = [g[0], g[1], g[2], apex];
                        if self.vol(&t) < 0.0 {
                            t.swap(0, 1);
                        }
                        let vol = self.vol(&t);
                        if !(vol > 0.0) {
                            ok = false;
                        }
                        q = q.min(self.q(&t, r));
                        cells.push(t);
                    }
                }
                if ok && best.as_ref().is_none_or(|b| q > b.0) {
                    best = Some((q, cells));
                }
            }
            let Some((_, cells)) = best else {
                return false;
            };
            new.extend(cells.into_iter().map(|t| (t, r)));
        }
        let mut qn = f64::INFINITY;
        for (t, r) in &new {
            qn = qn.min(self.q(t, *r));
        }
        if !(qn > qo) {
            return false;
        }
        for (t, _) in &new {
            let key_t = key(t);
            if self.n2t[t[0] as usize].iter().any(|i| !ids.contains(i) && key(&self.tets[*i as usize]) == key_t) {
                return false;
            }
        }
        for &i in &ids {
            self.kill(i);
        }
        let mark = self.tets.len();
        for (t, r) in &new {
            self.add(*t, *r);
        }
        if !check(self, a, b) {
            self.rollback(mark);
            for &i in &ids {
                self.revive(i);
            }
            return false;
        }
        self.ops.flip += 1;
        self.ops.swap += 1;
        true
    }

    // AI-FUNC-SUMMARY: Positions, live cells in id order and their regions; returns (Vec<[f64; 3]>, Vec<[u32; 4]>, Vec<i64>); side effects: none.
    pub fn arrays(&self) -> (Vec<[f64; 3]>, Vec<[u32; 4]>, Vec<i64>) {
        let mut t = Vec::with_capacity(self.live);
        let mut r = Vec::with_capacity(self.live);
        for i in 0..self.tets.len() {
            if self.alive[i] {
                t.push(self.tets[i]);
                r.push(self.reg[i]);
            }
        }
        (self.x.clone(), t, r)
    }
}
