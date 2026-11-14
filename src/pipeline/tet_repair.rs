use crate::config::TetRepairConfig;
use crate::error::{Result, RustMsptError};
use crate::geometry::tet_repair::{repair, RepairParams};
use crate::pipeline::{run_in_cpu_pool, Pipeline};
use crate::transfer::npy::{read_npy, write_npy_f64, write_npy_i64};
use std::path::Path;
use std::time::Instant;

pub const METHOD_VERSION: &str = "tet-repair-v4";

pub struct TetRepairPipeline {
    pub config: TetRepairConfig,
}

impl Pipeline for TetRepairPipeline {
    // AI-FUNC-SUMMARY:
    // Purpose: Repair inverted cells and cells over the limit (optional edge splits first, then flips, optional edge collapses, node moves, the joint pass) and write the mesh and a report.
    // Inputs: self.config (paths, limit, sweeps, wall_tol, padding, joint_tol, seed, worker cap, optional dihedral and height thresholds, optional region and rings, optional collapse and its surface tolerance, optional split with its size field and ratio).
    // Returns: Ok, or an error for unreadable or ragged arrays, an index out of range, or an I/O failure.
    // Side effects: Reads four to seven .npy files; creates output_dir and writes points.npy, tets.npy, density.npy, report.json; prints one summary line.
    // Notes: See docs/en-us/algorithms/tet-repair.md. Deterministic for a given seed. `mode: smooth` and `mode: local` read the same four arrays and hand over to run_smooth / run_local.
    fn run(&self) -> Result<()> {
        let c = &self.config.tet_repair;
        let started = Instant::now();
        let points = read_npy(Path::new(&c.points))?;
        let tets = read_npy(Path::new(&c.tets))?;
        let density = read_npy(Path::new(&c.density))?;
        let fixed = read_npy(Path::new(&c.fixed))?;
        if points.shape.last() != Some(&3) || tets.shape.last() != Some(&4) {
            return Err(RustMsptError::InvalidConfig("points must be (n, 3) and tets (m, 4)".into()));
        }
        let layer = match &c.layer {
            Some(path) => read_npy(Path::new(path))?.to_index()?,
            None => Vec::new(),
        };
        let pts = points.to_f64()?;
        let cells = tets.to_index()?;
        let dens: Vec<i64> = density.to_index()?.into_iter().map(i64::from).collect();
        let pinned: Vec<bool> = fixed.to_index()?.into_iter().map(|v| v != 0).collect();
        let region = match &c.region {
            Some(path) => Some(read_npy(Path::new(path))?.to_index()?),
            None => None,
        };
        if c.mode == "smooth" {
            return run_smooth(c, started, &pts, &cells, &dens, &pinned, region.as_deref());
        }
        if c.mode == "local" {
            return run_local(c, started, &pts, &cells, &dens, &pinned);
        }
        if c.mode != "flip" {
            return Err(RustMsptError::InvalidConfig(format!("tet_repair.mode must be flip, smooth or local, not {}", c.mode)));
        }
        let size = match &c.size {
            Some(path) => Some(read_npy(Path::new(path))?.to_f64()?),
            None => None,
        };
        let prm = RepairParams {
            limit: c.limit,
            sweeps: c.sweeps,
            wall_tol: c.wall_tol,
            padding: c.padding,
            joint_tol: c.joint_tol,
            seed: c.seed,
            min_dihedral: c.min_dihedral,
            min_height: c.min_height,
            region,
            rings: c.rings,
            no_worse: c.no_worse,
            collapse: c.collapse,
            collapse_tol: c.collapse_tol,
            split: c.split,
            size,
            split_ratio: c.split_ratio,
        };
        let read_s = started.elapsed().as_secs_f64();
        let t = Instant::now();
        let (out, workers) = run_in_cpu_pool("tet-repair", c.cpu_max, || {
            Ok((repair(&pts, &cells, &dens, &pinned, &layer, &prm)?, rayon::current_num_threads()))
        })?;
        let repair_s = t.elapsed().as_secs_f64();
        let dir = Path::new(&c.output_dir);
        std::fs::create_dir_all(dir)?;
        let flat_p: Vec<f64> = out.points.iter().flatten().copied().collect();
        let flat_t: Vec<i64> = out.tets.iter().flatten().map(|&v| i64::from(v)).collect();
        write_npy_f64(&dir.join("points.npy"), &[out.points.len(), 3], &flat_p)?;
        write_npy_i64(&dir.join("tets.npy"), &[out.tets.len(), 4], &flat_t)?;
        write_npy_i64(&dir.join("density.npy"), &[out.density.len()], &out.density)?;
        let identity = crate::version::build_identity();
        let report = serde_json::json!({
            "method_version": METHOD_VERSION,
            "tool": serde_json::to_value(&identity).unwrap_or(serde_json::Value::Null),
            "params": {
                "limit": prm.limit, "sweeps": prm.sweeps, "wall_tol": prm.wall_tol,
                "padding": prm.padding, "joint_tol": prm.joint_tol, "seed": prm.seed,
                "min_dihedral": prm.min_dihedral, "min_height": prm.min_height,
                "region_cells": prm.region.as_ref().map(|r| r.len()), "rings": prm.rings, "no_worse": prm.no_worse,
                "collapse": prm.collapse, "collapse_tol": prm.collapse_tol,
                "split": prm.split, "split_ratio": prm.split_ratio, "size": c.size,
            },
            "points": out.points.len(),
            "cells": out.tets.len(),
            "repair": out.report,
            "workers": workers,
            "wall_time_s": {"read": read_s, "repair": repair_s, "total": started.elapsed().as_secs_f64()},
        });
        std::fs::write(dir.join("report.json"), serde_json::to_string_pretty(&report).unwrap_or_default())?;
        println!(
            "[tet-repair] {} cells: {} bad before, {} splits, {} flips, {} collapses, {} nodes moved; {} inverted and {} over {} after; {:.2} s",
            out.tets.len(),
            out.report.bad_before,
            out.report.splits.len(),
            out.report.flips.len(),
            out.report.collapses.len(),
            out.report.nodes_moved.len(),
            out.report.inverted_after,
            out.report.over_limit_after,
            prm.limit,
            repair_s
        );
        Ok(())
    }
}

pub const SMOOTH_METHOD_VERSION: &str = "tet-repair-smooth-v1";

// AI-FUNC-SUMMARY:
// Purpose: The smooth-first local repair (mode: smooth): run geometry::tet_smooth::repair_smooth and write its mesh and bookkeeping.
// Inputs: the config block, the start time, points, cells, density, fixed flags, optional region cells.
// Returns: Ok, or an error for unreadable arrays or an I/O failure.
// Side effects: Writes points.npy, tets.npy, density.npy, domain.npy, kept_rows.npy, removed_rows.npy, node_moved.npy,
//   new_patch.npy, removed_patch.npy and report.json under output_dir; prints progress to stderr and one summary line.
// Notes: Kept cells come first in the input order, then the new cells; node numbering is kept and no node is added.
fn run_smooth(
    c: &crate::config::tet_repair::TetRepairParams,
    started: Instant,
    pts: &[f64],
    cells: &[u32],
    dens: &[i64],
    pinned: &[bool],
    region: Option<&[u32]>,
) -> Result<()> {
    use crate::geometry::tet_smooth::{quality::Limits, repair_smooth, SmoothRepairParams};
    let domain: Option<Vec<i64>> = match &c.domain {
        Some(path) => Some(read_npy(Path::new(path))?.to_index()?.into_iter().map(i64::from).collect()),
        None => None,
    };
    let lim = Limits { limit: c.limit, min_dihedral: c.min_dihedral.unwrap_or(0.0), min_height: c.min_height.unwrap_or(0.0) };
    let mut prm = SmoothRepairParams::new(lim);
    prm.rings = c.rings;
    prm.tol = c.surface_tol;
    prm.surface_collapse = c.surface_collapse;
    prm.region_only = c.region_only;
    prm.coarsen_beta = c.coarsen_beta;
    prm.coarsen_gamma = c.coarsen_gamma;
    let read_s = started.elapsed().as_secs_f64();
    let t = Instant::now();
    let (out, workers) = run_in_cpu_pool("tet-repair", c.cpu_max, || {
        Ok((repair_smooth(pts, cells, dens, domain.as_deref(), pinned, region, &prm)?, rayon::current_num_threads()))
    })?;
    let repair_s = t.elapsed().as_secs_f64();
    let dir = Path::new(&c.output_dir);
    std::fs::create_dir_all(dir)?;
    let flat_p: Vec<f64> = out.points.iter().flatten().copied().collect();
    let flat_t: Vec<i64> = out.tets.iter().flatten().map(|&v| i64::from(v)).collect();
    let i64s = |v: &[u32]| v.iter().map(|&x| i64::from(x)).collect::<Vec<i64>>();
    write_npy_f64(&dir.join("points.npy"), &[out.points.len(), 3], &flat_p)?;
    write_npy_i64(&dir.join("tets.npy"), &[out.tets.len(), 4], &flat_t)?;
    write_npy_i64(&dir.join("density.npy"), &[out.density.len()], &out.density)?;
    write_npy_i64(&dir.join("domain.npy"), &[out.domain.len()], &out.domain)?;
    write_npy_i64(&dir.join("kept_rows.npy"), &[out.kept_rows.len()], &i64s(&out.kept_rows))?;
    write_npy_i64(&dir.join("removed_rows.npy"), &[out.removed_rows.len()], &i64s(&out.removed_rows))?;
    write_npy_i64(&dir.join("new_patch.npy"), &[out.new_patch.len()], &i64s(&out.new_patch))?;
    write_npy_i64(&dir.join("removed_patch.npy"), &[out.removed_patch.len()], &i64s(&out.removed_patch))?;
    write_npy_f64(&dir.join("node_moved.npy"), &[out.moved.len()], &out.moved)?;
    let identity = crate::version::build_identity();
    let report = serde_json::json!({
        "method_version": SMOOTH_METHOD_VERSION,
        "tool": serde_json::to_value(&identity).unwrap_or(serde_json::Value::Null),
        "points": out.points.len(),
        "cells": out.tets.len(),
        "repair": out.report,
        "workers": workers,
        "wall_time_s": {"read": read_s, "repair": repair_s, "total": started.elapsed().as_secs_f64()},
    });
    std::fs::write(dir.join("report.json"), serde_json::to_string_pretty(&report).unwrap_or_default())?;
    let r = &report["repair"];
    println!(
        "[tet-repair smooth] {} cells: {} bad before, {} after ({} inverted), worst {:.3}; {} removed, {} new, {} nodes moved; {:.2} s",
        out.tets.len(), r["bad_before"], r["bad_after"], r["inverted_after"], r["worst_after"].as_f64().unwrap_or(f64::NAN),
        r["cells_removed"], r["cells_new"], r["nodes_moved_gt_1nm"], repair_s
    );
    Ok(())
}

pub const LOCAL_METHOD_VERSION: &str = "tet-repair-local-v3";

// AI-FUNC-SUMMARY:
// Purpose: The local repair (mode: local): run geometry::tet_local::repair_local and write its mesh and report.
// Inputs: the config block, the start time, points, cells, density, fixed flags.
// Returns: Ok; an error for bad arrays, an I/O failure, or (after writing everything) a result with a face in more than two cells or a changed number of boundary faces.
// Side effects: Writes points.npy, tets.npy, density.npy, is_old.npy and report.json under output_dir; prints progress to stderr and one summary line.
// Notes: Input nodes keep their rows and new nodes follow; untouched cells come first in input order, then each patch's cells.
fn run_local(c: &crate::config::tet_repair::TetRepairParams, started: Instant, pts: &[f64], cells: &[u32], dens: &[i64], pinned: &[bool]) -> Result<()> {
    use crate::geometry::tet_local::{repair_local, LocalRepairParams};
    use crate::geometry::tet_smooth::quality::Limits;
    let lim = Limits { limit: c.limit, min_dihedral: c.min_dihedral.unwrap_or(0.0), min_height: c.min_height.unwrap_or(0.0) };
    let mut prm = LocalRepairParams::new(lim);
    prm.ar_ceiling = c.ar_ceiling.unwrap_or(2.0 * c.limit);
    prm.radius = c.radius;
    prm.max_rounds = c.max_rounds;
    prm.max_patches = c.max_patches;
    prm.patch_seconds = c.patch_seconds;
    prm.total_seconds = c.total_seconds;
    prm.max_growth = c.max_growth;
    prm.surface_tol = c.local_surface_tol.unwrap_or(prm.surface_tol);
    prm.matrix_density = c.matrix_density;
    prm.feature_deg = c.feature_angle;
    prm.curve_max = c.curve_max.unwrap_or(prm.surface_tol);
    prm.boundary_tol = c.boundary_tol.unwrap_or(prm.surface_tol);
    prm.surface_swap = c.surface_swap;
    prm.fold_deg = c.fold_angle.unwrap_or(0.0);
    prm.fold_factor = c.fold_factor.unwrap_or(prm.fold_factor);
    prm.fold_tol = c.fold_tol.unwrap_or(prm.boundary_tol);
    prm.active_rings = c.active_rings.map_or(prm.active_rings, |r| if r >= 1000 { usize::MAX } else { r });
    prm.rescue_rounds = c.rescue_rounds.unwrap_or(prm.rescue_rounds);
    prm.edge_ring = c.edge_ring.unwrap_or(prm.edge_ring);
    prm.hold_seams = c.seams.as_deref() == Some("hold");
    prm.retry = c.retry.unwrap_or(true);
    prm.slide_boundary = match c.boundary.as_str() {
        "hold" => false,
        "slide" => true,
        other => return Err(RustMsptError::InvalidConfig(format!("tet_repair.boundary must be hold or slide, not {other}"))),
    };
    let read_s = started.elapsed().as_secs_f64();
    let t = Instant::now();
    let (out, workers) = run_in_cpu_pool("tet-repair", c.cpu_max, || Ok((repair_local(pts, cells, dens, pinned, &prm)?, rayon::current_num_threads())))?;
    let repair_s = t.elapsed().as_secs_f64();
    let dir = Path::new(&c.output_dir);
    std::fs::create_dir_all(dir)?;
    let flat_p: Vec<f64> = out.points.iter().flatten().copied().collect();
    let flat_t: Vec<i64> = out.tets.iter().flatten().map(|&v| i64::from(v)).collect();
    let old: Vec<i64> = out.is_old.iter().map(|&o| i64::from(o)).collect();
    write_npy_f64(&dir.join("points.npy"), &[out.points.len(), 3], &flat_p)?;
    write_npy_i64(&dir.join("tets.npy"), &[out.tets.len(), 4], &flat_t)?;
    write_npy_i64(&dir.join("density.npy"), &[out.density.len()], &out.density)?;
    write_npy_i64(&dir.join("is_old.npy"), &[old.len()], &old)?;
    let identity = crate::version::build_identity();
    let report = serde_json::json!({
        "method_version": LOCAL_METHOD_VERSION,
        "tool": serde_json::to_value(&identity).unwrap_or(serde_json::Value::Null),
        "points": out.points.len(),
        "cells": out.tets.len(),
        "repair": out.report,
        "workers": workers,
        "wall_time_s": {"read": read_s, "repair": repair_s, "total": started.elapsed().as_secs_f64()},
    });
    std::fs::write(dir.join("report.json"), serde_json::to_string_pretty(&report).unwrap_or_default())?;
    let r = &out.report;
    println!(
        "[tet-repair local] {} cells: {} bad before, {} after ({} inverted, {} over AR {}), {} rounds; AR max {:.3}, dihedral min {:.2}, height min {:.5}; {} replaced, {} new, {} nodes added; {:.2} s",
        out.tets.len(), r.before.bad, r.after.bad, r.after.inverted, r.after.over_ceiling, prm.ar_ceiling, r.rounds.len(),
        r.after.ar_max, r.after.dihedral_min, r.after.height_min, r.cells_replaced, r.cells_new, r.nodes_out - r.nodes_in, repair_s
    );
    if r.nonmanifold_faces > 0 || (!prm.slide_boundary && r.boundary_faces != r.boundary_faces_in) {
        return Err(RustMsptError::InvalidConfig(format!(
            "tet-repair local: invalid result ({} faces in more than two cells, boundary faces {} -> {})",
            r.nonmanifold_faces, r.boundary_faces_in, r.boundary_faces
        )));
    }
    Ok(())
}
