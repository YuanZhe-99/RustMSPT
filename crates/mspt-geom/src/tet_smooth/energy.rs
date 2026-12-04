
use super::quality::{add, cross, dot, face_normals, scale, sub, P4, FACES};

// AI-FUNC-SUMMARY: x to an integer power; returns f64; side effects: none.
#[inline]
fn powi_sq(x: f64, p: i32) -> f64 {
    x.powi(p)
}

// AI-FUNC-SUMMARY:
// Purpose: Mean-ratio + smooth-height energy of one cell and its analytic gradient (remesh_lab energy.mr_energy).
// Inputs: corners, q0, h0 (min height), exponent p, target s_t, weight w_s.
// Returns: (e, gradient per corner); e = inf and gradient 0 when V <= 0.
// Side effects: None.
// Notes: e = hinge(s - s_t)^2 + w_s s^2 with s = ((q0/q)^p + (h0/h_s)^p)^(1/p).
pub fn mr_energy(x: &P4, q0: f64, h0: f64, p: i32, s_t: f64, w_s: f64) -> (f64, [[f64; 3]; 4]) {
    let n = face_normals(x);
    let u = sub(&x[1], &x[0]);
    let v = sub(&x[2], &x[0]);
    let w = sub(&x[3], &x[0]);
    let vol = dot(&u, &cross(&v, &w)) / 6.0;
    let mut g = [[0.0; 3]; 4];
    if !(vol > 0.0) {
        return (f64::INFINITY, g);
    }
    let mut dv = [[0.0; 3]; 4];
    for k in 0..4 {
        dv[k] = scale(&n[k], -1.0 / 6.0);
    }
    let xs = add(&add(&x[0], &x[1]), &add(&x[2], &x[3]));
    let mut dl2 = [[0.0; 3]; 4];
    for i in 0..4 {
        dl2[i] = scale(&sub(&scale(&x[i], 4.0), &xs), 2.0);
    }
    let mut l2 = 0.0;
    for i in 0..4 {
        for j in i + 1..4 {
            let d = sub(&x[i], &x[j]);
            l2 += dot(&d, &d);
        }
    }
    let v3 = 3.0 * vol;
    let v3m23 = v3.powf(-2.0 / 3.0);
    let v3m53 = v3.powf(-5.0 / 3.0);
    let t_q = (q0 / 12.0) * l2 * v3m23;
    let mut dt_q = [[0.0; 3]; 4];
    for i in 0..4 {
        for d in 0..3 {
            dt_q[i][d] = (q0 / 12.0) * (dl2[i][d] * v3m23 - 2.0 * l2 * v3m53 * dv[i][d]);
        }
    }
    let mut a = [0.0; 4];
    let mut nhat = [[0.0; 3]; 4];
    for f in 0..4 {
        let nn = dot(&n[f], &n[f]).max(1e-300).sqrt();
        a[f] = 0.5 * nn;
        nhat[f] = scale(&n[f], 1.0 / nn);
    }
    let ap: [f64; 4] = [powi_sq(a[0], p), powi_sq(a[1], p), powi_sq(a[2], p), powi_sq(a[3], p)];
    let as_ = (ap[0] + ap[1] + ap[2] + ap[3]).powf(1.0 / p as f64);
    let mut das = [[0.0; 3]; 4];
    for (f, fc) in FACES.iter().enumerate() {
        let coef = as_.powi(1 - p) * ap[f] / a[f];
        let (fa, fb, fcc) = (fc[0], fc[1], fc[2]);
        for (i, j, l) in [(fa, fb, fcc), (fb, fcc, fa), (fcc, fa, fb)] {
            let da = scale(&cross(&sub(&x[j], &x[l]), &nhat[f]), 0.5);
            for d in 0..3 {
                das[i][d] += coef * da[d];
            }
        }
    }
    let t_h = h0 * as_ / (3.0 * vol);
    let mut dt_h = [[0.0; 3]; 4];
    for i in 0..4 {
        for d in 0..3 {
            dt_h[i][d] = (h0 / 3.0) * (das[i][d] / vol - as_ / (vol * vol) * dv[i][d]);
        }
    }
    let tqp = t_q.powi(p);
    let thp = t_h.powi(p);
    let s = (tqp + thp).powf(1.0 / p as f64);
    let sp = s.powi(1 - p);
    let hinge = (s - s_t).max(0.0);
    let e = hinge * hinge + w_s * s * s;
    let deds = 2.0 * hinge + 2.0 * w_s * s;
    for i in 0..4 {
        for d in 0..3 {
            let ds = sp * (tqp / t_q * dt_q[i][d] + thp / t_h * dt_h[i][d]);
            g[i][d] = deds * ds;
        }
    }
    (e, g)
}

// AI-FUNC-SUMMARY: Untangling energy max(0, V_ref - V)^2 / V_ref^2 and its gradient; returns (f64, [[f64; 3]; 4]); side effects: none.
pub fn untangle_energy(x: &P4, vref: f64) -> (f64, [[f64; 3]; 4]) {
    let n = face_normals(x);
    let u = sub(&x[1], &x[0]);
    let v = sub(&x[2], &x[0]);
    let w = sub(&x[3], &x[0]);
    let vol = dot(&u, &cross(&v, &w)) / 6.0;
    let dd = (vref - vol).max(0.0);
    let e = dd * dd / (vref * vref);
    let dedv = -2.0 * dd / (vref * vref);
    let mut g = [[0.0; 3]; 4];
    for k in 0..4 {
        g[k] = scale(&n[k], -dedv / 6.0);
    }
    (e, g)
}

#[cfg(test)]
mod tests {
    use super::*;

    // AI-FUNC-SUMMARY: Test: both energies' gradients match central differences; returns nothing; side effects: none.
    #[test]
    fn gradients_match_finite_differences() {
        let x: P4 = [[0.1, 0.0, 0.05], [1.0, 0.2, 0.0], [0.3, 0.9, 0.1], [0.2, 0.3, 0.8]];
        for which in 0..2 {
            let f = |q: &P4| if which == 0 { mr_energy(q, 0.5, 0.3, 8, 0.0, 1.0) } else { untangle_energy(q, 0.5) };
            let (_, g) = f(&x);
            for i in 0..4 {
                for d in 0..3 {
                    let mut a = x;
                    let mut b = x;
                    a[i][d] += 1e-6;
                    b[i][d] -= 1e-6;
                    let fd = (f(&a).0 - f(&b).0) / 2e-6;
                    assert!((fd - g[i][d]).abs() <= 1e-5 * (1.0 + g[i][d].abs()), "{which} {i} {d}: {fd} vs {}", g[i][d]);
                }
            }
        }
    }
}
