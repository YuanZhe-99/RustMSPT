# Tetrahedral Mesh Repair — `tet-repair`

Reference for the `tet-repair` subcommand: the quality measure, Nelder-Mead and the
repair (`src/geometry/tet_repair.rs`), the pipeline (`src/pipeline/tet_repair.rs`) and
its configuration (`src/config/tet_repair.rs`). The `.npy` I/O is `state-map`'s
([`pipeline-state-map.md`](pipeline-state-map.md)); the point-to-triangle distance is
`closest`'s ([`pipeline-closest.md`](pipeline-closest.md)). The algorithm is
[`algorithms/tet-repair.md`](../algorithms/tet-repair.md).

## Index

| Item | Source | Summary |
|---|---|---|
| `FLAT` | `src/geometry/tet_repair.rs:7` | `1e-30`: a cell with no more volume has an infinite ratio. |
| `RepairParams` | `src/geometry/tet_repair.rs:13` | limit, sweeps, wall_tol, padding, joint_tol, seed, min_dihedral, min_height, region, rings, no_worse, collapse, collapse_tol, split, size, split_ratio; `Default` as the subcommand's defaults. |
| `Collapse` | `src/geometry/tet_repair.rs` | An edge collapsed: node removed, node kept, on a surface or not, where, worst score before and after. |
| `Split` | `src/geometry/tet_repair.rs` | An edge split: its two nodes, the node added, its length and the length wanted there. |
| `Flip` | `src/geometry/tet_repair.rs:24` | A flip taken: kind, where, worst ratio before and after. |
| `Moved` | `src/geometry/tet_repair.rs:32` | A node moved: node, along a wall or a layer, distance, excess before (`None`: inverted) and after, joint pass or not. |
| `ToPadding` | `src/geometry/tet_repair.rs:43` | A flat cell given to the padding. |
| `RepairReport` | `src/geometry/tet_repair.rs:51` | Bad before, to padding, splits, flips, collapses, moves, inverted and bad (score over the limit) after, worst aspect ratio, smallest dihedral angle and smallest height after. |
| `Repaired` | `src/geometry/tet_repair.rs:62` | Points, live cells, densities, report. |
| `aspect_ratio` | `src/geometry/tet_repair.rs:95` | YAFEQ's ratio and the signed volume of one cell. |
| `min_dihedral` | `src/geometry/tet_repair.rs` | The smallest dihedral angle of one cell, degrees. |
| `min_height` | `src/geometry/tet_repair.rs` | The smallest height of one cell (3 V over its largest face). |
| `cell_score` | `src/geometry/tet_repair.rs` | The score: aspect ratio, raised under a dihedral or height threshold. |
| `nelder_mead` | `src/geometry/tet_repair.rs:136` | scipy's non-adaptive Nelder-Mead. |
| `repair` | `src/geometry/tet_repair.rs` | The whole rule: padding, flips, collapses and moves, the joint pass. |
| `TetRepairParams` | `src/config/tet_repair.rs:9` | The `tet_repair` YAML block. |
| `TetRepairConfig` | `src/config/tet_repair.rs:45` | The document. |
| `run_smooth` | `src/pipeline/tet_repair.rs` | `mode: smooth`: the smooth-first repair (`geometry::tet_smooth`, see [geometry-tet-smooth.md](geometry-tet-smooth.md)) and its outputs. |
| `SMOOTH_METHOD_VERSION` | `src/pipeline/tet_repair.rs` | `tet-repair-smooth-v1`. |
| `METHOD_VERSION` | `src/pipeline/tet_repair.rs:9` | `tet-repair-v4`, written in every report. |
| `TetRepairPipeline` | `src/pipeline/tet_repair.rs:11` | The subcommand's pipeline. |
| `TetRepairPipeline::run` | `src/pipeline/tet_repair.rs:22` | Read, repair, write the mesh and the report. |

## `src/geometry/tet_repair.rs`

### `aspect_ratio(q: &[[f64; 3]; 4]) -> (f64, f64)`
- **Purpose:** YAFEQ's aspect ratio and the signed volume of one cell.
- **Returns:** `(ratio, volume)`; the ratio is infinite when `|volume| <= FLAT`.
- **Side effects:** none.
- **Notes:** simHelper's `yafeq_aspect_ratio` and YAFEQ's `MESH_verification` use the same formula.

### `min_dihedral(q: &[[f64; 3]; 4]) -> f64`
- **Purpose:** the smallest of the six dihedral angles of a cell, in degrees.
- **Returns:** the angle; 0 for a cell with a degenerate face.
- **Side effects:** none.

### `min_height(q: &[[f64; 3]; 4]) -> f64`
- **Purpose:** the smallest height of a cell, three times its volume over its largest face.
- **Returns:** the height; 0 for a cell of no volume.
- **Side effects:** none.

### `cell_score(q, limit, dihedral, height) -> (f64, f64)`
- **Purpose:** a cell's score: its aspect ratio, raised to `limit * threshold / value` when its smallest dihedral angle or height is under the given threshold.
- **Returns:** `(score, signed volume)`; the score is infinite when `|volume| <= FLAT`.
- **Side effects:** none.
- **Notes:** with neither threshold the score is the aspect ratio. simHelper's `cell_score` is the same.

### `nelder_mead(f, x0, xatol, fatol, maxiter) -> (Vec<f64>, f64)`
- **Purpose:** minimise `f` from `x0` as scipy's `minimize(method="Nelder-Mead")` does without `adaptive`.
- **Returns:** the best vertex and its value.
- **Side effects:** calls `f`.
- **Notes:** initial simplex: each coordinate stepped by 5 % (0.00025 when zero); stops when every vertex is within `xatol` of the best and every value within `fatol`, or after `maxiter` iterations.

### `repair(points, tets, density, fixed, layer, prm) -> Result<Repaired>`
- **Purpose:** repair inverted cells and cells whose score is over `prm.limit` by the rule in the algorithm page, inside `prm.region` (grown by `prm.rings`) when one is given.
- **Parameters:** `points` flat xyz; `tets` flat, four per cell; `density` per cell; `fixed` per node (a cohesive layer's nodes); `layer` flat node triples (faces a fixed node may slide along, with `wall_tol > 0`); `prm`.
- **Returns:** `Repaired`, or `InvalidConfig` for ragged arrays, a node index or a region cell index out of range.
- **Side effects:** none.
- **Notes:** deterministic for a seed; ties in visiting order go to the lower index. Never flips between densities or through fixed faces. With `prm.collapse` a collapsed node stays in `points`, unused by any cell. With `prm.split` (needs `prm.size` for every node, else `InvalidConfig`) the nodes splits add come after the given ones in `points`.

## `src/pipeline/tet_repair.rs`

### `TetRepairPipeline::run(&self) -> Result<()>`
- **Purpose:** the subcommand.
- **Parameters:** `self.config.tet_repair` — the array paths, `output_dir`, `limit` (default 10), `sweeps` (20), `wall_tol` (0), `padding`, `joint_tol`, `seed` (0), `cpu_max`, `min_dihedral`, `min_height`, `region` (a `.npy` of cell indices), `rings` (1), `no_worse` (false), `collapse` (false), `collapse_tol` (0), `split` (false), `size` (a `.npy` of the edge length wanted at each node), `split_ratio` (1.5), `mode` (`flip`; `smooth` hands over to `run_smooth`).
- **Returns:** `Ok`, or an error for an unreadable or ragged array, an index out of range, or an I/O failure.
- **Side effects:** reads the arrays; writes `points.npy`, `tets.npy`, `density.npy` and `report.json` under `output_dir`; prints one summary line.

### `run_smooth(c, started, pts, cells, dens, pinned, region) -> Result<()>`
- **Purpose:** `mode: smooth`: run `geometry::tet_smooth::repair_smooth` and write its mesh and bookkeeping.
- **Parameters:** the config block (`limit`, `min_dihedral`, `min_height`, `rings`, `surface_tol` (0.005), `surface_collapse` (false), `region_only` (false), `domain` (a `.npy` of per-cell labels), `coarsen_beta` (0), `coarsen_gamma` (1.6), `cpu_max`), the start time, points, cells, densities, fixed flags, optional region.
- **Returns:** `Ok`, or an error for an unreadable array or an I/O failure.
- **Side effects:** writes `points.npy`, `tets.npy`, `density.npy`, `domain.npy`, `kept_rows.npy`, `removed_rows.npy`, `node_moved.npy`, `new_patch.npy`, `removed_patch.npy` and `report.json` (`method_version` `tet-repair-smooth-v1`) under `output_dir`; prints progress to stderr and one summary line.
- **Notes:** the functions are in [`geometry-tet-smooth.md`](geometry-tet-smooth.md).
