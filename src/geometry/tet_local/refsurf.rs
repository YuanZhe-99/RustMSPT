// Reference surface of the local repair (tet-repair mode: local, v2): the input mesh's material interfaces and free
// faces, each triangle carried with its corner normals, so that a point is put on a small smooth patch through the
// input nodes (a cubic "PN" triangle: one triangle plus the normals of its three corners, nothing wider).
// Interface and free-wall nodes of the repair only ever sit on this surface; it is built once from the input and never
// from an intermediate state, so repeated rounds cannot drift.

use crate::geometry::closest::closest_on_triangle;
use crate::geometry::tet_smooth::quality::{cross, dot, norm, sub};
use rayon::prelude::*;

// Region label of "no cell" (the other side of a free face).
pub const VOID: i64 = i64::MIN;

// AI-FUNC-SUMMARY: One reference triangle: corners (input positions, oriented out of the non-matrix cell / out of the mesh), corner normals, whether each corner normal may bend the patch, its own unit normal, free-face flag and input node numbers; carries no behaviour.
#[derive(Clone, Debug)]
pub struct RefTri {
    pub p: [[f64; 3]; 3],
    pub n: [[f64; 3]; 3],
    pub smooth: [bool; 3],
    pub fnorm: [f64; 3],
    pub free: bool,
    // unit normal into the matrix (matrix interface: fnorm; free face of a matrix cell: -fnorm; free face of another cell or a seam: zero)
    pub into: [f64; 3],
    // largest distance of the smooth patch from the flat triangle
    pub cap: f64,
    pub id: [u32; 3],
}

// AI-FUNC-SUMMARY: Barycentric coordinates of a point of the triangle's plane (clamped to the triangle and renormalised); returns [f64; 3]; side effects: none.
fn bary(c: &[f64; 3], t: &[[f64; 3]; 3]) -> [f64; 3] {
    let v0 = sub(&t[1], &t[0]);
    let v1 = sub(&t[2], &t[0]);
    let v2 = sub(c, &t[0]);
    let (d00, d01, d11, d20, d21) = (dot(&v0, &v0), dot(&v0, &v1), dot(&v1, &v1), dot(&v2, &v0), dot(&v2, &v1));
    let den = d00 * d11 - d01 * d01;
    if den.abs() < 1e-300 {
        return [1.0, 0.0, 0.0];
    }
    let v = ((d11 * d20 - d01 * d21) / den).clamp(0.0, 1.0);
    let w = ((d00 * d21 - d01 * d20) / den).clamp(0.0, 1.0);
    let u = (1.0 - v - w).clamp(0.0, 1.0);
    let s = u + v + w;
    [u / s, v / s, w / s]
}

impl RefTri {
    // AI-FUNC-SUMMARY:
    // Purpose: Point of the smooth patch over this triangle at barycentric coordinates b (cubic PN triangle).
    // Inputs: barycentric coordinates (sum 1).
    // Returns: the point; a corner maps to itself, an edge's curve depends on that edge's two ends only (so neighbours agree along it).
    // Side effects: None.
    // Notes: The tangent control point at corner i towards j is (2 Pi + Pj - w Ni) / 3 with w = (Pj - Pi) . Ni; it stays on the chord
    //   when corner i is not smooth (a crease or a corner of the surface) or |w| > 0.5 |Pj - Pi| (normal more than 30 deg off).
    pub fn lift(&self, b: &[f64; 3]) -> [f64; 3] {
        let ctrl = |i: usize, j: usize| -> [f64; 3] {
            let e = sub(&self.p[j], &self.p[i]);
            let mut w = dot(&e, &self.n[i]);
            if !self.smooth[i] || w.abs() > 0.5 * norm(&e) {
                w = 0.0;
            }
            [
                (2.0 * self.p[i][0] + self.p[j][0] - w * self.n[i][0]) / 3.0,
                (2.0 * self.p[i][1] + self.p[j][1] - w * self.n[i][1]) / 3.0,
                (2.0 * self.p[i][2] + self.p[j][2] - w * self.n[i][2]) / 3.0,
            ]
        };
        let (b210, b120, b021, b012, b102, b201) = (ctrl(0, 1), ctrl(1, 0), ctrl(1, 2), ctrl(2, 1), ctrl(2, 0), ctrl(0, 2));
        let (u, v, w) = (b[0], b[1], b[2]);
        let mut out = [0.0; 3];
        for d in 0..3 {
            let e = (b210[d] + b120[d] + b021[d] + b012[d] + b102[d] + b201[d]) / 6.0;
            let c = (self.p[0][d] + self.p[1][d] + self.p[2][d]) / 3.0;
            let b111 = e + 0.5 * (e - c);
            out[d] = self.p[0][d] * u * u * u
                + self.p[1][d] * v * v * v
                + self.p[2][d] * w * w * w
                + 3.0 * (b210[d] * u * u * v + b120[d] * u * v * v + b201[d] * u * u * w + b021[d] * v * v * w + b102[d] * u * w * w + b012[d] * v * w * w)
                + 6.0 * b111 * u * v * w;
        }
        // the patch may leave the flat triangle by `cap` at most (a rough surface gives corner normals that would bulge it far more)
        let flat = [
            self.p[0][0] * u + self.p[1][0] * v + self.p[2][0] * w,
            self.p[0][1] * u + self.p[1][1] * v + self.p[2][1] * w,
            self.p[0][2] * u + self.p[1][2] * v + self.p[2][2] * w,
        ];
        let off = sub(&out, &flat);
        let l = norm(&off);
        if l > self.cap {
            let f = self.cap / l;
            out = [flat[0] + f * off[0], flat[1] + f * off[1], flat[2] + f * off[2]];
        }
        out
    }
}

// AI-FUNC-SUMMARY: Reference triangles with their boxes, for projections onto the smooth surface and distance queries; carries no behaviour.
#[derive(Clone, Debug, Default)]
pub struct RefSurface {
    pub tris: Vec<RefTri>,
    lo: Vec<[f64; 3]>,
    hi: Vec<[f64; 3]>,
    // input positions of the free-face fold nodes (set_folds; empty: no fold guard)
    pub fold_pts: Vec<[f64; 3]>,
}

// AI-FUNC-SUMMARY: Box of three points; returns (lo, hi); side effects: none.
fn tri_box(t: &[[f64; 3]; 3]) -> ([f64; 3], [f64; 3]) {
    let (mut a, mut b) = (t[0], t[0]);
    for p in &t[1..] {
        for d in 0..3 {
            a[d] = a[d].min(p[d]);
            b[d] = b[d].max(p[d]);
        }
    }
    (a, b)
}

impl RefSurface {
    // AI-FUNC-SUMMARY: Wrap triangles and compute their boxes; returns RefSurface; side effects: none.
    pub fn new(tris: Vec<RefTri>) -> Self {
        let (lo, hi) = tris.iter().map(|t| tri_box(&t.p)).unzip();
        RefSurface { tris, lo, hi, fold_pts: Vec::new() }
    }

    // AI-FUNC-SUMMARY: Remember the positions of the flagged free-face nodes as fold points (each once, in node order); returns nothing; side effects: replaces fold_pts.
    pub fn set_folds(&mut self, fold: &[bool]) {
        let mut v: Vec<(u32, [f64; 3])> = self.tris.iter().filter(|t| t.free).flat_map(|t| (0..3).map(move |i| (t.id[i], t.p[i]))).filter(|e| fold[e.0 as usize]).collect();
        v.sort_unstable_by_key(|e| e.0);
        v.dedup_by_key(|e| e.0);
        self.fold_pts = v.into_iter().map(|e| e.1).collect();
    }

    // AI-FUNC-SUMMARY: Whether a fold point lies in the box [lo, hi]; returns bool; side effects: none.
    pub fn fold_in(&self, lo: &[f64; 3], hi: &[f64; 3]) -> bool {
        self.fold_pts.iter().any(|p| (0..3).all(|d| p[d] >= lo[d] && p[d] <= hi[d]))
    }

    // AI-FUNC-SUMMARY: Number of reference triangles; returns usize; side effects: none.
    pub fn len(&self) -> usize {
        self.tris.len()
    }

    // AI-FUNC-SUMMARY: Whether there is no reference triangle; returns bool; side effects: none.
    pub fn is_empty(&self) -> bool {
        self.tris.is_empty()
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Build the reference surface of a mesh: faces between a matrix cell and a cell of another region (oriented into the matrix)
    //   and faces of one cell only (oriented out of the mesh), with area-weighted corner normals per kind.
    // Inputs: positions, cells, region per cell, the matrix label, the feature angle (deg), the largest distance of the smooth patch from a flat triangle (interface, free face).
    // Returns: (surface, per node: on a free face).
    // Side effects: None. Deterministic (faces in sorted order).
    // Notes: A corner is smooth when every reference triangle of its kind at that node is within the feature angle of the node's normal.
    //   Faces between two non-matrix regions (a seam) are interface triangles too (v3), oriented out of the region with the smaller label;
    //   they have no into-matrix normal, so they take no part in the film thickness.
    pub fn build(x: &[[f64; 3]], t: &[[u32; 4]], reg: &[i64], matrix: i64, feature_deg: f64, cap: f64, cap_free: f64) -> (RefSurface, Vec<bool>) {
        // (sorted face, cell, opposite node)
        let mut f: Vec<([u32; 3], u32, u32)> = Vec::with_capacity(t.len() * 4);
        for (i, c) in t.iter().enumerate() {
            for k in 0..4 {
                let mut g = [c[(k + 1) % 4], c[(k + 2) % 4], c[(k + 3) % 4]];
                g.sort_unstable();
                f.push((g, i as u32, c[k]));
            }
        }
        f.par_sort_unstable();
        // (oriented face, free, free: the cell on the inner side is matrix / interface: the face is a seam between two non-matrix regions)
        let mut raw: Vec<([u32; 3], bool, bool)> = Vec::new();
        let mut on_free = vec![false; x.len()];
        let orient = |g: [u32; 3], opp: u32| -> [u32; 3] {
            let (a, b, c) = (x[g[0] as usize], x[g[1] as usize], x[g[2] as usize]);
            let n = cross(&sub(&b, &a), &sub(&c, &a));
            if dot(&n, &sub(&x[opp as usize], &a)) > 0.0 { [g[0], g[2], g[1]] } else { g }
        };
        let mut k = 0;
        while k < f.len() {
            let mut e = k;
            while e < f.len() && f[e].0 == f[k].0 {
                e += 1;
            }
            if e - k == 1 {
                raw.push((orient(f[k].0, f[k].2), true, reg[f[k].1 as usize] == matrix));
                for &n in &f[k].0 {
                    on_free[n as usize] = true;
                }
            } else if e - k == 2 {
                let (ra, rb) = (reg[f[k].1 as usize], reg[f[k + 1].1 as usize]);
                if ra != rb {
                    // out of the non-matrix cell; a seam (two non-matrix regions): out of the cell with the smaller label
                    let s = if ra == matrix || (rb != matrix && rb < ra) { k + 1 } else { k };
                    raw.push((orient(f[s].0, f[s].2), false, ra != matrix && rb != matrix));
                }
            }
            k = e;
        }
        // corner normals per kind: 0 matrix interface, 1 free face, 2 seam (a wall's normals are not bent by a seam that meets it)
        let kind = |free: bool, flag: bool| if free { 1 } else if flag { 2 } else { 0 };
        let mut nrm = [vec![[0.0f64; 3]; x.len()], vec![[0.0f64; 3]; x.len()], vec![[0.0f64; 3]; x.len()]];
        let fn_of = |g: &[u32; 3]| cross(&sub(&x[g[1] as usize], &x[g[0] as usize]), &sub(&x[g[2] as usize], &x[g[0] as usize]));
        for (g, free, flag) in &raw {
            let n = fn_of(g);
            for &v in g {
                for d in 0..3 {
                    nrm[kind(*free, *flag)][v as usize][d] += n[d];
                }
            }
        }
        for a in nrm.iter_mut() {
            for n in a.iter_mut() {
                let l = norm(n);
                if l > 0.0 {
                    *n = [n[0] / l, n[1] / l, n[2] / l];
                }
            }
        }
        let cosf = feature_deg.to_radians().cos();
        let mut smooth = [vec![true; x.len()], vec![true; x.len()], vec![true; x.len()]];
        let unit = |n: [f64; 3]| {
            let l = norm(&n);
            if l > 0.0 { [n[0] / l, n[1] / l, n[2] / l] } else { n }
        };
        for (g, free, flag) in &raw {
            let n = unit(fn_of(g));
            for &v in g {
                if dot(&n, &nrm[kind(*free, *flag)][v as usize]) < cosf {
                    smooth[kind(*free, *flag)][v as usize] = false;
                }
            }
        }
        let tris = raw
            .iter()
            .map(|(g, free, inner_matrix)| {
                let k = kind(*free, *inner_matrix);
                let fnorm = unit(fn_of(g));
                RefTri {
                    into: if !*free { if *inner_matrix { [0.0; 3] } else { fnorm } } else if *inner_matrix { [-fnorm[0], -fnorm[1], -fnorm[2]] } else { [0.0; 3] },
                    cap: if *free { cap_free } else { cap },
                    p: [x[g[0] as usize], x[g[1] as usize], x[g[2] as usize]],
                    n: [nrm[k][g[0] as usize], nrm[k][g[1] as usize], nrm[k][g[2] as usize]],
                    smooth: [smooth[k][g[0] as usize], smooth[k][g[1] as usize], smooth[k][g[2] as usize]],
                    fnorm,
                    free: *free,
                    id: *g,
                }
            })
            .collect();
        (RefSurface::new(tris), on_free)
    }

    // AI-FUNC-SUMMARY: The triangles whose box meets the box [lo, hi]; returns RefSurface; side effects: none.
    pub fn subset(&self, lo: &[f64; 3], hi: &[f64; 3]) -> RefSurface {
        let keep: Vec<RefTri> = (0..self.tris.len())
            .filter(|&k| (0..3).all(|d| self.hi[k][d] >= lo[d] && self.lo[k][d] <= hi[d]))
            .map(|k| self.tris[k].clone())
            .collect();
        let mut s = RefSurface::new(keep);
        s.fold_pts = self.fold_pts.iter().filter(|p| (0..3).all(|d| p[d] >= lo[d] && p[d] <= hi[d])).copied().collect();
        s
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Put a point on the smooth reference surface: the nearest reference triangle of the wanted kind (free or interface) whose
    //   normal is not turned away from `hint`, then the smooth patch at the nearest point's barycentric coordinates.
    // Inputs: the point, the kind, an optional unit normal (triangles with fnorm . hint < -0.2 are skipped: the far side of a film or fold).
    // Returns: Some((point on the surface, its distance to p, distance of p to the flat triangle)), None without a candidate.
    // Side effects: None. The first triangle wins a tie.
    pub fn project(&self, p: &[f64; 3], free: bool, hint: Option<&[f64; 3]>) -> Option<([f64; 3], f64, f64)> {
        let mut best = f64::INFINITY;
        let mut at: Option<(usize, [f64; 3])> = None;
        for (k, t) in self.tris.iter().enumerate() {
            if t.free != free {
                continue;
            }
            let mut b2 = 0.0;
            for (d, c) in p.iter().enumerate() {
                let g = (self.lo[k][d] - c).max(0.0).max(c - self.hi[k][d]);
                b2 += g * g;
            }
            if b2 >= best {
                continue;
            }
            if let Some(h) = hint {
                if dot(&t.fnorm, h) < -0.2 {
                    continue;
                }
            }
            let c = closest_on_triangle(p, &t.p[0], &t.p[1], &t.p[2]);
            let e = sub(p, &c);
            let d2 = dot(&e, &e);
            if d2 < best {
                best = d2;
                at = Some((k, c));
            }
        }
        at.map(|(k, c)| {
            let t = &self.tris[k];
            let q = t.lift(&bary(&c, &t.p));
            (q, norm(&sub(p, &q)), best.sqrt())
        })
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Thickness of the matrix at every reference node: its distance to the nearest reference triangle that faces it across the matrix.
    // Inputs: number of nodes, how far to look.
    // Returns: per node the thickness (inf when no facing triangle within `reach`, or the node is not on the surface).
    // Side effects: None. Deterministic (parallel over nodes, each independent).
    // Notes: A triangle b faces node a when their into-matrix normals oppose (dot < -0.5) and b lies ahead of a along a's into-matrix normal.
    // AI-FUNC-SUMMARY: Per node whether it lies on a fold of the free surface: an end of an edge whose two free reference triangles' normals differ by more than fold_deg (a notch or a ridge); all false for fold_deg <= 0; returns Vec<bool>; side effects: none.
    pub fn fold_nodes(&self, n_nodes: usize, fold_deg: f64) -> Vec<bool> {
        let mut fold = vec![false; n_nodes];
        if !(fold_deg > 0.0) {
            return fold;
        }
        let mut e: Vec<([u32; 2], u32)> = Vec::new();
        for (i, t) in self.tris.iter().enumerate() {
            if t.free {
                for k in 0..3 {
                    let (a, b) = (t.id[k], t.id[(k + 1) % 3]);
                    e.push(([a.min(b), a.max(b)], i as u32));
                }
            }
        }
        e.sort_unstable();
        let cosf = fold_deg.to_radians().cos();
        for w in e.windows(2) {
            if w[0].0 == w[1].0 && dot(&self.tris[w[0].1 as usize].fnorm, &self.tris[w[1].1 as usize].fnorm) < cosf {
                fold[w[0].0[0] as usize] = true;
                fold[w[0].0[1] as usize] = true;
            }
        }
        fold
    }

    pub fn node_gaps(&self, n_nodes: usize, reach: f64) -> Vec<f64> {
        let mut m = vec![[0.0f64; 3]; n_nodes];
        let mut pos = vec![[0.0f64; 3]; n_nodes];
        let mut on = vec![false; n_nodes];
        for t in &self.tris {
            for (i, &v) in t.id.iter().enumerate() {
                on[v as usize] = true;
                pos[v as usize] = t.p[i];
                for d in 0..3 {
                    m[v as usize][d] += t.into[d];
                }
            }
        }
        (0..n_nodes)
            .into_par_iter()
            .map(|v| {
                let l = norm(&m[v]);
                if !on[v] || l < 1e-9 {
                    return f64::INFINITY;
                }
                let mv = [m[v][0] / l, m[v][1] / l, m[v][2] / l];
                let p = pos[v];
                let mut best = reach;
                for (k, t) in self.tris.iter().enumerate() {
                    let mut b2 = 0.0;
                    for (d, c) in p.iter().enumerate() {
                        let g = (self.lo[k][d] - c).max(0.0).max(c - self.hi[k][d]);
                        b2 += g * g;
                    }
                    if b2 >= best * best || dot(&t.into, &mv) >= -0.5 {
                        continue;
                    }
                    let c = closest_on_triangle(&p, &t.p[0], &t.p[1], &t.p[2]);
                    let e = sub(&c, &p);
                    let dist = norm(&e);
                    if dist < best && dot(&e, &mv) > 0.0 {
                        best = dist;
                    }
                }
                if best < reach { best } else { f64::INFINITY }
            })
            .collect()
    }

    // AI-FUNC-SUMMARY: Input positions of the reference nodes of one kind inside the box [lo, hi], each once (by node number, ascending); returns Vec<[f64; 3]>; side effects: none.
    pub fn nodes_in(&self, free: bool, lo: &[f64; 3], hi: &[f64; 3]) -> Vec<[f64; 3]> {
        let mut v: Vec<(u32, [f64; 3])> = Vec::new();
        for t in &self.tris {
            if t.free != free {
                continue;
            }
            for (i, p) in t.p.iter().enumerate() {
                if (0..3).all(|d| p[d] >= lo[d] && p[d] <= hi[d]) {
                    v.push((t.id[i], *p));
                }
            }
        }
        v.sort_unstable_by_key(|e| e.0);
        v.dedup_by_key(|e| e.0);
        v.into_iter().map(|e| e.1).collect()
    }
}
