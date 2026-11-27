pub mod delaunay;

use crate::error::{Result, RustMsptError};
use crate::geometry::closest::{Kind, PrimBvh, Primitives};
use crate::geometry::tet_smooth::quality::{exact, volume, FACES, P4};
use delaunay::{delaunay_3d, recover_faces, winding_point};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::{HashMap, HashSet, VecDeque};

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
fn sub3(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn cross3(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn dot3(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn norm3(a: &[f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

// AI-FUNC-SUMMARY:
// Purpose: Signed enclosed volume of a closed triangle surface; flips face orientation outward so enclosed volume > 0; returns (oriented_faces, abs_volume, n_components).
fn orient_closed_surface(pts: &[[f64; 3]], faces: &[[usize; 3]]) -> Result<(Vec<[usize; 3]>, f64, usize)> {
    let mut f_out: Vec<[usize; 3]> = faces.to_vec();
    let mut e2f: HashMap<[usize; 2], Vec<usize>> = HashMap::with_capacity(faces.len() * 2);
    for (qi, f) in f_out.iter().enumerate() {
        for i in 0..3 {
            e2f.entry(sort2(f[i], f[(i + 1) % 3])).or_default().push(qi);
        }
    }
    let bad = e2f.values().filter(|v| v.len() != 2).count();
    if bad > 0 {
        return Err(RustMsptError::InvalidConfig(format!(
            "surface not closed/manifold: {bad} edges not in 2 faces"
        )));
    }
    let mut done = vec![false; f_out.len()];
    let mut comps = 0usize;
    for s in 0..f_out.len() {
        if done[s] {
            continue;
        }
        comps += 1;
        done[s] = true;
        let mut st = vec![s];
        while let Some(q) = st.pop() {
            let f = f_out[q];
            for i in 0..3 {
                let a = f[i];
                let b = f[(i + 1) % 3];
                for &q2 in &e2f[&sort2(a, b)] {
                    if q2 == q || done[q2] {
                        continue;
                    }
                    let g = f_out[q2];
                    let j = g.iter().position(|&x| x == a).unwrap();
                    if g[(j + 1) % 3] == b {
                        f_out[q2] = [g[0], g[2], g[1]];
                    }
                    done[q2] = true;
                    st.push(q2);
                }
            }
        }
    }
    let sv: f64 = f_out
        .iter()
        .map(|f| dot3(&pts[f[0]], &cross3(&pts[f[1]], &pts[f[2]])))
        .sum::<f64>()
        / 6.0;
    if sv < 0.0 {
        for f in &mut f_out {
            f.swap(1, 2);
        }
    }
    Ok((f_out, sv.abs(), comps))
}

fn free_faces_from_tets(tets: &[[usize; 4]]) -> Vec<[usize; 3]> {
    let mut map: HashMap<[usize; 3], (usize, [usize; 3])> = HashMap::with_capacity(tets.len() * 2);
    for t in tets {
        for fi in FACES {
            let f = [t[fi[0]], t[fi[1]], t[fi[2]]];
            let k = sort3(f[0], f[1], f[2]);
            map.entry(k).and_modify(|e| e.0 += 1).or_insert((1, f));
        }
    }
    map.into_values()
        .filter_map(|(cnt, f)| if cnt == 1 { Some(f) } else { None })
        .collect()
}

fn boundary_components_roi(
    pts: &[[f64; 3]],
    tets: &[[usize; 4]],
) -> Result<(Vec<[usize; 3]>, Vec<usize>, usize)> {
    let fb = free_faces_from_tets(tets);
    if fb.is_empty() {
        return Err(RustMsptError::InvalidConfig("mesh has no boundary faces".into()));
    }
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); pts.len()];
    let mut v_used = vec![false; pts.len()];
    for f in &fb {
        for i in 0..3 {
            let u = f[i];
            let v = f[(i + 1) % 3];
            adj[u].push(v);
            adj[v].push(u);
            v_used[u] = true;
            v_used[v] = true;
        }
    }
    let mut vlab = vec![usize::MAX; pts.len()];
    let mut nc = 0usize;
    for s in 0..pts.len() {
        if !v_used[s] || vlab[s] != usize::MAX {
            continue;
        }
        let mut q = VecDeque::new();
        vlab[s] = nc;
        q.push_back(s);
        while let Some(u) = q.pop_front() {
            for &nb in &adj[u] {
                if vlab[nb] == usize::MAX {
                    vlab[nb] = nc;
                    q.push_back(nb);
                }
            }
        }
        nc += 1;
    }
    let flab: Vec<usize> = fb.iter().map(|f| vlab[f[0]]).collect();
    let mut bb_lo = vec![[f64::INFINITY; 3]; nc];
    let mut bb_hi = vec![[f64::NEG_INFINITY; 3]; nc];
    for (v, &c) in vlab.iter().enumerate() {
        if c == usize::MAX {
            continue;
        }
        for k in 0..3 {
            bb_lo[c][k] = bb_lo[c][k].min(pts[v][k]);
            bb_hi[c][k] = bb_hi[c][k].max(pts[v][k]);
        }
    }
    let outer_c = (0..nc)
        .max_by(|&a, &b| {
            let da = norm3(&sub3(&bb_hi[a], &bb_lo[a]));
            let db = norm3(&sub3(&bb_hi[b], &bb_lo[b]));
            da.total_cmp(&db)
        })
        .unwrap_or(0);
    Ok((fb, flab, outer_c))
}

fn check_manifold_closed_surface(s_keys: &HashSet<[usize; 3]>) -> (bool, Vec<usize>, Vec<[usize; 2]>, usize) {
    if s_keys.is_empty() {
        return (false, Vec::new(), Vec::new(), 0);
    }
    let s_list: Vec<[usize; 3]> = s_keys.iter().copied().collect();
    let mut e2f: HashMap<[usize; 2], Vec<usize>> = HashMap::with_capacity(s_list.len() * 2);
    let mut v2f: HashMap<usize, Vec<usize>> = HashMap::new();
    for (fi, &f) in s_list.iter().enumerate() {
        for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
            e2f.entry(sort2(a, b)).or_default().push(fi);
        }
        for &v in &f {
            v2f.entry(v).or_default().push(fi);
        }
    }
    let bad_edges: Vec<[usize; 2]> = e2f
        .iter()
        .filter_map(|(&e, fs)| if fs.len() != 2 { Some(e) } else { None })
        .collect();

    let mut seen = vec![false; s_list.len()];
    let mut ncomp = 0usize;
    for s in 0..s_list.len() {
        if seen[s] {
            continue;
        }
        ncomp += 1;
        seen[s] = true;
        let mut st = vec![s];
        while let Some(q) = st.pop() {
            let f = s_list[q];
            for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
                for &nb in &e2f[&sort2(a, b)] {
                    if !seen[nb] {
                        seen[nb] = true;
                        st.push(nb);
                    }
                }
            }
        }
    }

    let mut bad_verts = Vec::new();
    for (&v, flist) in &v2f {
        let mut link_adj: HashMap<usize, Vec<usize>> = HashMap::new();
        for &fi in flist {
            let f = s_list[fi];
            let pair: Vec<usize> = f.iter().copied().filter(|&x| x != v).collect();
            if pair.len() != 2 {
                continue;
            }
            link_adj.entry(pair[0]).or_default().push(pair[1]);
            link_adj.entry(pair[1]).or_default().push(pair[0]);
        }
        if link_adj.is_empty() || link_adj.values().any(|nbs| nbs.len() != 2) {
            bad_verts.push(v);
            continue;
        }
        let s0 = *link_adj.keys().next().unwrap();
        let mut vis = HashSet::new();
        vis.insert(s0);
        let mut st = vec![s0];
        while let Some(u) = st.pop() {
            for &nb in &link_adj[&u] {
                if vis.insert(nb) {
                    st.push(nb);
                }
            }
        }
        if vis.len() != link_adj.len() {
            bad_verts.push(v);
        }
    }
    let ok = ncomp == 1 && bad_edges.is_empty() && bad_verts.is_empty();
    (ok, bad_verts, bad_edges, ncomp)
}

fn cavity_interface(tets: &[[usize; 4]], cav: &[bool]) -> HashSet<[usize; 3]> {
    let mut f_cav = HashSet::new();
    let mut f_keep = HashSet::new();
    for (tid, t) in tets.iter().enumerate() {
        let dst = if cav[tid] { &mut f_cav } else { &mut f_keep };
        for fi in FACES {
            dst.insert(sort3(t[fi[0]], t[fi[1]], t[fi[2]]));
        }
    }
    f_cav.intersection(&f_keep).copied().collect()
}

fn carve_y_cavity(
    pts: &[[f64; 3]],
    tets: &[[usize; 4]],
    fb_pore: &[[usize; 3]],
    forbidden_nodes: &HashSet<usize>,
    sheet_pts: &[[f64; 3]],
    d_cav: f64,
) -> Result<(Vec<bool>, Vec<[usize; 3]>)> {
    let nt = tets.len();
    let tet_forb: Vec<bool> = tets
        .iter()
        .map(|t| t.iter().any(|v| forbidden_nodes.contains(v)))
        .collect();

    let mut pore_v = vec![false; pts.len()];
    let mut ref_pts = Vec::new();
    for f in fb_pore {
        for &v in f {
            if !pore_v[v] {
                pore_v[v] = true;
                ref_pts.push(pts[v]);
            }
        }
    }
    let mut pore_pts = ref_pts.clone();
    ref_pts.extend_from_slice(sheet_pts);

    // Distance to ref_pts using PrimBvh over degenerate zero-length segments [p, p]
    let flat_ref: Vec<f64> = ref_pts.iter().flatten().copied().collect();
    let seg_idx: Vec<u32> = (0..ref_pts.len() as u32).flat_map(|i| [i, i]).collect();
    let prims_ref = Primitives::new(Kind::Segments, &flat_ref, &seg_idx)?;
    let bvh_ref = PrimBvh::build(&prims_ref);

    let node_d: Vec<f64> = (0..pts.len())
        .into_par_iter()
        .map(|i| bvh_ref.nearest(&prims_ref, &pts[i], None).2)
        .collect();
    let tet_d: Vec<f64> = (0..nt)
        .into_par_iter()
        .map(|c| {
            let t = tets[c];
            let ctr = [
                0.25 * (pts[t[0]][0] + pts[t[1]][0] + pts[t[2]][0] + pts[t[3]][0]),
                0.25 * (pts[t[0]][1] + pts[t[1]][1] + pts[t[2]][1] + pts[t[3]][1]),
                0.25 * (pts[t[0]][2] + pts[t[1]][2] + pts[t[2]][2] + pts[t[3]][2]),
            ];
            bvh_ref.nearest(&prims_ref, &ctr, None).2
        })
        .collect();

    let mut cav: Vec<bool> = (0..nt)
        .map(|c| {
            if tet_forb[c] {
                return false;
            }
            let t = tets[c];
            let md = t.iter().map(|&v| node_d[v]).fold(f64::INFINITY, f64::min);
            let pv = t.iter().any(|&v| pore_v[v]);
            pv || md <= d_cav || tet_d[c] <= d_cav
        })
        .collect();

    let mut v2t: Vec<Vec<usize>> = vec![Vec::new(); pts.len()];
    let mut f2t: HashMap<[usize; 3], Vec<usize>> = HashMap::with_capacity(nt * 2);
    let mut tet_faces: Vec<[[usize; 3]; 4]> = Vec::with_capacity(nt);
    for (c, t) in tets.iter().enumerate() {
        for &v in t {
            v2t[v].push(c);
        }
        let mut fs = [[0usize; 3]; 4];
        for (k, fi) in FACES.iter().enumerate() {
            let fk = sort3(t[fi[0]], t[fi[1]], t[fi[2]]);
            fs[k] = fk;
            f2t.entry(fk).or_default().push(c);
        }
        tet_faces.push(fs);
    }

    let main_comp = |mask: &mut Vec<bool>| {
        let mut seen = vec![false; nt];
        let mut best: Vec<usize> = Vec::new();
        for s in 0..nt {
            if !mask[s] || seen[s] {
                continue;
            }
            let mut comp = Vec::new();
            let mut st = vec![s];
            seen[s] = true;
            while let Some(q) = st.pop() {
                comp.push(q);
                for fk in &tet_faces[q] {
                    for &nb in &f2t[fk] {
                        if mask[nb] && !seen[nb] {
                            seen[nb] = true;
                            st.push(nb);
                        }
                    }
                }
            }
            if comp.len() > best.len() {
                best = comp;
            }
        }
        mask.fill(false);
        for c in best {
            mask[c] = true;
        }
    };

    main_comp(&mut cav);

    for _it in 0..40 {
        let s_keys = cavity_interface(tets, &cav);
        let (ok, bad_v, bad_e, ncomp) = check_manifold_closed_surface(&s_keys);
        let mut s_verts: HashSet<usize> = HashSet::new();
        for f in &s_keys {
            s_verts.extend(f);
        }
        let mut add: HashSet<usize> = HashSet::new();
        for &v in &s_verts {
            for &c in &v2t[v] {
                if cav[c] || tet_forb[c] {
                    continue;
                }
                let sh: usize = tet_faces[c].iter().filter(|fk| s_keys.contains(*fk)).count();
                if sh >= 2 || tets[c].iter().all(|u| s_verts.contains(u)) {
                    add.insert(c);
                }
            }
        }
        if !ok {
            for e in &bad_e {
                let s0: HashSet<usize> = v2t[e[0]].iter().copied().collect();
                for &c in &v2t[e[1]] {
                    if s0.contains(&c) && !cav[c] && !tet_forb[c] {
                        add.insert(c);
                    }
                }
            }
            if add.is_empty() {
                for &v in &bad_v {
                    for &c in &v2t[v] {
                        if !cav[c] && !tet_forb[c] {
                            add.insert(c);
                        }
                    }
                }
            }
        }
        if !add.is_empty() {
            for c in add {
                cav[c] = true;
            }
            main_comp(&mut cav);
            continue;
        }
        if ok {
            let mut need = false;
            for (c, t) in tets.iter().enumerate() {
                if !cav[c] && !tet_forb[c] && t.iter().any(|&v| pore_v[v]) {
                    cav[c] = true;
                    need = true;
                }
            }
            if need {
                main_comp(&mut cav);
                continue;
            }
            break;
        }
        if ncomp > 1 {
            let s_list: Vec<[usize; 3]> = s_keys.iter().copied().collect();
            let mut e2f: HashMap<[usize; 2], Vec<usize>> = HashMap::new();
            for (fi, &f) in s_list.iter().enumerate() {
                for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
                    e2f.entry(sort2(a, b)).or_default().push(fi);
                }
            }
            let mut seen = vec![false; s_list.len()];
            let mut comps = Vec::new();
            for s in 0..s_list.len() {
                if seen[s] {
                    continue;
                }
                let mut comp = Vec::new();
                seen[s] = true;
                let mut st = vec![s];
                while let Some(q) = st.pop() {
                    comp.push(s_list[q]);
                    let f = s_list[q];
                    for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
                        for &nb in &e2f[&sort2(a, b)] {
                            if !seen[nb] {
                                seen[nb] = true;
                                st.push(nb);
                            }
                        }
                    }
                }
                comps.push(comp);
            }
            comps.sort_by_key(|c| std::cmp::Reverse(c.len()));
            let mut absorb = Vec::new();
            for small_c in comps.iter().skip(1) {
                for f in small_c {
                    for &v in f {
                        for &c in &v2t[v] {
                            if !cav[c] && !tet_forb[c] {
                                absorb.push(c);
                            }
                        }
                    }
                }
            }
            if !absorb.is_empty() {
                for c in absorb {
                    cav[c] = true;
                }
                continue;
            }
        }
        return Err(RustMsptError::InvalidConfig(format!(
            "carve_y_cavity failed to reach manifold shell (bad_v={}, bad_e={}, ncomp={})",
            bad_v.len(),
            bad_e.len(),
            ncomp
        )));
    }

    let s_keys = cavity_interface(tets, &cav);
    let raw_faces: Vec<[usize; 3]> = s_keys.into_iter().collect();
    let (fo_cav, _, n_s) = orient_closed_surface(pts, &raw_faces)?;
    if n_s != 1 {
        return Err(RustMsptError::InvalidConfig(format!(
            "carve_y_cavity shell has {n_s} components"
        )));
    }
    if pore_pts.len() > 64 {
        pore_pts.truncate(64);
    }
    if pore_pts.iter().any(|p| winding_point(pts, &fo_cav, p).abs() < 0.5) {
        return Err(RustMsptError::InvalidConfig(
            "carve_y_cavity shell does not enclose pore wall".into(),
        ));
    }
    Ok((cav, fo_cav))
}

fn points_inside_and_dist(
    pts_surf: &[[f64; 3]],
    f_surf: &[[usize; 3]],
    queries: &[[f64; 3]],
) -> Result<(Vec<bool>, Vec<f64>)> {
    let flat_v: Vec<f64> = pts_surf.iter().flatten().copied().collect();
    let flat_f: Vec<u32> = f_surf.iter().flatten().map(|&v| v as u32).collect();
    let prims = Primitives::new(Kind::Triangles, &flat_v, &flat_f)?;
    let bvh = PrimBvh::build(&prims);
    let res: Vec<(bool, f64)> = queries
        .par_iter()
        .map(|p| {
            let ins = winding_point(pts_surf, f_surf, p).abs() > 0.5;
            let d = bvh.nearest(&prims, p, None).2;
            (ins, d)
        })
        .collect();
    let inside = res.iter().map(|r| r.0).collect();
    let dists = res.iter().map(|r| r.1).collect();
    Ok((inside, dists))
}

fn build_bcc_block(
    pts_cav: &[[f64; 3]],
    f_cav: &[[usize; 3]],
    h: f64,
    margin: f64,
) -> Result<(Vec<[f64; 3]>, Vec<[usize; 4]>)> {
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for f in f_cav {
        for &v in f {
            for k in 0..3 {
                lo[k] = lo[k].min(pts_cav[v][k]);
                hi[k] = hi[k].max(pts_cav[v][k]);
            }
        }
    }
    let orig = [lo[0] - 0.5 * h, lo[1] - 0.5 * h, lo[2] - 0.5 * h];
    let nx = (((hi[0] + 0.5 * h - orig[0]) / h).ceil() as usize + 1).max(3);
    let ny = (((hi[1] + 0.5 * h - orig[1]) / h).ceil() as usize + 1).max(3);
    let nz = (((hi[2] + 0.5 * h - orig[2]) / h).ceil() as usize + 1).max(3);

    let mut x_all = Vec::with_capacity(nx * ny * nz * 2);
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                x_all.push([orig[0] + i as f64 * h, orig[1] + j as f64 * h, orig[2] + k as f64 * h]);
            }
        }
    }
    let n_corner = x_all.len();
    for i in 0..(nx - 1) {
        for j in 0..(ny - 1) {
            for k in 0..(nz - 1) {
                x_all.push([
                    orig[0] + (i as f64 + 0.5) * h,
                    orig[1] + (j as f64 + 0.5) * h,
                    orig[2] + (k as f64 + 0.5) * h,
                ]);
            }
        }
    }
    let cid = |i: usize, j: usize, k: usize| (i * ny + j) * nz + k;
    let bid = |i: usize, j: usize, k: usize| n_corner + (i * (ny - 1) + j) * (nz - 1) + k;

    let mut t_all = Vec::new();
    for i in 1..(nx - 1) {
        for j in 0..(ny - 1) {
            for k in 0..(nz - 1) {
                let (b0, b1) = (bid(i - 1, j, k), bid(i, j, k));
                let lp = [cid(i, j, k), cid(i, j + 1, k), cid(i, j + 1, k + 1), cid(i, j, k + 1)];
                for m in 0..4 {
                    t_all.push([lp[m], lp[(m + 1) % 4], b0, b1]);
                }
            }
        }
    }
    for i in 0..(nx - 1) {
        for j in 1..(ny - 1) {
            for k in 0..(nz - 1) {
                let (b0, b1) = (bid(i, j - 1, k), bid(i, j, k));
                let lp = [cid(i, j, k), cid(i, j, k + 1), cid(i + 1, j, k + 1), cid(i + 1, j, k)];
                for m in 0..4 {
                    t_all.push([lp[m], lp[(m + 1) % 4], b0, b1]);
                }
            }
        }
    }
    for i in 0..(nx - 1) {
        for j in 0..(ny - 1) {
            for k in 1..(nz - 1) {
                let (b0, b1) = (bid(i, j, k - 1), bid(i, j, k));
                let lp = [cid(i, j, k), cid(i + 1, j, k), cid(i + 1, j + 1, k), cid(i, j + 1, k)];
                for m in 0..4 {
                    t_all.push([lp[m], lp[(m + 1) % 4], b0, b1]);
                }
            }
        }
    }

    let cand_ids: Vec<usize> = (0..x_all.len())
        .filter(|&i| {
            let p = x_all[i];
            p[0] >= lo[0] - h && p[0] <= hi[0] + h && p[1] >= lo[1] - h && p[1] <= hi[1] + h && p[2] >= lo[2] - h && p[2] <= hi[2] + h
        })
        .collect();
    let cand_pts: Vec<[f64; 3]> = cand_ids.iter().map(|&i| x_all[i]).collect();
    let (ins, dists) = points_inside_and_dist(pts_cav, f_cav, &cand_pts)?;
    let mut keep_v = vec![false; x_all.len()];
    for (idx, &vid) in cand_ids.iter().enumerate() {
        keep_v[vid] = ins[idx] && dists[idx] >= margin;
    }

    let mut t_blk: Vec<[usize; 4]> = t_all
        .into_iter()
        .filter(|t| t.iter().all(|&v| keep_v[v]))
        .collect();
    if t_blk.is_empty() {
        return Err(RustMsptError::InvalidConfig(
            "build_bcc_block produced 0 interior tets".into(),
        ));
    }

    // Keep largest face-connected component
    let mut f2t: HashMap<[usize; 3], Vec<usize>> = HashMap::with_capacity(t_blk.len() * 2);
    for (tid, t) in t_blk.iter().enumerate() {
        for fi in FACES {
            f2t.entry(sort3(t[fi[0]], t[fi[1]], t[fi[2]])).or_default().push(tid);
        }
    }
    let mut seen = vec![false; t_blk.len()];
    let mut best = Vec::new();
    for s in 0..t_blk.len() {
        if seen[s] {
            continue;
        }
        let mut comp = Vec::new();
        seen[s] = true;
        let mut st = vec![s];
        while let Some(q) = st.pop() {
            comp.push(q);
            let t = t_blk[q];
            for fi in FACES {
                for &nb in &f2t[&sort3(t[fi[0]], t[fi[1]], t[fi[2]])] {
                    if !seen[nb] {
                        seen[nb] = true;
                        st.push(nb);
                    }
                }
            }
        }
        if comp.len() > best.len() {
            best = comp;
        }
    }
    best.sort_unstable();
    t_blk = best.into_iter().map(|i| t_blk[i]).collect();

    // Compact nodes & ensure positive orientation
    let mut used = vec![false; x_all.len()];
    for t in &t_blk {
        for &v in t {
            used[v] = true;
        }
    }
    let mut remap = vec![usize::MAX; x_all.len()];
    let mut x_blk = Vec::new();
    for (i, &u) in used.iter().enumerate() {
        if u {
            remap[i] = x_blk.len();
            x_blk.push(x_all[i]);
        }
    }
    for t in &mut t_blk {
        for v in t.iter_mut() {
            *v = remap[*v];
        }
        let p4: P4 = [x_blk[t[0]], x_blk[t[1]], x_blk[t[2]], x_blk[t[3]]];
        if volume(&p4) < 0.0 {
            t.swap(0, 1);
        }
    }
    Ok((x_blk, t_blk))
}

fn snap_bcc_to_features(
    x_blk: &mut [[f64; 3]],
    t_blk: &[[usize; 4]],
    sv: &[[f64; 3]],
    sf: &[[usize; 3]],
    cv: Option<&[[f64; 3]]>,
    cl: Option<&[[usize; 2]]>,
    h: f64,
    max_ar: f64,
    min_dihedral: f64,
) -> Result<(usize, usize, usize)> {
    let fb_blk = free_faces_from_tets(t_blk);
    let mut is_bnd = vec![false; x_blk.len()];
    for f in &fb_blk {
        for &v in f {
            is_bnd[v] = true;
        }
    }
    let mut v2t: Vec<Vec<usize>> = vec![Vec::new(); x_blk.len()];
    for (cid, t) in t_blk.iter().enumerate() {
        for &v in t {
            v2t[v].push(cid);
        }
    }
    let interior: Vec<usize> = (0..x_blk.len()).filter(|&v| !is_bnd[v]).collect();
    let mut snapped = vec![false; x_blk.len()];
    let mut snapped_fork = 0usize;
    let mut snapped_sheet = 0usize;
    let mut rejected = 0usize;

    fn apply_snap(
        x_blk: &mut [[f64; 3]],
        t_blk: &[[usize; 4]],
        v2t: &[Vec<usize>],
        snapped: &mut [bool],
        cands: &[(usize, f64, [f64; 3])],
        tol: f64,
        max_ar: f64,
        min_dihedral: f64,
    ) -> (usize, usize) {
        let mut ord: Vec<usize> = (0..cands.len()).collect();
        ord.sort_by(|&a, &b| cands[a].1.total_cmp(&cands[b].1));
        let mut count = 0usize;
        let mut rej = 0usize;
        for idx in ord {
            let (v, d, q) = cands[idx];
            if d > tol {
                break;
            }
            if snapped[v] {
                continue;
            }
            let old = x_blk[v];
            x_blk[v] = q;
            let mut ok = true;
            for &cid in &v2t[v] {
                let t = t_blk[cid];
                let ex = exact(&[x_blk[t[0]], x_blk[t[1]], x_blk[t[2]], x_blk[t[3]]]);
                if ex.v <= 0.0 || ex.ar > max_ar || ex.dmin < min_dihedral {
                    ok = false;
                    break;
                }
            }
            if ok {
                snapped[v] = true;
                count += 1;
            } else {
                x_blk[v] = old;
                rej += 1;
            }
        }
        (count, rej)
    }

    if let (Some(cv_), Some(cl_)) = (cv, cl) {
        if !cl_.is_empty() {
            let flat_cv: Vec<f64> = cv_.iter().flatten().copied().collect();
            let flat_cl: Vec<u32> = cl_.iter().flatten().map(|&v| v as u32).collect();
            let prims_f = Primitives::new(Kind::Segments, &flat_cv, &flat_cl)?;
            let bvh_f = PrimBvh::build(&prims_f);
            let cands: Vec<(usize, f64, [f64; 3])> = interior
                .par_iter()
                .map(|&v| {
                    let (_, q, d) = bvh_f.nearest(&prims_f, &x_blk[v], None);
                    (v, d, q)
                })
                .collect();
            let (c, r) = apply_snap(x_blk, t_blk, &v2t, &mut snapped, &cands, 0.40 * h, max_ar, min_dihedral);
            snapped_fork += c;
            rejected += r;
        }
    }

    let rem: Vec<usize> = interior.into_iter().filter(|&v| !snapped[v]).collect();
    if !rem.is_empty() {
        let flat_sv: Vec<f64> = sv.iter().flatten().copied().collect();
        let flat_sf: Vec<u32> = sf.iter().flatten().map(|&v| v as u32).collect();
        let prims_s = Primitives::new(Kind::Triangles, &flat_sv, &flat_sf)?;
        let bvh_s = PrimBvh::build(&prims_s);
        let cands: Vec<(usize, f64, [f64; 3])> = rem
            .par_iter()
            .map(|&v| {
                let (_, q, d) = bvh_s.nearest(&prims_s, &x_blk[v], None);
                (v, d, q)
            })
            .collect();
        let (c, r) = apply_snap(x_blk, t_blk, &v2t, &mut snapped, &cands, 0.35 * h, max_ar, min_dihedral);
        snapped_sheet += c;
        rejected += r;
    }

    Ok((snapped_fork, snapped_sheet, rejected))
}

fn smooth_block_boundary(
    x_blk: &mut [[f64; 3]],
    t_blk: &[[usize; 4]],
    pts_cav: &[[f64; 3]],
    f_cav: &[[usize; 3]],
    sv: &[[f64; 3]],
    sf: &[[usize; 3]],
    h: f64,
    rounds: usize,
) -> Result<usize> {
    let fb_blk = free_faces_from_tets(t_blk);
    let mut bnd_verts_set = HashSet::new();
    let mut s_adj: HashMap<usize, HashSet<usize>> = HashMap::new();
    for f in &fb_blk {
        for &v in f {
            bnd_verts_set.insert(v);
        }
        s_adj.entry(f[0]).or_default().extend([f[1], f[2]]);
        s_adj.entry(f[1]).or_default().extend([f[0], f[2]]);
        s_adj.entry(f[2]).or_default().extend([f[0], f[1]]);
    }
    let mut bnd_verts: Vec<usize> = bnd_verts_set.into_iter().collect();
    bnd_verts.sort_unstable();

    let mut v2t: Vec<Vec<usize>> = vec![Vec::new(); x_blk.len()];
    for (cid, t) in t_blk.iter().enumerate() {
        for &v in t {
            v2t[v].push(cid);
        }
    }

    let bnd_pts: Vec<[f64; 3]> = bnd_verts.iter().map(|&v| x_blk[v]).collect();
    let (_, d_cav0) = points_inside_and_dist(pts_cav, f_cav, &bnd_pts)?;

    let flat_sv: Vec<f64> = sv.iter().flatten().copied().collect();
    let flat_sf: Vec<u32> = sf.iter().flatten().map(|&v| v as u32).collect();
    let prims_s = Primitives::new(Kind::Triangles, &flat_sv, &flat_sf)?;
    let bvh_s = PrimBvh::build(&prims_s);
    let d_sv0: Vec<f64> = bnd_pts
        .par_iter()
        .map(|p| bvh_s.nearest(&prims_s, p, None).2)
        .collect();

    let mut max_step: Vec<f64> = d_cav0
        .iter()
        .zip(d_sv0.iter())
        .map(|(&dc, &ds)| (dc - 0.25 * h).min(ds - 0.30 * h))
        .collect();

    let mut moved = 0usize;
    for _r in 0..rounds {
        for (idx, &v) in bnd_verts.iter().enumerate() {
            let lim = max_step[idx];
            if lim <= 1e-6 * h {
                continue;
            }
            let nbs = match s_adj.get(&v) {
                Some(s) if !s.is_empty() => s,
                _ => continue,
            };
            let mut mean = [0.0_f64; 3];
            for &nb in nbs {
                for k in 0..3 {
                    mean[k] += x_blk[nb][k];
                }
            }
            let inv = 1.0 / nbs.len() as f64;
            for k in 0..3 {
                mean[k] *= inv;
            }
            let vf = v as f64;
            let tie = [
                1e-4 * h * (1.7 * vf).sin(),
                1e-4 * h * (2.3 * vf).cos(),
                1e-4 * h * (3.1 * vf).sin(),
            ];
            let mut p_new = [
                x_blk[v][0] + 0.25 * (mean[0] - x_blk[v][0]) + tie[0],
                x_blk[v][1] + 0.25 * (mean[1] - x_blk[v][1]) + tie[1],
                x_blk[v][2] + 0.25 * (mean[2] - x_blk[v][2]) + tie[2],
            ];
            let step = norm3(&sub3(&p_new, &x_blk[v]));
            if step > lim {
                let s = (lim * 0.9) / step;
                p_new = [
                    x_blk[v][0] + s * (p_new[0] - x_blk[v][0]),
                    x_blk[v][1] + s * (p_new[1] - x_blk[v][1]),
                    x_blk[v][2] + s * (p_new[2] - x_blk[v][2]),
                ];
            }
            let old = x_blk[v];
            x_blk[v] = p_new;
            let mut ok = true;
            for &cid in &v2t[v] {
                let t = t_blk[cid];
                let ex = exact(&[x_blk[t[0]], x_blk[t[1]], x_blk[t[2]], x_blk[t[3]]]);
                if ex.v <= 0.0 || ex.ar > 3.5 || ex.dmin < 18.0 {
                    ok = false;
                    break;
                }
            }
            if ok {
                moved += 1;
                max_step[idx] = lim - norm3(&sub3(&p_new, &old));
            } else {
                x_blk[v] = old;
            }
        }
    }
    Ok(moved)
}

struct LocalPm {
    pts: Vec<[f64; 3]>,
    tets: Vec<[usize; 4]>,
    dead: Vec<bool>,
    n2c: Vec<HashSet<usize>>,
}

impl LocalPm {
    fn new(pts: Vec<[f64; 3]>, tets: Vec<[usize; 4]>) -> Self {
        let mut n2c = vec![HashSet::new(); pts.len()];
        let dead = vec![false; tets.len()];
        for (cid, t) in tets.iter().enumerate() {
            for &v in t {
                n2c[v].insert(cid);
            }
        }
        Self { pts, tets, dead, n2c }
    }

    fn delete(&mut self, c: usize) {
        if !self.dead[c] {
            for &v in &self.tets[c] {
                self.n2c[v].remove(&c);
            }
            self.dead[c] = true;
        }
    }

    fn add(&mut self, mut t: [usize; 4]) -> usize {
        let p4: P4 = [self.pts[t[0]], self.pts[t[1]], self.pts[t[2]], self.pts[t[3]]];
        if volume(&p4) < 0.0 {
            t.swap(0, 1);
        }
        let cid = self.tets.len();
        self.tets.push(t);
        self.dead.push(false);
        for &v in &t {
            self.n2c[v].insert(cid);
        }
        cid
    }

    fn split_edge(&mut self, i: usize, j: usize, mid: [f64; 3]) -> usize {
        let k = self.pts.len();
        self.pts.push(mid);
        self.n2c.push(HashSet::new());
        let mut inc: Vec<usize> = self.n2c[i].intersection(&self.n2c[j]).copied().collect();
        inc.sort_unstable();
        for c in inc {
            let t = self.tets[c];
            let mut t1 = t;
            let mut t2 = t;
            for x in t1.iter_mut() {
                if *x == j {
                    *x = k;
                }
            }
            for x in t2.iter_mut() {
                if *x == i {
                    *x = k;
                }
            }
            self.tets[c] = t1;
            self.n2c[j].remove(&c);
            self.n2c[k].insert(c);

            let c2 = self.tets.len();
            self.tets.push(t2);
            self.dead.push(false);
            for &v in &t2 {
                self.n2c[v].insert(c2);
            }
        }
        k
    }

    fn compact(&self) -> (Vec<[f64; 3]>, Vec<[usize; 4]>, Vec<usize>) {
        let mut used = vec![false; self.pts.len()];
        let mut live = Vec::new();
        for (c, &d) in self.dead.iter().enumerate() {
            if !d {
                live.push(c);
                for &v in &self.tets[c] {
                    used[v] = true;
                }
            }
        }
        let mut loc = vec![usize::MAX; self.pts.len()];
        let mut xc = Vec::new();
        for (i, &u) in used.iter().enumerate() {
            if u {
                loc[i] = xc.len();
                xc.push(self.pts[i]);
            }
        }
        let tc = live
            .into_iter()
            .map(|c| {
                let t = self.tets[c];
                [loc[t[0]], loc[t[1]], loc[t[2]], loc[t[3]]]
            })
            .collect();
        (xc, tc, loc)
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Constrained 3D Delaunay fill strictly inside `outer_faces` (and outside `inner_faces`, if provided) with local boundary recovery and volume verification.
// Inputs: `pts`, oriented `outer_faces` (positive enclosed volume), optional oriented `inner_faces`, deterministic `seed`.
// Returns: Vec<[usize; 4]> of positive-volume fill tets covering `V_outer - V_inner`.
// Side effects: None.
#[derive(Debug, Clone)]
pub struct FillShellResult {
    pub fill_tets: Vec<[usize; 4]>,
    pub missing_faces: Vec<[usize; 3]>,
    pub recovered: usize,
}

/// Fill a closed shell bounded externally by `outer_faces` and internally by optional `inner_faces`.
pub fn fill_shell_mesh(
    pts: &[[f64; 3]],
    outer_faces: &[[usize; 3]],
    inner_faces: Option<&[[usize; 3]]>,
    seed: u64,
) -> Result<Vec<[usize; 4]>> {
    fill_shell_mesh_ex(pts, outer_faces, inner_faces, None, seed, false).map(|r| r.fill_tets)
}

/// Extended shell-fill that optionally accepts interior Steiner vertices (`extra_nodes`) and can
/// return unrecovered constraint faces instead of failing.
pub fn fill_shell_mesh_ex(
    pts: &[[f64; 3]],
    outer_faces: &[[usize; 3]],
    inner_faces: Option<&[[usize; 3]]>,
    extra_nodes: Option<&[usize]>,
    seed: u64,
    allow_missing: bool,
) -> Result<FillShellResult> {
    let (fo_out, v_out, n_out) = orient_closed_surface(pts, outer_faces)?;
    if n_out != 1 {
        return Err(RustMsptError::InvalidConfig(format!("outer shell has {n_out} components")));
    }
    let (fo_in, v_in) = if let Some(inn) = inner_faces {
        if inn.is_empty() {
            (Vec::new(), 0.0)
        } else {
            let (f, v, ni) = orient_closed_surface(pts, inn)?;
            if ni != 1 {
                return Err(RustMsptError::InvalidConfig(format!("inner shell has {ni} components")));
            }
            (f, v)
        }
    } else {
        (Vec::new(), 0.0)
    };

    let mut shell_set: HashSet<[usize; 3]> = fo_out.iter().map(|f| sort3(f[0], f[1], f[2])).collect();
    for f in &fo_in {
        shell_set.insert(sort3(f[0], f[1], f[2]));
    }
    let mut shell_list: Vec<[usize; 3]> = shell_set.iter().copied().collect();
    shell_list.sort_unstable();

    let mut pt_set = HashSet::new();
    for f in &shell_list {
        pt_set.extend(f);
    }
    if let Some(extra) = extra_nodes {
        for &nid in extra {
            if nid >= pts.len() {
                return Err(RustMsptError::InvalidConfig(format!(
                    "fill_shell extra_node {nid} out of range (len={})",
                    pts.len()
                )));
            }
            pt_set.insert(nid);
        }
    }
    let mut u_pts: Vec<usize> = pt_set.into_iter().collect();
    u_pts.sort_unstable();
    let mut g2l: HashMap<usize, usize> = HashMap::with_capacity(u_pts.len());
    let mut loc_pts = Vec::with_capacity(u_pts.len());
    for (li, &gi) in u_pts.iter().enumerate() {
        g2l.insert(gi, li);
        loc_pts.push(pts[gi]);
    }

    let cons_loc: HashSet<[usize; 3]> = shell_list
        .iter()
        .map(|f| sort3(g2l[&f[0]], g2l[&f[1]], g2l[&f[2]]))
        .collect();
    let mut s_tets = delaunay_3d(&loc_pts, seed);

    let present_faces = |tets: &[[usize; 4]]| -> HashSet<[usize; 3]> {
        let mut df = HashSet::with_capacity(tets.len() * 2);
        for t in tets {
            for fi in FACES {
                df.insert(sort3(t[fi[0]], t[fi[1]], t[fi[2]]));
            }
        }
        df
    };

    let df = present_faces(&s_tets);
    let missing: Vec<[usize; 3]> = cons_loc
        .iter()
        .copied()
        .filter(|f| !df.contains(f))
        .collect();
    let mut recovered = 0usize;
    if !missing.is_empty() {
        let (rec_tets, n_rec) = recover_faces(&loc_pts, s_tets, &cons_loc, &missing);
        s_tets = rec_tets;
        recovered = n_rec;
        let df2 = present_faces(&s_tets);
        let mut still_missing: Vec<[usize; 3]> = cons_loc
            .iter()
            .copied()
            .filter(|f| !df2.contains(f))
            .map(|f| sort3(u_pts[f[0]], u_pts[f[1]], u_pts[f[2]]))
            .collect();
        still_missing.sort_unstable();
        if !still_missing.is_empty() {
            if allow_missing {
                return Ok(FillShellResult {
                    fill_tets: Vec::new(),
                    missing_faces: still_missing,
                    recovered,
                });
            }
            return Err(RustMsptError::InvalidConfig(format!(
                "fill_shell_mesh failed to recover {} boundary faces",
                still_missing.len()
            )));
        }
    }

    // Remap back to global vertex IDs
    let s_global: Vec<[usize; 4]> = s_tets
        .into_iter()
        .map(|t| [u_pts[t[0]], u_pts[t[1]], u_pts[t[2]], u_pts[t[3]]])
        .collect();

    // Filter interior components via face-adjacency stopping at shell_set
    let mut f_adj: HashMap<[usize; 3], Vec<usize>> = HashMap::with_capacity(s_global.len() * 2);
    for (tid, t) in s_global.iter().enumerate() {
        for fi in FACES {
            let fk = sort3(t[fi[0]], t[fi[1]], t[fi[2]]);
            if !shell_set.contains(&fk) {
                f_adj.entry(fk).or_default().push(tid);
            }
        }
    }
    let mut comp = vec![usize::MAX; s_global.len()];
    let mut comps: Vec<Vec<usize>> = Vec::new();
    for s in 0..s_global.len() {
        if comp[s] != usize::MAX {
            continue;
        }
        let cid = comps.len();
        comp[s] = cid;
        let mut mem = Vec::new();
        let mut st = vec![s];
        while let Some(q) = st.pop() {
            mem.push(q);
            let t = s_global[q];
            for fi in FACES {
                let fk = sort3(t[fi[0]], t[fi[1]], t[fi[2]]);
                if let Some(nbs) = f_adj.get(&fk) {
                    for &nb in nbs {
                        if comp[nb] == usize::MAX {
                            comp[nb] = cid;
                            st.push(nb);
                        }
                    }
                }
            }
        }
        comps.push(mem);
    }

    let vols: Vec<f64> = s_global
        .iter()
        .map(|t| volume(&[pts[t[0]], pts[t[1]], pts[t[2]], pts[t[3]]]).abs())
        .collect();
    let mut kept = Vec::new();
    for mem in comps {
        let &best_t = mem
            .iter()
            .max_by(|&&a, &&b| vols[a].total_cmp(&vols[b]))
            .unwrap();
        let t = s_global[best_t];
        let g = [
            0.25 * (pts[t[0]][0] + pts[t[1]][0] + pts[t[2]][0] + pts[t[3]][0]),
            0.25 * (pts[t[0]][1] + pts[t[1]][1] + pts[t[2]][1] + pts[t[3]][1]),
            0.25 * (pts[t[0]][2] + pts[t[1]][2] + pts[t[2]][2] + pts[t[3]][2]),
        ];
        let in_out = winding_point(pts, &fo_out, &g).abs() > 0.5;
        let in_in = !fo_in.is_empty() && winding_point(pts, &fo_in, &g).abs() > 0.5;
        if in_out && !in_in {
            kept.extend(mem);
        }
    }

    let v_fill: f64 = kept.iter().map(|&c| vols[c]).sum();
    let v_target = v_out - v_in;
    if (v_fill - v_target).abs() > 1e-4 * v_out.max(1e-12) {
        return Err(RustMsptError::InvalidConfig(format!(
            "fill_shell_mesh volume {v_fill:.6e} != target {v_target:.6e}"
        )));
    }
    let out_tets: Vec<[usize; 4]> = kept
        .into_iter()
        .map(|c| {
            let mut t = s_global[c];
            if volume(&[pts[t[0]], pts[t[1]], pts[t[2]], pts[t[3]]]) < 0.0 {
                t.swap(0, 1);
            }
            t
        })
        .collect();
    Ok(FillShellResult {
        fill_tets: out_tets,
        missing_faces: Vec::new(),
        recovered,
    })
}

#[derive(Clone, Debug)]
pub struct YParams {
    pub h: f64,
    pub ring: f64,
    pub margin: f64,
    pub buf_um: f64,
    pub seed: u64,
}

#[derive(Clone, Debug, Serialize)]
pub struct YStats {
    pub roi_nodes: usize,
    pub roi_tets: usize,
    pub pore_component: usize,
    pub pore_wall_faces: usize,
    pub d_cav_um: f64,
    pub old_cav_cells: usize,
    pub bcc_block_cells: usize,
    pub fill_cells: usize,
    pub snapped_fork: usize,
    pub snapped_sheet: usize,
    pub snap_rejected: usize,
    pub bnd_smoothed: usize,
    pub blk_edge_splits: usize,
    pub cav_edge_splits: usize,
    pub sub_cells: usize,
    pub sub_nodes: usize,
}

pub struct YResult {
    pub sub_points: Vec<[f64; 3]>,
    pub sub_tets: Vec<[usize; 4]>,
    pub block_cells: Vec<usize>,
    pub stitch_fixed: Vec<usize>,
    pub stitch_global: Vec<usize>,
    pub outer_kept_cells: Vec<usize>,
    pub stats: YStats,
}

// AI-FUNC-SUMMARY:
// Purpose: Execute the entire Local CISAMR geometry pipeline for a Y-shaped closed pore: ROI extraction, manifold cavity carving, BCC lattice construction, quality-guarded snapping & boundary smoothing, constrained Delaunay transition fill with automatic boundary splitting, returning clean local submesh and global stitch maps.
// Inputs: full `pts` & `tets`, target Y-sheet `(sv, sf)`, optional fork curves `(cv, cl)`, `YParams`.
// Returns: `YResult` or error.
// Side effects: None (pure in-memory geometry).
pub fn y_cavity_build(
    pts: &[[f64; 3]],
    tets: &[[usize; 4]],
    sv: &[[f64; 3]],
    sf: &[[usize; 3]],
    cv: Option<&[[f64; 3]]>,
    cl: Option<&[[usize; 2]]>,
    prm: &YParams,
) -> Result<YResult> {
    if sv.is_empty() || sf.is_empty() {
        return Err(RustMsptError::InvalidConfig("empty sheet mesh".into()));
    }
    let mut sv_lo = [f64::INFINITY; 3];
    let mut sv_hi = [f64::NEG_INFINITY; 3];
    let mut sc = [0.0_f64; 3];
    for p in sv {
        for k in 0..3 {
            sv_lo[k] = sv_lo[k].min(p[k]);
            sv_hi[k] = sv_hi[k].max(p[k]);
            sc[k] += p[k];
        }
    }
    for k in 0..3 {
        sc[k] /= sv.len() as f64;
    }

    // 1. Compact ROI pre-filter around sheet
    let pad = 10.0_f64.max(prm.ring * prm.h + prm.buf_um + 4.0);
    let roi_lo = [sv_lo[0] - pad, sv_lo[1] - pad, sv_lo[2] - pad];
    let roi_hi = [sv_hi[0] + pad, sv_hi[1] + pad, sv_hi[2] + pad];
    let in_roi: Vec<bool> = pts
        .iter()
        .map(|p| {
            p[0] >= roi_lo[0] && p[0] <= roi_hi[0] && p[1] >= roi_lo[1] && p[1] <= roi_hi[1] && p[2] >= roi_lo[2] && p[2] <= roi_hi[2]
        })
        .collect();
    let roi_tids: Vec<usize> = tets
        .iter()
        .enumerate()
        .filter_map(|(cid, t)| if t.iter().any(|&v| in_roi[v]) { Some(cid) } else { None })
        .collect();
    let mut roi_v_used = vec![false; pts.len()];
    for &cid in &roi_tids {
        for &v in &tets[cid] {
            roi_v_used[v] = true;
        }
    }
    let mut g2r = vec![usize::MAX; pts.len()];
    let mut roi_used = Vec::new();
    let mut x_roi = Vec::new();
    for (i, &u) in roi_v_used.iter().enumerate() {
        if u {
            g2r[i] = x_roi.len();
            roi_used.push(i);
            x_roi.push(pts[i]);
        }
    }
    let t_roi: Vec<[usize; 4]> = roi_tids
        .iter()
        .map(|&cid| {
            let t = tets[cid];
            [g2r[t[0]], g2r[t[1]], g2r[t[2]], g2r[t[3]]]
        })
        .collect();

    // 2. Target pore component inside ROI
    let (fb_roi, flab_roi, outer_c) = boundary_components_roi(&x_roi, &t_roi)?;
    let mut comps_set: Vec<usize> = flab_roi.iter().copied().filter(|&c| c != outer_c).collect();
    comps_set.sort_unstable();
    comps_set.dedup();
    if comps_set.is_empty() {
        return Err(RustMsptError::InvalidConfig("no internal pore found in ROI".into()));
    }
    let p_comp = *comps_set
        .iter()
        .min_by(|&&ca, &&cb| {
            let ctr = |c: usize| {
                let mut vs = HashSet::new();
                for (i, &lb) in flab_roi.iter().enumerate() {
                    if lb == c {
                        vs.extend(fb_roi[i]);
                    }
                }
                let mut m = [0.0_f64; 3];
                for &v in &vs {
                    for k in 0..3 {
                        m[k] += x_roi[v][k];
                    }
                }
                let inv = 1.0 / (vs.len().max(1) as f64);
                norm3(&sub3(&[m[0] * inv, m[1] * inv, m[2] * inv], &sc))
            };
            ctr(ca).total_cmp(&ctr(cb))
        })
        .unwrap();

    let mut fb_pore = Vec::new();
    let mut forbidden = HashSet::new();
    for (i, &f) in fb_roi.iter().enumerate() {
        if flab_roi[i] == p_comp {
            fb_pore.push(f);
        } else {
            forbidden.extend(f);
        }
    }

    // 3. Carve cavity & verify BCC block encloses sheet
    let mut d_cav = (prm.ring + 0.6) * prm.h;
    let mut cav_roi: Vec<bool> = Vec::new();
    let mut fo_cav: Vec<[usize; 3]> = Vec::new();
    let mut x_blk: Vec<[f64; 3]> = Vec::new();
    let mut t_blk: Vec<[usize; 4]> = Vec::new();

    for grow in 0..4 {
        let d_try = d_cav + grow as f64 * prm.h;
        let (cm, fc) = carve_y_cavity(&x_roi, &t_roi, &fb_pore, &forbidden, sv, d_try)?;
        let (xb, tb) = build_bcc_block(&x_roi, &fc, prm.h, prm.margin)?;
        let fb_blk = free_faces_from_tets(&tb);
        let (fo_blk, _, _) = orient_closed_surface(&xb, &fb_blk)?;
        let (ins_s, dist_s) = points_inside_and_dist(&xb, &fo_blk, sv)?;
        let min_d = dist_s.iter().copied().fold(f64::INFINITY, f64::min);
        let all_in = ins_s.iter().all(|&b| b);
        cav_roi = cm;
        fo_cav = fc;
        x_blk = xb;
        t_blk = tb;
        d_cav = d_try;
        if all_in && min_d >= 0.35 * prm.h {
            break;
        }
    }

    // 4. Snap interior BCC vertices onto fork + sheet & smooth S_blk outer boundary
    let (snapped_fork, snapped_sheet, snap_rejected) =
        snap_bcc_to_features(&mut x_blk, &t_blk, sv, sf, cv, cl, prm.h, 4.5, 15.0)?;
    let bnd_smoothed =
        smooth_block_boundary(&mut x_blk, &t_blk, &x_roi, &fo_cav, sv, sf, prm.h, 2)?;
    let fb_blk = free_faces_from_tets(&t_blk);
    let (fo_blk, v_blk, _) = orient_closed_surface(&x_blk, &fb_blk)?;

    // 5. Extract compact local submesh inside ROI within buf_um of S_cav
    let mut s_verts_set: HashSet<usize> = HashSet::new();
    for f in &fo_cav {
        s_verts_set.extend(f);
    }
    let s_pts: Vec<[f64; 3]> = s_verts_set.iter().map(|&v| x_roi[v]).collect();
    let flat_sp: Vec<f64> = s_pts.iter().flatten().copied().collect();
    let seg_sp: Vec<u32> = (0..s_pts.len() as u32).flat_map(|i| [i, i]).collect();
    let prims_scav = Primitives::new(Kind::Segments, &flat_sp, &seg_sp)?;
    let bvh_scav = PrimBvh::build(&prims_scav);

    let sub_mask_roi: Vec<bool> = (0..t_roi.len())
        .into_par_iter()
        .map(|c| {
            if cav_roi[c] {
                return true;
            }
            let t = t_roi[c];
            if t.iter().any(|v| s_verts_set.contains(v)) {
                return true;
            }
            let ctr = [
                0.25 * (x_roi[t[0]][0] + x_roi[t[1]][0] + x_roi[t[2]][0] + x_roi[t[3]][0]),
                0.25 * (x_roi[t[0]][1] + x_roi[t[1]][1] + x_roi[t[2]][1] + x_roi[t[3]][1]),
                0.25 * (x_roi[t[0]][2] + x_roi[t[1]][2] + x_roi[t[2]][2] + x_roi[t[3]][2]),
            ];
            bvh_scav.nearest(&prims_scav, &ctr, None).2 <= prm.buf_um
        })
        .collect();

    let mut is_outer_kept = vec![true; tets.len()];
    let mut sub_tets_roi = Vec::new();
    for (ci_r, &m) in sub_mask_roi.iter().enumerate() {
        if m {
            sub_tets_roi.push(ci_r);
            is_outer_kept[roi_tids[ci_r]] = false;
        }
    }
    let outer_kept_cells: Vec<usize> = is_outer_kept
        .iter()
        .enumerate()
        .filter_map(|(cid, &k)| if k { Some(cid) } else { None })
        .collect();

    let mut sub_v_used = vec![false; x_roi.len()];
    for &ci_r in &sub_tets_roi {
        for &v in &t_roi[ci_r] {
            sub_v_used[v] = true;
        }
    }
    let mut r2l = vec![usize::MAX; x_roi.len()];
    let mut used_roi_nodes = Vec::new();
    let mut sub_x = Vec::new();
    for (ri, &u) in sub_v_used.iter().enumerate() {
        if u {
            r2l[ri] = sub_x.len();
            used_roi_nodes.push(ri);
            sub_x.push(x_roi[ri]);
        }
    }
    let sub_t: Vec<[usize; 4]> = sub_tets_roi
        .iter()
        .map(|&ci_r| {
            let t = t_roi[ci_r];
            [r2l[t[0]], r2l[t[1]], r2l[t[2]], r2l[t[3]]]
        })
        .collect();
    let sub_cav: Vec<bool> = sub_tets_roi.iter().map(|&ci_r| cav_roi[ci_r]).collect();

    let fb_sub = free_faces_from_tets(&sub_t);
    let mut cav_verts_loc: HashSet<usize> = HashSet::new();
    for (i, t) in sub_t.iter().enumerate() {
        if sub_cav[i] {
            cav_verts_loc.extend(t);
        }
    }
    let mut stitch_set = HashSet::new();
    for f in &fb_sub {
        for &v in f {
            if !cav_verts_loc.contains(&v) {
                stitch_set.insert(v);
            }
        }
    }
    let mut stitch_pre: Vec<usize> = stitch_set.iter().copied().collect();
    stitch_pre.sort_unstable();
    let stitch_global: Vec<usize> = stitch_pre.iter().map(|&v| roi_used[used_roi_nodes[v]]).collect();

    let fo_cav_loc: Vec<[usize; 3]> = fo_cav
        .iter()
        .map(|f| [r2l[f[0]], r2l[f[1]], r2l[f[2]]])
        .collect();
    let (fo_cav_loc, v_cav, _) = orient_closed_surface(&sub_x, &fo_cav_loc)?;

    // 6. Assemble LocalPm, remove cav, append BCC block, constrained Delaunay fill with bisection fallback
    let mut pm = LocalPm::new(sub_x, sub_t);
    let mut old_cav_cells = 0usize;
    for (c, &is_c) in sub_cav.iter().enumerate() {
        if is_c {
            pm.delete(c);
            old_cav_cells += 1;
        }
    }
    let blk_offset = pm.pts.len();
    pm.pts.extend_from_slice(&x_blk);
    pm.n2c.resize(pm.pts.len(), HashSet::new());
    for t in &t_blk {
        pm.add([t[0] + blk_offset, t[1] + blk_offset, t[2] + blk_offset, t[3] + blk_offset]);
    }

    let mut cav_set: HashSet<[usize; 3]> = fo_cav_loc.iter().map(|f| sort3(f[0], f[1], f[2])).collect();
    let mut blk_back: HashSet<[usize; 3]> = fo_blk
        .iter()
        .map(|f| sort3(f[0] + blk_offset, f[1] + blk_offset, f[2] + blk_offset))
        .collect();

    let mut blk_edge_splits = 0usize;
    let mut cav_edge_splits = 0usize;
    let mut sk_fill = Vec::new();
    let mut converged = false;

    for _rnd in 0..25 {
        let mut s_shell: Vec<[usize; 3]> = cav_set.union(&blk_back).copied().collect();
        s_shell.sort_unstable();
        let mut pt_set = HashSet::new();
        for f in &s_shell {
            pt_set.extend(f);
        }
        let mut u_pts: Vec<usize> = pt_set.into_iter().collect();
        u_pts.sort_unstable();
        let mut g2l: HashMap<usize, usize> = HashMap::with_capacity(u_pts.len());
        let mut loc_pts = Vec::with_capacity(u_pts.len());
        for (li, &gi) in u_pts.iter().enumerate() {
            g2l.insert(gi, li);
            loc_pts.push(pm.pts[gi]);
        }
        let cons_loc: HashSet<[usize; 3]> = s_shell
            .iter()
            .map(|f| sort3(g2l[&f[0]], g2l[&f[1]], g2l[&f[2]]))
            .collect();
        let mut s_tets = delaunay_3d(&loc_pts, prm.seed.wrapping_add(_rnd as u64));

        let present_faces = |tets: &[[usize; 4]]| -> HashSet<[usize; 3]> {
            let mut df = HashSet::with_capacity(tets.len() * 2);
            for t in tets {
                for fi in FACES {
                    df.insert(sort3(t[fi[0]], t[fi[1]], t[fi[2]]));
                }
            }
            df
        };
        let mut df = present_faces(&s_tets);
        let missing: Vec<[usize; 3]> = cons_loc.iter().copied().filter(|f| !df.contains(f)).collect();
        if !missing.is_empty() {
            let (rec_tets, _) = recover_faces(&loc_pts, s_tets, &cons_loc, &missing);
            s_tets = rec_tets;
            df = present_faces(&s_tets);
        }
        let missing_g: Vec<[usize; 3]> = s_shell
            .iter()
            .copied()
            .filter(|f| !df.contains(&sort3(g2l[&f[0]], g2l[&f[1]], g2l[&f[2]])))
            .collect();
        if std::env::var_os("RUSTMSPT_DEBUG_LC").is_some() {
            eprintln!(
                "[local_cisamr] rnd={_rnd} pts={} tets={} missing_after_rec={} blk_splits={blk_edge_splits} cav_splits={cav_edge_splits}",
                u_pts.len(),
                s_tets.len(),
                missing_g.len()
            );
        }

        if !missing_g.is_empty() {
            let mut blk_edges = HashSet::new();
            for f in &blk_back {
                blk_edges.insert(sort2(f[0], f[1]));
                blk_edges.insert(sort2(f[1], f[2]));
                blk_edges.insert(sort2(f[2], f[0]));
            }
            let mut cav_edges = HashSet::new();
            for f in &cav_set {
                cav_edges.insert(sort2(f[0], f[1]));
                cav_edges.insert(sort2(f[1], f[2]));
                cav_edges.insert(sort2(f[2], f[0]));
            }
            let mut todo = HashSet::new();
            for f in &missing_g {
                let es = [sort2(f[0], f[1]), sort2(f[1], f[2]), sort2(f[2], f[0])];
                if let Some(&best_e) = es
                    .iter()
                    .max_by(|&&ea, &&eb| norm3(&sub3(&pm.pts[ea[0]], &pm.pts[ea[1]])).total_cmp(&norm3(&sub3(&pm.pts[eb[0]], &pm.pts[eb[1]]))))
                {
                    todo.insert(best_e);
                }
            }
            let mut split_done = false;
            let mut todo_vec: Vec<[usize; 2]> = todo.into_iter().collect();
            todo_vec.sort_unstable();
            for e in todo_vec {
                let (a, b) = (e[0], e[1]);
                if blk_edges.contains(&e) {
                    let mid = [
                        0.5 * (pm.pts[a][0] + pm.pts[b][0]),
                        0.5 * (pm.pts[a][1] + pm.pts[b][1]),
                        0.5 * (pm.pts[a][2] + pm.pts[b][2]),
                    ];
                    let k_new = pm.split_edge(a, b, mid);
                    let inc_f: Vec<[usize; 3]> = blk_back
                        .iter()
                        .copied()
                        .filter(|f| f.contains(&a) && f.contains(&b))
                        .collect();
                    for f in inc_f {
                        blk_back.remove(&f);
                        let o = *f.iter().find(|&&x| x != a && x != b).unwrap();
                        blk_back.insert(sort3(a, k_new, o));
                        blk_back.insert(sort3(k_new, b, o));
                    }
                    blk_edge_splits += 1;
                    split_done = true;
                } else if cav_edges.contains(&e) && !stitch_set.contains(&a) && !stitch_set.contains(&b) {
                    let mid = [
                        0.5 * (pm.pts[a][0] + pm.pts[b][0]),
                        0.5 * (pm.pts[a][1] + pm.pts[b][1]),
                        0.5 * (pm.pts[a][2] + pm.pts[b][2]),
                    ];
                    let k_new = pm.split_edge(a, b, mid);
                    let inc_f: Vec<[usize; 3]> = cav_set
                        .iter()
                        .copied()
                        .filter(|f| f.contains(&a) && f.contains(&b))
                        .collect();
                    for f in inc_f {
                        cav_set.remove(&f);
                        let o = *f.iter().find(|&&x| x != a && x != b).unwrap();
                        cav_set.insert(sort3(a, k_new, o));
                        cav_set.insert(sort3(k_new, b, o));
                    }
                    cav_edge_splits += 1;
                    split_done = true;
                }
            }
            if split_done {
                continue;
            }
            return Err(RustMsptError::InvalidConfig(format!(
                "y_cavity_build: {} missing faces could not be split",
                missing_g.len()
            )));
        }

        // Filter interior components between S_blk and S_cav
        let s_global: Vec<[usize; 4]> = s_tets
            .into_iter()
            .map(|t| [u_pts[t[0]], u_pts[t[1]], u_pts[t[2]], u_pts[t[3]]])
            .collect();
        let shell_set_g: HashSet<[usize; 3]> = s_shell.into_iter().collect();
        let mut f_adj: HashMap<[usize; 3], Vec<usize>> = HashMap::with_capacity(s_global.len() * 2);
        for (tid, t) in s_global.iter().enumerate() {
            for fi in FACES {
                let fk = sort3(t[fi[0]], t[fi[1]], t[fi[2]]);
                if !shell_set_g.contains(&fk) {
                    f_adj.entry(fk).or_default().push(tid);
                }
            }
        }
        let mut comp = vec![usize::MAX; s_global.len()];
        let mut comps: Vec<Vec<usize>> = Vec::new();
        for s in 0..s_global.len() {
            if comp[s] != usize::MAX {
                continue;
            }
            let cid = comps.len();
            comp[s] = cid;
            let mut mem = Vec::new();
            let mut st = vec![s];
            while let Some(q) = st.pop() {
                mem.push(q);
                let t = s_global[q];
                for fi in FACES {
                    let fk = sort3(t[fi[0]], t[fi[1]], t[fi[2]]);
                    if let Some(nbs) = f_adj.get(&fk) {
                        for &nb in nbs {
                            if comp[nb] == usize::MAX {
                                comp[nb] = cid;
                                st.push(nb);
                            }
                        }
                    }
                }
            }
            comps.push(mem);
        }

        let fo_blk_loc: Vec<[usize; 3]> = fo_blk
            .iter()
            .map(|f| [f[0] + blk_offset, f[1] + blk_offset, f[2] + blk_offset])
            .collect();
        let vols: Vec<f64> = s_global
            .iter()
            .map(|t| volume(&[pm.pts[t[0]], pm.pts[t[1]], pm.pts[t[2]], pm.pts[t[3]]]).abs())
            .collect();
        let mut kept = Vec::new();
        for mem in comps {
            let &best_t = mem.iter().max_by(|&&a, &&b| vols[a].total_cmp(&vols[b])).unwrap();
            let t = s_global[best_t];
            let g = [
                0.25 * (pm.pts[t[0]][0] + pm.pts[t[1]][0] + pm.pts[t[2]][0] + pm.pts[t[3]][0]),
                0.25 * (pm.pts[t[0]][1] + pm.pts[t[1]][1] + pm.pts[t[2]][1] + pm.pts[t[3]][1]),
                0.25 * (pm.pts[t[0]][2] + pm.pts[t[1]][2] + pm.pts[t[2]][2] + pm.pts[t[3]][2]),
            ];
            let in_cav = winding_point(&pm.pts, &fo_cav_loc, &g).abs() > 0.5;
            let in_blk = winding_point(&pm.pts, &fo_blk_loc, &g).abs() > 0.5;
            if in_cav && !in_blk {
                kept.extend(mem);
            }
        }
        let v_fill: f64 = kept.iter().map(|&c| vols[c]).sum();
        let v_target = v_cav - v_blk;
        if (v_fill - v_target).abs() > 1e-4 * v_cav.max(1.0) {
            return Err(RustMsptError::InvalidConfig(format!(
                "annulus fill volume {v_fill:.6e} != target {v_target:.6e}"
            )));
        }

        // Sliver guard (volume <= 1e-12 * h^3)
        let sliver_thr = 1e-12 * prm.h.powi(3);
        let slivers: Vec<usize> = kept.iter().copied().filter(|&c| vols[c] <= sliver_thr).collect();
        if std::env::var_os("RUSTMSPT_DEBUG_LC").is_some() {
            eprintln!(
                "[local_cisamr] rnd={_rnd} kept={} slivers={} v_fill={v_fill:.6e} v_target={v_target:.6e}",
                kept.len(),
                slivers.len()
            );
        }
        if !slivers.is_empty() {
            let mut blk_edges = HashSet::new();
            for f in &blk_back {
                blk_edges.insert(sort2(f[0], f[1]));
                blk_edges.insert(sort2(f[1], f[2]));
                blk_edges.insert(sort2(f[2], f[0]));
            }
            let mut cav_edges = HashSet::new();
            for f in &cav_set {
                cav_edges.insert(sort2(f[0], f[1]));
                cav_edges.insert(sort2(f[1], f[2]));
                cav_edges.insert(sort2(f[2], f[0]));
            }
            let mut todo = HashSet::new();
            for c in slivers {
                let t = s_global[c];
                let mut best_e: Option<[usize; 2]> = None;
                let mut best_l = -1.0_f64;
                for i in 0..4 {
                    for j in (i + 1)..4 {
                        let e = sort2(t[i], t[j]);
                        if blk_edges.contains(&e) || (cav_edges.contains(&e) && !stitch_set.contains(&e[0]) && !stitch_set.contains(&e[1])) {
                            let el = norm3(&sub3(&pm.pts[e[0]], &pm.pts[e[1]]));
                            if el > best_l {
                                best_l = el;
                                best_e = Some(e);
                            }
                        }
                    }
                }
                if let Some(e) = best_e {
                    todo.insert(e);
                }
            }
            if !todo.is_empty() {
                let mut todo_vec: Vec<[usize; 2]> = todo.into_iter().collect();
                todo_vec.sort_unstable();
                for e in todo_vec {
                    let (a, b) = (e[0], e[1]);
                    let mid = [
                        0.5 * (pm.pts[a][0] + pm.pts[b][0]),
                        0.5 * (pm.pts[a][1] + pm.pts[b][1]),
                        0.5 * (pm.pts[a][2] + pm.pts[b][2]),
                    ];
                    let k_new = pm.split_edge(a, b, mid);
                    if blk_edges.contains(&e) {
                        let inc_f: Vec<[usize; 3]> = blk_back.iter().copied().filter(|f| f.contains(&a) && f.contains(&b)).collect();
                        for f in inc_f {
                            blk_back.remove(&f);
                            let o = *f.iter().find(|&&x| x != a && x != b).unwrap();
                            blk_back.insert(sort3(a, k_new, o));
                            blk_back.insert(sort3(k_new, b, o));
                        }
                        blk_edge_splits += 1;
                    } else {
                        let inc_f: Vec<[usize; 3]> = cav_set.iter().copied().filter(|f| f.contains(&a) && f.contains(&b)).collect();
                        for f in inc_f {
                            cav_set.remove(&f);
                            let o = *f.iter().find(|&&x| x != a && x != b).unwrap();
                            cav_set.insert(sort3(a, k_new, o));
                            cav_set.insert(sort3(k_new, b, o));
                        }
                        cav_edge_splits += 1;
                    }
                }
                continue;
            }
        }

        sk_fill = kept.into_iter().map(|c| s_global[c]).collect();
        converged = true;
        break;
    }

    if !converged {
        return Err(RustMsptError::InvalidConfig(
            "y_cavity_build annulus fill did not converge after 25 rounds".into(),
        ));
    }
    let fill_cells = sk_fill.len();
    for t in sk_fill {
        pm.add(t);
    }
    let (x_loc, t_loc, loc_map) = pm.compact();
    for (cid, t) in t_loc.iter().enumerate() {
        let v = volume(&[x_loc[t[0]], x_loc[t[1]], x_loc[t[2]], x_loc[t[3]]]);
        if v <= 0.0 {
            return Err(RustMsptError::InvalidConfig(format!(
                "non-positive tet {cid} in y_cavity_build output (vol={v})"
            )));
        }
    }

    // Identify BCC block cells via topological flood-fill inside ~blk_back_loc
    let blk_back_loc: HashSet<[usize; 3]> = blk_back
        .iter()
        .map(|f| sort3(loc_map[f[0]], loc_map[f[1]], loc_map[f[2]]))
        .collect();
    let mut xb_lo = [f64::INFINITY; 3];
    let mut xb_hi = [f64::NEG_INFINITY; 3];
    for p in &x_blk {
        for k in 0..3 {
            xb_lo[k] = xb_lo[k].min(p[k]);
            xb_hi[k] = xb_hi[k].max(p[k]);
        }
    }
    let cand_blk: Vec<usize> = t_loc
        .iter()
        .enumerate()
        .filter_map(|(cid, t)| {
            let g = [
                0.25 * (x_loc[t[0]][0] + x_loc[t[1]][0] + x_loc[t[2]][0] + x_loc[t[3]][0]),
                0.25 * (x_loc[t[0]][1] + x_loc[t[1]][1] + x_loc[t[2]][1] + x_loc[t[3]][1]),
                0.25 * (x_loc[t[0]][2] + x_loc[t[1]][2] + x_loc[t[2]][2] + x_loc[t[3]][2]),
            ];
            if g[0] >= xb_lo[0] - 1e-6 && g[0] <= xb_hi[0] + 1e-6 && g[1] >= xb_lo[1] - 1e-6 && g[1] <= xb_hi[1] + 1e-6 && g[2] >= xb_lo[2] - 1e-6 && g[2] <= xb_hi[2] + 1e-6 {
                Some(cid)
            } else {
                None
            }
        })
        .collect();

    let mut near_order = cand_blk.clone();
    near_order.sort_by(|&a, &b| {
        let ga = [
            0.25 * (x_loc[t_loc[a][0]][0] + x_loc[t_loc[a][1]][0] + x_loc[t_loc[a][2]][0] + x_loc[t_loc[a][3]][0]),
            0.25 * (x_loc[t_loc[a][0]][1] + x_loc[t_loc[a][1]][1] + x_loc[t_loc[a][2]][1] + x_loc[t_loc[a][3]][1]),
            0.25 * (x_loc[t_loc[a][0]][2] + x_loc[t_loc[a][1]][2] + x_loc[t_loc[a][2]][2] + x_loc[t_loc[a][3]][2]),
        ];
        let gb = [
            0.25 * (x_loc[t_loc[b][0]][0] + x_loc[t_loc[b][1]][0] + x_loc[t_loc[b][2]][0] + x_loc[t_loc[b][3]][0]),
            0.25 * (x_loc[t_loc[b][0]][1] + x_loc[t_loc[b][1]][1] + x_loc[t_loc[b][2]][1] + x_loc[t_loc[b][3]][1]),
            0.25 * (x_loc[t_loc[b][0]][2] + x_loc[t_loc[b][1]][2] + x_loc[t_loc[b][2]][2] + x_loc[t_loc[b][3]][2]),
        ];
        norm3(&sub3(&ga, &sc)).total_cmp(&norm3(&sub3(&gb, &sc)))
    });
    let mut seed_cid = None;
    for &cid in near_order.iter().take(64) {
        let t = t_loc[cid];
        let g = [
            0.25 * (x_loc[t[0]][0] + x_loc[t[1]][0] + x_loc[t[2]][0] + x_loc[t[3]][0]),
            0.25 * (x_loc[t[0]][1] + x_loc[t[1]][1] + x_loc[t[2]][1] + x_loc[t[3]][1]),
            0.25 * (x_loc[t[0]][2] + x_loc[t[1]][2] + x_loc[t[2]][2] + x_loc[t[3]][2]),
        ];
        if winding_point(&x_blk, &fo_blk, &g).abs() > 0.5 {
            seed_cid = Some(cid);
            break;
        }
    }
    let seed_cid = seed_cid.ok_or_else(|| RustMsptError::InvalidConfig("failed to locate seed inside BCC block".into()))?;

    let mut f_own: HashMap<[usize; 3], Vec<usize>> = HashMap::with_capacity(cand_blk.len() * 2);
    for &cid in &cand_blk {
        let t = t_loc[cid];
        for fi in FACES {
            let fk = sort3(t[fi[0]], t[fi[1]], t[fi[2]]);
            if !blk_back_loc.contains(&fk) {
                f_own.entry(fk).or_default().push(cid);
            }
        }
    }
    let mut blk_seen = HashSet::new();
    let mut block_cells = Vec::new();
    blk_seen.insert(seed_cid);
    let mut st = vec![seed_cid];
    while let Some(cur) = st.pop() {
        block_cells.push(cur);
        let t = t_loc[cur];
        for fi in FACES {
            let fk = sort3(t[fi[0]], t[fi[1]], t[fi[2]]);
            if blk_back_loc.contains(&fk) {
                continue;
            }
            if let Some(nbs) = f_own.get(&fk) {
                for &nb in nbs {
                    if blk_seen.insert(nb) {
                        st.push(nb);
                    }
                }
            }
        }
    }
    block_cells.sort_unstable();

    let stitch_fixed: Vec<usize> = stitch_pre.iter().map(|&v| loc_map[v]).collect();
    let stats = YStats {
        roi_nodes: x_roi.len(),
        roi_tets: t_roi.len(),
        pore_component: p_comp,
        pore_wall_faces: fb_pore.len(),
        d_cav_um: d_cav,
        old_cav_cells,
        bcc_block_cells: block_cells.len(),
        fill_cells,
        snapped_fork,
        snapped_sheet,
        snap_rejected,
        bnd_smoothed,
        blk_edge_splits,
        cav_edge_splits,
        sub_cells: t_loc.len(),
        sub_nodes: x_loc.len(),
    };
    Ok(YResult {
        sub_points: x_loc,
        sub_tets: t_loc,
        block_cells,
        stitch_fixed,
        stitch_global,
        outer_kept_cells,
        stats,
    })
}

#[derive(Debug, Clone, Copy)]
pub struct ConformParams {
    pub h: f64,
    pub rounds: usize,
    pub smooth_iters: usize,
    pub max_ar: f64,
    pub min_dihedral: f64,
}

impl Default for ConformParams {
    fn default() -> Self {
        Self {
            h: 0.75,
            rounds: 12,
            smooth_iters: 4,
            max_ar: 12.0,
            min_dihedral: 3.0,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct ConformStats {
    pub bridge_edges_split: usize,
    pub cut_nodes: usize,
    pub fork_nodes: usize,
    pub rim_nodes: usize,
    pub sheet_nodes: usize,
    pub dist_med_um: f64,
    pub dist_p90_um: f64,
    pub dist_max_um: f64,
    pub frac_gt_002h: f64,
    pub inverted_after: usize,
}

#[derive(Debug, Clone)]
pub struct ConformResult {
    pub points: Vec<[f64; 3]>,
    pub tets: Vec<[usize; 4]>,
    pub stats: ConformStats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CutNodeKind {
    Fixed,
    Fork,
    Rim,
    Sheet,
}

// AI-FUNC-SUMMARY:
// Purpose: Split bulk bridging edges connecting distinct vertices of `cut_faces`, project cut vertices onto smooth `sheet`/`curves`/`folds`, and apply quality-guarded tangential Taubin smoothing + 2-ring bulk Smart-Laplacian relaxation.
pub fn conform_layer_mesh(
    pts: &[[f64; 3]],
    tets: &[[usize; 4]],
    cut_faces: &[[usize; 3]],
    sv: &[[f64; 3]],
    sf: &[[usize; 3]],
    fixed_nodes: &[usize],
    cv: Option<&[[f64; 3]]>,
    cl: Option<&[[usize; 2]]>,
    fv: Option<&[[f64; 3]]>,
    fl: Option<&[[usize; 2]]>,
    prm: &ConformParams,
) -> Result<ConformResult> {
    if cut_faces.is_empty() || sv.is_empty() || sf.is_empty() {
        return Err(RustMsptError::InvalidConfig(
            "conform_layer_mesh requires non-empty cut_faces and sheet".into(),
        ));
    }

    let mut x = pts.to_vec();
    let mut live_tets: Vec<[usize; 4]> = tets.to_vec();
    let mut dead = vec![false; live_tets.len()];
    let mut v2t: Vec<Vec<usize>> = vec![Vec::new(); x.len()];
    for (cid, t) in live_tets.iter().enumerate() {
        for &v in t {
            v2t[v].push(cid);
        }
    }

    let fixed_set: HashSet<usize> = fixed_nodes.iter().copied().collect();
    let mut cut_v_set: HashSet<usize> = HashSet::new();
    let mut cut_edges: HashMap<[usize; 2], usize> = HashMap::new();
    for f in cut_faces {
        for i in 0..3 {
            cut_v_set.insert(f[i]);
            let e = sort2(f[i], f[(i + 1) % 3]);
            *cut_edges.entry(e).or_default() += 1;
        }
    }

    // 1. Collect & split bulk bridging edges (a, b in cut_v_set, not in cut_edges)
    let mut bridge_edges: HashSet<[usize; 2]> = HashSet::new();
    for t in tets {
        for i in 0..4 {
            for j in (i + 1)..4 {
                let a = t[i];
                let b = t[j];
                if cut_v_set.contains(&a)
                    && cut_v_set.contains(&b)
                    && !fixed_set.contains(&a)
                    && !fixed_set.contains(&b)
                {
                    let e = sort2(a, b);
                    if !cut_edges.contains_key(&e) {
                        bridge_edges.insert(e);
                    }
                }
            }
        }
    }
    let mut bridges: Vec<[usize; 2]> = bridge_edges.into_iter().collect();
    bridges.sort_by(|&e1, &e2| {
        let l1 = norm3(&sub3(&x[e1[0]], &x[e1[1]]));
        let l2 = norm3(&sub3(&x[e2[0]], &x[e2[1]]));
        l2.total_cmp(&l1).then_with(|| e1.cmp(&e2))
    });

    let mut bridge_edges_split = 0usize;
    for e in bridges {
        let [a, b] = e;
        let b_set: HashSet<usize> = v2t[b].iter().copied().collect();
        let mut inc = Vec::new();
        for &cid in &v2t[a] {
            if !dead[cid] && b_set.contains(&cid) {
                inc.push(cid);
            }
        }
        if inc.is_empty() {
            continue;
        }
        let m_pt = [
            0.5 * (x[a][0] + x[b][0]),
            0.5 * (x[a][1] + x[b][1]),
            0.5 * (x[a][2] + x[b][2]),
        ];
        let m_id = x.len();
        x.push(m_pt);
        v2t.push(Vec::new());
        bridge_edges_split += 1;

        for cid in inc {
            dead[cid] = true;
            let orig = live_tets[cid];
            let mut t1 = orig;
            let mut t2 = orig;
            for k in 0..4 {
                if t1[k] == b {
                    t1[k] = m_id;
                }
                if t2[k] == a {
                    t2[k] = m_id;
                }
            }
            for mut child in [t1, t2] {
                if volume(&[x[child[0]], x[child[1]], x[child[2]], x[child[3]]]) < 0.0 {
                    child.swap(0, 1);
                }
                let new_cid = live_tets.len();
                live_tets.push(child);
                dead.push(false);
                for &v in &child {
                    v2t[v].push(new_cid);
                }
            }
        }
    }

    // Compact live tets and rebuild v2t cleanly
    let mut t_work: Vec<[usize; 4]> = Vec::with_capacity(live_tets.len());
    for (cid, &is_dead) in dead.iter().enumerate() {
        if !is_dead {
            t_work.push(live_tets[cid]);
        }
    }
    let n_pts = x.len();
    let mut v2t_live: Vec<Vec<usize>> = vec![Vec::new(); n_pts];
    let mut v_adj_set: Vec<HashSet<usize>> = vec![HashSet::new(); n_pts];
    for (cid, t) in t_work.iter().enumerate() {
        for i in 0..4 {
            v2t_live[t[i]].push(cid);
            for j in (i + 1)..4 {
                v_adj_set[t[i]].insert(t[j]);
                v_adj_set[t[j]].insert(t[i]);
            }
        }
    }
    let v_adj: Vec<Vec<usize>> = v_adj_set
        .into_iter()
        .map(|s| {
            let mut v: Vec<usize> = s.into_iter().collect();
            v.sort_unstable();
            v
        })
        .collect();

    // 2. Build target BVHs
    let flat_sv: Vec<f64> = sv.iter().flatten().copied().collect();
    let flat_sf: Vec<u32> = sf.iter().flatten().map(|&v| v as u32).collect();
    let prims_s = Primitives::new(Kind::Triangles, &flat_sv, &flat_sf)?;
    let bvh_s = PrimBvh::build(&prims_s);

    let bvh_c_pair = if let (Some(cv_), Some(cl_)) = (cv, cl) {
        if !cl_.is_empty() {
            let flat_cv: Vec<f64> = cv_.iter().flatten().copied().collect();
            let flat_cl: Vec<u32> = cl_.iter().flatten().map(|&v| v as u32).collect();
            let p = Primitives::new(Kind::Segments, &flat_cv, &flat_cl)?;
            let b = PrimBvh::build(&p);
            Some((p, b))
        } else {
            None
        }
    } else {
        None
    };

    let bvh_f_pair = if let (Some(fv_), Some(fl_)) = (fv, fl) {
        if !fl_.is_empty() {
            let flat_fv: Vec<f64> = fv_.iter().flatten().copied().collect();
            let flat_fl: Vec<u32> = fl_.iter().flatten().map(|&v| v as u32).collect();
            let p = Primitives::new(Kind::Segments, &flat_fv, &flat_fl)?;
            let b = PrimBvh::build(&p);
            Some((p, b))
        } else {
            None
        }
    } else {
        None
    };

    // 3. Classify V_cut vertices & graph neighborhoods
    let mut cut_adj: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut yline_adj: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut rim_adj: HashMap<usize, Vec<usize>> = HashMap::new();
    for (&[a, b], &cnt) in &cut_edges {
        cut_adj.entry(a).or_default().push(b);
        cut_adj.entry(b).or_default().push(a);
        if cnt >= 3 {
            yline_adj.entry(a).or_default().push(b);
            yline_adj.entry(b).or_default().push(a);
        } else if cnt == 1 {
            rim_adj.entry(a).or_default().push(b);
            rim_adj.entry(b).or_default().push(a);
        }
    }

    let mut cut_nodes: Vec<usize> = cut_v_set.iter().copied().collect();
    cut_nodes.sort_unstable();
    let mut kind_map: HashMap<usize, CutNodeKind> = HashMap::with_capacity(cut_nodes.len());
    let mut fork_nodes = Vec::new();
    let mut rim_nodes = Vec::new();
    let mut sheet_nodes = Vec::new();

    for &v in &cut_nodes {
        if fixed_set.contains(&v) {
            kind_map.insert(v, CutNodeKind::Fixed);
        } else if yline_adj.contains_key(&v) {
            kind_map.insert(v, CutNodeKind::Fork);
            fork_nodes.push(v);
        } else if rim_adj.contains_key(&v) {
            kind_map.insert(v, CutNodeKind::Rim);
            rim_nodes.push(v);
        } else {
            kind_map.insert(v, CutNodeKind::Sheet);
            sheet_nodes.push(v);
        }
    }

    // 4. Identify 2-ring bulk_relax vertices (excluding V_cut and fixed_set)
    let mut ring1: HashSet<usize> = HashSet::new();
    for &v in &cut_nodes {
        for &nb in &v_adj[v] {
            if !cut_v_set.contains(&nb) && !fixed_set.contains(&nb) {
                ring1.insert(nb);
            }
        }
    }
    let mut ring2: HashSet<usize> = ring1.clone();
    for &v in &ring1 {
        for &nb in &v_adj[v] {
            if !cut_v_set.contains(&nb) && !fixed_set.contains(&nb) {
                ring2.insert(nb);
            }
        }
    }
    let mut bulk_relax: Vec<usize> = ring2.into_iter().collect();
    bulk_relax.sort_unstable();

    // 5. Quality-guarded move helper
    let try_move = |x: &mut [[f64; 3]], v: usize, target: [f64; 3], ar_lim: f64, dm_lim: f64| -> bool {
        if v2t_live[v].is_empty() {
            x[v] = target;
            return true;
        }
        let old = x[v];
        let mut old_worst_ar = 0.0_f64;
        let mut old_min_dm = 180.0_f64;
        for &cid in &v2t_live[v] {
            let t = t_work[cid];
            let ex = exact(&[x[t[0]], x[t[1]], x[t[2]], x[t[3]]]);
            if ex.v > 0.0 {
                old_worst_ar = old_worst_ar.max(ex.ar);
                old_min_dm = old_min_dm.min(ex.dmin);
            } else {
                old_worst_ar = f64::INFINITY;
            }
        }
        let ar_cap = if old_worst_ar.is_finite() {
            old_worst_ar.max(ar_lim)
        } else {
            ar_lim
        };
        let dm_floor = old_min_dm.min(dm_lim);

        for frac in [1.0, 0.75, 0.5, 0.25, 0.125] {
            x[v] = [
                old[0] + frac * (target[0] - old[0]),
                old[1] + frac * (target[1] - old[1]),
                old[2] + frac * (target[2] - old[2]),
            ];
            let mut ok = true;
            for &cid in &v2t_live[v] {
                let t = t_work[cid];
                let ex = exact(&[x[t[0]], x[t[1]], x[t[2]], x[t[3]]]);
                if ex.v <= 1e-12 || !ex.ar.is_finite() || ex.ar > ar_cap || ex.dmin < dm_floor {
                    ok = false;
                    break;
                }
            }
            if ok {
                return true;
            }
        }
        x[v] = old;
        false
    };

    let project_target = |v: usize, pos: [f64; 3]| -> [f64; 3] {
        match kind_map.get(&v).copied().unwrap_or(CutNodeKind::Fixed) {
            CutNodeKind::Fork => {
                if let Some((ref pc, ref bc)) = bvh_c_pair {
                    let (_, q_c, d_c) = bc.nearest(pc, &pos, None);
                    if d_c <= 1.2 * prm.h {
                        return q_c;
                    }
                }
                let (_, q_s, _) = bvh_s.nearest(&prims_s, &pos, None);
                q_s
            }
            CutNodeKind::Rim => {
                if let Some((ref pf, ref bf)) = bvh_f_pair {
                    let (_, q_f, d_f) = bf.nearest(pf, &pos, None);
                    if d_f <= 1.2 * prm.h {
                        return q_f;
                    }
                }
                let (_, q_s, _) = bvh_s.nearest(&prims_s, &pos, None);
                q_s
            }
            CutNodeKind::Sheet => {
                let (_, q_s, _) = bvh_s.nearest(&prims_s, &pos, None);
                q_s
            }
            CutNodeKind::Fixed => pos,
        }
    };

    let relax_bulk = |x: &mut [[f64; 3]], passes: usize| {
        for _ in 0..passes {
            for &v in &bulk_relax {
                let nbs = &v_adj[v];
                if nbs.is_empty() {
                    continue;
                }
                let mut avg = [0.0_f64; 3];
                for &u in nbs {
                    avg[0] += x[u][0];
                    avg[1] += x[u][1];
                    avg[2] += x[u][2];
                }
                let inv = 1.0 / (nbs.len() as f64);
                let tgt = [avg[0] * inv, avg[1] * inv, avg[2] * inv];
                try_move(x, v, tgt, 5.0, prm.min_dihedral);
            }
        }
    };

    // 6. Coupled bulk relaxation + projection + tangential Taubin smoothing
    for _round in 0..prm.rounds {
        relax_bulk(&mut x, 2);

        for group in [&fork_nodes, &sheet_nodes, &rim_nodes] {
            for &v in group {
                let tgt = project_target(v, x[v]);
                try_move(&mut x, v, tgt, prm.max_ar, prm.min_dihedral);
            }
        }

        for _sm in 0..prm.smooth_iters {
            for (weight, is_shrink) in [(0.35_f64, true), (-0.36_f64, false)] {
                let _ = is_shrink;
                for &v in &sheet_nodes {
                    if let Some(nbs) = cut_adj.get(&v) {
                        if nbs.is_empty() {
                            continue;
                        }
                        let mut avg = [0.0_f64; 3];
                        for &u in nbs {
                            avg[0] += x[u][0];
                            avg[1] += x[u][1];
                            avg[2] += x[u][2];
                        }
                        let inv = 1.0 / (nbs.len() as f64);
                        let shift = [
                            x[v][0] + weight * (avg[0] * inv - x[v][0]),
                            x[v][1] + weight * (avg[1] * inv - x[v][1]),
                            x[v][2] + weight * (avg[2] * inv - x[v][2]),
                        ];
                        let tgt = project_target(v, shift);
                        try_move(&mut x, v, tgt, prm.max_ar, prm.min_dihedral);
                    }
                }
                for &v in &fork_nodes {
                    if let Some(nbs) = yline_adj.get(&v) {
                        if nbs.len() == 2 {
                            let avg = [
                                0.5 * (x[nbs[0]][0] + x[nbs[1]][0]),
                                0.5 * (x[nbs[0]][1] + x[nbs[1]][1]),
                                0.5 * (x[nbs[0]][2] + x[nbs[1]][2]),
                            ];
                            let shift = [
                                x[v][0] + weight * (avg[0] - x[v][0]),
                                x[v][1] + weight * (avg[1] - x[v][1]),
                                x[v][2] + weight * (avg[2] - x[v][2]),
                            ];
                            let tgt = project_target(v, shift);
                            try_move(&mut x, v, tgt, prm.max_ar, prm.min_dihedral);
                        }
                    }
                }
                if weight > 0.0 {
                    for &v in &rim_nodes {
                        if let Some(nbs) = rim_adj.get(&v) {
                            if nbs.len() == 2 {
                                let e0 = sub3(&x[nbs[0]], &x[v]);
                                let e1 = sub3(&x[nbs[1]], &x[v]);
                                let l0 = norm3(&e0);
                                let l1 = norm3(&e1);
                                if l0 > 1e-12 && l1 > 1e-12 {
                                    let cos_ang = (dot3(&e0, &e1) / (l0 * l1)).clamp(-1.0, 1.0);
                                    if cos_ang <= 130.0_f64.to_radians().cos() {
                                        // Smooth only along gentle rim (angle >= 130 deg -> cos <= cos(130 deg))
                                        let avg = [
                                            0.5 * (x[nbs[0]][0] + x[nbs[1]][0]),
                                            0.5 * (x[nbs[0]][1] + x[nbs[1]][1]),
                                            0.5 * (x[nbs[0]][2] + x[nbs[1]][2]),
                                        ];
                                        let shift = [
                                            x[v][0] + 0.20 * (avg[0] - x[v][0]),
                                            x[v][1] + 0.20 * (avg[1] - x[v][1]),
                                            x[v][2] + 0.20 * (avg[2] - x[v][2]),
                                        ];
                                        let tgt = project_target(v, shift);
                                        try_move(&mut x, v, tgt, prm.max_ar, prm.min_dihedral);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        relax_bulk(&mut x, 2);
    }

    // 7. Compute stats & enforce inv == 0
    let mut inverted_after = 0usize;
    for t in &t_work {
        if volume(&[x[t[0]], x[t[1]], x[t[2]], x[t[3]]]) <= 0.0 {
            inverted_after += 1;
        }
    }
    if inverted_after > 0 {
        return Err(RustMsptError::InvalidConfig(format!(
            "conform_layer_mesh produced {inverted_after} inverted cells"
        )));
    }

    let mut dists: Vec<f64> = cut_nodes
        .iter()
        .map(|&v| bvh_s.nearest(&prims_s, &x[v], None).2)
        .collect();
    dists.sort_by(|a, b| a.total_cmp(b));
    let n_d = dists.len();
    let dist_med_um = if n_d == 0 {
        0.0
    } else {
        dists[n_d / 2]
    };
    let dist_p90_um = if n_d == 0 {
        0.0
    } else {
        dists[((n_d as f64 * 0.90) as usize).min(n_d - 1)]
    };
    let dist_max_um = dists.last().copied().unwrap_or(0.0);
    let frac_gt_002h = if n_d == 0 {
        0.0
    } else {
        dists.iter().filter(|&&d| d > 0.02 * prm.h).count() as f64 / (n_d as f64)
    };

    Ok(ConformResult {
        points: x,
        tets: t_work,
        stats: ConformStats {
            bridge_edges_split,
            cut_nodes: cut_nodes.len(),
            fork_nodes: fork_nodes.len(),
            rim_nodes: rim_nodes.len(),
            sheet_nodes: sheet_nodes.len(),
            dist_med_um,
            dist_p90_um,
            dist_max_um,
            frac_gt_002h,
            inverted_after,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fill_shell_concentric_cubes() {
        // Outer cube [-2, 2]^3 (vol = 64), inner cube [-1, 1]^3 (vol = 8) -> fill = 56
        let pts = vec![
            // outer 0..8
            [-2.0, -2.0, -2.0], [2.0, -2.0, -2.0], [2.0, 2.0, -2.0], [-2.0, 2.0, -2.0],
            [-2.0, -2.0, 2.0], [2.0, -2.0, 2.0], [2.0, 2.0, 2.0], [-2.0, 2.0, 2.0],
            // inner 8..16 (slightly perturbed non-coplanar)
            [-1.0, -1.0, -1.0], [1.02, -1.0, -1.0], [1.0, 1.03, -1.0], [-1.0, 1.0, -1.01],
            [-1.0, -1.0, 1.02], [1.0, -1.01, 1.0], [1.01, 1.0, 1.01], [-1.0, 1.02, 1.0],
        ];
        let cube_tris = |off: usize| -> Vec<[usize; 3]> {
            vec![
                [off + 0, off + 2, off + 1], [off + 0, off + 3, off + 2],
                [off + 4, off + 5, off + 6], [off + 4, off + 6, off + 7],
                [off + 0, off + 1, off + 5], [off + 0, off + 5, off + 4],
                [off + 2, off + 3, off + 7], [off + 2, off + 7, off + 6],
                [off + 0, off + 4, off + 7], [off + 0, off + 7, off + 3],
                [off + 1, off + 2, off + 6], [off + 1, off + 6, off + 5],
            ]
        };
        let outer = cube_tris(0);
        let inner = cube_tris(8);
        let fill = fill_shell_mesh(&pts, &outer, Some(&inner), 1).expect("fill_shell failed");
        let (_, v_out, _) = orient_closed_surface(&pts, &outer).unwrap();
        let (_, v_in, _) = orient_closed_surface(&pts, &inner).unwrap();
        let v_fill: f64 = fill
            .iter()
            .map(|t| {
                let v = volume(&[pts[t[0]], pts[t[1]], pts[t[2]], pts[t[3]]]);
                assert!(v > 0.0);
                v
            })
            .sum();
        assert!((v_fill - (v_out - v_in)).abs() < 1e-8);
    }

    #[test]
    fn test_fill_shell_with_extra_nodes_micron_scale() {
        let mut pts = vec![
            [-0.3, -0.3, -0.3], [0.3, -0.3, -0.3], [0.3, 0.3, -0.3], [-0.3, 0.3, -0.3],
            [-0.3, -0.3, 0.3], [0.3, -0.3, 0.3], [0.3, 0.3, 0.3], [-0.3, 0.3, 0.3],
            [-0.1, -0.1, -0.1], [0.102, -0.1, -0.1], [0.1, 0.103, -0.1], [-0.1, 0.1, -0.101],
            [-0.1, -0.1, 0.102], [0.1, -0.101, 0.1], [0.101, 0.1, 0.101], [-0.1, 0.102, 0.1],
        ];
        let extra_coords = [
            [-0.2, 0.0, 0.0], [0.2, 0.0, 0.0],
            [0.0, -0.2, 0.0], [0.0, 0.2, 0.0],
            [0.0, 0.0, -0.2], [0.0, 0.0, 0.2],
        ];
        let extra_start = pts.len();
        pts.extend_from_slice(&extra_coords);
        let extra: Vec<usize> = (extra_start..pts.len()).collect();

        let cube_tris = |off: usize| -> Vec<[usize; 3]> {
            vec![
                [off + 0, off + 2, off + 1], [off + 0, off + 3, off + 2],
                [off + 4, off + 5, off + 6], [off + 4, off + 6, off + 7],
                [off + 0, off + 1, off + 5], [off + 0, off + 5, off + 4],
                [off + 2, off + 3, off + 7], [off + 2, off + 7, off + 6],
                [off + 0, off + 4, off + 7], [off + 0, off + 7, off + 3],
                [off + 1, off + 2, off + 6], [off + 1, off + 6, off + 5],
            ]
        };
        let outer = cube_tris(0);
        let inner = cube_tris(8);
        let res = fill_shell_mesh_ex(&pts, &outer, Some(&inner), Some(&extra), 1, true)
            .expect("fill_shell with extra_nodes failed");
        assert!(res.missing_faces.is_empty());
        let (_, v_out, _) = orient_closed_surface(&pts, &outer).unwrap();
        let (_, v_in, _) = orient_closed_surface(&pts, &inner).unwrap();
        let mut used_extra = HashSet::new();
        let mut v_fill = 0.0;
        for t in &res.fill_tets {
            let v = volume(&[pts[t[0]], pts[t[1]], pts[t[2]], pts[t[3]]]);
            assert!(v > 0.0);
            v_fill += v;
            for &nid in t {
                if extra.contains(&nid) {
                    used_extra.insert(nid);
                }
            }
        }
        assert!((v_fill - (v_out - v_in)).abs() < 1e-6);
        assert_eq!(used_extra.len(), extra.len());
    }

    #[test]
    fn test_conform_layer_smooths_jagged_sheet() {
        // Build a 2x2x2 cube split into positive tets around midplane z = 0, then perturb middle cut nodes
        let mut pts = Vec::new();
        for i in 0..=2 {
            for j in 0..=2 {
                for k in 0..=2 {
                    pts.push([i as f64, j as f64, (k as f64) - 1.0]);
                }
            }
        }
        let vid = |i: usize, j: usize, k: usize| (i * 3 + j) * 3 + k;
        let sub_tets = [
            [0, 1, 2, 6],
            [0, 2, 3, 6],
            [0, 3, 7, 6],
            [0, 7, 4, 6],
            [0, 4, 5, 6],
            [0, 5, 1, 6],
        ];
        let mut tets = Vec::new();
        for i in 0..2 {
            for j in 0..2 {
                for k in 0..2 {
                    let c = [
                        vid(i, j, k),
                        vid(i + 1, j, k),
                        vid(i + 1, j + 1, k),
                        vid(i, j + 1, k),
                        vid(i, j, k + 1),
                        vid(i + 1, j, k + 1),
                        vid(i + 1, j + 1, k + 1),
                        vid(i, j + 1, k + 1),
                    ];
                    for s in sub_tets {
                        let mut tet = [c[s[0]], c[s[1]], c[s[2]], c[s[3]]];
                        if volume(&[pts[tet[0]], pts[tet[1]], pts[tet[2]], pts[tet[3]]]) < 0.0 {
                            tet.swap(0, 1);
                        }
                        tets.push(tet);
                    }
                }
            }
        }
        // Jagged z = 0 cut interface across k = 1 layer
        let mut cut_faces = Vec::new();
        for i in 0..2 {
            for j in 0..2 {
                let a = vid(i, j, 1);
                let b = vid(i + 1, j, 1);
                let c = vid(i + 1, j + 1, 1);
                let d = vid(i, j + 1, 1);
                cut_faces.push([a, b, c]);
                cut_faces.push([a, c, d]);
            }
        }
        // Perturb center node (1,1,1) off z = 0
        let mid = vid(1, 1, 1);
        pts[mid][2] = 0.25;
        let sv = vec![[-1.0, -1.0, 0.0], [3.0, -1.0, 0.0], [3.0, 3.0, 0.0], [-1.0, 3.0, 0.0]];
        let sf = vec![[0, 1, 2], [0, 2, 3]];
        let prm = ConformParams {
            h: 1.0,
            rounds: 8,
            smooth_iters: 3,
            max_ar: 12.0,
            min_dihedral: 3.0,
        };
        let res = conform_layer_mesh(&pts, &tets, &cut_faces, &sv, &sf, &[], None, None, None, None, &prm)
            .expect("conform_layer failed");
        assert_eq!(res.stats.inverted_after, 0);
        assert!(res.stats.dist_max_um < 1e-6);
    }
}
