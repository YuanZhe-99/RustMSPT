# Architecture

RustMSPT is organized as a layered Cargo workspace where core types, deterministic primitives, I/O, configuration schemas, CPU geometry kernels, tetrahedral mesh generation, compute/GPU acceleration, pipelines, and the CLI binary sit in an acyclic dependency graph.

## Workspace Crate Dependency Graph

```text
                        mspt-cli (`rustmspt` bin + `rustmspt` facade lib)
                       /       |             |            \
            mspt-pipeline  mspt-accel   mspt-meshgen       \
             /    |    \      / | \        /   |            |
       mspt-config | mspt-geom  | mspt-transfer |           |
              \    |    /    \  |   /          /            |
               \  mspt-io     \ |  /          /             |
                \   |          \| /          /              |
                 +--+------- mspt-core -----+---------------+
```

Every crate in the workspace except `mspt-pipeline` (specifically `placement_control.rs`, which registers Unix `SIGINT`/`SIGTERM` handlers via `libc::sigaction`) enforces `#![forbid(unsafe_code)]`.

## Design Principles

### 1. Strict IO & Facade Compatibility

- External tooling (such as `simHelper`, benchmark scripts, and user YAML decks) relies on the binary path `target/release/rustmspt`, identical CLI subcommands/flags, unchanged YAML config schemas under `data/input/`, and unchanged file formats (STL, TIFF, RAW, VTU, INP, CSV, JSON, PNG, NPY).
- `crates/mspt-cli/src/lib.rs` exposes the `rustmspt` library facade re-exporting all workspace crates under the historical module layout (`rustmspt::{compute, config, error, geometry, gpu, io, meshgen, pipeline, transfer, types, version}`) so integration tests, examples, and library callers continue working seamlessly.

### 2. Clean CPU / GPU Separation

- `mspt-geom`, `mspt-meshgen`, and `mspt-transfer` are **100% pure-CPU crates** with zero `wgpu` dependency.
- `mspt-accel` owns the runtime dispatch policy (`select_backend`, `resolve_execution`) and all `#[cfg(feature = "gpu")]` `wgpu`/WGSL compute and rasterization pipelines:
  - `gpu::s2` / `gpu::s2_shell` / `gpu::voxel` / `s2_bridge`: certified GPU Monte Carlo S2, GPU voxelization, and resident GPU shell-pair exact S2
  - `gpu::volume_transform`: budgeted tiled GPU volume rotate-and-crop (`crop`)
  - `gpu::render` / `gpu::scene_render`: offscreen STL and opaque VTU scene rasterization (`render`, `mesh-render`)
  - `gpu::tet_candidates`: outward-rounded `f32` BVH superset candidate filter (`state-map`)
  - `gpu::closest_candidates`: `f32` BVH nearest-primitive seed proposer (`closest`)
  - `gpu::s6_parity`: `f32`-certified ray-parity classifier (`mesh` S6)
- `mspt-core::compute` holds `AccelerationMode`, `ComputeBackend`, `BackendCaps`, and GPU memory-budget planners (`exact_memory`, `mc_memory`, `render_memory`) so configuration and pre-probe budgeting work even without the `gpu` feature.

### 3. Pipeline Trait & Execution Domains

Every pipeline implements `mspt_pipeline::Pipeline` (`fn run(&self) -> Result<()>`), running inside a bounded Rayon thread pool (`cpu_max` / `--threads`) so parallel sub-stages and fallbacks share one worker budget:

1. **Microstructure Preprocessing**: `split-filter`, `crop`, `scale`, `forge`.
2. **Particle Packing & Placement**: `pack` (selecting either `placement:` seeded void-aware engine or `packing:` legacy target-distribution engine).
3. **Statistical Analysis & Optimization**: `measure` (exact FFT/direct + MC S2) and `optimize` (multi-island simulated annealing).
4. **Tetrahedral Meshing, Verification & Repair**: `mesh` (S0–S11 conforming tetrahedral generator), `mesh-verify` (`[V1]`–`[V13]` contract verifier & `[V11]` comparator), `tet-repair` (`flip`, `smooth`, `local` repair modes), and `local-cisamr` (local cavity carving, BCC core snapping, and constrained Delaunay transition fill).
5. **Mesh Field Transfer & Geometric Queries**: `state-map` (point-in-tet location) and `closest` (exact nearest triangle/segment).
6. **Visualization & Introspection**: `render` (STL), `mesh-render` (VTU), and `version` (build identity).
