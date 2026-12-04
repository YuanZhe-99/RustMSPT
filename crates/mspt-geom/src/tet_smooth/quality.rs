
// AI-FUNC-SUMMARY: Four corner positions of a tet; carries no behaviour.
pub type P4 = [[f64; 3]; 4];

pub const FACES: [[usize; 3]; 4] = [[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]];
pub const EDGE_FACES: [[usize; 2]; 6] = [[2, 3], [1, 3], [1, 2], [0, 3], [0, 2], [0, 1]];
pub const EDGES: [[usize; 2]; 6] = [[0, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]];

// AI-FUNC-SUMMARY: a - b; returns [f64; 3]; side effects: none.
#[inline]
pub fn sub(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
// AI-FUNC-SUMMARY: a + b; returns [f64; 3]; side effects: none.
#[inline]
pub fn add(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
// AI-FUNC-SUMMARY: a times s; returns [f64; 3]; side effects: none.
#[inline]
pub fn scale(a: &[f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
// AI-FUNC-SUMMARY: Dot product; returns f64; side effects: none.
#[inline]
pub fn dot(a: &[f64; 3], b: &[f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
// AI-FUNC-SUMMARY: Cross product; returns [f64; 3]; side effects: none.
#[inline]
pub fn cross(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
// AI-FUNC-SUMMARY: Euclidean length; returns f64; side effects: none.
#[inline]
pub fn norm(a: &[f64; 3]) -> f64 {
    dot(a, a).sqrt()
}

// AI-FUNC-SUMMARY: Signed tet volume (positive for the FACES orientation); returns f64; side effects: none.
#[inline]
pub fn volume(p: &P4) -> f64 {
    dot(&sub(&p[1], &p[0]), &cross(&sub(&p[2], &p[0]), &sub(&p[3], &p[0]))) / 6.0
}

// AI-FUNC-SUMMARY: YAFEQ aspect ratio, smallest dihedral angle (deg), smallest height and signed volume of one cell; carries no behaviour.
#[derive(Clone, Copy, Debug)]
pub struct Exact {
    pub ar: f64,
    pub dmin: f64,
    pub h: f64,
    pub v: f64,
}

// AI-FUNC-SUMMARY: Bad-cell thresholds: aspect-ratio limit, smallest dihedral (deg), smallest height (length); carries no behaviour.
#[derive(Clone, Copy, Debug, serde::Serialize)]
pub struct Limits {
    pub limit: f64,
    pub min_dihedral: f64,
    pub min_height: f64,
}

// AI-FUNC-SUMMARY: Twice-area normals of the four faces in FACES order (outward for a positive tet); returns [[f64; 3]; 4]; side effects: none.
#[inline]
pub fn face_normals(p: &P4) -> [[f64; 3]; 4] {
    let mut n = [[0.0; 3]; 4];
    for (k, f) in FACES.iter().enumerate() {
        n[k] = cross(&sub(&p[f[1]], &p[f[0]]), &sub(&p[f[2]], &p[f[0]]));
    }
    n
}

// AI-FUNC-SUMMARY:
// Purpose: Exact criteria of one cell, as remesh_lab quality.exact.
// Inputs: corner positions.
// Returns: Exact (ar = inf when |V| <= 1e-30; dihedral from sign-corrected face normals).
// Side effects: None.
pub fn exact(p: &P4) -> Exact {
    let u = sub(&p[1], &p[0]);
    let v = sub(&p[2], &p[0]);
    let w = sub(&p[3], &p[0]);
    let vw = cross(&v, &w);
    let vol = dot(&u, &vw) / 6.0;
    let n = face_normals(p);
    let mut amax = 0.0f64;
    let mut asum = 0.0;
    for f in &n {
        let a = 0.5 * norm(f);
        amax = amax.max(a);
        asum += a;
    }
    let av = vol.abs();
    let h = 3.0 * av / amax;
    let wu = cross(&w, &u);
    let uv = cross(&u, &v);
    let (u2, v2, w2) = (dot(&u, &u), dot(&v, &v), dot(&w, &w));
    let q = [
        u2 * vw[0] + v2 * wu[0] + w2 * uv[0],
        u2 * vw[1] + v2 * wu[1] + w2 * uv[1],
        u2 * vw[2] + v2 * wu[2] + w2 * uv[2],
    ];
    let ar = if av > 1e-30 {
        let r_c = norm(&q) / (12.0 * av);
        let r_i = 3.0 * av / asum;
        r_c / (3.0 * r_i)
    } else {
        f64::INFINITY
    };
    let sg = if vol > 0.0 { 1.0 } else if vol < 0.0 { -1.0 } else { 0.0 };
    let mut nn = [[0.0; 3]; 4];
    for k in 0..4 {
        let l = norm(&n[k]).max(1e-300);
        nn[k] = scale(&n[k], sg / l);
    }
    let mut dmin = 180.0f64;
    for ef in &EDGE_FACES {
        let c = dot(&nn[ef[0]], &nn[ef[1]]).clamp(-1.0, 1.0);
        dmin = dmin.min(180.0 - c.acos().to_degrees());
    }
    Exact { ar, dmin, h, v: vol }
}

// AI-FUNC-SUMMARY: Exact score max(ar/limit, min_dihedral/dmin, min_height/h), inf for a non-positive cell (<= 1 is good); returns f64; side effects: none.
#[inline]
pub fn score(e: &Exact, lim: &Limits) -> f64 {
    if !(e.v > 0.0) {
        return f64::INFINITY;
    }
    let s = (e.ar / lim.limit).max(lim.min_dihedral / e.dmin.max(1e-300)).max(lim.min_height / e.h.max(1e-300));
    if s.is_nan() { f64::INFINITY } else { s }
}

// AI-FUNC-SUMMARY: Exact score of a cell from its corners; returns f64; side effects: none.
#[inline]
pub fn cell_score(p: &P4, lim: &Limits) -> f64 {
    score(&exact(p), lim)
}

// AI-FUNC-SUMMARY: Whether a cell breaks a threshold or is not positive (remesh_lab bad_mask); returns bool; side effects: none.
#[inline]
pub fn is_bad(e: &Exact, lim: &Limits) -> bool {
    e.ar > lim.limit || e.dmin < lim.min_dihedral || e.h < lim.min_height || e.v <= 0.0 || !e.ar.is_finite()
}

// AI-FUNC-SUMMARY:
// Purpose: Smooth surrogate of the exact score (p-norms of the three ratios, C^1 where V > 0), as remesh_lab quality_fast.
// Inputs: corners, thresholds, exponent p.
// Returns: (score, signed volume); score inf when V <= 0.
// Side effects: None.
// Notes: Differentiated by finite differences in the exact smoothing phase.
pub fn smooth_score(p: &P4, lim: &Limits, pe: f64) -> (f64, f64) {
    let u = sub(&p[1], &p[0]);
    let v = sub(&p[2], &p[0]);
    let w = sub(&p[3], &p[0]);
    let vw = cross(&v, &w);
    let vol = dot(&u, &vw) / 6.0;
    if !(vol > 0.0) {
        return (f64::INFINITY, vol);
    }
    let n = face_normals(p);
    let mut a = [0.0; 4];
    let mut nn = [[0.0; 3]; 4];
    for k in 0..4 {
        let l = dot(&n[k], &n[k]).max(1e-300).sqrt();
        a[k] = 0.5 * l;
        nn[k] = scale(&n[k], 1.0 / l);
    }
    let wu = cross(&w, &u);
    let uv = cross(&u, &v);
    let (u2, v2, w2) = (dot(&u, &u), dot(&v, &v), dot(&w, &w));
    let q = [
        u2 * vw[0] + v2 * wu[0] + w2 * uv[0],
        u2 * vw[1] + v2 * wu[1] + w2 * uv[1],
        u2 * vw[2] + v2 * wu[2] + w2 * uv[2],
    ];
    let r_c = norm(&q) / (12.0 * vol);
    let r_i = 3.0 * vol / (a[0] + a[1] + a[2] + a[3]);
    let t_ar = r_c / (3.0 * r_i) / lim.limit;
    let amax = (a.iter().map(|x| x.powf(pe)).sum::<f64>()).powf(1.0 / pe);
    let t_h = lim.min_height * amax / (3.0 * vol);
    let d0 = lim.min_dihedral.to_radians();
    let mut t_d = 0.0;
    for ef in &EDGE_FACES {
        let c = dot(&nn[ef[0]], &nn[ef[1]]);
        let s = norm(&cross(&nn[ef[0]], &nn[ef[1]]));
        let theta = std::f64::consts::PI - s.atan2(c);
        t_d += (d0 / theta.max(1e-12)).powf(pe);
    }
    ((t_ar.powf(pe) + t_h.powf(pe) + t_d).powf(1.0 / pe), vol)
}
