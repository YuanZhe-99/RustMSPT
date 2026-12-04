
pub mod energy;
pub mod patch;
pub mod quality;
pub mod smoother;
pub mod surfaces;

use mspt_core::error::{Result, RustMsptError};
use patch::{OpKind, Patch, Plan};
use quality::{exact, is_bad, score, volume, Limits, P4};
use serde_json::json;
use smoother::{Phase, SmoothParams, Smoother};
use std::collections::{BTreeMap, HashMap};
use std::time::Instant;
use surfaces::{domain_surfaces, feature_lines, node_classes, node_pairs_of, oriented_pair_normals, DomainSurfaces, ProjSet, FIXED, LINE};

// AI-FUNC-SUMMARY: Parameters of the smooth-first repair (remesh_lab RepairParams); carries no behaviour.
#[derive(Clone, Debug)]
pub struct SmoothRepairParams {
    pub lim: Limits,
    pub rings: usize,
    pub cycles: usize,
    pub local_iter: usize,
    pub top_k: usize,
    pub allow: Vec<OpKind>,
    pub surface_collapse: bool,
    pub line_slide: bool,
    pub polish_crease: bool,
    pub microloop: bool,
    pub tol: f64,
    pub polish: bool,
    pub region_only: bool,
    pub verbose: bool,
    pub coarsen_beta: f64,
    pub coarsen_gamma: f64,
    pub coarsen_rounds: usize,
    pub coarsen_slack: f64,
    pub coarsen_cap: f64,
}

impl SmoothRepairParams {
    // AI-FUNC-SUMMARY: Default parameters for the given thresholds (rings 2, cycles 4, the prototype's defaults); returns SmoothRepairParams; side effects: none.
    pub fn new(lim: Limits) -> Self {
        SmoothRepairParams {
            lim,
            rings: 2,
            cycles: 4,
            local_iter: 25,
            top_k: 4,
            allow: vec![OpKind::Collapse, OpKind::Flip23, OpKind::Flip32, OpKind::Flip44, OpKind::ERemove, OpKind::Swap],
            surface_collapse: false,
            line_slide: true,
            polish_crease: true,
            microloop: true,
            tol: 0.005,
            polish: true,
            region_only: false,
            verbose: true,
            coarsen_beta: 0.0,
            coarsen_gamma: 1.6,
            coarsen_rounds: 3,
            coarsen_slack: 1.2,
            coarsen_cap: 2.0,
        }
    }
}

// AI-FUNC-SUMMARY: Repaired mesh, kept / removed rows, node moves, patch of every new and removed cell, and the report; carries no behaviour.
pub struct SmoothRepaired {
    pub points: Vec<[f64; 3]>,
    pub tets: Vec<[u32; 4]>,
    pub density: Vec<i64>,
    pub domain: Vec<i64>,
    pub kept_rows: Vec<u32>,
    pub removed_rows: Vec<u32>,
    pub moved: Vec<f64>,
    pub new_patch: Vec<u32>,
    pub removed_patch: Vec<u32>,
    pub report: serde_json::Value,
}

// AI-FUNC-SUMMARY: Corner positions of a cell; returns P4; side effects: none.
#[inline]
fn pts(x: &[[f64; 3]], c: &[u32; 4]) -> P4 {
    [x[c[0] as usize], x[c[1] as usize], x[c[2] as usize], x[c[3] as usize]]
}

// AI-FUNC-SUMMARY: Union-find over indices; carries the parent array.
struct Uf(Vec<usize>);
impl Uf {
    // AI-FUNC-SUMMARY: Root of a, with path compression; returns usize; side effects: compresses paths.
    fn find(&mut self, a: usize) -> usize {
        let mut r = a;
        while self.0[r] != r {
            r = self.0[r];
        }
        let mut a = a;
        while self.0[a] != r {
            let nx = self.0[a];
            self.0[a] = r;
            a = nx;
        }
        r
    }
    // AI-FUNC-SUMMARY: Join the sets of a and b (lower root wins); returns nothing; side effects: mutates the parents.
    fn union(&mut self, a: usize, b: usize) {
        let (ra, rb) = (self.find(a), self.find(b));
        if ra != rb {
            let (lo, hi) = (ra.min(rb), ra.max(rb));
            self.0[hi] = lo;
        }
    }
}

// AI-FUNC-SUMMARY: Connected components (shared nodes) of the seed cells, largest first; returns Vec<Vec<usize>>; side effects: none.
fn clusters(tets: &[[u32; 4]], seed: &[bool], n: usize) -> Vec<Vec<usize>> {
    let b: Vec<usize> = (0..tets.len()).filter(|&c| seed[c]).collect();
    let mut uf = Uf((0..b.len()).collect());
    let mut owner = vec![usize::MAX; n];
    for (i, &c) in b.iter().enumerate() {
        for &v in &tets[c] {
            let v = v as usize;
            if owner[v] == usize::MAX {
                owner[v] = i;
            } else {
                uf.union(owner[v], i);
            }
        }
    }
    let mut comp: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, &c) in b.iter().enumerate() {
        let r = uf.find(i);
        comp.entry(r).or_default().push(c);
    }
    let mut out: Vec<Vec<usize>> = comp.into_values().collect();
    out.sort_by(|a, b| b.len().cmp(&a.len()));
    out
}

// AI-FUNC-SUMMARY: CSR of the cells at every node; returns (offsets, cells); side effects: none.
fn node_cells(tets: &[[u32; 4]], n: usize) -> (Vec<usize>, Vec<u32>) {
    let mut cnt = vec![0usize; n + 1];
    for t in tets {
        for &v in t {
            cnt[v as usize + 1] += 1;
        }
    }
    for i in 0..n {
        cnt[i + 1] += cnt[i];
    }
    let mut fill = cnt.clone();
    let mut idx = vec![0u32; cnt[n]];
    for (c, t) in tets.iter().enumerate() {
        for &v in t {
            idx[fill[v as usize]] = c as u32;
            fill[v as usize] += 1;
        }
    }
    (cnt, idx)
}

// AI-FUNC-SUMMARY: Cells within `rings` node rings of the given cells, sorted; returns Vec<usize>; side effects: none.
fn grow(tets: &[[u32; 4]], nc: &(Vec<usize>, Vec<u32>), cells: &[usize], rings: usize) -> Vec<usize> {
    let mut inm: HashMap<usize, ()> = cells.iter().map(|&c| (c, ())).collect();
    let mut frontier: Vec<usize> = cells.to_vec();
    let mut seen_node: HashMap<u32, ()> = HashMap::new();
    for _ in 0..rings {
        let mut nodes = Vec::new();
        for &c in &frontier {
            for &v in &tets[c] {
                if seen_node.insert(v, ()).is_none() {
                    nodes.push(v);
                }
            }
        }
        let mut next = Vec::new();
        for v in nodes {
            for &c in &nc.1[nc.0[v as usize]..nc.0[v as usize + 1]] {
                if inm.insert(c as usize, ()).is_none() {
                    next.push(c as usize);
                }
            }
        }
        frontier = next;
        if frontier.is_empty() {
            break;
        }
    }
    let mut out: Vec<usize> = inm.into_keys().collect();
    out.sort_unstable();
    out
}

// AI-FUNC-SUMMARY: Grow every cluster by rings and merge clusters whose patches share a cell, largest first; returns Vec<(cluster cells, patch cells)>; side effects: none.
fn merge_overlapping(tets: &[[u32; 4]], groups: &[Vec<usize>], n: usize, rings: usize) -> Vec<(Vec<usize>, Vec<usize>)> {
    let nc = node_cells(tets, n);
    let masks: Vec<Vec<usize>> = groups.iter().map(|g| grow(tets, &nc, g, rings)).collect();
    let mut uf = Uf((0..groups.len()).collect());
    let mut cell_owner = vec![usize::MAX; tets.len()];
    for (i, m) in masks.iter().enumerate() {
        for &c in m {
            if cell_owner[c] == usize::MAX {
                cell_owner[c] = i;
            } else {
                uf.union(cell_owner[c], i);
            }
        }
    }
    let mut comp: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..groups.len() {
        let r = uf.find(i);
        comp.entry(r).or_default().push(i);
    }
    let mut out: Vec<(Vec<usize>, Vec<usize>)> = comp
        .into_values()
        .map(|ids| {
            let cells: Vec<usize> = ids.iter().flat_map(|&i| groups[i].iter().copied()).collect();
            let mut mask: Vec<usize> = ids.iter().flat_map(|&i| masks[i].iter().copied()).collect();
            mask.sort_unstable();
            mask.dedup();
            (cells, mask)
        })
        .collect();
    out.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    out
}

// AI-FUNC-SUMMARY: The six worst scores, descending, rounded to 1e-9 (the lexicographic acceptance key); returns Vec<f64>; side effects: none.
fn lex_key(v: &[f64]) -> Vec<f64> {
    let mut s: Vec<f64> = v.to_vec();
    s.sort_by(|a, b| b.total_cmp(a));
    s.truncate(6);
    s.iter().map(|x| if x.is_finite() { (x * 1e9).round() / 1e9 } else { *x }).collect()
}

// AI-FUNC-SUMMARY: Lexicographic a < b of two keys (shorter wins on a tie); returns bool; side effects: none.
fn lex_lt(a: &[f64], b: &[f64]) -> bool {
    for (x, y) in a.iter().zip(b) {
        if x < y {
            return true;
        }
        if x > y {
            return false;
        }
    }
    a.len() < b.len()
}

// AI-FUNC-SUMMARY: Cells in the stars of the nodes of the given cells, and those nodes, both sorted; returns (Vec<u32>, Vec<u32>); side effects: none.
fn eval_ids(p: &Patch, cells: &[u32]) -> (Vec<u32>, Vec<u32>) {
    let mut nodes: Vec<u32> = cells.iter().flat_map(|&c| p.cell(c)).collect();
    nodes.sort_unstable();
    nodes.dedup();
    let mut ids: Vec<u32> = nodes.iter().flat_map(|&v| p.star[v as usize].iter().copied()).collect();
    ids.sort_unstable();
    ids.dedup();
    (ids, nodes)
}

// AI-FUNC-SUMMARY: Largest value (-inf for none); returns f64; side effects: none.
fn maxf(v: &[f64]) -> f64 {
    v.iter().copied().fold(f64::NEG_INFINITY, f64::max)
}

// AI-FUNC-SUMMARY:
// Purpose: Try the operations touching a cell and apply the best (remesh_lab repair._fix_cell).
// Inputs: patch, smoother, cell, parameters.
// Returns: A record of the applied operation, or None.
// Side effects: Mutates the patch and the positions.
// Notes: Candidates are ranked by their worst score after the operation (cost first when it is good); the top_k are tried with a local smooth and taken when the neighbourhood's sorted scores improve lexicographically.
fn fix_cell(p: &mut Patch, sm: &mut Smoother, cid: u32, prm: &SmoothRepairParams) -> Option<serde_json::Value> {
    p.nodes[cid as usize]?;
    let cands = p.candidates(&sm.x, cid, prm.surface_collapse, &prm.allow, &prm.lim);
    if cands.is_empty() {
        return None;
    }
    let mut scored: Vec<(f64, usize, OpKind, Plan, Vec<f64>, f64)> = Vec::new();
    for (kind, plan) in cands {
        let (before, _) = eval_ids(p, &plan.removed);
        let s_before = p.scores(&sm.x, &before, &prm.lim);
        let mk = p.mark();
        let new_ids = p.apply(&plan);
        let (after, _) = eval_ids(p, &new_ids);
        let s_after = p.scores(&sm.x, &after, &prm.lim);
        p.unapply_dv(&plan);
        p.undo(mk);
        let cost = plan.removed.len() + plan.new.len();
        scored.push((maxf(&s_after), cost, kind, plan, lex_key(&s_before), maxf(&s_before)));
    }
    let key = |t: &(f64, usize, OpKind, Plan, Vec<f64>, f64)| (t.0 > 1.0, if t.0 <= 1.0 { t.1 as f64 } else { t.0 });
    scored.sort_by(|a, b| {
        let (ka, kb) = (key(a), key(b));
        ka.0.cmp(&kb.0).then(ka.1.total_cmp(&kb.1))
    });
    let mut best: Option<((bool, f64), usize, f64, f64)> = None;
    for (i, (_, cost, _, plan, key_before, _)) in scored.iter().enumerate().take(prm.top_k) {
        let mk = p.mark();
        let new_ids = p.apply(plan);
        let (after, nodes) = eval_ids(p, &new_ids);
        let saved: Vec<[f64; 3]> = nodes.iter().map(|&v| sm.x[v as usize]).collect();
        let c = p.cells_array(&after);
        sm.smooth(&c, Some(prm.local_iter), Some(1), Phase::Mr, Some(&p.star));
        let mut ids2 = after.clone();
        for &v in &nodes {
            ids2.extend(p.star[v as usize].iter().copied());
        }
        ids2.sort_unstable();
        ids2.dedup();
        let s_after = p.scores(&sm.x, &ids2, &prm.lim);
        let key_after = lex_key(&s_after);
        let worst_after = maxf(&s_after);
        for (&v, s) in nodes.iter().zip(&saved) {
            sm.x[v as usize] = *s;
        }
        p.unapply_dv(plan);
        p.undo(mk);
        let rank = (worst_after > 1.0, if worst_after <= 1.0 { *cost as f64 } else { worst_after });
        let better = match &best {
            None => true,
            Some((r, ..)) => rank.0 < r.0 || (rank.0 == r.0 && rank.1 < r.1),
        };
        if lex_lt(&key_after, key_before) && better {
            best = Some((rank, i, scored[i].5, worst_after));
        }
    }
    let (_, i, wb, wa) = best?;
    let (_, cost, kind, plan, _, _) = &scored[i];
    let new_ids = p.apply(plan);
    p.commit();
    let (after, _) = eval_ids(p, &new_ids);
    let c = p.cells_array(&after);
    sm.smooth(&c, Some(prm.local_iter), Some(1), Phase::Mr, Some(&p.star));
    Some(json!({"op": kind.name(), "removed": plan.removed.len(), "new": plan.new.len(), "cost": cost, "surface": !plan.dv.is_empty(), "worst_before": wb, "worst_after": wa}))
}


// AI-FUNC-SUMMARY: Target edge length per node: mean edge length outside the seed cells, the nearest outside node's value inside; returns Vec<f64>; side effects: none.
fn size_field(x: &[[f64; 3]], t: &[[u32; 4]], seed: &[bool]) -> Vec<f64> {
    let n = x.len();
    let mut acc = vec![0.0f64; n];
    let mut cnt = vec![0.0f64; n];
    for c in t {
        for e in &quality::EDGES {
            let (a, b) = (c[e[0]] as usize, c[e[1]] as usize);
            let l = quality::norm(&quality::sub(&x[a], &x[b]));
            acc[a] += l;
            acc[b] += l;
            cnt[a] += 1.0;
            cnt[b] += 1.0;
        }
    }
    let mut h: Vec<f64> = (0..n).map(|v| acc[v] / cnt[v].max(1.0)).collect();
    let mut inside = vec![false; n];
    let mut outside = vec![false; n];
    for (c, s) in t.iter().zip(seed) {
        for &v in c {
            if *s { inside[v as usize] = true } else { outside[v as usize] = true }
        }
    }
    let src: Vec<usize> = (0..n).filter(|&v| outside[v] && cnt[v] > 0.0).collect();
    if src.is_empty() {
        return h;
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for &v in &src {
        for d in 0..3 {
            lo[d] = lo[d].min(x[v][d]);
            hi[d] = hi[d].max(x[v][d]);
        }
    }
    let cell = ((0..3).map(|d| hi[d] - lo[d]).fold(0.0, f64::max) / (src.len() as f64).cbrt()).max(1e-12);
    let key = |p: &[f64; 3]| [0, 1, 2].map(|d| ((p[d] - lo[d]) / cell).floor() as i64);
    let mut grid: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for &v in &src {
        grid.entry(key(&x[v])).or_default().push(v);
    }
    let h0 = h.clone();
    for v in 0..n {
        if !inside[v] {
            continue;
        }
        let k = key(&x[v]);
        let mut best = (f64::INFINITY, usize::MAX);
        let mut r = 0i64;
        loop {
            for i in -r..=r {
                for j in -r..=r {
                    for l in -r..=r {
                        if i.abs().max(j.abs()).max(l.abs()) != r {
                            continue;
                        }
                        if let Some(lst) = grid.get(&[k[0] + i, k[1] + j, k[2] + l]) {
                            for &w in lst {
                                let d = quality::norm(&quality::sub(&x[v], &x[w]));
                                if d < best.0 || (d == best.0 && w < best.1) {
                                    best = (d, w);
                                }
                            }
                        }
                    }
                }
            }
            if best.1 != usize::MAX && best.0 <= r as f64 * cell {
                break;
            }
            r += 1;
            if r > 100000 {
                break;
            }
        }
        if best.1 != usize::MAX {
            h[v] = h0[best.1];
        }
    }
    h
}

// AI-FUNC-SUMMARY:
// Purpose: Coarsening pass of the Merge cleanup (remesh_lab coarsen.coarsen).
// Inputs: patch, smoother, target sizes, parameters.
// Returns: Records of the accepted collapses.
// Side effects: Mutates the patch and the positions.
// Notes: Edges shorter than beta x the target, shortest relative first, both ways; kept when no new edge exceeds gamma x the target and no neighbourhood cell (after a short smooth) is worse than max(slack, min(cap, its worst before)). At most six passes.
fn coarsen(p: &mut Patch, sm: &mut Smoother, h_t: &[f64], prm: &SmoothRepairParams) -> Vec<serde_json::Value> {
    let lim = prm.lim;
    let mut out = Vec::new();
    for _ in 0..6 {
        let ids = p.alive();
        if ids.is_empty() {
            break;
        }
        let mut edges: Vec<(u32, u32)> = Vec::new();
        for &c in &ids {
            let nd = p.cell(c);
            for e in &quality::EDGES {
                let (a, b) = (nd[e[0]], nd[e[1]]);
                edges.push((a.min(b), a.max(b)));
            }
        }
        edges.sort_unstable();
        edges.dedup();
        let mut cand: Vec<(f64, u32, u32)> = edges
            .iter()
            .filter_map(|&(a, b)| {
                let l = quality::norm(&quality::sub(&sm.x[a as usize], &sm.x[b as usize]));
                let ht = h_t[a as usize].min(h_t[b as usize]);
                if l < prm.coarsen_beta * ht { Some((l / ht, a, b)) } else { None }
            })
            .collect();
        cand.sort_by(|u, v| u.0.total_cmp(&v.0));
        let mut n_acc = 0;
        for &(_, a, b) in &cand {
            if p.star[a as usize].is_empty() || p.star[b as usize].is_empty() || p.cells_of_edge(a, b).is_empty() {
                continue;
            }
            let mut best: Option<(f64, u32, u32, Plan)> = None;
            for (r, k) in [(a, b), (b, a)] {
                let Some(plan) = p.plan_collapse(&sm.x, r, k, prm.surface_collapse) else { continue };
                let (hood0, _) = eval_ids(p, &plan.removed);
                let mut hood0 = hood0;
                hood0.extend(plan.removed.iter().copied());
                hood0.sort_unstable();
                hood0.dedup();
                let s_old = maxf(&p.scores(&sm.x, &hood0, &lim));
                let limit = prm.coarsen_slack.max(s_old.min(prm.coarsen_cap));
                let mk = p.mark();
                let new_ids = p.apply(&plan);
                let ok_len = new_ids.iter().all(|&c| {
                    let nd = p.cell(c);
                    quality::EDGES.iter().all(|e| {
                        let (u, v) = (nd[e[0]] as usize, nd[e[1]] as usize);
                        quality::norm(&quality::sub(&sm.x[u], &sm.x[v])) <= prm.coarsen_gamma * h_t[u].min(h_t[v])
                    })
                });
                let mut worst = f64::INFINITY;
                let mut ok = false;
                if ok_len {
                    let (hood, nodes) = eval_ids(p, &new_ids);
                    let saved: Vec<[f64; 3]> = nodes.iter().map(|&v| sm.x[v as usize]).collect();
                    worst = maxf(&p.scores(&sm.x, &hood, &lim));
                    if worst > limit {
                        let ch = p.cells_array(&hood);
                        sm.smooth(&ch, Some(15), Some(1), Phase::Mr, Some(&p.star));
                        worst = maxf(&p.scores(&sm.x, &hood, &lim));
                    }
                    for (&v, s) in nodes.iter().zip(&saved) {
                        sm.x[v as usize] = *s;
                    }
                    ok = worst <= limit;
                }
                p.unapply_dv(&plan);
                p.undo(mk);
                if ok && best.as_ref().map_or(true, |b| worst < b.0) {
                    best = Some((worst, r, k, plan));
                }
            }
            let Some((worst, r, k, plan)) = best else { continue };
            let new_ids = p.apply(&plan);
            p.commit();
            let (hood, _) = eval_ids(p, &new_ids);
            let ch = p.cells_array(&hood);
            sm.smooth(&ch, Some(15), Some(1), Phase::Mr, Some(&p.star));
            out.push(json!({"op": format!("collapse {r}->{k}"), "removed": plan.removed.len(), "new": plan.new.len(), "surface": !plan.dv.is_empty(), "worst_after": worst}));
            n_acc += 1;
        }
        if n_acc == 0 {
            break;
        }
    }
    out
}

// AI-FUNC-SUMMARY: Exact-surrogate smoothing of the cells round the still-bad cells (two node rings); returns nothing; side effects: moves nodes.
fn targeted(p: &Patch, sm: &mut Smoother, prm: &SmoothRepairParams) {
    let ids = p.alive();
    let s = p.scores(&sm.x, &ids, &prm.lim);
    let mut cells: Vec<u32> = ids.iter().zip(&s).filter(|(_, v)| **v > 1.0).map(|(c, _)| *c).collect();
    if cells.is_empty() {
        return;
    }
    for _ in 0..2 {
        let (ids2, _) = eval_ids(p, &cells);
        cells = ids2;
    }
    let c = p.cells_array(&cells);
    sm.smooth(&c, Some(40), Some(1), Phase::Exact, Some(&p.star));
}

// AI-FUNC-SUMMARY: Feature faces at a node among its cells: other-node pairs and surface index per face (-1 when not a listed surface); returns (Vec<[u32; 2]>, Vec<i64>); side effects: none.
fn feature_faces(nd: u32, cells: &[[u32; 4]], doms: &[i64], pairs: &HashMap<(i64, i64), usize>) -> (Vec<[u32; 2]>, Vec<i64>) {
    let mut out: Vec<([u32; 2], Vec<i64>)> = Vec::new();
    for (row, &d) in cells.iter().zip(doms) {
        let mut o: Vec<u32> = row.iter().copied().filter(|&v| v != nd).collect();
        o.sort_unstable();
        for k in [[o[0], o[1]], [o[0], o[2]], [o[1], o[2]]] {
            match out.iter_mut().find(|(kk, _)| *kk == k) {
                Some((_, l)) => l.push(d),
                None => out.push((k, vec![d])),
            }
        }
    }
    let mut fa = Vec::new();
    let mut fp = Vec::new();
    for (k, ds) in out {
        let key = if ds.len() == 1 {
            (ds[0], -1)
        } else if ds[0] != ds[1] {
            (ds[0].min(ds[1]), ds[0].max(ds[1]))
        } else {
            continue;
        };
        fa.push(k);
        fp.push(pairs.get(&key).map_or(-1, |&i| i as i64));
    }
    (fa, fp)
}

// AI-FUNC-SUMMARY: Bounded least squares min |M d + b|^2 with lo <= d <= hi by cyclic coordinate descent; returns Vec<f64>; side effects: none.
fn bounded_lsq(m: &[Vec<f64>], b: &[f64], lo: &[f64], hi: &[f64]) -> Vec<f64> {
    let nv = lo.len();
    let mut d = vec![0.0f64; nv];
    for j in 0..nv {
        d[j] = d[j].clamp(lo[j], hi[j]);
    }
    let col2: Vec<f64> = (0..nv).map(|j| m.iter().map(|r| r[j] * r[j]).sum()).collect();
    for _ in 0..20000 {
        let mut change = 0.0f64;
        for j in 0..nv {
            if col2[j] <= 0.0 {
                continue;
            }
            let r: Vec<f64> = m.iter().zip(b).map(|(row, bb)| row.iter().zip(&d).map(|(a, x)| a * x).sum::<f64>() + bb).collect();
            let g: f64 = m.iter().zip(&r).map(|(row, rr)| row[j] * rr).sum();
            let nd = (d[j] - g / col2[j]).clamp(lo[j], hi[j]);
            change = change.max((nd - d[j]).abs());
            d[j] = nd;
        }
        if change <= 1e-18 {
            break;
        }
    }
    d
}

// AI-FUNC-SUMMARY:
// Purpose: Restore every domain's volume with one normal offset per feature surface (remesh_lab repair._volume_fix).
// Inputs: positions, originals, original cells and domains, new cells and domains, slide surfaces, surfaces, tolerance, active nodes.
// Returns: JSON record of the relative changes and offsets.
// Side effects: Moves sliding nodes along their original normals.
// Notes: Offsets are bounded by tol in total; each step is halved until every cell stays positive; at most four rounds.
#[allow(clippy::too_many_arguments)]
fn volume_fix(
    x: &mut [[f64; 3]],
    x0: &[[f64; 3]],
    t: &[[u32; 4]],
    domain: &[i64],
    tn: &[[u32; 4]],
    domn: &[i64],
    slide_id: &[i64],
    surf: &DomainSurfaces,
    tol: f64,
    active: &[bool],
) -> serde_json::Value {
    let mut doms: Vec<i64> = domain.to_vec();
    doms.sort_unstable();
    doms.dedup();
    let di: HashMap<i64, usize> = doms.iter().enumerate().map(|(i, d)| (*d, i)).collect();
    let vol_by = |xc: &[[f64; 3]], tt: &[[u32; 4]], dd: &[i64]| {
        let mut v = vec![0.0f64; doms.len()];
        for (c, d) in tt.iter().zip(dd) {
            v[di[d]] += volume(&pts(xc, c));
        }
        v
    };
    let v0 = vol_by(x0, t, domain);
    let rel = |v: &[f64]| -> serde_json::Value {
        let m: serde_json::Map<String, serde_json::Value> = doms.iter().enumerate().map(|(i, d)| (d.to_string(), json!((v[i] - v0[i]) / v0[i]))).collect();
        serde_json::Value::Object(m)
    };
    let before = rel(&vol_by(x, tn, domn));
    let moved: Vec<bool> = (0..x.len()).map(|v| x[v] != x0[v] || active[v]).collect();
    let mut sets: Vec<Vec<usize>> = Vec::new();
    let mut nhat: Vec<Vec<[f64; 3]>> = Vec::new();
    let mut cols: Vec<Vec<f64>> = Vec::new();
    for (p, &(d1, d2)) in surf.pairs.iter().enumerate() {
        let mut nodes: Vec<usize> = surf.tris.iter().zip(&surf.pair_id).filter(|(_, &q)| q == p).flat_map(|(tr, _)| tr.iter().map(|&v| v as usize)).collect();
        nodes.sort_unstable();
        nodes.dedup();
        nodes.retain(|&v| moved[v] && slide_id[v] == p as i64);
        if nodes.is_empty() {
            continue;
        }
        let nrm = oriented_pair_normals(x0, t, domain, surf, p);
        let a3: f64 = nodes.iter().map(|&v| quality::norm(&nrm[v])).sum::<f64>() / 2.0 / 3.0;
        nhat.push(nodes.iter().map(|&v| quality::scale(&nrm[v], 1.0 / quality::norm(&nrm[v]).max(1e-300))).collect());
        let mut col = vec![0.0; doms.len()];
        if let Some(&i) = di.get(&d1) {
            col[i] = a3;
        }
        if let Some(&i) = di.get(&d2) {
            col[i] = -a3;
        }
        cols.push(col);
        sets.push(nodes);
    }
    if sets.is_empty() {
        return json!({"rel_change_before_fix": before.clone(), "rel_change": before, "surfaces": 0});
    }
    let mrows: Vec<Vec<f64>> = (0..doms.len()).map(|i| cols.iter().map(|c| c[i]).collect()).collect();
    let mut total = vec![0.0f64; sets.len()];
    let mut warning = None;
    for _ in 0..4 {
        let vb = vol_by(x, tn, domn);
        let dv: Vec<f64> = vb.iter().zip(&v0).map(|(a, b)| a - b).collect();
        if dv.iter().zip(&v0).map(|(a, b)| (a / b).abs()).fold(0.0, f64::max) <= 1e-8 {
            break;
        }
        let lo: Vec<f64> = total.iter().map(|t| -tol - t).collect();
        let hi: Vec<f64> = total.iter().map(|t| tol - t).collect();
        let delta = bounded_lsq(&mrows, &dv, &lo, &hi);
        if total.iter().zip(&delta).any(|(t, d)| (t + d).abs() >= tol * (1.0 - 1e-6)) {
            warning = Some(format!("volume fix offset reached the {:.0} nm bound", tol * 1e3));
        }
        let mut step = 1.0;
        for _ in 0..12 {
            let mut xt = x.to_vec();
            for ((nodes, nh), dl) in sets.iter().zip(&nhat).zip(&delta) {
                for (&v, n) in nodes.iter().zip(nh) {
                    for d in 0..3 {
                        xt[v][d] += step * dl * n[d];
                    }
                }
            }
            if tn.iter().all(|c| volume(&pts(&xt, c)) > 0.0) {
                x.copy_from_slice(&xt);
                for (t, d) in total.iter_mut().zip(&delta) {
                    *t += step * d;
                }
                break;
            }
            step *= 0.5;
        }
    }
    let after = rel(&vol_by(x, tn, domn));
    json!({"rel_change_before_fix": before, "surfaces": sets.len(), "offset_nm_by_pair": total.iter().map(|t| t * 1e3).collect::<Vec<_>>(),
           "rel_change": after, "warning": warning})
}

// AI-FUNC-SUMMARY:
// Purpose: The smooth-first local repair of a tet mesh (port of the remesh_lab prototype).
// Inputs: points (n, 3) flat, cells (m, 4) flat, density, optional domain, fixed, optional region cells, parameters.
// Returns: SmoothRepaired, or an error for ragged arrays or an index out of range.
// Side effects: Prints progress to stderr when verbose.
// Notes: Bad cells (plus the region) -> clusters -> patches (rings, merged when overlapping) -> per patch: optional coarsening, smoothing, exact smoothing, cycles of operations and polish; then the volume fix and up to two polish passes over what is left (when at most 2000 cells). No node is added; kept cells keep their order and come first.
pub fn repair_smooth(points: &[f64], tets: &[u32], density: &[i64], domain: Option<&[i64]>, fixed: &[bool], region: Option<&[u32]>, prm: &SmoothRepairParams) -> Result<SmoothRepaired> {
    let t0 = Instant::now();
    let n = points.len() / 3;
    let x0: Vec<[f64; 3]> = points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let t: Vec<[u32; 4]> = tets.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
    if density.len() != t.len() || fixed.len() != n {
        return Err(RustMsptError::InvalidConfig("density must have one entry per cell and fixed one per node".into()));
    }
    if t.iter().flatten().any(|&v| v as usize >= n) {
        return Err(RustMsptError::InvalidConfig("a cell refers to a node out of range".into()));
    }
    let domain: Vec<i64> = domain.map_or_else(|| density.to_vec(), |d| d.to_vec());
    let lim = prm.lim;
    let surf = domain_surfaces(&t, &domain, fixed);
    let npairs = node_pairs_of(n, &surf);
    let (mut cls, slide_id) = node_classes(&x0, &surf, &npairs, fixed, 15.0);
    let mut crease_pair = vec![-1i64; n];
    if prm.polish_crease {
        for v in 0..n {
            if cls[v] == FIXED && npairs[v].len() == 1 && !fixed[v] {
                crease_pair[v] = npairs[v][0] as i64;
            }
        }
    }
    let lines = feature_lines(n, &surf, fixed);
    let mut line_id = lines.line_id.clone();
    if prm.polish_crease {
        for v in 0..n {
            if npairs[v].len() >= 2 && lines.seg_deg[v] == 0 && !fixed[v] {
                let wall = npairs[v].iter().find(|&&p| surf.pairs[p].1 < 0);
                crease_pair[v] = *wall.unwrap_or(&npairs[v][0]) as i64;
            }
        }
    }
    let mut by_line: BTreeMap<i64, Vec<u32>> = BTreeMap::new();
    for v in 0..n {
        if line_id[v] >= 0 {
            by_line.entry(line_id[v]).or_default().push(v as u32);
        }
    }
    let loops: Vec<Vec<u32>> = by_line.values().filter(|l| l.len() < 5).cloned().collect();
    if !prm.line_slide {
        line_id.iter_mut().for_each(|v| *v = -1);
    }
    for (_, l) in by_line.iter().filter(|(_, l)| l.len() < 5) {
        for &v in l {
            line_id[v as usize] = -1;
        }
    }
    for v in 0..n {
        if line_id[v] >= 0 {
            cls[v] = LINE;
        }
    }
    let mut tangents = vec![[0.0f64; 3]; n];
    for v in 0..n {
        if lines.line_id[v] >= 0 {
            let (a, b) = (lines.nb[v][0] as usize, lines.nb[v][1] as usize);
            let d = quality::sub(&x0[b], &x0[a]);
            tangents[v] = quality::scale(&d, 1.0 / quality::norm(&d).max(1e-300));
        }
    }
    let mut linesets: HashMap<i64, ProjSet> = HashMap::new();
    if line_id.iter().any(|&v| v >= 0) {
        let mut segs_by: BTreeMap<usize, Vec<[u32; 2]>> = BTreeMap::new();
        for (s, &k) in lines.segs.iter().zip(&lines.seg_id) {
            segs_by.entry(k).or_default().push(*s);
        }
        for (k, s) in segs_by {
            linesets.insert(k as i64, ProjSet::segments(&x0, &s)?);
        }
    }
    let mut tsurf: Vec<Option<ProjSet>> = Vec::with_capacity(surf.pairs.len());
    for p in 0..surf.pairs.len() {
        let tr: Vec<[u32; 3]> = surf.tris.iter().zip(&surf.pair_id).filter(|(_, &q)| q == p).map(|(t, _)| *t).collect();
        tsurf.push(if tr.is_empty() { None } else { Some(ProjSet::triangles(&x0, &tr)?) });
    }
    let mut normals = vec![[0.0f64; 3]; n];
    for v in 0..n {
        if slide_id[v] >= 0 {
            if let Some(s) = &tsurf[slide_id[v] as usize] {
                normals[v] = s.node_normal[v];
            }
        }
    }
    let movable: Vec<bool> = cls.iter().map(|&c| c != FIXED).collect();
    let ex0: Vec<_> = t.iter().map(|c| exact(&pts(&x0, c))).collect();
    let all_fixed = |c: &[u32; 4]| c.iter().all(|&v| fixed[v as usize]);
    let bad0: Vec<bool> = t.iter().zip(&ex0).map(|(c, e)| is_bad(e, &lim) && !all_fixed(c)).collect();
    let mut seed: Vec<bool> = if prm.region_only { vec![false; t.len()] } else { bad0.clone() };
    if let Some(r) = region {
        for &c in r {
            if (c as usize) < t.len() {
                seed[c as usize] = true;
            }
        }
    }
    let groups = clusters(&t, &seed, n);
    let regions = merge_overlapping(&t, &groups, n, prm.rings);
    let h_t = if prm.coarsen_beta > 0.0 { Some(size_field(&x0, &t, &seed)) } else { None };
    let pair_index: HashMap<(i64, i64), usize> = surf.pairs.iter().enumerate().map(|(i, p)| (*p, i)).collect();
    let mut deg_all = vec![0u32; n];
    for c in &t {
        for &v in c {
            deg_all[v as usize] += 1;
        }
    }
    let sprm = SmoothParams::new(lim, prm.tol);
    let mut sm = Smoother::new(x0.clone(), slide_id.clone(), normals, tsurf, movable.clone(), line_id.clone(), tangents, linesets, crease_pair, sprm.clone());
    if prm.verbose {
        eprintln!("[tet-repair smooth] {} cells, {} bad, {} clusters -> {} regions (largest {} bad / {} cells)", t.len(), bad0.iter().filter(|b| **b).count(),
                  groups.len(), regions.len(), regions.first().map_or(0, |r| r.0.len()), regions.first().map_or(0, |r| r.1.len()));
    }
    let mut log = Vec::new();
    let mut patches: Vec<Patch> = Vec::new();
    for (ri, (cells, mask)) in regions.iter().enumerate() {
        let tp = Instant::now();
        let mut p = Patch::new(&t, &domain, mask, &movable, fixed, &deg_all, prm.tol);
        sm.movable = p.movable.clone();
        let alive = p.alive();
        let s0 = p.scores(&sm.x, &alive, &lim);
        let nbad0 = s0.iter().filter(|v| **v > 1.0).count();
        let mut micro = Vec::new();
        if prm.microloop {
            for nodes in &loops {
                if nodes.iter().any(|&v| p.star[v as usize].is_empty() || p.frozen[v as usize]) {
                    continue;
                }
                let dmax: Vec<f64> = nodes
                    .iter()
                    .map(|&a| nodes.iter().map(|&b| quality::norm(&quality::sub(&sm.x[a as usize], &sm.x[b as usize]))).fold(0.0, f64::max))
                    .collect();
                let ik = (0..nodes.len()).min_by(|&a, &b| dmax[a].total_cmp(&dmax[b])).unwrap();
                let keep = nodes[ik];
                let mut cen = [0.0; 3];
                for &v in nodes {
                    for d in 0..3 {
                        cen[d] += sm.x[v as usize][d] / nodes.len() as f64;
                    }
                }
                let Some(plan) = p.plan_cluster_collapse(&mut sm.x, nodes, keep, cen) else { continue };
                let new_ids = p.apply(&plan);
                p.commit();
                let mut hood: Vec<u32> = new_ids.clone();
                for &i in &new_ids {
                    for &v in &p.cell(i) {
                        hood.extend(p.star[v as usize].iter().copied());
                    }
                }
                hood.sort_unstable();
                hood.dedup();
                let ch = p.cells_array(&hood);
                sm.smooth(&ch, Some(prm.local_iter), Some(1), Phase::Mr, Some(&p.star));
                if prm.polish_crease {
                    let ks = p.node_pairs(keep);
                    let key = ks.iter().find(|(k, _)| k.1 < 0).or(ks.first()).map(|(k, _)| *k);
                    if let Some(k) = key {
                        if let Some(&i) = pair_index.get(&k) {
                            sm.crease_pair[keep as usize] = i as i64;
                        }
                    }
                }
                micro.push(json!({"nodes": nodes, "keep": keep, "size_nm": dmax[ik] * 1e3, "removed": plan.removed.len(), "new": plan.new.len()}));
            }
        }
        let mut coarse: Vec<serde_json::Value> = Vec::new();
        if let Some(h) = &h_t {
            for _ in 0..prm.coarsen_rounds {
                let acc = coarsen(&mut p, &mut sm, h, prm);
                let n_acc = acc.len();
                coarse.extend(acc);
                let c = p.cells_array(&p.alive());
                sm.smooth(&c, None, None, Phase::Mr, Some(&p.star));
                if n_acc == 0 {
                    break;
                }
            }
        }
        let c = p.cells_array(&p.alive());
        sm.smooth(&c, None, None, Phase::Mr, Some(&p.star));
        targeted(&p, &mut sm, prm);
        let alive = p.alive();
        let nbad1 = p.scores(&sm.x, &alive, &lim).iter().filter(|v| **v > 1.0).count();
        let t_smooth = tp.elapsed().as_secs_f64();
        if prm.verbose && mask.len() > 20000 {
            eprintln!("    region {ri}: {} coarsenings, smoothing done: bad {nbad0} -> {nbad1} [{:.1} s]", coarse.len(), t_smooth);
        }
        let mut ops: Vec<serde_json::Value> = Vec::new();
        let mut npol = 0usize;
        let mut t_pol = 0.0f64;
        for _cyc in 0..prm.cycles {
            let ids = p.alive();
            let s = p.scores(&sm.x, &ids, &lim);
            let mut order: Vec<(u32, f64)> = ids.iter().copied().zip(s.iter().copied()).collect();
            order.sort_by(|a, b| b.1.total_cmp(&a.1));
            let mut n_acc = 0;
            for (cid, sv) in order {
                if sv <= 1.0 || p.nodes[cid as usize].is_none() {
                    continue;
                }
                if p.scores(&sm.x, &[cid], &lim)[0] <= 1.0 {
                    continue;
                }
                if let Some(r) = fix_cell(&mut p, &mut sm, cid, prm) {
                    ops.push(r);
                    n_acc += 1;
                }
            }
            let c = p.cells_array(&p.alive());
            sm.smooth(&c, None, Some(2), Phase::Mr, Some(&p.star));
            targeted(&p, &mut sm, prm);
            let ids = p.alive();
            let s = p.scores(&sm.x, &ids, &lim);
            if s.iter().all(|v| *v <= 1.0) {
                break;
            }
            if prm.verbose && mask.len() > 20000 {
                eprintln!("    region {ri} cycle {_cyc}: {n_acc} ops, bad {} [{:.1} s]", s.iter().filter(|v| **v > 1.0).count(), tp.elapsed().as_secs_f64());
            }
            let mut n_pol = 0;
            if prm.polish {
                let tq = Instant::now();
                let badc: Vec<[u32; 4]> = ids.iter().zip(&s).filter(|(_, v)| **v > 1.0).map(|(c, _)| p.cell(*c)).collect();
                sm.frozen = p.frozen.clone();
                let star_of = |nd: u32| -> Vec<[u32; 4]> {
                    let mut st = p.star[nd as usize].clone();
                    st.sort_unstable();
                    p.cells_array(&st)
                };
                let faces_of = |nd: u32| -> (Vec<[u32; 2]>, Vec<i64>) {
                    let mut st = p.star[nd as usize].clone();
                    st.sort_unstable();
                    let cells = p.cells_array(&st);
                    let doms: Vec<i64> = st.iter().map(|&c| p.mat[c as usize]).collect();
                    feature_faces(nd, &cells, &doms, &pair_index)
                };
                n_pol = sm.polish(&star_of, &badc, 1, &faces_of);
                sm.frozen = vec![false; n];
                npol += n_pol;
                t_pol += tq.elapsed().as_secs_f64();
            }
            let s = p.scores(&sm.x, &p.alive(), &lim);
            if s.iter().all(|v| *v <= 1.0) || (n_acc == 0 && n_pol == 0) {
                break;
            }
        }
        let alive = p.alive();
        let s = p.scores(&sm.x, &alive, &lim);
        let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
        for o in &ops {
            *by_kind.entry(o["op"].as_str().unwrap_or("").to_string()).or_default() += 1;
        }
        let rec = json!({"region": ri, "cluster_bad": cells.len(), "patch_cells": mask.len(), "cells_after": alive.len(),
            "bad_before": nbad0, "bad_after_smooth": nbad1, "bad_after": s.iter().filter(|v| **v > 1.0).count(), "ops": ops.len(),
            "ops_by_kind": by_kind, "coarsen_collapses": coarse.len(), "coarsen_surface": coarse.iter().filter(|o| o["surface"].as_bool() == Some(true)).count(), "polish_moves": npol, "microloops": micro, "worst_after": maxf(&s).max(0.0),
            "seconds": tp.elapsed().as_secs_f64(), "seconds_smooth": t_smooth, "seconds_polish": t_pol, "dV": p.dv.clone()});
        if prm.verbose {
            eprintln!("  region {ri}: cluster {} patch {} -> {} cells; bad {nbad0} -> smooth {nbad1} -> ops({}) {}  worst {:.3}  [{:.1} s]",
                      cells.len(), mask.len(), alive.len(), ops.len(), rec["bad_after"], rec["worst_after"].as_f64().unwrap_or(0.0), tp.elapsed().as_secs_f64());
        }
        log.push(rec);
        sm.movable = movable.clone();
        patches.push(p);
    }
    let mut removed = vec![false; t.len()];
    let mut removed_patch_of = vec![u32::MAX; t.len()];
    let mut new_cells: Vec<[u32; 4]> = Vec::new();
    let mut new_dom: Vec<i64> = Vec::new();
    let mut new_patch: Vec<u32> = Vec::new();
    for (pi, p) in patches.iter().enumerate() {
        for &(r, cid) in &p.in_patch_row {
            if p.nodes[cid as usize].is_none() {
                removed[r] = true;
                removed_patch_of[r] = pi as u32;
            }
        }
        for cid in p.alive() {
            if p.orig[cid as usize] < 0 {
                new_cells.push(p.cell(cid));
                new_dom.push(p.mat[cid as usize]);
                new_patch.push(pi as u32);
            }
        }
    }
    let kept_rows: Vec<u32> = (0..t.len() as u32).filter(|&r| !removed[r as usize]).collect();
    let removed_rows: Vec<u32> = (0..t.len() as u32).filter(|&r| removed[r as usize]).collect();
    let removed_patch: Vec<u32> = removed_rows.iter().map(|&r| removed_patch_of[r as usize]).collect();
    let mut tn: Vec<[u32; 4]> = kept_rows.iter().map(|&r| t[r as usize]).collect();
    tn.extend(new_cells.iter().copied());
    let mut domn: Vec<i64> = kept_rows.iter().map(|&r| domain[r as usize]).collect();
    domn.extend(new_dom.iter().copied());
    let dom2dens: HashMap<i64, i64> = domain.iter().zip(density).map(|(d, m)| (*d, *m)).collect();
    let densn: Vec<i64> = domn.iter().map(|d| dom2dens[d]).collect();
    let mut active = vec![false; n];
    for (_, mask) in &regions {
        for &c in mask {
            for &v in &t[c] {
                active[v as usize] = true;
            }
        }
    }
    let mut volfix = volume_fix(&mut sm.x, &x0, &t, &domain, &tn, &domn, &slide_id, &surf, prm.tol, &active);
    let mut post = Vec::new();
    for _ in 0..2 {
        let badn: Vec<usize> = (0..tn.len()).filter(|&c| is_bad(&exact(&pts(&sm.x, &tn[c])), &lim) && !all_fixed(&tn[c])).collect();
        if badn.is_empty() || badn.len() > 2000 {
            break;
        }
        sm.movable = movable.clone();
        let mut rows_of: HashMap<u32, Vec<usize>> = HashMap::new();
        let mut bad_nodes: Vec<u32> = badn.iter().flat_map(|&c| tn[c]).collect();
        bad_nodes.sort_unstable();
        bad_nodes.dedup();
        for &v in &bad_nodes {
            rows_of.insert(v, Vec::new());
        }
        for (r, c) in tn.iter().enumerate() {
            for &v in c {
                if let Some(l) = rows_of.get_mut(&v) {
                    l.push(r);
                }
            }
        }
        let star_of = |nd: u32| -> Vec<[u32; 4]> { rows_of[&nd].iter().map(|&r| tn[r]).collect() };
        let faces_of = |nd: u32| -> (Vec<[u32; 2]>, Vec<i64>) {
            let rows = &rows_of[&nd];
            let cells: Vec<[u32; 4]> = rows.iter().map(|&r| tn[r]).collect();
            let doms: Vec<i64> = rows.iter().map(|&r| domn[r]).collect();
            feature_faces(nd, &cells, &doms, &pair_index)
        };
        let badc: Vec<[u32; 4]> = badn.iter().map(|&c| tn[c]).collect();
        let np = sm.polish(&star_of, &badc, 1, &faces_of);
        volfix = volume_fix(&mut sm.x, &x0, &t, &domain, &tn, &domn, &slide_id, &surf, prm.tol, &active);
        post.push(json!({"bad": badn.len(), "polish_moves": np}));
    }
    let moved: Vec<f64> = (0..n).map(|v| quality::norm(&quality::sub(&sm.x[v], &x0[v]))).collect();
    let exn: Vec<_> = tn.iter().map(|c| exact(&pts(&sm.x, c))).collect();
    let bad_after = tn.iter().zip(&exn).filter(|(c, e)| is_bad(e, &lim) && !all_fixed(c)).count();
    let worst_after = exn.iter().map(|e| score(e, &lim)).fold(0.0f64, f64::max);
    let report = json!({
        "method": "tet-repair smooth-first v1 (port of remesh_lab v0.2)",
        "params": {"limit": lim.limit, "min_dihedral": lim.min_dihedral, "min_height": lim.min_height, "rings": prm.rings, "cycles": prm.cycles,
                   "local_iter": prm.local_iter, "top_k": prm.top_k, "allow_ops": prm.allow.iter().map(|k| k.name()).collect::<Vec<_>>(),
                   "surface_collapse": prm.surface_collapse, "line_slide": prm.line_slide, "polish_crease": prm.polish_crease,
                   "microloop": prm.microloop, "tol": prm.tol, "coarsen_beta": prm.coarsen_beta, "coarsen_gamma": prm.coarsen_gamma,
                   "coarsen_rounds": prm.coarsen_rounds, "coarsen_slack": prm.coarsen_slack, "coarsen_cap": prm.coarsen_cap, "polish": prm.polish, "region_only": prm.region_only, "smooth": sprm,
                   "line_nodes": line_id.iter().filter(|&&v| v >= 0).count(), "crease_nodes": sm.crease_pair.iter().filter(|&&v| v >= 0).count()},
        "cells_in": t.len(), "cells_out": tn.len(), "nodes": n, "bad_before": bad0.iter().filter(|b| **b).count(), "bad_after": bad_after,
        "inverted_after": exn.iter().filter(|e| !(e.v > 0.0)).count(), "worst_after": worst_after, "clusters": groups.len(), "regions": regions.len(),
        "cells_removed": removed_rows.len(), "cells_new": new_cells.len(), "nodes_moved": moved.iter().filter(|&&m| m > 0.0).count(),
        "nodes_moved_gt_1nm": moved.iter().filter(|&&m| m > 1e-3).count(), "max_move": moved.iter().copied().fold(0.0, f64::max),
        "regions_log": log, "volume_fix": volfix, "post_fix": post, "smoother": sm.stats.clone(),
        "feature_pairs": surf.pairs.iter().map(|p| [p.0, p.1]).collect::<Vec<_>>(), "nonmanifold_faces_in": surf.nonmanifold_faces,
        "seconds": t0.elapsed().as_secs_f64(),
    });
    Ok(SmoothRepaired { points: sm.x, tets: tn, density: densn, domain: domn, kept_rows, removed_rows, moved, new_patch, removed_patch, report })
}
