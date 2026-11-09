
use super::quality::{add, cross, dot, norm, scale, sub, FACES};
use crate::error::Result;
use crate::geometry::closest::{Kind, PrimBvh, Primitives};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub const FREE: u8 = 0;
pub const SLIDE: u8 = 1;
pub const LINE: u8 = 2;
pub const FIXED: u8 = 3;

// AI-FUNC-SUMMARY: Every face once as a sorted node triple with its owner cells; returns Vec<([u32; 3], Vec<u32>)> in sorted order; side effects: none.
pub fn faces_of(tets: &[[u32; 4]]) -> Vec<([u32; 3], Vec<u32>)> {
    let mut all: Vec<([u32; 3], u32)> = Vec::with_capacity(tets.len() * 4);
    for (c, t) in tets.iter().enumerate() {
        for f in &FACES {
            let mut k = [t[f[0]], t[f[1]], t[f[2]]];
            k.sort_unstable();
            all.push((k, c as u32));
        }
    }
    all.sort_unstable();
    let mut out: Vec<([u32; 3], Vec<u32>)> = Vec::new();
    for (k, c) in all {
        match out.last_mut() {
            Some((kk, v)) if *kk == k => v.push(c),
            _ => out.push((k, vec![c])),
        }
    }
    out
}

// AI-FUNC-SUMMARY: Feature faces (interfaces first, then walls), their surface index, the sorted domain pairs, owners and the count of faces held by three or more cells; carries no behaviour.
pub struct DomainSurfaces {
    pub tris: Vec<[u32; 3]>,
    pub pair_id: Vec<usize>,
    pub pairs: Vec<(i64, i64)>,
    pub owners: Vec<[i64; 2]>,
    pub nonmanifold_faces: usize,
}

// AI-FUNC-SUMMARY:
// Purpose: Feature surfaces from cell domains (remesh_lab features.domain_surfaces).
// Inputs: cells, domain per cell, fixed per node.
// Returns: DomainSurfaces: faces between two domains and single-owner faces not all fixed, labelled by (d1, d2) or (d, -1).
// Side effects: None.
// Notes: Pairs are sorted, as numpy's unique.
pub fn domain_surfaces(tets: &[[u32; 4]], domain: &[i64], fixed: &[bool]) -> DomainSurfaces {
    let faces = faces_of(tets);
    let mut tris = Vec::new();
    let mut owners = Vec::new();
    let mut keys = Vec::new();
    let mut wall_t = Vec::new();
    let mut wall_o = Vec::new();
    let mut wall_k = Vec::new();
    let mut nonmanifold = 0;
    for (f, o) in &faces {
        match o.len() {
            2 => {
                let (a, b) = (domain[o[0] as usize], domain[o[1] as usize]);
                if a != b {
                    tris.push(*f);
                    owners.push([o[0] as i64, o[1] as i64]);
                    keys.push((a.min(b), a.max(b)));
                }
            }
            1 => {
                if !(fixed[f[0] as usize] && fixed[f[1] as usize] && fixed[f[2] as usize]) {
                    wall_t.push(*f);
                    wall_o.push([o[0] as i64, -1]);
                    wall_k.push((domain[o[0] as usize], -1));
                }
            }
            _ => nonmanifold += 1,
        }
    }
    tris.extend(wall_t);
    owners.extend(wall_o);
    keys.extend(wall_k);
    let uniq: BTreeSet<(i64, i64)> = keys.iter().copied().collect();
    let pairs: Vec<(i64, i64)> = uniq.into_iter().collect();
    let idx: HashMap<(i64, i64), usize> = pairs.iter().enumerate().map(|(i, p)| (*p, i)).collect();
    let pair_id = keys.iter().map(|k| idx[k]).collect();
    DomainSurfaces { tris, pair_id, pairs, owners, nonmanifold_faces: nonmanifold }
}

// AI-FUNC-SUMMARY: Per node the sorted feature-surface indices it lies on; returns Vec<Vec<usize>>; side effects: none.
pub fn node_pairs_of(n: usize, s: &DomainSurfaces) -> Vec<Vec<usize>> {
    let mut m: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (t, &p) in s.tris.iter().zip(&s.pair_id) {
        for &v in t {
            let l = &mut m[v as usize];
            if !l.contains(&p) {
                l.push(p);
            }
        }
    }
    for l in m.iter_mut() {
        l.sort_unstable();
    }
    m
}

// AI-FUNC-SUMMARY:
// Purpose: Node classes FREE / SLIDE / FIXED and the slide surface per node.
// Inputs: positions, surfaces, node surface lists, fixed, crease angle (deg).
// Returns: (classes, slide surface or -1).
// Side effects: None.
// Notes: A node on two or more surfaces or fixed is held; a sliding node with a facet more than crease_deg off its principal normal (largest eigenvector of the mean n n^T) is held too.
pub fn node_classes(x: &[[f64; 3]], s: &DomainSurfaces, npairs: &[Vec<usize>], fixed: &[bool], crease_deg: f64) -> (Vec<u8>, Vec<i64>) {
    let n = x.len();
    let mut cls = vec![FREE; n];
    let mut slide = vec![-1i64; n];
    for v in 0..n {
        match npairs[v].len() {
            0 => {}
            1 => {
                cls[v] = SLIDE;
                slide[v] = npairs[v][0] as i64;
            }
            _ => cls[v] = FIXED,
        }
        if fixed[v] {
            cls[v] = FIXED;
        }
    }
    let nrm: Vec<[f64; 3]> = s
        .tris
        .iter()
        .map(|t| {
            let c = cross(&sub(&x[t[1] as usize], &x[t[0] as usize]), &sub(&x[t[2] as usize], &x[t[0] as usize]));
            scale(&c, 1.0 / norm(&c).max(1e-300))
        })
        .collect();
    let mut sm = vec![[0.0f64; 9]; n];
    let mut cnt = vec![0.0f64; n];
    for (t, nr) in s.tris.iter().zip(&nrm) {
        for &v in t {
            let v = v as usize;
            for a in 0..3 {
                for b in 0..3 {
                    sm[v][a * 3 + b] += nr[a] * nr[b];
                }
            }
            cnt[v] += 1.0;
        }
    }
    let mut axis = vec![[0.0f64; 3]; n];
    for v in 0..n {
        if cls[v] == SLIDE && cnt[v] > 0.0 {
            let m = nalgebra::Matrix3::from_row_slice(&sm[v]) / cnt[v];
            let e = nalgebra::SymmetricEigen::new(m);
            let mut k = 0;
            for i in 1..3 {
                if e.eigenvalues[i] > e.eigenvalues[k] {
                    k = i;
                }
            }
            let c = e.eigenvectors.column(k);
            axis[v] = [c[0], c[1], c[2]];
        }
    }
    let mut worst = vec![0.0f64; n];
    for (t, nr) in s.tris.iter().zip(&nrm) {
        for &v in t {
            let v = v as usize;
            let c = dot(nr, &axis[v]).abs().clamp(-1.0, 1.0);
            worst[v] = worst[v].max(c.acos().to_degrees());
        }
    }
    for v in 0..n {
        if cls[v] == SLIDE && cnt[v] > 0.0 && worst[v] > crease_deg {
            cls[v] = FIXED;
        }
        if cls[v] != SLIDE {
            slide[v] = -1;
        }
    }
    (cls, slide)
}

// AI-FUNC-SUMMARY: Feature-line segments, their line ids, interior line node ids, neighbours and segment degree per node; carries no behaviour.
pub struct FeatureLines {
    pub line_id: Vec<i64>,
    pub segs: Vec<[u32; 2]>,
    pub seg_id: Vec<usize>,
    pub nb: Vec<Vec<u32>>,
    pub seg_deg: Vec<u32>,
}

// AI-FUNC-SUMMARY:
// Purpose: Feature lines: edges of feature faces shared by two or more surfaces (remesh_lab features.feature_lines).
// Inputs: node count, surfaces, fixed.
// Returns: FeatureLines; a node is an interior line node with exactly two segments of one surface set and not fixed.
// Side effects: None.
// Notes: Line ids index the surface sets sorted lexicographically.
pub fn feature_lines(n: usize, s: &DomainSurfaces, fixed: &[bool]) -> FeatureLines {
    let mut e: BTreeMap<(u32, u32), BTreeSet<usize>> = BTreeMap::new();
    for (t, &p) in s.tris.iter().zip(&s.pair_id) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[0], t[2])] {
            e.entry((a.min(b), a.max(b))).or_default().insert(p);
        }
    }
    let mut segs = Vec::new();
    let mut segkey: Vec<Vec<usize>> = Vec::new();
    for ((a, b), ps) in e {
        if ps.len() >= 2 {
            segs.push([a, b]);
            segkey.push(ps.into_iter().collect());
        }
    }
    let mut deg = vec![0u32; n];
    let mut keys_at: Vec<Option<Vec<usize>>> = vec![None; n];
    let mut ok = vec![true; n];
    for (sg, k) in segs.iter().zip(&segkey) {
        for &v in sg {
            let v = v as usize;
            deg[v] += 1;
            match &keys_at[v] {
                None => keys_at[v] = Some(k.clone()),
                Some(kk) if kk != k => ok[v] = false,
                _ => {}
            }
        }
    }
    let keysets: BTreeSet<Vec<usize>> = segkey.iter().cloned().collect();
    let kid: HashMap<Vec<usize>, usize> = keysets.iter().enumerate().map(|(i, k)| (k.clone(), i)).collect();
    let seg_id = segkey.iter().map(|k| kid[k]).collect();
    let mut line_id = vec![-1i64; n];
    for v in 0..n {
        if deg[v] == 2 && ok[v] && !fixed[v] {
            line_id[v] = kid[keys_at[v].as_ref().unwrap()] as i64;
        }
    }
    let mut nb: Vec<Vec<u32>> = vec![Vec::new(); n];
    for sg in &segs {
        nb[sg[0] as usize].push(sg[1]);
        nb[sg[1] as usize].push(sg[0]);
    }
    FeatureLines { line_id, segs, seg_id, nb, seg_deg: deg }
}

// AI-FUNC-SUMMARY: Closest-point set over fixed triangles or segments (the original surfaces / lines) with area-weighted node normals; carries the BVH.
pub struct ProjSet {
    prims: Primitives,
    bvh: PrimBvh,
    pub node_normal: Vec<[f64; 3]>,
}

impl ProjSet {
    // AI-FUNC-SUMMARY: Build a closest-point set over triangles and their unit area-weighted node normals; returns Result<ProjSet>; side effects: none.
    pub fn triangles(x: &[[f64; 3]], tris: &[[u32; 3]]) -> Result<Self> {
        let (verts, corners, map) = compact(x, tris.iter().flat_map(|t| t.iter().copied()));
        let prims = Primitives::new(Kind::Triangles, &verts, &corners)?;
        let bvh = PrimBvh::build(&prims);
        let mut nn = vec![[0.0f64; 3]; x.len()];
        for t in tris {
            let c = cross(&sub(&x[t[1] as usize], &x[t[0] as usize]), &sub(&x[t[2] as usize], &x[t[0] as usize]));
            for &v in t {
                nn[v as usize] = add(&nn[v as usize], &c);
            }
        }
        for v in nn.iter_mut() {
            let l = norm(v);
            *v = if l > 0.0 { scale(v, 1.0 / l) } else { [0.0; 3] };
        }
        let _ = map;
        Ok(Self { prims, bvh, node_normal: nn })
    }

    // AI-FUNC-SUMMARY: Build a closest-point set over segments; returns Result<ProjSet>; side effects: none.
    pub fn segments(x: &[[f64; 3]], segs: &[[u32; 2]]) -> Result<Self> {
        let (verts, corners, _) = compact(x, segs.iter().flat_map(|s| s.iter().copied()));
        let prims = Primitives::new(Kind::Segments, &verts, &corners)?;
        let bvh = PrimBvh::build(&prims);
        Ok(Self { prims, bvh, node_normal: Vec::new() })
    }

    // AI-FUNC-SUMMARY: Exact closest point on the set and its distance; returns ([f64; 3], f64); side effects: none.
    #[inline]
    pub fn project(&self, p: &[f64; 3]) -> ([f64; 3], f64) {
        if self.prims.is_empty() {
            return (*p, 0.0);
        }
        let (_, q, d) = self.bvh.nearest(&self.prims, p, None);
        (q, d)
    }
}

// AI-FUNC-SUMMARY: Compact vertex list and corner indices for the referenced nodes; returns (flat vertices, corners, node map); side effects: none.
fn compact(x: &[[f64; 3]], ids: impl Iterator<Item = u32>) -> (Vec<f64>, Vec<u32>, HashMap<u32, u32>) {
    let mut map: HashMap<u32, u32> = HashMap::new();
    let mut verts = Vec::new();
    let mut corners = Vec::new();
    for v in ids {
        let k = *map.entry(v).or_insert_with(|| {
            verts.extend_from_slice(&x[v as usize]);
            (verts.len() / 3 - 1) as u32
        });
        corners.push(k);
    }
    (verts, corners, map)
}

// AI-FUNC-SUMMARY: Area-weighted node normals of one feature surface, from the lower domain into the higher (walls: outward), not normalised; returns Vec<[f64; 3]>; side effects: none.
pub fn oriented_pair_normals(x: &[[f64; 3]], tets: &[[u32; 4]], domain: &[i64], s: &DomainSurfaces, p: usize) -> Vec<[f64; 3]> {
    let mut out = vec![[0.0f64; 3]; x.len()];
    let centroid = |c: usize| -> [f64; 3] {
        let t = tets[c];
        let mut s = [0.0; 3];
        for &v in &t {
            s = add(&s, &x[v as usize]);
        }
        scale(&s, 0.25)
    };
    let (d1, d2) = s.pairs[p];
    for ((t, &pid), own) in s.tris.iter().zip(&s.pair_id).zip(&s.owners) {
        if pid != p {
            continue;
        }
        let mut nr = cross(&sub(&x[t[1] as usize], &x[t[0] as usize]), &sub(&x[t[2] as usize], &x[t[0] as usize]));
        let d = if d2 < 0 {
            let fc = scale(&add(&add(&x[t[0] as usize], &x[t[1] as usize]), &x[t[2] as usize]), 1.0 / 3.0);
            sub(&fc, &centroid(own[0] as usize))
        } else {
            let (o0, o1) = (own[0] as usize, own[1] as usize);
            let (lo, hi) = if domain[o0] == d1 { (o0, o1) } else { (o1, o0) };
            sub(&centroid(hi), &centroid(lo))
        };
        if dot(&nr, &d) < 0.0 {
            nr = scale(&nr, -1.0);
        }
        for &v in t {
            out[v as usize] = add(&out[v as usize], &nr);
        }
    }
    out
}
