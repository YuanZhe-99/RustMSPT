use rand::seq::SliceRandom;
use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::{HashMap, HashSet};

use crate::geometry::tet_smooth::quality::{dot, volume, FACES, P4};

// AI-FUNC-SUMMARY:
// Purpose: Signed 6x volume determinant of tet (a, b, c, d): (b - a) . ((c - a) x (d - a)), positive when FACES are outward; returns f64; side effects: none.
#[inline]
pub fn orient3d(a: &[f64; 3], b: &[f64; 3], c: &[f64; 3], d: &[f64; 3]) -> f64 {
    let ba = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ca = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let da = [d[0] - a[0], d[1] - a[1], d[2] - a[2]];
    let cx = [
        ca[1] * da[2] - ca[2] * da[1],
        ca[2] * da[0] - ca[0] * da[2],
        ca[0] * da[1] - ca[1] * da[0],
    ];
    ba[0] * cx[0] + ba[1] * cx[1] + ba[2] * cx[2]
}

#[inline]
fn sort3(mut a: usize, mut b: usize, mut c: usize) -> [usize; 3] {
    if a > b {
        std::mem::swap(&mut a, &mut b);
    }
    if b > c {
        std::mem::swap(&mut b, &mut c);
    }
    if a > b {
        std::mem::swap(&mut a, &mut b);
    }
    [a, b, c]
}

#[inline]
fn sort2(a: usize, b: usize) -> [usize; 2] {
    if a < b {
        [a, b]
    } else {
        [b, a]
    }
}

#[inline]
fn circumsphere(a: &[f64; 3], b: &[f64; 3], c: &[f64; 3], d: &[f64; 3]) -> Option<([f64; 3], f64)> {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let w = [d[0] - a[0], d[1] - a[1], d[2] - a[2]];
    let c0 = [
        v[1] * w[2] - v[2] * w[1],
        v[2] * w[0] - v[0] * w[2],
        v[0] * w[1] - v[1] * w[0],
    ];
    let det = u[0] * c0[0] + u[1] * c0[1] + u[2] * c0[2];
    if det.abs() <= 1e-30 {
        return None;
    }
    let u2 = 0.5 * (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]);
    let v2 = 0.5 * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]);
    let w2 = 0.5 * (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]);
    let c1 = [
        w[1] * u[2] - w[2] * u[1],
        w[2] * u[0] - w[0] * u[2],
        w[0] * u[1] - w[1] * u[0],
    ];
    let c2 = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let inv = 1.0 / det;
    let rx = (u2 * c0[0] + v2 * c1[0] + w2 * c2[0]) * inv;
    let ry = (u2 * c0[1] + v2 * c1[1] + w2 * c2[1]) * inv;
    let rz = (u2 * c0[2] + v2 * c1[2] + w2 * c2[2]) * inv;
    let r2 = rx * rx + ry * ry + rz * rz;
    Some(([a[0] + rx, a[1] + ry, a[2] + rz], r2))
}

#[derive(Clone, Debug)]
struct BwTet {
    v: [usize; 4],
    nbr: [usize; 4], // usize::MAX = no neighbor
    cc: [f64; 3],
    r2: f64,
    alive: bool,
}

// AI-FUNC-SUMMARY:
// Purpose: Single Bowyer-Watson 3D Delaunay pass over `points`, returning `(tets, dropped_points)` where `dropped_points` counts vertices whose visibility cavity collapsed.
fn delaunay_3d_pass(points: &[[f64; 3]], orig_points: &[[f64; 3]], seed: u64) -> (Vec<[usize; 4]>, usize) {
    let n = points.len();
    if n < 4 {
        return (Vec::new(), 0);
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in points {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let ctr = [0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1]), 0.5 * (lo[2] + hi[2])];
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(hi[2] - lo[2]).max(1e-12);
    let r = 80.0 * span;

    // Super-tetrahedron enclosing all points cleanly
    let mut pts = Vec::with_capacity(n + 4);
    pts.extend_from_slice(points);
    let s0 = n;
    let s1 = n + 1;
    let s2 = n + 2;
    let s3 = n + 3;
    pts.push([ctr[0] - r, ctr[1] - r, ctr[2] - r]);
    pts.push([ctr[0] + 3.0 * r, ctr[1] - r, ctr[2] - r]);
    pts.push([ctr[0] - r, ctr[1] + 3.0 * r, ctr[2] - r]);
    pts.push([ctr[0] - r, ctr[1] - r, ctr[2] + 3.0 * r]);

    let (cc0, r2_0) = circumsphere(&pts[s0], &pts[s1], &pts[s2], &pts[s3]).unwrap();
    let mut tets = vec![BwTet {
        v: [s0, s1, s2, s3],
        nbr: [usize::MAX; 4],
        cc: cc0,
        r2: r2_0,
        alive: true,
    }];

    let mut order: Vec<usize> = (0..n).collect();
    let mut rng = ChaCha8Rng::seed_from_u64(seed);
    order.shuffle(&mut rng);

    let mut hint = 0usize;
    let mut bad_mark = vec![0usize; 4096];
    let mut stamp = 0usize;
    let mut dropped_points = 0usize;

    for &pid in &order {
        let p = pts[pid];

        // 1. Walk across faces from `hint` to locate containing tet
        if hint >= tets.len() || !tets[hint].alive {
            hint = tets.iter().rposition(|t| t.alive).unwrap_or(0);
        }
        let mut cur = hint;
        for _walk in 0..tets.len() {
            let mut moved = false;
            let tv = tets[cur].v;
            let mut worst_d = 0.0;
            let mut worst_k = usize::MAX;
            for k in 0..4 {
                let f = FACES[k];
                let o = orient3d(&pts[tv[f[0]]], &pts[tv[f[1]]], &pts[tv[f[2]]], &p);
                if o > worst_d {
                    let nb = tets[cur].nbr[k];
                    if nb != usize::MAX && tets[nb].alive {
                        worst_d = o;
                        worst_k = k;
                    }
                }
            }
            if worst_k != usize::MAX {
                cur = tets[cur].nbr[worst_k];
                moved = true;
            }
            if !moved {
                break;
            }
        }

        // Fallback linear scan if walk did not land inside circumsphere
        let dist2 = |cc: &[f64; 3]| -> f64 {
            let dx = p[0] - cc[0];
            let dy = p[1] - cc[1];
            let dz = p[2] - cc[2];
            dx * dx + dy * dy + dz * dz
        };
        if dist2(&tets[cur].cc) > tets[cur].r2 * (1.0 + 1e-10) {
            if let Some((idx, _)) = tets
                .iter()
                .enumerate()
                .rev()
                .find(|(_, t)| t.alive && dist2(&t.cc) <= t.r2 * (1.0 + 1e-10))
            {
                cur = idx;
            }
        }

        // 2. Flood cavity of tets whose circumsphere contains p
        stamp += 1;
        if bad_mark.len() < tets.len() + 64 {
            bad_mark.resize(tets.len() + 2048, 0);
        }
        let mut cavity = Vec::new();
        let mut stack = vec![cur];
        bad_mark[cur] = stamp;
        while let Some(c) = stack.pop() {
            cavity.push(c);
            for k in 0..4 {
                let nb = tets[c].nbr[k];
                if nb == usize::MAX || !tets[nb].alive || bad_mark[nb] == stamp {
                    continue;
                }
                let t = &tets[nb];
                if dist2(&t.cc) <= t.r2 * (1.0 + 1e-10) {
                    bad_mark[nb] = stamp;
                    stack.push(nb);
                }
            }
        }

        // 3. Visibility guard: star-shape cavity around p so all new tets have strictly positive volume
        loop {
            let mut dropped = false;
            let mut keep_cav = Vec::with_capacity(cavity.len());
            for &c in &cavity {
                let tv = tets[c].v;
                let mut ok_c = true;
                for k in 0..4 {
                    let nb = tets[c].nbr[k];
                    if nb != usize::MAX && bad_mark[nb] == stamp {
                        continue;
                    }
                    let f = FACES[k];
                    let a = pts[tv[f[0]]];
                    let b = pts[tv[f[1]]];
                    let cc = pts[tv[f[2]]];
                    let scale = {
                        let e1 = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                        let e2 = [cc[0] - a[0], cc[1] - a[1], cc[2] - a[2]];
                        let l = (e1[0] * e1[0] + e1[1] * e1[1] + e1[2] * e1[2])
                            .max(e2[0] * e2[0] + e2[1] * e2[1] + e2[2] * e2[2]);
                        l.powf(1.5).max(1e-30)
                    };
                    let vol6_new = -orient3d(&a, &b, &cc, &p);
                    if vol6_new <= 1e-13 * scale {
                        ok_c = false;
                        break;
                    }
                }
                if ok_c {
                    keep_cav.push(c);
                } else {
                    bad_mark[c] = 0;
                    dropped = true;
                }
            }
            cavity = keep_cav;
            if !dropped {
                break;
            }
        }

        if cavity.is_empty() {
            dropped_points += 1;
            continue;
        }

        // 4. Collect boundary faces of cavity, mark cavity tets dead, insert new star tets
        let mut bfaces: Vec<(usize, usize, [usize; 3])> = Vec::new();
        for &c in &cavity {
            let tv = tets[c].v;
            for k in 0..4 {
                let nb = tets[c].nbr[k];
                if nb != usize::MAX && bad_mark[nb] == stamp {
                    continue;
                }
                let f = FACES[k];
                let opp_k = if nb != usize::MAX {
                    tets[nb].nbr.iter().position(|&x| x == c).unwrap_or(usize::MAX)
                } else {
                    usize::MAX
                };
                bfaces.push((nb, opp_k, [tv[f[0]], tv[f[1]], tv[f[2]]]));
            }
        }
        for &c in &cavity {
            tets[c].alive = false;
        }

        let start_new = tets.len();
        let mut new_face_map: HashMap<[usize; 3], (usize, usize)> = HashMap::with_capacity(bfaces.len() * 3);
        for (idx_b, &(nb, opp_k, f)) in bfaces.iter().enumerate() {
            let nv = [f[0], f[2], f[1], pid];
            let (cc, r2) = circumsphere(&pts[nv[0]], &pts[nv[1]], &pts[nv[2]], &pts[nv[3]])
                .unwrap_or((p, 0.0));
            let tid = start_new + idx_b;
            let mut nbr = [usize::MAX; 4];
            nbr[3] = nb;
            if nb != usize::MAX && opp_k < 4 {
                tets[nb].nbr[opp_k] = tid;
            }
            tets.push(BwTet { v: nv, nbr, cc, r2, alive: true });
            for k in 0..3 {
                let fk = FACES[k];
                let key = sort3(nv[fk[0]], nv[fk[1]], nv[fk[2]]);
                if let Some((other_t, other_k)) = new_face_map.remove(&key) {
                    tets[tid].nbr[k] = other_t;
                    tets[other_t].nbr[other_k] = tid;
                } else {
                    new_face_map.insert(key, (tid, k));
                }
            }
        }
        hint = tets.len() - 1;
    }

    // Filter out super-tetrahedron vertices and orient by original un-jittered coordinates
    let mut out = Vec::new();
    for t in &tets {
        if !t.alive || t.v.iter().any(|&v| v >= n) {
            continue;
        }
        let mut v = t.v;
        let p4: P4 = [orig_points[v[0]], orig_points[v[1]], orig_points[v[2]], orig_points[v[3]]];
        if volume(&p4) < 0.0 {
            v.swap(0, 1);
        }
        out.push(v);
    }
    (out, dropped_points)
}

// AI-FUNC-SUMMARY:
// Purpose: Build an unconstrained 3D Delaunay tetrahedralization of `points` via Bowyer-Watson with seeded jitter fallback (`QJ`-equivalent) when coplanar faces cause dropped points.
// Inputs: `points` (&[[f64; 3]]), deterministic `seed`.
// Returns: Vec<[usize; 4]> of tetrahedra covering the convex hull of all input `points`.
// Side effects: None.
pub fn delaunay_3d(points: &[[f64; 3]], seed: u64) -> Vec<[usize; 4]> {
    let n = points.len();
    if n < 4 {
        return Vec::new();
    }
    let (mut best_tets, mut best_dropped) = delaunay_3d_pass(points, points, seed);
    if best_dropped == 0 {
        return best_tets;
    }
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in points {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let span = (hi[0] - lo[0]).max(hi[1] - lo[1]).max(hi[2] - lo[2]).max(1e-12);
    for (attempt, &rel) in [1e-9_f64, 1e-8_f64, 1e-7_f64].iter().enumerate() {
        let amp = rel * span;
        let mut rng = ChaCha8Rng::seed_from_u64(seed ^ 0x9E37_79B9_7F4A_7C15 ^ (attempt as u64));
        let mut work = Vec::with_capacity(n);
        for p in points {
            let mut u = [0.0_f64; 3];
            for uk in &mut u {
                let r = (rng.next_u64() as f64) / (u64::MAX as f64);
                *uk = (2.0 * r - 1.0) * amp;
            }
            work.push([p[0] + u[0], p[1] + u[1], p[2] + u[2]]);
        }
        let (tets, dropped) = delaunay_3d_pass(&work, points, seed.wrapping_add((attempt as u64) + 1));
        if dropped == 0 {
            return tets;
        }
        if dropped < best_dropped {
            best_dropped = dropped;
            best_tets = tets;
        }
    }
    best_tets
}

fn cells_on_segment(pts: &[[f64; 3]], tets: &[[usize; 4]], alive: &[bool], p0: &[f64; 3], p1: &[f64; 3]) -> Vec<usize> {
    let mut out = Vec::new();
    for (tid, t) in tets.iter().enumerate() {
        if !alive[tid] {
            continue;
        }
        let mut tlo = 0.0_f64;
        let mut thi = 1.0_f64;
        let mut ok = true;
        for i in 0..4 {
            let mut o3 = [0usize; 3];
            let mut m = 0;
            for j in 0..4 {
                if j != i {
                    o3[m] = t[j];
                    m += 1;
                }
            }
            let a = pts[o3[0]];
            let b = pts[o3[1]];
            let c = pts[o3[2]];
            let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let nrm = [
                ab[1] * ac[2] - ab[2] * ac[1],
                ab[2] * ac[0] - ab[0] * ac[2],
                ab[0] * ac[1] - ab[1] * ac[0],
            ];
            let vi = pts[t[i]];
            let so_raw = (vi[0] - a[0]) * nrm[0] + (vi[1] - a[1]) * nrm[1] + (vi[2] - a[2]) * nrm[2];
            let so = if so_raw.abs() > 0.0 { so_raw } else { 1e-300 };
            let s0 = -((p0[0] - a[0]) * nrm[0] + (p0[1] - a[1]) * nrm[1] + (p0[2] - a[2]) * nrm[2]) / so;
            let s1 = -((p1[0] - a[0]) * nrm[0] + (p1[1] - a[1]) * nrm[1] + (p1[2] - a[2]) * nrm[2]) / so;
            let ds = s1 - s0;
            if ds > 1e-14 {
                thi = thi.min(-s0 / ds);
            } else if ds < -1e-14 {
                tlo = tlo.max(-s0 / ds);
            } else if s0 >= -1e-12 {
                ok = false;
                break;
            }
        }
        if ok && (thi - tlo) > 1e-6 {
            out.push(tid);
        }
    }
    out
}

fn seg_crosses_tri(p0: &[f64; 3], p1: &[f64; 3], a: &[f64; 3], b: &[f64; 3], c: &[f64; 3], nrm: &[f64; 3]) -> bool {
    let s0 = (p0[0] - a[0]) * nrm[0] + (p0[1] - a[1]) * nrm[1] + (p0[2] - a[2]) * nrm[2];
    let s1 = (p1[0] - a[0]) * nrm[0] + (p1[1] - a[1]) * nrm[1] + (p1[2] - a[2]) * nrm[2];
    if s0 * s1 >= 0.0 {
        return false;
    }
    let u = s0 / (s0 - s1);
    let q = [
        p0[0] + u * (p1[0] - p0[0]),
        p0[1] + u * (p1[1] - p0[1]),
        p0[2] + u * (p1[2] - p0[2]),
    ];
    let pairs = [(a, b), (b, c), (c, a)];
    let mut signs = [0.0_f64; 3];
    for (k, (p, qv)) in pairs.iter().enumerate() {
        let e = [qv[0] - p[0], qv[1] - p[1], qv[2] - p[2]];
        let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        let cr = [
            e[1] * d[2] - e[2] * d[1],
            e[2] * d[0] - e[0] * d[2],
            e[0] * d[1] - e[1] * d[0],
        ];
        signs[k] = dot(&cr, nrm);
    }
    let scale = dot(nrm, nrm);
    signs.iter().all(|&s| s > 1e-12 * scale) || signs.iter().all(|&s| s < -1e-12 * scale)
}

fn cells_on_triangle(pts: &[[f64; 3]], tets: &[[usize; 4]], alive: &[bool], f: &[usize; 3]) -> Vec<usize> {
    let a = pts[f[0]];
    let b = pts[f[1]];
    let c = pts[f[2]];
    let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let nrm = [
        ab[1] * ac[2] - ab[2] * ac[1],
        ab[2] * ac[0] - ab[0] * ac[2],
        ab[0] * ac[1] - ab[1] * ac[0],
    ];
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in [&a, &b, &c] {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    let mut out = Vec::new();
    for (tid, t) in tets.iter().enumerate() {
        if !alive[tid] {
            continue;
        }
        let mut tlo = [f64::INFINITY; 3];
        let mut thi = [f64::NEG_INFINITY; 3];
        for &vi in t {
            for k in 0..3 {
                tlo[k] = tlo[k].min(pts[vi][k]);
                thi[k] = thi[k].max(pts[vi][k]);
            }
        }
        if tlo[0] > hi[0] + 1e-9 || thi[0] < lo[0] - 1e-9 || tlo[1] > hi[1] + 1e-9 || thi[1] < lo[1] - 1e-9 || tlo[2] > hi[2] + 1e-9 || thi[2] < lo[2] - 1e-9 {
            continue;
        }
        let mut hit = false;
        for i in 0..4 {
            for j in (i + 1)..4 {
                if seg_crosses_tri(&pts[t[i]], &pts[t[j]], &a, &b, &c, &nrm) {
                    hit = true;
                    break;
                }
            }
            if hit {
                break;
            }
        }
        if hit {
            out.push(tid);
        }
    }
    out
}

fn cells_round_crossed_edges(pts: &[[f64; 3]], tets: &[[usize; 4]], alive: &[bool], e: [usize; 2]) -> Vec<usize> {
    let (a, b) = (e[0], e[1]);
    let p0 = pts[a];
    let d0 = [pts[b][0] - p0[0], pts[b][1] - p0[1], pts[b][2] - p0[2]];
    let d00 = d0[0] * d0[0] + d0[1] * d0[1] + d0[2] * d0[2];
    let len0 = d00.sqrt();
    if len0 < 1e-18 {
        return Vec::new();
    }
    let mut cand = HashSet::new();
    for (tid, t) in tets.iter().enumerate() {
        if !alive[tid] || !t.contains(&a) {
            continue;
        }
        let mut o3 = [0usize; 3];
        let mut m = 0;
        for &v in t {
            if v != a {
                o3[m] = v;
                m += 1;
            }
        }
        for i in 0..3 {
            for j in (i + 1)..3 {
                cand.insert(sort2(o3[i], o3[j]));
            }
        }
    }
    let mut hit: Vec<[usize; 2]> = Vec::new();
    for ek in cand {
        let (u, v) = (ek[0], ek[1]);
        if u == b || v == b {
            continue;
        }
        let pu = pts[u];
        let pv = pts[v];
        let d1 = [pv[0] - pu[0], pv[1] - pu[1], pv[2] - pu[2]];
        let w = [pu[0] - p0[0], pu[1] - p0[1], pu[2] - p0[2]];
        let d01 = d0[0] * d1[0] + d0[1] * d1[1] + d0[2] * d1[2];
        let d11 = d1[0] * d1[0] + d1[1] * d1[1] + d1[2] * d1[2];
        let det = -d00 * d11 + d01 * d01;
        if det.abs() < 1e-18 * (d00 * d11).max(1e-30) {
            continue;
        }
        let b0 = d0[0] * w[0] + d0[1] * w[1] + d0[2] * w[2];
        let b1 = d1[0] * w[0] + d1[1] * w[1] + d1[2] * w[2];
        let s = (-b0 * d11 + d01 * b1) / det;
        let t = (d00 * b1 - d01 * b0) / det;
        if s > 1e-6 && s < 1.0 - 1e-6 && t > 1e-6 && t < 1.0 - 1e-6 {
            let dx = (p0[0] + s * d0[0]) - (pu[0] + t * d1[0]);
            let dy = (p0[1] + s * d0[1]) - (pu[1] + t * d1[1]);
            let dz = (p0[2] + s * d0[2]) - (pu[2] + t * d1[2]);
            if (dx * dx + dy * dy + dz * dz).sqrt() < 1e-6 * len0 {
                hit.push(ek);
            }
        }
    }
    if hit.is_empty() {
        return Vec::new();
    }
    let hit_set: HashSet<[usize; 2]> = hit.into_iter().collect();
    let mut out = Vec::new();
    for (tid, t) in tets.iter().enumerate() {
        if !alive[tid] {
            continue;
        }
        let mut matched = false;
        'outer: for i in 0..4 {
            for j in (i + 1)..4 {
                if hit_set.contains(&sort2(t[i], t[j])) {
                    matched = true;
                    break 'outer;
                }
            }
        }
        if matched {
            out.push(tid);
        }
    }
    out
}

// AI-FUNC-SUMMARY:
// Purpose: Recover missing constraint boundary faces in a 3D Delaunay tetrahedralization by local cavity reconing (preserving positive volumes and existing constraint faces/edges).
// Inputs: `pts`, initial Delaunay `tets`, `cons` (all constraint triangles sorted), `want` (missing constraint triangles).
// Returns: (updated Vec<[usize; 4]>, number of recovered faces).
// Side effects: None.
pub fn recover_faces(
    pts: &[[f64; 3]],
    tets_in: Vec<[usize; 4]>,
    cons: &HashSet<[usize; 3]>,
    want: &[[usize; 3]],
) -> (Vec<[usize; 4]>, usize) {
    let mut tets = tets_in;
    let mut alive = vec![true; tets.len()];
    let mut cons_e: HashSet<[usize; 2]> = HashSet::new();
    for f in cons {
        cons_e.insert(sort2(f[0], f[1]));
        cons_e.insert(sort2(f[1], f[2]));
        cons_e.insert(sort2(f[2], f[0]));
    }
    let mut ecnt: HashMap<[usize; 2], usize> = HashMap::new();
    let mut fcnt: HashMap<[usize; 3], usize> = HashMap::new();

    let count_tet = |t: &[usize; 4], sgn: isize, ecnt: &mut HashMap<[usize; 2], usize>, fcnt: &mut HashMap<[usize; 3], usize>| {
        for i in 0..4 {
            for j in (i + 1)..4 {
                let k = sort2(t[i], t[j]);
                let v = *ecnt.get(&k).unwrap_or(&0) as isize + sgn;
                if v <= 0 {
                    ecnt.remove(&k);
                } else {
                    ecnt.insert(k, v as usize);
                }
            }
        }
        for fi in FACES {
            let k = sort3(t[fi[0]], t[fi[1]], t[fi[2]]);
            let v = *fcnt.get(&k).unwrap_or(&0) as isize + sgn;
            if v <= 0 {
                fcnt.remove(&k);
            } else {
                fcnt.insert(k, v as usize);
            }
        }
    };

    for t in &tets {
        count_tet(t, 1, &mut ecnt, &mut fcnt);
    }

    let recone = |cav: &[usize], apexes: &[usize], tets: &[ [usize; 4] ]| -> Option<Vec<[usize; 4]>> {
        if cav.is_empty() {
            return None;
        }
        let mut cnt: HashMap<[usize; 3], Vec<(usize, usize)>> = HashMap::new();
        for &q in cav {
            let t = tets[q];
            for (k, fi) in FACES.iter().enumerate() {
                let key = sort3(t[fi[0]], t[fi[1]], t[fi[2]]);
                cnt.entry(key).or_default().push((q, t[k]));
            }
        }
        let mut bnd: Vec<([usize; 3], usize)> = Vec::new();
        let mut be: HashSet<[usize; 2]> = HashSet::new();
        for (g, v) in &cnt {
            if v.len() == 2 {
                if cons.contains(g) {
                    return None;
                }
            } else if v.len() == 1 {
                bnd.push((*g, v[0].1));
                be.insert(sort2(g[0], g[1]));
                be.insert(sort2(g[1], g[2]));
                be.insert(sort2(g[2], g[0]));
            }
        }
        for &q in cav {
            let t = tets[q];
            for i in 0..4 {
                for j in (i + 1)..4 {
                    let ek = sort2(t[i], t[j]);
                    if cons_e.contains(&ek) && !be.contains(&ek) {
                        return None;
                    }
                }
            }
        }
        let vp: f64 = cav
            .iter()
            .map(|&q| {
                let t = tets[q];
                volume(&[pts[t[0]], pts[t[1]], pts[t[2]], pts[t[3]]]).abs()
            })
            .sum();

        for &ap in apexes {
            let mut new_tets = Vec::new();
            let mut ok = true;
            for &(g, o) in &bnd {
                if g[0] == ap || g[1] == ap || g[2] == ap {
                    continue;
                }
                let a = pts[g[0]];
                let b = pts[g[1]];
                let c = pts[g[2]];
                let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
                let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
                let nrm = [
                    ab[1] * ac[2] - ab[2] * ac[1],
                    ab[2] * ac[0] - ab[0] * ac[2],
                    ab[0] * ac[1] - ab[1] * ac[0],
                ];
                let so = (pts[o][0] - a[0]) * nrm[0] + (pts[o][1] - a[1]) * nrm[1] + (pts[o][2] - a[2]) * nrm[2];
                let sa = (pts[ap][0] - a[0]) * nrm[0] + (pts[ap][1] - a[1]) * nrm[1] + (pts[ap][2] - a[2]) * nrm[2];
                let nlen = (nrm[0] * nrm[0] + nrm[1] * nrm[1] + nrm[2] * nrm[2]).sqrt();
                if so * sa <= 0.0 || sa.abs() < 1e-3 * nlen.powf(1.5) {
                    ok = false;
                    break;
                }
                let mut nt = [g[0], g[1], g[2], ap];
                if volume(&[pts[nt[0]], pts[nt[1]], pts[nt[2]], pts[nt[3]]]) < 0.0 {
                    nt.swap(0, 1);
                }
                new_tets.push(nt);
            }
            if ok && !new_tets.is_empty() {
                let vn: f64 = new_tets
                    .iter()
                    .map(|nt| volume(&[pts[nt[0]], pts[nt[1]], pts[nt[2]], pts[nt[3]]]).abs())
                    .sum();
                if (vn - vp).abs() < 1e-8 * vp.max(1e-30) {
                    return Some(new_tets);
                }
            }
        }
        None
    };

    let try_coplanar_swap = |e: [usize; 2],
                             tets: &mut Vec<[usize; 4]>,
                             alive: &mut Vec<bool>,
                             ecnt: &mut HashMap<[usize; 2], usize>,
                             fcnt: &mut HashMap<[usize; 3], usize>|
     -> bool {
        let (pa, pd) = (pts[e[0]], pts[e[1]]);
        let ad = [pd[0] - pa[0], pd[1] - pa[1], pd[2] - pa[2]];
        let lad2 = ad[0] * ad[0] + ad[1] * ad[1] + ad[2] * ad[2];
        // Find an existing non-constraint edge [b, c] crossing [e[0], e[1]] transversely in the same plane
        let mut crossing_bc: Option<[usize; 2]> = None;
        for &bc in ecnt.keys() {
            if cons_e.contains(&bc) || bc[0] == e[0] || bc[0] == e[1] || bc[1] == e[0] || bc[1] == e[1] {
                continue;
            }
            let (pb, pc) = (pts[bc[0]], pts[bc[1]]);
            // Coplanar check: |orient3d(a, b, d, c)| ~ 0
            let vol4 = orient3d(&pa, &pb, &pd, &pc).abs();
            let lbc = [pc[0] - pb[0], pc[1] - pb[1], pc[2] - pb[2]];
            let lbc2 = lbc[0] * lbc[0] + lbc[1] * lbc[1] + lbc[2] * lbc[2];
            let scale = (lad2 * lbc2).sqrt().powf(1.5).max(1e-30);
            if vol4 > 1e-8 * scale {
                continue;
            }
            // Closest approach between segment ad and segment bc
            let r = [pa[0] - pb[0], pa[1] - pb[1], pa[2] - pb[2]];
            let a11 = lad2;
            let a12 = -(ad[0] * lbc[0] + ad[1] * lbc[1] + ad[2] * lbc[2]);
            let a22 = lbc2;
            let b1 = -(ad[0] * r[0] + ad[1] * r[1] + ad[2] * r[2]);
            let b2 = lbc[0] * r[0] + lbc[1] * r[1] + lbc[2] * r[2];
            let det = a11 * a22 - a12 * a12;
            if det.abs() <= 1e-24 * scale {
                continue;
            }
            let s = (b1 * a22 - b2 * a12) / det;
            let t = (a11 * b2 - a12 * b1) / det;
            if s <= 0.01 || s >= 0.99 || t <= 0.01 || t >= 0.99 {
                continue;
            }
            let p_s = [pa[0] + s * ad[0], pa[1] + s * ad[1], pa[2] + s * ad[2]];
            let p_t = [pb[0] + t * lbc[0], pb[1] + t * lbc[1], pb[2] + t * lbc[2]];
            let d2 = (p_s[0] - p_t[0]).powi(2) + (p_s[1] - p_t[1]).powi(2) + (p_s[2] - p_t[2]).powi(2);
            if d2 <= 1e-12 * (lad2 + lbc2) {
                crossing_bc = Some(bc);
                break;
            }
        }
        let bc = match crossing_bc {
            Some(x) => x,
            None => return false,
        };

        // Iteratively reduce degree around [b, c] via valid 2->3 flips down to 2
        for _step in 0..16 {
            let fan: Vec<usize> = tets
                .iter()
                .enumerate()
                .filter_map(|(cid, t)| {
                    if alive[cid] && t.contains(&bc[0]) && t.contains(&bc[1]) {
                        Some(cid)
                    } else {
                        None
                    }
                })
                .collect();
            if fan.len() == 2 {
                let t0 = tets[fan[0]];
                let t1 = tets[fan[1]];
                let o0: Vec<usize> = t0.iter().copied().filter(|&v| v != bc[0] && v != bc[1]).collect();
                let o1: Vec<usize> = t1.iter().copied().filter(|&v| v != bc[0] && v != bc[1]).collect();
                let common: Vec<usize> = o0.iter().copied().filter(|v| o1.contains(v)).collect();
                if common.len() == 1 {
                    let o = common[0];
                    let v_a = *o0.iter().find(|&&v| v != o).unwrap();
                    let v_d = *o1.iter().find(|&&v| v != o).unwrap();
                    if sort2(v_a, v_d) == e && !cons.contains(&sort3(bc[0], bc[1], o)) {
                        let mut n0 = [e[0], e[1], bc[0], o];
                        let mut n1 = [e[0], e[1], bc[1], o];
                        let v0 = volume(&[pts[n0[0]], pts[n0[1]], pts[n0[2]], pts[n0[3]]]);
                        let v1 = volume(&[pts[n1[0]], pts[n1[1]], pts[n1[2]], pts[n1[3]]]);
                        if v0.abs() > 1e-15 && v1.abs() > 1e-15 {
                            if v0 < 0.0 {
                                n0.swap(0, 1);
                            }
                            if v1 < 0.0 {
                                n1.swap(0, 1);
                            }
                            for &q in &fan {
                                alive[q] = false;
                                count_tet(&tets[q], -1, ecnt, fcnt);
                            }
                            for nt in [n0, n1] {
                                count_tet(&nt, 1, ecnt, fcnt);
                                tets.push(nt);
                                alive.push(true);
                            }
                            return true;
                        }
                    }
                }
                return false;
            }
            if fan.len() < 3 {
                return false;
            }
            // Try 2->3 flip across any shared face (bc[0], bc[1], o_mid)
            let mut flipped = false;
            'outer: for i in 0..fan.len() {
                for j in (i + 1)..fan.len() {
                    let (q0, q1) = (fan[i], fan[j]);
                    let o0: Vec<usize> = tets[q0].iter().copied().filter(|&v| v != bc[0] && v != bc[1]).collect();
                    let o1: Vec<usize> = tets[q1].iter().copied().filter(|&v| v != bc[0] && v != bc[1]).collect();
                    let common: Vec<usize> = o0.iter().copied().filter(|v| o1.contains(v)).collect();
                    if common.len() != 1 {
                        continue;
                    }
                    let om = common[0];
                    if cons.contains(&sort3(bc[0], bc[1], om)) {
                        continue;
                    }
                    let op = *o0.iter().find(|&&v| v != om).unwrap();
                    let on = *o1.iter().find(|&&v| v != om).unwrap();
                    if op == on {
                        continue;
                    }
                    // 3 candidate tets: {bc[0], op, om, on}, {bc[1], op, om, on}, {bc[0], bc[1], op, on}
                    let mut cand = [
                        [bc[0], op, om, on],
                        [bc[1], op, om, on],
                        [bc[0], bc[1], op, on],
                    ];
                    let vold = volume(&[pts[tets[q0][0]], pts[tets[q0][1]], pts[tets[q0][2]], pts[tets[q0][3]]]).abs()
                        + volume(&[pts[tets[q1][0]], pts[tets[q1][1]], pts[tets[q1][2]], pts[tets[q1][3]]]).abs();
                    let mut vnew = 0.0;
                    let mut all_pos = true;
                    for nt in &mut cand {
                        let vv = volume(&[pts[nt[0]], pts[nt[1]], pts[nt[2]], pts[nt[3]]]);
                        if vv.abs() <= 1e-14 * vold.max(1e-30) {
                            all_pos = false;
                            break;
                        }
                        if vv < 0.0 {
                            nt.swap(0, 1);
                        }
                        vnew += vv.abs();
                    }
                    if all_pos && (vnew - vold).abs() <= 1e-8 * vold.max(1e-30) {
                        for q in [q0, q1] {
                            alive[q] = false;
                            count_tet(&tets[q], -1, ecnt, fcnt);
                        }
                        for nt in cand {
                            count_tet(&nt, 1, ecnt, fcnt);
                            tets.push(nt);
                            alive.push(true);
                        }
                        flipped = true;
                        break 'outer;
                    }
                }
            }
            if !flipped {
                return false;
            }
        }
        false
    };

    let mut kept = 0usize;
    for f in want {
        let fe = [sort2(f[0], f[1]), sort2(f[1], f[2]), sort2(f[2], f[0])];
        let mut ok = true;
        for e in fe {
            if ecnt.contains_key(&e) {
                continue;
            }
            let mut cav = cells_on_segment(pts, &tets, &alive, &pts[e[0]], &pts[e[1]]);
            if cav.is_empty() {
                cav = cells_round_crossed_edges(pts, &tets, &alive, e);
            }
            if let Some(new_t) = recone(&cav, &e, &tets) {
                for &q in &cav {
                    alive[q] = false;
                    count_tet(&tets[q], -1, &mut ecnt, &mut fcnt);
                }
                for nt in new_t {
                    count_tet(&nt, 1, &mut ecnt, &mut fcnt);
                    tets.push(nt);
                    alive.push(true);
                }
            } else if !try_coplanar_swap(e, &mut tets, &mut alive, &mut ecnt, &mut fcnt) {
                ok = false;
                break;
            }
        }
        if !ok {
            continue;
        }
        if fcnt.contains_key(f) {
            kept += 1;
            continue;
        }
        let cav = cells_on_triangle(pts, &tets, &alive, f);
        if let Some(new_t) = recone(&cav, f, &tets) {
            for &q in &cav {
                alive[q] = false;
                count_tet(&tets[q], -1, &mut ecnt, &mut fcnt);
            }
            for nt in new_t {
                count_tet(&nt, 1, &mut ecnt, &mut fcnt);
                tets.push(nt);
                alive.push(true);
            }
            kept += 1;
        }
    }

    let final_tets: Vec<[usize; 4]> = tets
        .into_iter()
        .zip(alive.into_iter())
        .filter_map(|(t, al)| if al { Some(t) } else { None })
        .collect();
    (final_tets, kept)
}

// AI-FUNC-SUMMARY:
// Purpose: Solid-angle winding number of closed surface triangles `F` around query point `p` (positive ~ +1 inside outward-wound surface).
// Inputs: points `pts`, oriented closed faces `F`, query `p`.
// Returns: f64 winding number.
// Side effects: None.
pub fn winding_point(pts: &[[f64; 3]], faces: &[[usize; 3]], p: &[f64; 3]) -> f64 {
    let mut sum = 0.0_f64;
    for f in faces {
        let a = [pts[f[0]][0] - p[0], pts[f[0]][1] - p[1], pts[f[0]][2] - p[2]];
        let b = [pts[f[1]][0] - p[0], pts[f[1]][1] - p[1], pts[f[1]][2] - p[2]];
        let c = [pts[f[2]][0] - p[0], pts[f[2]][1] - p[1], pts[f[2]][2] - p[2]];
        let la = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
        let lb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
        let lc = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
        let cr_bc = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        let num = a[0] * cr_bc[0] + a[1] * cr_bc[1] + a[2] * cr_bc[2];
        let ab = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let bc = b[0] * c[0] + b[1] * c[1] + b[2] * c[2];
        let ca = c[0] * a[0] + c[1] * a[1] + c[2] * a[2];
        let den = la * lb * lc + ab * lc + bc * la + ca * lb;
        sum += 2.0 * num.atan2(den);
    }
    sum / (4.0 * std::f64::consts::PI)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_delaunay_cube_and_recover() {
        let pts = vec![
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [1.0, 1.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [0.0, 1.0, 1.0],
            [0.5, 0.5, 0.5],
        ];
        let tets = delaunay_3d(&pts, 42);
        assert!(!tets.is_empty());
        let mut total_v = 0.0;
        for t in &tets {
            let v = volume(&[pts[t[0]], pts[t[1]], pts[t[2]], pts[t[3]]]);
            assert!(v > 0.0, "non-positive tet {t:?}: {v}");
            total_v += v;
        }
        assert!((total_v - 1.0).abs() < 1e-10, "cube vol mismatch: {total_v}");
    }

    #[test]
    fn test_delaunay_coplanar_grid_no_dropped_points() {
        let mut pts = Vec::new();
        for ix in 0..=2 {
            for iy in 0..=2 {
                for iz in 0..=2 {
                    if ix == 1 && iy == 1 && iz == 1 {
                        continue;
                    }
                    pts.push([ix as f64 * 0.5, iy as f64 * 0.5, iz as f64 * 0.5]);
                }
            }
        }
        let tets = delaunay_3d(&pts, 7);
        assert!(!tets.is_empty());
        let mut used = HashSet::new();
        for t in &tets {
            used.extend(*t);
        }
        assert_eq!(used.len(), pts.len(), "some coplanar grid points were dropped");
    }
}
