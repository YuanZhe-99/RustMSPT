# `tet-repair` — 修复翻转和形状差的单元

`tet-repair` 通过翻转和移动节点修复四面体网格中的翻转单元和长宽比超限的单元，同时保留两种材料之间的每一个面。规则见 [`algorithms/tet-repair.md`](../algorithms/tet-repair.md)。

## 输入

| 文件 | 形状 | 类型 | 含义 |
|---|---|---|---|
| `points.npy` | `(n, 3)` | f64 | 节点 |
| `tets.npy` | `(m, 4)` | int64 | 单元 |
| `density.npy` | `(m)` | int64 | 每个单元的材料（非负） |
| `fixed.npy` | `(n)` | int64 | 必须保持不动的节点为 1（例如内聚层的节点） |
| `layer.npy`（可选） | `(k, 3)` | int64 | 固定节点可沿其滑动的面 |

## 配置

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

`padding`（求解前会去掉的材料号）、`joint_tol` 和 `layer` 是可选的。

## 运行

```bash
cargo build --release
./target/release/rustmspt tet-repair --config work/repair/tet_repair.yaml
```

在一个刚由网格生成器输出的闭合网格上捕获（1,152,074 个单元，3 个翻转、21 个超限），不固定任何节点，八个线程：

```
[tet-repair] 1152074 cells: 24 bad before, 13 flips, 6 nodes moved; 0 inverted and 6 over 9.999999990000001 after; 0.24 s
```

在这个网格上，simHelper 的 Python `flip_repair` 采用同样的 13 次翻转和同样的 6 次移动，剩下的最差长宽比也同样是 16.050044441337057；仍然超限的六个单元由其后续步骤（壁上节点沿壁滑动）处理。

## 输出

`points.npy`、`tets.npy`、`density.npy` 和 `report.json`（只列出一次翻转和两次移动，构建标识从略）：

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

## 新增选项

得分阈值 `min_dihedral`（度）和 `min_height`（长度）、`region`（单元编号 `.npy`）及 `rings`（默认 1）、`no_worse`（默认 false）都是可选的：

```yaml
  limit: 5
  min_dihedral: 10
  min_height: 0.04
  region: "work/repair/region.npy"
  rings: 1
  no_worse: true
```

报告的 `params` 会写出这些值，`repair` 块给出修复后的最小二面角和最小高度（`dihedral_min_after`、`height_min_after`）。

> 以上为 `tet-repair-v2` 时抓取的输出。v3 起摘要行还会报告棱塌缩次数（`..., 13 flips, 0 collapses, 6 nodes moved; ...`），报告里多一个 `collapses` 列表，`method_version` 为 `tet-repair-v3`；不开 `collapse` 时修复本身不变。v4 起摘要行还报告棱分裂次数（`..., 0 splits, 13 flips, ...`），报告里多一个 `splits` 列表，`method_version` 为 `tet-repair-v4`；不开 `split` 时其余不变。

## 先光顺模式

```yaml
tet_repair:
  mode: smooth
  points: repair/points.npy
  tets: repair/tets.npy
  density: repair/density.npy
  fixed: repair/fixed.npy
  region: repair/region.npy      # 坏单元
  output_dir: repair/repaired
  limit: 5.0
  min_dihedral: 10.0
  min_height: 0.02
  rings: 2
  surface_tol: 0.005
```

Cohesive-Layer 倾斜 5 % 交接（477,302 个单元，2,274 个坏单元）：

```
[tet-repair smooth] 477302 cells, 2274 bad, 213 clusters -> 39 regions (largest 971 bad / 29498 cells)
  region 0: cluster 971 patch 29498 -> 29499 cells; bad 971 -> smooth 60 -> ops(18) 0  worst 0.988  [13.6 s]
  ...
[tet-repair smooth] 477309 cells: 2274 bad before, 0 after (0 inverted), worst 0.999; 182 removed, 189 new, 3521 nodes moved; 31.92 s
```

Merge 清理另加 `domain`（Al 1000，颗粒 k 为 2000 + k）、`region_only: true`、`surface_collapse: true` 和 `coarsen_beta: 0.7`。

## 局部模式

```yaml
tet_repair:
  mode: local
  points: repair/points.npy
  tets: repair/tets.npy
  density: repair/density.npy      # 1000 = Al（膜相，matrix_density），1 = SiC
  fixed: repair/fixed.npy
  output_dir: repair/local
  limit: 5.0                       # AR 目标
  min_dihedral: 10.0
  min_height: 0.02
  radius: 0.5                      # 种子周围的补丁半径
  local_surface_tol: 0.0002        # 界面三角形距参考表面不超过此值（v2）
  boundary: slide                  # 自由面节点在自由参考表面上滑动（默认：hold）
  boundary_tol: 0.002              # 自由面的同类容差（默认：local_surface_tol）
  cpu_max: 6
  # 默认值：ar_ceiling 2 x limit, max_rounds 12, max_patches 64, patch_seconds 600,
  #           total_seconds 5400, max_growth 6, matrix_density 1000,
  #           curve_max = local_surface_tol, feature_angle 30,
  #           v3: active_rings 1（1000 或更大：整个补丁）, rescue_rounds 6（0：从不加节点）,
  #           edge_ring 7（4：不做棱移除）, seams move（hold：缝上节点固定，同 v2）, retry true
  # 局部模式不读取 surface_tol（v2）；它属于 smooth 模式
```

版本 3（`tet-repair-local-v3`，2026-11-13）增加键 `active_rings`、`rescue_rounds`、`edge_ring`、`seams` 和 `retry`（默认值见上），并把两个非基体区域之间的缝当作表面。2026-11-13 在 Cohesive-Layer 的输入上实测（6 线程；limit 5；前两行 `min_dihedral` 10、`min_height` 0.02）：

| 输入 | 单元 | 版本 | 坏单元 修复前 -> 后 | 最大 AR | 被替换单元 | 新增节点 | 耗时 | 膜厚变化最大值 |
|---|---|---|---|---|---|---|---|---|
| 倾斜 10.00 % 重启 | 477,096 | v2 | 1,593 -> 84 | 9.21 | 41,648 | +245 | 66 s | 0.18 nm |
| 倾斜 10.00 % 重启 | 477,096 | v3（默认） | 1,593 -> 7 | 6.08 | 27,297 | +74 | 32 s | 0.11 nm |
| 竖直 5.98 %，折痕保护（`fold_angle` 30，`fold_tol` 0.01） | 455,935 | v2 | 635 -> 28 | 9.71 | 31,628 | +430 | 71 s | 0.35 nm |
| 竖直 5.98 %，折痕保护 | 455,935 | v3（默认） | 635 -> 39 | 9.71 | 17,354 | +140 | 28 s | 0.36 nm |
| 带新缝的网格（颗粒 Merge），`min_height` 0.005 | 461,898 | v2 | 47 -> 13 | 6.66 | | | | |
| 带新缝的网格，`min_height` 0.005 | 461,898 | v3 | 47 -> 4 | 5.40 | | | | |

三个算例中都没有翻转单元，也没有 AR 超过 10 的单元；界面和孔壁保持在与 v2 相同的容差之内。`active_rings: 1000` 时，v3 在前两个输入上分别剩 8 和 39 个坏单元，替换 38,891 和 31,680 个单元：质量相同，动的单元更多，所以默认取 1。v3 尚未移植到 YAFEQ / simHelper 的对应实现；线节点只有在线保持在界面容差之内时才被塌缩，所以弯曲的线很少被粗化。

版本 2（`tet-repair-local-v2`）用上面的配置在 Cohesive-Layer 的两个算例上实测（limit 5，`min_dihedral` 10，`min_height` 0.02，`radius` 0.5，6 线程）：竖直布局 455,935 个单元，602 个坏单元 -> 28（0 个翻转，0 个超过 AR 10，最大 AR 9.71，150 个薄膜单元），50 s；倾斜布局 470,008 个单元，1,986 个坏单元 -> 31（0 个翻转，0 个超过 AR 10，最大 AR 8.25），41 s。界面节点距输入表面在 0.2 nm 之内，面探针在 0.5 nm 之内，SiC 体积相对变化 1e-6，两次运行结果相同。下面的输出和报告来自 **v1**（`tet-repair-local-v1`，其他输入网格，没有参考表面），算例为 Cohesive-Layer 倾斜 5 % 交接网格（477,302 个单元，2,274 个坏单元；长度单位 µm）；v2 另在 `before` / `after` 中报告 `thin_film`、`over_limit`、`dihedral_under`，并在每个补丁中报告 `stopped_by_growth` / `wall_nodes`：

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

Python 原型（`seam_local_cut.py --no-merge --auto --keep-rows`，6 个进程）对同一网格需要 438 s、6 轮。`cpu_max: 1` 时输出逐字节相同（2.9 s）。报告的 `repair` 块（只列一轮、一个补丁、一遍，数值已取整；略去 `params`）：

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
