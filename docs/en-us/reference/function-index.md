# Function Index

Master index of every documented function, struct, enum, and constant across `src/`, compiled from the `## Index` table at the top of each [reference](.) document. Each row links to the item's full entry.

| Item | Module | Source | Summary |
|---|---|---|---|
| `GpuVoxelPipeline::resize_grid_buffers` | GPU | `src/gpu/voxel.rs:634` | Manage retained output/readback capacity without rebuilding the pipeline. |
| `GpuVoxelPipeline::release_grid_capacity` | GPU | `src/gpu/voxel.rs:650` | Manage retained output/readback capacity without rebuilding the pipeline. |
| `GpuVolumeTransformPipeline::resize_output_buffers` | GPU | `src/gpu/volume_transform.rs:399` | Manage retained output/readback capacity without rebuilding the pipeline. |
| `GpuVolumeTransformPipeline::release_output_capacity` | GPU | `src/gpu/volume_transform.rs:416` | Manage retained output/readback capacity without rebuilding the pipeline. |
| `read_u32_prefix` | GPU | `src/gpu/runtime.rs:142` | Validate and read only the live staging-buffer prefix. |
| `GpuS2Pipeline::resize_output_buffers` | GPU | `src/gpu/s2.rs:582` | Replace MC output and staging capacity together. |
| `GpuS2Pipeline::release_output_capacity` | GPU | `src/gpu/s2.rs:611` | Release retained MC output/readback peak capacity. |
| `shared_instance` | GPU | `src/gpu/context.rs:270` | Retain one backend instance for non-GL selection. |
| `select_adapter` | GPU | `src/gpu/context.rs:279` | Serialize selection and isolate selected GL adapters. |
| `select_from_instance` | GPU | `src/gpu/context.rs:298` | Apply name/index/default selection within an instance. |
| `request_device` | GPU | `src/gpu/context.rs:255` | Request one logical device from a selected adapter without memoizing failure. |
| `SharedGpuDevice` | GPU | `src/gpu/context.rs:89` | Process-wide shared device/queue/adapter info and compiled-pipeline cache for one selector. |
| `SharedGpuDevice::device` / `queue` / `info` / `is_lost` | GPU | `src/gpu/context.rs` | Accessors for the shared device, queue, adapter info and device-lost flag. |
| `SharedGpuDevice::cached_pipeline` | GPU | `src/gpu/context.rs:125` | Compile a pipeline bundle once per (kind, WGSL source); failures are not cached. |
| `shared_gpu_device` | GPU | `src/gpu/context.rs:165` | Return (creating lazily) the shared device for `RUSTMSPT_GPU_DEVICE`; lost devices are evicted. |
| `shared_device` | GPU | `src/gpu/context.rs:250` | String-error wrapper of `shared_gpu_device` for pipeline constructors. |
| `shared_device_for` | GPU | `src/gpu/context.rs:191` | Cache lookup/creation for one selector under the cache lock; never caches failures. |
| `device_cache` | GPU | `src/gpu/context.rs:171` | Process-wide selector-to-device map. |
| `release_shared_gpu_devices` | GPU | `src/gpu/context.rs:182` | Drop cached devices; called at the end of the CLI entry point. |
| `gpu_device_creation_count` | GPU | `src/gpu/context.rs:149` | Count logical devices created by the shared cache. |
| `gpu_pipeline_build_count` | GPU | `src/gpu/context.rs:154` | Count pipeline bundles compiled by the shared cache. |
| `foreground_blocks` | Pipeline | `src/pipeline/crop.rs:620` | Fixed-block foreground scan with ordered partial results. |
| `ParticleMetrics` | Pipeline | `src/pipeline/split_filter.rs:309` | Cached component volume/aspect/area. |
| `prepare_particle_metrics` | Pipeline | `src/pipeline/split_filter.rs:316` | Prepare requested metrics in stable component order. |
| `SplitFilterPipeline::run_in_pool` | Pipeline | `src/pipeline/split_filter.rs:353` | Execute split-filter inside the configured pool. |
| `GpuScenePipeline::render_views_to` | GPU | `src/gpu/scene_render.rs:410` | Stream owned views in order while reusing scene and target resources. |
| `PreparedScene` | Geometry | `src/geometry/scene_render.rs:135` | Immutable CPU scene accelerator shared across cameras. |
| `PreparedScene::new` | Geometry | `src/geometry/scene_render.rs:142` | Prepare QBVH and materials once. |
| `PreparedScene::render` | Geometry | `src/geometry/scene_render.rs:147` | Render a view with retained preparation and per-task hit scratch. |
| `scene_qbvh_build_count` | Geometry | `src/geometry/scene_render.rs:130` | Process-wide count of scene QBVH builds (one per PreparedScene with geometry). |
| `RenderPipeline::run_in_pool` | Pipeline | `src/pipeline/render.rs:59` | Execute render stages and fallback within the configured pool. |
| `gpu_crop_values_supported` | Pipeline | `src/pipeline/crop.rs:25` | Check exact integer representation for GPU interpolation. |
| `CropPipeline::run_in_pool` | Pipeline | `src/pipeline/crop.rs:1367` | Execute crop stages within the configured pool and report completed-stage wall times. |
| `PlacementParams` | Config | `src/config/placement.rs:22` | The `placement:` block as written in YAML, before validation. |
| `PlacementParams::validate` | Config | `src/config/placement.rs:584` | Applies every cross-field rule and resolves every path into a `ResolvedPlacement`. |
| `ResolvedPlacement` | Config | `src/config/placement.rs:386` | A checked placement block with paths resolved and nothing left optional. |
| `PackDocument` | Config | `src/config/placement.rs:469` | Which engine a `pack` config selected: `Placement` or `Legacy`. |
| `load_pack_document` | Config | `src/config/placement.rs:498` | Two-pass probe deciding which packing engine a config selects. |
| `resolve_against` | Config | `src/config/placement.rs:531` | Lexically joins a config-written path onto the config's directory. |
| `config_dir` | Config | `src/config/placement.rs:547` | The directory a config's relative paths resolve against; `.` when it has none. |
| `require_positive` | Config | `src/config/placement.rs:555` | Refuses a non-finite or non-positive value by field name. |
| `require_non_negative` | Config | `src/config/placement.rs:565` | Refuses a non-finite or negative value by field name. |
| `missing` (placement.rs) | Config | `src/config/placement.rs:902` | Builds the error for a distribution parameter a kind requires. |
| `default_threads` | Config | `src/config/placement.rs:47` | Default thread setting, `-1` meaning every available core. |
| `default_vf_tolerance` | Config | `src/config/placement.rs:279` | Default relative tolerance on the target volume fraction. |
| `load_yaml` | Config | `src/config/mod.rs:52` | Reads a file and deserializes it as YAML into a typed config struct. |
| `parse_box_dimensions` | Config | `src/config/mod.rs:63` | Converts a 3- or 6-element dimensions slice into a `BoundingBox`. |
| `parse_usize_like` | Config | `src/config/deserialize.rs:4` | Parses a `usize` from a string, stripping underscore separators. |
| `deserialize_usize_flexible` | Config | `src/config/deserialize.rs:17` | Serde `deserialize_with` helper: accepts a YAML number or numeric string as `usize`. |
| `deserialize_option_usize_flexible` | Config | `src/config/deserialize.rs:39` | Serde `deserialize_with` helper: accepts a YAML number/string/null as `Option<usize>`. |
| `parse_i32_like` | Config | `src/config/deserialize.rs:61` | Parses an `i32` from a string, stripping underscore separators. |
| `deserialize_option_i32_flexible` | Config | `src/config/deserialize.rs:73` | Serde `deserialize_with` helper: accepts a YAML number/string/null as `Option<i32>`. |
| `default_backend` | Config | `src/config/acceleration.rs:23` | Serde default for `backend`: `"wgpu"`. |
| `default_true` | Config | `src/config/acceleration.rs:27` | Serde default for `cpu_fallback`: `true`. |
| `default_gpu_min_voxels` | Config | `src/config/acceleration.rs:31` | Serde default for `gpu_min_voxels`: `250_000`. |
| `default_gpu_precision` | Config | `src/config/acceleration.rs:40` | Serde default for `gpu_precision`: `"f32"`. |
| `AccelerationConfig::default` | Config | `src/config/acceleration.rs:45` | Rust-level `Default` impl matching the serde defaults. |
| `RustMsptError` | Core & Compute | `src/error.rs:4` | Crate-wide error enum including image encoding failures. |
| `Result` | Core & Compute | `src/error.rs:30` | Type alias `Result<T> = std::result::Result<T, RustMsptError>` used throughout the crate. |
| `cli_path_as_config_relative` | Core & Compute | `src/main.rs:157` | Re-expresses a command-line path so config-relative resolution keeps its meaning. |
| `BoundingBox::intersects_domain` | Core & Compute | `src/types.rs:98` | Whether two boxes meet at all; touching counts. |
| `BuildIdentity` | Core & Compute | `src/version.rs:18` | What this binary is: version, git commit, worktree dirtiness, features, build platform. |
| `build_identity` | Core & Compute | `src/version.rs:36` | Returns the compiled-in build identity; the single source of truth for tool identity. |
| `BuildIdentity::version_detail` | Core & Compute | `src/version.rs:64` | Identity as one line without the program name, for clap's `--version`. |
| `BuildIdentity::version_line` | Core & Compute | `src/version.rs:92` | Identity as one line including the program name. |
| `identity_json` | Core & Compute | `src/version.rs:103` | Serializes the identity as pretty-printed JSON with `null` for undetermined values. |
| `non_empty` (version.rs) | Core & Compute | `src/version.rs:4` | Maps an empty build-script env string to `None`. |
| `build_identity_version_line` | Core & Compute | `src/main.rs:174` | Leaks the version detail as a `&'static str` for clap. |
| `git_output` | Core & Compute | `build.rs:11` | Runs a git command at build time, returning `None` on any failure. |
| `rerun_if_exists` | Core & Compute | `build.rs:25` | Emits a `rerun-if-changed` line only for paths that exist. |
| `emit_rerun_triggers` | Core & Compute | `build.rs:37` | Emits every rerun trigger that can change the recorded identity. |
| `enabled_features` | Core & Compute | `build.rs:62` | Reads enabled cargo features from `CARGO_FEATURE_*`, sorted. |
| `main` (build.rs) | Core & Compute | `build.rs:80` | Stamps the build identity into compile-time environment variables. |
| `Cli` | Core & Compute | `src/main.rs:27` | Top-level clap CLI struct wrapping a `Commands` subcommand. |
| `Commands` | Core & Compute | `src/main.rs:33` | Enum of the 8 CLI subcommands, including Render. |
| `default_config_path` | Core & Compute | `src/main.rs:179` | Builds the default config path under `data/input/`. |
| `pick_config_path` | Core & Compute | `src/main.rs:184` | Chooses a user-supplied config path or falls back to the default. |
| `main` (main.rs) | Core & Compute | `src/main.rs:194` | CLI entry point: parses args, loads config, applies overrides, runs the selected pipeline. |
| `main` (precision_test.rs) | Core & Compute | `src/bin/precision_test.rs:6` | Standalone diagnostic binary comparing S2 computation precision/performance across CPU exact, CPU Monte Carlo, and GPU Monte Carlo methods. |
| `BoundingBox::expanded` | Core & Compute | `src/types.rs:107` | Grows or shrinks a box by the same margin on every side. |
| `Vec3` | Core & Compute | `src/types.rs:2` | 3D vector of `f64` components with basic vector algebra methods. |
| `Vec3::new` | Core & Compute | `src/types.rs:10` | Constructs a vector from x/y/z components. |
| `Vec3::add` | Core & Compute | `src/types.rs:16` | Vector addition. |
| `Vec3::sub` | Core & Compute | `src/types.rs:22` | Vector subtraction. |
| `Vec3::scale` | Core & Compute | `src/types.rs:27` | Scalar multiplication. |
| `Vec3::dot` | Core & Compute | `src/types.rs:32` | Dot product. |
| `Vec3::cross` | Core & Compute | `src/types.rs:37` | Cross product. |
| `BoundingBox` | Core & Compute | `src/types.rs:47` | Axis-aligned box defined by `min`/`max` corners. |
| `BoundingBox::from_size` | Core & Compute | `src/types.rs:54` | Builds a box from the origin to a given size. |
| `BoundingBox::size` | Core & Compute | `src/types.rs:62` | Returns the box's side lengths. |
| `BoundingBox::volume` | Core & Compute | `src/types.rs:67` | Returns the box's (non-negative) volume. |
| `BoundingBox::contains_point` | Core & Compute | `src/types.rs:73` | Tests whether a point lies inside or on the box boundary. |
| `Triangle` | Core & Compute | `src/types.rs:116` | Index triple `(a, b, c)` referencing a mesh's vertex array. |
| `Mesh` | Core & Compute | `src/types.rs:123` | Vertex/face container: `vertices: Vec<Vec3>`, `faces: Vec<Triangle>`. |
| `Mesh::empty` | Core & Compute | `src/types.rs:130` | Constructs an empty mesh. |
| `Mesh::is_empty` | Core & Compute | `src/types.rs:138` | True if the mesh has no vertices or no faces. |
| `AccelerationMode` | Core & Compute | `src/compute/backend.rs:5` | Enum of requested compute modes: `Auto` (default), `Cpu`, `Gpu`. |
| `AccelerationMode::fmt` (Display) | Core & Compute | `src/compute/backend.rs:12` | Formats the mode as `"auto"`/`"cpu"`/`"gpu"`. |
| `BackendCaps` | Core & Compute | `src/compute/backend.rs:23` | Reported capabilities of a selected backend (name, GPU support, buffer size limits). |
| `ComputeBackend` | Core & Compute | `src/compute/backend.rs:31` | Enum of concrete backends actually selected: `Cpu`, or `Gpu { .. }` (feature-gated). |
| `ComputeBackend::name` | Core & Compute | `src/compute/backend.rs:43` | Human-readable backend name. |
| `ComputeBackend::is_gpu` | Core & Compute | `src/compute/backend.rs:52` | Whether the backend is a GPU backend. |
| `ComputeBackend::caps` | Core & Compute | `src/compute/backend.rs:64` | Returns a `BackendCaps` summary for the backend. |
| `ComputeBackend::fmt` (Display) | Core & Compute | `src/compute/backend.rs:87` | Formats as `"cpu"` or `"gpu/wgpu/{adapter_name}"`. |
| `FallbackReason` | Core & Compute | `src/compute/policy.rs:4` | Records why a requested backend could not be honored and what was requested instead. |
| `BackendSelection` | Core & Compute | `src/compute/policy.rs:10` | Result of backend selection: chosen `ComputeBackend` plus optional `FallbackReason`. |
| `select_backend` | Core & Compute | `src/compute/policy.rs:22` | Central CPU/GPU/Auto dispatch policy used by compute-heavy pipelines. |
| `mesh_closedness` | Geometry — Analysis | `src/geometry/metrics.rs:37` | Decides whether a mesh is a closed oriented manifold, and if not, says why. |
| `mesh_is_closed` | Geometry — Analysis | `src/geometry/metrics.rs:23` | Boolean wrapper over `mesh_closedness`. |
| `MeshMetrics` | Geometry — Analysis | `src/geometry/metrics.rs:8` | Struct holding volume, surface area, equivalent diameter, and sphericity. |
| `mesh_is_closed` | Geometry — Analysis | `src/geometry/metrics.rs:23` | Validates that a mesh is a manifold, consistently-oriented, nonzero-volume shell (or set of shells). |
| `mesh_metrics` | Geometry — Analysis | `src/geometry/metrics.rs:149` | Computes volume, surface area, equivalent diameter, and sphericity for a closed mesh. |
| `scale_mesh_to_equivalent_diameter` | Geometry — Analysis | `src/geometry/metrics.rs:182` | Rescales a mesh in place so its equivalent-volume diameter matches a target. |
| `RAY_DIR_GPU` | Geometry — Analysis | `src/geometry/s2.rs:14` | Fixed non-axis-aligned unit ray direction constant, shared with the GPU ray-casting kernels. |
| `index_3d_to_flat` | Geometry — Analysis | `src/geometry/s2.rs:17` | Converts a 3D voxel index to a flat array index (y/z-major strides). |
| `ray_intersects_triangle` | Geometry — Analysis | `src/geometry/s2.rs:27` | Möller–Trumbore ray-triangle intersection test. |
| `point_inside_mesh` | Geometry — Analysis | `src/geometry/s2.rs:64` | Ray-casting point-in-mesh containment test (odd-hit rule). |
| `build_bbox_occupancy` | Geometry — Analysis | `src/geometry/s2.rs:160` | Parallel voxelization of a mesh into a boolean occupancy grid. |
| `occupancy_dims` | Geometry — Analysis | `src/geometry/s2.rs:110` | Occupancy grid dimensions for a domain and pitch. |
| `part_voxel_ranges` | Geometry — Analysis | `src/geometry/s2.rs:126` | Prepared query and clamped voxel range per connected component; shared by full and incremental voxelization. |
| `particle_voxel_coverage` | Geometry — Analysis | `src/geometry/s2.rs:212` | Flat voxel indices whose centres lie inside one particle, once per containing component. |
| `voxel_mc_rng` | Geometry — Analysis | `src/geometry/s2.rs:1468` | Fresh unseeded Xoshiro256++ (`SmallRng`) for one voxel MC radius, seeded from `thread_rng`; never for seeded paths. |
| `cached_mc_shells` | Geometry — Analysis | `src/geometry/s2.rs:1389` | Shell offsets for radii 1..=r_max, reused for an identical `(r_max, pitch)` key. |
| `voxel_mc_radii` | Geometry — Analysis | `src/geometry/s2.rs:1412` | Voxel MC hit ratios per radius; parallel over radii only when asked, same estimator either way. |
| `VOXEL_MC_PARALLEL_MIN_SAMPLES` | Geometry — Analysis | `src/geometry/s2.rs:1381` | 65,536 total MC samples below which radii run serially (measured). |
| `particle_voxel_coverage_in` | Geometry — Analysis | `src/geometry/s2.rs:231` | Containment queries over prepared component ranges; parallel over x columns or serial, identical output order. |
| `COVERAGE_PARALLEL_MIN_VOXELS` | Geometry — Analysis | `src/geometry/s2.rs:228` | 1,024 candidate voxels below which one particle's coverage queries run serially (measured). |
| `VoxelCoverage` | Geometry — Analysis | `src/geometry/s2.rs:266` | Per-voxel coverage counts and matching occupancy for SA; occupied iff count > 0. |
| `VoxelCoverage::new` | Geometry — Analysis | `src/geometry/s2.rs:276` | Build counts for a population; grid equals VoxelS2::new over the merged mesh. |
| `VoxelCoverage::replace` | Geometry — Analysis | `src/geometry/s2.rs:314` | Re-query one moved particle, swap its list and return the old one for rollback. |
| `VoxelCoverage::restore` | Geometry — Analysis | `src/geometry/s2.rs:320` | Restore a rejected move’s previous list without containment queries. |
| `VoxelCoverage::grid` | Geometry — Analysis | `src/geometry/s2.rs:325` | Borrow the maintained occupancy as an evaluable VoxelS2. |
| `shell_offsets_for_distance` | Geometry — Analysis | `src/geometry/s2.rs:336` | Enumerates integer voxel offsets lying within a spherical shell annulus. |
| `fill_missing_s2_with_smooth_interpolation` | Geometry — Analysis | `src/geometry/s2.rs:393` | Fills unsupported S2 radii via linear or cubic-spline interpolation. |
| `fft_index_3d` | Geometry — Analysis | `src/geometry/s2.rs:504` | Converts a 3D FFT-grid index to a flat index (identical logic to `index_3d_to_flat`). |
| `FftWorkspace::transform` | Geometry — Analysis | `src/geometry/s2.rs:825` | Separable 3D FFT/IFFT performed in place on a complex buffer. |
| `autocorrelation_counts_fft` | Geometry — Analysis | `src/geometry/s2.rs:1021` | Computes occupancy autocorrelation counts via FFT convolution. |
| `calculate_s2_exact_direct` | Geometry — Analysis | `src/geometry/s2.rs:1175` | Exact S2 by direct pair enumeration per shell offset (no FFT). |
| `calculate_s2_exact_fft` | Geometry — Analysis | `src/geometry/s2.rs:1219` | Exact S2 using FFT-based autocorrelation. |
| `calculate_s2_monte_carlo_mesh` | Geometry — Analysis | `src/geometry/s2.rs:1269` | Monte Carlo S2 estimation sampling directly on the mesh (no voxelization). |
| `calculate_s2` | Geometry — Analysis | `src/geometry/s2.rs:1328` | Top-level S2 dispatcher; routes to exact (FFT or direct) or voxelized Monte Carlo. |
| `calculate_s2_seeded` | Geometry — Analysis | `src/geometry/s2.rs:1342` | `calculate_s2` with an optional seed: mesh MC via `calculate_s2_mesh_mc_seeded`, voxel MC with one fixed stream per radius; `None` is `calculate_s2` exactly. |
| `VoxelS2::calculate_seeded` | Geometry — Analysis | `src/geometry/s2.rs:1503` | `VoxelS2::calculate` with an optional Monte Carlo seed. |
| `approximate_s2` | Geometry — Analysis | `src/geometry/s2.rs:1544` | Convenience wrapper for Monte Carlo S2 estimation with a default voxel pitch. |
| `l2_norm` | Geometry — Analysis | `src/geometry/s2.rs:1549` | Euclidean distance between two S2 vectors over their common-length prefix. |
| `calculate_s2_with_gpu` | Geometry — Analysis | `src/geometry/s2.rs:1568` | GPU-accelerated S2 for Monte Carlo/"both" methods, with CPU fallback. *(feature `gpu`)* |
| `calculate_s2_gpu_exact` | Geometry — Analysis | `src/geometry/s2.rs:1604` | GPU-accelerated exact S2 (GPU voxelization + GPU shell pair counting). *(feature `gpu`)* |
| `UnitQuat` | Geometry — Core | `src/geometry/quaternion.rs:17` | Scalar-first unit quaternion `[w, x, y, z]`, canonicalised to `w >= 0`. |
| `UnitQuat::identity` | Geometry — Core | `src/geometry/quaternion.rs:26` | The identity rotation. |
| `UnitQuat::new` | Geometry — Core | `src/geometry/quaternion.rs:42` | Normalizes and sign-canonicalizes raw components. |
| `UnitQuat::to_wxyz` | Geometry — Core | `src/geometry/quaternion.rs:58` | The four components in the record's published order. |
| `UnitQuat::norm` | Geometry — Core | `src/geometry/quaternion.rs:63` | Euclidean norm of the components, for verifying unitness. |
| `UnitQuat::rotate_point` | Geometry — Core | `src/geometry/quaternion.rs:75` | Rotates a point about the origin. |
| `UnitQuat::to_matrix` | Geometry — Core | `src/geometry/quaternion.rs:89` | Row-major 3x3 rotation matrix derived from the quaternion. |
| `sample_uniform_quaternion` | Geometry — Core | `src/geometry/quaternion.rs:123` | Shoemake's Haar-uniform rotation from exactly three uniforms. |
| `transform_shell` | Geometry — Core | `src/geometry/quaternion.rs:148` | The single definition of scale, then rotate, then translate. |
| `icosphere_mesh` | Geometry — Core | `src/geometry/mesh_ops.rs:374` | Closed outward-oriented subdivided icosahedron sphere. |
| `mesh_bbox` | Geometry — Core | `src/geometry/bbox.rs:8` | Axis-aligned bounding box of a mesh. |
| `bbox_overlaps` | Geometry — Core | `src/geometry/bbox.rs:28` | Strict overlap test between two bounding boxes. |
| `bbox_distance` | Geometry — Core | `src/geometry/bbox.rs:38` | Minimum Euclidean distance between two bounding boxes. |
| `check_boundary_constraints_mode` | Geometry — Core | `src/geometry/bbox.rs:72` | Validates a mesh's placement against packing boundary mode rules. |
| `mesh_centroid` | Geometry — Core | `src/geometry/mesh_ops.rs:6` | Arithmetic centroid of mesh vertices. |
| `vec_norm` | Geometry — Core | `src/geometry/mesh_ops.rs:20` | Euclidean length of a vector. |
| `merge_meshes` | Geometry — Core | `src/geometry/mesh_ops.rs:25` | Combines multiple meshes into one, remapping face indices. |
| `split_mesh_into_granules` | Geometry — Core | `src/geometry/mesh_ops.rs:48` | Splits a mesh into connected components (CSR vertex-to-face BFS over shared vertices). |
| `translate_mesh` | Geometry — Core | `src/geometry/mesh_ops.rs:209` | Translates all mesh vertices by a delta vector, in place. |
| `move_mesh_to_target_center` | Geometry — Core | `src/geometry/mesh_ops.rs:214` | Moves a mesh so its centroid matches a target position. |
| `wrap_mesh_centroid_to_box` | Geometry — Core | `src/geometry/mesh_ops.rs:225` | Wraps a mesh's centroid into a box under periodic boundary conditions. |
| `scale_mesh` | Geometry — Core | `src/geometry/mesh_ops.rs:246` | Uniformly scales mesh vertices about the origin, in place. |
| `mesh_surface_area` | Geometry — Core | `src/geometry/mesh_ops.rs:289` | Total surface area of a mesh (sum of triangle areas). |
| `rotate_mesh_around_center` | Geometry — Core | `src/geometry/mesh_ops.rs:308` | Rotates a mesh about its centroid using Rodrigues' rotation formula. |
| `box_mesh` | Geometry — Core | `src/geometry/mesh_ops.rs:329` | Builds a triangulated box mesh from a `BoundingBox`. |
| `SpatialGrid::new` | Geometry — Core | `src/geometry/spatial.rs:47` | Constructs an empty uniform grid over a box with given cell size. |
| `SpatialGrid::insert` | Geometry — Core | `src/geometry/spatial.rs:65` | Inserts an item index into every cell its bbox overlaps. |
| `SpatialGrid::build` | Geometry — Core | `src/geometry/spatial.rs:105` | Constructs and populates a grid from a batch of (index, bbox) pairs. |
| `SpatialGrid::query_neighbors` | Geometry — Core | `src/geometry/spatial.rs:114` | Finds candidate neighbor indices overlapping a query bbox. |
| `SpatialGrid::query_neighbors_with_margin` | Geometry — Core | `src/geometry/spatial.rs:124` | Margin query with first-encounter ordering and adaptive linear/hash deduplication. |
| `SpatialGrid::point_to_cell_clamped` | Geometry — Core | `src/geometry/spatial.rs:203` | Maps a point to grid cell coordinates, clamped to grid bounds. |
| `SpatialGrid::point_to_cell` | Geometry — Core | `src/geometry/spatial.rs:213` | Maps a point to grid cell coordinates, unclamped. |
| `estimate_cell_size` | Geometry — Core | `src/geometry/spatial.rs:222` | Heuristically picks a `SpatialGrid` cell size from a set of bboxes. |
| `VoidVolumeMethod` | Geometry — Volume & Collision | `src/geometry/void_index.rs:18` | Which method produced a void's in-domain volume. |
| `VoidIndex` | Geometry — Volume & Collision | `src/geometry/void_index.rs:32` | A frozen void, indexed for the queries a placement run makes. |
| `VoidIndex::build` | Geometry — Volume & Collision | `src/geometry/void_index.rs:56` | Validates a void mesh and builds its index; refuses mixed orientation. |
| `VoidIndex::bbox` | Geometry — Volume & Collision | `src/geometry/void_index.rs:118` | The void's bounding box. |
| `VoidIndex::shells` | Geometry — Volume & Collision | `src/geometry/void_index.rs:123` | How many closed shells the void has. |
| `VoidIndex::is_outward` | Geometry — Volume & Collision | `src/geometry/void_index.rs:128` | Whether the void's shells wind outward. |
| `VoidIndex::total_volume` | Geometry — Volume & Collision | `src/geometry/void_index.rs:133` | The void's total closed volume over shells with agreeing signs. |
| `VoidIndex::contains_point` | Geometry — Volume & Collision | `src/geometry/void_index.rs:150` | Ray-parity point-in-void test over the hierarchy; correct for nested shells. |
| `VoidIndex::near_box` | Geometry — Volume & Collision | `src/geometry/void_index.rs:166` | Box prefilter: false means far from the void and not nested in it. |
| `VoidIndex::intersects` | Geometry — Volume & Collision | `src/geometry/void_index.rs:186` | Whether a particle's surface intersects the void's. |
| `VoidIndex::min_distance_to` | Geometry — Volume & Collision | `src/geometry/void_index.rs:202` | Minimum surface-to-surface distance from a particle to the void. |
| `VoidIndex::surface_distance` | Geometry — Volume & Collision | `src/geometry/void_index.rs:219` | Unsigned distance from a point to the void surface. |
| `VoidIndex::any_vertex_inside` | Geometry — Volume & Collision | `src/geometry/void_index.rs:233` | Whether any of a mesh's vertices lies inside the void. |
| `VoidIndex::any_void_vertex_inside` | Geometry — Volume & Collision | `src/geometry/void_index.rs:245` | Whether any void vertex lies inside a particle. |
| `VoidIndex::volume_in_domain` | Geometry — Volume & Collision | `src/geometry/void_index.rs:264` | The void's volume inside a domain, and which method produced it. |
| `VoidIndex::sample_surface_point` | Geometry — Volume & Collision | `src/geometry/void_index.rs:288` | Area-weighted point on the void surface with its outward normal. |
| `VoidIndex::overlap_volume` | Geometry — Volume & Collision | `src/geometry/void_index.rs:330` | Volume of a particle inside the void, by domain-anchored voxel count. |
| `point_inside_mesh_local` | Geometry — Volume & Collision | `src/geometry/void_index.rs:375` | Ray-parity point-in-mesh test for a small mesh with no hierarchy. |
| `DOMAIN_FACE_NAMES` | Geometry — Volume & Collision | `src/geometry/volume.rs:480` | The six domain-face names, in clip-plane order. |
| `mesh_volume_centroid` | Geometry — Volume & Collision | `src/geometry/volume.rs:493` | Volume centroid of a closed mesh (not the vertex mean). |
| `shell_signed_volumes` | Geometry — Volume & Collision | `src/geometry/volume.rs:524` | Signed volume per shell, exposing per-shell orientation. |
| `plane_signed_distance` | Geometry — Volume & Collision | `src/geometry/volume.rs:532` | Signed distance from a point to a plane. |
| `clip_tagged_polygon` | Geometry — Volume & Collision | `src/geometry/volume.rs:546` | Sutherland-Hodgman clip that tags the edge the clip created. |
| `mesh_volume_in_bbox_exact` | Geometry — Volume & Collision | `src/geometry/volume.rs:600` | Exact in-box volume and which faces cut, capping plane by plane. |
| `cut_face_names` | Geometry — Volume & Collision | `src/geometry/volume.rs:715` | Names the domain faces a clip actually cut. |
| `mesh_volume` | Geometry — Volume & Collision | `src/geometry/volume.rs:6` | Absolute volume of a closed mesh via the divergence theorem. |
| `mesh_signed_volume` | Geometry — Volume & Collision | `src/geometry/volume.rs:18` | Signed volume of a closed mesh (sign reflects face winding). |
| `orient_components_to_positive_volume` | Geometry — Volume & Collision | `src/geometry/volume.rs:35` | Flips winding of any connected component with negative signed volume. |
| `clip_plane_signed_distance` | Geometry — Volume & Collision | `src/geometry/volume.rs:55` | Signed distance of a point from a plane. |
| `clip_segment_plane_intersection` | Geometry — Volume & Collision | `src/geometry/volume.rs:60` | Interpolated intersection point of a segment with a plane. |
| `clip_polygon_with_plane` | Geometry — Volume & Collision | `src/geometry/volume.rs:75` | Sutherland-Hodgman clip of a convex polygon against a half-plane. |
| `quantize_point_key` | Geometry — Volume & Collision | `src/geometry/volume.rs:125` | Rounds a point to a fixed-precision integer key for dedup/hashing. |
| `collect_triangle_plane_segment` | Geometry — Volume & Collision | `src/geometry/volume.rs:139` | Extracts the segment where a triangle crosses a clip plane. |
| `plane_basis` | Geometry — Volume & Collision | `src/geometry/volume.rs:175` | Builds an orthonormal (u, v) basis in the plane perpendicular to a normal. |
| `triangulate_cap_from_segments` | Geometry — Volume & Collision | `src/geometry/volume.rs:211` | Triangulates a planar cap from cross-plane edge segments (ring-finding + fan). |
| `clip_mesh_by_plane_with_cap` | Geometry — Volume & Collision | `src/geometry/volume.rs:352` | Clips a mesh against one plane and caps the resulting opening. |
| `clip_mesh_by_bbox` | Geometry — Volume & Collision | `src/geometry/volume.rs:403` | Clips a mesh to an axis-aligned box via six successive plane clips. |
| `particle_volume_in_bbox` | Geometry — Volume & Collision | `src/geometry/volume.rs:424` | Volume of a mesh after clipping it to a bounding box. |
| `volume_fraction_in_bbox` | Geometry — Volume & Collision | `src/geometry/volume.rs:437` | Volume fraction of a single mesh within a bounding box. |
| `volume_fraction_of_meshes_in_bbox` | Geometry — Volume & Collision | `src/geometry/volume.rs:450` | Total volume fraction of multiple meshes within a bounding box (parallel). |
| `to_parry_trimesh` | Geometry — Volume & Collision | `src/geometry/collision.rs:29` | Converts a `Mesh` into a parry3d `TriMesh`. |
| `trimesh_contains_point` | Geometry — Volume & Collision | `src/geometry/collision.rs:61` | Ray-parity point-in-solid test over a shape's bounding-volume hierarchy. |
| `mesh_surfaces_intersect_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:99` | Bbox-filtered exact test for whether two mesh surfaces cross. |
| `mesh_solids_nested_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:150` | Whether one closed solid lies wholly inside the other. |
| `mesh_collision_exact_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:196` | Whether two mesh solids overlap: surfaces cross, or one contains the other. |
| `mesh_distance_exact_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:214` | Bbox-filtered exact distance query given pre-built bboxes/shapes. |
| `mesh_closer_than_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:267` | Screened `distance < gap` test (dual-BVH margin screen, then exact distance). |
| `mesh_collision_exact` | Geometry — Volume & Collision | `src/geometry/collision.rs:402` | Convenience wrapper: builds bbox/shape then tests collision. |
| `mesh_distance_exact` | Geometry — Volume & Collision | `src/geometry/collision.rs:411` | Convenience wrapper: builds bbox/shape then computes distance. |
| `generate_periodic_ghosts` | Geometry — Volume & Collision | `src/geometry/collision.rs:425` | Generates translated ghost copies of a mesh for periodic boundary collision. |
| `simulate_forging_ffd` | Geometry — Volume & Collision | `src/geometry/forging.rs:10` | Simple Z-axis FFD compression with lateral bulge. |
| `simulate_forging_ffd_with_tracking` | Geometry — Volume & Collision | `src/geometry/forging.rs:44` | Axis-configurable FFD forging with void densification and ROI bbox tracking. |
| `GpuContext` | GPU | `src/gpu/context.rs:42` | Holds adapter name and buffer-size capabilities after successful GPU init. |
| `GpuContext::caps` | GPU | `src/gpu/context.rs:62` | Returns `BackendCaps` describing this GPU context. |
| `GpuInitError` | GPU | `src/gpu/context.rs:73` | Error type wrapping a GPU initialization failure message. |
| `GpuInitError` (`Display` impl) | GPU | `src/gpu/context.rs:22` | Formats the error message. |
| `try_init_gpu` | GPU | `src/gpu/context.rs:238` | Probes the shared device for the current selector and returns a `GpuContext`; used by `compute::policy::select_backend`. |
| `GpuS2Pipeline` | GPU | `src/gpu/s2.rs:25` | GPU pipeline state for Monte Carlo S2 two-point correlation. |
| `build_triangle_buffer` (s2.rs) | GPU | `src/gpu/s2.rs:29` | Builds a normalized `f32` triangle position buffer for the S2 Monte Carlo pipeline. |
| `pack_params` | GPU | `src/gpu/s2.rs:94` | Packs Monte Carlo S2 shader parameters (including the batch `radius_base`) into the WGSL `Params` layout. |
| `dispatch_plan` | GPU | `src/gpu/s2.rs:144` | Validate global logical MC ids and the largest radius batch's partial buffers and dispatch. |
| `check_buffer_size` | GPU | `src/gpu/s2.rs:168` | Check single-buffer and storage limits. |
| `check_mesh_capacity` | GPU | `src/gpu/s2.rs:178` | Check triangle count and upload capacity. |
| `scoped` | GPU | `src/gpu/runtime.rs:102` | Capture scoped GPU errors and balance all scopes under a process-wide reentrant scope lock. |
| `ScopeDepth` (`Drop` impl) | GPU | `src/gpu/runtime.rs` | Decrement the thread-local error-scope nesting depth, including on unwind. |
| `read_u32` | GPU | `src/gpu/runtime.rs:137` | Check mapping completion before copying and unmapping u32 readback. |
| `GpuS2Pipeline::new` | GPU | `src/gpu/s2.rs:236` | Initializes the wgpu device and Monte Carlo S2 compute pipeline. |
| `GpuS2Pipeline::update_mesh` | GPU | `src/gpu/s2.rs:480` | Makes the triangle buffer equal to a new mesh, uploading only triangles that differ from the resident copy. |
| `GpuS2Pipeline::upload_stats` | GPU | `src/gpu/s2.rs:561` | Return full/partial/unchanged upload counts and bytes. |
| `GpuUploadStats` | GPU | `src/gpu/s2.rs:13` | Triangle-buffer upload traffic counters of one MC pipeline. |
| `changed_face_runs` | GPU | `src/gpu/s2.rs:200` | Diff resident vs new triangle bits into coalesced face runs, or `None` for a full write. |
| `triangle_usage` | GPU | `src/gpu/s2.rs:189` | Triangle storage usage flags (storage, copy dst/src). |
| `GpuS2Pipeline::ensure_output_capacity` | GPU | `src/gpu/s2.rs:575` | Grows the output buffers if the invocation count exceeds current capacity. |
| `GpuS2Pipeline::calculate_s2_gpu` | GPU | `src/gpu/s2.rs:630` | Dispatches the Monte Carlo S2 kernel in radius batches of at most 128 and reads back results. |
| `GpuS2Pipeline::calculate_s2_gpu_seeded` | GPU | `src/gpu/s2.rs:640` | `calculate_s2_gpu` with an optional seed folded to the kernel's 32-bit seed. |
| `OffsetEntry` | GPU | `src/gpu/s2_shell.rs:8` | Packed `(radius_idx, dx, dy, dz)` shell-offset record matching the WGSL layout. |
| `point_inside` (s2_monte_carlo.wgsl) | GPU | `src/gpu/shaders/s2_monte_carlo.wgsl` | Certified parity returning 0/1/uncertain (exact bbox early-out, proven-distinct hits). |
| `point_inside_overflow` (s2_monte_carlo.wgsl) | GPU | `src/gpu/shaders/s2_monte_carlo.wgsl` | Certified >64-hit recovery proving every gap exceeds the CPU dedup band. |
| `point_inside` (voxelize.wgsl) | GPU | `src/gpu/shaders/voxelize.wgsl` | Certified parity returning 0/1/uncertain (exact bbox early-out, proven-distinct hits). |
| `point_inside_overflow` (voxelize.wgsl) | GPU | `src/gpu/shaders/voxelize.wgsl` | Certified >64-hit recovery proving every gap exceeds the CPU dedup band. |
| `cert_ray_triangle` / `cert_triangle` / `cert_ge` / `cert_ratio_err` / `max3` (MC and voxel shaders) | GPU | `src/gpu/shaders/*.wgsl` | Moller-Trumbore with forward error bounds deciding each CPU threshold as true/false/unknown. |
| `record_uncertain` (s2_monte_carlo.wgsl) | GPU | `src/gpu/shaders/s2_monte_carlo.wgsl` | Append (logical id, exact p, exact q) to the uncertain list. |
| `AdapterClass` / `classify_adapter` | GPU | `src/gpu/context.rs` | Software (CPU device type or a known software rasterizer name: llvmpipe, lavapipe, SwiftShader, softpipe, Microsoft Basic Render) vs hardware adapter. |
| `GpuContext::adapter_class` / `GpuContext::describe` | GPU | `src/gpu/context.rs` | The probed adapter's class and a one-line `name= backend= class=` description. |
| `GpuTransferStats` / `gpu_transfer_stats` | GPU | `src/gpu/runtime.rs` | Process-wide upload bytes/calls, readback bytes/calls, blocked readback wait (execution plus transfer, not kernel time) and device init time; `describe()` is the `[Timing] gpu ...` line `main` prints after any GPU run. |
| `CountedWrite::write_counted` | GPU | `src/gpu/runtime.rs:72` | `queue.write_buffer` that counts the upload; every GPU upload in the crate uses it. |
| `GpuCertificationStats` (+ `recompute_ratio`, `describe`, `accumulate`) | GPU | `src/gpu/certify.rs` | Cumulative certification counters and CPU recompute ratio. |
| `CertReference` (+ `new`, `params_tail`, `classify`) | GPU | `src/gpu/certify.rs` | Origin-shifted f64 CPU reference and exact f32 early-out bounds. |
| `f32_at_least` / `f32_at_most` | GPU | `src/gpu/certify.rs` | Directed f64-to-f32 rounding. |
| `triangle_constants` / `TRI_CONST_FLOATS` | GPU | `src/gpu/certify.rs` | Host-precomputed query-independent certified-test terms, 16 f32 per triangle (`a, m, e1, es, e2, eps_det, h, det`) for the fixed ray direction. |
| `GpuS2Pipeline::certification_stats` | GPU | `src/gpu/s2.rs:566` | Cumulative MC certification counters. |
| `GpuS2Pipeline::dispatch_batch` | GPU | `src/gpu/s2.rs:852` | Dispatch one radius batch and read the uncertain counter. |
| `GpuS2Pipeline::resolve_uncertain` | GPU | `src/gpu/s2.rs:923` | CPU re-evaluation of uncertain samples at exact GPU points. |
| `uncertain_buffers` (s2.rs) | GPU | `src/gpu/s2.rs` | Allocate the MC uncertain list and staging. |
| `GpuVoxelPipeline::certification_stats` | GPU | `src/gpu/voxel.rs:629` | Cumulative voxel certification counters. |
| `GpuVoxelPipeline::dispatch_voxels` | GPU | `src/gpu/voxel.rs:521` | Dispatch voxelization (and reducer) and read the uncertain counter. |
| `GpuVoxelPipeline::new_with_shader` | GPU | `src/gpu/voxel.rs:117` | Construct from supplied WGSL. |
| `voxel_center` / `voxel_uncertain_buffers` / `occupancy_usage` | GPU | `src/gpu/voxel.rs` | Exact f32 cell center, voxel list allocation, patchable occupancy usage. |
| `mc_uncertain_bytes` | Compute | `src/compute/mc_memory.rs:13` | MC uncertain-list bytes. |
| `voxel_uncertain_entries` / `exact_cert_bytes` | Compute | `src/compute/exact_memory.rs` | Planned voxel uncertain-list capacity and logical bytes. |
| `OptimizeS2::gpu_certification_summary` | Pipeline | `src/pipeline/optimize_execution.rs:236` | Describe the shared GPU MC certification counters. |
| `GpuShellS2Pipeline` | GPU | `src/gpu/s2_shell.rs:22` | GPU pipeline state for exact shell-pair S2 computation. |
| `build_offset_buffer` | GPU | `src/gpu/s2_shell.rs:48` | Converts `(radius_idx, [dx,dy,dz])` tuples into `OffsetEntry` records. |
| `GpuShellS2Pipeline::new` | GPU | `src/gpu/s2_shell.rs:74` | Initializes the wgpu device and shell S2 compute pipeline. |
| `GpuShellS2Pipeline::compute_s2_shell` | GPU | `src/gpu/s2_shell.rs:383` | Dispatches exact shell-pair counting over an occupancy grid and reads back S2(r). |
| `GpuVoxelPipeline` | GPU | `src/gpu/voxel.rs:7` | GPU pipeline state for mesh voxelization. |
| `build_triangle_buffer` (voxel.rs) | GPU | `src/gpu/voxel.rs:17` | Builds a normalized `f32` triangle position buffer for the voxelization pipeline (separate copy from `s2.rs`). |
| `pack_params` (voxel.rs) | GPU | `src/gpu/voxel.rs` | Serialize the 80-byte voxel parameters: ray at byte 32, certification tail from byte 48. |
| `GpuVoxelPipeline::new` | GPU | `src/gpu/voxel.rs:112` | Initializes the wgpu device and voxelization compute pipeline. |
| `GpuVoxelPipeline::voxelize` | GPU | `src/gpu/voxel.rs:285` | Dispatches ray-casting voxelization and reads back the occupancy grid. |
| `GpuVolumeTransformPipeline` | GPU | `src/gpu/volume_transform.rs:20` | GPU pipeline state for volume rotate-and-crop. |
| `GpuVolumeTransformPipeline::new` | GPU | `src/gpu/volume_transform.rs:40` | Initializes the wgpu device and volume-transform compute pipeline. |
| `GpuVolumeTransformPipeline::rotate_and_crop` | GPU | `src/gpu/volume_transform.rs:170` | Dispatches the rotate/crop/resample kernel and reads back the transformed volume. |
| `parse_ascii_vertex` | I/O | `src/io/stl.rs:43` | Parses one ASCII STL `vertex x y z` line into a `Vec3`. |
| `quantize_key` | I/O | `src/io/stl.rs:55` | Quantizes a vertex to a fixed-precision integer key for tolerant deduplication. |
| `WeldMap` | I/O | `src/io/stl.rs:10` | Vertex-weld map type (quantized key to first index) with a fast non-SipHash hasher; never iterated. |
| `WeldHasher` | I/O | `src/io/stl.rs:15` | Multiply-xor hasher with 64-bit finalizer for quantized vertex keys. |
| `dedup_vertex` | I/O | `src/io/stl.rs:65` | Deduplicates a vertex against an existing list via quantized key lookup. |
| `parse_f32_le` | I/O | `src/io/stl.rs:141` | Parses little-endian `f32` bytes and upcasts to `f64`. |
| `parse_binary_stl` | I/O | `src/io/stl.rs:152` | Parses binary STL bytes into a `Mesh` with deduplicated vertices. |
| `looks_ascii_stl` | I/O | `src/io/stl.rs:202` | Heuristically detects whether bytes represent ASCII STL. |
| `load_stl` | I/O | `src/io/stl.rs:221` | Loads an STL file with automatic ASCII/binary detection. |
| `load_folder_stls` | I/O | `src/io/stl.rs:255` | Loads all STL files in a folder. |
| `load_stl_or_merge_folder` | I/O | `src/io/stl.rs:282` | Loads a single STL file, or merges all STLs in a directory into one mesh. |
| `save_stl` | I/O | `src/io/stl.rs:311` | Saves a mesh as a binary STL file. |
| `collect_sorted_files` | I/O | `src/io/volume.rs:230` | Collects regular files in a folder, sorted by name, optionally filtered by extension. |
| `resolve_slice_range` | I/O | `src/io/volume.rs:258` | Resolves an inclusive slice range from start/end indices, treating `-1` as "from beginning"/"to end". |
| `decode_raw_slice` | I/O | `src/io/volume.rs:287` | Decodes one raw image slice into `i64` values per bit depth, sign, and byte order. |
| `load_raw_folder` | I/O | `src/io/volume.rs:334` | Loads ordered RAW slices with checked sizing, bounded decoding and one final-output reservation. |
| `Voxel` | I/O | `src/io/volume.rs:27` | Sample trait for typed volumes. |
| `AnyVolume` | I/O | `src/io/volume.rs:70` | Loaded volume in its file's own sample type. |
| `load_raw_folder_typed` | I/O | `src/io/volume.rs:344` | RAW folder load keeping the sample type. |
| `load_tiff_or_folder_typed_with_range` | I/O | `src/io/volume.rs:521` | TIFF load keeping the sample type. |
| `CropPipeline::crop_typed` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:1390` | Crop stages after load, monomorphised per sample type. |
| `narrow_sample` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:733` | Store a resampled value back in the input type (always fits). |
| `tiff_decoding_to_i64` | I/O | `src/io/volume.rs:299` | Converts a TIFF `DecodingResult` into a `Vec<i64>` buffer plus its numeric type. |
| `load_tiff_file_with_range` | I/O | `src/io/volume.rs:425` | Loads a multi-page TIFF file into a `Volume3D` over an inclusive page range. |
| `load_tiff_file` | I/O | `src/io/volume.rs:486` | Loads a TIFF file (all pages) into a `Volume3D`. |
| `is_tiff_path` | I/O | `src/io/volume.rs:491` | Checks whether a path has a `.tif`/`.tiff` extension. |
| `load_tiff_or_folder` | I/O | `src/io/volume.rs:501` | Loads a TIFF volume from a file or folder (all pages/slices). |
| `load_tiff_or_folder_with_range` | I/O | `src/io/volume.rs:511` | Loads a TIFF volume from a file or folder over an inclusive slice range. |
| `write_tiff_slice` | I/O | `src/io/volume.rs:583` | Writes one z-slice of volume data into a TIFF encoder page. |
| `save_tiff_or_folder_with_ext` | I/O | `src/io/volume.rs:734` | Saves a `Volume3D` as a multi-page TIFF file or a folder of per-slice TIFF files, with configurable extension. |
| `save_tiff_or_folder` | I/O | `src/io/volume.rs:799` | Saves a `Volume3D` to TIFF file or folder sequence with the default `.tiff` extension. |
| `Pipeline::run` (trait) | Pipeline — Core | `src/pipeline/mod.rs:17` | Trait method every pipeline struct implements to execute end-to-end. |
| `PlacementPipeline` | Pipeline — Core | `src/pipeline/placement.rs:39` | Pipeline struct holding a validated `ResolvedPlacement`. |
| `seeded_rng` | Pipeline — Core | `src/pipeline/rng.rs:13` | Builds the ChaCha12 stream a seeded run draws every variate from. |
| `u01` | Pipeline — Core | `src/pipeline/rng.rs:32` | The single uniform primitive: one draw in `[0, 1)`. |
| `uniform_range` | Pipeline — Core | `src/pipeline/rng.rs:45` | One uniform in `[lo, hi)`; degenerate ranges yield `lo`. |
| `uniform_index` | Pipeline — Core | `src/pipeline/rng.rs:62` | One index uniformly from `0..n`. |
| `create_progress_bar` | Pipeline — Core | `src/pipeline/mod.rs:53` | Builds a tty-aware indicatif progress bar with a given template and fill characters. |
| `run_in_cpu_pool` | Pipeline — Core | `src/pipeline/mod.rs:37` | Runs work in a dedicated Rayon pool sized from a `cpu_max` setting (absent/-1: all workers); used by forge and scale so every parallel section shares one budget. |
| `RotationMode` (enum) | Pipeline — Core | `src/pipeline/rotation.rs:6` | Represents no rotation, a fixed axis, or a random axis. |
| `parse_rotation_mode` | Pipeline — Core | `src/pipeline/rotation.rs:17` | Parses `none/x/y/z/vector/any` config strings into a `RotationMode`. |
| `sample_rotation_axis` | Pipeline — Core | `src/pipeline/rotation.rs:56` | Draws a concrete rotation axis vector for a given `RotationMode`. |
| `ScalePipeline` (struct) | Pipeline — Core | `src/pipeline/scale.rs:8` | Holds `ScaleConfig` for the scaling pipeline. |
| `ScalePipeline::run` | Pipeline — Core | `src/pipeline/scale.rs:116` | Loads an STL, applies unit-conversion/factor scaling, optionally fixes orientation, saves output. |
| `ForgePipeline` (struct) | Pipeline — Core | `src/pipeline/forge.rs:12` | Holds `ForgingConfig` for the FFD forging pipeline. |
| `ForgePipeline::parse_roi_bbox` | Pipeline — Core | `src/pipeline/forge.rs:18` | Parses an optional 6-element ROI bounding box from config. |
| `ForgePipeline::parse_compression_axis` | Pipeline — Core | `src/pipeline/forge.rs:37` | Parses the compression axis string (`x`/`y`/`z`) into an index and label. |
| `ForgePipeline::run` | Pipeline — Core | `src/pipeline/forge.rs:259` | Runs FFD-based compression/forging, tracks ROI, writes forged STL and a text report. |
| `MeasurePipeline` (struct) | Pipeline — Core | `src/pipeline/measure.rs:12` | Holds `MeasurementConfig` for the S2/volume-fraction measurement pipeline. |
| `MeasurePipeline::parse_optional_bbox` | Pipeline — Core | `src/pipeline/measure.rs:18` | Parses an optional bounding box (3-element size or 6-element min/max) from config. |
| `MeasurePipeline::l2_error` | Pipeline — Core | `src/pipeline/measure.rs:27` | Computes the L2 distance between two S2 value vectors over their common prefix length. |
| `MeasurePipeline::run` | Pipeline — Core | `src/pipeline/measure.rs:49` | Loads an STL, computes volume fraction and S2 correlation (exact/MC/both, CPU or GPU), writes a report. |
| `CropPipeline` (struct) | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:14` | Holds `CropConfig` for the crop pipeline. |
| `InterpolationMode` (enum) | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:19` | Nearest vs. trilinear resampling mode used during rotate+crop. |
| `parse_byte_order` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:34` | Parses `little`/`big` (or `le`/`be`) into a `ByteOrder`. |
| `parse_interpolation_mode` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:50` | Parses `nearest`/`trilinear` into an `InterpolationMode`, defaulting to trilinear. |
| `load_input_volume` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:71` | Loads the input CT volume from a raw folder or TIFF/TIFF-folder per config. |
| `voxel_index` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:105` | Computes the flat data index for `(x, y, z)` voxel coordinates. |
| `sample_voxel_or_background` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:110` | Reads a voxel at integer coordinates, returning the background value if out of bounds. |
| `sample_nearest` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:137` | Nearest-neighbor sample at fractional source coordinates. |
| `sample_trilinear` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:145` | Trilinear-interpolated sample at fractional source coordinates. |
| `stabilize_bound` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:178` | Snaps a near-integer float to its exact integer within an epsilon. |
| `float_bounds_to_inclusive_i64` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:188` | Converts float min/max bounds to an inclusive integer `[start, end]` range. |
| `boundary_non_bg_ratio` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:201` | Fraction of non-background voxels within a boundary shell of given thickness. |
| `infer_trim_pixels` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:242` | Heuristically infers 0/1/2 pixels of edge trim from boundary artifact intensity. |
| `resolve_trim_pixels` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:260` | Resolves the effective edge-trim pixel count from config, supporting `-1` for auto. |
| `trim_volume_border` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:287` | Trims a fixed number of border voxels from the XY faces of a volume. |
| `detect_background_mode` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:338` | Detects the background value as the modal voxel value on the volume boundary. |
| `estimate_pca_bbox` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:385` | Computes PCA rotation, centroid, and rotated-frame foreground bounding box. |
| `MomentState` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:423` | Running count, mean and centered second moments. |
| `MomentState::from_row` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:438` | Exact moments of one foreground row segment. |
| `MomentState::merge` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:448` | Chan parallel merge of moment states. |
| `pca_frame` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:477` | Sorted, sign-fixed, right-handed PCA frame with canonical near-degenerate eigenspaces. |
| `projected_bounds` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:549` | Fixed-block rotated-frame foreground bounds. |
| `foreground_row_blocks` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:590` | Fixed-block scan over contiguous row segments. |
| `estimate_pca_bbox_three_pass` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:564` | Test-only previous three-pass PCA oracle. |
| `rotate_and_crop` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:743` | CPU, rayon-parallel rotate-and-crop of the volume into an axis-aligned output. |
| `rotate_and_crop_gpu` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:1137` | Budget-planned, output-tiled GPU rotate-and-crop (feature `gpu`). |
| `CropSourceBlock` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:824` | Clamped source sub-block one output tile may read. |
| `CropTilePlan` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:853` | Chosen tile shape, count, retained maxima and peak GPU bytes. |
| `CropTilePlanError` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:865` | Planning refusal with an optional lower bound on required bytes. |
| `crop_tile_source_block` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:877` | Tile corner source AABB plus interpolation halo and f32 margin. |
| `crop_gpu_peak_bytes` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:926` | Logical GPU peak for retained block/tile, upload, staging, params, guard. |
| `for_each_crop_tile` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:936` | Visits whole-output tiles in z, y, x order. |
| `evaluate_crop_tiling` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:963` | Checks one tile shape against budget and device buffer limit. |
| `plan_crop_gpu_tiles` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:1029` | Largest z-slab / row / x-run tiling fitting the budget and limits. |
| `TransformTile` | GPU | `src/gpu/volume_transform.rs:11` | Output tile plus uploaded source sub-block descriptor. |
| `GpuVolumeTransformPipeline::device_limits` | GPU | `src/gpu/volume_transform.rs:197` | Device limits bounding per-tile buffers. |
| `GpuVolumeTransformPipeline::reserve_capacity` | GPU | `src/gpu/volume_transform.rs:207` | Pre-size source and output/staging buffers to a plan's maxima. |
| `GpuVolumeTransformPipeline::transform_tile` | GPU | `src/gpu/volume_transform.rs:229` | Transform one output tile from a halo source block with single-dispatch arithmetic and a halo guard. |
| `GpuVolumeTransformPipeline::resize_source_buffer` | GPU | `src/gpu/volume_transform.rs:388` | Replace the retained source-block buffer. |
| `CropPipeline::run` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:1347` | Orchestrates load → background detect → PCA bbox → rotate+crop (GPU or CPU) → edge trim → save TIFF. |
| `SplitFilterPipeline` (struct) | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:13` | Holds `SplitFilterConfig` for the split-filter pipeline. |
| `VolumeStats` (struct) | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:18` | Min/max/mean/median summary of kept-particle volumes. |
| `volume_stats_for_kept` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:31` | Computes `VolumeStats` over particles whose `keep` flag is true. |
| `count_kept` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:59` | Counts `true` entries in a `keep` boolean slice. |
| `report_step` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:64` | Appends a before/after/removed summary line for one filter step. |
| `append_volume_histogram` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:76` | Appends a single text histogram of volume values. |
| `append_volume_histogram_comparison` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:124` | Appends a side-by-side before/after text histogram of volume values. |
| `normal_cdf` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:207` | Standard normal CDF, computed via `erf_approx`. |
| `erf_approx` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:213` | Abramowitz & Stegun 7.1.26 approximation of the error function. |
| `apply_lognormal_rebalance` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:230` | Drops excess particles from over-represented log-volume bins relative to a fitted lognormal. |
| `SplitFilterPipeline::run` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:341` | Orchestrates split → aspect-ratio/sharpness/volume filters → save STLs → report. |
| `OptimizePipeline` | Pipeline — Optimize | `src/pipeline/optimize.rs:29` | Pipeline configuration and bounded execution entry point. |
| `ParticlePrepared` | Pipeline — Optimize | `src/pipeline/optimize.rs:34` | Cached mesh, bbox and collision shape. |
| `IslandResult` | Pipeline — Optimize | `src/pipeline/optimize.rs:41` | Best geometry/loss/S2 snapshot and candidate-stage timings. |
| `GlobalBest` | Pipeline — Optimize | `src/pipeline/optimize.rs:47` | Mutex-protected coherent geometry/loss/S2 migration snapshot. |
| `prepare_particle` | Pipeline — Optimize | `src/pipeline/optimize.rs:70` | Prepare one particle for collision queries. |
| `format_s2_series` | Pipeline — Optimize | `src/pipeline/optimize.rs:139` | Format a curve at six decimal places. |
| `push_history_s2` | Pipeline — Optimize | `src/pipeline/optimize.rs:148` | Append a labeled curve to history. |
| `prune_progress_message` | Pipeline — Optimize | `src/pipeline/optimize.rs:153` | Format pruning loss, VF and particle count. |
| `selective_prune_to_target_vf` | Pipeline — Optimize | `src/pipeline/optimize.rs:165` | Prune with the run-wide S2 definition under the installed pool. |
| `run_sa_island` | Pipeline — Optimize | `src/pipeline/optimize.rs:359` | Run one SA island with the fixed evaluator and coherent migration. |
| `stage_rng` / `fixed_eval_seed` | Pipeline — Optimize | `src/pipeline/optimize.rs` | Per-stage ChaCha12 stream fixed by (`optimization.seed`, stage) or seeded from `thread_rng`; one-off S2 seeds for target/input/final. |
| `OptimizePipeline::run` | Pipeline — Optimize | `src/pipeline/optimize.rs:842` | Install every optimize stage in one configured Rayon pool. |
| `OptimizePipeline::run_in_pool` | Pipeline — Optimize | `src/pipeline/optimize.rs:872` | Resolve execution, load/prepare, prune, batch islands and verify/save the winner. |
| `S2Method` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:13` | Internal voxel_exact, voxel_mc and mesh_mc definitions. |
| `S2Method::resolve` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:21` | Preserve existing exact/non-exact and pitch routing. |
| `S2Method::name` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:32` | Return the actual method name for diagnostics. |
| `resolve_mode` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:42` | Resolve the optional environment override above YAML; reject invalid values. |
| `select_s2_backend` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:58` | Apply method/CPU/auto/capacity gates before any GPU probe; enforce fallback policy. |
| `OptimizeS2` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:142` | Fixed per-run method, pitch and optional shared GPU evaluator. |
| `OptimizeS2::new` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:158` | Resolve execution once and initialize at most one persistent GPU MC instance. |
| `OptimizeS2::evaluate` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:248` | Evaluate any stage consistently; serialize GPU buffers and release the lock before VF work. |
| `run_island_batches` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:346` | Run ordered batches bounded by active Rayon worker count. |
| `PHASE_MATRIX` | Pipeline — Packing | `src/pipeline/placement_labels.rs:15` | Phase code 0 in the written label field. |
| `VoxelLabelsHeader` | Pipeline — Packing | `src/pipeline/placement_labels.rs:24` | What the label stacks are: spacing, origin, layout, phase table. |
| `PhaseLabel` | Pipeline — Packing | `src/pipeline/placement_labels.rs:41` | One phase code and its name. |
| `write_voxel_labels` | Pipeline — Packing | `src/pipeline/placement_labels.rs:60` | Writes the three-phase label field and the per-voxel particle id field. |
| `particle_at` | Pipeline — Packing | `src/pipeline/placement_labels.rs:306` | Finds which placed particle, if any, contains a point. |
| `point_in_particle` | Pipeline — Packing | `src/pipeline/placement_labels.rs:318` | Ray-parity containment for one particle mesh. |
| `VoidReport` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:278` | What the run did with the frozen void, and how it measured it. |
| `build_void_report` | Pipeline — Packing | `src/pipeline/placement.rs:1327` | Describes the frozen void for the report, including its volume method. |
| `PlacementPipeline` | Pipeline — Packing | `src/pipeline/placement.rs:39` | Pipeline struct holding a validated `ResolvedPlacement`. |
| `PlacementOutcome` | Pipeline — Packing | `src/pipeline/placement.rs:62` | What a completed run produced, for in-process callers. |
| `run_placement` | Pipeline — Packing | `src/pipeline/placement.rs:77` | Runs the engine in a dedicated configured Rayon pool and writes every output file. |
| `with_placement_pool` | Pipeline — Packing | `src/pipeline/placement.rs:82` | Creates and installs a dedicated Rayon pool for one operation, propagating creation/work errors. |
| `run_placement_in_pool` | Pipeline — Packing | `src/pipeline/placement.rs:91` | Runs all placement stages in the active pool and records its actual worker count. |
| `resolve_threads` | Pipeline — Packing | `src/pipeline/placement.rs:282` | Turns a thread setting into a worker count, at least 1. |
| `EngineState` | Pipeline — Packing | `src/pipeline/placement.rs:294` | Everything the placement loop accumulates. |
| `place_all` | Pipeline — Packing | `src/pipeline/placement.rs:382` | Attempts every planned size in order, accepting what fits. |
| `try_place_one` | Pipeline — Packing | `src/pipeline/placement.rs:625` | Tries one size within its per-particle attempt budget. |
| `Proposal` | Pipeline — Packing | `src/pipeline/placement.rs:427` | One attempt's variates and the stream position after them. |
| `Evaluation` | Pipeline — Packing | `src/pipeline/placement.rs:446` | A proposal's outcome: rejection reason, or the accepted candidate with its check result. |
| `draw_proposal` | Pipeline — Packing | `src/pipeline/placement.rs:459` | Draws one attempt's variates in the fixed schedule and records the stream position. |
| `evaluate_proposal` | Pipeline — Packing | `src/pipeline/placement.rs:543` | Runs every check for one proposal against the unchanged placed set; read-only. |
| `SPECULATIVE_BATCH_PER_WORKER` / `SERIAL_ATTEMPTS_BEFORE_BATCHING` | Pipeline — Packing | `src/pipeline/placement.rs:407` | Speculative batch cap (8 per worker) and serial attempts before batching (4), both measured. |
| `accept` | Pipeline — Packing | `src/pipeline/placement.rs:715` | Commits an accepted candidate into the geometry and the record. |
| `run_top_up` | Pipeline — Packing | `src/pipeline/placement.rs:776` | Draws further batches when clipping alone left the target short. |
| `decide_stop` | Pipeline — Packing | `src/pipeline/placement.rs:843` | Decides normal completion or user interruption; interruption has precedence. |
| `write_outputs` | Pipeline — Packing | `src/pipeline/placement.rs:959` | Writes the geometry, the per-particle record and the size CSV. |
| `entity_id` | Pipeline — Packing | `src/pipeline/placement.rs:1104` | The stable id of a placed particle. |
| `particle_record` | Pipeline — Packing | `src/pipeline/placement.rs:1109` | Turns one placed particle into its record entry. |
| `size_class_rows` | Pipeline — Packing | `src/pipeline/placement.rs:1157` | Builds the per-class target-against-actual rows. |
| `blank_report` | Pipeline — Packing | `src/pipeline/placement.rs:1183` | The report as it stands before placement starts. |
| `describe_input` | Pipeline — Packing | `src/pipeline/placement.rs:1362` | Describes an input file with its digest for the report. |
| `finish_report` | Pipeline — Packing | `src/pipeline/placement.rs:1381` | Fills in everything the finished run knows. |
| `summary` (placement.rs) | Pipeline — Packing | `src/pipeline/placement.rs:1427` | Builds the human-readable stdout summary. |
| `read_record` | Pipeline — Packing | `src/pipeline/placement.rs:1506` | Reads a written per-particle record back. |
| `read_report` | Pipeline — Packing | `src/pipeline/placement.rs:1514` | Reads a written run report back. |
| `RejectReason` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:28` | Why a proposed placement was not accepted; the report's keys. |
| `RejectReason::as_str` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:55` | The stable report key for a rejection reason. |
| `PlacedParticle` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:87` | A particle that cleared every check, with its cached shape. |
| `PlacedParticle::volume_in_domain_solid` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:117` | The particle volume counting toward the solid phase. |
| `FeasibilityContext` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:123` | Everything a feasibility check reads. |
| `Candidate` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:147` | A proposed placement with its cheap quantities precomputed. |
| `Accepted` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:161` | What a passing check worked out along the way. |
| `check_placement` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:192` | Runs every feasibility rule in order, returning the one that stopped it. |
| `PAIR_PARALLEL_MIN` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:20` | Pairs needing an exact distance at which placement evaluates those distances in parallel; usize::MAX (serial) by default after end-to-end measurement. |
| `pair_needs_exact_test` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:368` | Centre-sphere and box tests deciding whether a neighbour needs the exact pair tests. |
| `first_pair_rejection` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:396` | Serial overlap/enclosure scan, then ordered parallel distances before the first failure; returns exactly the serial reason. |
| `solid_pair_rejection` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:435` | Overlap then enclosure test for one candidate-neighbour pair. |
| `retained_depth` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:470` | How far a straddling particle still reaches inside the domain. |
| `ToolRecord` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:15` | The build identity as it appears in a record or report. |
| `StopReason` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:53` | Four normal completion reasons plus interruption with saved partial outputs. |
| `ParticleRecord` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:133` | One placed particle's entry in the record file. |
| `RecordFile` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:152` | The per-particle record file's top-level shape. |
| `conventions` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:173` | States every convention a reader needs to reconstruct a particle. |
| `ReportFile` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:246` | The run report file's top-level shape. |
| `SizeClassRow` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:226` | One class's target, drawn, placed, shortfall and top-up counts. |
| `write_json` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:380` | Writes a JSON value to disk, creating parent directories. |
| `describe_output` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:400` | Describes a written output file for the report's manifest. |
| `write_size_distribution_csv` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:424` | Writes the per-size-class comparison CSV. |
| `inverse_normal_cdf` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:21` | Wichura AS241 standard-normal quantile, error below 1e-15. |
| `poly` (placement_sizes.rs) | Pipeline — Packing | `src/pipeline/placement_sizes.rs:133` | Horner evaluation of highest-degree-first coefficients. |
| `normal_cdf` (placement_sizes.rs) | Pipeline — Packing | `src/pipeline/placement_sizes.rs:142` | Standard normal CDF via the complementary error function. |
| `erfc` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:153` | Complementary error function, used to turn truncation bounds into probabilities. |
| `SizeDraw` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:175` | One drawn diameter with its reporting class and draw order. |
| `SizeClass` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:185` | A diameter band and the share of particles it should hold. |
| `SizeSource` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:192` | A prepared target number distribution: truncated lognormal or histogram. |
| `SizeSource::prepare` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:218` | Prepares a source, loading the histogram CSV and precomputing truncation. |
| `SizeSource::sample` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:272` | Draws one diameter, consuming exactly one u64. |
| `SizeSource::support` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:309` | The smallest and largest diameter the source can produce. |
| `SizeSource::mass_between` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:381` | The share of the target distribution between two diameters. |
| `build_classes` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:329` | Builds the reporting classes target and actual are compared over. |
| `build_equal_width` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:355` | Splits a source's support into equal-width classes with their shares. |
| `class_for_diameter` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:430` | Finds a diameter's reporting class; the top edge is inclusive. |
| `SizePlan` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:449` | The sizes a run intends to place, drawn before any placement. |
| `plan_size_multiset` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:473` | Draws the whole multiset, stopping at whichever count lands closer to the target. |
| `order_for_placement` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:534` | Orders a drawn multiset largest-first, or back into draw order. |
| `ShapeShell` | Pipeline — Packing | `src/pipeline/placement_library.rs:14` | One closed shell: measured, centred, and digested. |
| `ShapeSource` | Pipeline — Packing | `src/pipeline/placement_library.rs:42` | A source file the library was built from, with its digest and shell counts. |
| `RejectedShell` | Pipeline — Packing | `src/pipeline/placement_library.rs:54` | A shell read but not kept, and why. |
| `ShapeLibrary` | Pipeline — Packing | `src/pipeline/placement_library.rs:62` | Every shape a run may draw from, plus what was read and not kept. |
| `load_shape_library` | Pipeline — Packing | `src/pipeline/placement_library.rs:95` | Loads, splits, measures and filters the shape files. Shells of a file with at least 32 (`LIBRARY_PARALLEL_MIN_SHELLS`) are prepared in parallel into an indexed buffer walked in shell order, so order, rejections and the first reported defect are those of a serial scan (§79). |
| `filter_reason` | Pipeline — Packing | `src/pipeline/placement_library.rs:259` | Says which library filter a shell failed, if any. |
| `shell_geometry_sha256` | Pipeline — Packing | `src/pipeline/placement_library.rs:299` | Digests a shell's geometry so a re-ordered file is detectable. |
| `TARGET_BIN_PROBES` | Pipeline — Packing | `src/pipeline/pack.rs:316` | Max consecutive placement failures tolerated for a chosen bin before it is excluded from this round's re-selection. |
| `PackPipeline` | Pipeline — Packing | `src/pipeline/pack.rs:318` | Pipeline struct wrapping a `PackingConfig`; implements `Pipeline`. |
| `CandidateProposal` | Pipeline — Packing | `src/pipeline/pack.rs:323` | One drawn candidate mesh plus its optional precomputed `MeshMetrics`. |
| `validate_sphericity_target` | Pipeline — Packing | `src/pipeline/pack.rs:333` | Validates `target_mean_sphericity`/`mean_sphericity_tolerance` config before packing starts. |
| `check_geometry_filters` | Pipeline — Packing | `src/pipeline/pack.rs:364` | Applies configured `min_volume`, `max_aspect_ratio`, `max_sharpness_ratio` filters to a candidate mesh. |
| `PackPipeline::run` | Pipeline — Packing | `src/pipeline/pack.rs:413` | Core sequential random packing loop with optional target-diameter-distribution and mean-sphericity steering. |
| `DiameterBin` | Pipeline — Packing | `src/pipeline/pack_targets.rs:8` | Half-open (closed at the final bin) diameter interval with a target frequency. |
| `DiameterBin::midpoint` | Pipeline — Packing | `src/pipeline/pack_targets.rs:16` | Arithmetic midpoint of the interval. |
| `TargetDistribution` | Pipeline — Packing | `src/pipeline/pack_targets.rs:22` | Parsed, normalized target diameter distribution (ordered, non-overlapping bins). |
| `DistributionState` | Pipeline — Packing | `src/pipeline/pack_targets.rs:27` | Mutable per-run counters tracked against a `TargetDistribution`. |
| `BinChoiceKind` | Pipeline — Packing | `src/pipeline/pack_targets.rs:40` | `Natural` / `Scaled` / `Fallback` classification of a bin choice. |
| `BinChoice` | Pipeline — Packing | `src/pipeline/pack_targets.rs:47` | Chosen bin index plus its `BinChoiceKind`. |
| `SphericityState` | Pipeline — Packing | `src/pipeline/pack_targets.rs:61` | Running sum/count of accepted sphericity values. |
| `TargetDistribution::state` | Pipeline — Packing | `src/pipeline/pack_targets.rs:68` | Builds a zeroed `DistributionState` sized to the bins. |
| `TargetDistribution::bin_for_diameter` | Pipeline — Packing | `src/pipeline/pack_targets.rs:81` | Maps a diameter to its containing bin index. |
| `TargetDistribution::choose_bin` | Pipeline — Packing | `src/pipeline/pack_targets.rs:98` | Core allocation heuristic: picks the bin with greatest debt, falling back to minimum-TVD choice. |
| `TargetDistribution::record_attempt` | Pipeline — Packing | `src/pipeline/pack_targets.rs:165` | Increments the attempt counter for a bin. |
| `TargetDistribution::record_success` | Pipeline — Packing | `src/pipeline/pack_targets.rs:176` | Commits a successful placement's bin, kind, and scale factor. |
| `TargetDistribution::summarize` | Pipeline — Packing | `src/pipeline/pack_targets.rs:212` | Computes max absolute error, total variation distance, and best-achievable rounding error. |
| `SphericityState::mean` | Pipeline — Packing | `src/pipeline/pack_targets.rs:259` | Accepted arithmetic mean sphericity. |
| `SphericityState::projected_error` | Pipeline — Packing | `src/pipeline/pack_targets.rs:272` | Distance of the mean-if-accepted from the target band; used to rank/steer candidates. |
| `SphericityState::record_success` | Pipeline — Packing | `src/pipeline/pack_targets.rs:298` | Commits a candidate's sphericity into the running mean. |
| `load_target_distribution_csv` | Pipeline — Packing | `src/pipeline/pack_targets.rs:309` | Parses and validates a `bin[,right],frequency` CSV into a `TargetDistribution`. |
| `write_distribution_comparison_csv` | Pipeline — Packing | `src/pipeline/pack_targets.rs:495` | Writes the `<output_stem>_diameter_distribution.csv` target-vs-actual report. |
| `parse_csv_f64` | Pipeline — Packing | `src/pipeline/pack_targets.rs:564` | Parses a required finite CSV float cell with row/column error context. |
| `parse_optional_csv_f64` | Pipeline — Packing | `src/pipeline/pack_targets.rs:587` | Parses an optional CSV float cell where a blank means "absent". |
| `default_gpu_min_pixels` | Config | `src/config/acceleration.rs:36` | Serde default for render GPU pixel threshold. |
| `RenderParams` | Config | `src/config/render.rs:6` | Render paths, camera, resolution, CPU, and acceleration settings. |
| `RenderConfig` | Config | `src/config/render.rs:33` | Top-level render YAML wrapper. |
| `default_output_path` (render) | Config | `src/config/render.rs` | Defaults output to `data/output/rendered.png`. |
| `default_projection` | Config | `src/config/render.rs:43` | Defaults projection to orthographic. |
| `default_fov_degrees` | Config | `src/config/render.rs:48` | Defaults perspective FOV to 45 degrees. |
| `default_fit_padding` | Config | `src/config/render.rs:53` | Defaults framing padding to 0.05. |
| `default_resolution` | Config | `src/config/render.rs:58` | Defaults one image dimension to 1024. |
| `RenderedImage` | Core & Compute | `src/types.rs:144` | Top-row-first RGBA8 image container. |
| `RenderedImage::new` | Core & Compute | `src/types.rs:153` | Constructs an image from RGBA bytes. |
| `RenderedImage::filled` | Core & Compute | `src/types.rs:163` | Allocates a solid-color image. |
| `select_backend_for_workload` | Core & Compute | `src/compute/policy.rs:46` | Unit-aware CPU/GPU/Auto selector. |
| `select_gpu_backend` | Core & Compute | `src/compute/policy.rs:84` | Shared GPU probe/memory guard. |
| `RenderProjection` | Geometry — Core | `src/geometry/render.rs:11` | Orthographic/perspective projection enum. |
| `RenderCameraSpec` | Geometry — Core | `src/geometry/render.rs:17` | Unvalidated camera/framing inputs. |
| `RenderCamera` | Geometry — Core | `src/geometry/render.rs:30` | Validated camera basis/projection data. |
| `RenderSettings` | Geometry — Core | `src/geometry/render.rs:45` | Shared appearance settings. |
| `RenderSettings::default` | Geometry — Core | `src/geometry/render.rs:53` | White background, steel-blue surface, 0.25 ambient. |
| `parse_render_vec3` | Geometry — Core | `src/geometry/render.rs:68` | Validates a finite three-element vector. |
| `parse_render_projection` | Geometry — Core | `src/geometry/render.rs:85` | Parses orthographic/perspective aliases. |
| `normalize_or_err` | Geometry — Core | `src/geometry/render.rs:97` | Normalizes a nonzero config vector. |
| `build_camera_basis` | Geometry — Core | `src/geometry/render.rs:109` | Builds orthonormal forward/right/up axes. |
| `build_render_camera` | Geometry — Core | `src/geometry/render.rs:133` | Validates and auto-frames the camera. |
| `bbox_corners` (render) | Geometry — Core | `src/geometry/render.rs` | Returns the eight bbox corners. |
| `RenderCamera::ray_for_pixel` | Geometry — Core | `src/geometry/render.rs:273` | Generates a pixel-center world ray. |
| `RenderCamera::view_proj_matrix` | Geometry — Core | `src/geometry/render.rs:299` | Builds the wgpu-compatible camera matrix. |
| `mat4_mul` (render) | Geometry — Core | `src/geometry/render.rs` | Multiplies row-major 4x4 matrices. |
| `shade_intensity` | Geometry — Core | `src/geometry/render.rs:346` | Computes ambient/diffuse headlight intensity. |
| `shade_channel` | Geometry — Core | `src/geometry/render.rs:358` | Applies intensity to one u8 channel. |
| `render_mesh_cpu` | Geometry — Core | `src/geometry/render.rs:370` | Parallel QBVH ray-cast renderer. |
| `sha256_bytes` | I/O | `src/io/hash.rs:13` | SHA-256 of a byte slice as lowercase hex. |
| `sha256_file` | I/O | `src/io/hash.rs:25` | Streams a file through SHA-256, returning the hex digest and byte count. |
| `hex_digest` | I/O | `src/io/hash.rs:42` | Renders a digest as lowercase hexadecimal. |
| `save_image` | I/O | `src/io/image.rs:11` | Validates and writes RGBA8 PNG. |
| `RenderVertex` | GPU | `src/gpu/render.rs:10` | Packed position/flat-normal vertex. |
| `RenderUniforms` | GPU | `src/gpu/render.rs:17` | Camera/appearance uniform layout. |
| `GpuRenderPipeline` | GPU | `src/gpu/render.rs:25` | Offscreen render state. |
| `build_render_vertices` | GPU | `src/gpu/render.rs:39` | Expands mesh faces for rasterization. |
| `to_wgsl_mat4` | GPU | `src/gpu/render.rs:72` | Converts matrix layout/precision for WGSL. |
| `GpuRenderPipeline::new` | GPU | `src/gpu/render.rs:90` | Creates the offscreen render pipeline. |
| `GpuRenderPipeline::render` | GPU | `src/gpu/render.rs:199` | Rasterizes and reads back RGBA8. |
| `RenderPipeline` | Pipeline — Core | `src/pipeline/render.rs:14` | Holds `RenderConfig`. |
| `RenderPipeline::run` | Pipeline — Core | `src/pipeline/render.rs:28` | Executes STL-to-PNG rendering with fallback. |
| `ArrayData` | Mesh Tooling | `src/io/vtu.rs:14` | Typed VTU DataArray storage (U8/I32/I64/U32/U64/F32/F64) with widening accessors. |
| `DataArray` | Mesh Tooling | `src/io/vtu.rs:118` | Named VTU array with component count; `scalar` convenience constructor. |
| `VtuDoc` | Mesh Tooling | `src/io/vtu.rs:138` | In-memory contract VTU (shared points, mixed cells, point/cell/field data). |
| `VtuDoc::validate` | Mesh Tooling | `src/io/vtu.rs:181` | Structural validation of offsets, indices, per-type node counts, array lengths. |
| `VtuEncoding` | Mesh Tooling | `src/io/vtu.rs:255` | VTU output encoding: Ascii or AppendedRaw (LittleEndian, UInt64 headers). |
| `save_vtu` | Mesh Tooling | `src/io/vtu.rs:273` | Write a VtuDoc as VTK XML UnstructuredGrid (ascii or appended raw). |
| `load_vtu` | Mesh Tooling | `src/io/vtu.rs:479` | Read the contract VTU subset; rejects compressed/base64 files explicitly. |
| `SetKind` | Mesh Tooling | `src/geometry/render_scene.rs:8` | Render-set membership; Face outranks Volume in coincident-hit dedup. |
| `RenderScene` | Mesh Tooling | `src/geometry/render_scene.rs:46` | Extraction result: triangles, segments, markers, framing bbox. |
| `SceneFilter` | Mesh Tooling | `src/geometry/render_scene.rs:57` | AND-composed cell filters (kind/component/region/partition/regime/background/range/bbox/clip). |
| `ColorMode` | Mesh Tooling | `src/geometry/render_scene.rs:72` | Uniform, categorical (integer arrays), or scalar-viridis (float arrays) coloring. |
| `point_array_cell_value` | Mesh Tooling | `src/geometry/render_scene.rs:281` | Reduce a point array to one value per cell (mean of non-sentinel point values) for coloring. |
| `SceneSpec` | Mesh Tooling | `src/geometry/render_scene.rs:88` | Full extraction specification (filters, colors, opacities, overlays, highlights). |
| `categorical_color` | Mesh Tooling | `src/geometry/render_scene.rs:148` | 12-color categorical palette lookup; sentinel values map to grey. |
| `scalar_color` | Mesh Tooling | `src/geometry/render_scene.rs:157` | Compact viridis ramp over a clamped scalar range. |
| `build_scene` | Mesh Tooling | `src/geometry/render_scene.rs:437` | VtuDoc + SceneSpec -> RenderScene (boundary-face extraction, tagged faces, curves, wireframe). |
| `SceneRenderSettings` | Mesh Tooling | `src/geometry/scene_render.rs:12` | Scene render appearance; RGBA background with real alpha support. |
| `render_scene_cpu` | Mesh Tooling | `src/geometry/scene_render.rs:116` | CPU all-hits renderer with front-to-back transparency compositing, line overlays, markers. |
| `named_view` | Mesh Tooling | `src/geometry/scene_render.rs:343` | Resolve a named view preset to (view_direction, up_vector). |
| `ViewSpec` | Mesh Tooling | `src/config/mesh_render.rs:7` | YAML view: named preset or custom camera block (untagged enum). |
| `FilterSpec` | Mesh Tooling | `src/config/mesh_render.rs:22` | YAML kind-tagged filter mapped onto SceneFilter. |
| `MeshRenderParams` | Mesh Tooling | `src/config/mesh_render.rs:38` | mesh_render: YAML block (input, views, image, coloring, filters, overlays). |
| `MeshRenderConfig` | Mesh Tooling | `src/config/mesh_render.rs:98` | Top-level YAML document for the mesh-render subcommand. |
| `MeshRenderPipeline::run` | Mesh Tooling | `src/pipeline/mesh_render.rs:194` | mesh-render subcommand: load VTU, extract scene, render one PNG per view. |
| `orient2d_3d` | Mesh Tooling | `src/meshgen/predicates.rs:28` | Exact-sign triangle orientation in the best-conditioned 2D projection; S0 degenerate check. |
| `ProjectionAxis` / `best_projection_axis` | Mesh Tooling | `src/meshgen/predicates.rs:54/61` | Axis dropped by, and selector for, the best-conditioned planar projection. |
| `project_to_2d` / `orient2d_axis` / value and DD helpers | Mesh Tooling | `src/meshgen/predicates.rs:74/83/92/178` | Project by a selected axis and evaluate exact, f64-permanent, and DD `orient2d` values. |
| `two_sum` / `two_prod` | Mesh Tooling | `src/meshgen/predicates.rs:111/118` | Frozen error-free f64 sum/product primitives used by DD arithmetic. |
| `DoubleDouble` and arithmetic methods | Mesh Tooling | `src/meshgen/predicates.rs:125-172` | Add/sub/mul-only DD value; exact promotion, negation, collapse, and zero test. |
| `DeterminantRatio` and ordering methods | Mesh Tooling | `src/meshgen/predicates.rs:192-224` | Canonical DD numerator/denominator ratio used for source-edge ordering. |
| `PrecisionTier` / `EdgeTriPoint` / `CoplanarSegmentPoint` / `ConstructionOutcome` | Mesh Tooling | `src/meshgen/predicates.rs:229/236/244/254` | Construction precision provenance, C1/C3 results, and resolved/deferred result enum. |
| `orient3d_value_permanent` | Mesh Tooling | `src/meshgen/predicates.rs:287` | Shewchuk-order f64 determinant plus matching permanent. |
| `orient3d_filtered` | Mesh Tooling | `src/meshgen/predicates.rs:307` | Certified static-filter sign with exact robust fallback. |
| `orient3d_dd_value` | Mesh Tooling | `src/meshgen/predicates.rs:372` | DD orient3d determinant in the project sign convention. |
| `construct_edge_triangle_intersection` | Mesh Tooling | `src/meshgen/predicates.rs:434` | Frozen C1 determinant-ratio construction with f64/DD escalation and DD-floor deferral. |
| `construct_coplanar_segment_intersection` | Mesh Tooling | `src/meshgen/predicates.rs:507` | Frozen C3 affine construction; checks and retains DD ordering ratios on both defining edges. |
| `construct_three_triangle_intersection` | Mesh Tooling | `src/meshgen/predicates.rs:631` | Frozen local-frame C2 Cramer construction, fully rebuilt in DD on escalation. |
| `orient3d` | Mesh Tooling | `src/meshgen/predicates.rs:843` | Exact-sign tet orientation det[b-a,c-a,d-a]; sole negation of robust's opposite convention. |
| `tet_signed_volume` / `orient3d_sign_test` | Mesh Tooling | `src/meshgen/predicates.rs:708/713` | Signed tet volume and the unit-tet convention fixture. |
| `verify_with_effective` / `EffectiveInput` / `check_effective` | Mesh Tooling | `src/meshgen/verify.rs`, `src/pipeline/mesh_verify.rs` | Contracts §5.1, plan LS-3: a feature-envelope run freezes `G_eff` beside the delivered mesh as `<stem>_effective.stl` (model units, `snapshot::sibling_path`) and stamps its SHA-256 (`EffectiveSurfaceSha256`, 64 hex bytes) and invariant M1's weld quantum (`EffectiveWeld`) on the stage-11 document. `mesh_verify.effective_surface:` supplies it; `verify_file` hashes it and calls `verify_with_effective` (`verify_with_options` is that with None). [V13] then FAILs when it is missing (`V13.effective_missing`) or hashes differently (`V13.effective_mismatch`), and certifies every material-boundary face within the larger of 2q and `interface_on_surface_frac` of its longest edge - q the stamped weld quantum (S8's coplanar merge allows 2q, since a merged facet's vertices and member triangles each lie within q of the seed plane), the edge share the exact profile's own containment width, so this check is never stricter than exact P3 (a7a, nothing simplified, failed 37 faces at 2q alone) (budget 2^20; `effective_faces_on/off`, `effective_off_corner_max`, `effective_off_sag_max`, `effective_off_plc_path_<k>`, `V13.effective_off`, `V13.effective_off_face`). a1 at 2.5e-3: at q, 19 of 4,276 faces failed (17 from §7.4-meshed cells, 2 facet-split fan, corners within 3e-9); at the derived 2q all 4,276 are on it and `[V13]` PASSes. |
| `check_reference` | Mesh Tooling | `src/meshgen/verify.rs` | Numerics §6A checked independently: a feature-envelope run also freezes `G_ref` as `<stem>_reference.stl` (as S2b left it, model units) and stamps `ReferenceSurfaceSha256`; `mesh_verify.reference_surface:` supplies it. Not supplied or a different hash FAILs (`V13.reference_missing`, `V13.reference_mismatch`); supplied, every effective triangle is certified within `FidelityDelta` of the reference and every reference triangle within it of the effective surface (budget 2^16), recomputed from the files, so a defect in the simplifier's per-face sources cannot pass (`V13.reference_bound`, `reference_*_rejected/unknown`). a1 at 2.5e-3: both ways certified, `[V13]` PASS. |
| `check_envelope` / `TriIndex::within` | Mesh Tooling | `src/meshgen/verify.rs` | Contracts §5.1 / plan LS-3: under the feature-envelope profile (`FidelityProfile` = 1 and `FidelityDelta` in model units, stamped by the pipeline on the stage-11 document), [V13]'s exact rows are reported as INFO and the gate is a two-sided certificate (`certify_triangle`, budget 4,096): every material-boundary face against its component's input nearby, and every input facet visible whole (inside or on the domain box, not in a box plane, in no closed body of strictly higher precedence) against its component's boundary nearby. Rejected or UNKNOWN fails (`V13.envelope_face`, `V13.envelope_input`); a partly visible facet is counted (`envelope_inputs_unchecked`) and holds the section at WARN; a profile claimed without a positive bound fails (`V13.envelope_unstated`). a1 and a4 at 2.5e-3: every face and facet certified, `[V13]` PASS. `[V5]` still measures against the input. `[V5]` is profile-aware too: under the feature envelope the interface-distance gate is `abs_distance_max <= FidelityDelta` (`V5.interface_off_envelope`) instead of 2 % of a local edge, and a cell whose centroid lies within the bound of the input on the other side of its label is not mis- or over-attributed but counted as `side_ambiguous_within_envelope` (a1: 105). a1 at 2.5e-3 then warns on `[V4]` only. An input facet crossing the domain box is clipped to it (`clip_to_box`, Sutherland-Hodgman on the six planes, fanned) and its inside part certified (input facets at a verification budget of 2^20: a7a's 0.56-wide plate facets against 0.01 faces were UNKNOWN at 4,096); only one partly inside a body of higher precedence stays `envelope_inputs_unchecked` (a12: 0 unchecked). The reverse test counts tagged interface faces as covering (a16's coincident cubes and a14b's sheet: FAIL -> PASS) and leaves facets buried in their own component's union out, as the exact test does (wholly buried: not expected; partly: unchecked). |
| `input_forced_tets` | Mesh Tooling | `src/meshgen/verify.rs` | Decision D-7: the tets below the dihedral floor only at declared-curve edges between two interface faces, with the forcing angle; `[V4]` reports them instead of gating them. |
| `TetQuality` / `tet_quality` | Mesh Tooling | `src/meshgen/predicates.rs:729/748` | [V4] volume, aspect/radius ratio, dihedral, scaled-Jacobian and altitude metrics. |
| `node_key` | Mesh Tooling | `src/meshgen/predicates.rs:1012` | Quantized integer node key; equal keys mean one mesh-scale node. |
| `RepairActionType` | Mesh Tooling | `src/meshgen/surface.rs:18` | Kind of S0 repair action (weld, degenerate drop, duplicate merge, pinhole, orientation, hole fill). |
| `RepairAction` / `RepairLog` | Mesh Tooling | `src/meshgen/surface.rs:43/55` | Structured repair record and ordered [V12] echo log. |
| `ConditionedSurface` / `ConditionStats` | Mesh Tooling | `src/meshgen/surface.rs:88/116` | S0 geometry with persistent source ids, provisional components, repair log, and counts. |
| `SurfaceComponent` | Mesh Tooling | `src/meshgen/surface.rs:99` | Shared schema-v1 component metadata row (X, Y, kind, closed). |
| `condition_surface` | Mesh Tooling | `src/meshgen/surface.rs:135` | S0 weld/dedupe/repair path; preserves cross-input coincident identities and repair ownership. |
| `condition_surface_to_doc` / `condition_surface_to_doc_with_components` | Mesh Tooling | `src/meshgen/surface.rs:301/307` | Build a complete schema-v1 s00 document with inferred or supplied component metadata. |
| `default_surface_components` / `source_component_is_closed` | Mesh Tooling | `src/meshgen/surface.rs:315/332` | Infer deterministic metadata and test exact combinatorial closure. |
| `surface_stage_to_doc` | Mesh Tooling | `src/meshgen/surface.rs:351` | Shared all-required-array schema-v1 builder for s00-s03 face/curve documents. |
| `FeatureEdgeKind` / `FeatureCurve` / `FeatureSet` | Mesh Tooling | `src/meshgen/features.rs:19/27/40` | Component-local S1 edge classes, chained feature polylines, junctions, and corners. |
| `detect_features` | Mesh Tooling | `src/meshgen/features.rs:54` | Deterministically detect and chain component-local sharp/rim/non-manifold edges. |
| `features_to_doc` / `features_to_doc_with_components` | Mesh Tooling | `src/meshgen/features.rs:290/296` | Build complete schema-v1 s01 documents with inferred or supplied component metadata. |
| `TriId` / `EdgeId::new` / `IsectProv` / `SegKey::new` | Mesh Tooling | `src/meshgen/arrange.rs:25/29-33/44/52-61` | Stable triangle id and canonical EdgeTri/EdgeEdge/TriTriTri/segment provenance keys. |
| `CoincidenceCase` and policy methods / `CoincidenceEntity` / `CoincidenceEvent` | Mesh Tooling | `src/meshgen/arrange.rs:73/88/97/105/112` | Frozen C1-C10 classification with exact reject/warn semantics and sorted participants. |
| `near_coplanar` | Mesh Tooling | `src/meshgen/arrange.rs:3221` | Invariant M1 at the pair test: two triangles (not neighbours in one tessellation) whose planes agree within 0.8 deg and whose vertices lie within the weld quantum `q = 0.1 eps` of each other's plane are overlaid as coplanar (C7 keeps the coarser near-coincidences up to `eps`); a float32 rotation cannot keep a flush contact exactly planar (plan M-2.6). |
| `DegradedReason` / `DegradedNeighborhood` / `ArrangedPointFeature` | Mesh Tooling | `src/meshgen/arrange.rs:120/130/140` | Typed durable fallback records and welded C5/C6 point features. |
| `ArrangeComponent` / `ArrangeOptions` and builders | Mesh Tooling | `src/meshgen/arrange.rs:69/149/159/175` | Shared component metadata plus G2-1..G2-3 domain, epsilon, and coincidence-policy options. |
| `RegistryVertex` / `RegistrySegment` / `IntersectionRegistry` | Mesh Tooling | `src/meshgen/arrange.rs:183/195/204` | Symbolic-first registry entities; committed vertices retain every compatible provenance alias. |
| `ArrangedCurveKind` / `ArrangedCurve` | Mesh Tooling | `src/meshgen/arrange.rs:211/219` | Sharp/rim/intersection curves with component incidence and cyclic child-face order. |
| `ArrangedFace` / `ArrangementStats` / `ArrangedSurface` | Mesh Tooling | `src/meshgen/arrange.rs:228/240/256` | Atomic multi-source/tag faces, contacts, events, warnings, degraded routes, and diagnostics. |
| `arrange_surface` | Mesh Tooling | `src/meshgen/arrange.rs:439` | Deterministic CPU G2-1..G2-3 registry/CDT/overlay/policy/fallback/validation path. |
| `arranged_surface_to_doc` | Mesh Tooling | `src/meshgen/arrange.rs:804` | Diagnostic schema-v1 encoding with set-valued tags and FaceTagOrientation; not live s02. |
| `triangulate_parent` | Mesh Tooling | `src/meshgen/arrange.rs:3855` | Restricted pre-registered Spade CDT with propagated insertion/constraint errors and tiling checks. |
| `clip_arranged_to_box` | Mesh Tooling | `src/meshgen/arrange.rs:4789` | G2-5b box clip: Sutherland-Hodgman against 6 domain planes; solids capped (box tag), sheets open, curves clipped. |
| `ComponentClassification` / `ClosureDefect` / `RebuiltTopology` | Mesh Tooling | `src/meshgen/topo.rs:13/21/31` | G2-4 post-clip topology rebuild result types: component classification, defect report, and full rebuild output. |
| `rebuild_topology` | Mesh Tooling | `src/meshgen/topo.rs:43` | Re-derive components, closure status, and GWN fallback from the clipped arranged surface. |
| `generalized_winding_number` / `gwn_margin_band` | Mesh Tooling | `src/meshgen/topo.rs:233/255` | GWN at a query point (pairwise reduction, S accumulation) and the f32 margin band certificate. |
| `Severity` | Mesh Tooling | `src/meshgen/verify.rs:21` | Verifier finding severity (Info < Warn < Fail). |
| `CheckStatus` | Mesh Tooling | `src/meshgen/verify.rs:40` | Per-section outcome PASS/WARN/FAIL/SKIPPED. |
| `VerifyItem` | Mesh Tooling | `src/meshgen/verify.rs:63` | One finding with stable code, message, point/cell ids and coordinates. |
| `VerifySection` | Mesh Tooling | `src/meshgen/verify.rs:88` | One catalog entry: status, metrics, uncapped severity counts and fired codes, capped item list. |
| `strict_domain_box` | Mesh Tooling | `src/meshgen/verify.rs:1343` | [V3]: every used node inside the domain box, and the tets filling it (contracts §4.4). |
| `ContractStrength` / `contract_strength` | Mesh Tooling | `src/meshgen/contract.rs:13/74` | §4.2 validation strength chosen from the metadata alone. |
| `validate_contract` | Mesh Tooling | `src/meshgen/contract.rs:169` | Validate a document at its strength; every violated rule becomes a `V12.contract` FAIL. |
| `VerifyGates` | Mesh Tooling | `src/meshgen/verify.rs:200` | Configurable, scale-invariant thresholds for the catalog. |
| `VerifyReport` | Mesh Tooling | `src/meshgen/verify.rs:254` | Full verification result; passed, exit_code, fired_codes, section. |
| `verify` | Mesh Tooling | `src/meshgen/verify.rs:798` | Run the check catalog over a contract or external VTU. |
| `report_to_json` | Mesh Tooling | `src/meshgen/verify.rs:2603` | Serialize the frozen JSON report (hand-rolled, no JSON dependency). |
| `report_to_log` | Mesh Tooling | `src/meshgen/verify.rs:2712` | Sectioned human-readable report with a per-check status line. |
| `annotate` | Mesh Tooling | `src/meshgen/verify.rs:2774` | Copy of the mesh carrying quality arrays and the verify_flags bitmask. |
| `VerifyGateParams` | Mesh Tooling | `src/config/mesh_verify.rs:8` | YAML gate overrides for the verification catalog. |
| `MeshVerifyParams` | Mesh Tooling | `src/config/mesh_verify.rs:78` | mesh_verify: YAML block (input, report/json/annotate, gates). |
| `MeshVerifySurface` | Mesh Tooling | `src/config/mesh_verify.rs:46` | One [V5] input surface: a bare path, or `{stl, priority}` when the mesh was built with an explicit rank. |
| `MeshVerifySurface::resolved_priority` | Mesh Tooling | `src/config/mesh_verify.rs:65` | Effective priority of a [V5] surface: the explicit value, else 0 — it must mirror the `meshgen.inputs` priority the mesh was built with. |
| `MeshVerifyConfig` | Mesh Tooling | `src/config/mesh_verify.rs:100` | Top-level YAML document for the mesh-verify subcommand. |
| `gates_from_config` | Mesh Tooling | `src/pipeline/mesh_verify.rs:21` | Overlay YAML overrides onto the contract default gates. |
| `verify_file` | Mesh Tooling | `src/pipeline/mesh_verify.rs:53` | Load, validate, verify, and write log/JSON/annotated VTU. |
| `MeshVerifyPipeline::run` | Mesh Tooling | `src/pipeline/mesh_verify.rs:135` | mesh-verify subcommand; nonzero exit when a gate fails. |
| `InputKind` | Mesh Tooling | `src/config/meshgen.rs:10` | Per-input surface role override: auto / solid / sheet. |
| `RepairLevel` | Mesh Tooling | `src/config/meshgen.rs:20` | S0 repair aggressiveness: strict / conservative / permissive. |
| `CoincidencePolicy` | Mesh Tooling | `src/config/meshgen.rs:30` | G2-2 coincidence policy: merge / reject / warn. |
| `FemProfile` | Mesh Tooling | `src/config/meshgen.rs:40` | Target solver profile for sheet/thin handling: implicit / explicit / none. |
| `DeterminismMode` | Mesh Tooling | `src/config/meshgen.rs:50` | Run reproducibility contract: strict (bitwise) / fast. |
| `UnmappedPolicy` | Mesh Tooling | `src/config/meshgen.rs:59` | INP export behaviour for unmapped regions: error / elset-only. |
| `SnapshotMode` | Mesh Tooling | `src/config/meshgen.rs:68` | Contract snapshot emission level: none / key / all. |
| `MeshGenInput` | Mesh Tooling | `src/config/meshgen.rs:84` | One STL input: stl path, optional priority, kind. |
| `MeshGenDomain` | Mesh Tooling | `src/config/meshgen.rs:94` | Axis-aligned generation domain (min/max, 3-component, min < max). |
| `MeshGenSizing` | Mesh Tooling | `src/config/meshgen.rs:107` | Sizing-field limits as fractions of the box diagonal. |
| `MeshGenGaps` | Mesh Tooling | `src/config/meshgen.rs:128` | Gap-field thickness factors and confidence floor. |
| `MeshGenEnvelope` | Mesh Tooling | `src/config/meshgen.rs:176` | Numerical envelope thickness as a fraction of the box diagonal. |
| `MeshGenRepair` | Mesh Tooling | `src/config/meshgen.rs:183` | S0 repair configuration (level). |
| `MeshGenMaterials` | Mesh Tooling | `src/config/meshgen.rs:194` | Material assignments for INP export; by_component preserves duplicate keys. |
| `MeshGenOutput` | Mesh Tooling | `src/config/meshgen.rs:211` | Output destinations: required vtu, optional abaqus/report. |
| `MeshGenParams` | Mesh Tooling | `src/config/meshgen.rs:225` | The meshgen: YAML block; call validate() after loading. |
| `MeshGenConfig` | Mesh Tooling | `src/config/meshgen.rs:257` | Top-level YAML wrapper (meshgen:). |
| `MeshGenInput::resolved_priority` | Mesh Tooling | `src/config/meshgen.rs:265` | Effective priority (explicit override or the file index). |
| `MeshGenParams::validate` | Mesh Tooling | `src/config/meshgen.rs:279` | Enforce the PLAN §6.3 parse-time rejects; Ok or InvalidConfig. |
| `deserialize_component_map` | Mesh Tooling | `src/config/meshgen.rs:509` | Deserialize by_component as a pair list preserving duplicate keys. |
| `MeshGenPipeline::run` | Mesh Tooling | `src/pipeline/meshgen.rs:198` | Normalize before S0, run S0/S1/G2-1..G2-3, withhold partial s02, return NotAvailable for G2-4/G2-5 and later stages. |
| `SampleKind` / `PairClass` | Mesh Generation | `src/meshgen/gapfield.rs:48/57` | S3 sample provenance and the frozen pair classes (intra / inter / solid-sheet / sheet-sheet / surface-box). |
| `GapPairing` / `GapSample` / `GapSample::passes_battery` | Mesh Generation | `src/meshgen/gapfield.rs:68/81/100` | One S3 correspondence, one sample (side, direction, t_raw/t/t_exact, battery flags), and the all-applicable-checks predicate. |
| `GapGroup` / `GapFieldStats` / `GapField` | Mesh Generation | `src/meshgen/gapfield.rs:110/122/137` | Provisional (component, side, opposite patch) group with confidence and t_r, S3 counters, and the whole separation field. |
| `GapFieldOptions` | Mesh Generation | `src/meshgen/gapfield.rs:280` | S3 inputs: domain, epsilon, bootstrap h, gap factors, confidence floor, virtual walls, densification, smoothing. |
| `FLAG_MUTUAL` / `FLAG_OPPOSITE_PATCH` / `FLAG_CONTINUITY` / `FLAG_NO_CROSSING` / `FLAG_ORIENTATION` / `FLAGS_ALL` | Mesh Generation | `src/meshgen/gapfield.rs:28-38` | The five pairing-battery bits and their union. |
| `compute_gap_field` | Mesh Generation | `src/meshgen/gapfield.rs:495` | Run S3 (rays + closest-pair sweep + battery + confidence) over a clipped, topology-rebuilt arranged surface. |
| `gapfield_to_doc` | Mesh Generation | `src/meshgen/gapfield.rs:3080` | Build the s03_gapfield document: arranged surface plus the separation_t point field (-1 = no pairing). |
| `Regime` / `SkipReason` / `MidSurfaceDefect` | Mesh Generation | `src/meshgen/gapfield.rs:166/177/190` | The three thin-feature regimes, the [THIN-SKIP] taxonomy (`Speck` is an area test, `Undersampled` a sample-count one), and the mid-surface validation defects. |
| `MidSurface` / `MidSurface::is_valid` / `ThinRegion` | Mesh Generation | `src/meshgen/gapfield.rs:204/216/227` | The midpoint patch with its source nodes and defects, and one segmented thin region. |
| `validate_mid_surface` | Mesh Generation | `src/meshgen/gapfield.rs:2945` | Run the reference thin-feature design §3.4's checks over a mid-surface candidate and record every defect. |
| `CouplingOptions` / `LockReason` / `CouplingReport` / `CouplingReport::locked_for` | Mesh Generation | `src/meshgen/sizing.rs:35/66/80/94` | S3<->S4 coupling inputs, lock reasons, run report, and per-reason lock query. |
| `regime_for` | Mesh Generation | `src/meshgen/sizing.rs:143` | Classify one region against the current thresholds with the 0.9/1.1 hysteresis dead band. |
| `couple_gap_and_sizing` | Mesh Generation | `src/meshgen/sizing.rs:189` | Run the S3<->S4 fixed point; errors on the post-loop G-8 ordering assertion. |
| `SizingCriterion` / `SizingSource` | Mesh Generation | `src/meshgen/sizing.rs:335/351` | Which §10.6 criterion produced a sizing constraint, and the constraint itself (point + largest permitted element). |
| `SizingOptions` / `SizingOptions::beta` / `SizingOptions::lfs_floor` | Mesh Generation | `src/meshgen/sizing.rs:363/410/429` | Sizing-field inputs; the Lipschitz constant `grading - 1`; the separation below which a gap belongs to the thin machinery, not the field. |
| `curvature_sources` | Mesh Generation | `src/meshgen/sizing.rs:523` | Chord-error curvature sources over the smooth interior edges of the conditioned input surface. |
| `feature_sources` | Mesh Generation | `src/meshgen/sizing.rs:632` | Feature-curve turn sources plus one per S1 corner/junction (shortest incident segment). |
| `collect_geometry_sources` | Mesh Generation | `src/meshgen/sizing.rs:777` | Curvature + feature sources in one canonically ordered list. |
| `gap_sources` | Mesh Generation | `src/meshgen/sizing.rs:815` | Regime-aware local-feature-size sources: `t / gap_cells` for every S3 sample that stays volumetric. Not called by the pipeline since 2026-11-05 (owner decision, D-10(a) revised, plan LS-0). |
| `SizingLookup` / `SizingLookup::build` / `eval` / `eval_box` | Mesh Generation | `src/meshgen/sizing.rs:969/987/1067/1083` | The graded field `min_s (h_s + beta*dist)`, Lipschitz by construction; point evaluation and the exact minimum over a box. |
| `SizingLeaf` / `SizingStats` / `SizingField` | Mesh Generation | `src/meshgen/sizing.rs:1156/1164/1182` | One octree leaf, the build's budgets/extents report, and the background octree itself. |
| `SizingField::locate` / `SizingField::sample` | Mesh Generation | `src/meshgen/sizing.rs:1220/1248` | Locate the leaf containing a point (binary search per level), and read its size. |
| `build_sizing_field` | Mesh Generation | `src/meshgen/sizing.rs:1416` | Refine the background octree, one parallel pass per level, until every leaf resolves the field inside it. |
| `SizingConstraint` / `SizingConstraint::new` / `evaluate` / `binding_region` | Mesh Generation | `src/meshgen/sizing.rs:1407/1421/1468/1498` | `C(R)` for the coupling driver, and which region and term set it. |
| `sizing_to_doc` | Mesh Generation | `src/meshgen/sizing.rs:1699` | Encode a sizing field as the `s04_sizing` voxel preview VTU with the `sizing_h` point array. |
| `FREUDENTHAL` / `CellTemplate` | Mesh Generation | `src/meshgen/lattice.rs:54/493` | The frozen 6-tet Kuhn table, and which template a leaf took. |
| `balance_octree` / `balance_violation` | Mesh Generation | `src/meshgen/lattice.rs:156/286` | Refine an octree to strong (face+edge+vertex) 2:1 balance; check the property directly. |
| `Lattice` / `LatticeStats` / `LatticeOptions` | Mesh Generation | `src/meshgen/lattice.rs:520/502/531` | The tetrahedralized background lattice, its build report, and the tet budget. |
| `build_lattice` / `build_lattice_with_splits` | Mesh Generation | `src/meshgen/lattice.rs:611/616` | Tetrahedralize a balanced octree with the 5-tet checkerboard (rev 1.7) and centroid-fan templates. |
| `lattice_to_doc` | Mesh Generation | `src/meshgen/lattice.rs:837` | Encode the lattice as the `s05_lattice` snapshot VTU (tets, not voxels - see the amendment note). |
| `Side` / `Provenance` / `OwnershipRecord` | Mesh Generation | `src/meshgen/classify.rs:60/68/82` | A tet's side of a component (absent = outside, `Ambiguous` = the cut decides), where the entry came from, and the sparse record itself. |
| `resolve` | Mesh Generation | `src/meshgen/classify.rs:180` | The frozen label rule: the inside set reduced to its minimum-priority members; `{0}` when empty. |
| `RAY_DIRECTIONS` | Mesh Generation | `src/meshgen/classify.rs:46` | The frozen re-shoot sequence for a ray that passes exactly through an edge or a vertex (ARB-9). |
| `Classification` / `ClassifyStats` / `ClassifyOptions` | Mesh Generation | `src/meshgen/classify.rs:140/112/457` | Per-vertex ownership, seeded records, region keys, the active-patch mask, and how each decision was reached. |
| `classify_lattice` | Mesh Generation | `src/meshgen/classify.rs:704` | S6: exact parity classification per lattice vertex x solid component, record seeding, and the active-patch filter. |
| `classified_to_doc` | Mesh Generation | `src/meshgen/classify.rs:1044` | Encode the classified lattice as the `s06_classified` snapshot VTU. |
| `SNAP_MOTION_CAP` / `SNAP_RECHECK_LOW` / `SNAP_RECHECK_HIGH` | Mesh Generation | `src/meshgen/snap.rs:43/48/50` | The 30 % motion cap (ARB-11) and the 97.5/2.5 % re-check band that promotes a near-endpoint crossing instead of cutting it. |
| `WEIGHT_CORNER` / `WEIGHT_CURVE` / `WEIGHT_SURFACE` | Mesh Generation | `src/meshgen/snap.rs:58/60/62` | `1e7`/`1e4`/`1e0` - the frozen snap-target priority written as numbers. |
| `ALTERNATING_PROJECTION_PASSES` | Mesh Generation | `src/meshgen/snap.rs:54` | The fixed pass count of the degraded-arrangement curve target (ARB-2). |
| `TargetKind` | Mesh Generation | `src/meshgen/snap.rs:68` | What a node is bound to, in the contract's `constraint_kind` encoding: free / surface / polyline / corner / box face. |
| `EdgeCrossing` | Mesh Generation | `src/meshgen/snap.rs:90` | One exact edge-patch crossing: edge, face, component, parameter, and the constructed point - where S8 will cut. |
| `Snapped` / `SnapStats` / `SnapOptions` | Mesh Generation | `src/meshgen/snap.rs:138/105/161` | S7's moved nodes, per-node constraints, crossings and on-cut set; its diagnostics; and its domain + weld tolerance. |
| `snap_lattice` | Mesh Generation | `src/meshgen/snap.rs:1485` | S7: capture corners and feature curves, promote near-endpoint crossings, re-check, and emit the final crossing list. |
| `unique_edges` | Mesh Generation | `src/meshgen/snap.rs:887` | The lattice's unique edge set as ascending node pairs. |
| `move_preserves_orientation` | Mesh Generation | `src/meshgen/snap.rs:957` | The exact ARB-10 test: whether moving one node keeps every incident tet positively oriented. |
| `snap_slants_past_curve` | Mesh Generation | `src/meshgen/snap.rs` | S7 guard on surface snaps and re-check promotions: refuses a move that brings one of the node's lattice edges within (1e-3 eps, eps) of a locked curve segment it was not already within eps of. a7a: a 1 % surface snap onto a plate side slanted a vertical lattice edge so the bottom crease passed 0.9 eps from it; S8 had no node on the crease there and filled it with a sub-eps chamfer that pinned the crease for S9. Both matrices, no status change: exact a8 AR>10 1,677 -> 378 (worst 1,924 -> 130), a7b 37 -> 1, a7a 70 -> 34; approximate a7b worst 122 -> 10.0. Cost: p1 exact AR>10 +200 (of 26,410), on-surface -2.5e-5; a8_r +22. |
| `snapped_to_doc` | Mesh Generation | `src/meshgen/snap.rs:1841` | Encode the snapped lattice as the `s07_snapped` snapshot VTU. |
| `cdt_piece` | Mesh Generation | `src/meshgen/cut.rs:10290` | Tetrahedralise one closed §7.6 piece that is not star-shaped from its centroid with `cdt::constrained_tets`, from its own nodes only (no node added, so J1 holds); accepted only when every tet orients and the volume equals the soup's own to 1e-9. Used by `split_escalated_cell` instead of declining the split, and by the caller instead of the centroid fan. |
| `pierces_shared_by_an_edge` | Mesh Generation | `src/meshgen/cut.rs:9929` | The pierce entries two faces sharing an edge both report within `[V2]`'s duplicate-node bound (`DUPLICATE_NODE_FRAC`, 1e-6 of the diagonal); `curve_pierce_points` (now taking that bound) drops them for both faces, because such a point is on the edge and interning it per face made coincident hubs - a3\'s cube corner, 2.4e-8 off a checkerboard face diagonal, gave 17 duplicate nodes (`[V2]`) and the `[V9]` corners. A genuine near-edge pierce is reported by one face and kept. |
| `face_on_facet_plane` | Mesh Generation | `src/meshgen/cdt.rs:4462` | Whether a mesh face lies on a constraint facet: every vertex a facet vertex within the facet's band, or any other node within `tol`. The band covers only the facet's own snapped vertices; extending it to other nodes counted a sliver lying along a bent facet as covering it (a8 cell 507267 read 1.416 coverage). Used by the coverage check, `regions_by_constraint` and interface attribution. |
| `PointClassifier::restrict_to_active` | Mesh Generation | `src/meshgen/classify.rs:679` | After S6, makes `triangles_of` return only faces that bound material (S6's `active_face`), while the inside test keeps every face. S8's face traces and fragment clips no longer cut along faces buried in a self-intersecting component's own union: gated a8 on-surface 98.455 -> 98.796 %, tets -5.8 %, link-polygon refusals 733 -> 263. |
| `merge_coplanar_convex` | Mesh Generation | `src/meshgen/cdt.rs:6118` | Merge each component's coplanar neighbouring triangles (vertices within the weld quantum of the seed plane, normals within 0.8 deg) into convex polygons; never across an edge another component uses, an edge on three or more triangles, or where the union would stop being convex. The facets S8 traces and clips, so an STL rectangle's diagonal is no longer a mesh constraint (M-5.2). |
| `improve_doc` | Mesh Generation | `src/meshgen/improve.rs:725` | S9 (M-5.4): on the stage-8 contract document, collapse short edges of bad tets (AR >= 10 or dihedral < 10 deg), flip 3-2/2-3 inside one material and smooth nodes within their constraint planes - only where no geometry moves: a node may slide within the at most two planes its tagged faces lie in (a flat face, or a crease of the input's faceting), within its box planes, and along a straight curve edge; pinned otherwise. Every step keeps tets positive, the star's worst AR strictly better, faces on at most two tets and "material differs" equal to "face tagged". The search is serial in order; its moves are evaluated in parallel ahead of the walk (`Mesh::plan_*`, reused where no earlier move touched the candidate) and the whole-mesh scans are parallel (`Mesh::bad_list`, cached per tet); byte-identical on any thread count. Rewrites points, cells, per-point/per-cell arrays and the face-tag tables (side elements recomputed). |
| `ImproveOptions` / `ImproveStats` | Mesh Generation | `src/meshgen/improve.rs:26` | S9's target (default the owner's FEM gate: AR < 10, dihedral >= 10 deg, six passes; `weld`, the weld quantum in document units - the pipeline passes `0.1 eps` - bounds `try_unfold`'s coplanarity) and its counts (collapses, flips, node moves, tets and bad tets before/after, worst AR). |
| `aspect_ratio` / `min_dihedral_deg` | Mesh Generation | `src/meshgen/improve.rs:59` | The gate's measures: longest edge over shortest altitude scaled so a regular tet reads 1 (Abaqus convention), and the smallest dihedral in degrees. |
| `Mesh::plan_*` / `apply_*` / `dirty` | Mesh Generation | `src/meshgen/improve.rs` | S9's parallel evaluation (plan LS-7, owner 2026-11-06 "parallelise wherever possible"). Each move is split into a read-only `plan_collapse` / `plan_flip32` / `plan_flip23` / `plan_smooth` (and per-candidate `plan_collapse_tet` / `plan_flip_tet`) and an `apply_*`. A pass plans every candidate in parallel, then walks them in the serial order: a candidate whose four nodes no earlier move of the pass has marked `dirty` takes its plan, any other is re-evaluated on the spot. Every applied move marks the nodes whose evaluation it changes (the nodes of the tets it rewrites or kills, of the tagged faces it moves, curve neighbours, and for a node move the node's neighbours), so the result is byte-identical to the serial search on any thread count (a3/a8/a9/p1 checked). Under `RUSTMSPT_S9_DIAG` the passes stay serial so refusal counts are the serial search's. |
| `Mesh::bad_list` | Mesh Generation | `src/meshgen/improve.rs` | The alive tets missing the gate, with their aspect ratio, ascending by index. Each tet slot caches its aspect ratio and gate result; every write to a slot's nodes or a node's position marks the tets it touches stale, and only stale slots are re-evaluated (in parallel, collected in index order), so the list equals a full scan's. a8 S9 10.2 -> 6.5 s. `RUSTMSPT_TIME_STAGES` also prints `[S9-TIME] move <kind>` time, attempts and successes. |
| `PointClassifier::hidden_by_precedence` | Mesh Generation | `src/meshgen/classify.rs` | Whether a point is inside another solid of strictly higher precedence (lower priority number, R-A4) than a given one - where that one's surface is inactive and its side decides nothing (equal priorities never hide each other, R-A3). The facet-split fan's side oracle answers None there: a3r's sphere passes through the cube, and boundary triangles with a corner in the cube read "straddles the surface with no node on it" - all 74 of a3r's whole-cell fans; now 0, on-surface 99.31 -> 99.9955 %, `[V5]` WARN -> PASS. |
| `orient3d_f32_certified / UNIT_ROUNDOFF_F32` | Mesh Generation | `src/meshgen/predicates.rs` | Numerics §6.1 certificate G1 as an f32 GPU kernel would evaluate it on coordinates converted from f64, with the rev 1.4 conversion term (MG-09, D-13): Some(sign) of the ORIGINAL f64 points when |det32| > c_flt32·perm32 + C, None (CPU exact path) otherwise. The CPU reference the M-7 kernels are tested against; MG-09 is uncertain under it and 200,000 near-coplanar fuzz cases certify no wrong sign. |
| `FaceOwners` (`build` / `get` / `groups`) | Mesh Generation | `src/meshgen/cut.rs` | Every tet face (nodes ascending) with the tets carrying it, from a parallel sort of `(face, tet)` pairs - the same keys in the same order, owners ascending, as the serial `BTreeMap` it replaced in `derive_interface`'s two declaring passes and `refresh_split_interfaces`. Identical output on all 27 cases; a9's interface derivation 3.0 -> 1.1 s, refresh 2.5 -> 0.6 s. |
| `signed_along` / `defective_inside` / `oriented_closed` | Mesh Generation | `src/meshgen/classify.rs` | The inside test for a component routed off parity. A component S2b certifies closed that meets itself, and whose directed edges all cancel (`oriented_closed`), is decided by the SIGNED count of ray crossings (+1 leaving through a face's front, -1 entering) over the five-ray sequence - on such a surface that count is the winding number exactly; any other defective component, or a point every ray degenerates at, keeps the generalized winding number. a9 (strut lattice): 1.0 M winding sums at ~264 us each replaced, output identical on all 27 cases, wall 171 -> 87 s. a8's lattice is closed only in the every-edge-used-twice sense and stays on the winding number. |
| `parity_f32_certified / orient3d_f32_certified_inputs` | Mesh Generation | `src/meshgen/classify.rs / src/meshgen/predicates.rs` | GK-1's CPU reference: S6's parity along one direction with every orient3d in f32 under certificate G1 rev 1.4, the operands' own error bounds explicit (the far endpoint is computed in f32 and may lie on a shorter ray than the CPU's - any point beyond the domain box gives the same exact signs). Some(inside) only when every test is certified, and then equal to `parity_along`; None sends the vertex to the CPU. Tested on a faceted sphere: no disagreement, >= 95 % of points away from the surface certified. |
| `plc_pass / assemble / plc_checks` | Mesh Generation | `src/meshgen/cut/{plc_pass,assembly,plc_checks}.rs` | M-3.3: `cut_lattice`'s three largest blocks as stage functions in child modules of `cut` (they see its private items): the §7.1/§7.4 pass (trace interning, augmented faces, exclusion fixed point, per-cell PLC attempt), the serial assembly in cell order (returns `Assembly`: counters, census sets, face cache), and the post-assembly censuses plus T-junction repair. Moved unchanged - meshes and `[PLC]`/`[JCT]`/`[S8]` logs byte-identical; `cut_lattice` 4,897 -> 1,167 lines. |
| `trace_point_on_edge` | Mesh Generation | `src/meshgen/cut/plc_pass.rs` | S8's on-edge rule for a trace endpoint: the first face edge it lies on (within 1e-9 of the edge's length or within the coincidence bound of its line, inside its span) and the point projected onto it; a function of the point and the edge, so both faces sharing it agree. Unit-tested (`a_rim_endpoint_is_placed_on_its_edge_the_same_from_both_faces`, `the_coincidence_bound_catches_near_rim_endpoints_and_nothing_else`). |
| `orient_soup_pinched` | Mesh Generation | `src/meshgen/cdt.rs` | `orient_soup` for a closed soup in which a solid touches ITSELF along an edge (four triangles on it): the four are paired radially, and the pairing kept is the one that orients consistently with every pair bounding a solid sector (each partner's far corner behind the triangle, outward). Used by the facet-split fan when plain orientation fails; up to six such edges. |
| `rescue_keeps_bodies` | Mesh Generation | `src/meshgen/cut.rs` | Guards S8's last-resort §7.4 retry: true when every node the cut recorded on a component's surface, and every vertex of one of its facets in the cell, keeps an incident tet whose region samples inside that component at its largest tet's centroid (the point §7.5 samples). `[V9]`'s question asked before committing. |
| `BAND_FLAT` | Mesh Generation | `src/meshgen/cdt.rs` | Thread-local flag set only for `plc_attempt`'s last-resort retry (the facet-split fan has refused): `constrained_tets_detailed` then also removes tets whose four vertices are one facet's, at that facet's planarity band (`facet_plane`). |
| `face_trace_census` | Mesh Generation | `src/meshgen/cut.rs` | Print-only (`RUSTMSPT_FACE_TRACE`): P-3.13 steps 1-2's face-trace census; returns `FaceTraceCounts` for `cut_lattice`'s report (all zero when unset). Split out of `cut_lattice` unchanged (M-3.3, 1,167 -> 887 lines). |
| `scan_faces` | Mesh Generation | `src/meshgen/cut/plc_pass.rs` | Every lattice face a surface crosses: its trace chords, the crossing nodes already on it, its owning cells, the nodes per lattice edge (functions of the face alone, J1). |
| `intern_trace_points` | Mesh Generation | `src/meshgen/cut/plc_pass.rs` | Interns every trace chord endpoint once, on the face edge it lies on (`trace_point_on_edge`) or in the face's interior, and records each face's chord ids. |
| `triangulate_faces` | Mesh Generation | `src/meshgen/cut/plc_pass.rs` | Triangulates every face the trace changed from its point set and chords; records failures and their reasons. |
| `commit_attempts` | Mesh Generation | `src/meshgen/cut/plc_pass.rs` | The `[PLC-PASS]` census and the commit of every cell's §7.4 outcome (plan, boundary, face triangulations, decline reason). |
| `curve_shadows` | Mesh Generation | `src/meshgen/cut.rs` | Per locked curve, a lower-indexed curve covering all its segments, or -1 (`CurveShadowedBy`, read by `[V9]`). |
| `opposite_edge` | Mesh Generation | `src/meshgen/cdt.rs` | The edge a flip would create (the two triangles' apexes, sorted). `constrained_face_triangulation`'s segment recovery never flips that edge straight back on the next step: flipping it restores the previous state, and the loop cycled until its guard tripped (a12 at an `auto` background: one face seeded the exclusion of 5,113 cells - on-surface 89.2 % -> 99.978 %, cover 45 % -> 99.977 %, 77 s -> 5 s). A run that ever took that flip never terminated, so no previously successful face changes (11 matrix cases identical). |
| `cell_holds_input_vertex` | Mesh Generation | `src/meshgen/cut/plc_pass.rs` | Whether a vertex of some component's S8 surface polygons lies strictly inside a lattice cell (at least `weld` from each face plane). Such a cell is offered §7.4 even with no augmented face: a corner inside a cell leaves no face trace §5.2 cannot express, and §6's table would cut it off with one plane (plan LS-4; a2 at background 12 level 1, a4 level 1). |
| `assemble_escalated` | Mesh Generation | `src/meshgen/cut/assembly.rs` | Assembles one escalated cell: faces through the face cache, then §7.4's plan, the facet-split fan or the whole-cell fan, with §7.5 labels. |
| `census_by_path` | Mesh Generation | `src/meshgen/cut/plc_checks.rs` | Print-only (`RUSTMSPT_PLC_DIAG`): promised-vs-carried faces, leaks, T-junctions, duplicates, `[V6]` steps, off-surface area and degenerate elements, charged to the emitting arm. |
| `census_bad` | Mesh Generation | `src/meshgen/cut/plc_checks.rs` | Print-only: bad elements (`[V4]`'s measure) charged to the emitting arm. |
| `repair_round` | Mesh Generation | `src/meshgen/cut/plc_checks.rs` | One round of the T-junction repair; returns true at the fixed point (nothing absorbed, or a state already seen). |
| `ParityAccelerator / ParityGeometry / GpuParityPipeline` | Mesh Generation | `src/meshgen/classify.rs / src/gpu/s6_parity.rs / src/gpu/shaders/s6_parity.wgsl` | GK-1 (plan M-7): S6's first-ray parity on the GPU (`--features gpu`, acceleration `auto`/`gpu`, at least 100,000 lattice nodes). Each invocation shoots one ray through its bucket (computed by the host in f64) with every orient3d certified under G1 rev 1.4 and writes 0/1, or 2 for the CPU; certified answers are the CPU's, so the mesh is byte-identical (a4, a9). No far endpoint is formed (the line tests are reach·det[p - y, dir, x - y] and the far plane side det[dir, b - a, c - a]), so the only operand errors are conversions and subtractions. On an Iris Plus 655: a4 99.96 % of first rays certified, a9 99.6 % (S6 parity 13.4 -> 10.2 s on this integrated GPU). |
| `curve_pierce_points_grouped` | Mesh Generation | `src/meshgen/cut.rs` | `curve_pierce_points` for every locked curve in one pass over the lattice; each hit carries its curve's index and the sort, edge-duplicate drop and first-wins map run per curve, so each map equals the single-curve call. Replaced one lattice walk per curve (a8: 972 curves, 68 s of S8 -> 0.15 s). |
| `region_records` | Mesh Generation | `src/meshgen/cut.rs` | Section 7.5 for a section-7.4-meshed cell: one ownership record per sub-region, sampled at its largest tet (ties by index). A pure function of the cell, so S8 computes it for every meshed cell in parallel before the serial assembly (a8 assembly 16 -> 5.8 s). |
| `AsmLap` | Mesh Generation | `src/meshgen/cut.rs` | Drop guard adding elapsed time to one of the assembly loop's per-arm totals, printed as `[S8-TIME] assembly by arm` under `RUSTMSPT_TIME_STAGES`. |
| `TriIndex::nearest` | Mesh Generation | `src/meshgen/verify.rs` | Nearest triangle to a point by expanding grid shells, stopping one ring past the first hit; `pub(crate)` so S8's print-only P3-by-path census uses it instead of scanning every input triangle per corner (a9 66 s -> ~2 s, identical numbers). |
| `classify_lattice_memo / VertexMemo` | Mesh Generation | `src/meshgen/classify.rs` | `classify_lattice_with` reusing per-vertex answers (inside bit per solid and the vertex's own diagnostic counts, keyed by exact coordinates) from earlier K1 passes on the same classifier; identical result and statistics. The pipeline also builds the S6 classifier once for all passes and the cut's restricted, merged classifier once (rebuilt only if `active_face` changed). a8 vertex parity on passes 2-4: 1.8 s -> 0.05 s. `[S6-TIME]` laps under `RUSTMSPT_TIME_STAGES`. |
| `build_overlay_constraints / atomic_edge_nodes` | Mesh Generation | `src/meshgen/arrange.rs` | G2-2 overlay: contact constraints, contact curves and the committed nodes on each source edge. The registry is indexed once - the vertices owned by each triangle, and the (node, alias) pairs naming each source edge, both in registry order - instead of scanned per curve segment and per (relation, edge); identical output, a9's overlay 17 s -> 0.07 s. `[S2-TIME]` now splits the old `registry+overlay` lap into `split-segments`, `near-aliases`, `registry`, `overlay`. |
| `Mesh::try_unfold` | Mesh Generation | `src/meshgen/improve.rs` | S9's flat-fold removal: a tet within `tol` of one plane, two of its faces tagged on one surface and sharing an edge (a, c) whose ring is exactly it plus two tets of another material over a common apex q, is removed by giving those two tets the other diagonal - (q, a, b, d), (q, c, b, d) - and moving the two tagged face records onto its other two faces. No node moves; refused unless the ring's volume is conserved (a non-convex quad fails), both new tets are positive and the worst AR strictly falls. a7a_r: worst AR 5.3e7 -> 2.6e6, `[V5]` WARN -> PASS. Coplanar means within `ImproveOptions::weld` (Invariant M1's `0.1 eps`, the scale `merge_coplanar` already calls one facet): a float32-rotated plane is flat only to ~1e-7, and with the arithmetic `tol` alone a8_r kept AR 1.1e7 (now 2.7e3). The weld-scale unfolds run as one sweep after the passes: inside them the moved tags, coplanar to the weld only, pin their nodes against later moves (p1 +165 bad tets that way, -43 as a sweep). |
| `Mesh::try_unfold_sheet` | Mesh Generation | `src/meshgen/improve.rs` | S9's fold removal for a flat tet whose **four** faces are tagged on one surface (a sheet: the quad carried twice, once on each diagonal; a11, AR 1.35e7). For each edge (a, c) the ring of tets around it other than the flat one is walked from b to d, the polygon (b, q1 .. qm, d) is re-triangulated by its best vertex fan, each triangle giving a tet with a and one with c; the two records on (a, c)'s faces are retired and the sheet is carried once by the records on (b, d)'s. Only the true quad diagonal keeps the volume (1e-9 relative); the ring's other faces through (a, c) must be untagged and its tets one label (the flat tet's own label is ignored); worst AR must strictly fall. No node moves. a11 approximate: AR>10 9 -> 0, worst AR 1.35e7 -> 9.99, `[V4]` PASS. |
| `Mesh::try_remove_edge` | Mesh Generation | `src/meshgen/improve.rs` | S9's edge removal, run once over the tets still bad after the passes and the weld-scale sweep: the ring around an interior edge (3-7 tets, closed, no tagged face through the edge, not a curve edge, one label ignoring tets flat within `tol`) is replaced by the best vertex fan of its ring polygon, a tet with each endpoint per triangle. Every polygon edge is in every fan, so the ring's outer faces - tagged ones included - are all kept. Exact volume (1e-10), strictly better worst AR, no tet with four corners on tagged surfaces. a7a_r: worst AR 2.3e6 -> 29 (a flat tet with one tagged face); p1 exact worst 6.75e4 -> 3.48e4. |
| `Mesh::try_surface_flip` | Mesh Generation | `src/meshgen/improve.rs` | S9's surface edge flip: a tagged edge (a, b) carrying exactly two records of one surface, (a, b, c) and (a, b, d), with a strictly convex quad coplanar within `tol`, becomes (c, d, a), (c, d, b); on each side the tets around (a, b) are re-triangulated by the best vertex fan of that side's ring polygon (c .. d, closed by the new edge), labels kept per side, records moved with their normal sense. Approximate mode also takes a bent quad when the surface is smooth at all four corners and both new triangles are within the tolerance of the input (then only the two sides' total volume is kept). Refused on curve and box edges, when (c, d) is already an edge, or unless the ring's worst AR strictly falls. Runs in S9's final rounds (up to three of: collapse, edge removal, surface flip over the tets still bad). Most needle interface triangles lie inside one escalated cell (a3: ~70 of 92), where J1 does not bind them. Exact matrix AR>10 56,091 -> 48,379 (a1 745 -> 324, a3 worst AR 2,287 -> 1,423), approximate 10,092 -> 9,173; no status change. |
| `Mesh::smooth_at_without` | Mesh Generation | `src/meshgen/improve.rs` | `smooth_at` judged only on the faces of u that do not contain v. A collapse of u onto v removes the faces through the edge, so their orientation does not bound the slide; the faces it keeps are still held to the input by `face_within`. A needle surface face (a1: |n| 1.5e-5 over 0.026) pointed far off its neighbours and called a smooth sphere a feature, pinning exactly the node whose collapse removes the needle. Used by `allowed` and by `plan_collapse`'s face check. Approximate AR>10 9,173 -> 6,642 (a1 17 -> 0, a4 21 -> 0, a5 4 -> 0); exact mode unchanged. |
| `Mesh::try_split_edge` | Mesh Generation | `src/meshgen/improve.rs` | S9's edge split, the last move of the final rounds: for a tet still bad, one of its three longest edges (not a curve edge) is split at its midpoint - every tet around it and every tagged face on it becomes two, the new node lies on the mesh's own faces and takes its per-point row from an endpoint (`point_source`); split faces inherit their document face's row (`face_origin`), and `rebuild` writes them after the document's cells. Kept only if the ring's worst AR strictly falls and its count of bad tets strictly falls. Both matrices, no status change: exact AR>10 45,028 -> 43,499 (p1 25,964 -> 24,872), approximate 3,645 -> 3,530. Cost: a few more tets below 10 deg on a12/a3/a5/a6a_r, a12 approximate on-surface -7e-5. |
| `Mesh::try_midpoint_collapse` | Mesh Generation | `src/meshgen/improve.rs` | Approximate mode, final rounds: contract a still-bad tet's shortest edge (u, v) to its midpoint - v moves there, then u collapses onto it. Requires u to carry v's surfaces and curves (and (u, v) a curve edge when v is on a curve), every tet around v positive, v's tets without u no worse than the worst of the two stars, each face v drags at most eps further from the input, and the collapse's new tets better than that worst; otherwise v is restored. Approximate AR>10 1,896 -> 1,807 (a8_r 89 -> 74, p1 692 -> 656, a9 928 -> 895); cost a3r +1, a8_r min dihedral 0.99 -> 0.62 deg. |
| `Mesh::try_curve_slide` | Mesh Generation | `src/meshgen/improve.rs` | Final rounds: slide a still-bad tet's node on a straight curve along that curve, between its two curve neighbours, to the position that most lowers its star's worst AR; the curve's shape does not change. Approximate AR>10 1,238 -> 1,035, exact 36,631 -> 36,532. |
| `improve_doc_with` / `ApproximateInputs` | Mesh Generation | `src/meshgen/improve.rs:945` | S9 with `fidelity.mode: approximate` (M-4.5b): nodes where a surface is smooth (all face normals within `sizing.feature_angle_deg`) may also collapse and slide - smoothed towards their surface neighbours and projected back onto the input - with every face they touch held within `tolerance_frac` of the diagonal of the input; sharp edges, curves and box planes stay exact. |
| `InputSurface` | Mesh Generation | `src/meshgen/improve.rs:203` | An input surface bucketed on a uniform grid (cell `max(mean edge, tolerance)`): `nearest(p, radius)` gives the closest point within a radius. |
| `effective_arranged` | Mesh Generation | `src/meshgen/effective_surface.rs` | Plan LS-2's hand-over: the S2 arrangement with its faces replaced by `G_eff` (tags copied from each face's first reference source, unused corner and point-feature nodes dropped, curves kept). Under `fidelity.strategy: feature_envelope` (experimental, accepted since this change) the pipeline builds `G_eff` after S2b at `tolerance_frac` of the diagonal and `volume_error_rel` (default 1 %) and S3-S9 mesh it, printing `[LS-2]`. a1 at 2.5e-3: 1,280 -> 454 faces, 36,830 -> 32,157 tets, deviation max 4.28e-3 against delta 4.33e-3, volume -0.66 %; a4: 1,477,063 -> 1,464,955 tets. `[V1]`/`[V2]`/`[V3]`/`[V6]`/`[V9]`/`[V10]`/`[V12]` PASS on both; `[V13]` FAIL and `[V5]` WARN, because they still judge against the input. |
| `facet_split_fan` (apex rule) / `ResolutionLimited*` | Mesh Generation | `src/meshgen/cdt.rs`, `src/pipeline/meshgen.rs` | (1) A facet-split-fan piece's apex must also leave every node the cell has already emitted off its new fan faces (`[V3]`'s 1e-9; S8's frame has diagonal 1): each piece picks its apex alone, and p1 under the feature envelope put one piece's apex on a sibling's fan face (cell 668078), a hanging node S8's repair refuses. Owner decision 2026-11-06 ("the hanging node must be fixed"): accepted at a6a_r's cost of 3.8e-6 surface on the exact path; every other matrix case identical. (2) Plan LS-5: K1 refinement requests still unmet when the loop ends - at the size floor or out of rounds - are written to the stage-11 document (`ResolutionLimitedCount`, `AdaptationRoundsExhaustedCount`, up to 16 `ResolutionLimitedPoints`) and `[V12]` reports them as `V12.resolution_limited` (a8 1,496 / 88, a9 5,804 / 0, p1 2,140 / 17). |
| `simplify` / `certify_triangle` / `EffectiveSurface` / `EffectiveOptions` | Mesh Generation | `src/meshgen/effective_surface.rs` | Plan LS-2/LS-3, first piece; not wired into the pipeline (contracts §5.1 refuses `feature_envelope`). `simplify` reduces a labelled reference soup (`G_ref`) by quadric-ordered edge collapses of free vertices only - a vertex on a crease beyond the feature angle, a label boundary, a rim, a non-manifold edge or a pinched fan is fixed - committing a collapse only when the link condition holds, no face flips, no other face is met (exact `orient3d`, conservative on touches), each closed label's signed volume stays within `volume_error_rel`, and `certify_triangle` proves both directions against the immutable reference (new faces vs the footprint; footprint vs new faces plus the collar). Deterministic queue `(cost, u, v)`; per-face reference `sources`. `certify_triangle` (numerics §6A): accept a sub-triangle when one convex target is within `delta` of all three corners (distance to a convex set is convex), reject when its centroid's lower bound exceeds `delta`, else split at the longest edge under a budget; UNKNOWN is never accepted. A free survivor `v` is tried first at the quadric optimum (`quadric_optimum`), then in place. Footprints are local: a new face keeps the reference faces whose box is within `delta` of its own, and one no box reaches goes to the nearest new face, so every reference face stays tracked. a1's sphere: 1,280 -> 798 faces at `delta` 2e-3 and -> 330 at 1e-2 (936 / 640 with whole-footprint sources), every face certified both ways afterwards (collapsing only onto existing vertices managed none at 2e-3 and 874 at 1e-2, the 1 % volume budget binding as the sphere was cut inward); a cube keeps all 12 faces. Box-pruned certificate, default budget 512 subdivisions; ~5 s for a1 at 1e-2, so not yet fit for large inputs. A neighbourhood is locked (`refused_gap`) when another wall - a face of another label, or a facing one - lies within `gap_factor` (10) x `delta` of the collapse's star by exact triangle distance, two rings excluded (plan §3.2 rule 6); a new face must also face within the feature angle of the mean normal of the reference faces it stands for, since a sliver turning a little per step passes the step-to-step flip test and the distance certificate alike (a1 at 1e-2 built nine inward faces that way, found by the gap lock firing on a single sphere). a1: 1,280 -> 798 (2e-3) / 318 (1e-2). `simplify_locked` takes extra fixed vertices (S2's curve nodes - never `corner_nodes`, which carries every point-feature node). `RUSTMSPT_EFF_DIAG` (print-only) runs it after S2b on the real reference at `fidelity.tolerance_frac`: a1 1,280 -> 968 / 424 / 316 faces at 1e-3 / 2.5e-3 / 5e-3, a4 -> 1,082 / 482 / 302, p1 15,412 -> ~10,300 (33-60 s); a2/a6a/a8 unchanged; a9 simplifies less as delta grows because the 10-delta gap lock reaches more struts. Rule 6 as built: near another wall the collapse is certified at `min(delta, separation / gap_factor)`, the separation measured by exact triangle distance, and only a wall in contact locks (`refused_gap`); `tightened_by_gap` counts the rest. a9 7,748 -> 7,268 / 7,144 / 7,164 faces at 1e-3 / 2.5e-3 / 5e-3 (a hard 10-delta lock gave 7,326 / 7,604 / 7,748, simplifying less as delta grew), intersection refusals 456 -> 29. Coplanar contact is decided with exact 2D signs. a3's remaining intersection refusals are real: a new edge between two intersection-curve nodes lying in the cube's plane but off the curve. The certificate's budget is 128 subdivisions: on p1 at 1e-3, 512 gave 5,344 faces in 296 s (certificate 212 s), 128 gives 8,048 in 40 s, 64 8,996 in 38 s; a centroid screen rejects first and both directions certify in parallel (worst answer wins, so thread-independent). Most of p1's intersection refusals are real: its pores' ~7 degree knife edges put the opposite wall of one label next to the collapse. The intersection check runs last, only on a certified candidate (it refused 8 of ~60,000 on p1 and cost the most), and the grid forgets a star's faces before they are rewritten: p1 36 -> 22 s, faces unchanged. certify_triangle also accepts on the Lipschitz bound d(c) + rho, which is what certifies a face across the shared edge of two targets. A collapse onto a locked `v` changes only `u`'s faces, and its sources and certificate targets are reference faces of its own label: widening the star to a locked curve node's faces of other labels once overwrote their sources, and a12's sphere carried the cube's tags (`[V9]` 46, `[V6]` 50, 2,739 faces off G_eff; after the fix `[V9]` PASS, `[V6]` 9 against the exact profile's 2, 212 faces off against its 169). `body_frac` (the pipeline passes `tolerance_frac`) also caps each label's bound at that share of its own bounding-box diagonal, so a body small against the domain keeps its shape: p1's ten pores, misattributed cells 1,977 -> 570, volume error 0.99 % -> 0.26 % (a1 1,280 -> 752 faces, 34,336 tets). |
| `MeshGenResources` / `cpu_max` / `FidelityStrategy` / `check_memory` / `check_tets` | Mesh Generation | `src/config/meshgen.rs`, `src/pipeline/meshgen.rs` | Plan LS-1 (contracts §5.1). `meshgen.cpu_max` runs the whole pipeline in one Rayon pool (`run_in_cpu_pool`; absent or -1 = every worker), output unchanged. `meshgen.resources` (unknown keys refused, as now under `meshgen:` itself): `max_background_cells` (preflight; ladder counts, else `ceil(E_i / (h_max_frac D))`), `max_leaf_cells` (sizing leaf budget), `max_adaptation_rounds` (K1 passes), `max_quality_passes` (S9), `max_tets` (after S8 and S9) and `memory_limit_mb` (process peak at S4/S5/S8/S9) end the run with `budget_exceeded` and deliver no mesh; `max_steiner_per_cell`, `max_plc_attempts_per_cell`, `max_certificate_subtriangles` are refused until their machinery exists (LS-3/LS-4); `fidelity.strategy: feature_envelope` is accepted as experimental since LS-2 (`effective_arranged`). ConfigHash now also covers `fidelity`, `cpu_max` and `resources`. |
| `MeshGenFidelity` / `FidelityMode` | Mesh Generation | `src/config/meshgen.rs:306` | `meshgen.fidelity: { mode: exact (default) \| approximate, tolerance_frac: 1e-3 }` - which surface the mesh is held to (D-6, the user's choice). `validate()` refuses a tolerance outside (0, 0.1). |
| `PointClassifier::merge_coplanar` / `polygons_of` | Mesh Generation | `src/meshgen/classify.rs:655` | Store the merged polygons per component (called after `restrict_to_active`); `polygons_of` returns them, or the triangles when never merged. The inside tests keep reading the triangles. |
| `PointClassifier::polygons_near` / `cut::polygon_query_box` | Mesh Generation | `src/meshgen/classify.rs` / `src/meshgen/cut.rs` | The polygons whose bounding box meets a query box, ascending by index, from a per-component bucket grid built by `merge_coplanar`; `polygon_query_box` is the corners' box inflated by the longest edge plus the trace's slack. Every S8 trace and clip site asks for these instead of the whole surface: identical output, a4's S8 122 s -> 28 s. |
| `refresh_split_interfaces` | Mesh Generation | `src/meshgen/cut.rs:6975` | After the hanging-node repair, replaces an interface face no tet carries any more by its two halves at the node now on one of its edges, side elements recomputed; the repair splits every tet around an edge, including another tagged face on it (a3: 4 `[V12]` side_elems failures). |
| `compact_unreferenced_nodes` | Mesh Generation | `src/meshgen/cut.rs:5778` | End of S8: drops every node no tet references and renumbers the rest in order (tets, interfaces, rim and curve edges, constraint arrays, `n_lattice_nodes`); a6a_r carried an S7-duplicated lattice node no cell used (plan M-2.6). |
| `write_inp` | Mesh Generation | `src/meshgen/export.rs:83` | S11: the stage-11 contract document as an Abaqus INP - C3D4 in VTU order, REGION/PARTITION ELSETs, COMPONENT NSETs from N_ID, IFACE_X_IN/OUT surfaces (X's inside and outside, from the geometric FaceTagSideElems pair and X's FaceTagOrientation), sections from `materials:` (unmapped key is an error unless `elset-only`). |
| `split_interfaces` / `SplitNodes` | Mesh Generation | `src/meshgen/export.rs:425` | `output.interface: split`: cut the selected tagged interfaces open by node-star sectoring, one copy per sector beyond the first, mapped back to the welded ids. |
| `parse_inp` | Mesh Generation | `src/meshgen/export.rs:274` | Parse the INP subset S11 writes (nodes, elements, ELSET/NSET, element surfaces, solid sections) for `[V10]`. |
| `c3d4_face_of` | Mesh Generation | `src/meshgen/export.rs:64` | The C3D4 face number (S1..S4) of a tet whose three nodes are a given face. |
| `partition_tets` | Mesh Generation | `src/meshgen/cut.rs:7694` | S10: union-find flood fill of the tets across every shared face except a sheet's, partitions numbered by their lowest tet. |
| `check_v10` | Mesh Generation | `src/meshgen/verify.rs:1823` | [V10]: the companion INP cross-checked against the contract document by identity (nodes, elements, sets, surfaces, unmapped audit), every expectation recomputed from the document. |
| `compare_report` / `CompareMode` | Mesh Generation | `src/meshgen/verify.rs:6535` | [V11]: two documents compared strict (bit-identical) or by topology (coordinates within 1e-6 diag, floats within 1 %), ConfigHash excluded; mode from the second file's DeterminismMode by default. |
| `compare_files` | Mesh Generation | `src/pipeline/mesh_verify.rs:308` | `mesh-verify --compare A B [--mode]`: load both, run [V11], print/write the report, Err on FAIL. |
| `write_final` | Mesh Generation | `src/pipeline/meshgen.rs:1530` | S11: stamp stage-11 metadata and write the delivered tets-only volume and `_contract.vtu` at the configured output path. |
| `SizingField::level_extent` | Mesh Generation | `src/meshgen/sizing.rs:1406` | Per-axis cell sides at a level: `root_size / 2^L * scale` - each axis stretched so whole cells tile the domain (plan M-6.2). |
| `remove_flat_quad_tets` | Mesh Generation | `src/meshgen/cdt.rs:3385` | Removes flat tets from a constrained tetrahedralisation before the facet check: a vertex lying on an opposite edge splits every tet around that edge (a Steiner midpoint the Delaunay kept whole), and a flat quad tet is removed by 2-2-flipping one side\'s pyramid to the other diagonal; otherwise the flat tet and its face-neighbours are re-coned from one of their vertices with the cavity boundary kept (star test, no flat tet, volume); failing all three, one of the flat tet's edges that neither the hull nor a facet uses is removed (`remove_edge`), kept only when the flat count falls. Such a tet makes a facet read covered twice. Reference case 1 interior class 124 -> 84, gated a1 94.80 -> 95.91 %, a3 +0.2 points; the edge-removal move: reference case 1 refused facets 406 -> 226, gated on-surface 94.956 -> 95.346 %, a1 95.911 -> 96.882 %. |
| `delaunay_tets` | Mesh Generation | `src/meshgen/cdt.rs:906` | Bowyer-Watson Delaunay of a cell's points in ascending key order with strict in-sphere; since plan LS-7 the tets carry face neighbours, the point is located by an orientation walk (falling back to a scan) and the cavity flooded through neighbours - the same cavity set as the list scan, so the canonical sorted output is unchanged (`the_walking_delaunay_equals_the_scanning_one`). |
| `fill_by_front` | Mesh Generation | `src/meshgen/cdt.rs:3137` | Tetrahedralises one closed piece by an advancing front with backtracking on its own vertices (and optionally one interior point): a front triangle takes a vertex on its inner side that leaves no vertex inside the new tet and whose new faces cross no front triangle, fewest-options face first; exact signs, flat tets refused, volume checked; budget counted in work (vertices x front faces). Used by the facet-split fan for pieces no apex sees (plan M-2.3): a6a bg12 L0 94.849 -> 100.000 % [V13] PASS, a8 bg12 L1 99.894 -> 100.000 % PASS, no regression on the matrix or the ladder. |
| `loop_patch` | Mesh Generation | `src/meshgen/cdt.rs:3753` | Closes the one simple loop two facet-split pieces are both open along with a fan from one of its own vertices (no degenerate, duplicate, frozen-face-coplanar or crossing triangle), given to both pieces before they would be merged as one piece cut by a fin (plan M-2.3). Matrix: a12 cont 99.913 -> 99.950 %, a9 [V6] adjacency 22 -> 21, small gains on a9/a8_r/p1/a6b_r, no regression on the matrix or the ladder.  When no fan of the loop's own vertices is clean and the loop lies within `LOOP_PLANAR_FRAC` (5 %) of its size from the neighbouring cap's plane, one point at the loop's mean projected onto that plane is fanned over the loop instead (a3 bg8 L0 cell 1122: [V6] 12 -> 6). |
| `replace_tets` | Mesh Generation | `src/meshgen/cdt.rs:1661` | The tet list after replacing the ascending indices `removed` by `added`: kept tets in order, then the added ones - the order `remove_edge` and `flip_two_three` always produced. Factored out so a search can build it only for the move it keeps (plan LS-7). |
| `remove_edge_local` | Mesh Generation | `src/meshgen/cdt.rs:1679` | `remove_edge` without the scan and the copy: given the edge's fan (ascending tet indices), returns the replacement tets or the same refusal. `improve_dihedral` and `recover_facet_interior` evaluate many removals from an index and copy the cell only for the one they keep; output byte-identical (plan LS-7). |
| `flip_two_three_local` | Mesh Generation | `src/meshgen/cdt.rs:1921` | `flip_two_three` without the scan and the copy: the three tets replacing a face's two carriers, or None where the flip is refused (plan LS-7). |
| `facet_plane` | Mesh Generation | `src/meshgen/cdt.rs:4493` | A §7.4 constraint facet's unit normal, offset and the band within which a face lies ON it: the facet's own deviation from its plane (its rim is snapped to the face traces, §6.43) plus `tol`. Used by the facet-coverage check, `regions_by_constraint` and the gated path's interface attribution; before it, a facet bent by its snap had none of its own faces counted and 90 % of A-3's "interior is not covered" refusals were this artefact. |
| `constrained_tets_with_steiner` | Mesh Generation | `src/meshgen/cdt.rs:3786` | Plan M-2.1 on the gated path: `constrained_tets`, then up to three rounds of Steiner points on the constraint - (a) the midpoint of each facet edge the tetrahedralisation lacks, unless both ends lie in one cell face plane (J1), accepted only when `intern` creates a NEW node; (b) facet-plane crossings of mesh edges inside the facet; (c) on a thin-tet or uncovered-facet refusal, a point strictly inside the cell above each flat tet lying on a cell face (co-circular face nodes), a quarter of its longest edge in; (d) on a hull-recovery refusal ("the link polygon has no valid triangulation", "neither the boundary nor the facets survive"), the same point above every current hull face not in the frozen boundary, so the flip becomes a pyramid's (owner decision D-11: gated a8 99.12 -> 99.78 %, a3 98.91 -> 99.64 %, reference case 1 95.73 -> 97.70 %, at +1-8 % tets, +28 % on a7a/a7b, and more slivers, left to M-5). On refusal the facets and the arena are restored, so the facet-split fan sees exactly what it would have without the pass. Edge class 114 -> 49 (A-3), 25 -> 2 (A-6a), 1,835 -> 1,454 (A-8). |
| `facet_split_fan` | Mesh Generation | `src/meshgen/cdt.rs:3038` | §7.4's fallback: pieces split by the caps, each filled by the kernel or fanned from a kernel apex. |
| `sorted_tri` | Mesh Generation | `src/meshgen/cdt.rs:2819` | A triangle's node ids in ascending order, an orientation-free key. |
| `fan_facet_without_slivers` | Mesh Generation | `src/meshgen/cdt.rs:2664` | Fan a facet ring from the apex that maximises its thinnest triangle. |
| `kernel_vertex_mean` | Mesh Generation | `src/meshgen/cdt.rs:2704` | Mean of a closed piece's kernel-polytope vertices, the fan's last apex candidate. |
| `manifold_components` | Mesh Generation | `src/meshgen/cdt.rs:2779` | Parts of a soup joined across edges carried exactly twice (splits a pinch). |
| `fill_non_convex` | Mesh Generation | `src/meshgen/cdt.rs:2712` | Carve a non-star piece from a box around it with the constrained kernel; Err names unrecovered edges. |
| `coplanar_cap_outline` | Mesh Generation | `src/meshgen/cdt.rs:5467` | Cap a single-plane, junction-free component by the hull of its facet vertices (their union is the cross-section). |
| `facet_within` | Mesh Generation | `src/meshgen/cdt.rs:5570` | Whether points lie on/inside a facet (its own plane band and outline). |
| `plc_attempt` | Mesh Generation | `src/meshgen/cut.rs:8525` | Mesh one gated cell by §7.2/§7.4 against its frozen boundary; a rim vertex on a cell edge adopts that edge's on-surface node (M-2.2), or any node on it when the edge lies in the facet's plane; the fan's side oracle reads the same on-surface record; a facet folded to a line is skipped with its nodes rolled back. A facet lying on a domain-box plane (the lattice hull, passed as `hull`) is not handed to the kernel: that cell face has no neighbour and its triangulation already carries the trace - a12's box-clipped cube put 13-/18-gon facets there and the hull could not be recovered (meshed cells 12,847 -> 13,141, on-surface 0.99905 -> 0.99924). Dropping facets in interior cell faces as well cost a3 a coverage sample and was not kept. |
| `hull_diag` | Mesh Generation | `src/meshgen/cut.rs:8360` | Print-only `RUSTMSPT_HULL_DIAG` census of rim vertices a declined cell interned on its own face planes. |
| `split_diag_reason` | Mesh Generation | `src/meshgen/cut.rs:8337` | Print-only `RUSTMSPT_SPLIT_DIAG`: §7.4 refusal joined with the fallback's refusal. |
| `constrained_face_triangulation` | Mesh Generation | `src/meshgen/cdt.rs:1131` | Triangulates one lattice face so every trace segment is an edge (§7.4's face half): Delaunay seeded with the face, rim points split the rim, segments recovered by flipping; a zero-area triangle (a point collinear with an edge inside the face, height under 1e-9 of its longest edge) is split with its neighbour across the long edge before returning. The result is a function of the face alone (J1). The zero-area split removed reference case 3's gated `[V9]` node. Segment recovery never flips to a triangle whose three corners lie on one edge of the face (the rim mask): a12's face whose edge lies in the cube's top plane carries 40 collinear trace points and constraint segments along it, and a convex-by-rounding flip had laid two flat triangles on that rim, leaving two hanging nodes and an unclosable cell. |
| `NodeArena::truncate` | Mesh Generation | `src/meshgen/cdt.rs:126` | Drop every node interned after the first `len` (points, keys and key index); the Steiner pass's rollback. |
| `CUT_VOLUME_TOLERANCE` / `CUT_MIN_DIHEDRAL_DEG` | Mesh Generation | `src/meshgen/cut.rs:33/36` | The guarded dry-run's 1 % volume tolerance and the §4.4 runtime 8-degree dihedral floor. |
| `NodeSide` / `Escalation` | Mesh Generation | `src/meshgen/cut.rs:43/54` | Where a parent node sits relative to the patch, and why a cell could not take §6's path. |
| `InterfaceFace` | Mesh Generation | `src/meshgen/cut.rs:107` | One tagged cut triangle with its `(inside, outside)` element pair - the reserved export contract. |
| `CutMesh` / `CutStats` / `CutOptions` | Mesh Generation | `src/meshgen/cut.rs` | S8's nodes, tets, records, interface and escalation list; its diagnostics; its tolerances. |
| `snk_split_quad` / `snk_diagonal_is_02` | Mesh Generation | `src/meshgen/cut.rs` | Rule SNK (§4.1): a quad's diagonal is the one incident to its smallest-`NodeKey` vertex. |
| `prism_tets` / `prism_tets_with_diagonals` | Mesh Generation | `src/meshgen/cut.rs` | The frozen six-pattern prism table (§4.3); `None` only for the two cyclic sets Theorem T2 makes unreachable. |
| `FaceCutState` / `face_split` | Mesh Generation | `src/meshgen/cut.rs` | The §5.2 kirigami face-split table including `split_R`; `None` for a dangling-cut state. |
| `CellCut` / `cut_tet` | Mesh Generation | `src/meshgen/cut.rs` | The §6 single-patch tet case table - the pieces, their sides, and the interface triangles. |
| `orient_positively` / `guarded_dry_run` | Mesh Generation | `src/meshgen/cut.rs` | The canonical orientation fix, and §6's guarded dry-run (ARB-15). |
| `cut_lattice` / `cut_to_doc` | Mesh Generation | `src/meshgen/cut.rs` | S8: cut every crossed cell, derive the interface index, escalate the rest; encode `s08_cut`. |
| `FaceMesh` / `face_mesh` / `loop_fan` / `face_centroid` | Mesh Generation | `src/meshgen/junction.rs` | How an escalated cell's face is triangulated - the frozen table where it applies, a face-centroid fan where it does not. |
| `FannedCell` / `fan_cell` / `cell_centroid` / `TET_FACES` | Mesh Generation | `src/meshgen/junction.rs` | The conforming centroid fan that re-meshes an escalated cell (G6-0's adopted fallback). |
| `Stage` | Mesh Tooling | `src/meshgen/snapshot.rs:22` | The frozen stage enumeration (0..=11); also the snapshot index. |
| `Stage::from_path` | Mesh Tooling | `src/meshgen/snapshot.rs:102` | Parse the stage from a snapshot filename's sNN token. |
| `should_emit` | Mesh Tooling | `src/meshgen/snapshot.rs:120` | Whether a stage is emitted under none/key/all. |
| `snapshot_path` | Mesh Tooling | `src/meshgen/snapshot.rs:147` | <stem>.debug/<stem>_sNN_<name>.vtu path (Quality carries _r<N>). |
| `SnapshotMeta` | Mesh Tooling | `src/meshgen/snapshot.rs:195` | Bundled stamping inputs for stamp_metadata/emit_snapshot. |
| `stamp_metadata` | Mesh Tooling | `src/meshgen/snapshot.rs:232` | Stamp the full §2.4 metadata block onto a snapshot document. |
| `emit_snapshot` | Mesh Tooling | `src/meshgen/snapshot.rs:295` | Stamp metadata, then write the pair R4 defines: the delivered tets-only volume under the plain name and the mixed-cell contract document beside it. Returns the delivered path. |
| `warn_if_large` | Mesh Tooling | `src/meshgen/snapshot.rs:348` | Size WARN: snapshots=all + >5 M tets estimate. |
| `VerifyOptions` | Mesh Tooling | `src/meshgen/verify.rs:769` | Out-of-document verifier inputs: expected_stage, delivered (strict domain box), surfaces. |
| `verify_with_options` | Mesh Tooling | `src/meshgen/verify.rs:809` | Verify with stage context; s00-s03 skip volume-only [V7]/[V8]/[V13]. |
| `BoundaryFace` | Mesh Tooling | `src/meshgen/verify.rs:4135` | One material-boundary face as [V13] measures it: area, local edge length, mean/max distance and signed offset. |
| `FidelityAcc` | Mesh Tooling | `src/meshgen/verify.rs:4167` | [V13]'s area-weighted per-component accumulator. |
| `absorb` | Mesh Tooling | `src/meshgen/verify.rs:4184` | Fold one boundary face into a [V13] accumulator. |
| `check_v13` | Mesh Tooling | `src/meshgen/verify.rs:4238` | [V13] interface fidelity: the material boundary read off the volume, measured against the input surface (the plan's P3). |
| `GpuClipPlane` | Mesh Tooling | `src/gpu/scene_render.rs:53` | Optional half-space clip for the GPU scene preview (smooth cut). |
| `GpuSceneOptions` | Mesh Tooling | `src/gpu/scene_render.rs:60` | GPU-only toggles: clip plane, overlay segments, markers. |
| `GpuScenePipeline` | Mesh Tooling | `src/gpu/scene_render.rs:85` | Offscreen GPU scene preview: coloured TriangleList + LineList overlay with clip-plane discard. |
| `GpuScenePipeline::render` | Mesh Tooling | `src/gpu/scene_render.rs:355` | Render one scene from one camera as an opaque preview. |
| `GpuScenePipeline::render_views` | Mesh Tooling | `src/gpu/scene_render.rs:383` | Batch views: one geometry upload reused across every camera. |

**Total: 422 documented rows** (functions, methods, structs, enums, constants, and grouped closely-related APIs) across the reference tree.

## Notes on counts

- Test-only functions are intentionally excluded; this index covers production code.
- Grouped rows keep tightly coupled APIs such as DD arithmetic and arrangement record types together.
- Same-named helpers in different modules are independent definitions, not duplicates.

## Reference documents

| Document | Covers |
|---|---|
| [core-and-compute.md](core-and-compute.md) | entry points, core types, compute policy |
| [config.md](config.md) | YAML config structs and deserialization helpers |
| [geometry-core.md](geometry-core.md) | core geometry, spatial grid, STL rendering |
| [geometry-volume-collision.md](geometry-volume-collision.md) | volume, collision, forging |
| [geometry-analysis.md](geometry-analysis.md) | metrics and S2 |
| [gpu.md](gpu.md) | feature-gated GPU paths |
| [io.md](io.md) | STL/TIFF/RAW I/O |
| [mesh-render-and-vtu.md](mesh-render-and-vtu.md) | contract VTU and volume-mesh rendering |
| [mesh-verify.md](mesh-verify.md) | verifier catalog and reports |
| [meshgen.md](meshgen.md) | mesh config plus S0/S1/G2-1..G2-3 |
| Pipeline reference pages | pipeline implementations by topic |

## See also

- [Algorithm docs](../algorithms/) — conceptual explanations of S2 correlation, simulated annealing, FFD forging, packing target distribution, PCA volume alignment, spatial-grid collision, and mesh clipping/volume fraction.
- [Example docs](../examples/) — per-pipeline walkthroughs with real captured output.
- [AGENTS.md](../../../AGENTS.md) — the `AI-FUNC-SUMMARY` comment convention these docs are built from, and the requirement to keep both in sync.
| `BandPair` | Mesh Generation | `src/meshgen/thin.rs:73` | One matched wall-vertex pair, carrying its rim node once collapsed (SPEC §8.1 Invariant B1). |
| `BandTemplate` | Mesh Generation | `src/meshgen/thin.rs:104` | Which row of the frozen §8.2 band table a cell took, plus its `regime` cell-array code. |
| `BandFailure` | Mesh Generation | `src/meshgen/thin.rs:140` | Why a band cell could not be meshed by its table row. |
| `BandCellMesh` | Mesh Generation | `src/meshgen/thin.rs:157` | One meshed band cell: tets, template, ladder rung, quality and volume error. |
| `snk_cell_diagonals` | Mesh Generation | `src/meshgen/thin.rs:200` | Rule SNK's diagonal choice on each of a band cell's three pair-edge quads. |
| `band_cell_boundary` | Mesh Generation | `src/meshgen/thin.rs:242` | The closed boundary triangulation of a band cell - the construction every template is derived from. |
| `enclosed_volume` | Mesh Generation | `src/meshgen/thin.rs:274` | Volume enclosed by a closed, consistently oriented triangulation (the band dry-run's target). |
| `band_cell_table` | Mesh Generation | `src/meshgen/thin.rs:304` | The frozen SPEC §8.2 band table, indexed by the number of collapsed pairs. |
| `mesh_band_cell` | Mesh Generation | `src/meshgen/thin.rs:424` | Mesh one band cell by the table under given diagonals, with orientation, dihedral and volume checks. |
| `steiner_band_cell` | Mesh Generation | `src/meshgen/thin.rs:470` | The §4.4 ladder's last rung: the cell's own boundary coned to a Steiner apex. |
| `band_cell_centroid` | Mesh Generation | `src/meshgen/thin.rs:809` | The Steiner point the band fallback cones to - the cell's centroid. |
| `mesh_band_layer` | Mesh Generation | `src/meshgen/thin.rs:968` | Mesh a whole band layer: the table, then the pairwise-negotiated flip, then Steiner, then regional demotion. |
| `predict_band_quality` | Mesh Generation | `src/meshgen/thin.rs:581` | Predict a band's element quality before meshing, from the SPEC §8.2 nominal cell. |
| `band_ladder` | Mesh Generation | `src/meshgen/thin.rs:750` | The PLAN §10.11 five-rung FEM-aware ladder for one thin region. |
| `ThinOptions` | Mesh Generation | `src/meshgen/thin.rs:659` | S8b's tunables: the dihedral and AR gates, the FEM profile, the altitude floor and the demotion share. |
| `MeshGenThin` | Mesh Tooling | `src/config/meshgen.rs:157` | The `meshgen.thin` config block: band gates, altitude floor, demotion share, volumetric-fallback policy. |
| `Slab` | Mesh Generation | `src/meshgen/thin.rs:1154` | Which slab of a band cell a boundary triangle belongs to: near side, gap, far side. |
| `BandDecline` | Mesh Generation | `src/meshgen/thin.rs:1326` | Why a cell is not a sandwich the doubly-cut rule covers; counted and reported per run. |
| `BandCellPlan` | Mesh Generation | `src/meshgen/thin.rs:1318` | A sandwiched cell split: the three closed slabs plus the gap slab's three matched pairs. |
| `band_face_split` | Mesh Generation | `src/meshgen/thin.rs:1189` | The doubly-cut face-split rule: a face carrying two cut nodes per crossed edge, into corner / strip / remainder. |
| `close_open_surface` | Mesh Generation | `src/meshgen/thin.rs:1253` | Close an open oriented triangulation by triangulating the cycle its unmatched directed edges form. |
| `split_band_cell` | Mesh Generation | `src/meshgen/thin.rs:1357` | Split a sandwiched cell into three closed slabs and report the gap slab's matched pairs. |
| `ThinContext` / `ThinRegime` | Mesh Generation | `src/meshgen/thin.rs` | The S3->S8b bridge: thin region per arranged face, effective regime, pair-class code, `t_sheet`, and whether `collapse_sheets` is on. |
| `thin_context` | Mesh Generation | `src/meshgen/gapfield.rs:3128` | Reduce S3's thin regions to per-arranged-face lookups, mapping **both** walls of each region. |
| `pair_class_code` | Mesh Generation | `src/meshgen/gapfield.rs:3189` | The `ThinRegionPairClass` code (SPEC contracts §2.3) of a `PairClass`. |
| `FACE_TAG_INTERFACE` / `FACE_TAG_SHEET` / `FACE_TAG_BOX_CAP` | Mesh Generation | `src/meshgen/cut.rs` | The `FaceTagKind` values S8 writes; the cut had been hard-coding `0`. |
| `face_is_single_patch` | Mesh Generation | `src/meshgen/cut.rs:6747` | Whether the components cutting a face describe one surface (identical per-edge cut maps), so §5.2's table applies. |
| `collapsed_sheet_rim` | Mesh Generation | `src/meshgen/cut.rs:6765` | The rim curve of a collapsed sheet - boundary edges whose endpoints both lie where the collapsed region ends. |
| `CURVE_KIND_RIM` | Mesh Generation | `src/meshgen/cut.rs:120` | The `CurveKind` value of a rim (SPEC contracts §2.3). |
| `nodes_on_rim` | Mesh Generation | `src/meshgen/cut.rs:6720` | Mesh nodes within tolerance of an arranged rim curve - where an open sheet is allowed to end. |
| `expected_volume` | Mesh Generation | `src/meshgen/verify.rs:3733` | The volume a component is entitled to once higher-priority bodies take their share, by stratified sampling. |
| `TriIndex::contains` | Mesh Generation | `src/meshgen/verify.rs:3690` | Whether a point is inside a triangle soup, by generalized winding number - ray parity is undefined on a self-intersecting surface. |
| `connected_shells` | Mesh Generation | `src/meshgen/verify.rs:3844` | Partition a triangle soup into shells that share vertex positions, so each part of a union can be bounded on its own. |
| `sampled_volume` | Mesh Generation | `src/meshgen/verify.rs:3800` | Union-correct volume estimate: sample each shell's own bounds and charge each sample to the first shell containing it. |
| `ChildTets` | Mesh Generation | `src/meshgen/cut.rs:1004` | The children one cell's §6 table row produces; eight is the largest row (case D). |
| `volume_only` | I/O | `src/io/vtu.rs:785` | The **delivered** tets-only document derived from a mixed-cell one: per-cell arrays sliced, `GlobalPointId` into the shared numbering, `Counts` restated so the derived file does not misdescribe itself. |
| `ArrayData::select_tuples` | I/O | `src/io/vtu.rs:741` | A new array holding only the tuples whose index passes a keep mask. |
| `contract_path` | Mesh Generation | `src/meshgen/snapshot.rs:333` | The auxiliary mixed-cell document's path beside a delivered volume: `<stem>_contract.vtu`. |
| `polygon_soup_centroid` | Mesh Generation | `src/meshgen/cut.rs:960` | Centroid of a closed triangle soup - the apex a slab's fan cones to. |
| `KEY_ORDER_REFINEMENT` | Mesh Generation | `src/meshgen/cut.rs:68` | How much finer than the weld grid S8's ordering key is (SPEC §1.2 Rule K-O). |
| `REGIME_NORMAL` | Mesh Generation | `src/meshgen/cut.rs:65` | The `regime` cell-array code of an ordinary element. |

| `PointClassifier` | `src/meshgen/classify.rs:502` | The per-solid geometry S6 classifies against, shared with S8 so a piece can be sampled at a point the lattice has no vertex at (SPEC §7.5). |
| `classify_lattice_with` | `src/meshgen/classify.rs:721` | `classify_lattice` against a caller-built `PointClassifier`, so the projection grids are built once. |
| `seed_record` | `src/meshgen/cut.rs:5613` | Settle an escalated piece's ownership by an interior sample instead of inheriting the parent's unresolved record. |
| `curve_sources` | `src/meshgen/sizing.rs:724` | Refine along every locked curve so a cell straddles at most one; the proximity criterion the two chord rules cannot express. |
| `curve_coverage` | `src/meshgen/snap.rs:714` | How many locked curve segments a chain of mesh edges actually covers; the measurement behind `[SNAP-CURVE]`. |
| `split_soup_by_surface` | `src/meshgen/junction.rs:347` | Partition an escalated cell's boundary soup by one surface and report **every** cap it leaves (SPEC §7.6); a triangle whose corners are all on the surface is classified by the caller's centroid oracle. |
| `open_boundary_loops` | `src/meshgen/junction.rs:188` | Chain a soup's once-used edges into one cycle per hole, or refuse a pinched or branching one. Undirected, because the soup has no agreed winding. |
| `split_soup_components` | `src/meshgen/junction.rs:280` | Split a triangle soup into its edge-connected pieces, ordered by lowest node - two walls leave the outside in two disjoint parts. |
| `curve_pierce_points` | `src/meshgen/cut.rs:9330` | Gate G6-0: per lattice face, the point where a locked curve pierces it, keyed by the face's own corners. |
| `curve_mesh_edges` | `src/meshgen/cut.rs:9408` | Per locked curve, the mesh edges lying along it - both endpoints and the midpoint on the curve; one cell per edge. |
| `nodes_on_curve` | `src/meshgen/cut.rs:9482` | Gate G6-0: the mesh nodes that already lie on a locked curve - the case a strictly-interior piercing test reports nothing for. |
| `fan_from_walk_node` | `src/meshgen/cut.rs:9532` | Triangulate a face's boundary walk as a fan from one of the walk's own nodes; None when any triangle is degenerate. |
| `segment_pierces_triangle` | `src/meshgen/cut.rs:9568` | Where a segment crosses a triangle's interior, strictly - boundary touches and in-plane segments excluded. |
| `curve_segments` | `src/pipeline/meshgen.rs:1444` | Gate G6-0's input: every locked curve of the arrangement as polyline segments. |
| `locked_curves` | `src/pipeline/meshgen.rs:1468` | The same curves kept whole - kind, component set, radial patch count and polyline - for the VTU curve table and `[V9]`. |
| `soup_volume` | `src/meshgen/cut.rs:9675` | The volume a closed polygon soup encloses, exactly for any shape: orient it by a breadth-first walk, then sum signed. |
| `fan_is_sound` | `src/meshgen/cut.rs:9647` | Whether every triangle of a soup makes a non-degenerate tet with the soup's own centroid - the exact question `orient_positively`'s drop asks. |
| `cell_fan_is_conforming` | `src/meshgen/cut.rs:9756` | Whether the tets §7.6's pieces would fan to are conforming among themselves - `[V3]`'s two tests asked of one cell before it commits. |
| `fan_is_simple` | `src/meshgen/cut.rs:9611` | Whether a polygon's fan covers it once: every triangle non-degenerate and all wound the same way. |
| `fan_cap` | `src/meshgen/cut.rs:9210` | Fan a cap polygon from whichever of its own vertices triangulates it cleanly; None when no vertex does. |
| `fan_swallows_vertex` | `src/meshgen/cut.rs:9290` | Whether any fan edge runs through a polygon vertex that is not one of that triangle's own. |
| `split_escalated_cell` | `src/meshgen/cut.rs:8345` | Apply §7.6 per crossing component, guarded by the hole topology and a fan-volume check; falls back to the total fan. |
| `crossed_face` | `src/meshgen/cut.rs:6505` | Describe a face patches cross - one chord per two cut nodes, two nested chords where one component leaves four, and the meeting point where two chords interleave. |
| `ACTIVE_FACE_PROBE` | `src/meshgen/classify.rs:60` | How far off a face to probe when asking whether it is buried inside its own self-intersecting component. |
| `crossed_face_mesh` | `src/meshgen/junction.rs:560` | Triangulate such a face with both chords as edges: four sectors when they cross, three polygons when they do not. |
| `chord_meeting_point` | `src/meshgen/junction.rs:479` | Where two chords of one face meet - the point the S2 intersection curve pierces it. |
| `fan_polygon` | `src/meshgen/junction.rs:526` | Fan one convex sub-polygon of a face from its lowest-key vertex. |
| `fan_volume` | `src/meshgen/cut.rs:9857` | The volume a closed polygon soup encloses, summed unsigned over an interior cone point. |
| `declare_contact_components` | `src/meshgen/cut.rs:7110` | Declare every mesh face lying on a coincident arranged patch for ALL the components that patch belongs to. |
| `point_on_triangle` | `src/meshgen/cut.rs:7073` | Whether a point lies within `eps` of a triangle (plane distance plus barycentric containment). |
| `contact_patches` | `src/pipeline/meshgen.rs:1519` | S2's multi-tagged arranged faces as triangles paired with their component set - the only route the arrangement's coincidence takes into S8. |
| `DEFAULT_MAX_WIREFRAME_EDGES` | `src/geometry/render_scene.rs:121` | Default ceiling on emitted wireframe segments; past it the frame is stride-thinned, never cut short. |

| `PreparedMeshQuery` | Geometry Analysis | `src/geometry/mesh_query.rs:20` | Immutable cached CPU parity query. |
| `PreparedMeshQuery::new` | Geometry Analysis | `src/geometry/mesh_query.rs:29` | Prepare bbox and triangle BVH. |
| `PreparedMeshQuery::bbox` | Geometry Analysis | `src/geometry/mesh_query.rs:68` | Return cached whole-mesh bbox. |
| `PreparedMeshQuery::contains_point` | Geometry Analysis | `src/geometry/mesh_query.rs:73` | Query parity with reusable hit scratch. |
| `MeshQueryScratch` | Geometry Analysis | `src/geometry/mesh_query.rs:7` | Reusable hits and triangle-test counter. |
| `build_nodes` | Geometry Analysis | `src/geometry/mesh_query.rs:144` | Build median BVH with preorder escape links. |
| `ray_reaches_box` | Geometry Analysis | `src/geometry/mesh_query.rs:195` | Conservative positive-ray slab test. |
| `VoxelS2` | Geometry Analysis | `src/geometry/s2.rs:1371` | Owned reusable occupancy grid. |
| `VoxelS2::new` | Geometry Analysis | `src/geometry/s2.rs:1475` | Prepare CPU occupancy once. |
| `VoxelS2::calculate` | Geometry Analysis | `src/geometry/s2.rs:1498` | Compute exact or voxel MC on shared grid. |
| `calculate_s2_mesh_mc_seeded` | Geometry Analysis | `src/geometry/s2.rs:1274` | Reproducible sample-block mesh MC. |
| `try_calculate_s2_gpu_exact` | Geometry Analysis | `src/geometry/s2.rs:1616` | Fallible GPU exact with checked dimensions. |

| `SpatialGrid::remove` | Geometry Core | `src/geometry/spatial.rs:84` | Remove all item cell references. |
| `SpatialGrid::update` | Geometry Core | `src/geometry/spatial.rs:97` | Replace one item membership. |
| `SpatialQueryScratch` | Geometry Core | `src/geometry/spatial.rs:5` | Retained neighbors and membership storage. |
| `SpatialGrid::query_into` | Geometry Core | `src/geometry/spatial.rs:136` | Fill reusable query scratch. |

| `PackCollider` | Pipeline Packing | `src/pipeline/pack.rs:59` | Cached collider bbox and shape. |
| `PackCollider::new` | Pipeline Packing | `src/pipeline/pack.rs:66` | Prepare collision shape once. |
| `PackCollider::blocks` | Pipeline Packing | `src/pipeline/pack.rs:74` | Cached overlap or clearance predicate; updates PackQueryStats counters. |
| `bbox_may_block` | Pipeline Packing | `src/pipeline/pack.rs:105` | The exact predicate's own bbox rejection, on optional boxes. |
| `periodic_image_shifts` | Pipeline Packing | `src/pipeline/pack.rs:116` | Periodic shifts and shifted bboxes in `generate_periodic_ghosts` order. |
| `PackImage` | Pipeline Packing | `src/pipeline/pack.rs:150` | Accepted particle or `(particle_id, shift)` image with a lazily built collider. |
| `PackScene` | Pipeline Packing | `src/pipeline/pack.rs:157` | Image store, incremental grid, bbox-less list and ghost-build counter. |
| `PackScene::new` | Pipeline Packing | `src/pipeline/pack.rs:166` | Empty store with the domain/8 grid. |
| `PackScene::build_ghost` | Pipeline Packing | `src/pipeline/pack.rs:177` | Translate one image and prepare it (counted). |
| `PackScene::collider` | Pipeline Packing | `src/pipeline/pack.rs:185` | Thread-safe lazy image collider. |
| `PackScene::reachable` | Pipeline Packing | `src/pipeline/pack.rs:194` | Images whose bbox can block a query at the gap; counts queries in PackQueryStats. |
| `PackScene::blocks_any` | Pipeline Packing | `src/pipeline/pack.rs:221` | Serial/parallel any() over reachable images. |
| `PackScene::candidate_images` | Pipeline Packing | `src/pipeline/pack.rs:246` | Full legacy feasibility with lazy candidate and accepted images. |
| `PackScene::insert` | Pipeline Packing | `src/pipeline/pack.rs:278` | Record an accepted particle and its image descriptors. |
| `PackScene::image_stats` | Pipeline Packing | `src/pipeline/pack.rs:302` | Stored images, instantiated ghosts, ghost builds. |
| `PackPipeline::run_in_pool` | Pipeline Packing | `src/pipeline/pack.rs:444` | Packing work under configured pool. |

| `MeasurePipeline::run_in_pool` | Pipeline Core | `src/pipeline/measure.rs:83` | Method-specific measurement in configured pool. |

| `configured_mode` | Core & Compute | `src/compute/policy.rs:138` | Resolve strict environment override. |
| `resolve_execution` | Core & Compute | `src/compute/policy.rs:158` | Resolve method support, workload budget and fallback. |

| `GridPlan` | GPU | `src/gpu/runtime.rs:170` | Checked two-dimensional grid dispatch. |
| `grid_plan` | GPU | `src/gpu/runtime.rs:177` | Validate product, buffer and dispatch limits. |
| `GpuVoxelPipeline::voxelize_limited` | GPU | `src/gpu/voxel.rs:357` | Fallible voxel execution with bounded dispatch. |

| `particle_at_prepared` | Pipeline Placement | `src/pipeline/placement_labels.rs:326` | First particle in ordered cached candidates. |
| `LABEL_SLAB_VOXELS` | Pipeline Placement | `src/pipeline/placement_labels.rs:46` | Target voxels per label slab (4,194,304). |
| `label_dims` | Pipeline Placement | `src/pipeline/placement_labels.rs:111` | Label grid dimensions with overflow check. |
| `LabelQuery` | Pipeline Placement | `src/pipeline/placement_labels.rs:124` | Prepared particle queries, bbox grid and void shared by all slabs. |
| `LabelQuery::new` | Pipeline Placement | `src/pipeline/placement_labels.rs:136` | Prepare the per-run query context once. |
| `LabelQuery::centre` | Pipeline Placement | `src/pipeline/placement_labels.rs:170` | Voxel-centre world position. |
| `LabelQuery::fill_slab` | Pipeline Placement | `src/pipeline/placement_labels.rs:184` | Classify one z-slab into phase/id buffers. |
| `write_label_stacks` | Pipeline Placement | `src/pipeline/placement_labels.rs:257` | Stream both label TIFF stacks slab by slab. |

| `map_vertices` | Geometry Core | `src/geometry/mesh_ops.rs:251` | Serial or parallel independent vertex mapping. |

| `forge_owned` | Geometry Volume/Collision | `src/geometry/forging.rs:68` | Ownership-consuming FFD and ROI transform. |

| `load_stl_from_reader` | I/O | `src/io/stl.rs:229` | Forward-reader STL: streamed ASCII lines and bounded binary records. |
| `AsciiStlBuilder` | I/O | `src/io/stl.rs:81` | Incremental ASCII STL state: vertices, faces, pending vertices, dedup map. |
| `AsciiStlBuilder::push_line` | I/O | `src/io/stl.rs:90` | Consume one raw line with the legacy lossy/trim/vertex rules. |
| `parse_ascii_stream_or_binary` | I/O | `src/io/stl.rs:112` | Line-streamed ASCII STL with binary fallback on the retained bytes. |
| `TiffPageEncoder` | I/O | `src/io/volume.rs:656` | Incremental multi-page TIFF encoder over a borrowed seekable writer. |
| `TiffPageEncoder::new` | I/O | `src/io/volume.rs:666` | Write the TIFF header and fix page size/type. |
| `TiffPageEncoder::write_slices` | I/O | `src/io/volume.rs:694` | Append whole z-slices as consecutive pages. |
| `load_stl_hashed` | I/O | `src/io/stl.rs:242` | Single-pass STL parsing and raw digest. |
| `parse_binary_reader` | I/O | `src/io/stl.rs:157` | Read binary triangle records with incremental deduplication. |
| `read_stl_record` | I/O | `src/io/stl.rs:191` | Read complete record or report truncation. |
| `HashingReader` | I/O | `src/io/hash.rs:50` | Incremental digest over delivered bytes. |
| `HashingReader::new` | I/O | `src/io/hash.rs:58` | Wrap forward reader for hashing. |
| `HashingReader::finish` | I/O | `src/io/hash.rs:67` | Return digest and consumed byte count. |

| `stl_paths` | I/O | `src/io/stl.rs:267` | List STL paths in existing directory order. |

| `merge_prepared_particles` | Pipeline Optimize | `src/pipeline/optimize.rs:123` | Merge geometry and assign stable particle vertex ranges. |

| `FftWorkspace` | Geometry Analysis | `src/geometry/s2.rs:790` | Reusable FFT plans and complex arrays. |
| `FftWorkspace::new` | Geometry Analysis | `src/geometry/s2.rs:804` | Construct dimension-specific FFT workspace. |
| `FftWorkspace::array_bytes` | Geometry Analysis | `src/geometry/s2.rs:819` | Report retained complex-array capacities. |
| `with_fft_correlation` | Geometry Analysis | `src/geometry/s2.rs:965` | Evaluate occupancy FFT with bounded cache retention. |

| `FFT_RETAIN_BYTES` | Geometry Analysis | `src/geometry/s2.rs:508` | Maximum retained FFT array bytes per calling thread. |
| `smooth_fft_length` | Geometry Analysis | `src/geometry/s2.rs:519` | Smallest 2,3,5-smooth length >= a minimum. |
| `padded_fft_dims` | Geometry Analysis | `src/geometry/s2.rs:556` | Per-axis smooth padding >= 2N-1. |
| `ExactCpuMethod` | Geometry Analysis | `src/geometry/s2.rs:566` | CPU exact kernel selector (Fft/Direct). |
| `ExactCpuPlan` | Geometry Analysis | `src/geometry/s2.rs:573` | Modeled cost, working sets and chosen CPU exact kernel. |
| `ExactCpuPlan::selected_bytes` | Geometry Analysis | `src/geometry/s2.rs:588` | Working set of the selected kernel. |
| `ExactCpuPlan::fits_budget` | Geometry Analysis | `src/geometry/s2.rs:596` | Whether the selected kernel fits the budget. |
| `ExactCpuPlan::describe` | Geometry Analysis | `src/geometry/s2.rs:601` | One-line observable plan description. |
| `exact_shell_work` | Geometry Analysis | `src/geometry/s2.rs:623` | In-domain offsets, exact direct pair work, largest shell. |
| `fft_working_set_bytes` | Geometry Analysis | `src/geometry/s2.rs:695` | Checked FFT peak-byte estimate. |
| `direct_working_set_bytes` | Geometry Analysis | `src/geometry/s2.rs:717` | Checked direct peak-byte estimate. |
| `plan_exact_cpu` | Geometry Analysis | `src/geometry/s2.rs:733` | Cost-model/budget choice between FFT and direct. |
| `cached_exact_plan` | Geometry Analysis | `src/geometry/s2.rs:773` | Reuse and log the exact plan once per key. |
| `offset_in_domain` | Geometry Analysis | `src/geometry/s2.rs:1028` | Whether a shift leaves a valid voxel pair. |
| `direct_pair_counts` | Geometry Analysis | `src/geometry/s2.rs:1125` | Integer (hits, valid) for one shift via z runs. |
| `OccupancyBits` | Geometry Analysis | `src/geometry/s2.rs:1035` | Occupancy packed one bit per voxel along z. |
| `shifted_and_count` | Geometry Analysis | `src/geometry/s2.rs:1065` | Shifted AND + popcount pair count over one packed row. |
| `direct_pair_counts_bits` | Geometry Analysis | `src/geometry/s2.rs:1092` | Integer (hits, valid) for one shift on packed rows. |
| `finish_exact_curve` | Geometry Analysis | `src/geometry/s2.rs:1157` | Assemble, interpolate and pin S2(0). |
| `VoxelS2::calculate_exact_with` | Geometry Analysis | `src/geometry/s2.rs:1482` | Exact S2 with a forced CPU kernel. |
| `DEFAULT_CPU_EXACT_BUDGET_BYTES` | Geometry Analysis | `src/geometry/s2.rs:512` | Default CPU exact working-set budget (768 MiB). |
| `NS_PER_FFT_UNIT` | Geometry Analysis | `src/geometry/s2.rs:513` | Calibrated FFT cost per P*log2(P) unit (ns). |
| `FFT_PARALLEL_EFFICIENCY` | Geometry Analysis | `src/geometry/s2.rs:514` | Modeled FFT parallel efficiency. |
| `NS_PER_DIRECT_PAIR` | Geometry Analysis | `src/geometry/s2.rs:515` | Calibrated direct cost per visited pair (ns). |
| `DIRECT_PARALLEL_EFFICIENCY` | Geometry Analysis | `src/geometry/s2.rs:516` | Modeled direct parallel efficiency. |

| `GpuShellS2Pipeline::resize_batch_buffers` | `src/gpu/s2_shell.rs:320` | Shell batch buffer capacity management; occupancy retained. |

| `GpuShellS2Pipeline::release_batch_capacity` | `src/gpu/s2_shell.rs:357` | Shell batch buffer capacity management; occupancy retained. |

| `MeshRenderPipeline::with_worker_pool` | `src/pipeline/mesh_render.rs:201` | Execute scene preparation, rendering and fallback within the worker budget. |

| `MeshRenderPipeline::run_in_pool` | `src/pipeline/mesh_render.rs:226` | Execute scene preparation, rendering and fallback within the worker budget. |

| `SceneRenderMemory::plan` | `src/compute/render_memory.rs:20` | Checked scene preview workset, budget and buffer planning without allocation. |
| `scene_strip_rows` | `src/compute/render_memory.rs:114` | Tallest horizontal strip whose scene preview working set fits an optional MiB budget (exact boundary by binary search); whole image when it fits, error when one row cannot. |

| `SceneRenderMemory::check_budget` | `src/compute/render_memory.rs:77` | Checked scene preview workset, budget and buffer planning without allocation. |

| `SceneRenderMemory::check_buffers` | `src/compute/render_memory.rs:93` | Checked scene preview workset, budget and buffer planning without allocation. |

| `mc_evaluation_peak` | `src/compute/mc_memory.rs:21` | Check logical MC peak including retained capacity and pending uploads. |
| `mc_evaluation_peak_batched` | `src/compute/mc_memory.rs:35` | `src/compute/mc_memory.rs` | `mc_evaluation_peak` with the radius batch (radii per dispatch) as a parameter. |
| `mc_largest_batch` | `src/compute/mc_memory.rs:97` | `src/compute/mc_memory.rs` | Largest radius batch (1..=128) whose MC peak fits the MiB limit; errors only when one radius per dispatch does not fit. |

| `check_mc_budget` | `src/compute/mc_memory.rs:131` | Check logical MC peak including retained capacity and pending uploads. |

| `GpuS2Pipeline::check_evaluation_budget` | `src/gpu/s2.rs:451` | Check logical MC peak including retained capacity and pending uploads. |
| `GpuS2Pipeline::set_memory_limit_mb` | `src/gpu/s2.rs:446` | `src/gpu/s2.rs` | Store the logical budget that uncertain-list regrowth must respect. |
| `mc_regrowth_peak` | `src/gpu/s2.rs:275` | `src/compute/mc_memory.rs` | Retained peak plus a regrown uncertain list and its staging. |
| `GpuVoxelPipeline::set_regrowth_headroom` | `src/gpu/s2.rs:275` | `src/gpu/voxel.rs` | Bytes a voxel uncertain-list regrowth may add beyond the planned list. |

| `exchange_best_snapshot` | `src/pipeline/optimize.rs:54` | Exchange immutable best Arc snapshots; release retired payload outside the lock. |

| `cpu_render_tile_pixels` | `src/geometry/render.rs:381` | Bounded CPU pixel-task scheduling with an explicit row reference. |

| `render_mesh_cpu_with_tiles` | `src/geometry/render.rs:392` | Bounded CPU pixel-task scheduling with an explicit row reference. |

| `GpuS2Pipeline::new_with_shader` | `src/gpu/s2.rs:241` | GPU MC partial-count execution and fixed-seed reference validation. |

| `GpuS2Pipeline::calculate_s2_gpu_counts` | `src/gpu/s2.rs:672` | GPU MC partial-count execution and fixed-seed reference validation. |

| Function | Source | Contract |
|---|---|---|
| `GpuShellS2Pipeline::new_with_shader` | `src/gpu/s2_shell.rs:82` | Private constructor taking shader source; returns initialized resources or a GPU error. Production uses the analytic shader; tests can use the frozen enumerated-count fixture. |

| Function | Source | Contract |
|---|---|---|
| `GpuShellS2Pipeline::ensure_reduction` | `src/gpu/s2_shell.rs:263` | Lazily fetch the cached tile reducer and grow its final buffers under the caller error scope; returns compile errors. |

| Function | Source | Contract |
|---|---|---|
| `offset_has_overlap` | `src/gpu/s2_shell.rs:61` | Check all unsigned displacement magnitudes against grid dimensions without signed overflow. |

| Function | Source | Contract |
|---|---|---|
| `GpuShellS2Pipeline::with_device` | `src/gpu/s2_shell.rs:87` | Build production shell resources on a held `Arc<SharedGpuDevice>`; no new device. |
| `GpuShellS2Pipeline::build_on_device` | `src/gpu/s2_shell.rs:100` | Compile shell resources on supplied handles with balanced GPU error scopes. |
| `GpuShellS2Pipeline::compute_s2_shell_resident` | `src/gpu/s2_shell.rs:410` | Read a same-device occupancy buffer directly; caller serializes producer and consumer. |
| `GpuShellS2Pipeline::compute_shell_input` | `src/gpu/s2_shell.rs:459` | Shared execution for host-uploaded or resident occupancy with identical offset semantics. |
| `GpuVoxelPipeline::shared_device` | `src/gpu/voxel.rs:103` | Share the process device handle for sequential stages; no device creation. |
| `GpuVoxelPipeline::occupancy_buffer` | `src/gpu/voxel.rs:98` | Clone completed occupancy storage handle; producer must not overwrite while consumed. |

| Function | Source | Contract |
|---|---|---|
| `GpuVoxelPipeline::voxelize_count` | `src/gpu/voxel.rs:296` | Voxelize and return only the occupied-cell count; retain the device field. |
| `GpuVoxelPipeline::ensure_counter` | `src/gpu/voxel.rs:315` | Lazily fetch the cached integer counter and allocate the four-byte output under caller error scope; returns compile errors. |
| `GpuVoxelPipeline::voxelize_impl` | `src/gpu/voxel.rs:374` | Checked common voxel execution with full-grid or count-only readback. |

| Function | Source | Contract |
|---|---|---|
| `GpuShellS2Pipeline::compute_s2_shell_resident_stream` | `src/gpu/s2_shell.rs:435` | Consume ordered offsets lazily in bounded batches on a resident grid; preserve per-offset ratios. |

| Function | Source | Contract |
|---|---|---|
| `shell_offset_iter` | `src/geometry/s2.rs:364` | Lazy ordered shell enumeration with constant cursor storage; GPU exact streaming, both CPU exact kernels, and tests. |

| Symbol | Source | Contract |
|---|---|---|
| `ExactMemoryPlan` | `src/compute/exact_memory.rs:20` | Fresh resident exact logical GPU peak and budget-selected partial batch. |
| `ExactMemoryPlan::new` | `src/compute/exact_memory.rs:28` | Checked resource arithmetic and batch selection; may still require check_budget for infeasible minima. |
| `ExactMemoryPlan::check_budget` | `src/compute/exact_memory.rs:71` | Enforce configured MiB cap before initialization. |

| Function | Source | Contract |
|---|---|---|
| `IslandVolumes::new` | `src/pipeline/optimize_volume.rs:12` | Build ordered connected-component contributions for a population. |
| `IslandVolumes::contributions` | `src/pipeline/optimize_volume.rs:20` | Clip connected components using the existing geometric volume definition. |
| `IslandVolumes::replace` | `src/pipeline/optimize_volume.rs:33` | Update one particle and return prior entries for rollback. |
| `IslandVolumes::restore` | `src/pipeline/optimize_volume.rs:41` | Restore entries after rejection. |
| `IslandVolumes::fraction` | `src/pipeline/optimize_volume.rs:46` | Sum cached scalars in merged component order, then clamp. |
| `OptimizeS2::voxel_coverage` | `src/pipeline/optimize_execution.rs:319` | Build island-local incremental coverage for voxel methods at the resolved pitch; None for mesh MC. |
| `OptimizeS2::evaluate_voxel_grid` | `src/pipeline/optimize_execution.rs:326` | Evaluate the fixed voxel S2 definition on a maintained grid; error for mesh MC. |
| `INCREMENTAL_VOXEL_OCCUPANCY` | `src/pipeline/optimize_execution.rs:140` | Enables incremental voxel occupancy in SA (on; exact by construction). |
| `island_s2` | `src/pipeline/optimize.rs:105` | Evaluate an SA stage from coverage when present, else merged mesh with optional cached VF. |
| `COVERAGE_REFRESH_INTERVAL` | `src/pipeline/optimize.rs:78` | Candidate evaluations between full coverage rebuilds (64). |
| `OptimizeS2::evaluate_with_vf` | `src/pipeline/optimize_execution.rs:262` | Evaluate mesh MC with optional validated VF; reject geometric cache for voxel methods. |
| `calculate_s2_mesh_mc_seeded_with_vf` | `src/geometry/s2.rs:1279` | Preserve fixed-seed mesh MC samples while using caller-provided VF. |

| Function | Source | Contract |
|---|---|---|
| `consume_frames` | `src/pipeline/mesh_render.rs:25` | Ordered bounded PNG writer; joins before fallback, preserves output errors; sequential for one worker/view. |
| `render_and_write_overlapped` | `src/pipeline/mesh_render.rs:73` | Ordered CPU render/PNG overlap via rayon::join; at most one frame writing; write error stops further views. |
| `collect_opaque_hits` | `src/geometry/scene_render.rs:97` | Nearest-distance bounded coincidence group preserving Face priority and overlay depth. |
| `consume_file_batches` | `src/io/volume.rs:205` | Decode at most two files in the current pool; consume/validate in source order and stop subsequent batches on errors. |
| `write_tiff_pages` | `src/io/volume.rs:710` | Borrowed sequential TIFF encoding with explicit final flush and propagated output errors. |
| `for_each_boundary_value` | `src/pipeline/crop.rs:313` | Visit boundary voxels once in z-major order for specialized background counters. |

| `StageTimer` | Pipeline Core | `src/pipeline/timing.rs:3` | Per-pipeline total and stage clocks. |
| `StageTimer::start` | Pipeline Core | `src/pipeline/timing.rs:11` | Start both clocks. |
| `StageTimer::restart` | Pipeline Core | `src/pipeline/timing.rs:17` | Reset stage clock silently. |
| `StageTimer::stage` | Pipeline Core | `src/pipeline/timing.rs:22` | Print stage seconds and restart. |
| `StageTimer::report` | Pipeline Core | `src/pipeline/timing.rs:30` | Print an accumulated stage duration. |
| `StageTimer::total` | Pipeline Core | `src/pipeline/timing.rs:35` | Print seconds since start. |
| `StageTimer::report_resources` | Pipeline Core | `src/pipeline/timing.rs:42` | Print workers and peak RSS. |
| `format_stage_line` | Pipeline Core | `src/pipeline/timing.rs:49` | Shared `[Timing]` stage line format. |
| `report_workers` | Pipeline Core | `src/pipeline/timing.rs:54` | Print current Rayon worker count. |
| `report_peak_rss` | Pipeline Core | `src/pipeline/timing.rs:59` | Print VmHWM bytes or unavailable. |
| `peak_rss_bytes` | Pipeline Core | `src/pipeline/timing.rs:67` | Read VmHWM, None when unavailable. |
| `parse_vm_hwm` | Pipeline Core | `src/pipeline/timing.rs:73` | Parse a VmHWM kB line. |
| `GridStats` | Geometry Core | `src/geometry/spatial.rs:11` | Bucket occupancy summary. |
| `GridStats::summary_line` | Geometry Core | `src/geometry/spatial.rs:22` | Format a `[GridStats]` line. |
| `SpatialGrid::stats` | Geometry Core | `src/geometry/spatial.rs:181` | One-pass occupancy statistics. |
| `map_vertices_centroid` | Geometry Core | `src/geometry/mesh_ops.rs:265` | Vertex map with bit-identical post-map centroid. |
| `split_mesh_into_granules_reference` | Geometry Core | `src/geometry/mesh_ops.rs:136` | Test-only former granule split oracle. |
| `PackQueryStats` | Pipeline Packing | `src/pipeline/pack.rs:32` | Relaxed atomic collision counters. |
| `PackQueryStats::summary_line` | Pipeline Packing | `src/pipeline/pack.rs:44` | Format pack query counters. |
| `run_cli` | CLI | `src/main.rs:207` | Parse CLI arguments and run the selected pipeline; `main` releases shared GPU devices afterwards. |
| `sample_counts` (s2_monte_carlo.wgsl) | GPU | `src/gpu/shaders/s2_monte_carlo.wgsl` | Evaluate one global logical sample id for a batch-local radius slot. |


### Placement interruption additions

See [control contracts](pipeline-placement.md#control-function-contracts).

- `SignalGuard::install` — cooperative interruption/progress; source `src/pipeline/placement_control.rs` (EngineState adapter in `placement.rs`).
- `request_stop` — cooperative interruption/progress; source `src/pipeline/placement_control.rs` (EngineState adapter in `placement.rs`).
- `SignalGuard::drop` — cooperative interruption/progress; source `src/pipeline/placement_control.rs` (EngineState adapter in `placement.rs`).
- `PlacementControl::new` — cooperative interruption/progress; source `src/pipeline/placement_control.rs` (EngineState adapter in `placement.rs`).
- `PlacementControl::poll` — cooperative interruption/progress; source `src/pipeline/placement_control.rs` (EngineState adapter in `placement.rs`).
- `PlacementControl::publish` — cooperative interruption/progress; source `src/pipeline/placement_control.rs` (EngineState adapter in `placement.rs`).
- `EngineState::poll_control` — cooperative interruption/progress; source `src/pipeline/placement_control.rs` (EngineState adapter in `placement.rs`).

`run_placement`, `decide_stop`, `finish_report`, `place_resumable`, and `try_place_one` preserve accepted outputs on interruption, as documented in pipeline-placement.md.


### Aggregate placement

See [pipeline-aggregates.md](pipeline-aggregates.md) for contracts of Member,
Template, Proxy, xyz, envelope, fcc_sites, settle_one, build_template,
world_proxy, proxy_check, export_template, plan_templates, and run in
`src/pipeline/placement_aggregates.rs`. `AggregateSpec::default` and
`PlacementParams::validate` are in config/placement.rs; `SizeSource::quantile`
and `sample` are in pipeline/placement_sizes.rs. Empty-plan EngineState::new,
run_placement_in_pool dispatch and PlacementControl phase labels are documented there.

`PreparedMember`, `prepare_member`, `members_clear` and `refine_meshes` in pipeline/placement_aggregates.rs perform deterministic real-mesh refinement; see pipeline-aggregates.md.

Aggregate target search: `SearchStats`, `compose_rotation`, `container_volume`,
`compression_cost`, `recenter`, `compact_to_target` in
`src/pipeline/placement_aggregates.rs`; `deserialize_aggregate_variants` in
`src/config/placement.rs`. See [pipeline-aggregates.md](pipeline-aggregates.md).

New aggregate tests in `tests/placement_aggregate_tests.rs`:
`target_search_rotates_rearranges_and_preserves_real_geometry`,
`target_search_reports_success_budget_and_invalid_controls`,
`automatic_templates_and_mixed_fallback_place_smaller_blocks`,
`shipped_configuration_templates_expose_supported_modes`,
`stop_during_target_search_preserves_valid_best_template`.
Contracts: [pipeline-aggregates.md](pipeline-aggregates.md#additional-regression-contracts).

## Placement resumability and bounded geometry

See [pipeline-placement-state.md](pipeline-placement-state.md) for the complete index of `Store`, `Snapshot`, `IndividualCursor`, `AggregateCursor`, `GeometryCache`, `GeometryHandle`, `place_resumable`, `write_particles_stl` and `particle_at_tile`.


| `placement_initial::load` | `src/pipeline/placement_initial.rs` | Validate and retain an inherited assembly for real-geometry filling. |
| `exact_fallback_check` | `src/pipeline/placement_aggregates.rs` | Refine mixed fallback proposals against real particle geometry. |

## Optional free-space placement

`FreeSpaceSpec`, `free_space::Index::{new, score, propose, feedback, inserted, begin_draw, rebuild, summary}` and `checkpoint::import_remaining_plan` are indexed in [pipeline-placement-state.md](pipeline-placement-state.md#free-space-guidance-contracts).

## Contact-growth construction

| Item | Source | Contract |
|---|---|---|
| `Growth` | `src/pipeline/placement_aggregate_contact.rs` | Serializable pending plan, committed/best members and insertion/relaxation cursors; the posed-body cache is not serialized and is rebuilt on resume. |
| `Body` / `Bodies` | `src/pipeline/placement_aggregate_bodies.rs` | Per-member query mesh/hierarchy in its own scaled frame plus convex-hull vertices, principal axes and volume, keyed by shell and exact scale; built once, never per pose. |
| `Bodies::ensure` / `pose` | `src/pipeline/placement_aggregate_bodies.rs` | Build missing bodies; pose a member as an isometry without copying or transforming geometry. |
| `Bodies::envelope` | `src/pipeline/placement_aggregate_bodies.rs` | Sphere/cube envelope from hull vertices; equal to the all-vertex envelope (both norms are convex). |
| `principal_axes` | `src/pipeline/placement_aggregate_bodies.rs` | Vertex-covariance eigenvectors, longest extent first. |
| `distance_capped` | `src/pipeline/placement_aggregate_bodies.rs` | min(exact triangle-pair surface distance, cap) by simultaneous branch-and-bound hierarchy traversal through the relative isometry; bounding-ball rejection first. Nesting is not tested (motions start separated and move conservatively). |
| `clearance_capped` | `src/pipeline/placement_aggregate_bodies.rs` | Smallest capped distance to a set of posed obstacles, tightening the cap as it goes. |
| `directions` | `src/pipeline/placement_aggregate_contact.rs` | Return deterministic spherical directions without RNG or thread dependence. |
| `orientation` | `src/pipeline/placement_aggregate_contact.rs` | Start orientation per approach: legacy fixed rotations, or (`contact_orientation: principal`) minor/major principal axis along the approach with deterministic spins. |
| `advance` | `src/pipeline/placement_aggregate_contact.rs` | Conservative advancement of a translation/rotation: each step moves less than the current exact clearance surplus, one capped distance query per step (cap <= half the bounding radius keeps pruning tight); returns last feasible pose on contact, step limit or cancellation. |
| `settle` | `src/pipeline/placement_aggregate_contact.rs` | Optional roll toward the centre (lift, tangential slide, fall); accepts only strictly closer feasible poses. |
| `insertion_search` | `src/pipeline/placement_aggregate_contact.rs` | Straight approaches over directions x orientations evaluated in parallel, stable ranking, optional settling of the best `contact_settle_candidates`; always returns a feasible pose. |
| `parallel` | `src/pipeline/placement_aggregate_contact.rs` | Run independent motion jobs on the Rayon pool with cancellation-only worker controls; results keep job order, so output is thread-count independent. |
| `centre_envelope` | `src/pipeline/placement_aggregate_contact.rs` | Bounding-box centring then deterministic pattern search over hull vertices; rigidly translate all members only when the envelope shrinks. |
| `score` | `src/pipeline/placement_aggregate_contact.rs` | Whole-template envelope and squared-centre secondary cost, no mutation. |
| `better` | `src/pipeline/placement_aggregate_contact.rs` | Lexicographic acceptance of envelope then centre cost. |
| `Growth::new` | `src/pipeline/placement_aggregate_contact.rs` | Fix quantile sizes/source assignments and initialize serializable construction state. |
| `Growth::step` | `src/pipeline/placement_aggregate_contact.rs` | Commit one insertion or relaxation transaction (the six relaxation transactions of a member run in parallel from the same arrangement); reserve future insertion budget; rollback unfinished unit on stop; accumulates profiling counters. |
| `Growth::target_reached` | `src/pipeline/placement_aggregate_contact.rs` | Compare best-member material volume to the real enclosing proxy volume. |
| `Growth::snapshot` | `src/pipeline/placement_aggregate_contact.rs` | Independently validate every pair with the world-frame exact predicates and export committed members with honest target/stop status. |
| `run_growth_batch` | `src/pipeline/placement_aggregates.rs` | Advance up to `threads` consecutive contact-growth templates of one stage concurrently; heartbeat thread keeps progress fresh; stop latches into the run control. |
| `commit_template` | `src/pipeline/placement_aggregates.rs` | Append a completed template, export it and advance the variant/stage cursor. |
| `contact::tests::setup` | `src/pipeline/placement_aggregate_contact.rs` | Build a closed-mesh motion/serialization fixture. |
| `contact_advance_stops_before_obstacle_even_when_endpoint_is_clear` | `src/pipeline/placement_aggregate_contact.rs` | Pin first-contact stopping, surface gap and separating-motion escape. |
| `posed_distance_matches_world_frame_distance` | `src/pipeline/placement_aggregate_contact.rs` | Posed capped distance equals the world-frame exact distance for rotated/scaled members, respects the cap; hull envelope equals all-vertex envelope. |
| `contact_growth_serialized_member_boundary_resumes_exactly` | `src/pipeline/placement_aggregate_contact.rs` | Require identical final transforms/counters (wall time excluded) after serialized intermediate state. |
| `contact_growth_geometry_density_and_determinism` | `tests/placement_aggregate_tests.rs` | Check exported clearances/transforms, density improvement and thread determinism. |
| `contact_growth_controls_and_exhaustion` | `tests/placement_aggregate_tests.rs` | Reject invalid controls and preserve all members at zero search budget. |

Additional regressions: `contact_rotation_cannot_tunnel_with_clear_endpoints` checks swept bar rotation, and `contact_growth_cli_stop_resume_matches_uninterrupted` checks saved in-template state plus binary-identical resumed geometry.

## State map

From [pipeline-state-map.md](pipeline-state-map.md).

| Item | Module | Source | Summary |
|---|---|---|---|
| `NpyArray` | State map | `src/transfer/npy.rs:42` | One `.npy` array: shape, stored dtype, raw little-endian payload. |
| `NpyArray::to_f64` | State map | `src/transfer/npy.rs:60` | Elements as f64 (f4 widened exactly); an integer array is refused. |
| `NpyArray::to_index` | State map | `src/transfer/npy.rs:83` | Elements as u32 indices; a float array, a negative value or one above `u32::MAX` is refused. |
| `read_npy` | State map | `src/transfer/npy.rs:128` | Read a version 1/2/3 `.npy` (C order; `<f8 <f4 <i8 <i4 <u4 <u8`). |
| `write_npy_f64` | State map | `src/transfer/npy.rs:213` | Write an f64 array as `.npy` v1.0. |
| `write_npy_i64` | State map | `src/transfer/npy.rs:227` | Write an i64 array as `.npy` v1.0. |
| `BARYCENTRIC_TOLERANCE` | State map | `src/transfer/locate.rs:5` | `1e-12`: how far outside a tet a barycentric coordinate may sit and still count (simHelper's value). |
| `BOX_RELATIVE_PAD` | State map | `src/transfer/locate.rs:6` | `1e-9`: each tet box's padding, as a fraction of its largest extent. |
| `LEAF_SIZE` | State map | `src/transfer/locate.rs:7` | `4`: most tets per hierarchy leaf. |
| `DISTANCE_TIE` | State map | `src/transfer/locate.rs:8` | `1e-12`: fallback distances within this fraction of the nearest tie; the lowest index wins (simHelper's value). |
| `TetMesh` | State map | `src/transfer/locate.rs:11` | Source tets with corners, centroid, inverse edge matrix and invertibility. |
| `TetMesh::new` | State map | `src/transfer/locate.rs:25` | Gather corners and precompute centroids and inverses; refuses ragged arrays and missing points. |
| `TetMesh::contains` | State map | `src/transfer/locate.rs:99` | Barycentric containment within the tolerance; a singular tet contains nothing. |
| `TetMesh::centroid_distance2` | State map | `src/transfer/locate.rs:118` | Squared distance to a tet's centroid (rule 1's tie-break). |
| `TetMesh::distance` | State map | `src/transfer/locate.rs:128` | Exact point-to-tet distance, simHelper's formula. |
| `TetBvh` | State map | `src/transfer/locate.rs:199` | Static hierarchy over padded tet boxes, laid out so the GPU walks the same arrays. |
| `TetBvh::build` | State map | `src/transfer/locate.rs:216` | Deterministic median-split build. |
| `TetBvh::containing` | State map | `src/transfer/locate.rs:288` | Rule 1: the containing tet with the nearest centroid. |
| `TetBvh::nearest` | State map | `src/transfer/locate.rs:317` | Rule 2: the lowest-index tet within the tie band of the nearest distance, inside the bound. |
| `LocateCounts` | State map | `src/transfer/locate.rs:407` | Points, contained, fallback, unlocated, GPU overflow. |
| `Located` | State map | `src/transfer/locate.rs:416` | Donors (`-1` none), distances (`NaN` none), counts. |
| `locate_cpu` | State map | `src/transfer/locate.rs:439` | Every point on the CPU, in parallel over the current pool. |
| `locate_from_candidates` | State map | `src/transfer/locate.rs:454` | Finish from GPU candidate slots; identical to `locate_cpu`. |
| `GpuTetCandidatePipeline` | State map | `src/gpu/tet_candidates.rs:38` | The compiled candidate kernel on the shared device. |
| `GpuTetCandidatePipeline::new` | State map | `src/gpu/tet_candidates.rs:52` | Compile or reuse the kernel. |
| `GpuTetCandidatePipeline::adapter` | State map | `src/gpu/tet_candidates.rs:120` | Adapter name and backend, for the report. |
| `GpuTetCandidatePipeline::candidates` | State map | `src/gpu/tet_candidates.rs:130` | Per-point leaf slots whose outward-rounded box holds the point, batched to device limits. |
| `StateMapParams` | State map | `src/config/state_map.rs:11` | The `state_map` YAML block. |
| `StateMapConfig` | State map | `src/config/state_map.rs:30` | The document: `state_map` plus optional `acceleration`. |
| `METHOD_VERSION` | State map | `src/pipeline/state_map.rs:10` | `state-map-locate-v2` (v2: the fallback tie band), written in every report. |
| `StateMapPipeline` | State map | `src/pipeline/state_map.rs:12` | The subcommand's pipeline. |
| `StateMapPipeline::run` | State map | `src/pipeline/state_map.rs:32` | Read, build, locate, write donors/distances/report. |

## Closest point

From [pipeline-closest.md](pipeline-closest.md).

| Item | Module | Source | Summary |
|---|---|---|---|
| `DISTANCE_TIE` | Closest point | `src/geometry/closest.rs:4` | `1e-12`: distances within this fraction of the least tie; the lowest primitive index wins. |
| `Kind` | Closest point | `src/geometry/closest.rs:10` | `Triangles` or `Segments`. |
| `Kind::corners` | Closest point | `src/geometry/closest.rs:17` | Corners per primitive: 3 or 2. |
| `Primitives` | Closest point | `src/geometry/closest.rs:26` | Vertices and corner indices; a segment stored as `[a, b, b]`. |
| `Primitives::new` | Closest point | `src/geometry/closest.rs:39` | Check and pack the arrays; refuses ragged arrays, non-finite vertices, indices out of range. |
| `Primitives::len` / `is_empty` | Closest point | `src/geometry/closest.rs:64` | Primitive count. |
| `Primitives::corner_points` | Closest point | `src/geometry/closest.rs:74` | A primitive's corner coordinates. |
| `Primitives::closest` | Closest point | `src/geometry/closest.rs:80` | Closest point of one primitive and its exact distance. |
| `closest_on_segment` | Closest point | `src/geometry/closest.rs:125` | Clamped projection onto a segment. |
| `closest_on_triangle` | Closest point | `src/geometry/closest.rs:141` | Voronoi-region closest point on a triangle; a triangle with no area gives its nearest edge. |
| `PrimBvh` | Closest point | `src/geometry/closest.rs:208` | Static hierarchy over exact primitive boxes, laid out so the GPU walks the same arrays. |
| `PrimBvh::build` | Closest point | `src/geometry/closest.rs:225` | Deterministic median-split build. |
| `PrimBvh::nearest` | Closest point | `src/geometry/closest.rs:335` | The rule for one point, from an optional seed. |
| `Nearest` | Closest point | `src/geometry/closest.rs:362` | Primitive (`-1` none), closest point, distance per query. |
| `nearest_all` | Closest point | `src/geometry/closest.rs:374` | Every query in parallel over the current pool, from optional seeds. |
| `GpuClosestSeedPipeline` | Closest point | `src/gpu/closest_candidates.rs:8` | The compiled seed kernel on the shared device. |
| `GpuClosestSeedPipeline::new` | Closest point | `src/gpu/closest_candidates.rs:22` | Compile or reuse the kernel. |
| `GpuClosestSeedPipeline::adapter` | Closest point | `src/gpu/closest_candidates.rs:90` | Adapter name and backend, for the report. |
| `GpuClosestSeedPipeline::seeds` | Closest point | `src/gpu/closest_candidates.rs:100` | Per-point nearest primitive in `f32`, batched to device limits. |
| `ClosestParams` | Closest point | `src/config/closest.rs:11` | The `closest` YAML block. |
| `ClosestConfig` | Closest point | `src/config/closest.rs:25` | The document: `closest` plus optional `acceleration`. |
| `METHOD_VERSION` | Closest point | `src/pipeline/closest.rs:10` | `closest-point-v1`, written in every report. |
| `ClosestPipeline` | Closest point | `src/pipeline/closest.rs:12` | The subcommand's pipeline. |
| `ClosestPipeline::run` | Closest point | `src/pipeline/closest.rs:32` | Read, build, seed, search, write primitive/closest/distance/report. |

## Tet repair

From [pipeline-tet-repair.md](pipeline-tet-repair.md).

| Item | Module | Source | Summary |
|---|---|---|---|
| `FLAT` | Tet repair | `src/geometry/tet_repair.rs:7` | `1e-30`: a cell with no more volume has an infinite ratio. |
| `RepairParams` | Tet repair | `src/geometry/tet_repair.rs:13` | limit, sweeps, wall_tol, padding, joint_tol, seed, min_dihedral, min_height, region, rings, no_worse, collapse, collapse_tol. |
| `Collapse` | Tet repair | `src/geometry/tet_repair.rs` | An edge collapsed: node removed, node kept, on a surface or not, where, worst score before and after. |
| `Split` | Tet repair | `src/geometry/tet_repair.rs` | An edge split: its two nodes, the node added, its length and the length wanted there. |
| `Flip` | Tet repair | `src/geometry/tet_repair.rs:24` | A flip taken: kind, where, worst ratio before and after. |
| `Moved` | Tet repair | `src/geometry/tet_repair.rs:32` | A node moved: node, along a wall or a layer, distance, excess before (`None`: inverted) and after, joint pass or not. |
| `ToPadding` | Tet repair | `src/geometry/tet_repair.rs:43` | A flat cell given to the padding. |
| `RepairReport` | Tet repair | `src/geometry/tet_repair.rs:51` | Bad before, to padding, flips, moves, inverted and over the limit after, worst ratio after. |
| `Repaired` | Tet repair | `src/geometry/tet_repair.rs:62` | Points, live cells, densities, report. |
| `aspect_ratio` | Tet repair | `src/geometry/tet_repair.rs:95` | YAFEQ's ratio and the signed volume of one cell. |
| `min_dihedral` | Tet repair | `src/geometry/tet_repair.rs` | The smallest dihedral angle of one cell, degrees. |
| `min_height` | Tet repair | `src/geometry/tet_repair.rs` | The smallest height of one cell (3 V over its largest face). |
| `cell_score` | Tet repair | `src/geometry/tet_repair.rs` | The score: aspect ratio, raised under a dihedral or height threshold. |
| `nelder_mead` | Tet repair | `src/geometry/tet_repair.rs:136` | scipy's non-adaptive Nelder-Mead. |
| `repair` | Tet repair | `src/geometry/tet_repair.rs:692` | The whole rule: padding, flips and moves, the joint pass. |
| `TetRepairParams` | Tet repair | `src/config/tet_repair.rs:33` | The `tet_repair` YAML block. |
| `TetRepairConfig` | Tet repair | `src/config/tet_repair.rs:210` | The document. |
| `METHOD_VERSION` | Tet repair | `src/pipeline/tet_repair.rs:9` | `tet-repair-v3`, written in every report. |
| `TetRepairPipeline` | Tet repair | `src/pipeline/tet_repair.rs:11` | The subcommand's pipeline. |
| `TetRepairPipeline::run` | Tet repair | `src/pipeline/tet_repair.rs:22` | Read, repair, write the mesh and the report. |

From [geometry-tet-smooth.md](geometry-tet-smooth.md).

| Item | Module | Source | Summary |
|---|---|---|---|
| `SmoothRepairParams` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:19` | Parameters of the smooth-first repair (remesh_lab RepairParams); carries no behaviour. |
| `SmoothRepairParams::new` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:43` | Default parameters for the given thresholds (rings 2, cycles 4, the prototype's defaults). |
| `SmoothRepaired` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:69` | Repaired mesh, kept / removed rows, node moves, patch of every new and removed cell, and the report; carries no behaviour. |
| `pts` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:84` | Corner positions of a cell. |
| `Uf` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:89` | Union-find over indices; carries the parent array. |
| `Uf::find` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:92` | Root of a, with path compression. |
| `Uf::union` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:106` | Join the sets of a and b (lower root wins). |
| `clusters` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:116` | Connected components (shared nodes) of the seed cells, largest first. |
| `node_cells` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:141` | CSR of the cells at every node. |
| `grow` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:163` | Cells within `rings` node rings of the given cells, sorted. |
| `merge_overlapping` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:195` | Grow every cluster by rings and merge clusters whose patches share a cell, largest first. |
| `lex_key` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:229` | The six worst scores, descending, rounded to 1e-9 (the lexicographic acceptance key). |
| `lex_lt` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:237` | Lexicographic a < b of two keys (shorter wins on a tie). |
| `eval_ids` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:250` | Cells in the stars of the nodes of the given cells, and those nodes, both sorted. |
| `maxf` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:261` | Largest value (-inf for none). |
| `fix_cell` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:271` | Try the operations touching a cell and apply the best (remesh_lab repair._fix_cell). |
| `size_field` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:338` | Target edge length per node: mean edge length outside the seed cells, the nearest outside node's value inside. |
| `coarsen` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:425` | Coarsening pass of the Merge cleanup (remesh_lab coarsen.coarsen). |
| `targeted` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:515` | Exact-surrogate smoothing of the cells round the still-bad cells (two node rings). |
| `feature_faces` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:531` | Feature faces at a node among its cells: other-node pairs and surface index per face (-1 when not a listed surface). |
| `bounded_lsq` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:560` | Bounded least squares min |M d + b|^2 with lo <= d <= hi by cyclic coordinate descent. |
| `volume_fix` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:593` | Restore every domain's volume with one normal offset per feature surface (remesh_lab repair._volume_fix). |
| `repair_smooth` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:696` | The smooth-first local repair of a tet mesh (port of the remesh_lab prototype). |
| `P4` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:3` | Four corner positions of a tet; carries no behaviour. |
| `sub` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:11` | a - b. |
| `add` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:16` | a + b. |
| `scale` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:21` | a times s. |
| `dot` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:26` | Dot product. |
| `cross` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:31` | Cross product. |
| `norm` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:36` | Euclidean length. |
| `volume` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:42` | Signed tet volume (positive for the FACES orientation). |
| `Exact` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:48` | YAFEQ aspect ratio, smallest dihedral angle (deg), smallest height and signed volume of one cell; carries no behaviour. |
| `Limits` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:57` | Bad-cell thresholds: aspect-ratio limit, smallest dihedral (deg), smallest height (length); carries no behaviour. |
| `face_normals` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:65` | Twice-area normals of the four faces in FACES order (outward for a positive tet). |
| `exact` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:78` | Exact criteria of one cell, as remesh_lab quality.exact. |
| `score` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:125` | Exact score max(ar/limit, min_dihedral/dmin, min_height/h), inf for a non-positive cell (<= 1 is good). |
| `cell_score` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:135` | Exact score of a cell from its corners. |
| `is_bad` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:141` | Whether a cell breaks a threshold or is not positive (remesh_lab bad_mask). |
| `smooth_score` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:151` | Smooth surrogate of the exact score (p-norms of the three ratios, C^1 where V > 0), as remesh_lab quality_fast. |
| `powi_sq` | Tet smooth repair | `src/geometry/tet_smooth/energy.rs:6` | x to an integer power. |
| `mr_energy` | Tet smooth repair | `src/geometry/tet_smooth/energy.rs:16` | Mean-ratio + smooth-height energy of one cell and its analytic gradient (remesh_lab energy.mr_energy). |
| `untangle_energy` | Tet smooth repair | `src/geometry/tet_smooth/energy.rs:96` | Untangling energy max(0, V_ref - V)^2 / V_ref^2 and its gradient. |
| `gradients_match_finite_differences` | Tet smooth repair | `src/geometry/tet_smooth/energy.rs:118` | Test: both energies' gradients match central differences. |
| `faces_of` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:13` | Every face once as a sorted node triple with its owner cells. |
| `DomainSurfaces` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:34` | Feature faces (interfaces first, then walls), their surface index, the sorted domain pairs, owners and the count of faces held by three or more cells; carries no behaviour. |
| `domain_surfaces` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:48` | Feature surfaces from cell domains (remesh_lab features.domain_surfaces). |
| `node_pairs_of` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:88` | Per node the sorted feature-surface indices it lies on. |
| `node_classes` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:110` | Node classes FREE / SLIDE / FIXED and the slide surface per node. |
| `FeatureLines` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:183` | Feature-line segments, their line ids, interior line node ids, neighbours and segment degree per node; carries no behaviour. |
| `feature_lines` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:197` | Feature lines: edges of feature faces shared by two or more surfaces (remesh_lab features.feature_lines). |
| `ProjSet` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:244` | Closest-point set over fixed triangles or segments (the original surfaces / lines) with area-weighted node normals; carries the BVH. |
| `ProjSet::triangles` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:252` | Build a closest-point set over triangles and their unit area-weighted node normals. |
| `ProjSet::segments` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:272` | Build a closest-point set over segments. |
| `ProjSet::project` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:281` | Exact closest point on the set and its distance. |
| `compact` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:291` | Compact vertex list and corner indices for the referenced nodes. |
| `oriented_pair_normals` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:306` | Area-weighted node normals of one feature surface, from the lower domain into the higher (walls: outward), not normalised. |
| `Plan` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:8` | A local operation: removed cells, new cells, their domains and the per-domain volume change (empty when exact); carries no behaviour. |
| `OpKind` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:17` | Kinds of local operation; carries no behaviour. |
| `OpKind::name` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:28` | Operation name as the prototype reports it. |
| `Jr` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:41` | Journal entry of a patch edit (cell added / removed with its nodes); carries no behaviour. |
| `Patch` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:47` | Mutable patch of cells with node stars, a journal for undo, frozen / movable / removable node masks and the surface tolerance; carries the topology state. |
| `pts` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:64` | Corner positions of a cell. |
| `sorted4` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:69` | Cell nodes sorted. |
| `Patch::new` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:82` | Patch over the given rows. |
| `Patch::add` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:113` | Add a cell (optionally journaled). |
| `Patch::unstar` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:128` | Remove a cell id from its nodes' stars. |
| `Patch::remove` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:138` | Remove a live cell (journaled). |
| `Patch::mark` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:146` | Current journal length (an undo mark). |
| `Patch::undo` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:151` | Undo journal entries back to a mark. |
| `Patch::commit` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:170` | Drop the journal after an accepted operation. |
| `Patch::alive` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:175` | Ids of live cells. |
| `Patch::cell` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:181` | Nodes of a live cell (panics on a dead one). |
| `Patch::cells_array` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:186` | Nodes of the given live cells. |
| `Patch::cells_of_edge` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:191` | Live cells holding an edge. |
| `Patch::cells_of_face` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:197` | Live cells holding a face. |
| `Patch::neighbours` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:203` | Sorted nodes sharing a cell with v. |
| `Patch::scores` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:218` | Exact scores of the given cells. |
| `Patch::valid_new` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:223` | Whether new cells are positive, not duplicated (among themselves or with surviving cells) and leave no face with three owners. |
| `Patch::conserves` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:255` | Whether the new cells keep the removed cells' signed volume to 1e-9 relative. |
| `Patch::node_pairs` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:262` | Feature surfaces round a non-frozen node with the faces containing it, in first-seen order. |
| `Patch::dv_of` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:299` | Per-domain volume change of replacing removed cells by new ones. |
| `Patch::plan_collapse` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:316` | Plan collapsing node r onto k (k stays), as remesh_lab Patch.plan_collapse. |
| `Patch::plan_flip23` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:407` | Plan a 2-3 flip through a face shared by two cells of one domain. |
| `Patch::ring` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:437` | Ordered ring of nodes round edge (r, k) when its cells form a closed ring of one domain. |
| `Patch::plan_flip32` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:489` | Plan a 3-2 flip round an edge of three cells. |
| `Patch::plan_flip44` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:514` | Plan a 4-4 flip round an edge of four cells (diagonal 0 or 1). |
| `Patch::fan_cells` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:544` | Two fans of tets (tri, a) and (tri, b) over the min-max-score triangulation of a polygon. |
| `Patch::plan_edge_remove` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:578` | Plan the removal of an interior edge with a closed ring of five or more cells of one domain. |
| `Patch::plan_surface_swap` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:597` | Plan swapping a feature-surface edge for the other diagonal of its two feature faces (remesh_lab plan_surface_swap). |
| `Patch::plan_cluster_collapse` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:728` | Plan collapsing a cluster of nodes onto keep placed at point (feature-line micro-loops). |
| `Patch::apply` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:767` | Apply a plan (journaled). |
| `Patch::unapply_dv` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:778` | Take a plan's volume change back off the tally. |
| `Patch::candidates` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:790` | Valid operation plans touching a cell, in the prototype's order. |
| `triangulate_polygon` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:842` | Klincsek dynamic programme: triangulation of polygon 0..m-1 minimising the worst triangle score (m <= m_max). |
| `SmoothParams` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:14` | Smoother and polish parameters (remesh_lab SmoothParams); carries no behaviour. |
| `SmoothParams::new` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:38` | Default smoother parameters for the given thresholds and surface tolerance. |
| `Phase` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:65` | Smoothing phase: untangle, analytic mean-ratio, or finite differences of the exact surrogate; carries no behaviour. |
| `Stats` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:73` | Smoother counters; carries no behaviour. |
| `Smoother` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:82` | Patch smoother state: positions, original positions, node constraints, original surfaces and lines, movable / frozen masks, crease surfaces, parameters, counters; carries the coordinates being repaired. |
| `pts` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:101` | Corner positions of a cell. |
| `Smoother::new` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:108` | Smoother over the given positions and constraints. |
| `Smoother::constrained` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:141` | Whether a node slides on a surface or a line. |
| `Smoother::surface` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:146` | Original surface of index k, if any. |
| `Smoother::cell_energy` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:155` | Per-cell energy of the untangle or exact-surrogate phase. |
| `Smoother::fg` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:178` | Energy and projected gradient over the movable nodes. |
| `Smoother::project` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:255` | Remove the normal component of sliding nodes' gradients and keep only the tangent component of line nodes'. |
| `Smoother::vol_all_positive` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:278` | Whether every cell is positive. |
| `Smoother::smooth` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:288` | Smooth the movable nodes of a cell set together (remesh_lab PatchSmoother.smooth). |
| `Smoother::safe_set` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:439` | Move nodes to targets unless a cell inverts, then bisect node by node checking each node's own cells. |
| `Smoother::lbfgs` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:478` | L-BFGS (memory 10) with Armijo backtracking and a step cap of step_cap times the shortest edge. |
| `Smoother::set` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:576` | Write flat positions into x. |
| `Smoother::polish` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:583` | Gauss-Seidel exact polish of every movable (or crease) node of the given bad cells, max_rounds rounds. |
| `Smoother::polish_node` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:614` | Polish one node by Nelder-Mead on the p-norm of its star's exact scores (remesh_lab PatchSmoother.polish). |
| `nelder_mead_simplex` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:769` | scipy's non-adaptive Nelder-Mead from a given initial simplex (xatol, fatol, maxiter). |

From [geometry-tet-local.md](geometry-tet-local.md).

| Item | Module | Source | Summary |
|---|---|---|---|
| `LocalRepairParams` | Tet local repair | `src/geometry/tet_local/mod.rs:27` | Parameters of the local repair: thresholds, hard AR ceiling, patch radius, round / patch / time / growth caps, surface tolerance (interfaces), matrix density, feature angle, whether free-face nodes slide, largest bulge of the smooth patch, free-face tolerance, fold guard (angle, factor, tolerance), v3: active rings, rescue rounds, largest edge-removal ring, whether seam nodes are held, whether a patch that made progress may be seeded again. |
| `LocalRepairParams::new` | Tet local repair | `src/geometry/tet_local/mod.rs:47` | Defaults for the given thresholds (ceiling 2 x limit, radius 0.5, 12 rounds, 64 patches a round, 600 s a patch, 5400 s in all, growth 6, surface / free-face tolerance and largest patch bulge 0.0002, matrix density 1000, feature angle 30 deg, free-face nodes held, v3: active_rings 1, rescue_rounds 6, edge_ring 7, seams moved, retry on). |
| `LocalRepairParams::clean` | Tet local repair | `src/geometry/tet_local/mod.rs:91` | The clean-up parameters of one patch that follow from these. |
| `MeshSummary` | Tet local repair | `src/geometry/tet_local/mod.rs:111` | Whole-mesh numbers: cells, bad, inverted, cells over the hard ceiling (or inverted), and AR max / dihedral min / height min over the positive cells. |
| `PatchReport` | Tet local repair | `src/geometry/tet_local/mod.rs:129` | One patch as reported: name, centre, cells and bad cells in and out, the clean-up's info, or why it failed (the patch was then left as it was). |
| `RoundReport` | Tet local repair | `src/geometry/tet_local/mod.rs:142` | One round as reported: bad cells (not counting cells with four held nodes) before and after, how many could seed a patch, the patches, seconds since the start. |
| `LocalReport` | Tet local repair | `src/geometry/tet_local/mod.rs:154` | Report of the local repair: parameters, rounds, whole mesh before and after, the validity checks, volume per density, why it stopped. |
| `LocalRepaired` | Tet local repair | `src/geometry/tet_local/mod.rs:175` | Repaired mesh (input nodes keep their rows, new nodes follow; untouched cells first in input order, then each patch's cells), per-cell old flag, and the report. |
| `pts` | Tet local repair | `src/geometry/tet_local/mod.rs:185` | Corner positions of a cell. |
| `bad_cell` | Tet local repair | `src/geometry/tet_local/mod.rs:191` | Whether a cell is bad for the local repair: AR over the limit, not positive, AR not finite, or below a dihedral / height threshold that is set (> 0). |
| `bad_at` | Tet local repair | `src/geometry/tet_local/mod.rs:197` | bad_cell, for a matrix cell (`film`) with the height threshold lowered to HEIGHT_SHARE x the matrix thickness at the cell's nodes (a cell in a film thinner than min_height cannot reach it). |
| `all_exact` | Tet local repair | `src/geometry/tet_local/mod.rs:217` | Exact criteria of every cell, in cell order (parallel). |
| `summary` | Tet local repair | `src/geometry/tet_local/mod.rs:222` | Whole-mesh summary from the per-cell criteria. |
| `volumes` | Tet local repair | `src/geometry/tet_local/mod.rs:245` | Signed volume per density label, summed in cell order. |
| `sorted_faces` | Tet local repair | `src/geometry/tet_local/mod.rs:254` | The four faces of every cell as ascending node triples, sorted (parallel sort). |
| `face_counts` | Tet local repair | `src/geometry/tet_local/mod.rs:268` | From sorted faces: (faces in one cell only, faces in more than two cells, a flag per node on a one-cell face). |
| `Grid` | Tet local repair | `src/geometry/tet_local/mod.rs:291` | Points binned in a uniform grid of the given cell size, for ball queries. |
| `Grid::new` | Tet local repair | `src/geometry/tet_local/mod.rs:274` | Bin the points (indices ascending inside a bin). |
| `Grid::cell` | Tet local repair | `src/geometry/tet_local/mod.rs:308` | Grid cell of a point. |
| `Grid::ball` | Tet local repair | `src/geometry/tet_local/mod.rs:314` | Indices of the points within r (<=) of c, ascending. |
| `Job` | Tet local repair | `src/geometry/tet_local/mod.rs:339` | One patch cut out of the mesh: its cells and nodes (global numbers, ascending), the local arrays, the centre and the bad cells in it. |
| `choose_patches` | Tet local repair | `src/geometry/tet_local/mod.rs:359` | Choose the patches of one round: seeds are the eligible bad cells with the most eligible bad cells within the radius, taken greedily (ties by cell index) while their patches (cells with a node within the radius of the seed's centroid) share no cell. |
| `repair_local` | Tet local repair | `src/geometry/tet_local/mod.rs:466` | Local repair of a tet mesh (tet-repair mode: local): rounds of disjoint patches round the densest clusters of bad cells, each cleaned by local operations with its border fixed, in parallel; a later round is centred on what is left, so cells a border cut through become interior. |
| `CleanParams` | Tet local repair | `src/geometry/tet_local/cleanup.rs:14` | Parameters of one patch's clean-up (the prototype's defaults scaled to the AR limit). |
| `CleanParams::new` | Tet local repair | `src/geometry/tet_local/cleanup.rs:47` | The prototype's clean-up parameters for an AR limit, a hard AR ceiling and the two optional thresholds (qbad = qfloor = 1.05 / limit, qsmooth = 1.65 / limit, beta 0.3, hmax 0.6, 6 rescue rounds, 30 passes, surface and free-face tolerance 0.0002, rings = whole patch, max_ring 7, seams moved). |
| `PassInfo` | Tet local repair | `src/geometry/tet_local/cleanup.rs:78` | One clean-up pass as reported: cells, operations, worst values, whether it counted as an improvement. |
| `CleanInfo` | Tet local repair | `src/geometry/tet_local/cleanup.rs:93` | What one patch's clean-up did: passes, rescue rounds, operation counts, size reference, the per-pass trend, seconds, whether the time cap stopped it. |
| `Cleaned` | Tet local repair | `src/geometry/tet_local/cleanup.rs:120` | A cleaned patch: positions, cells, region per cell and the clean-up's info. |
| `dirs` | Tet local repair | `src/geometry/tet_local/cleanup.rs:123` | The 26 unit directions of the pattern search, in the prototype's order (x, y, z each over -1, 0, 1). |
| `tag_walls` | Tet local repair | `src/geometry/tet_local/cleanup.rs:146` | Find the surface nodes of a fresh patch: a node with a face between two regions or a free face is a wall node. A wall node is fixed when its surface triangles do not form a manifold fan; a node on more than one kind of surface (a triple line) is a line node (v3: never moved, collapsed only along the line; with hold_seams it is fixed, as in v2); a node inside a seam (faces between the same two non-matrix regions only) is a movable wall node (v3; fixed with hold_seams). |
| `fan_pts` | Tet local repair | `src/geometry/tet_local/cleanup.rs:177` | Surface triangles at the given nodes as positions, with their free flags and the manifold flag (see LocalPatch::fan). |
| `tri_normal` | Tet local repair | `src/geometry/tet_local/cleanup.rs:183` | Unit normal of a triangle (zero for a degenerate one). |
| `mean_normal` | Tet local repair | `src/geometry/tet_local/cleanup.rs:190` | Unit mean normal of triangles, area weighted (None when it vanishes). |
| `deviation` | Tet local repair | `src/geometry/tet_local/cleanup.rs:203` | Largest distance of the triangles' probes (centre, edge midpoints, three inner points) to the smooth reference surface (inf when a probe finds none). |
| `dist_tris` | Tet local repair | `src/geometry/tet_local/cleanup.rs:232` | Distance of a point to a set of triangles (inf for none). |
| `geom_ok` | Tet local repair | `src/geometry/tet_local/cleanup.rs:249` | Decide whether replacing the surface triangles `old` by `new` (same outline) keeps the geometry. |
| `size_reference` | Tet local repair | `src/geometry/tet_local/cleanup.rs:300` | Median edge length of the matrix cells of the patch (every cell's six edges; all cells when there is no matrix cell). |
| `check` | Tet local repair | `src/geometry/tet_local/cleanup.rs:334` | Decide a collapse u -> v from the cells it moved. |
| `try_collapse` | Tet local repair | `src/geometry/tet_local/cleanup.rs:398` | Try the collapse a -> b with the quality, topology and geometry checks of `check`. |
| `smooth` | Tet local repair | `src/geometry/tet_local/cleanup.rs:418` | Move the nodes of poor stars towards the mean of their neighbours when that raises the star's worst q; a wall node is put on the smooth reference surface and moves only when its surface triangles keep the geometry (geom_ok). |
| `FILM_SIZE` | Tet local repair | `src/geometry/tet_local/cleanup.rs:515` | Lateral size wanted in a thin film, as a multiple of the film's thickness. |
| `local_size` | Tet local repair | `src/geometry/tet_local/cleanup.rs:519` | Size reference of an edge: h0, lowered to FILM_SIZE x the matrix thickness at its ends in a thin film. |
| `region_quality` | Tet local repair | `src/geometry/tet_local/cleanup.rs:524` | Worst values over the live cells: cells over a threshold (an inverted cell is over any), AR max (inf with an inverted cell), dihedral min (deg), height min. |
| `active_nodes` | Tet local repair | `src/geometry/tet_local/cleanup.rs:544` | Per node whether it is within prm.rings rings of cells of a live cell with q < qbad (None for the whole patch, rings = usize::MAX); returns Option<Vec<bool>>; side effects: none. |
| `hard_count` | Tet local repair | `src/geometry/tet_local/cleanup.rs:570` | Number of live cells over the hard AR ceiling or not positive. |
| `worst_first` | Tet local repair | `src/geometry/tet_local/cleanup.rs:575` | Live cells as (q, id), worst first (ties by id). |
| `PatchSurface` | Tet local repair | `src/geometry/tet_local/cleanup.rs:583` | What a patch knows of the mesh's surfaces: the reference triangles near it, per node whether it lies on a free face of the whole mesh, and the faces that only look free inside the patch. |
| `PatchSurface::closed_patch` | Tet local repair | `src/geometry/tet_local/cleanup.rs:594` | A patch with no free face: the reference surface is built from the patch's own region interfaces. |
| `drop_unused` | Tet local repair | `src/geometry/tet_local/cleanup.rs:602` | Renumber a patch so that added nodes no live cell uses are gone (input nodes keep their rows). |
| `split_edge` | Tet local repair | `src/geometry/tet_local/cleanup.rs:637` | Bisect the edge a-b; on a surface (interface or free face) the new node is put on the smooth reference surface. |
| `clean_patch` | Tet local repair | `src/geometry/tet_local/cleanup.rs:686` | Repair one patch by local operations only: per pass, collapse every edge shorter than beta x h0 (shortest first, the freer node goes), collapse an edge of each cell with q < qbad when the star's worst cell gets better, flip (3-2, 2-3, 4-4, edge removal for rings up to max_ring) round those cells, then move nodes (with `rings` set, short edges and node moves only within that many rings of cells of the cells with q < qbad); when a pass removes no node and gains nothing measurable, bisect the longest edge (longer than hmax x h0) of the cells still below a threshold, up to `rescue` times (v3: `rescue_rounds`; 0 adds no node) (a node added that way is not collapsed again; on a surface it is put on the reference surface). |
| `LFACES` | Tet local repair | `src/geometry/tet_local/patch.rs:9` | Faces of a cell in the prototype's order (only the order of the flip attempts depends on it). |
| `Crit` | Tet local repair | `src/geometry/tet_local/patch.rs:13` | What q carries besides 1 / AR: smallest dihedral (deg) and height wanted, the 1 / AR limit they are scaled to, and 1 / (hard AR ceiling). |
| `HEIGHT_SHARE` | Tet local repair | `src/geometry/tet_local/patch.rs:22` | Share of the local matrix thickness a cell's height must reach where the film is thinner than min_height / HEIGHT_SHARE (a cell between two walls cannot be higher than their distance). |
| `Ops` | Tet local repair | `src/geometry/tet_local/patch.rs:26` | Counters of the operations done on a patch. |
| `quality_q` | Tet local repair | `src/geometry/tet_local/patch.rs:42` | Quality q of one cell: 1 / aspect ratio (YAFEQ: circumradius / (3 x inradius), regular tet 1), lowered to the dihedral and height ratios when `crit` is given. |
| `pair` | Tet local repair | `src/geometry/tet_local/patch.rs:92` | Unordered pair of region labels, smaller first. |
| `key` | Tet local repair | `src/geometry/tet_local/patch.rs:98` | The four nodes of a cell, ascending (its identity whatever the orientation). |
| `LocalPatch` | Tet local repair | `src/geometry/tet_local/patch.rs:106` | Cells of one patch (dead cells keep their slot, ids only grow), cells at every node, fixed and wall flags, and operation counters. |
| `LocalPatch::new` | Tet local repair | `src/geometry/tet_local/patch.rs:141` | Build a patch from local arrays. |
| `LocalPatch::add` | Tet local repair | `src/geometry/tet_local/patch.rs:169` | Append a live cell and register it at its nodes. |
| `LocalPatch::kill` | Tet local repair | `src/geometry/tet_local/patch.rs:182` | Remove a live cell from the node lists (its slot stays). |
| `LocalPatch::revive` | Tet local repair | `src/geometry/tet_local/patch.rs:195` | Bring a killed cell back under its old id. |
| `LocalPatch::rollback` | Tet local repair | `src/geometry/tet_local/patch.rs:204` | Drop every cell with id >= mark (the cells added since). |
| `LocalPatch::pts` | Tet local repair | `src/geometry/tet_local/patch.rs:217` | Corner positions of a cell. |
| `LocalPatch::vol` | Tet local repair | `src/geometry/tet_local/patch.rs:223` | Signed volume of a cell. |
| `LocalPatch::q` | Tet local repair | `src/geometry/tet_local/patch.rs:229` | Quality q of a cell of region r with the patch's criteria (see quality_q; the height term uses height_target). |
| `LocalPatch::height_target` | Tet local repair | `src/geometry/tet_local/patch.rs:251` | Height wanted of a cell of region r: min_height, for a matrix cell lowered to HEIGHT_SHARE x the smallest matrix thickness at its nodes in a thinner film. |
| `LocalPatch::q_ar` | Tet local repair | `src/geometry/tet_local/patch.rs:261` | 1 / aspect ratio of a cell alone (negative when inverted). |
| `LocalPatch::min_q` | Tet local repair | `src/geometry/tet_local/patch.rs:266` | Smallest q over the given cells (`default` for none). |
| `LocalPatch::length` | Tet local repair | `src/geometry/tet_local/patch.rs:276` | Length of the edge u-v. |
| `LocalPatch::edges` | Tet local repair | `src/geometry/tet_local/patch.rs:281` | Every edge of the live cells as (lower node, higher node), sorted. |
| `LocalPatch::around` | Tet local repair | `src/geometry/tet_local/patch.rs:298` | Ids of the cells round the edge u-v, ascending. |
| `LocalPatch::has_edge` | Tet local repair | `src/geometry/tet_local/patch.rs:305` | Whether a live cell has the edge u-v. |
| `LocalPatch::star` | Tet local repair | `src/geometry/tet_local/patch.rs:310` | Ids of the cells at a node, ascending. |
| `LocalPatch::across` | Tet local repair | `src/geometry/tet_local/patch.rs:317` | The cells other than `i` that have the three nodes of a face (one in a manifold mesh, none on the border). |
| `LocalPatch::neighbours` | Tet local repair | `src/geometry/tet_local/patch.rs:326` | Nodes sharing a cell with n, ascending, without n. |
| `LocalPatch::face_pairs` | Tet local repair | `src/geometry/tet_local/patch.rs:334` | Region pairs separated by the faces that contain the edge u-v, sorted. |
| `LocalPatch::node_pairs` | Tet local repair | `src/geometry/tet_local/patch.rs:364` | Region pairs separated by the faces at node u, sorted. |
| `LocalPatch::is_free` | Tet local repair | `src/geometry/tet_local/patch.rs:397` | Whether a face that has one cell in the patch is a free face of the whole mesh: its three nodes are free-face nodes and no cell outside the patch has it. |
| `LocalPatch::fan` | Tet local repair | `src/geometry/tet_local/patch.rs:413` | The surface triangles at the given nodes: faces between two regions and free faces, each once, oriented out of the non-matrix cell (into the matrix; a seam between two non-matrix regions: out of the one with the smaller label) or out of the mesh. |
| `LocalPatch::split` | Tet local repair | `src/geometry/tet_local/patch.rs:496` | Split the edge u-v at point p: every cell round the edge is bisected, so the mesh stays conforming. |
| `LocalPatch::collapse` | Tet local repair | `src/geometry/tet_local/patch.rs:526` | Try the collapse u -> v (u disappears, v stays where it is). |
| `LocalPatch::swap` | Tet local repair | `src/geometry/tet_local/patch.rs:596` | Replace old cells by new ones when the new ones fill the same volume and the worst cell gets better. |
| `LocalPatch::one_region` | Tet local repair | `src/geometry/tet_local/patch.rs:636` | Whether the cells all have one region. |
| `LocalPatch::flip32` | Tet local repair | `src/geometry/tet_local/patch.rs:641` | Flip 3-2: the three cells round the edge u-v (one region) become two on the ring's triangle. |
| `LocalPatch::flip44` | Tet local repair | `src/geometry/tet_local/patch.rs:658` | Flip 4-4: the four cells round the edge u-v (one region) become four round one of the two diagonals of their ring. |
| `LocalPatch::remove_edge` | Tet local repair | `src/geometry/tet_local/patch.rs:702` | Remove the edge u-v when 5 to max_ring cells of one region surround it: the cells are replaced by the cells on the best triangulation of their ring (v3). |
| `LocalPatch::flip23` | Tet local repair | `src/geometry/tet_local/patch.rs:789` | Flip 2-3: the two cells on the face a-b-c (one region) become three round the edge joining their apexes. |
| `LocalPatch::arrays` | Tet local repair | `src/geometry/tet_local/patch.rs:955` | Positions, live cells in id order and their regions. |
| `VOID` | Tet local repair | `src/geometry/tet_local/refsurf.rs:12` | Region label of "no cell" (the other side of a free face). |
| `RefTri` | Tet local repair | `src/geometry/tet_local/refsurf.rs:16` | One reference triangle: corners (input positions, oriented out of the non-matrix cell / out of the mesh), corner normals, whether each corner normal may bend the patch, its own unit normal, free-face flag and input node numbers. |
| `bary` | Tet local repair | `src/geometry/tet_local/refsurf.rs:30` | Barycentric coordinates of a point of the triangle's plane (clamped to the triangle and renormalised). |
| `RefTri::lift` | Tet local repair | `src/geometry/tet_local/refsurf.rs:54` | Point of the smooth patch over this triangle at barycentric coordinates b (cubic PN triangle). |
| `RefSurface` | Tet local repair | `src/geometry/tet_local/refsurf.rs:98` | Reference triangles with their boxes, for projections onto the smooth surface and distance queries. |
| `tri_box` | Tet local repair | `src/geometry/tet_local/refsurf.rs:107` | Box of three points. |
| `RefSurface::new` | Tet local repair | `src/geometry/tet_local/refsurf.rs:120` | Wrap triangles and compute their boxes. |
| `RefSurface::len` | Tet local repair | `src/geometry/tet_local/refsurf.rs:139` | Number of reference triangles. |
| `RefSurface::is_empty` | Tet local repair | `src/geometry/tet_local/refsurf.rs:144` | Whether there is no reference triangle. |
| `RefSurface::build` | Tet local repair | `src/geometry/tet_local/refsurf.rs:157` | Build the reference surface of a mesh: faces between a matrix cell and a cell of another region (oriented into the matrix), faces between two non-matrix regions (seams, v3: oriented out of the region with the smaller label, no into-matrix normal) and faces of one cell only (oriented out of the mesh), with area-weighted corner normals per kind (matrix interface, free face, seam). |
| `RefSurface::subset` | Tet local repair | `src/geometry/tet_local/refsurf.rs:252` | The triangles whose box meets the box [lo, hi]. |
| `RefSurface::project` | Tet local repair | `src/geometry/tet_local/refsurf.rs:268` | Put a point on the smooth reference surface: the nearest reference triangle of the wanted kind (free or interface) whose normal is not turned away from `hint`, then the smooth patch at the nearest point's barycentric coordinates. |
| `RefSurface::node_gaps` | Tet local repair | `src/geometry/tet_local/refsurf.rs:335` | Thickness of the matrix at every reference node: its distance to the nearest reference triangle that faces it across the matrix. |
| `RefSurface::nodes_in` | Tet local repair | `src/geometry/tet_local/refsurf.rs:380` | Input positions of the reference nodes of one kind inside the box [lo, hi], each once (by node number, ascending). |
| `run_local` | Tet repair | `src/pipeline/tet_repair.rs` | `mode: local`: the local repair (`geometry::tet_local`, see [geometry-tet-local.md](geometry-tet-local.md)) and its outputs. |
| `LOCAL_METHOD_VERSION` | Tet repair | `src/pipeline/tet_repair.rs` | `tet-repair-local-v3`. |
