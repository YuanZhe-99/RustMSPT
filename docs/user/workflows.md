# Common Workflows

## 1. Microstructure Reconstruction & Statistical Matching

A typical STL microstructure generation chain runs pipelines in dependency order:

```sh
./target/release/rustmspt split-filter --config data/input/split_filter_config.yaml
./target/release/rustmspt pack --config data/input/pack_config.yaml
./target/release/rustmspt optimize --config data/input/optimize_config.yaml
./target/release/rustmspt measure --config data/input/measure_config.yaml
./target/release/rustmspt forge --config data/input/forge_config.yaml
./target/release/rustmspt render --config data/input/render_config.yaml
```

## 2. Deterministic Void-Aware & Aggregate Packing

Use the `placement:` engine whenever reproducibility across thread counts, exact per-particle transform records, frozen void exclusion, checkpoints/resumption, or aggregate clusters are required:

```sh
# Basic reproducible placement
./target/release/rustmspt pack --config data/input/placement_config.yaml --seed 42 --threads 8

# Packing around a frozen void mesh
./target/release/rustmspt pack --config data/input/placement_void_config.yaml

# Aggregate cluster placement (primary-only or mixed fallback)
./target/release/rustmspt pack --config data/input/placement_aggregate_config.yaml
./target/release/rustmspt pack --config data/input/placement_mixed_config.yaml
```

Graceful interruption is supported via `SIGINT`/`SIGTERM` or creating `STOP` inside `outputs.dir`; the engine finishes the current accepted batch/cluster, saves geometry and checkpoints, and records the interruption cleanly.

## 3. Tetrahedral Volume Meshing, Verification & Visualization

```sh
# Generate a conforming tetrahedral mesh from STL surfaces
./target/release/rustmspt mesh --config data/input/meshgen_config.yaml

# Verify against the [V1]-[V13] check catalog and emit a JSON report
./target/release/rustmspt mesh-verify --input data/output/mesh.vtu --json data/output/verify.json

# Compare two runs for bit-identical determinism ([V11])
./target/release/rustmspt mesh-verify --compare run_1t.vtu run_8t.vtu --mode strict

# Render multi-view inspection PNGs
./target/release/rustmspt mesh-render --config data/input/mesh_render_config.yaml
```

## 4. Remesh Repair & Field State Transfer

```sh
# Repair inverted or poor-quality tetrahedra (flip / smooth / local modes)
./target/release/rustmspt tet-repair --config path/to/tet_repair.yaml

# Local CISAMR cavity carving and constrained Delaunay transition fill
./target/release/rustmspt local-cisamr --config path/to/local_cisamr.yaml

# Map solved state sampling points from an old mesh onto a remesh
./target/release/rustmspt state-map --config path/to/state_map.yaml

# Query nearest surface triangles or curve segments
./target/release/rustmspt closest --config path/to/closest.yaml
```
