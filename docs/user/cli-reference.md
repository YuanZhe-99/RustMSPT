# CLI Reference

Every subcommand runs through `./target/release/rustmspt <subcommand> [options]` (or `cargo run --release -- <subcommand> [options]`).

## Subcommands

| Subcommand | Default Config (`data/input/`) | Purpose | Walkthrough |
| --- | --- | --- | --- |
| `split-filter` | `split_filter_config.yaml` | Split STL into connected components and apply volume/aspect/sharpness/lognormal filters | [split-filter.md](../en-us/examples/split-filter.md) |
| `pack` | `pack_config.yaml` (legacy only; `placement:` requires `--config`) | Particle packing: `placement:` seeded/void-aware/aggregate/settle/compress engine or `packing:` legacy target-distribution engine | [pack.md](../en-us/examples/pack.md) · [pack-placement.md](../en-us/examples/pack-placement.md) · [pack-void.md](../en-us/examples/pack-void.md) · [pack-aggregates.md](../en-us/examples/pack-aggregates.md) |
| `optimize` | `optimize_config.yaml` | Multi-island simulated annealing to match a target `S2(r)` curve | [optimize.md](../en-us/examples/optimize.md) |
| `measure` | `measure_config.yaml` | Compute exact (FFT / direct-shell) and/or Monte Carlo `S2(r)` | [measure.md](../en-us/examples/measure.md) |
| `forge` | `forge_config.yaml` | FFD kinematic axial-compression forging with optional ROI tracking and void densification | [forge.md](../en-us/examples/forge.md) |
| `scale` | `scale_config.yaml` | Unit conversion and uniform mesh scaling | [scale.md](../en-us/examples/scale.md) |
| `crop` | `crop_config.yaml` | CT RAW/TIFF background detection, PCA alignment, resampling, and border trimming | [crop.md](../en-us/examples/crop.md) |
| `render` | `render_config.yaml` | Offscreen STL viewpoint rendering to PNG (CPU QBVH or GPU rasterizer) | [render.md](../en-us/examples/render.md) |
| `mesh-render` | `mesh_render_config.yaml` | Multi-view VTU volume-mesh rendering with filters, colormaps, and transparency | [mesh-render.md](../en-us/examples/mesh-render.md) |
| `mesh` | `meshgen_config.yaml` | Conforming tetrahedral volume mesh generation from STL surfaces (S0–S11) | [mesh.md](../en-us/examples/mesh.md) |
| `mesh-verify` | `mesh_verify_config.yaml` | Contract VTU verification (`[V1]`–`[V13]`), annotation, and `[V11]` mesh comparison (`--compare A B`) | [mesh-verify.md](../en-us/reference/mesh-verify.md) |
| `state-map` | `state_map_config.yaml` | Locate sampling points in a tetrahedral mesh for remesh state transfer | [state-map.md](../en-us/examples/state-map.md) |
| `closest` | `closest_config.yaml` | Exact nearest triangle or segment, point, and distance for batch queries | [closest.md](../en-us/examples/closest.md) |
| `tet-repair` | `tet_repair_config.yaml` | Repair inverted/low-quality tetrahedra (`flip`, `smooth`, or `local` modes) | [tet-repair.md](../en-us/examples/tet-repair.md) |
| `local-cisamr` | `local_cisamr_config.yaml` | Local CISAMR cavity carving, BCC core snapping, and constrained Delaunay transition fill | — |
| `version` | — | Print build identity (`--json` for machine-readable output) | [version.md](../en-us/examples/version.md) |

## Path Resolution Rules

- **Legacy pipelines**: `--config` defaults to `data/input/<pipeline>_config.yaml` relative to the working directory; `--input` and `--output` override config paths directly.
- **Placement engine (`pack` with `placement:`)**:
  - `--config` is **required** (reaching a `placement:` file via CWD-relative default is refused).
  - Relative paths **inside the YAML file** resolve against the **config file's directory**.
  - Relative paths passed on the **CLI** (`--input`, `--output`) resolve against the **current working directory**.
  - `--seed` and `--threads` apply only to `placement:` configs and are rejected if passed with a `packing:` config.

## Environment Variables

| Variable | Values | Effect |
| --- | --- | --- |
| `RUSTMSPT_ACCELERATION` | `auto` \| `cpu` \| `gpu` | Override YAML `acceleration.mode` at runtime |
| `RUSTMSPT_GPU_DEVICE` | Adapter name substring or index | Select a specific `wgpu` GPU adapter (invalid selectors return an error) |
| `RUSTMSPT_UPDATE_RENDER_BASELINES` | `1` | Regenerate committed GA-5 CPU baselines during `mesh_visual_regression_tests` |
