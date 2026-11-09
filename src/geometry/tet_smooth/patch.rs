
use super::quality::{cross, dot, exact, norm, score, sub, volume, Limits, P4};
use crate::geometry::closest::closest_on_triangle;
use std::collections::BTreeMap;

// AI-FUNC-SUMMARY: A local operation: removed cells, new cells, their domains and the per-domain volume change (empty when exact); carries no behaviour.
#[derive(Clone, Debug)]
pub struct Plan {
    pub removed: Vec<u32>,
    pub new: Vec<[u32; 4]>,
    pub mats: Vec<i64>,
    pub dv: Vec<(i64, f64)>,
}

// AI-FUNC-SUMMARY: Kinds of local operation; carries no behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpKind {
    Collapse,
    Flip23,
    Flip32,
    Flip44,
    ERemove,
    Swap,
}

impl OpKind {
    // AI-FUNC-SUMMARY: Operation name as the prototype reports it; returns &str; side effects: none.
    pub fn name(self) -> &'static str {
        match self {
            OpKind::Collapse => "collapse",
            OpKind::Flip23 => "flip23",
            OpKind::Flip32 => "flip32",
            OpKind::Flip44 => "flip44",
            OpKind::ERemove => "eremove",
            OpKind::Swap => "swap",
        }
    }
}

// AI-FUNC-SUMMARY: Journal entry of a patch edit (cell added / removed with its nodes); carries no behaviour.
enum Jr {
    Add(u32),
    Rm(u32, [u32; 4]),
}

// AI-FUNC-SUMMARY: Mutable patch of cells with node stars, a journal for undo, frozen / movable / removable node masks and the surface tolerance; carries the topology state.
pub struct Patch {
    pub nodes: Vec<Option<[u32; 4]>>,
    pub mat: Vec<i64>,
    pub orig: Vec<i64>,
    pub star: Vec<Vec<u32>>,
    journal: Vec<Jr>,
    pub dv: BTreeMap<i64, f64>,
    pub in_patch_row: Vec<(usize, u32)>,
    pub movable: Vec<bool>,
    pub frozen: Vec<bool>,
    pub removable: Vec<bool>,
    pub fixed_user: Vec<bool>,
    pub tol: f64,
}

// AI-FUNC-SUMMARY: Corner positions of a cell; returns P4; side effects: none.
#[inline]
fn pts(x: &[[f64; 3]], c: &[u32; 4]) -> P4 {
    [x[c[0] as usize], x[c[1] as usize], x[c[2] as usize], x[c[3] as usize]]
}

// AI-FUNC-SUMMARY: Cell nodes sorted; returns [u32; 4]; side effects: none.
fn sorted4(c: &[u32; 4]) -> [u32; 4] {
    let mut k = *c;
    k.sort_unstable();
    k
}

impl Patch {
    // AI-FUNC-SUMMARY:
    // Purpose: Patch over the given rows.
    // Inputs: cells, domains, rows, movable, user-fixed, cells per node in the whole mesh, tolerance.
    // Returns: Patch.
    // Side effects: None.
    // Notes: A node with a cell outside the patch is frozen: not movable and not removable.
    pub fn new(tets: &[[u32; 4]], domain: &[i64], rows: &[usize], movable: &[bool], fixed_user: &[bool], deg_all: &[u32], tol: f64) -> Self {
        let n = movable.len();
        let mut p = Patch {
            nodes: Vec::with_capacity(rows.len()),
            mat: Vec::with_capacity(rows.len()),
            orig: Vec::with_capacity(rows.len()),
            star: vec![Vec::new(); n],
            journal: Vec::new(),
            dv: BTreeMap::new(),
            in_patch_row: Vec::with_capacity(rows.len()),
            movable: movable.to_vec(),
            frozen: vec![false; n],
            removable: vec![false; n],
            fixed_user: fixed_user.to_vec(),
            tol,
        };
        for &r in rows {
            let cid = p.add(tets[r], domain[r], r as i64, false);
            p.in_patch_row.push((r, cid));
        }
        for v in 0..n {
            if !p.star[v].is_empty() && (p.star[v].len() as u32) < deg_all[v] {
                p.frozen[v] = true;
            }
            p.movable[v] = p.movable[v] && !p.frozen[v];
            p.removable[v] = !p.fixed_user[v] && !p.frozen[v];
        }
        p
    }

    // AI-FUNC-SUMMARY: Add a cell (optionally journaled); returns its id; side effects: updates stars and journal.
    fn add(&mut self, nodes: [u32; 4], mat: i64, orig: i64, journal: bool) -> u32 {
        let cid = self.nodes.len() as u32;
        self.nodes.push(Some(nodes));
        self.mat.push(mat);
        self.orig.push(orig);
        for &v in &nodes {
            self.star[v as usize].push(cid);
        }
        if journal {
            self.journal.push(Jr::Add(cid));
        }
        cid
    }

    // AI-FUNC-SUMMARY: Remove a cell id from its nodes' stars; returns nothing; side effects: mutates stars.
    fn unstar(&mut self, cid: u32, nodes: &[u32; 4]) {
        for &v in nodes {
            let s = &mut self.star[v as usize];
            if let Some(i) = s.iter().position(|&c| c == cid) {
                s.swap_remove(i);
            }
        }
    }

    // AI-FUNC-SUMMARY: Remove a live cell (journaled); returns nothing; side effects: mutates cells, stars, journal.
    fn remove(&mut self, cid: u32) {
        let nodes = self.nodes[cid as usize].expect("live cell");
        self.unstar(cid, &nodes);
        self.journal.push(Jr::Rm(cid, nodes));
        self.nodes[cid as usize] = None;
    }

    // AI-FUNC-SUMMARY: Current journal length (an undo mark); returns usize; side effects: none.
    pub fn mark(&self) -> usize {
        self.journal.len()
    }

    // AI-FUNC-SUMMARY: Undo journal entries back to a mark; returns nothing; side effects: restores cells and stars.
    pub fn undo(&mut self, mark: usize) {
        while self.journal.len() > mark {
            match self.journal.pop().unwrap() {
                Jr::Add(cid) => {
                    let nodes = self.nodes[cid as usize].unwrap();
                    self.unstar(cid, &nodes);
                    self.nodes[cid as usize] = None;
                }
                Jr::Rm(cid, nodes) => {
                    self.nodes[cid as usize] = Some(nodes);
                    for &v in &nodes {
                        self.star[v as usize].push(cid);
                    }
                }
            }
        }
    }

    // AI-FUNC-SUMMARY: Drop the journal after an accepted operation; returns nothing; side effects: clears the journal.
    pub fn commit(&mut self) {
        self.journal.clear();
    }

    // AI-FUNC-SUMMARY: Ids of live cells; returns Vec<u32>; side effects: none.
    pub fn alive(&self) -> Vec<u32> {
        (0..self.nodes.len() as u32).filter(|&c| self.nodes[c as usize].is_some()).collect()
    }

    // AI-FUNC-SUMMARY: Nodes of a live cell (panics on a dead one); returns [u32; 4]; side effects: none.
    #[inline]
    pub fn cell(&self, cid: u32) -> [u32; 4] {
        self.nodes[cid as usize].expect("live cell")
    }

    // AI-FUNC-SUMMARY: Nodes of the given live cells; returns Vec<[u32; 4]>; side effects: none.
    pub fn cells_array(&self, ids: &[u32]) -> Vec<[u32; 4]> {
        ids.iter().map(|&c| self.cell(c)).collect()
    }

    // AI-FUNC-SUMMARY: Live cells holding an edge; returns Vec<u32>; side effects: none.
    pub fn cells_of_edge(&self, a: u32, b: u32) -> Vec<u32> {
        let sb = &self.star[b as usize];
        self.star[a as usize].iter().copied().filter(|c| sb.contains(c)).collect()
    }

    // AI-FUNC-SUMMARY: Live cells holding a face; returns Vec<u32>; side effects: none.
    pub fn cells_of_face(&self, a: u32, b: u32, c: u32) -> Vec<u32> {
        let (sb, sc) = (&self.star[b as usize], &self.star[c as usize]);
        self.star[a as usize].iter().copied().filter(|x| sb.contains(x) && sc.contains(x)).collect()
    }

    // AI-FUNC-SUMMARY: Sorted nodes sharing a cell with v; returns Vec<u32>; side effects: none.
    pub fn neighbours(&self, v: u32) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::new();
        for &c in &self.star[v as usize] {
            for &w in &self.cell(c) {
                if w != v {
                    out.push(w);
                }
            }
        }
        out.sort_unstable();
        out.dedup();
        out
    }

    // AI-FUNC-SUMMARY: Exact scores of the given cells; returns Vec<f64>; side effects: none.
    pub fn scores(&self, x: &[[f64; 3]], ids: &[u32], lim: &Limits) -> Vec<f64> {
        ids.iter().map(|&c| score(&exact(&pts(x, &self.cell(c))), lim)).collect()
    }

    // AI-FUNC-SUMMARY: Whether new cells are positive, not duplicated (among themselves or with surviving cells) and leave no face with three owners; returns bool; side effects: none.
    fn valid_new(&self, x: &[[f64; 3]], new: &[[u32; 4]], removed: &[u32]) -> bool {
        let mut seen: Vec<[u32; 4]> = Vec::with_capacity(new.len());
        for c in new {
            if volume(&pts(x, c)) <= 0.0 {
                return false;
            }
            let k = sorted4(c);
            if seen.contains(&k) {
                return false;
            }
            seen.push(k);
            let (s1, s2, s3) = (&self.star[k[1] as usize], &self.star[k[2] as usize], &self.star[k[3] as usize]);
            if self.star[k[0] as usize].iter().any(|cc| s1.contains(cc) && s2.contains(cc) && s3.contains(cc) && !removed.contains(cc)) {
                return false;
            }
        }
        let mut fc: BTreeMap<[u32; 3], usize> = BTreeMap::new();
        for k in &seen {
            for f in [[k[0], k[1], k[2]], [k[0], k[1], k[3]], [k[0], k[2], k[3]], [k[1], k[2], k[3]]] {
                *fc.entry(f).or_default() += 1;
            }
        }
        for (f, cnt) in fc {
            let owners = self.cells_of_face(f[0], f[1], f[2]).into_iter().filter(|c| !removed.contains(c)).count();
            if owners + cnt > 2 {
                return false;
            }
        }
        true
    }

    // AI-FUNC-SUMMARY: Whether the new cells keep the removed cells' signed volume to 1e-9 relative; returns bool; side effects: none.
    fn conserves(&self, x: &[[f64; 3]], new: &[[u32; 4]], removed: &[u32]) -> bool {
        let v_old: f64 = removed.iter().map(|&c| volume(&pts(x, &self.cell(c)))).sum();
        let v_new: f64 = new.iter().map(|c| volume(&pts(x, c))).sum();
        (v_new - v_old).abs() <= 1e-9 * v_old.abs().max(1e-300)
    }

    // AI-FUNC-SUMMARY: Feature surfaces round a non-frozen node with the faces containing it, in first-seen order; returns Vec<((i64, i64), Vec<[u32; 3]>)>; side effects: none.
    pub fn node_pairs(&self, r: u32) -> Vec<((i64, i64), Vec<[u32; 3]>)> {
        let mut out: Vec<((i64, i64), Vec<[u32; 3]>)> = Vec::new();
        for &c in &self.star[r as usize] {
            let nd = self.cell(c);
            for skip in 0..4 {
                let f: Vec<u32> = (0..4).filter(|&i| i != skip).map(|i| nd[i]).collect();
                if !f.contains(&r) {
                    continue;
                }
                let owners = self.cells_of_face(f[0], f[1], f[2]);
                let key = match owners.len() {
                    2 => {
                        let (m1, m2) = (self.mat[owners[0] as usize], self.mat[owners[1] as usize]);
                        if m1 == m2 {
                            continue;
                        }
                        (m1.min(m2), m1.max(m2))
                    }
                    1 => (self.mat[c as usize], -1),
                    _ => continue,
                };
                let mut fs = [f[0], f[1], f[2]];
                fs.sort_unstable();
                match out.iter_mut().find(|(k, _)| *k == key) {
                    Some((_, l)) => {
                        if !l.contains(&fs) {
                            l.push(fs)
                        }
                    }
                    None => out.push((key, vec![fs])),
                }
            }
        }
        out
    }

    // AI-FUNC-SUMMARY: Per-domain volume change of replacing removed cells by new ones; returns Vec<(i64, f64)>; side effects: none.
    fn dv_of(&self, x: &[[f64; 3]], removed: &[u32], new: &[[u32; 4]], mats: &[i64]) -> Vec<(i64, f64)> {
        let mut dv: BTreeMap<i64, f64> = BTreeMap::new();
        for &c in removed {
            *dv.entry(self.mat[c as usize]).or_default() -= volume(&pts(x, &self.cell(c)));
        }
        for (c, m) in new.iter().zip(mats) {
            *dv.entry(*m).or_default() += volume(&pts(x, c));
        }
        dv.into_iter().collect()
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Plan collapsing node r onto k (k stays), as remesh_lab Patch.plan_collapse.
    // Inputs: positions, r, k, whether surface nodes may collapse.
    // Returns: Plan or None.
    // Side effects: None.
    // Notes: Interior r: one domain round it, exact volume. Surface r: the edge on every surface of r, link condition, every sample (r and old facet centroids) within tol of the new facets; dv returned.
    pub fn plan_collapse(&self, x: &[[f64; 3]], r: u32, k: u32, surface: bool) -> Option<Plan> {
        if !self.removable[r as usize] {
            return None;
        }
        let st = self.star[r as usize].clone();
        if st.is_empty() {
            return None;
        }
        let edge = self.cells_of_edge(r, k);
        if edge.is_empty() {
            return None;
        }
        let pr = self.node_pairs(r);
        if pr.is_empty() {
            let m0 = self.mat[st[0] as usize];
            if st.iter().any(|&c| self.mat[c as usize] != m0) {
                return None;
            }
        } else {
            if !surface {
                return None;
            }
            for (_, faces) in &pr {
                if !faces.iter().any(|f| f.contains(&k)) {
                    return None;
                }
            }
        }
        let mut link: Vec<u32> = edge.iter().flat_map(|&c| self.cell(c)).filter(|&v| v != r && v != k).collect();
        link.sort_unstable();
        link.dedup();
        let nr = self.neighbours(r);
        let nk = self.neighbours(k);
        let common: Vec<u32> = nr.iter().copied().filter(|v| nk.binary_search(v).is_ok()).collect();
        if common != link {
            return None;
        }
        let mut new = Vec::new();
        let mut mats = Vec::new();
        for &c in &st {
            if edge.contains(&c) {
                continue;
            }
            let mut nd = self.cell(c);
            for v in nd.iter_mut() {
                if *v == r {
                    *v = k;
                }
            }
            new.push(nd);
            mats.push(self.mat[c as usize]);
        }
        if !self.valid_new(x, &new, &st) {
            return None;
        }
        let mut dv = Vec::new();
        if pr.is_empty() {
            if !self.conserves(x, &new, &st) {
                return None;
            }
        } else {
            for (_, faces) in &pr {
                let newf: Vec<[u32; 3]> = faces
                    .iter()
                    .map(|f| f.map(|v| if v == r { k } else { v }))
                    .filter(|f| f[0] != f[1] && f[1] != f[2] && f[0] != f[2])
                    .collect();
                if newf.is_empty() {
                    return None;
                }
                let mut samples = vec![x[r as usize]];
                for f in faces {
                    let c = [0, 1, 2].map(|d| (x[f[0] as usize][d] + x[f[1] as usize][d] + x[f[2] as usize][d]) / 3.0);
                    samples.push(c);
                }
                for s in &samples {
                    let best = newf
                        .iter()
                        .map(|f| norm(&sub(&closest_on_triangle(s, &x[f[0] as usize], &x[f[1] as usize], &x[f[2] as usize]), s)))
                        .fold(f64::INFINITY, f64::min);
                    if best > self.tol {
                        return None;
                    }
                }
            }
            dv = self.dv_of(x, &st, &new, &mats);
        }
        Some(Plan { removed: st, new, mats, dv })
    }

    // AI-FUNC-SUMMARY: Plan a 2-3 flip through a face shared by two cells of one domain; returns Option<Plan>; side effects: none.
    pub fn plan_flip23(&self, x: &[[f64; 3]], f: [u32; 3]) -> Option<Plan> {
        let cells = self.cells_of_face(f[0], f[1], f[2]);
        if cells.len() != 2 {
            return None;
        }
        let (c1, c2) = (cells[0], cells[1]);
        if self.mat[c1 as usize] != self.mat[c2 as usize] {
            return None;
        }
        let d = *self.cell(c1).iter().find(|v| !f.contains(v))?;
        let e = *self.cell(c2).iter().find(|v| !f.contains(v))?;
        if !self.cells_of_edge(d, e).is_empty() {
            return None;
        }
        let mut new = Vec::new();
        for (p, q) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
            let mut nd = [p, q, d, e];
            if volume(&pts(x, &nd)) < 0.0 {
                nd = [q, p, d, e];
            }
            new.push(nd);
        }
        if !self.valid_new(x, &new, &cells) || !self.conserves(x, &new, &cells) {
            return None;
        }
        let m = self.mat[c1 as usize];
        Some(Plan { removed: cells, mats: vec![m; new.len()], new, dv: Vec::new() })
    }

    // AI-FUNC-SUMMARY: Ordered ring of nodes round edge (r, k) when its cells form a closed ring of one domain; returns Option<(cells, ring)>; side effects: none.
    pub fn ring(&self, r: u32, k: u32) -> Option<(Vec<u32>, Vec<u32>)> {
        let cells = self.cells_of_edge(r, k);
        if cells.len() < 3 {
            return None;
        }
        let m0 = self.mat[cells[0] as usize];
        if cells.iter().any(|&c| self.mat[c as usize] != m0) {
            return None;
        }
        let mut opp: Vec<(u32, Vec<u32>)> = Vec::new();
        for &c in &cells {
            let o: Vec<u32> = self.cell(c).iter().copied().filter(|&v| v != r && v != k).collect();
            if o.len() != 2 {
                return None;
            }
            for (p, q) in [(o[0], o[1]), (o[1], o[0])] {
                match opp.iter_mut().find(|(v, _)| *v == p) {
                    Some((_, l)) => l.push(q),
                    None => opp.push((p, vec![q])),
                }
            }
        }
        if opp.iter().any(|(_, l)| l.len() != 2) || opp.len() != cells.len() {
            return None;
        }
        let get = |v: u32| &opp.iter().find(|(w, _)| *w == v).unwrap().1;
        let start = opp[0].0;
        let mut ring = vec![start];
        let mut prev: Option<u32> = None;
        loop {
            let cur = *ring.last().unwrap();
            let l = get(cur);
            let nxt = if Some(l[0]) != prev { l[0] } else { l[1] };
            if nxt == start {
                break;
            }
            if ring.contains(&nxt) {
                return None;
            }
            ring.push(nxt);
            prev = Some(cur);
            if ring.len() > cells.len() {
                return None;
            }
        }
        if ring.len() != cells.len() {
            return None;
        }
        Some((cells, ring))
    }

    // AI-FUNC-SUMMARY: Plan a 3-2 flip round an edge of three cells; returns Option<Plan>; side effects: none.
    pub fn plan_flip32(&self, x: &[[f64; 3]], r: u32, k: u32) -> Option<Plan> {
        let (cells, ring) = self.ring(r, k)?;
        if cells.len() != 3 {
            return None;
        }
        let (a, b, c) = (ring[0], ring[1], ring[2]);
        if !self.cells_of_face(a, b, c).is_empty() {
            return None;
        }
        let mut new = Vec::new();
        for apex in [r, k] {
            let mut nd = [a, b, c, apex];
            if volume(&pts(x, &nd)) < 0.0 {
                nd = [b, a, c, apex];
            }
            new.push(nd);
        }
        if !self.valid_new(x, &new, &cells) || !self.conserves(x, &new, &cells) {
            return None;
        }
        let m = self.mat[cells[0] as usize];
        Some(Plan { removed: cells, mats: vec![m; new.len()], new, dv: Vec::new() })
    }

    // AI-FUNC-SUMMARY: Plan a 4-4 flip round an edge of four cells (diagonal 0 or 1); returns Option<Plan>; side effects: none.
    pub fn plan_flip44(&self, x: &[[f64; 3]], r: u32, k: u32, which: usize) -> Option<Plan> {
        let (cells, ring) = self.ring(r, k)?;
        if cells.len() != 4 {
            return None;
        }
        let (mut a, mut b, mut c, mut d) = (ring[0], ring[1], ring[2], ring[3]);
        if which == 1 {
            (a, b, c, d) = (b, c, d, a);
        }
        if !self.cells_of_edge(a, c).is_empty() {
            return None;
        }
        let mut new = Vec::new();
        for tri in [[a, b, c], [a, c, d]] {
            for apex in [r, k] {
                let mut nd = [tri[0], tri[1], tri[2], apex];
                if volume(&pts(x, &nd)) < 0.0 {
                    nd = [tri[1], tri[0], tri[2], apex];
                }
                new.push(nd);
            }
        }
        if !self.valid_new(x, &new, &cells) || !self.conserves(x, &new, &cells) {
            return None;
        }
        let m = self.mat[cells[0] as usize];
        Some(Plan { removed: cells, mats: vec![m; new.len()], new, dv: Vec::new() })
    }

    // AI-FUNC-SUMMARY: Two fans of tets (tri, a) and (tri, b) over the min-max-score triangulation of a polygon; returns Option<(worst score, cells)>; side effects: none.
    fn fan_cells(&self, x: &[[f64; 3]], ring: &[u32], a: u32, b: u32, lim: &Limits) -> Option<(f64, Vec<[u32; 4]>)> {
        let score_tri = |i: usize, k: usize, j: usize| -> f64 {
            let mut p = [x[ring[i] as usize], x[ring[k] as usize], x[ring[j] as usize]];
            let n = cross(&sub(&p[1], &p[0]), &sub(&p[2], &p[0]));
            let va = dot(&n, &sub(&x[a as usize], &p[0])) / 6.0;
            let vb = dot(&n, &sub(&x[b as usize], &p[0])) / 6.0;
            if va * vb >= 0.0 || va.abs() < 1e-300 || vb.abs() < 1e-300 {
                return f64::INFINITY;
            }
            if va < 0.0 {
                p.swap(0, 1);
            }
            let qa: P4 = [p[0], p[1], p[2], x[a as usize]];
            let qb: P4 = [p[1], p[0], p[2], x[b as usize]];
            let (ea, eb) = (exact(&qa), exact(&qb));
            if !(ea.v > 0.0 && eb.v > 0.0) {
                return f64::INFINITY;
            }
            score(&ea, lim).max(score(&eb, lim))
        };
        let tris = triangulate_polygon(ring.len(), &score_tri, 9)?;
        let mut new = Vec::new();
        for (i, k, j) in tris.1 {
            let mut p = [ring[i], ring[k], ring[j]];
            if volume(&pts(x, &[p[0], p[1], p[2], a])) < 0.0 {
                p.swap(0, 1);
            }
            new.push([p[0], p[1], p[2], a]);
            new.push([p[1], p[0], p[2], b]);
        }
        Some((tris.0, new))
    }

    // AI-FUNC-SUMMARY: Plan the removal of an interior edge with a closed ring of five or more cells of one domain; returns Option<Plan>; side effects: none.
    pub fn plan_edge_remove(&self, x: &[[f64; 3]], a: u32, b: u32, lim: &Limits) -> Option<Plan> {
        let (cells, ring) = self.ring(a, b)?;
        if cells.len() < 5 {
            return None;
        }
        let m = self.mat[cells[0] as usize];
        let (_, new) = self.fan_cells(x, &ring, a, b, lim)?;
        if !self.valid_new(x, &new, &cells) || !self.conserves(x, &new, &cells) {
            return None;
        }
        Some(Plan { removed: cells, mats: vec![m; new.len()], new, dv: Vec::new() })
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Plan swapping a feature-surface edge for the other diagonal of its two feature faces (remesh_lab plan_surface_swap).
    // Inputs: positions, edge (a, b), thresholds.
    // Returns: Plan with dv, or None.
    // Side effects: None.
    // Notes: Both diagonals' midpoints within tol of the other triangulation; volume moves between the two sides by the tet (a, b, v1, vm).
    pub fn plan_surface_swap(&self, x: &[[f64; 3]], a: u32, b: u32, lim: &Limits) -> Option<Plan> {
        let (au, bu) = (a as usize, b as usize);
        if self.fixed_user[au] || self.fixed_user[bu] || self.frozen[au] || self.frozen[bu] {
            return None;
        }
        let cells = self.cells_of_edge(a, b);
        if cells.is_empty() {
            return None;
        }
        let mut opp: Vec<(u32, Vec<u32>)> = Vec::new();
        for &c in &cells {
            let o: Vec<u32> = self.cell(c).iter().copied().filter(|&v| v != a && v != b).collect();
            if o.len() != 2 {
                return None;
            }
            for (p, q) in [(o[0], o[1]), (o[1], o[0])] {
                match opp.iter_mut().find(|(v, _)| *v == p) {
                    Some((_, l)) => l.push(q),
                    None => opp.push((p, vec![q])),
                }
            }
        }
        let mut sides: Vec<(i64, Vec<u32>)> = Vec::new();
        for &c in &cells {
            let m = self.mat[c as usize];
            match sides.iter_mut().find(|(k, _)| *k == m) {
                Some((_, l)) => l.push(c),
                None => sides.push((m, vec![c])),
            }
        }
        if sides.len() > 2 {
            return None;
        }
        let ends = opp.iter().filter(|(_, l)| l.len() == 1).count();
        if sides.len() == 1 {
            if ends != 2 {
                return None;
            }
        } else if ends > 0 {
            return None;
        }
        let mut paths: Vec<(i64, Vec<u32>)> = Vec::new();
        for (m, cs) in &sides {
            let mut o: Vec<(u32, Vec<u32>)> = Vec::new();
            for &c in cs {
                let pq: Vec<u32> = self.cell(c).iter().copied().filter(|&v| v != a && v != b).collect();
                for (p, q) in [(pq[0], pq[1]), (pq[1], pq[0])] {
                    match o.iter_mut().find(|(v, _)| *v == p) {
                        Some((_, l)) => l.push(q),
                        None => o.push((p, vec![q])),
                    }
                }
            }
            let e: Vec<u32> = o.iter().filter(|(_, l)| l.len() == 1).map(|(v, _)| *v).collect();
            if e.len() != 2 || o.iter().any(|(_, l)| l.len() > 2) {
                return None;
            }
            let mut path = vec![e[0]];
            let mut prev: Option<u32> = None;
            loop {
                let cur = *path.last().unwrap();
                let l = &o.iter().find(|(v, _)| *v == cur).unwrap().1;
                let nxt: Vec<u32> = l.iter().copied().filter(|&v| Some(v) != prev).collect();
                if nxt.is_empty() {
                    break;
                }
                if path.contains(&nxt[0]) {
                    return None;
                }
                prev = Some(cur);
                path.push(nxt[0]);
                if path.len() > cs.len() + 1 {
                    return None;
                }
            }
            if path.len() != cs.len() + 1 {
                return None;
            }
            paths.push((*m, path));
        }
        let endset = |p: &Vec<u32>| {
            let (u, v) = (p[0], *p.last().unwrap());
            (u.min(v), u.max(v))
        };
        let e0 = endset(&paths[0].1);
        if paths.iter().any(|(_, p)| endset(p) != e0) {
            return None;
        }
        let (v1, vm) = e0;
        if !self.cells_of_edge(v1, vm).is_empty() {
            return None;
        }
        let mid = |p: u32, q: u32| [0, 1, 2].map(|d| (x[p as usize][d] + x[q as usize][d]) / 2.0);
        let (mo, mn) = (mid(a, b), mid(v1, vm));
        let d1 = [a, b]
            .iter()
            .map(|&p| norm(&sub(&closest_on_triangle(&mo, &x[p as usize], &x[v1 as usize], &x[vm as usize]), &mo)))
            .fold(f64::INFINITY, f64::min);
        let d2 = [v1, vm]
            .iter()
            .map(|&p| norm(&sub(&closest_on_triangle(&mn, &x[a as usize], &x[b as usize], &x[p as usize]), &mn)))
            .fold(f64::INFINITY, f64::min);
        if d1.max(d2) > self.tol {
            return None;
        }
        let mut new = Vec::new();
        let mut mats = Vec::new();
        for (m, path) in &paths {
            let (_, nc) = self.fan_cells(x, path, a, b, lim)?;
            mats.extend(std::iter::repeat(*m).take(nc.len()));
            new.extend(nc);
        }
        if !self.valid_new(x, &new, &cells) {
            return None;
        }
        let v_old: f64 = cells.iter().map(|&c| volume(&pts(x, &self.cell(c)))).sum();
        let v_new: f64 = new.iter().map(|c| volume(&pts(x, c))).sum();
        let vq = volume(&pts(x, &[a, b, v1, vm])).abs();
        let tolv = 1e-9 * v_old.abs().max(1e-300);
        if sides.len() == 2 {
            if (v_new - v_old).abs() > tolv {
                return None;
            }
        } else if ((v_new - v_old).abs() - vq).abs() > tolv {
            return None;
        }
        let dv = self.dv_of(x, &cells, &new, &mats);
        Some(Plan { removed: cells, new, mats, dv })
    }

    // AI-FUNC-SUMMARY: Plan collapsing a cluster of nodes onto keep placed at point (feature-line micro-loops); returns Option<Plan>; side effects: leaves x[keep] at point when a plan is returned, restores it otherwise.
    pub fn plan_cluster_collapse(&self, x: &mut [[f64; 3]], nodes: &[u32], keep: u32, point: [f64; 3]) -> Option<Plan> {
        if !nodes.contains(&keep) || nodes.iter().any(|&v| self.frozen[v as usize] || self.fixed_user[v as usize] || self.star[v as usize].is_empty()) {
            return None;
        }
        let mut st: Vec<u32> = nodes.iter().flat_map(|&v| self.star[v as usize].iter().copied()).collect();
        st.sort_unstable();
        st.dedup();
        let others: Vec<u32> = nodes.iter().copied().filter(|&v| v != keep).collect();
        let old = x[keep as usize];
        x[keep as usize] = point;
        let mut new = Vec::new();
        let mut mats = Vec::new();
        for &c in &st {
            let row = self.cell(c).map(|v| if others.contains(&v) { keep } else { v });
            let mut s = row;
            s.sort_unstable();
            if s[0] == s[1] || s[1] == s[2] || s[2] == s[3] {
                continue;
            }
            new.push(row);
            mats.push(self.mat[c as usize]);
        }
        if new.is_empty() || !self.valid_new(x, &new, &st) {
            x[keep as usize] = old;
            return None;
        }
        let mut dv: BTreeMap<i64, f64> = BTreeMap::new();
        x[keep as usize] = old;
        for &c in &st {
            *dv.entry(self.mat[c as usize]).or_default() -= volume(&pts(x, &self.cell(c)));
        }
        x[keep as usize] = point;
        for (c, m) in new.iter().zip(&mats) {
            *dv.entry(*m).or_default() += volume(&pts(x, c));
        }
        Some(Plan { removed: st, new, mats, dv: dv.into_iter().collect() })
    }

    // AI-FUNC-SUMMARY: Apply a plan (journaled); returns the new cell ids; side effects: mutates cells, stars, journal and the volume tally.
    pub fn apply(&mut self, plan: &Plan) -> Vec<u32> {
        for &c in &plan.removed {
            self.remove(c);
        }
        for (m, v) in &plan.dv {
            *self.dv.entry(*m).or_default() += v;
        }
        plan.new.iter().zip(&plan.mats).map(|(n, m)| self.add(*n, *m, -1, true)).collect()
    }

    // AI-FUNC-SUMMARY: Take a plan's volume change back off the tally; returns nothing; side effects: mutates the tally.
    pub fn unapply_dv(&mut self, plan: &Plan) {
        for (m, v) in &plan.dv {
            *self.dv.entry(*m).or_default() -= v;
        }
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Valid operation plans touching a cell, in the prototype's order.
    // Inputs: positions, cell, whether surface operations are allowed, allowed kinds, thresholds.
    // Returns: Vec<(OpKind, Plan)>.
    // Side effects: None.
    // Notes: Per edge: collapses both ways, 3-2, 4-4; per face: 2-3; per edge again: edge removal and (surface) swap.
    pub fn candidates(&self, x: &[[f64; 3]], cid: u32, surface: bool, allow: &[OpKind], lim: &Limits) -> Vec<(OpKind, Plan)> {
        let nd = self.cell(cid);
        let ok = |k: OpKind| allow.contains(&k);
        let mut out = Vec::new();
        let pairs = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)];
        for &(i, j) in &pairs {
            let (a, b) = (nd[i], nd[j]);
            if ok(OpKind::Collapse) {
                for (r, k) in [(a, b), (b, a)] {
                    if let Some(p) = self.plan_collapse(x, r, k, surface) {
                        out.push((OpKind::Collapse, p));
                    }
                }
            }
            if ok(OpKind::Flip32) {
                if let Some(p) = self.plan_flip32(x, a, b) {
                    out.push((OpKind::Flip32, p));
                }
            }
            if ok(OpKind::Flip44) {
                for w in 0..2 {
                    if let Some(p) = self.plan_flip44(x, a, b, w) {
                        out.push((OpKind::Flip44, p));
                    }
                }
            }
        }
        if ok(OpKind::Flip23) {
            for f in [[nd[0], nd[1], nd[2]], [nd[0], nd[1], nd[3]], [nd[0], nd[2], nd[3]], [nd[1], nd[2], nd[3]]] {
                if let Some(p) = self.plan_flip23(x, f) {
                    out.push((OpKind::Flip23, p));
                }
            }
        }
        for &(i, j) in &pairs {
            let (a, b) = (nd[i], nd[j]);
            if ok(OpKind::ERemove) {
                if let Some(p) = self.plan_edge_remove(x, a, b, lim) {
                    out.push((OpKind::ERemove, p));
                }
            }
            if surface && ok(OpKind::Swap) {
                if let Some(p) = self.plan_surface_swap(x, a, b, lim) {
                    out.push((OpKind::Swap, p));
                }
            }
        }
        out
    }
}

// AI-FUNC-SUMMARY: Klincsek dynamic programme: triangulation of polygon 0..m-1 minimising the worst triangle score (m <= m_max); returns Option<(worst, triangles)>; side effects: none.
pub fn triangulate_polygon(m: usize, score_tri: &dyn Fn(usize, usize, usize) -> f64, m_max: usize) -> Option<(f64, Vec<(usize, usize, usize)>)> {
    if m < 3 || m > m_max {
        return None;
    }
    let mut q = vec![vec![f64::NAN; m]; m];
    let mut kk = vec![vec![usize::MAX; m]; m];
    for i in 0..m - 1 {
        q[i][i + 1] = 0.0;
    }
    for span in 2..m {
        for i in 0..m - span {
            let j = i + span;
            let mut best: Option<(f64, usize)> = None;
            for k in i + 1..j {
                let sc = score_tri(i, k, j);
                if !sc.is_finite() {
                    continue;
                }
                let w = q[i][k].max(q[k][j]).max(sc);
                if best.map_or(true, |(bw, _)| w < bw) {
                    best = Some((w, k));
                }
            }
            let (w, k) = best?;
            q[i][j] = w;
            kk[i][j] = k;
        }
    }
    let mut tris = Vec::new();
    let mut stack = vec![(0usize, m - 1)];
    while let Some((i, j)) = stack.pop() {
        if j - i < 2 {
            continue;
        }
        let k = kk[i][j];
        tris.push((i, k, j));
        stack.push((k, j));
        stack.push((i, k));
    }
    Some((q[0][m - 1], tris))
}
