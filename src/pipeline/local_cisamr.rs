use crate::config::LocalCisamrConfig;
use crate::error::{Result, RustMsptError};
use crate::geometry::local_cisamr::{conform_layer_mesh, fill_shell_mesh_ex, y_cavity_build, ConformParams, YParams};
use crate::pipeline::{run_in_cpu_pool, Pipeline};
use crate::transfer::npy::{read_npy, write_npy_f64, write_npy_i64};
use std::path::Path;
use std::time::Instant;

pub const METHOD_VERSION: &str = "local-cisamr-v1";

pub struct LocalCisamrPipeline {
    pub config: LocalCisamrConfig,
}

fn vec3_from_flat(v: &[f64]) -> Vec<[f64; 3]> {
    v.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect()
}

fn u3_from_flat(v: &[u32]) -> Vec<[usize; 3]> {
    v.chunks_exact(3)
        .map(|c| [c[0] as usize, c[1] as usize, c[2] as usize])
        .collect()
}

fn u2_from_flat(v: &[u32]) -> Vec<[usize; 2]> {
    v.chunks_exact(2)
        .map(|c| [c[0] as usize, c[1] as usize])
        .collect()
}

fn u4_from_flat(v: &[u32]) -> Vec<[usize; 4]> {
    v.chunks_exact(4)
        .map(|c| [c[0] as usize, c[1] as usize, c[2] as usize, c[3] as usize])
        .collect()
}

impl Pipeline for LocalCisamrPipeline {
    // AI-FUNC-SUMMARY:
    // Purpose: Run `local-cisamr` (`y_cavity` or `fill_shell`) in a bounded Rayon pool and write `.npy` outputs + `report.json`.
    // Inputs: `self.config`.
    // Returns: Ok(()) or error on invalid arrays / geometry failure / I/O error.
    // Side effects: Creates `output_dir`, writes `.npy` arrays and `report.json`.
    fn run(&self) -> Result<()> {
        let c = &self.config.local_cisamr;
        let started = Instant::now();
        let pts_arr = read_npy(Path::new(&c.points))?;
        if pts_arr.shape.last() != Some(&3) {
            return Err(RustMsptError::InvalidConfig("points must be (n, 3)".into()));
        }
        let pts = vec3_from_flat(&pts_arr.to_f64()?);
        let dir = Path::new(&c.output_dir);
        std::fs::create_dir_all(dir)?;

        match c.mode.as_str() {
            "y_cavity" => {
                let tets_p = c.tets.as_deref().ok_or_else(|| {
                    RustMsptError::InvalidConfig("local_cisamr.tets is required in y_cavity mode".into())
                })?;
                let sp_p = c.sheet_points.as_deref().ok_or_else(|| {
                    RustMsptError::InvalidConfig("local_cisamr.sheet_points is required in y_cavity mode".into())
                })?;
                let sf_p = c.sheet_faces.as_deref().ok_or_else(|| {
                    RustMsptError::InvalidConfig("local_cisamr.sheet_faces is required in y_cavity mode".into())
                })?;

                let tets_arr = read_npy(Path::new(tets_p))?;
                let sp_arr = read_npy(Path::new(sp_p))?;
                let sf_arr = read_npy(Path::new(sf_p))?;
                if tets_arr.shape.last() != Some(&4)
                    || sp_arr.shape.last() != Some(&3)
                    || sf_arr.shape.last() != Some(&3)
                {
                    return Err(RustMsptError::InvalidConfig(
                        "tets must be (m,4), sheet_points (n,3), sheet_faces (k,3)".into(),
                    ));
                }
                let tets = u4_from_flat(&tets_arr.to_index()?);
                let sv = vec3_from_flat(&sp_arr.to_f64()?);
                let sf = u3_from_flat(&sf_arr.to_index()?);

                let (cv, cl) = match (&c.curve_points, &c.curve_segments) {
                    (Some(cp_p), Some(cl_p)) => {
                        let cp = vec3_from_flat(&read_npy(Path::new(cp_p))?.to_f64()?);
                        let cl_v = u2_from_flat(&read_npy(Path::new(cl_p))?.to_index()?);
                        (Some(cp), Some(cl_v))
                    }
                    _ => (None, None),
                };

                let prm = YParams {
                    h: c.h,
                    ring: c.ring,
                    margin: c.margin.unwrap_or(0.5 * c.h),
                    buf_um: c.buf_um,
                    seed: c.seed,
                };
                let read_s = started.elapsed().as_secs_f64();
                let t_work = Instant::now();
                let (res, workers) = run_in_cpu_pool("local-cisamr", c.cpu_max, || {
                    let r = y_cavity_build(&pts, &tets, &sv, &sf, cv.as_deref(), cl.as_deref(), &prm)?;
                    Ok((r, rayon::current_num_threads()))
                })?;
                let work_s = t_work.elapsed().as_secs_f64();

                let flat_sub_p: Vec<f64> = res.sub_points.iter().flatten().copied().collect();
                let flat_sub_t: Vec<i64> = res.sub_tets.iter().flatten().map(|&v| v as i64).collect();
                let blk_i64: Vec<i64> = res.block_cells.iter().map(|&v| v as i64).collect();
                let sf_loc_i64: Vec<i64> = res.stitch_fixed.iter().map(|&v| v as i64).collect();
                let sg_i64: Vec<i64> = res.stitch_global.iter().map(|&v| v as i64).collect();
                let kept_i64: Vec<i64> = res.outer_kept_cells.iter().map(|&v| v as i64).collect();

                write_npy_f64(&dir.join("sub_points.npy"), &[res.sub_points.len(), 3], &flat_sub_p)?;
                write_npy_i64(&dir.join("sub_tets.npy"), &[res.sub_tets.len(), 4], &flat_sub_t)?;
                write_npy_i64(&dir.join("block_cells.npy"), &[blk_i64.len()], &blk_i64)?;
                write_npy_i64(&dir.join("stitch_fixed.npy"), &[sf_loc_i64.len()], &sf_loc_i64)?;
                write_npy_i64(&dir.join("stitch_global.npy"), &[sg_i64.len()], &sg_i64)?;
                write_npy_i64(&dir.join("outer_kept_cells.npy"), &[kept_i64.len()], &kept_i64)?;

                let identity = crate::version::build_identity();
                let report = serde_json::json!({
                    "method_version": METHOD_VERSION,
                    "mode": "y_cavity",
                    "tool": serde_json::to_value(&identity).unwrap_or(serde_json::Value::Null),
                    "params": {
                        "h": prm.h, "ring": prm.ring, "margin": prm.margin, "buf_um": prm.buf_um, "seed": prm.seed,
                    },
                    "stats": res.stats,
                    "workers": workers,
                    "wall_time_s": {"read": read_s, "work": work_s, "total": started.elapsed().as_secs_f64()},
                });
                std::fs::write(dir.join("report.json"), serde_json::to_string_pretty(&report).unwrap_or_default())?;
                println!(
                    "[local-cisamr y_cavity] sub {} cells ({} bcc, {} fill), workers={}, {:.2} s",
                    res.stats.sub_cells, res.stats.bcc_block_cells, res.stats.fill_cells, workers, work_s
                );
                Ok(())
            }
            "fill_shell" => {
                let of_p = c.outer_faces.as_deref().ok_or_else(|| {
                    RustMsptError::InvalidConfig("local_cisamr.outer_faces is required in fill_shell mode".into())
                })?;
                let outer_f = u3_from_flat(&read_npy(Path::new(of_p))?.to_index()?);
                let inner_f = match &c.inner_faces {
                    Some(p) => Some(u3_from_flat(&read_npy(Path::new(p))?.to_index()?)),
                    None => None,
                };
                let extra: Option<Vec<usize>> = match &c.extra_nodes {
                    Some(p) => Some(
                        read_npy(Path::new(p))?
                            .to_index()?
                            .into_iter()
                            .map(|v| v as usize)
                            .collect(),
                    ),
                    None => None,
                };
                let t_work = Instant::now();
                let (res, workers) = run_in_cpu_pool("local-cisamr", c.cpu_max, || {
                    let r = fill_shell_mesh_ex(
                        &pts,
                        &outer_f,
                        inner_f.as_deref(),
                        extra.as_deref(),
                        c.seed,
                        c.allow_missing,
                    )?;
                    Ok((r, rayon::current_num_threads()))
                })?;
                let work_s = t_work.elapsed().as_secs_f64();
                let flat_ft: Vec<i64> = res.fill_tets.iter().flatten().map(|&v| v as i64).collect();
                write_npy_i64(&dir.join("fill_tets.npy"), &[res.fill_tets.len(), 4], &flat_ft)?;
                if c.allow_missing {
                    let flat_mf: Vec<i64> = res.missing_faces.iter().flatten().map(|&v| v as i64).collect();
                    write_npy_i64(
                        &dir.join("missing_faces.npy"),
                        &[res.missing_faces.len(), 3],
                        &flat_mf,
                    )?;
                }
                let identity = crate::version::build_identity();
                let report = serde_json::json!({
                    "method_version": METHOD_VERSION,
                    "mode": "fill_shell",
                    "tool": serde_json::to_value(&identity).unwrap_or(serde_json::Value::Null),
                    "fill_cells": res.fill_tets.len(),
                    "recovered": res.recovered,
                    "missing": res.missing_faces.len(),
                    "extra_nodes": extra.as_ref().map_or(0, Vec::len),
                    "workers": workers,
                    "wall_time_s": work_s,
                });
                std::fs::write(dir.join("report.json"), serde_json::to_string_pretty(&report).unwrap_or_default())?;
                println!(
                    "[local-cisamr fill_shell] {} cells, {} recovered, {} missing, {:.2} s",
                    res.fill_tets.len(),
                    res.recovered,
                    res.missing_faces.len(),
                    work_s
                );
                Ok(())
            }
            "conform_layer" => {
                let tets_p = c.tets.as_deref().ok_or_else(|| {
                    RustMsptError::InvalidConfig("local_cisamr.tets is required in conform_layer mode".into())
                })?;
                let cf_p = c.cut_faces.as_deref().ok_or_else(|| {
                    RustMsptError::InvalidConfig("local_cisamr.cut_faces is required in conform_layer mode".into())
                })?;
                let sp_p = c.sheet_points.as_deref().ok_or_else(|| {
                    RustMsptError::InvalidConfig("local_cisamr.sheet_points is required in conform_layer mode".into())
                })?;
                let sf_p = c.sheet_faces.as_deref().ok_or_else(|| {
                    RustMsptError::InvalidConfig("local_cisamr.sheet_faces is required in conform_layer mode".into())
                })?;
                let tets = u4_from_flat(&read_npy(Path::new(tets_p))?.to_index()?);
                let cut_faces = u3_from_flat(&read_npy(Path::new(cf_p))?.to_index()?);
                let sv = vec3_from_flat(&read_npy(Path::new(sp_p))?.to_f64()?);
                let sf = u3_from_flat(&read_npy(Path::new(sf_p))?.to_index()?);
                let fixed: Vec<usize> = match &c.fixed_nodes {
                    Some(fp) => read_npy(Path::new(fp))?
                        .to_index()?
                        .into_iter()
                        .map(|v| v as usize)
                        .collect(),
                    None => Vec::new(),
                };
                let (cv, cl) = match (&c.curve_points, &c.curve_segments) {
                    (Some(cp_p), Some(cl_p)) => (
                        Some(vec3_from_flat(&read_npy(Path::new(cp_p))?.to_f64()?)),
                        Some(u2_from_flat(&read_npy(Path::new(cl_p))?.to_index()?)),
                    ),
                    _ => (None, None),
                };
                let (fv, fl) = match (&c.fold_points, &c.fold_segments) {
                    (Some(fp_p), Some(fl_p)) => (
                        Some(vec3_from_flat(&read_npy(Path::new(fp_p))?.to_f64()?)),
                        Some(u2_from_flat(&read_npy(Path::new(fl_p))?.to_index()?)),
                    ),
                    _ => (None, None),
                };
                let prm = ConformParams {
                    h: c.h,
                    rounds: c.rounds.unwrap_or(12),
                    smooth_iters: c.smooth_iters.unwrap_or(4),
                    max_ar: c.max_ar.unwrap_or(12.0),
                    min_dihedral: c.min_dihedral.unwrap_or(3.0),
                };
                let t_work = Instant::now();
                let (res, workers) = run_in_cpu_pool("local-cisamr", c.cpu_max, || {
                    let r = conform_layer_mesh(
                        &pts,
                        &tets,
                        &cut_faces,
                        &sv,
                        &sf,
                        &fixed,
                        cv.as_deref(),
                        cl.as_deref(),
                        fv.as_deref(),
                        fl.as_deref(),
                        &prm,
                    )?;
                    Ok((r, rayon::current_num_threads()))
                })?;
                let work_s = t_work.elapsed().as_secs_f64();
                let flat_p: Vec<f64> = res.points.iter().flatten().copied().collect();
                let flat_t: Vec<i64> = res.tets.iter().flatten().map(|&v| v as i64).collect();
                write_npy_f64(&dir.join("points.npy"), &[res.points.len(), 3], &flat_p)?;
                write_npy_i64(&dir.join("tets.npy"), &[res.tets.len(), 4], &flat_t)?;
                let identity = crate::version::build_identity();
                let report = serde_json::json!({
                    "method_version": METHOD_VERSION,
                    "mode": "conform_layer",
                    "tool": serde_json::to_value(&identity).unwrap_or(serde_json::Value::Null),
                    "params": {
                        "h": prm.h,
                        "rounds": prm.rounds,
                        "smooth_iters": prm.smooth_iters,
                        "max_ar": prm.max_ar,
                        "min_dihedral": prm.min_dihedral,
                    },
                    "stats": res.stats,
                    "workers": workers,
                    "wall_time_s": work_s,
                });
                std::fs::write(dir.join("report.json"), serde_json::to_string_pretty(&report).unwrap_or_default())?;
                println!(
                    "[local-cisamr conform_layer] bridges_split={}, dist_med={:.4}, dist_p90={:.4}, dist_max={:.4}, {:.2} s",
                    res.stats.bridge_edges_split,
                    res.stats.dist_med_um,
                    res.stats.dist_p90_um,
                    res.stats.dist_max_um,
                    work_s
                );
                Ok(())
            }
            other => Err(RustMsptError::InvalidConfig(format!(
                "local_cisamr.mode must be y_cavity, fill_shell, or conform_layer, not {other}"
            ))),
        }
    }
}
