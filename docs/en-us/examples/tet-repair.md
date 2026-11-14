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

## Local mode

```yaml
tet_repair:
  mode: local
  points: repair/points.npy
  tets: repair/tets.npy
  density: repair/density.npy      # 1000 = Al (the film phase, matrix_density), 1 = SiC
  fixed: repair/fixed.npy
  output_dir: repair/local
  limit: 5.0                       # AR target
  min_dihedral: 10.0
  min_height: 0.02
  radius: 0.5                      # patch radius round a seed
  local_surface_tol: 0.0002        # interface triangles stay this close to the reference surface (v2)
  boundary: slide                  # free-face nodes slide on the free reference surface (default: hold)
  boundary_tol: 0.002              # the same tolerance for free faces (default: local_surface_tol)
  cpu_max: 6
  # defaults: ar_ceiling 2 x limit, max_rounds 12, max_patches 64, patch_seconds 600,
  #           total_seconds 5400, max_growth 6, matrix_density 1000,
  #           curve_max = local_surface_tol, feature_angle 30,
  #           v3: active_rings 1 (1000 or more: the whole patch), rescue_rounds 6 (0: never add a node),
  #           edge_ring 7 (4: no edge removal), seams move (hold: seam nodes fixed as v2), retry true
  # surface_tol is not read by local mode (v2); it belongs to smooth mode
```

Version 3 (`tet-repair-local-v3`, 2026-11-13) adds the keys `active_rings`, `rescue_rounds`, `edge_ring`, `seams` and `retry` (defaults above) and treats seams between two non-matrix regions as surface. Measured on 2026-11-13 on Cohesive-Layer inputs (6 workers; limit 5; the first two rows `min_dihedral` 10, `min_height` 0.02):

| Input | Cells | Version | Bad before -> after | AR max | Cells replaced | Nodes added | Wall time | Film change max |
|---|---|---|---|---|---|---|---|---|
| tilted 10.00 % restart | 477,096 | v2 | 1,593 -> 84 | 9.21 | 41,648 | +245 | 66 s | 0.18 nm |
| tilted 10.00 % restart | 477,096 | v3 (defaults) | 1,593 -> 7 | 6.08 | 27,297 | +74 | 32 s | 0.11 nm |
| straight 5.98 %, fold guard (`fold_angle` 30, `fold_tol` 0.01) | 455,935 | v2 | 635 -> 28 | 9.71 | 31,628 | +430 | 71 s | 0.35 nm |
| straight 5.98 %, fold guard | 455,935 | v3 (defaults) | 635 -> 39 | 9.71 | 17,354 | +140 | 28 s | 0.36 nm |
| mesh with new seams (a particle Merge), `min_height` 0.005 | 461,898 | v2 | 47 -> 13 | 6.66 | | | | |
| mesh with new seams, `min_height` 0.005 | 461,898 | v3 | 47 -> 4 | 5.40 | | | | |

No inverted cell and no cell over AR 10 in any of them; interfaces and the pore wall stay within the same tolerances as v2. With `active_rings: 1000` v3 leaves 8 and 39 bad cells and replaces 38,891 and 31,680 cells on the first two inputs: the same quality with more cells touched, hence the default 1. v3 is not ported to the YAFEQ / simHelper ports, and a line node is collapsed only when the line stays within the interface tolerance, so curved lines are rarely coarsened.

Version 2 (`tet-repair-local-v2`) was measured on the two Cohesive-Layer cases with the config above (limit 5, `min_dihedral` 10, `min_height` 0.02, `radius` 0.5, 6 workers): straight layout 455,935 cells, 602 bad -> 28 (0 inverted, 0 over AR 10, AR max 9.71, 150 thin-film cells), 50 s; tilted layout 470,008 cells, 1,986 bad -> 31 (0 inverted, 0 over AR 10, AR max 8.25), 41 s. Interface nodes stay within 0.2 nm and face probes within 0.5 nm of the input surface, the SiC volume changes by 1e-6 relative, and results are identical between runs. The transcript and report below are from **v1** (`tet-repair-local-v1`, other input meshes, no reference surface), on the Cohesive-Layer tilted 5 % hand-over (477,302 cells, 2,274 bad; lengths in µm); v2 reports `thin_film`, `over_limit` and `dihedral_under` in `before` / `after` and `stopped_by_growth` / `wall_nodes` per patch as well:

```
[tet-repair local] round 1: 2274 bad cells (2274 can seed), 55 patches, 98839 cells in them
[tet-repair local] round 1 done: bad cells 2274 -> 751; wall 0.8 s
[tet-repair local] round 2: 751 bad cells (751 can seed), 40 patches, 74356 cells in them
[tet-repair local] round 2 done: bad cells 751 -> 148; wall 1.1 s
[tet-repair local] round 3: 148 bad cells (148 can seed), 17 patches, 31432 cells in them
[tet-repair local] round 3 done: bad cells 148 -> 27; wall 1.2 s
[tet-repair local] round 4: 27 bad cells (27 can seed), 10 patches, 18176 cells in them
[tet-repair local] round 4 done: bad cells 27 -> 2; wall 1.2 s
[tet-repair local] round 5: 2 bad cells (2 can seed), 1 patches, 1802 cells in them
[tet-repair local] round 5 done: bad cells 2 -> 0; wall 1.3 s
[tet-repair local] round 6: no bad cell left
[tet-repair local] 472618 cells: 2274 bad before, 0 after (0 inverted, 0 over AR 10), 5 rounds; AR max 4.969, dihedral min 10.11, height min 0.02012; 63522 replaced, 58838 new, 137 nodes added; 1.36 s
```

The Python prototype (`seam_local_cut.py --no-merge --auto --keep-rows`, 6 processes) needs 438 s
and 6 rounds for the same mesh. The outputs are byte-identical with `cpu_max: 1` (2.9 s). The
report's `repair` block (one round, one patch and one pass shown, numbers rounded; `params` left out):

```json
{
  "before": { "cells": 477302, "bad": 2274, "inverted": 118, "over_ceiling": 916, "ar_max": 74676.19, "dihedral_min": 0.1629, "height_min": 0.000394 },
  "after": { "cells": 472618, "bad": 0, "inverted": 0, "over_ceiling": 0, "ar_max": 4.9689, "dihedral_min": 10.106, "height_min": 0.020124 },
  "held_nodes": 7411, "nodes_in": 95534, "nodes_out": 95671, "input_nodes_moved": 3716,
  "nonmanifold_faces": 0, "boundary_faces_in": 9126, "boundary_faces": 9126,
  "cells_replaced": 63522, "cells_new": 58838,
  "volume_before": { "1": 110.674747, "1000": 327.946301 },
  "volume_after": { "1": 110.627706, "1000": 327.993342 },
  "stop": "no bad cell left",
  "rounds": [
    { "round": 1, "bad_before": 2274, "bad_after": 751, "can_seed": 2274, "patch_cells": 98839, "seconds_wall": 0.83,
      "patches": [
        { "name": "r1p1", "centre": [5.6268, 2.0087, 3.0254], "cells_in": 1897, "cells_out": 1702, "bad_in": 261, "bad_out": 16, "failed": null,
          "info": { "passes": 11, "rescue_rounds": 3, "collapses": 67, "flips": 88, "splits": 18, "smooth_moves": 161, "h0": 0.1716,
                    "cells_in": 1897, "cells_out": 1702, "wall_faces": 290, "interface_nodes_fixed": 0, "stopped_by_time": false, "seconds": 0.138,
                    "trend": [ { "pass": 1, "cells": 1675, "collapses": 52, "flips": 64, "smooth_moves": 78, "over_limit": 50, "ar_max": 40.26, "dihedral_min": 4.44, "height_min": 0.00848, "improved": true } ] } }
      ] }
  ]
}
```
