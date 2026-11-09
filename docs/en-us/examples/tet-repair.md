# `tet-repair` — repairing inverted and badly shaped cells

`tet-repair` repairs the inverted cells and the cells over an aspect-ratio limit of a
tetrahedral mesh by flips and node moves, keeping every face between two materials.
The rule is in [`algorithms/tet-repair.md`](../algorithms/tet-repair.md).

## Inputs

| File | Shape | Type | Meaning |
|---|---|---|---|
| `points.npy` | `(n, 3)` | f64 | the nodes |
| `tets.npy` | `(m, 4)` | int64 | the cells |
| `density.npy` | `(m)` | int64 | each cell's material (non-negative) |
| `fixed.npy` | `(n)` | int64 | 1 for a node that must stay (e.g. a cohesive layer's) |
| `layer.npy` (optional) | `(k, 3)` | int64 | faces a fixed node may slide along |

## Config

```yaml
tet_repair:
  points: "work/repair/points.npy"
  tets: "work/repair/tets.npy"
  density: "work/repair/density.npy"
  fixed: "work/repair/fixed.npy"
  output_dir: "work/repair/out"
  limit: 9.999999990000001
  sweeps: 20
  wall_tol: 0.0
  seed: 0
  cpu_max: -1
```

`padding` (a density dropped before a solve), `joint_tol` and `layer` are optional, and so
are the score thresholds `min_dihedral` (degrees) and `min_height` (length), a `region`
(`.npy` of cell indices) with `rings` (default 1), and `no_worse` (default false):

```yaml
  limit: 5
  min_dihedral: 10
  min_height: 0.04
  region: "work/repair/region.npy"
  rings: 1
  no_worse: true
```

The report's `params` then names them, and its `repair` block gives the smallest
dihedral angle and height after (`dihedral_min_after`, `height_min_after`).

## Run

```bash
cargo build --release
./target/release/rustmspt tet-repair --config work/repair/tet_repair.yaml
```

Captured on a closure mesh straight from the mesher (1,152,074 cells, 3 inverted and
21 over the limit), with nothing fixed, eight workers:

```
[tet-repair] 1152074 cells: 24 bad before, 13 flips, 6 nodes moved; 0 inverted and 6 over 9.999999990000001 after; 0.24 s
```

simHelper's Python `flip_repair` takes the same 13 flips and the same 6 moves on
this mesh and leaves the same worst ratio, 16.050044441337057; the six cells still
over the limit are taken by its later steps (a wall node sliding along its wall).

## Outputs

`points.npy`, `tets.npy`, `density.npy` and `report.json` (one flip and two moves
shown, the build identity cut short):

```json
{
  "cells": 1152074,
  "method_version": "tet-repair-v2",
  "params": { "joint_tol": null, "limit": 9.999999990000001, "padding": null, "seed": 0, "sweeps": 20, "wall_tol": 0.0 },
  "points": 232093,
  "repair": {
    "bad_before": 24,
    "flips": [
      { "at": [38.56672477722168, 106.46074867248535, 15.122049808502197], "kind": "4-4", "worst": [4680.393835347047, 2.6704705495733743] }
    ],
    "inverted_after": 0,
    "nodes_moved": [
      { "by": 0.4138909227463959, "excess": [7.555320993042395, 6.050044451337056], "joint": false, "node": 2706, "on_layer": false, "on_wall": false },
      { "by": 0.4510407099831562, "excess": [8.871621240332852, 5.574087516703868], "joint": false, "node": 173019, "on_layer": false, "on_wall": false }
    ],
    "over_limit_after": 6,
    "ratio_max_after": 16.050044441337057,
    "to_padding": []
  },
  "tool": { "name": "rustmspt", "version": "0.2.1" },
  "wall_time_s": { "read": 0.041, "repair": 0.243, "total": 0.321 },
  "workers": 8
}
```

> Captured with `tet-repair-v2`. Since v3 the summary line also counts edge collapses (`..., 13 flips, 0 collapses, 6 nodes moved; ...`), the report carries a `collapses` list, and `method_version` is `tet-repair-v3`; without `collapse` the repair itself is unchanged. Since v4 it also counts edge splits (`..., 0 bad before, 0 splits, 13 flips, ...`), the report carries a `splits` list and `method_version` is `tet-repair-v4`; without `split` nothing else changes.

## Smooth mode

```yaml
tet_repair:
  mode: smooth
  points: repair/points.npy
  tets: repair/tets.npy
  density: repair/density.npy
  fixed: repair/fixed.npy
  region: repair/region.npy      # the bad cells
  output_dir: repair/repaired
  limit: 5.0
  min_dihedral: 10.0
  min_height: 0.02
  rings: 2
  surface_tol: 0.005
```

On the Cohesive-Layer tilted 5 % hand-over (477,302 cells, 2,274 bad):

```
[tet-repair smooth] 477302 cells, 2274 bad, 213 clusters -> 39 regions (largest 971 bad / 29498 cells)
  region 0: cluster 971 patch 29498 -> 29499 cells; bad 971 -> smooth 60 -> ops(18) 0  worst 0.988  [13.6 s]
  ...
[tet-repair smooth] 477309 cells: 2274 bad before, 0 after (0 inverted), worst 0.999; 182 removed, 189 new, 3521 nodes moved; 31.92 s
```

The Merge cleanup adds `domain` (Al 1000, particle k 2000 + k), `region_only: true`,
`surface_collapse: true` and `coarsen_beta: 0.7`.
