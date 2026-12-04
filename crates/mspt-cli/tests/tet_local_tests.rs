// tet-repair mode: local (geometry::tet_local): the quality q against the exact criteria, the local operations
// (split, collapse, flips 3-2 / 2-3 / 4-4, edge removal), the wall and the seams of a patch, one patch's clean-up, and the whole repair end to end.

use rustmspt::geometry::tet_local::cleanup::{clean_patch, region_quality, size_reference, tag_walls, CleanParams, PatchSurface};
use rustmspt::geometry::tet_local::refsurf::RefSurface;
use rustmspt::geometry::tet_local::patch::{quality_q, Crit, LocalPatch};
use rustmspt::geometry::tet_local::{repair_local, LocalRepairParams};
use rustmspt::geometry::tet_smooth::quality::{exact, volume, Limits};
use rustmspt::pipeline::Pipeline;

// AI-FUNC-SUMMARY: A box of n x n x n voxels of edge h, 6 positive Kuhn tetrahedra each; returns (points, tets).
fn cube(n: usize, h: f64) -> (Vec<[f64; 3]>, Vec<[u32; 4]>) {
    let mut pts = Vec::new();
    for k in 0..=n {
        for j in 0..=n {
            for i in 0..=n {
                pts.push([i as f64 * h, j as f64 * h, k as f64 * h]);
            }
        }
    }
    let id = |i: usize, j: usize, k: usize| ((k * (n + 1) + j) * (n + 1) + i) as u32;
    let mut tets = Vec::new();
    for k in 0..n {
        for j in 0..n {
            for i in 0..n {
                for path in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                    let mut s = [i, j, k];
                    let mut walk = [id(i, j, k); 4];
                    for (c, a) in path.into_iter().enumerate() {
                        s[a] += 1;
                        walk[c + 1] = id(s[0], s[1], s[2]);
                    }
                    let q: [[f64; 3]; 4] = std::array::from_fn(|c| pts[walk[c] as usize]);
                    if volume(&q) < 0.0 {
                        walk.swap(0, 1);
                    }
                    tets.push(walk);
                }
            }
        }
    }
    (pts, tets)
}

// AI-FUNC-SUMMARY: Deterministic pseudo-random numbers in [0, 1) (a 64-bit LCG); returns the next value; side effects: advances the state.
fn rnd(s: &mut u64) -> f64 {
    *s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    ((*s >> 11) as f64) / ((1u64 << 53) as f64)
}

// AI-FUNC-SUMMARY: Sum of the signed volumes of the live cells of a patch; returns f64.
fn total_volume(p: &LocalPatch) -> f64 {
    (0..p.tets.len()).filter(|&i| p.alive[i]).map(|i| p.vol(&p.tets[i])).sum()
}

// AI-FUNC-SUMMARY: (faces in one cell, faces in more than two cells) of the live cells of a patch; returns (usize, usize).
fn face_census(tets: &[[u32; 4]]) -> (usize, usize) {
    let mut m = std::collections::BTreeMap::new();
    for t in tets {
        for k in 0..4 {
            let mut g = [t[(k + 1) % 4], t[(k + 2) % 4], t[(k + 3) % 4]];
            g.sort_unstable();
            *m.entry(g).or_insert(0usize) += 1;
        }
    }
    (m.values().filter(|&&c| c == 1).count(), m.values().filter(|&&c| c > 2).count())
}

// AI-FUNC-SUMMARY: Live cells of a patch; returns Vec<[u32; 4]>.
fn live(p: &LocalPatch) -> Vec<[u32; 4]> {
    (0..p.tets.len()).filter(|&i| p.alive[i]).map(|i| p.tets[i]).collect()
}

// AI-FUNC-SUMMARY: Verify q is 1 for the regular tet, 1 / AR of the exact criteria on random cells, the minimum with the dihedral and height ratios under criteria, 0.01 / AR over the hard ceiling, and negative for an inverted cell.
#[test]
fn q_agrees_with_the_exact_criteria() {
    let s = 1.0 / 2f64.sqrt();
    let reg = [[1.0, 0.0, -s], [-1.0, 0.0, -s], [0.0, 1.0, s], [0.0, -1.0, s]];
    let reg = if volume(&reg) > 0.0 { reg } else { [reg[1], reg[0], reg[2], reg[3]] };
    assert!((quality_q(&reg, None) - 1.0).abs() < 1e-12);
    let crit = Crit { min_dihedral: 10.0, min_height: 0.02, qlimit: 0.2, qhard: 0.1 };
    let mut seed = 7u64;
    let (mut n_ar, mut n_dih, mut n_h, mut n_hard) = (0, 0, 0, 0);
    for k in 0..4000 {
        let flat = if k % 2 == 0 { 1.0 } else { 0.05 };
        let size = if k % 3 == 0 { 0.05 } else { 1.0 };
        let mut p = [[0.0; 3]; 4];
        for c in p.iter_mut() {
            *c = [size * rnd(&mut seed), size * rnd(&mut seed), size * flat * rnd(&mut seed)];
        }
        if volume(&p) < 0.0 {
            p.swap(0, 1);
        }
        let e = exact(&p);
        if e.v <= 1e-12 || e.v.is_nan() {
            continue;
        }
        let qa = quality_q(&p, None);
        assert!((qa * e.ar - 1.0).abs() < 1e-9, "1/AR {qa} against AR {}", e.ar);
        let q = quality_q(&p, Some(&crit));
        let want = if qa < crit.qhard {
            n_hard += 1;
            0.01 * qa
        } else {
            let (d, h) = (crit.qlimit * e.dmin / crit.min_dihedral, crit.qlimit * e.h / crit.min_height);
            if d < qa && d <= h {
                n_dih += 1;
            } else if h < qa {
                n_h += 1;
            } else {
                n_ar += 1;
            }
            qa.min(d).min(h)
        };
        assert!((q - want).abs() <= 1e-9 * want.abs().max(1e-6), "q {q} against {want}");
        assert_eq!(q < crit.qlimit, e.ar > 5.0 || e.dmin < 10.0 || e.h < 0.02 || qa < crit.qhard, "q below the limit exactly when a threshold is broken");
        let inv = [p[1], p[0], p[2], p[3]];
        assert!(quality_q(&inv, Some(&crit)) < 0.0);
    }
    assert!(n_ar > 0 && n_dih > 0 && n_h > 0 && n_hard > 0, "every branch exercised: {n_ar} {n_dih} {n_h} {n_hard}");
}

// AI-FUNC-SUMMARY: Verify an edge split bisects every cell round the edge, keeps the volume and a conforming mesh, and tags the new node as a wall node only on a wall edge.
#[test]
fn split_bisects_the_cells_round_an_edge() {
    let (x, t) = cube(2, 1.0);
    let reg: Vec<i64> = t.iter().map(|c| if c.iter().map(|&n| x[n as usize][0]).sum::<f64>() / 4.0 < 1.0 { 1 } else { 1000 }).collect();
    let mut p = LocalPatch::new(&x, &t, &reg, &vec![false; x.len()]);
    // the nine nodes of the plane x = 1 are wall nodes; the eight on the rim (their fan is open: this bare patch knows no free face) are fixed
    assert_eq!(tag_walls(&mut p, 1000, false), (9, 8));
    assert_eq!(p.wall.iter().filter(|&&w| w).count(), 9);
    assert!(!p.fix[13]);
    let (b0, _) = face_census(&live(&p));
    let v0 = total_volume(&p);
    let centre = 13u32;
    let on_wall = (0..x.len() as u32).find(|&n| n != centre && p.wall[n as usize] && p.has_edge(centre, n)).unwrap();
    let off_wall = (0..x.len() as u32).find(|&n| !p.wall[n as usize] && p.has_edge(centre, n)).unwrap();
    for (other, want_wall) in [(on_wall, true), (off_wall, false)] {
        let around = p.around(centre, other).len();
        let before = p.live;
        let mid: [f64; 3] = std::array::from_fn(|d| 0.5 * (p.x[centre as usize][d] + p.x[other as usize][d]));
        let w = p.split(centre, other, mid);
        assert_eq!(p.live, before + around);
        assert_eq!(p.wall[w as usize], want_wall);
        assert!(!p.has_edge(centre, other) && p.has_edge(centre, w) && p.has_edge(w, other));
    }
    assert!((total_volume(&p) - v0).abs() < 1e-12);
    assert!(live(&p).iter().all(|c| p.vol(c) > 0.0));
    let (b1, nm) = face_census(&live(&p));
    assert_eq!(nm, 0);
    assert!(b1 >= b0);
}

// AI-FUNC-SUMMARY: Verify a collapse removes its node and keeps volume and conformity, a refused collapse leaves the patch exactly as it was, and a fixed node or a wall node going off the wall is never collapsed.
#[test]
fn collapse_is_checked_and_undone_when_refused() {
    let (mut x, t) = cube(3, 1.0);
    let mut seed = 3u64;
    for p in x.iter_mut() {
        if p.iter().all(|&c| c > 0.5 && c < 2.5) {
            for c in p.iter_mut() {
                *c += 0.2 * (rnd(&mut seed) - 0.5);
            }
        }
    }
    let interior: Vec<u32> = (0..x.len() as u32).filter(|&n| cube(3, 1.0).0[n as usize].iter().all(|&c| c > 0.5 && c < 2.5)).collect();
    let fixed: Vec<bool> = (0..x.len() as u32).map(|n| !interior.contains(&n)).collect();
    let mut p = LocalPatch::new(&x, &t, &vec![1; t.len()], &fixed);
    let v0 = total_volume(&p);
    let snapshot = |p: &LocalPatch| (p.tets.clone(), p.alive.clone(), p.n2t.iter().map(|l| { let mut l = l.clone(); l.sort_unstable(); l }).collect::<Vec<_>>());
    let s0 = snapshot(&p);
    let mut asked = 0;
    for &u in &interior {
        for &v in &interior {
            if u != v && p.has_edge(u, v) {
                assert!(!p.collapse(u, v, |_, _, _| { asked += 1; false }));
            }
        }
    }
    assert!(asked > 0, "at least one collapse reaches the check");
    assert!(snapshot(&p) == s0, "a refused collapse leaves no trace");
    let border = (0..x.len() as u32).find(|&n| fixed[n as usize] && p.has_edge(n, interior[0])).unwrap();
    assert!(!p.collapse(border, interior[0], |_, _, _| true), "a fixed node stays");
    let mut done = None;
    'find: for &u in &interior {
        for &v in &interior {
            if u != v && p.has_edge(u, v) {
                let dying = p.around(u, v).len();
                let before = p.live;
                let mut seen = (0.0, 0.0);
                if p.collapse(u, v, |_, _, q| { seen = q; true }) {
                    assert_eq!(p.live, before - dying);
                    assert!(seen.1 <= seen.0);
                    done = Some(u);
                    break 'find;
                }
            }
        }
    }
    let u = done.expect("one collapse is possible");
    assert!(p.n2t[u as usize].is_empty());
    assert_eq!(p.ops.collapse, 1);
    assert!((total_volume(&p) - v0).abs() < 1e-12);
    assert!(live(&p).iter().all(|c| p.vol(c) > 0.0));
    assert_eq!(face_census(&live(&p)), (face_census(&t).0, 0));

    let (x, t) = cube(2, 1.0);
    let reg: Vec<i64> = t.iter().map(|c| if c.iter().map(|&n| x[n as usize][0]).sum::<f64>() / 4.0 < 1.0 { 1 } else { 1000 }).collect();
    let mut p = LocalPatch::new(&x, &t, &reg, &vec![false; x.len()]);
    tag_walls(&mut p, 1000, false);
    let off = (0..x.len() as u32).find(|&n| !p.wall[n as usize] && p.has_edge(13, n)).unwrap();
    assert!(!p.collapse(13, off, |_, _, _| true), "a wall node does not leave the wall");
}

// AI-FUNC-SUMMARY: Verify flips 2-3 and 3-2 are each other's inverse and only the improving direction is taken, and a 4-4 flip re-triangulates an octahedron round a better diagonal; volume is kept.
#[test]
fn flips_keep_the_volume_and_only_improve() {
    for h in [0.3, 1.0, 3.0] {
        let x = vec![[1.0, 0.0, 0.0], [-0.5, 0.75f64.sqrt(), 0.0], [-0.5, -(0.75f64.sqrt()), 0.0], [0.0, 0.0, h], [0.0, 0.0, -h]];
        let orient = |t: [u32; 4]| {
            let q: [[f64; 3]; 4] = std::array::from_fn(|c| x[t[c] as usize]);
            if volume(&q) < 0.0 { [t[1], t[0], t[2], t[3]] } else { t }
        };
        let two = vec![orient([0, 1, 2, 3]), orient([0, 1, 2, 4])];
        let three = vec![orient([3, 4, 0, 1]), orient([3, 4, 1, 2]), orient([3, 4, 2, 0])];
        let p2 = LocalPatch::new(&x, &two, &[1, 1], &[false; 5]);
        let p3 = LocalPatch::new(&x, &three, &[1, 1, 1], &[false; 5]);
        let (q2, q3) = (p2.min_q(&with_reg(&two), 1.0), p3.min_q(&with_reg(&three), 1.0));
        assert!((q2 - q3).abs() > 1e-6, "h {h}: the two triangulations differ in quality");
        let (mut worse, mut better) = if q2 < q3 { (p2, p3) } else { (p3, p2) };
        let v0 = total_volume(&worse);
        if q2 < q3 {
            assert!(!better.flip32(3, 4), "h {h}: 3-2 would not improve");
            assert!(worse.flip23(0, 1, 2), "h {h}: 2-3 improves");
            assert_eq!(worse.live, 3);
        } else {
            assert!(!better.flip23(0, 1, 2), "h {h}: 2-3 would not improve");
            assert!(worse.flip32(3, 4), "h {h}: 3-2 improves");
            assert_eq!(worse.live, 2);
        }
        assert!((total_volume(&worse) - v0).abs() < 1e-12);
        assert!((worse.min_q(&with_reg(&live(&worse)), 1.0) - q2.max(q3)).abs() < 1e-12);
        let mut mixed = LocalPatch::new(&x, &two, &[1, 2], &[false; 5]);
        assert!(!mixed.flip23(0, 1, 2), "no flip across two regions");
    }
    let x = vec![[2.0, 0.0, 0.0], [0.0, 0.5, 0.0], [-2.0, 0.0, 0.0], [0.0, -0.5, 0.0], [0.0, 0.0, 1.5], [0.0, 0.0, -1.5]];
    let orient = |t: [u32; 4]| {
        let q: [[f64; 3]; 4] = std::array::from_fn(|c| x[t[c] as usize]);
        if volume(&q) < 0.0 { [t[1], t[0], t[2], t[3]] } else { t }
    };
    let four: Vec<[u32; 4]> = (0..4).map(|k| orient([4, 5, k, (k + 1) % 4])).collect();
    let mut p = LocalPatch::new(&x, &four, &[1; 4], &[false; 6]);
    let (v0, q0) = (total_volume(&p), p.min_q(&with_reg(&four), 1.0));
    assert!(p.flip44(4, 5));
    assert_eq!(p.live, 4);
    assert!(!p.has_edge(4, 5) && p.has_edge(1, 3));
    assert!((total_volume(&p) - v0).abs() < 1e-12);
    assert!(p.min_q(&with_reg(&live(&p)), 1.0) > q0);
    assert!(!p.flip44(1, 3), "the way back does not improve");
}

// AI-FUNC-SUMMARY: A unit-radius icosahedron subdivided `level` times and pushed onto the sphere, tetrahedralised from the centre (density 1), wrapped by nothing; returns (points, tets).
fn ball(level: usize) -> (Vec<[f64; 3]>, Vec<[u32; 4]>) {
    let g = (1.0 + 5.0f64.sqrt()) / 2.0;
    let mut v: Vec<[f64; 3]> = vec![[-1.0, g, 0.0], [1.0, g, 0.0], [-1.0, -g, 0.0], [1.0, -g, 0.0], [0.0, -1.0, g], [0.0, 1.0, g], [0.0, -1.0, -g], [0.0, 1.0, -g], [g, 0.0, -1.0], [g, 0.0, 1.0], [-g, 0.0, -1.0], [-g, 0.0, 1.0]];
    let mut f: Vec<[u32; 3]> = vec![[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
    let unit = |p: [f64; 3]| { let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt(); [p[0] / l, p[1] / l, p[2] / l] };
    for p in v.iter_mut() { *p = unit(*p); }
    for _ in 0..level {
        let mut mid = std::collections::BTreeMap::new();
        let mut nf = Vec::new();
        for t in &f {
            let mut m = [0u32; 3];
            for k in 0..3 {
                let (a, b) = (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3]));
                m[k] = *mid.entry((a, b)).or_insert_with(|| { v.push(unit(std::array::from_fn(|d| 0.5 * (v[a as usize][d] + v[b as usize][d])))); v.len() as u32 - 1 });
            }
            nf.extend([[t[0], m[0], m[2]], [t[1], m[1], m[0]], [t[2], m[2], m[1]], [m[0], m[1], m[2]]]);
        }
        f = nf;
    }
    let c = v.len() as u32;
    v.push([0.0; 3]);
    let t = f.iter().map(|g| { let t = [g[0], g[1], g[2], c]; if volume(&[v[t[0] as usize], v[t[1] as usize], v[t[2] as usize], v[t[3] as usize]]) > 0.0 { t } else { [g[1], g[0], g[2], c] } }).collect();
    (v, t)
}

// AI-FUNC-SUMMARY: Verify the reference surface: free faces found and oriented outward, a corner maps to itself, a projected point is nearer the sphere than the flat triangle when the patch may bulge and within the cap of the flat triangle when it may not, the far side is skipped with a normal hint, and the matrix thickness of a slab is its width.
#[test]
fn reference_surface_projects_onto_a_smooth_patch_through_the_nodes() {
    let (x, t) = ball(2);
    let reg = vec![1000i64; t.len()];
    let (free, on_free) = RefSurface::build(&x, &t, &reg, 1000, 30.0, 0.0, 1.0);
    assert_eq!(free.len(), t.len());
    assert!(on_free[..x.len() - 1].iter().all(|&b| b) && !on_free[x.len() - 1]);
    for r in &free.tris {
        assert!(r.free && r.fnorm.iter().zip(&r.p[0]).map(|(a, b)| a * b).sum::<f64>() > 0.9, "outward");
        assert!(r.smooth.iter().all(|&s| s));
        for k in 0..3 {
            let b: [f64; 3] = std::array::from_fn(|d| if d == k { 1.0 } else { 0.0 });
            let q = r.lift(&b);
            assert!((0..3).all(|d| (q[d] - r.p[k][d]).abs() < 1e-12), "a corner maps to itself");
        }
    }
    let (capped, _) = RefSurface::build(&x, &t, &reg, 1000, 30.0, 0.0, 1e-4);
    let mut seed = 5u64;
    let (mut flat_err, mut smooth_err) = (0.0f64, 0.0f64);
    for _ in 0..300 {
        let d = [rnd(&mut seed) - 0.5, rnd(&mut seed) - 0.5, rnd(&mut seed) - 0.5];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let p = [d[0] / l, d[1] / l, d[2] / l];
        let (q, dist, dflat) = free.project(&p, true, Some(&p)).unwrap();
        let rq = (q[0] * q[0] + q[1] * q[1] + q[2] * q[2]).sqrt();
        assert!((dist - ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()).abs() < 1e-12);
        flat_err = flat_err.max(dflat);
        smooth_err = smooth_err.max((rq - 1.0).abs());
        let (qc, _, dc) = capped.project(&p, true, Some(&p)).unwrap();
        let off = ((p[0] - qc[0]).powi(2) + (p[1] - qc[1]).powi(2) + (p[2] - qc[2]).powi(2)).sqrt();
        assert!(off <= dc + 1e-4 + 1e-12, "the capped patch stays within the cap of the flat triangle");
        let far = free.project(&[-0.99 * p[0], -0.99 * p[1], -0.99 * p[2]], true, Some(&p)).unwrap().0;
        assert!(far.iter().zip(&p).map(|(a, b)| a * b).sum::<f64>() > -0.5, "the far side is skipped");
        assert!(free.project(&p, false, None).is_none(), "no interface in a one-material ball");
    }
    assert!(smooth_err < 0.2 * flat_err, "the patch follows the sphere: {smooth_err} against the flat {flat_err}");

    let (bx, bt) = cube(4, 0.25);
    let breg: Vec<i64> = bt.iter().map(|c| { let m = c.iter().map(|&n| bx[n as usize][0]).sum::<f64>() / 4.0; if (0.25..0.5).contains(&m) { 1000 } else { 1 } }).collect();
    let (slab, _) = RefSurface::build(&bx, &bt, &breg, 1000, 30.0, 0.0, 0.0);
    let gaps = slab.node_gaps(bx.len(), 1.0);
    for (i, p) in bx.iter().enumerate() {
        let inner = p[1] > 0.1 && p[1] < 0.9 && p[2] > 0.1 && p[2] < 0.9;
        if inner && ((p[0] - 0.25).abs() < 1e-9 || (p[0] - 0.5).abs() < 1e-9) {
            assert!((gaps[i] - 0.25).abs() < 1e-12, "slab thickness at node {i}: {}", gaps[i]);
        } else if inner {
            assert!(gaps[i].is_infinite());
        }
    }
}

// AI-FUNC-SUMMARY: Cells paired with region 1 (the form min_q takes); returns Vec<([u32; 4], i64)>.
fn with_reg(c: &[[u32; 4]]) -> Vec<([u32; 4], i64)> {
    c.iter().map(|t| (*t, 1)).collect()
}

type DamagedBox = (Vec<[f64; 3]>, Vec<[u32; 4]>, Vec<i64>, Vec<bool>, Vec<[f64; 3]>);

// AI-FUNC-SUMMARY: A two-material box (density 1 below x = half, 1000 above) of spacing h with some interior nodes thrown far enough to invert cells; returns (points, tets, density, border flags, clean points).
fn damaged_box(n: usize, h: f64, moves: usize, seed: u64) -> DamagedBox {
    let (x0, t) = cube(n, h);
    let half = (n / 2) as f64 * h;
    let dens: Vec<i64> = t.iter().map(|c| if c.iter().map(|&m| x0[m as usize][0]).sum::<f64>() / 4.0 < half { 1 } else { 1000 }).collect();
    let border: Vec<bool> = x0.iter().map(|p| p.iter().any(|&c| c < 0.5 * h || c > (n as f64 - 0.5) * h)).collect();
    let mut x = x0.clone();
    let mut s = seed;
    let inner: Vec<usize> = (0..x.len()).filter(|&i| !border[i]).collect();
    for k in 0..moves {
        let i = inner[(k * 7919 + (rnd(&mut s) * inner.len() as f64) as usize) % inner.len()];
        let on_wall = (x0[i][0] - half).abs() < 1e-9;
        for d in 0..3 {
            if !(on_wall && d == 0) {
                x[i][d] = x0[i][d] + 1.1 * h * (rnd(&mut s) - 0.5) * 2.0;
            }
        }
    }
    (x, t, dens, border, x0)
}

// AI-FUNC-SUMMARY: Verify one patch's clean-up repairs thrown nodes (inverted cells included): no bad cell left, border nodes where they were, wall nodes on the wall, volume per material kept.
#[test]
fn clean_up_repairs_a_patch_and_respects_border_and_wall() {
    let (n, h) = (4, 0.25);
    let (x, t, dens, border, _) = damaged_box(n, h, 5, 21);
    let prm = CleanParams::new(5.0, 10.0, 10.0, 0.02);
    let mut p0 = LocalPatch::new(&x, &t, &dens, &border);
    p0.crit = Some(Crit { min_dihedral: 10.0, min_height: 0.02, qlimit: 0.2, qhard: 0.1 });
    let before = region_quality(&p0, &prm);
    assert!(before.0 > 0 && !before.1.is_finite(), "the input has bad and inverted cells: {before:?}");
    tag_walls(&mut p0, 1000, false);
    assert!((size_reference(&p0, 1000) - h).abs() < 0.5 * h);
    let surf = PatchSurface::closed_patch(&x, &t, &dens, 1000);
    let (xo, to, ro, info) = clean_patch(&x, &t, &dens, &border, &surf, &prm).expect("a patch is always returned");
    let mut p1 = LocalPatch::new(&xo, &to, &ro, &vec![false; xo.len()]);
    p1.crit = p0.crit;
    let after = region_quality(&p1, &prm);
    assert_eq!(after.0, 0, "no bad cell left: {after:?}, {info:?}");
    assert!(after.1 <= 5.0 && after.2 >= 10.0 && after.3 >= 0.02);
    assert!(info.passes >= 1 && info.cells_out == to.len() && !info.stopped_by_time);
    for i in 0..x.len() {
        if border[i] {
            assert_eq!(xo[i], x[i], "border node {i} stays");
        }
    }
    let half = (n / 2) as f64 * h;
    tag_walls(&mut p1, 1000, false);
    for (i, p) in xo.iter().enumerate() {
        assert!(!p1.wall[i] || (p[0] - half).abs() < 1e-9, "wall node {i} is on the wall");
    }
    for d in [1i64, 1000] {
        let v: f64 = to.iter().zip(&ro).filter(|(_, r)| **r == d).map(|(c, _)| p1.vol(c)).sum();
        assert!((v - 0.5 * (n as f64 * h).powi(3)).abs() < 1e-9, "volume of material {d}: {v}");
    }
    assert_eq!(face_census(&to), (face_census(&t).0, 0));
    assert!(clean_patch(&x, &t, &dens, &border, &surf, &CleanParams { max_growth: 0.0, ..prm }).unwrap().3.stopped_by_growth, "the growth guard reports");
}

// AI-FUNC-SUMMARY: Verify the whole local repair on a damaged two-material box: no bad or inverted cell, mesh conforming with the input's boundary, held nodes and input rows kept, volumes kept, the same result on 1 and 4 workers, and nothing touched on a good mesh.
#[test]
fn local_repair_end_to_end_is_valid_and_deterministic() {
    let (n, h) = (10, 0.2);
    let (x, t, dens, border, _) = damaged_box(n, h, 14, 5);
    let flat_x: Vec<f64> = x.iter().flatten().copied().collect();
    let flat_t: Vec<u32> = t.iter().flatten().copied().collect();
    let mut fixed = vec![false; x.len()];
    let pinned = (0..x.len()).find(|&i| !border[i] && x[i] == cube(n, h).0[i]).unwrap();
    fixed[pinned] = true;
    let mut prm = LocalRepairParams::new(Limits { limit: 5.0, min_dihedral: 10.0, min_height: 0.02 });
    prm.radius = 0.5;
    let run = |threads: usize| {
        rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap().install(|| repair_local(&flat_x, &flat_t, &dens, &fixed, &prm).unwrap())
    };
    let out = run(4);
    let r = &out.report;
    assert!(r.before.bad > 0 && r.before.inverted > 0, "{:?}", r.before);
    assert_eq!((r.after.bad, r.after.inverted, r.after.over_ceiling), (0, 0, 0), "{:?} after {} rounds ({})", r.after, r.rounds.len(), r.stop);
    assert!(r.after.ar_max <= 5.0 && r.after.dihedral_min >= 10.0 && r.after.height_min >= 0.02);
    assert_eq!(r.stop, "no bad cell left");
    assert_eq!((r.nonmanifold_faces, r.boundary_faces), (0, r.boundary_faces_in));
    assert_eq!(face_census(&out.tets), (face_census(&t).0, 0));
    assert!(out.points.len() >= x.len() && r.nodes_in == x.len() && r.nodes_out == out.points.len());
    let on_boundary: Vec<bool> = x.iter().map(|p| p.iter().any(|&c| c < 1e-9 || c > n as f64 * h - 1e-9)).collect();
    for i in 0..x.len() {
        if on_boundary[i] || fixed[i] {
            assert_eq!(out.points[i], x[i], "held node {i} stays");
        }
    }
    assert_eq!(r.held_nodes, on_boundary.iter().filter(|&&b| b).count() + 1);
    let total: f64 = r.volume_after.values().sum();
    assert!((total - (n as f64 * h).powi(3)).abs() < 1e-9);
    for d in [1i64, 1000] {
        assert!((r.volume_after[&d] - 0.5 * (n as f64 * h).powi(3)).abs() < 1e-9, "a flat wall keeps both volumes");
    }
    assert_eq!(out.is_old.len(), out.tets.len());
    assert_eq!(out.is_old.iter().filter(|&&o| o).count(), t.len() - r.cells_replaced);
    assert!(r.cells_replaced > 0 && r.cells_replaced < t.len(), "only the patches are rebuilt");
    assert!(r.rounds.iter().all(|x| x.patches.iter().all(|p| p.failed.is_none())));
    let one = run(1);
    assert!(one.points == out.points && one.tets == out.tets && one.density == out.density, "same result on 1 and 4 workers");

    let (gx, gt) = cube(4, 0.25);
    let good = repair_local(&gx.iter().flatten().copied().collect::<Vec<_>>(), &gt.iter().flatten().copied().collect::<Vec<_>>(), &vec![1000; gt.len()], &vec![false; gx.len()], &prm).unwrap();
    assert!(good.report.rounds.is_empty() && good.tets == gt && good.points == gx && good.is_old.iter().all(|&o| o));
    assert!(repair_local(&[0.0; 3], &[0, 1, 2, 3], &[1], &[false], &prm).is_err(), "a node out of range is refused");
}

// AI-FUNC-SUMMARY: Distance of a point to the triangles of a reference surface of one kind (brute force); returns f64.
fn dist_to(surf: &RefSurface, p: &[f64; 3], free: bool) -> f64 {
    let mut best = f64::INFINITY;
    for t in surf.tris.iter().filter(|t| t.free == free) {
        let c = rustmspt::geometry::closest::closest_on_triangle(p, &t.p[0], &t.p[1], &t.p[2]);
        best = best.min(((p[0] - c[0]).powi(2) + (p[1] - c[1]).powi(2) + (p[2] - c[2]).powi(2)).sqrt());
    }
    best
}

// AI-FUNC-SUMMARY: Verify the repair keeps a rough interface and a free wall where they were: every input surface node within the tolerance of the output surface and every output surface node within it of the input surface, free-face nodes sliding only in their faces, volumes kept to the tolerance, and no bad cell made.
#[test]
fn rough_interface_and_free_faces_keep_their_geometry() {
    let (n, h) = (8, 0.2);
    let (x0, t) = cube(n, h);
    let half = (n / 2) as f64 * h;
    let size = n as f64 * h;
    let dens: Vec<i64> = t.iter().map(|c| if c.iter().map(|&m| x0[m as usize][0]).sum::<f64>() / 4.0 < half { 1 } else { 1000 }).collect();
    let on_box = |p: &[f64; 3]| p.iter().any(|&c| c < 1e-9 || c > size - 1e-9);
    let mut x = x0.clone();
    let mut s = 17u64;
    for (i, p) in x.iter_mut().enumerate() {
        let q = x0[i];
        if on_box(&q) {
            // a node inside the face z = 0 slides in it (bad cells against a free face)
            if q[2] < 1e-9 && q[0] > 1e-9 && q[0] < size - 1e-9 && q[1] > 1e-9 && q[1] < size - 1e-9 && (q[0] - half).abs() > 1e-9 {
                p[0] += 0.42 * h * (rnd(&mut s) - 0.5) * 2.0;
                p[1] += 0.42 * h * (rnd(&mut s) - 0.5) * 2.0;
            }
        } else if (q[0] - half).abs() < 1e-9 {
            // a rough interface: bumps of 4 % of the spacing
            p[0] += 0.04 * h * (rnd(&mut s) - 0.5) * 2.0;
        } else {
            for c in p.iter_mut() {
                *c += 0.45 * h * (rnd(&mut s) - 0.5) * 2.0;
            }
        }
    }
    let flat_x: Vec<f64> = x.iter().flatten().copied().collect();
    let flat_t: Vec<u32> = t.iter().flatten().copied().collect();
    let mut prm = LocalRepairParams::new(Limits { limit: 5.0, min_dihedral: 10.0, min_height: 0.02 });
    prm.slide_boundary = true;
    let tol = prm.surface_tol;
    let out = repair_local(&flat_x, &flat_t, &dens, &vec![false; x.len()], &prm).unwrap();
    let r = &out.report;
    assert!(r.before.bad > 20, "{:?}", r.before);
    assert!(r.after.inverted == 0 && r.after.over_ceiling == 0 && r.after.bad * 4 < r.before.bad, "{:?}", r.after);
    assert_eq!(r.nonmanifold_faces, 0);
    assert_eq!(r.held_nodes, 0, "free-face nodes are not held");
    let (before, _) = RefSurface::build(&x, &t, &dens, 1000, 30.0, 0.0, 0.0);
    let (after, on_free) = RefSurface::build(&out.points, &out.tets, &out.density, 1000, 30.0, 0.0, 0.0);
    for kind in [false, true] {
        let (mut fwd, mut rev) = (0.0f64, 0.0f64);
        for tr in after.tris.iter().filter(|t| t.free == kind) {
            for p in &tr.p {
                fwd = fwd.max(dist_to(&before, p, kind));
            }
        }
        for tr in before.tris.iter().filter(|t| t.free == kind) {
            for p in &tr.p {
                rev = rev.max(dist_to(&after, p, kind));
            }
        }
        assert!(fwd <= 2.0 * tol + 1e-12 && rev <= tol + 1e-12, "kind free = {kind}: output nodes {fwd} from the input surface, input nodes {rev} from the output surface");
    }
    let mut moved_free = 0;
    for (i, p) in out.points.iter().enumerate() {
        if on_free[i] {
            assert!(on_box(p), "free-face node {i} left the box: {p:?}");
            moved_free += usize::from(i < x.len() && *p != x[i]);
        }
    }
    assert!(moved_free > 0, "free-face nodes slide");
    let total: f64 = r.volume_after.values().sum();
    assert!((total - size.powi(3)).abs() < 1e-9, "the box keeps its volume: {total}");
    for d in [1i64, 1000] {
        assert!((r.volume_after[&d] - r.volume_before[&d]).abs() < 2.0 * tol * size * size, "material {d}: {} -> {}", r.volume_before[&d], r.volume_after[&d]);
    }
    let again = repair_local(&flat_x, &flat_t, &dens, &vec![false; x.len()], &prm).unwrap();
    assert!(again.points == out.points && again.tets == out.tets, "deterministic");
}

// AI-FUNC-SUMMARY: Verify the tet-repair subcommand with mode: local reads .npy inputs and writes points, tets, density, is_old and a report that says no bad cell is left.
#[test]
fn tet_repair_pipeline_runs_the_local_mode() {
    use rustmspt::transfer::npy::{read_npy, write_npy_f64, write_npy_i64};
    let (n, h) = (6, 0.25);
    let (x, t, dens, _, _) = damaged_box(n, h, 6, 9);
    let tmp = tempfile::tempdir().expect("tempdir should be created");
    let d = tmp.path();
    write_npy_f64(&d.join("points.npy"), &[x.len(), 3], &x.iter().flatten().copied().collect::<Vec<_>>()).unwrap();
    write_npy_i64(&d.join("tets.npy"), &[t.len(), 4], &t.iter().flatten().map(|&v| i64::from(v)).collect::<Vec<_>>()).unwrap();
    write_npy_i64(&d.join("density.npy"), &[dens.len()], &dens).unwrap();
    write_npy_i64(&d.join("fixed.npy"), &[x.len()], &vec![0; x.len()]).unwrap();
    let yaml = format!(
        "tet_repair:\n  mode: local\n  points: {0}/points.npy\n  tets: {0}/tets.npy\n  density: {0}/density.npy\n  fixed: {0}/fixed.npy\n  output_dir: {0}/out\n  limit: 5\n  min_dihedral: 10\n  min_height: 0.02\n  radius: 0.6\n  max_rounds: 8\n  cpu_max: 2\n",
        d.display()
    );
    let config: rustmspt::config::TetRepairConfig = serde_yaml::from_str(&yaml).unwrap();
    assert_eq!((config.tet_repair.max_patches, config.tet_repair.matrix_density, config.tet_repair.ar_ceiling), (64, 1000, None));
    rustmspt::pipeline::tet_repair::TetRepairPipeline { config }.run().unwrap();
    let rep: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(d.join("out/report.json")).unwrap()).unwrap();
    assert_eq!(rep["method_version"], "tet-repair-local-v3");
    assert!(rep["repair"]["before"]["bad"].as_u64().unwrap() > 0);
    assert_eq!(rep["repair"]["after"]["bad"], 0);
    assert_eq!(rep["repair"]["after"]["inverted"], 0);
    assert_eq!(rep["repair"]["params"]["ar_ceiling"], 10.0);
    assert_eq!(rep["repair"]["nonmanifold_faces"], 0);
    assert_eq!(rep["repair"]["boundary_faces"], rep["repair"]["boundary_faces_in"]);
    let pts = read_npy(&d.join("out/points.npy")).unwrap();
    let cells = read_npy(&d.join("out/tets.npy")).unwrap();
    assert!(pts.shape[0] >= x.len() && pts.shape[1] == 3 && cells.shape[1] == 4);
    assert_eq!(read_npy(&d.join("out/density.npy")).unwrap().shape[0], cells.shape[0]);
    assert_eq!(read_npy(&d.join("out/is_old.npy")).unwrap().shape[0], cells.shape[0]);
    assert_eq!(pts.to_f64().unwrap()[..3], x[0]);
}

// AI-FUNC-SUMMARY: Verify the free-face fold guard: fold_nodes marks exactly the nodes on a cube's edges, the guard is off by default, and with it a matrix cell at a fold counts as bad under the tightened thresholds only.
#[test]
fn fold_guard_marks_fold_nodes_and_tightens_the_thresholds_there() {
    let (n, h) = (4usize, 0.25);
    let (x, t) = cube(n, h);
    let reg = vec![1000i64; t.len()];
    let (refs, on_free) = RefSurface::build(&x, &t, &reg, 1000, 30.0, 0.0002, 0.0002);
    assert!(refs.fold_nodes(x.len(), 0.0).iter().all(|&f| !f), "off at 0 deg");
    let fold = refs.fold_nodes(x.len(), 45.0);
    let side = n as f64 * h;
    for (i, p) in x.iter().enumerate() {
        let on_planes = p.iter().filter(|&&c| c < 1e-9 || c > side - 1e-9).count();
        assert_eq!(fold[i], on_planes >= 2, "node {i} at {p:?}: on a cube edge or not");
        assert!(!fold[i] || on_free[i]);
    }
    assert!(refs.fold_nodes(x.len(), 100.0).iter().all(|&f| !f), "a 90 deg edge is not a fold over 100 deg");
    // Kuhn cells have AR about 1.4 to 1.9: fine for limit 5, bad at a fold once the limit there is 0.2 x 5 = 1
    let flat_x: Vec<f64> = x.iter().flatten().copied().collect();
    let flat_t: Vec<u32> = t.iter().flatten().copied().collect();
    let fixed = vec![false; x.len()];
    let mut prm = LocalRepairParams::new(Limits { limit: 5.0, min_dihedral: 10.0, min_height: 0.02 });
    prm.max_rounds = 0;
    let plain = repair_local(&flat_x, &flat_t, &reg, &fixed, &prm).unwrap().report.before;
    assert_eq!((plain.bad, plain.fold_guard), (0, 0));
    prm.fold_deg = 45.0;
    prm.fold_factor = 0.2;
    let guarded = repair_local(&flat_x, &flat_t, &reg, &fixed, &prm).unwrap().report.before;
    let at_fold = t.iter().filter(|c| c.iter().any(|&m| fold[m as usize])).count();
    assert!(at_fold > 0 && at_fold < t.len());
    assert_eq!((guarded.bad, guarded.fold_guard), (at_fold, at_fold), "every cell at a fold node, and only those");
}

// AI-FUNC-SUMMARY: Verify edge removal (v3): the six cells round an edge become eight on the best triangulation of their ring, with the volume kept, a conforming mesh and a better worst cell; a ring over max_ring or in two regions is refused.
#[test]
fn edge_removal_replaces_a_ring_of_cells_and_only_improves() {
    let n = 6usize;
    let mut x: Vec<[f64; 3]> = (0..n).map(|k| {
        let a = k as f64 * std::f64::consts::TAU / n as f64;
        [2.0 * a.cos(), 0.6 * a.sin(), 0.0]
    }).collect();
    x.push([0.0, 0.0, 1.5]);
    x.push([0.0, 0.0, -1.5]);
    let orient = |t: [u32; 4]| {
        let q: [[f64; 3]; 4] = std::array::from_fn(|c| x[t[c] as usize]);
        if volume(&q) < 0.0 { [t[1], t[0], t[2], t[3]] } else { t }
    };
    let ring: Vec<[u32; 4]> = (0..n as u32).map(|k| orient([6, 7, k, (k + 1) % n as u32])).collect();
    let mut p = LocalPatch::new(&x, &ring, &vec![1; n], &vec![false; 8]);
    let (v0, q0) = (total_volume(&p), p.min_q(&with_reg(&ring), 1.0));
    assert!(!p.remove_edge(6, 7, 5), "a ring of six is over max_ring 5");
    assert!(p.remove_edge(6, 7, 7));
    assert_eq!(p.live, 2 * (n - 2));
    assert!(!p.has_edge(6, 7));
    assert!((total_volume(&p) - v0).abs() < 1e-12);
    assert!(p.min_q(&with_reg(&live(&p)), 1.0) > q0);
    assert_eq!(face_census(&live(&p)).1, 0);
    let mut reg = vec![1i64; n];
    reg[0] = 2;
    let mut mixed = LocalPatch::new(&x, &ring, &reg, &vec![false; 8]);
    assert!(!mixed.remove_edge(6, 7, 7), "no edge removal across two regions");
}

// AI-FUNC-SUMMARY: Verify seams (v3): faces between two non-matrix regions are reference triangles without an into-matrix normal, a node inside a seam is a movable wall node (fixed with hold_seams, as v2), and the repair of a mesh with a seam keeps the seam flat and both regions' volumes.
#[test]
fn seam_between_two_regions_is_a_surface_the_repair_keeps() {
    let (nn, h) = (4usize, 0.25);
    let (mut x, t) = cube(nn, h);
    let reg: Vec<i64> = t.iter().map(|c| if c.iter().map(|&n| x[n as usize][2]).sum::<f64>() / 4.0 < 0.5 { 2001 } else { 2002 }).collect();
    let (refs, _) = RefSurface::build(&x, &t, &reg, 1000, 30.0, 0.0002, 0.0002);
    let seam: Vec<_> = refs.tris.iter().filter(|r| !r.free).collect();
    assert_eq!(seam.len(), 2 * nn * nn);
    assert!(seam.iter().all(|r| r.into == [0.0; 3] && r.fnorm[2] > 0.999), "seam triangles: out of the smaller label, no film normal");
    let centre = ((2 * (nn + 1) + 2) * (nn + 1) + 2) as u32;
    for hold in [false, true] {
        let mut p = LocalPatch::new(&x, &t, &reg, &vec![false; x.len()]);
        tag_walls(&mut p, 1000, hold);
        assert!(p.wall[centre as usize]);
        assert_eq!(p.fix[centre as usize], hold);
    }
    // squash the cells round one seam node sideways: the repair must fix them without leaving the plane z = 0.5
    let mut s = 7u64;
    for (i, q) in x.iter_mut().enumerate() {
        let inner = q.iter().all(|&c| c > 1e-9 && c < 1.0 - 1e-9);
        if inner {
            let on_seam = (q[2] - 0.5).abs() < 1e-9;
            q[0] += 0.2 * h * (rnd(&mut s) - 0.5);
            q[1] += 0.2 * h * (rnd(&mut s) - 0.5);
            if !on_seam {
                q[2] += 0.2 * h * (rnd(&mut s) - 0.5);
            }
            if i as u32 == centre {
                q[0] += 0.7 * h;
            }
        }
    }
    let flat_p: Vec<f64> = x.iter().flatten().copied().collect();
    let flat_t: Vec<u32> = t.iter().flatten().copied().collect();
    let mut prm = LocalRepairParams::new(Limits { limit: 3.0, min_dihedral: 0.0, min_height: 0.0 });
    prm.radius = 0.6;
    let out = repair_local(&flat_p, &flat_t, &reg, &vec![false; x.len()], &prm).unwrap();
    let rep = &out.report;
    assert!(rep.before.bad > 0, "the squashed cells are bad");
    assert!(rep.after.bad < rep.before.bad && rep.after.inverted == 0);
    assert_eq!(rep.nonmanifold_faces, 0);
    for (k, v) in &rep.volume_before {
        assert!((v - rep.volume_after[k]).abs() < 1e-9, "region {k} keeps its volume (a flat seam)");
    }
    // every node of a seam face is still on the plane
    let mut m = std::collections::BTreeMap::new();
    for (c, d) in out.tets.iter().zip(&out.density) {
        for k in 0..4 {
            let mut g = [c[(k + 1) % 4], c[(k + 2) % 4], c[(k + 3) % 4]];
            g.sort_unstable();
            m.entry(g).or_insert_with(Vec::new).push(*d);
        }
    }
    let mut n_seam = 0;
    for (g, d) in &m {
        if d.len() == 2 && d[0] != d[1] {
            n_seam += 1;
            assert!(g.iter().all(|&n| (out.points[n as usize][2] - 0.5).abs() < 2.1e-4));
        }
    }
    assert!(n_seam > 0);
}
