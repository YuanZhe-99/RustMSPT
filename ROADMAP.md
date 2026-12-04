# RustMSPT Roadmap

This document tracks delivered capabilities in **RustMSPT** and planned engineering milestones across non-mesh pipeline performance and tetrahedral mesh generation.

> 中文版本参见 [docs/zh-cn/ROADMAP.md](docs/zh-cn/ROADMAP.md)。

## Delivered Capabilities

- **Layered Open-Source Workspace Architecture (MIT)**:
  - 9-crate acyclic Cargo workspace (`mspt-core`, `mspt-io`, `mspt-config`, `mspt-transfer`, `mspt-geom`, `mspt-meshgen`, `mspt-accel`, `mspt-pipeline`, `mspt-cli`) plus `xtask` (`cargo xtask docs-check`), `#![forbid(unsafe_code)]` everywhere outside Unix signal registration (`placement_control.rs`), MIT licensing verified via `cargo deny --all-features check licenses`, and 100% preserved CLI/YAML/file IO compatibility (`target/release/rustmspt`, all 16 subcommands).
- **Microstructure Preprocessing, Analysis & Rendering**:
  - Connected-component STL splitting & geometric/lognormal filtering (`split-filter`), typed end-to-end CT RAW/TIFF PCA alignment & cropping (`crop`), unit scaling (`scale`), FFD kinematic forging (`forge`), exact FFT/direct-shell & Monte Carlo `S2(r)` (`measure`), multi-island simulated annealing (`optimize`), and CPU/GPU offscreen STL & VTU rendering (`render`, `mesh-render`).
- **Deterministic & Target-Aware Packing (`pack`)**:
  - Dual-engine CLI: seeded, thread-count-invariant, recorded, void-aware placement (`placement:` config with checkpoints, signal/STOP graceful cancellation, aggregates/contact growth, `free_space_guided`, `settle`, `compress`, voxel labels) alongside legacy target-diameter-distribution & mean-sphericity packing (`packing:` config).
- **Mesh Transfer, Queries & Local Tetrahedral Repair**:
  - Exact BVH tetrahedral point location (`state-map`), nearest triangle/segment queries (`closest`), native tetrahedral repair (`tet-repair` `flip` / `smooth` / `local` modes), and local CISAMR cavity carving / BCC snapping / constrained Delaunay transition fill (`local-cisamr`).
- **Conforming Tetrahedral Meshing & Contract Verification (Merged onto `main`)**:
  - End-to-end S0–S11 tetrahedral mesher (`mesh`), contract verifier `[V1]`–`[V13]` & `[V11]` comparator (`mesh-verify`), experimental feature-preserving effective surface (`effective_surface.rs`), 26-case acceptance harness, and normative specs under `docs/specs/`.
- **Portable `wgpu`/WGSL GPU Backend (`--features mspt-cli/gpu`)**:
  - Certified `f32` GPU ray tests with `f64` CPU fallback for Monte Carlo S2, voxelization, resident shell-pair exact S2, tiled volume crop transforms, opaque STL/VTU rasterization, `state-map` candidate filtering, `closest` seed proposals, and `mesh` S6 parity.

---

## Planned Directions

### Track 1 (Priority): Comprehensive Non-Mesh Pipeline Performance (Packing, Multi-Core & GPU Utilization)

All optimizations in this track preserve bit-identical seeded outputs (`1T == NT`), exact solid-collision semantics, and stable IO contracts, with dated benchmarks recorded under [docs/perf/](docs/perf/README.md).

#### 1.1 Packing Engine Overhaul (`pack` — `placement:` & `packing:`)

- **Eliminate `GeometryCache` Lock Contention & World-QBVH Rebuilds** (`crates/mspt-pipeline/src/placement_geometry.rs`):
  - Currently `GeometryCache::get` holds a single global `Mutex<CacheState>` across all Rayon workers while executing `handle.reconstruct()` + `to_parry_trimesh()` (full QBVH construction) and performs an $O(N)$ linear `BTreeMap` scan for LRU eviction.
  - Replace with a lock-free / sharded canonical-shell geometry store: build one immutable QBVH per canonical source shell and query placed instances via rigid isometry + uniform scale transforms (`Isometry3`), removing per-instance world mesh & QBVH reconstruction and reducing memory footprint by an order of magnitude.
- **Full Multi-Core Scaling in Packing & Guided Placement**:
  - Parallelize `FreeSpaceGuided` (`crates/mspt-pipeline/src/placement_free_space.rs`, currently forced to `max_batch = 1` in `placement.rs`): parallelize dirty-cell clearance recomputation and multi-candidate guided proposal evaluation while keeping deterministic commit order and exact RNG rewind.
  - Remove the cold-start serial ramp bottleneck in `try_place_one` where early attempts keep worker threads idle, and bring deterministic speculative batching to legacy `pack.rs` (currently outer-loop serial, parallelizing neighbor checks only above 31 candidates).
  - Parallelize spatially disjoint contact waves in `placement_settle`, `placement_compress`, and `placement_aggregate_contact` with deterministic index-ordered commits.
- **Portable `wgpu`/WGSL GPU Acceleration for Packing**:
  - Implement a certified conservative GPU proposal-screening kernel (broad-phase AABB/sphere + outward-rounded `f32` triangle-pair separation + void containment screen) for speculative proposal batches and `settle`/`compress` contact checks, rejecting >95% of infeasible candidates on GPU before exact `f64` CPU verification (preserving bit-identical seeded placement streams).
  - Add a GPU-accelerated 3D free-space clearance / signed-distance grid updater for `FreeSpaceGuided` mode on high-volume-fraction runs.

#### 1.2 Multi-Core & GPU Utilization Across All Other Non-Mesh Pipelines

- **`optimize` (Multi-Island Simulated Annealing)**:
  - Eliminate single-`Mutex<Option<GpuS2Pipeline>>` contention across parallel islands by batching multi-island GPU S2 evaluations or pipelining command submission.
  - Extend GPU acceleration inside `optimize` to `voxel_exact` and `voxel_mc` using incremental `VoxelCoverage` deltas (currently only `mesh_mc` uses GPU).
- **`measure` (S2 Two-Point Correlation)**:
  - Add GPU kernel timestamp queries, complete real integrated and discrete hardware GPU acceptance (`hardware_gpu_acceptance`), calibrate the GPU direct-shell vs CPU FFT crossover at large `r_max`, and evaluate a portable WGSL GPU FFT / real-valued FFT path.
- **`crop` (CT Volume Alignment & Resampling)**:
  - Calibrate tiled GPU volume-transform thresholds on discrete hardware GPUs and tune streaming multi-slice TIFF/RAW decode/encode concurrency beyond the current fixed 2-file bound within configurable memory caps.
- **`render` & `mesh-render`**:
  - Implement GPU transparency support (order-independent / depth-peeling compositing) for `mesh-render` so transparent volume renders no longer force CPU fallback; overlap multi-view GPU rendering with parallel PNG encoding across views.
- **`tet-repair` & `local-cisamr`**:
  - Introduce top-level AABB hierarchy (`BoxTree`) lookups and spatially disjoint parallel submesh repair waves for `tet-repair` (`flip` & `smooth`) and `local-cisamr` (`y_cavity`, `fill_shell`, `conform_layer`) while preserving exact `simHelper` contract parity.
- **`state-map` & `closest`**:
  - Add double-buffered asynchronous GPU batching, persistent BVH reuse across multi-frame remeshes, and hardware-calibrated `auto` dispatch thresholds.
- **`split-filter`, `forge`, `scale` & I/O**:
  - Parallel chunked binary STL reading/writing and parallel connected-component splitting for multi-million-triangle assemblies.

---

### Track 2 (Priority): Resolve All Mesh Generation (`mesh` / `mesh-verify`) Issues

Grounded in the 2026-11-08 M-5 pause baselines ([plan/PLAN_mesh_generation.md](plan/PLAN_mesh_generation.md) Part 0 & §14; [plan/PLAN_mesh_generation_low_samr.md](plan/PLAN_mesh_generation_low_samr.md)). Every phase must hold zero regressions across the 26-case acceptance matrix, pass `[V1]`–`[V13]` contracts, and maintain 1T == 8T determinism (`R-P2`).

#### 2.1 Element Quality Gate (`[V4]` — Poor Quality Resolution)

*Baseline at pause*: Target gate is Abaqus **AR ≤ 10 AND min dihedral ≥ 10°** on every tetrahedron. Currently `approximate` meets AR ≤ 10 on `16/26` cases (`1,035` bad tets; 85% in `a9` 443 + `p1` 432) and dihedral ≥ 10° on only `4/26` (`2,338` tets < 10°); `exact` meets AR on `6/26` (`36,532` tets > 10) and dihedral on `2/26` (`35,645` tets < 10°).

- **Unified Combined Quality Objective in S9 (`improve.rs`)**: switch S9 optimization and acceptance reporting from AR-only to the single combined score $q = \max(\text{AR}/10,\, 10^\circ/\theta_{\min})$ so dihedral slivers are targeted directly alongside AR (§14 B-1).
- **Upstream Face-Triangulation Quality (`M-5.2`)**: execute the GO/NO-GO evaluation for in-face refinement on `a1`/`a6a` (target: halve low-angle share with ≤ +10% elements) to prevent flat sliver facets from entering S8.
- **S9 Cavity Re-Triangulation & Targeted Smoothing (`M-5.4` / `LS-6`)**: add vertex-star and edge-shell cavity refill (fan / advancing-front under strict $q$ improvement and surface deviation bound $\delta_{\text{move}}$) plus in-plane directional vertex search on residual bad-tet nodes, clearing the remaining residues in order `a9`/`p1` → `a3`/`a3r` → `a8`/`a8_r`/`a12` → rotated cases (§14 B-6).
- **Input-Forced Sub-Cell Features (`D-7`) & S9 Verification**: separate mathematically input-forced wedges (e.g., `p1`'s ~7° input knife edge) into an explicit diagnostic report category rather than masking true mesher defects, and add comprehensive S9 unit tests and specification text (`M-0.2`).

#### 2.2 Surface Conformity & Topological Fitting (`[V13]`, `[V6]`, `[V9]`)

*Baseline at pause*: `exact` `[V13]` fails on `9/26` cases (`a8`, `a8_r`, `a6a_r`, `a6b_r`, `a3r`, `a9`, `a12`, `p1`, `a15`) with rotated contact/self-intersecting cover drops (`a8_r` 98.2%, `a6a_r` 99.0%) and remaining whole-cell fan fallbacks (`a9`: 25, `p1`: 14); `[V6]` fails on `a9` and `a12`; `[V9]` flags `p1` (7 blade nodes).

- **Eliminate Whole-Cell Fan Fallbacks (`M-2.3`)**: replace the remaining whole-cell fan fallbacks in `cut` (`a9`, `p1`, `a12`, `a8_r`, `a6a_r`, `a6b_r`, `a8`, `a11`) for non-star-shaped, annular, and coplanar-cap pockets so every cut cell respects exact surface patches and curves (§14 B-5).
- **Clear Adjacency & Closure Defects (`[V6]` / `[V9]` / `a15`)**: trace and resolve `a9` and `a12` `[V6]` violations via `parent_cell`, fix `a15` open-closure handling, and verify `a12` volume conservation (§14 B-4, B-7).
- **Certified Feature-Preserving Approximate Conformity (`LS-3`)**: complete two-sided Hausdorff / $\delta_{\text{move}}$ certificates against frozen effective/reference surfaces (`G_eff` / `G_ref`) and add the negative-case verifier test suite.
- **Orientation Independence & Thin Features (`A-17` / `D-15` / `M-6.7`)**: build the 5-orientation tilted thin-gap acceptance family (`A-17`) to eliminate grid-alignment sensitivity (`a7a_r`/`a7b_r` WARN → PASS), finalize the §7.4 PLC vs S8b band-template architecture (`thin.rs`), and complete cohesive-layer / split-interface deliverables.

#### 2.3 Overly Dense Meshes & Low-SAMR Control (`P2`, `LS-2`, `LS-4`, `LS-5`)

*Baseline at pause*: 26-case matrix totals `10.1M` tets (`a4` 1.47M, `p1` 1.51M, `a9` 1.80M); simplifying only inside S9 still pays full S2/S4/S8 density costs upfront.

- **Pre-Cut Effective Surface Simplification (`LS-2`)**: graduate `effective_surface.rs` (feature-preserving constrained QEM with certified two-sided $\delta$ bounds) from experimental to production so surface facet constraints, Steiner insertions, and tet counts are controlled **before** S2/S4/S8 cutting without silently coarsening sharp features.
- **Bounded Sizing with Localized Reason-Driven Retry (`LS-5`)**: keep `background` and `max_level` (`L0`–`L2`) strictly bounded without hiding refinement in a denser global background; when `resolution_limited` cells occur, refine and re-cut only affected local neighborhoods rather than escalating global octree depth.
- **Equal-Fidelity Element Baseline (`M-1.4`)**: refresh `p2_equal_fidelity.py` baselines post-gap-refinement removal and enforce element-count budgets in acceptance CI.

#### 2.4 Meshgen Performance, Memory Envelope & Determinism (`M-6.5`, `M-6.8`, `LS-7`, `R-P2`, `M-7`)

*Baseline at pause*: 26-case matrix wall time is `1,064 s` (`exact`) / `1,471 s` (`approximate`, with `a9` S9 alone taking `609 s`); peak RSS is `0.9–1.1 kB/tet` on >500k-tet cases (3–4× above the `300 B/tet` envelope).

- **Localize S9 Pass 2 & Release Intermediate Buffers**: restrict S9's second pass to `dirty` neighborhoods modified by pass 1 final rounds and free redundant document arrays during S9 to cut `a9` runtime and bring peak RSS toward the `~300 B/tet` target (§14 B-8).
- **Accelerate S8 Per-Cell Kernel (`LS-7`)**: optimize and parallelize cell-independent constrained Delaunay / `improve_dihedral` work inside S8 while guaranteeing strict 1T == 8T byte-identical outputs (`check_determinism.py` full-matrix refresh, `M-1.2`).
- **Hardware GPU Parity & Spec Synchronization (`M-7` / `M-0.2`)**: benchmark and extend `s6_parity.wgsl` / GPU broad-phase on discrete hardware GPUs; synchronize `docs/specs/SPEC_meshgen_{geometry,numerics,contracts}.md` with as-built S7/S8/S9 behavior and archive superseded plan drafts.
