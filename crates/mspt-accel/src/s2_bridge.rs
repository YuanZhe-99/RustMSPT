use mspt_core::compute::exact_memory::ExactMemoryPlan;
use mspt_core::types::{BoundingBox, Mesh};
use mspt_geom::s2::{
    calculate_s2, fill_missing_s2_with_smooth_interpolation, shell_offset_iter,
};
use mspt_geom::volume::volume_fraction_in_bbox;

// AI-FUNC-SUMMARY:
// Purpose: Compute S2 with optional GPU acceleration for Monte Carlo method.
// Inputs: mesh, bbox, r_max, voxel_pitch, method, samples, optional mutable GPU pipeline.
// Returns: Vec<f64> of S2 values indexed by radius (r=0..r_max).
// Side effects: Dispatches GPU compute if gpu_pipeline is Some and method is monte_carlo/both.
// Notes: GPU execution errors fall back to continuous CPU mesh MC; absent GPU or exact method uses the requested CPU method. Sets r=0 to volume fraction. Only available with feature "gpu".
pub fn calculate_s2_with_gpu(
    mesh: &Mesh,
    bbox: BoundingBox,
    r_max: usize,
    voxel_pitch: f64,
    method: &str,
    samples: usize,
    gpu_pipeline: Option<&mut crate::gpu::s2::GpuS2Pipeline>,
) -> Vec<f64> {
    if let Some(gpu) = gpu_pipeline {
        if method == "monte_carlo" || method == "both" {
            let t0 = std::time::Instant::now();
            let mut result = match gpu.calculate_s2_gpu(bbox, r_max, samples) {
                Ok(result) => result,
                Err(error) => {
                    eprintln!("[Warning] GPU S2 MC failed: {error}; falling back to CPU mesh MC");
                    return calculate_s2(mesh, bbox, r_max, 0.0, "monte_carlo", samples);
                }
            };
            let elapsed = t0.elapsed().as_secs_f64();
            let vf = volume_fraction_in_bbox(mesh, bbox);
            result[0] = vf;
            println!(
                "[Info] GPU S2 Monte Carlo: {:.3}s, {} radii, {} samples/radius",
                elapsed,
                r_max + 1,
                samples
            );
            return result;
        }
    }
    calculate_s2(mesh, bbox, r_max, voxel_pitch, method, samples)
}

// AI-FUNC-SUMMARY:
// Purpose: Compute exact S2 using GPU voxelization + GPU shell pair counting.
// Inputs: mesh, bbox, r_max, voxel_pitch.
// Returns: Vec<f64> of S2 values for r=0..r_max.
// Side effects: Initializes two GPU pipelines (voxel + shell), dispatches compute.
// Notes: Uses f32 ray-casting for voxelization, then u32 shell pair counting. Only available with feature "gpu".
pub fn calculate_s2_gpu_exact(
    mesh: &Mesh,
    bbox: BoundingBox,
    r_max: usize,
    voxel_pitch: f64,
) -> Vec<f64> {
    match try_calculate_s2_gpu_exact(mesh, bbox, r_max, voxel_pitch) {
        Ok(result) => result,
        Err(error) => {
            eprintln!("[Warning] GPU exact failed: {error}; falling back to CPU exact");
            calculate_s2(mesh, bbox, r_max, voxel_pitch, "exact", 10000)
        }
    }
}

// AI-FUNC-SUMMARY: Compute GPU voxel-exact S2 with checked normalized grid dimensions and explicit errors; leaves fallback policy to the caller.
pub fn try_calculate_s2_gpu_exact(
    mesh: &Mesh,
    bbox: BoundingBox,
    r_max: usize,
    voxel_pitch: f64,
) -> std::result::Result<Vec<f64>, String> {
    try_calculate_s2_gpu_exact_limited(mesh, bbox, r_max, voxel_pitch, None)
}

// AI-FUNC-SUMMARY: Plan the resident exact working set and budget-dependent shell batch before GPU initialization; preserve exact semantics and explicit errors.
pub fn try_calculate_s2_gpu_exact_limited(
    mesh: &Mesh,
    bbox: BoundingBox,
    r_max: usize,
    voxel_pitch: f64,
    limit_mb: Option<u64>,
) -> std::result::Result<Vec<f64>, String> {
    if r_max.checked_add(1).is_none() || r_max > u32::MAX as usize {
        return Err("GPU exact radius count exceeds supported range".into());
    }
    if !voxel_pitch.is_finite() {
        return Err("S2 voxel pitch must be finite".into());
    }
    let voxel_pitch = if voxel_pitch <= 0.0 { 1.0 } else { voxel_pitch };
    let size = bbox.size();
    let mut dims = [0u32; 3];
    for (i, size) in [size.x, size.y, size.z].into_iter().enumerate() {
        let n = (size / voxel_pitch).ceil().max(1.0);
        if !size.is_finite() || size <= 0.0 || !n.is_finite() || n > u32::MAX as f64 {
            return Err("GPU exact grid dimensions exceed supported range".into());
        }
        dims[i] = n as u32;
    }
    let [nx, ny, nz] = dims;
    let total_vox = nx
        .checked_mul(ny)
        .and_then(|n| n.checked_mul(nz))
        .ok_or("GPU exact grid cell count overflow")? as usize;
    let memory = ExactMemoryPlan::new(mesh.faces.len(), total_vox, limit_mb)?;
    memory.check_budget(limit_mb)?;
    let pitch = voxel_pitch as f32;

    let t0 = std::time::Instant::now();

    let mut vox_pipeline = crate::gpu::voxel::GpuVoxelPipeline::new(mesh, bbox)?;
    vox_pipeline.set_regrowth_headroom(
        limit_mb.map(|mb| mb.saturating_mul(1024 * 1024).saturating_sub(memory.peak_bytes)),
    );
    let occupied = vox_pipeline.voxelize_count(nx, ny, nz, pitch)?;
    let vf = occupied as f64 / total_vox as f64;

    if occupied == 0 {
        return Ok(vec![0.0; r_max + 1]);
    }

    let pitch_f64 = voxel_pitch.max(1e-9);
    let half_width = 0.5 / pitch_f64;
    let mut has_support = vec![false; r_max + 1];
    has_support[0] = true;
    let mut offset_count = 0u128;
    let offsets = (1..=r_max)
        .flat_map(|r| {
            let mut shell = shell_offset_iter(r as f64 / pitch_f64, half_width).peekable();
            has_support[r] = shell.peek().is_some();
            shell.map(move |off| (r as u32, off))
        })
        .inspect(|_| offset_count += 1);
    let mut shell_pipeline =
        crate::gpu::s2_shell::GpuShellS2Pipeline::with_device(vox_pipeline.shared_device())?;
    shell_pipeline.set_batch_partial_limit(memory.batch_partials)?;
    let mut result = shell_pipeline.compute_s2_shell_resident_stream(
        &vox_pipeline.occupancy_buffer(),
        dims,
        offsets,
        r_max,
        pitch_f64,
        vf,
    )?;

    fill_missing_s2_with_smooth_interpolation(&mut result, &has_support, vf);
    result[0] = vf;

    let elapsed = t0.elapsed().as_secs_f64();
    println!(
        "[Info] GPU exact S2: {:.3}s, {}x{}x{} grid, {} offsets, {} radii, batch_partials={}, estimated_peak_bytes={}, voxel {}",
        elapsed,
        nx,
        ny,
        nz,
        offset_count,
        r_max + 1,
        memory.batch_partials,
        memory.peak_bytes,
        vox_pipeline.certification_stats().describe()
    );
    Ok(result)
}
