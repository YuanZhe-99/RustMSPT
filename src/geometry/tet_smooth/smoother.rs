
use super::quality::{exact, norm, score, smooth_score, sub, volume, Limits, P4, EDGES};
use super::energy::{mr_energy, untangle_energy};
use super::surfaces::ProjSet;
use crate::geometry::closest::closest_on_triangle;
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::HashMap;

const P_LEX: f64 = 8.0;

// AI-FUNC-SUMMARY: Smoother and polish parameters (remesh_lab SmoothParams); carries no behaviour.
#[derive(Clone, Debug, serde::Serialize)]
pub struct SmoothParams {
    pub lim: Limits,
    pub s_target: f64,
    pub w_s: f64,
    pub w_r: f64,
    pub slide_w: f64,
    pub slide_cap: f64,
    pub w_cap: f64,
    pub cone_cap: f64,
    pub dev_tol: f64,
    pub polish_cap: f64,
    pub p: f64,
    pub q0: f64,
    pub p_mr: i32,
    pub max_iter: usize,
    pub rounds: usize,
    pub gtol: f64,
    pub ftol: f64,
    pub eps: f64,
    pub step_cap: f64,
}

impl SmoothParams {
    // AI-FUNC-SUMMARY: Default smoother parameters for the given thresholds and surface tolerance; returns SmoothParams; side effects: none.
    pub fn new(lim: Limits, tol: f64) -> Self {
        SmoothParams {
            lim,
            s_target: 0.9,
            w_s: 0.0,
            w_r: 1.0,
            slide_w: 10.0,
            slide_cap: 0.02,
            w_cap: 100.0,
            cone_cap: 0.05,
            dev_tol: tol,
            polish_cap: 0.05,
            p: 16.0,
            q0: 0.4,
            p_mr: 8,
            max_iter: 200,
            rounds: 3,
            gtol: 1e-6,
            ftol: 1e-10,
            eps: 1e-6,
            step_cap: 0.3,
        }
    }
}

// AI-FUNC-SUMMARY: Smoothing phase: untangle, analytic mean-ratio, or finite differences of the exact surrogate; carries no behaviour.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Untangle,
    Mr,
    Exact,
}

// AI-FUNC-SUMMARY: Smoother counters; carries no behaviour.
#[derive(Default, Clone, Debug, serde::Serialize)]
pub struct Stats {
    pub iterations: u64,
    pub evaluations: u64,
    pub rounds: u64,
    pub polish_nodes: u64,
    pub polish_evaluations: u64,
}

// AI-FUNC-SUMMARY: Patch smoother state: positions, original positions, node constraints, original surfaces and lines, movable / frozen masks, crease surfaces, parameters, counters; carries the coordinates being repaired.
pub struct Smoother {
    pub x: Vec<[f64; 3]>,
    pub x_ref: Vec<[f64; 3]>,
    pub slide_id: Vec<i64>,
    pub normals: Vec<[f64; 3]>,
    pub surfaces: Vec<Option<ProjSet>>,
    pub movable: Vec<bool>,
    pub line_id: Vec<i64>,
    pub tangents: Vec<[f64; 3]>,
    pub lines: HashMap<i64, ProjSet>,
    pub crease_pair: Vec<i64>,
    pub frozen: Vec<bool>,
    pub prm: SmoothParams,
    pub stats: Stats,
    loc: Vec<u32>,
}

// AI-FUNC-SUMMARY: Corner positions of a cell; returns P4; side effects: none.
#[inline]
fn pts(x: &[[f64; 3]], c: &[u32; 4]) -> P4 {
    [x[c[0] as usize], x[c[1] as usize], x[c[2] as usize], x[c[3] as usize]]
}

impl Smoother {
    // AI-FUNC-SUMMARY: Smoother over the given positions and constraints; returns Smoother; side effects: none.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        x: Vec<[f64; 3]>,
        slide_id: Vec<i64>,
        normals: Vec<[f64; 3]>,
        surfaces: Vec<Option<ProjSet>>,
        movable: Vec<bool>,
        line_id: Vec<i64>,
        tangents: Vec<[f64; 3]>,
        lines: HashMap<i64, ProjSet>,
        crease_pair: Vec<i64>,
        prm: SmoothParams,
    ) -> Self {
        let n = x.len();
        Smoother {
            x_ref: x.clone(),
            x,
            slide_id,
            normals,
            surfaces,
            movable,
            line_id,
            tangents,
            lines,
            crease_pair,
            frozen: vec![false; n],
            prm,
            stats: Stats::default(),
            loc: vec![u32::MAX; n],
        }
    }

    // AI-FUNC-SUMMARY: Whether a node slides on a surface or a line; returns bool; side effects: none.
    #[inline]
    fn constrained(&self, v: usize) -> bool {
        self.slide_id[v] >= 0 || self.line_id[v] >= 0
    }

    // AI-FUNC-SUMMARY: Original surface of index k, if any; returns Option<&ProjSet>; side effects: none.
    fn surface(&self, k: i64) -> Option<&ProjSet> {
        if k < 0 {
            None
        } else {
            self.surfaces.get(k as usize).and_then(|s| s.as_ref())
        }
    }

    // AI-FUNC-SUMMARY: Per-cell energy of the untangle or exact-surrogate phase; returns f64 (inf for a non-positive cell in the latter); side effects: none.
    fn cell_energy(&self, p: &P4, phase: Phase, vref: f64) -> f64 {
        match phase {
            Phase::Untangle => {
                let d = (vref - volume(p)).max(0.0);
                d * d / (vref * vref)
            }
            _ => {
                let (s, v) = smooth_score(p, &self.prm.lim, self.prm.p);
                if !(v > 0.0) {
                    return f64::INFINITY;
                }
                let h = (s - self.prm.s_target).max(0.0);
                h * h + self.prm.w_s * s * s
            }
        }
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Energy and projected gradient over the movable nodes.
    // Inputs: positions (flat), cells, nodes, start positions, mean edge, phase, per-cell V_ref.
    // Returns: (E, gradient) or (inf, None) when a cell is not positive.
    // Side effects: Writes the positions into x.
    // Notes: Adds the regulariser w |x - x0|^2 / L^2 (x10 for sliding nodes) and the steep penalty beyond the slide cap.
    fn fg(&mut self, xm: &[f64], c: &[[u32; 4]], nodes: &[u32], x0m: &[f64], l: f64, phase: Phase, vref: &[f64]) -> (f64, Option<Vec<f64>>) {
        let prm = self.prm.clone();
        for (i, &v) in nodes.iter().enumerate() {
            self.x[v as usize] = [xm[3 * i], xm[3 * i + 1], xm[3 * i + 2]];
        }
        self.stats.evaluations += 1;
        let mut g = vec![0.0f64; xm.len()];
        let mut e_sum = 0.0;
        for (ci, cell) in c.iter().enumerate() {
            let p = pts(&self.x, cell);
            let (e, gc) = match phase {
                Phase::Untangle => untangle_energy(&p, vref[ci]),
                Phase::Mr => {
                    let r = mr_energy(&p, prm.q0, prm.lim.min_height, prm.p_mr, prm.s_target, prm.w_s);
                    if !r.0.is_finite() {
                        return (f64::INFINITY, None);
                    }
                    r
                }
                Phase::Exact => {
                    let e = self.cell_energy(&p, phase, vref[ci]);
                    if !e.is_finite() {
                        return (f64::INFINITY, None);
                    }
                    let mut gc = [[0.0; 3]; 4];
                    for vv in 0..4 {
                        if self.loc[cell[vv] as usize] == u32::MAX {
                            continue;
                        }
                        for d in 0..3 {
                            let mut a = p;
                            let mut b = p;
                            a[vv][d] += prm.eps;
                            b[vv][d] -= prm.eps;
                            let gg = (self.cell_energy(&a, phase, 0.0) - self.cell_energy(&b, phase, 0.0)) / (2.0 * prm.eps);
                            gc[vv][d] = if gg.is_finite() { gg } else { 0.0 };
                        }
                    }
                    (e, gc)
                }
            };
            e_sum += e;
            for vv in 0..4 {
                let li = self.loc[cell[vv] as usize];
                if li != u32::MAX {
                    for d in 0..3 {
                        g[3 * li as usize + d] += gc[vv][d];
                    }
                }
            }
        }
        let l2 = l * l;
        for (i, &v) in nodes.iter().enumerate() {
            let v = v as usize;
            let sl = self.constrained(v);
            let w = if sl { prm.w_r * prm.slide_w } else { prm.w_r };
            let dx = [xm[3 * i] - x0m[3 * i], xm[3 * i + 1] - x0m[3 * i + 1], xm[3 * i + 2] - x0m[3 * i + 2]];
            let r2 = dx[0] * dx[0] + dx[1] * dx[1] + dx[2] * dx[2];
            e_sum += w * r2 / l2;
            for d in 0..3 {
                g[3 * i + d] += 2.0 * w * dx[d] / l2;
            }
            if sl {
                let r = r2.sqrt();
                let over = (r - prm.slide_cap).max(0.0);
                e_sum += prm.w_cap * over * over / l2;
                let f = 2.0 * prm.w_cap * over / r.max(1e-300) / l2;
                for d in 0..3 {
                    g[3 * i + d] += f * dx[d];
                }
            }
        }
        self.project(&mut g, nodes);
        (e_sum, Some(g))
    }

    // AI-FUNC-SUMMARY: Remove the normal component of sliding nodes' gradients and keep only the tangent component of line nodes'; returns nothing; side effects: mutates g.
    fn project(&self, g: &mut [f64], nodes: &[u32]) {
        for (i, &v) in nodes.iter().enumerate() {
            let v = v as usize;
            let gi = [g[3 * i], g[3 * i + 1], g[3 * i + 2]];
            if self.slide_id[v] >= 0 {
                let n = self.normals[v];
                let a = gi[0] * n[0] + gi[1] * n[1] + gi[2] * n[2];
                for d in 0..3 {
                    g[3 * i + d] = gi[d] - a * n[d];
                }
            }
            if self.line_id[v] >= 0 {
                let gi = [g[3 * i], g[3 * i + 1], g[3 * i + 2]];
                let t = self.tangents[v];
                let a = gi[0] * t[0] + gi[1] * t[1] + gi[2] * t[2];
                for d in 0..3 {
                    g[3 * i + d] = a * t[d];
                }
            }
        }
    }

    // AI-FUNC-SUMMARY: Whether every cell is positive; returns bool; side effects: none.
    fn vol_all_positive(&self, c: &[[u32; 4]]) -> bool {
        c.iter().all(|cell| volume(&pts(&self.x, cell)) > 0.0)
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Smooth the movable nodes of a cell set together (remesh_lab PatchSmoother.smooth).
    // Inputs: cells, max iterations, rounds, phase, optional patch stars.
    // Returns: None.
    // Side effects: Moves nodes in x.
    // Notes: Only nodes whose whole star is in the set move. Per round: untangle if needed, L-BFGS, then the hard cap of constrained nodes to slide_cap from the original and projection onto the original surfaces / lines. The exact phase is undone when it spreads badness.
    pub fn smooth(&mut self, c: &[[u32; 4]], max_iter: Option<usize>, rounds: Option<usize>, phase_mode: Phase, stars: Option<&[Vec<u32>]>) {
        let max_iter = max_iter.unwrap_or(self.prm.max_iter);
        let rounds = rounds.unwrap_or(self.prm.rounds);
        let mut nodes: Vec<u32> = c.iter().flatten().copied().collect();
        nodes.sort_unstable();
        nodes.dedup();
        nodes.retain(|&v| self.movable[v as usize]);
        if let Some(st) = stars {
            let mut cnt: HashMap<u32, usize> = HashMap::with_capacity(nodes.len());
            for cell in c {
                for &v in cell {
                    *cnt.entry(v).or_default() += 1;
                }
            }
            nodes.retain(|v| cnt.get(v).copied().unwrap_or(0) >= st[*v as usize].len());
        }
        if nodes.is_empty() {
            return;
        }
        for (i, &v) in nodes.iter().enumerate() {
            self.loc[v as usize] = i as u32;
        }
        let c: Vec<[u32; 4]> = c.iter().copied().filter(|cell| cell.iter().any(|&v| self.loc[v as usize] != u32::MAX)).collect();
        let mut lmin = f64::INFINITY;
        let mut lsum = 0.0;
        let mut lcnt = 0usize;
        for cell in &c {
            for e in &EDGES {
                let d = norm(&sub(&self.x[cell[e[0]] as usize], &self.x[cell[e[1]] as usize]));
                lmin = lmin.min(d);
                lsum += d;
                lcnt += 1;
            }
        }
        let l = lsum / lcnt as f64;
        let x0m: Vec<f64> = nodes.iter().flat_map(|&v| self.x[v as usize]).collect();
        let xstart = x0m.clone();
        let (mut nbad0, mut worst0) = (0usize, 0.0f64);
        if phase_mode == Phase::Exact {
            for cell in &c {
                let s = score(&exact(&pts(&self.x, cell)), &self.prm.lim);
                worst0 = worst0.max(s);
                if s > 1.0 {
                    nbad0 += 1;
                }
            }
        }
        let vols: Vec<f64> = c.iter().map(|cell| volume(&pts(&self.x, cell))).collect();
        let mut absv: Vec<f64> = vols.iter().map(|v| v.abs()).collect();
        absv.sort_by(|a, b| a.total_cmp(b));
        let med = if absv.is_empty() {
            0.0
        } else if absv.len() % 2 == 1 {
            absv[absv.len() / 2]
        } else {
            0.5 * (absv[absv.len() / 2 - 1] + absv[absv.len() / 2])
        };
        let vref: Vec<f64> = vols.iter().map(|&v| if v > 0.0 { 0.05 * v.abs() } else { 0.05 * med }).collect();
        let mut untangled = true;
        'rounds: for _ in 0..rounds {
            self.stats.rounds += 1;
            for phase in [Phase::Untangle, phase_mode] {
                if phase == Phase::Untangle && self.vol_all_positive(&c) {
                    continue;
                }
                self.lbfgs(&c, &nodes, &x0m, l, lmin, phase, &vref, max_iter);
                if phase == Phase::Untangle && !self.vol_all_positive(&c) {
                    untangled = false;
                    break 'rounds;
                }
            }
            let sl: Vec<u32> = nodes.iter().copied().filter(|&v| self.constrained(v as usize)).collect();
            if !sl.is_empty() {
                let mut over_n = Vec::new();
                let mut over_q = Vec::new();
                for &v in &sl {
                    let r = self.x_ref[v as usize];
                    let d = sub(&self.x[v as usize], &r);
                    let rr = norm(&d);
                    if rr > self.prm.slide_cap {
                        let f = self.prm.slide_cap / rr;
                        over_n.push(v);
                        over_q.push([r[0] + d[0] * f, r[1] + d[1] * f, r[2] + d[2] * f]);
                    }
                }
                if !over_n.is_empty() {
                    self.safe_set(&over_n, &over_q, &c);
                }
            }
            let mut moved_any = false;
            let mut by_surf: HashMap<i64, Vec<u32>> = HashMap::new();
            let mut by_line: HashMap<i64, Vec<u32>> = HashMap::new();
            for &v in &nodes {
                if self.slide_id[v as usize] >= 0 {
                    by_surf.entry(self.slide_id[v as usize]).or_default().push(v);
                }
                if self.line_id[v as usize] >= 0 {
                    by_line.entry(self.line_id[v as usize]).or_default().push(v);
                }
            }
            let mut ks: Vec<i64> = by_surf.keys().copied().collect();
            ks.sort_unstable();
            for k in ks {
                let sel = &by_surf[&k];
                if let Some(s) = self.surface(k) {
                    let q: Vec<[f64; 3]> = sel.iter().map(|&v| s.project(&self.x[v as usize]).0).collect();
                    if sel.iter().zip(&q).any(|(&v, qq)| (0..3).any(|d| (qq[d] - self.x[v as usize][d]).abs() > 1e-12)) {
                        moved_any = true;
                    }
                    let sel = sel.clone();
                    self.safe_set(&sel, &q, &c);
                }
            }
            let mut ks: Vec<i64> = by_line.keys().copied().collect();
            ks.sort_unstable();
            for k in ks {
                let sel = by_line[&k].clone();
                if let Some(s) = self.lines.get(&k) {
                    let q: Vec<[f64; 3]> = sel.iter().map(|&v| s.project(&self.x[v as usize]).0).collect();
                    if sel.iter().zip(&q).any(|(&v, qq)| (0..3).any(|d| (qq[d] - self.x[v as usize][d]).abs() > 1e-12)) {
                        moved_any = true;
                    }
                    self.safe_set(&sel, &q, &c);
                }
            }
            if !moved_any {
                break;
            }
        }
        let _ = untangled;
        if phase_mode == Phase::Exact {
            let (mut nbad1, mut worst1) = (0usize, 0.0f64);
            for cell in &c {
                let s = score(&exact(&pts(&self.x, cell)), &self.prm.lim);
                worst1 = worst1.max(s);
                if s > 1.0 {
                    nbad1 += 1;
                }
            }
            if nbad1 > nbad0 || worst1 > 2.0 * worst0 || (nbad1 == nbad0 && worst1 > worst0 * (1.0 + 1e-9)) {
                for (i, &v) in nodes.iter().enumerate() {
                    self.x[v as usize] = [xstart[3 * i], xstart[3 * i + 1], xstart[3 * i + 2]];
                }
            }
        }
        for &v in &nodes {
            self.loc[v as usize] = u32::MAX;
        }
    }

    // AI-FUNC-SUMMARY: Move nodes to targets unless a cell inverts, then bisect node by node checking each node's own cells; returns nothing; side effects: moves nodes in x.
    fn safe_set(&mut self, sel: &[u32], q: &[[f64; 3]], c: &[[u32; 4]]) {
        let p0: Vec<[f64; 3]> = sel.iter().map(|&v| self.x[v as usize]).collect();
        for (&v, qq) in sel.iter().zip(q) {
            self.x[v as usize] = *qq;
        }
        if self.vol_all_positive(c) {
            return;
        }
        for (&v, pp) in sel.iter().zip(&p0) {
            self.x[v as usize] = *pp;
        }
        let mut own: HashMap<u32, Vec<usize>> = sel.iter().map(|&v| (v, Vec::new())).collect();
        for (ci, cell) in c.iter().enumerate() {
            for &v in cell {
                if let Some(l) = own.get_mut(&v) {
                    l.push(ci);
                }
            }
        }
        for (i, &v) in sel.iter().enumerate() {
            let cells = &own[&v];
            let mut t = 1.0;
            let mut ok = false;
            for _ in 0..20 {
                self.x[v as usize] = [0, 1, 2].map(|d| p0[i][d] + t * (q[i][d] - p0[i][d]));
                if cells.iter().all(|&ci| volume(&pts(&self.x, &c[ci])) > 0.0) {
                    ok = true;
                    break;
                }
                t *= 0.5;
            }
            if !ok {
                self.x[v as usize] = p0[i];
            }
        }
    }

    // AI-FUNC-SUMMARY: L-BFGS (memory 10) with Armijo backtracking and a step cap of step_cap times the shortest edge; returns nothing; side effects: moves nodes in x.
    #[allow(clippy::too_many_arguments)]
    fn lbfgs(&mut self, c: &[[u32; 4]], nodes: &[u32], x0m: &[f64], l: f64, lmin: f64, phase: Phase, vref: &[f64], max_iter: usize) {
        let m = 10;
        let mut x: Vec<f64> = nodes.iter().flat_map(|&v| self.x[v as usize]).collect();
        let (mut f, g0) = self.fg(&x, c, nodes, x0m, l, phase, vref);
        let mut g = match g0 {
            Some(g) => g,
            None => {
                if phase != Phase::Untangle {
                    self.set(nodes, &x);
                    return;
                }
                vec![0.0; x.len()]
            }
        };
        let mut s_hist: Vec<Vec<f64>> = Vec::new();
        let mut y_hist: Vec<Vec<f64>> = Vec::new();
        let mut rho: Vec<f64> = Vec::new();
        let cap = self.prm.step_cap * lmin;
        let dotv = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(p, q)| p * q).sum::<f64>();
        for _ in 0..max_iter {
            self.stats.iterations += 1;
            let gn = dotv(&g, &g).sqrt();
            if gn < self.prm.gtol {
                break;
            }
            let mut q = g.clone();
            let mut alpha = Vec::with_capacity(s_hist.len());
            for j in (0..s_hist.len()).rev() {
                let a = rho[j] * dotv(&s_hist[j], &q);
                alpha.push(a);
                for (qq, yy) in q.iter_mut().zip(&y_hist[j]) {
                    *qq -= a * yy;
                }
            }
            if let (Some(s_), Some(y_)) = (s_hist.last(), y_hist.last()) {
                let gamma = dotv(s_, y_) / dotv(y_, y_);
                for qq in q.iter_mut() {
                    *qq *= gamma;
                }
            }
            for j in 0..s_hist.len() {
                let a = alpha[s_hist.len() - 1 - j];
                let b = rho[j] * dotv(&y_hist[j], &q);
                for (qq, ss) in q.iter_mut().zip(&s_hist[j]) {
                    *qq += ss * (a - b);
                }
            }
            self.project(&mut q, nodes);
            let mut d: Vec<f64> = q.iter().map(|v| -v).collect();
            let mut gd = dotv(&g, &d);
            if gd >= 0.0 {
                d = g.iter().map(|v| -v).collect();
                gd = -dotv(&g, &g);
            }
            let dmax = d.chunks_exact(3).map(|c| (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt()).fold(0.0, f64::max);
            let mut t = if dmax > 0.0 { (cap / dmax).min(1.0) } else { 0.0 };
            if s_hist.is_empty() {
                t = if dmax > 0.0 { t.min(0.1 * cap / dmax) } else { 0.0 };
            }
            let mut accepted: Option<(Vec<f64>, f64, Vec<f64>)> = None;
            for _ in 0..40 {
                let xn: Vec<f64> = x.iter().zip(&d).map(|(a, b)| a + t * b).collect();
                let (fnew, gnew) = self.fg(&xn, c, nodes, x0m, l, phase, vref);
                if fnew.is_finite() && fnew <= f + 1e-4 * t * gd {
                    accepted = Some((xn, fnew, gnew.unwrap()));
                    break;
                }
                t *= 0.5;
            }
            let Some((xn, fnew, gnew)) = accepted else {
                self.set(nodes, &x);
                return;
            };
            let s_: Vec<f64> = xn.iter().zip(&x).map(|(a, b)| a - b).collect();
            let y_: Vec<f64> = gnew.iter().zip(&g).map(|(a, b)| a - b).collect();
            let sy = dotv(&s_, &y_);
            if sy > 1e-16 {
                s_hist.push(s_);
                y_hist.push(y_);
                rho.push(1.0 / sy);
                if s_hist.len() > m {
                    s_hist.remove(0);
                    y_hist.remove(0);
                    rho.remove(0);
                }
            }
            let df = f - fnew;
            x = xn;
            f = fnew;
            g = gnew;
            if df < self.prm.ftol * f.abs().max(1.0) {
                break;
            }
        }
        self.set(nodes, &x);
    }

    // AI-FUNC-SUMMARY: Write flat positions into x; returns nothing; side effects: moves nodes in x.
    fn set(&mut self, nodes: &[u32], x: &[f64]) {
        for (i, &v) in nodes.iter().enumerate() {
            self.x[v as usize] = [x[3 * i], x[3 * i + 1], x[3 * i + 2]];
        }
    }

    // AI-FUNC-SUMMARY: Gauss-Seidel exact polish of every movable (or crease) node of the given bad cells, max_rounds rounds; returns the number of nodes moved; side effects: moves nodes in x.
    pub fn polish(&mut self, star_of: &dyn Fn(u32) -> Vec<[u32; 4]>, bad: &[[u32; 4]], max_rounds: usize, faces_of: &dyn Fn(u32) -> (Vec<[u32; 2]>, Vec<i64>)) -> usize {
        let prm = self.prm.clone();
        let mut moved = 0;
        for _ in 0..max_rounds {
            let mut changed = false;
            for cell in bad {
                for &nd in cell {
                    let ndu = nd as usize;
                    let crease = self.crease_pair[ndu] >= 0 && !self.frozen[ndu] && !self.movable[ndu];
                    if !(self.movable[ndu] || crease) {
                        continue;
                    }
                    if self.polish_node(nd, crease, &star_of(nd), faces_of, &prm) {
                        moved += 1;
                        changed = true;
                    }
                }
            }
            if !changed {
                break;
            }
        }
        moved
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Polish one node by Nelder-Mead on the p-norm of its star's exact scores (remesh_lab PatchSmoother.polish).
    // Inputs: node, crease flag, its cells, feature faces source, parameters.
    // Returns: Whether the node moved.
    // Side effects: Moves the node in x (restored when nothing better is found).
    // Notes: Starts: the node, the best of 16 seeded random trials, the star centroid. Accepted when the objective drops, the star's worst does not rise and no cell turns bad. Feature nodes stay projected, within the cap, and every facet within dev_tol of the original surface both ways.
    fn polish_node(&mut self, nd: u32, crease: bool, c: &[[u32; 4]], faces_of: &dyn Fn(u32) -> (Vec<[u32; 2]>, Vec<i64>), prm: &SmoothParams) -> bool {
        self.stats.polish_nodes += 1;
        let ndu = nd as usize;
        let x0 = self.x[ndu];
        let k = if crease { self.crease_pair[ndu] } else { self.slide_id[ndu] };
        let kl = self.line_id[ndu];
        let has_surf = self.surface(k).is_some();
        let has_line = kl >= 0 && self.lines.contains_key(&kl);
        let on_feature = has_surf || has_line;
        let mut groups: Vec<(usize, Vec<[u32; 2]>, Vec<u32>, Vec<[f64; 3]>)> = Vec::new();
        if on_feature {
            let (fa, fp) = faces_of(nd);
            let mut by: Vec<(usize, Vec<[u32; 2]>)> = Vec::new();
            for (f, p) in fa.iter().zip(&fp) {
                if *p < 0 || self.surface(*p).is_none() {
                    continue;
                }
                let p = *p as usize;
                match by.iter_mut().find(|(q, _)| *q == p) {
                    Some((_, l)) => l.push(*f),
                    None => by.push((p, vec![*f])),
                }
            }
            by.sort_by_key(|(p, _)| *p);
            let r = self.x_ref[ndu];
            for (p, f) in by {
                let mut nb: Vec<u32> = f.iter().flatten().copied().collect();
                nb.sort_unstable();
                nb.dedup();
                let mut q_ref = vec![r];
                for &b in &nb {
                    q_ref.push([0, 1, 2].map(|d| (r[d] + self.x_ref[b as usize][d]) / 2.0));
                }
                for fc in &f {
                    q_ref.push([0, 1, 2].map(|d| (r[d] + self.x_ref[fc[0] as usize][d] + self.x_ref[fc[1] as usize][d]) / 3.0));
                }
                groups.push((p, f, nb, q_ref));
            }
        }
        let tol = prm.dev_tol;
        let cap_nd = if crease { prm.polish_cap.min(prm.cone_cap) } else { prm.polish_cap };
        const BAD: (f64, usize) = (f64::INFINITY, 1 << 30);
        let mut evals = 0u64;
        let mut objective = |s: &mut Self, xv: &[f64]| -> (f64, (f64, usize)) {
            evals += 1;
            let mut pnt = [xv[0], xv[1], xv[2]];
            if has_line {
                pnt = s.lines[&kl].project(&pnt).0;
            } else if has_surf {
                pnt = s.surface(k).unwrap().project(&pnt).0;
            }
            s.x[ndu] = pnt;
            let ex: Vec<_> = c.iter().map(|cell| exact(&pts(&s.x, cell))).collect();
            let ninv = ex.iter().filter(|e| !(e.v > 0.0)).count();
            if ninv > 0 {
                return (1e7 + ninv as f64, BAD);
            }
            if on_feature {
                let r = norm(&sub(&s.x[ndu], &s.x_ref[ndu]));
                if r > cap_nd {
                    return (1e6 + r, BAD);
                }
                let xn = s.x[ndu];
                for (p, f, nb, q_ref) in &groups {
                    let surf = s.surface(*p as i64).unwrap();
                    let mut dev = 0.0f64;
                    for &b in nb {
                        let pt = [0, 1, 2].map(|d| (xn[d] + s.x[b as usize][d]) / 2.0);
                        dev = dev.max(surf.project(&pt).1);
                    }
                    for fc in f {
                        let pt = [0, 1, 2].map(|d| (xn[d] + s.x[fc[0] as usize][d] + s.x[fc[1] as usize][d]) / 3.0);
                        dev = dev.max(surf.project(&pt).1);
                    }
                    if dev > tol {
                        return (1e6 + dev, BAD);
                    }
                    let mut dd = 0.0f64;
                    for q in q_ref {
                        let mut best = f64::INFINITY;
                        for fc in f {
                            let cp = closest_on_triangle(q, &xn, &s.x[fc[0] as usize], &s.x[fc[1] as usize]);
                            best = best.min(norm(&sub(&cp, q)));
                        }
                        dd = dd.max(best);
                    }
                    if dd > tol {
                        return (1e6 + dd, BAD);
                    }
                }
            }
            let sc: Vec<f64> = ex.iter().map(|e| score(e, &s.prm.lim)).collect();
            let mx = sc.iter().copied().fold(0.0f64, f64::max);
            let val = mx * sc.iter().map(|v| (v / mx).powf(P_LEX)).sum::<f64>().powf(1.0 / P_LEX);
            (val, (mx, sc.iter().filter(|v| **v > 1.0).count()))
        };
        let (f0, (m0, nb0)) = objective(self, &x0);
        let mut best_x = x0;
        let mut best_f = f0;
        let mut lmin = f64::INFINITY;
        for cell in c {
            for e in &EDGES {
                lmin = lmin.min(norm(&sub(&self.x[cell[e[0]] as usize], &self.x[cell[e[1]] as usize])));
            }
        }
        let step = if on_feature { (0.25 * lmin).min(0.5 * prm.polish_cap) } else { 0.25 * lmin };
        let rad = if on_feature { prm.polish_cap } else { 2.0 * step };
        let mut rng = ChaCha8Rng::seed_from_u64(nd as u64);
        let mut tbest = (f64::INFINITY, x0);
        for _ in 0..16 {
            let t = [0, 1, 2].map(|d| x0[d] + rad * rng.gen_range(-1.0..1.0));
            let (ft, _) = objective(self, &t);
            if ft < tbest.0 {
                tbest = (ft, t);
            }
        }
        let mut cen = [0.0; 3];
        let mut un: Vec<u32> = c.iter().flatten().copied().collect();
        un.sort_unstable();
        un.dedup();
        for &v in &un {
            for d in 0..3 {
                cen[d] += self.x[v as usize][d] / un.len() as f64;
            }
        }
        let starts = [x0, tbest.1, cen];
        for (si, st) in starts.iter().enumerate() {
            if si == 2 && best_f < f0 - 1e-9 {
                break;
            }
            let mut sim = vec![st.to_vec()];
            for d in 0..3 {
                let mut y = st.to_vec();
                y[d] += step;
                sim.push(y);
            }
            let xr = nelder_mead_simplex(&mut |v: &[f64]| objective(self, v).0, sim, 1e-7, 1e-7, 300);
            let (fr, (mr, nbr)) = objective(self, &xr);
            if fr < best_f && mr <= m0 * (1.0 + 1e-9) && nbr <= nb0 {
                best_f = fr;
                best_x = [xr[0], xr[1], xr[2]];
            }
        }
        objective(self, &best_x);
        self.stats.polish_evaluations += evals;
        if best_f < f0 - 1e-9 {
            true
        } else {
            self.x[ndu] = x0;
            false
        }
    }
}

// AI-FUNC-SUMMARY: scipy's non-adaptive Nelder-Mead from a given initial simplex (xatol, fatol, maxiter); returns the best vertex; side effects: calls the objective.
pub fn nelder_mead_simplex(f: &mut dyn FnMut(&[f64]) -> f64, mut sim: Vec<Vec<f64>>, xatol: f64, fatol: f64, maxiter: usize) -> Vec<f64> {
    let n = sim.len() - 1;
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
    sim[0].clone()
}
