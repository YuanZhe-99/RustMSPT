# 增量 PLAN：低阶 SAMR、保特征几何与性能

**日期：2026-11-03。审阅基线：`meshgen` / `4b783e87c2ca23d07ffd16afd56d3e8a982df6e9`。**

本文件是 [主计划](PLAN_mesh_generation.md) 的增量执行说明，细化 M-4.5/M-4.5b、M-4.6、M-5、M-6.5/M-6.8；已有任务的完成状态保持原记录。本文的 **LS-0 进行中（见“LS 进度记录”），LS-1..LS-8 待实施**。本次完成的是文档审阅、方案和外部调研，没有运行新的网格/性能实验。

## 0. 给接手 Coding Agent 的结论

用户要的是：**平滑曲面在明确误差内近似；真正锋利的边、角、交线准确保留；背景网格之下通常只细化 0–2 级。**

采用一条明确路线：

> 固定背景与资源预算 → 建立原始特征/接触约束 → 保特征的有界曲面简化 → 在有效曲面上切割并显式恢复特征 → 只对未满足的局部约束细化 → 独立验证误差、拓扑和 FEM 质量。

关键不是把 `max_level` 改成 2，也不是把验证器容差一起调大。必须同时减少切割前的曲面约束数量、解决粗网格上的特征恢复，并让细化停止条件读懂近似几何语义。**SAMR 级数、曲面三角片数、局部 Steiner 点数、最终单元数需要分别受控。**

阅读顺序：本文件 → 主计划 §11 的最新进度/§12 的决策 → 三份 `SPEC_meshgen_*` → `docs/en-us/algorithms/meshgen-cut.md` → 相应函数参考。主计划 §2 是 **2026-09-01 历史审计**，不能当当前状态。本文是待实施设计，不直接修改冻结规范；LS-1 必须先完成规范增量。

## LS 进度记录

**2026-11-05，LS-0 第一轮（微集 a1–a4）。** 构建：`4b783e8` + 本轮 runner 改动，release，8 线程，`--jobs 1`；数据在 `data/output/low_samr_ls0/`（`build_identity.txt`、`baseline.{txt,json}`、`ladder.{txt,json}`、各案例 `gated/<case>.mesh.log`）。`run_acceptance.py` 新增 `--ladder CELLS:L0,L1,...`：去掉两个分数，固定背景并只改级数。

| 案例 | 现有矩阵配置 tets / `[V13]` | bg12 L0 | bg12 L1 | bg12 L2 |
|---|---|---|---|---|
| a1 球 | 36,830 / PASS | 19,023 / PASS | 同 L0（逐字相同） | 同 L0 |
| a2 立方体 | 131,612 / PASS | 14,797 / PASS | 48,413 / **FAIL** cover 98.512 % | 同 L1 |
| a3 球∩立方体 | 209,198 / FAIL on 99.991 % | 20,624 / FAIL on 99.606 % | 53,291 / FAIL cont/cover/on 100.000 % | 110,343 / FAIL on 99.997 % |
| a4 嵌套 | 1,477,063 / FAIL cover 99.948 % | 21,737 / PASS | 30,930 / **FAIL** cover 97.931 %，体积 0.247 % | 86,127 / FAIL cover/cont 100.000 % |

`[V1]`/`[V3]`/`[V9]`/`[V10]` 全部 PASS。墙钟（含 `RUSTMSPT_PLC_DIAG` 普查）现有配置 a1 2.6 s、a2 3.5 s、a3 13.6 s、a4 38.9 s；bg12 下全部 ≤ 8.7 s，峰值 ≤ 183 MB。结论与见证：

1. **级数不是主要成本来源；源才是。** a1 在 bg12 下 0 个 sizing 源，L0/L1/L2 网格逐字相同，L0 即精确 PASS，单元数为现有矩阵配置的 52 %。现有矩阵配置的 a1 是 16³ 背景（h=0.0866，4,096 叶），同样 0 源；差别全在背景格数。
2. **级数增加不单调。** a2 在 L0 PASS，L1/L2 FAIL（168 个锁曲线源只要求一级）：唯一的跨折面面片在立方体最大角 (0.7622, 0.7622, 0.7622)，面积 2.9e-4，外加 1 个误标胞（1.79e-6）。a4 在 L0、L2 通过，L1 FAIL：嵌套小立方体上 24 个跨折面面片、14 个离面节点，体积误差 0.247 %。这两处是 LS-4（粗网格角点/锐边恢复）的最小见证，位于过渡区，先于任何近似模式工作。
3. **a3 的残余与级数无关**：L0 99.606 %、L2 99.997 %、现有配置 99.991 %，L1 恰好 100.000 %，其 FAIL 来自 22 个面积约 3e-8 的面片部分越出输入面（显示精度下为 100.000 %）；a4 L2 同类 12 个。
4. **更正 §6.1：** `[STAGE-RSS]` 读的是 `/proc/self/status` 的 VmHWM（进程高水位，单调），所以 `perf_envelope.py` 取各阶段最大值即为截至最后一个阶段行的进程峰值，不会漏掉阶段内部峰值；漏掉的只有最后阶段行之后的少量工作。无需 `/usr/bin/time`（本机也未安装）。

**2026-11-05，LS-4 第一项落地：胞内输入顶点送 §7.4。** a2 L1 的唯一 FAIL 是立方体角点 (0.7683)³ 严格位于格胞 30830 内部：三条棱只在该胞的面上留下已有节点（棱穿面处），没有任何“增强面”，于是该胞未进 §7.4，§6 的表用过三个切点的一个平面把角削掉（`prov 1`、`plc 0`）。新增 `cell_holds_input_vertex`（`cut/plc_pass.rs`）：某组分 S8 多边形的顶点距四个面平面都超过 `weld` 时，该胞与升级胞同样送 §7.4。结果：

- 扫描 bg12：a2 L1/L2 FAIL → **PASS**（cover 98.512 → 100.000 %，误标 1 → 0，48,413 → 48,418 tets）；a4 L1 FAIL → **PASS**（cover 97.931 → 100.000 %，体积误差 0.247 → 0.000 %，30,930 → 30,954 tets）；其余 9 个运行指标完全相同。
- 全矩阵 27 例（`acceptance_ls1` 对 `acceptance_zs21`）：检查状态、tets、cont/cover/on 全部相同，`[PLC-PASS]` traced 计数逐一相同——规则在现有矩阵配置上从未单独触发。
- R-P2：a2/a4 bg12 L1 在 1 与 8 线程下 delivered/contract 逐字节相同。
- 回归测试 `a_corner_inside_a_cell_is_not_cut_off`（a2 立方体，bg12 L1 全流水线）：关闭该规则时失败（立方体少 1.02e-6），开启时通过。均匀格子上的同类测试在旧代码下也通过，已弃用——缺陷只出现在过渡胞。

**2026-11-05，LS-0 第二轮（`50960be`，45 次运行，`data/output/low_samr_ls0c/`，只留日志/JSON）。** `[V1]`/`[V3]`/`[V9]`/`[V10]` 全部 PASS。

| 案例 | bg8 L0/L1/L2 | bg12 L0/L1/L2 | bg16 L0/L1/L2 | bg24 L0/L1/L2 |
|---|---|---|---|---|
| a1 | P/P/P（11k/22k/22k） | P/P/P（19k） | P/P/P（37k） | P/P/P（93k） |
| a2 | P/P/P（3.4k/25k/25k） | P/P/P | P/P/P（30k/82k/132k） | P/P/P（88k/163k/373k） |
| a3 | F+V6/F/F | F/F/F | F/F/F | F/F/F+V6 |
| a4 | P/F/F | P/P/F | P/P/P | P/P/P |
| a6a | — | F 94.862 % / F 99.926 % / F 99.966 % | — | — |
| a7a | — | P/P/P（17k/43k/262k） | — | — |
| a8 | — | F 98.343 % / F 99.894 % / F 99.672 % | — | — |

（P/F 为 `[V13]`；百分比为 on%。）分三类：

1. **显示精度以下的残片**（on/cont/cover 在三位小数下都是 100.000）：a4 bg8 L1 为 25 个“越出输入面”的面片，总面积 1.1e-7；a3 bg16 L0 为 36 个，总面积 4.9e-6。量级是 eps 以下的薄片，待按 D-13 的口径核对，不是结构性缺陷。
2. **结构性缺陷，且与级数无关**：a3 bg8 L0 越面面积 1.43e-3，并伴有 12 处 `[V6]` 区域相邻错误；a8 bg12 L1 有 44 个输入面缺失（cover 98.012 %）；a6a bg12 L1 有 15 个离面节点。三者都在交线或接触处，属于 LS-4。
3. **非单调**：a3 bg24 L2 比 L0 差（10 处 `[V6]`）；a8 L2 的 cover 比 L1 差。“加一级就更好”不成立，LS-5 的细化必须以可测的改善为条件。

成本：a1 在 bg8 L1 用 2.2 万 tets 即精确通过，现有矩阵配置要 3.7 万；a2 在 bg8 L0 只用 3,422 tets 即精确通过。

**a3 bg8 L0 定位（2026-11-05）。** 12 处 `[V6]` 都是格胞 847 与 1122 的四面体相邻（交线上、立方体 x=0.5 面附近，约 (0.498, 0.62–0.64, 0.33)），两胞均为 `plc_path 4`：§7.4 拒绝，由面片切分扇填充。`RUSTMSPT_PLC_CELL=847` 显示内核三轮 Steiner 都失败——第 0、2 轮为“a facet edge is not an edge of the tetrahedralisation”，第 1 轮为“neither the boundary nor the facets survive”；外包替换因“the replacement does not preserve the volume”被拒。被网格边穿过的面片边离最近节点只有边长的 1.6e-3–4.5e-3，即交线附近的近退化面片。面片切分扇随后把两组分的分界画在错误的位置。这是主计划 M-2.1 的内核完备性缺口在粗格上的表现：现有矩阵在更细的 h 下把这些面片分散到多个胞里，所以从未暴露。复现：`run_acceptance.py --ladder 8:0 a3`，然后 `RUSTMSPT_PLC_CELL=847,1122 RUSTMSPT_SPLIT_DIAG=1`。

下一步：在格胞 847 上找出是哪条面片边恢复不了（交线段，还是交线附近的短边），据此在内核里补恢复手段，或者在面片切分扇里改为按组分逐个切；验收为 a3 bg8 L0 的 `[V6]` 归零，且全矩阵与 L 扫描没有回退。

**a3 bg8 L0 续（2026-11-05）。** 两处 `[V6]` 簇都在立方体棱与球面的三面交点旁，而且 bg8 下立方体的 x=0.5 面正好落在格面上。格胞 1122 的四面体 5131 整个在球内（节点 1507 距球面向内约 7e-4），却只标了 `{1}`；格胞 847 一侧的 `{2}` 是对的。1122 里立方体的 z=0.3217 面被切成一串从交线顶点放射出去的细条（凸合并在“面减圆盘”的凹区域只能这样拆），细条在胞面附近的裁剪点相距约 5e-5；§7.4 四轮 Steiner 都恢复不了这些细条的边，退给面片切分扇。面片切分扇记下一长串 `[SIDE-TRACE]`（边界三角形被曲面穿过却没有节点落在曲面上），这是 M-2.3 侧别判定的老问题，最终把球的材料丢了。
- **已否定：胞内合并共面细条。** 同组分、共面、共享非交线边、合并后仍凸（允许共线）的面片在胞内合并：a3 bg8 L0 的 `[V6]` 位置一个不变，误标 9→6，但 §7.4 成功的胞 319→260，退给面片切分扇的 43→102。原代码要求“严格凸”是有原因的（共线顶点会锥出零面积三角形，a12 cell 81481）。补丁存于 `data/output/patches/ls4_cell_facet_merge_refuted.diff`。
- 只在“立方体面落在格面上 + 三面交点”时出现：bg8 L0、bg24 L2 出现，bg12、bg16 的所有级数都不出现。归入 M-2.3，不阻塞 LS-5。

**2026-11-05，落地：流水线不再加 LFS 源（owner 决定“先修 a12，再去掉 LFS”）+ 盒面坐标精确。** 先修 a12：其 `[V3]` 失败来自 M-6.2 的轴向拉伸把 z=0.6 算成 0.6000000000000001，S7 的盒面约束（精确相等）把顶面节点当成内部节点，向下拉离盒面 1.5e-3；`build_lattice` 现把每轴最后一个节点精确写成 `SizingField::domain_max`。再去 LFS。全矩阵 `acceptance_ls3` 对 `acceptance_ls1`：
- 检查状态：无任何回退；a7a `[V13]` FAIL→PASS、`[V5]` WARN→PASS；a12 `[V3]` 保持 PASS。
- 网格生成总墙钟 1,148 → 641 s。a9 338 → 173 s（3.09 M → 1.81 M tets），p1 243 → 104 s（3.10 M → 1.56 M），a8 80 → 26 s（1.24 M → 0.62 M），a7a/a7b 27/30 → 5/4 s。
- 记录在案的小幅回退（owner 已决定接受）：on% a8_r 99.980→99.969、p1 99.990→99.987、a12 99.924→99.918；cover a6a_r 98.589→98.490、a6b_r 99.100→99.081；体积误差 p1 1.1e-4→2.8e-4、a7b 8.7e-14→8.0e-6。
- bg12 级数扫描（a1/a2/a3/a4/a7a/a8，L0–L2）无回退；L2 单元数下降（a7a 262,011→86,289，a3 110,343→87,573）。a12 1 与 8 线程逐字节相同；meshgen 全部测试通过。

**性能/GPU 排期（owner 2026-11-05 问“有点慢，有性能优化的计划吗？还有 GPU 加速”）。** 去 LFS 后的阶段时间（`acceptance_ls3`，8 线程，含 `RUSTMSPT_PLC_DIAG` 普查）：a9 173 s = S8 63 % / S9 11 % / S6 10 % / S7 4 %；p1 104 s = S8 51 % / S9 22 % / S6 8 %；a8 26 s = S8 65 % / S9 14 %。按收益排序的 LS-7 任务：
1. 量出 runner 设置的 `RUSTMSPT_PLC_DIAG` 普查在 S8 中的占比；若显著，迭代用小矩阵时关闭（生产不付这笔）。
2. S8：`[S8-TIME]` 分段已存在，找出串行组装与 §7.4 尝试各占多少；串行组装按 §6.2 第 3 条改为“胞内并行算局部提案 → 规范 key 去重 → 按胞序提交”。
3. S9：p1 占 22 %，复用 `bad_list` 缓存后按受影响 star 局部更新，减少全网格重建。
4. GPU（M-7）：S6 奇偶内核已落地；下一批候选是可证书化的批量最近点/距离查询（S7 吸附、S3 扫描、验证器绕数），在 Iris Plus 655 上收益有限，排在 1–3 之后；S8 的精确谓词 PLC 不上 GPU。
5. 迭代节奏：日常只跑原有九例 + a12 + a3r（约 3–4 分钟），全矩阵只在落地前跑。
   **LS-7 进展（2026-11-05）。** (1) 已落地：runner 的 `RUSTMSPT_PLC_DIAG` 改为 `--diag` 开启——a8 上 S8 16.8 → 12.4 s，网格逐字节相同（a3 contract VTU 比对）。(2) a9 S8（75.8 s，不含普查）拆段：逐胞 `cut_one_cell` 16.2 s（已并行）、§7.4 尝试 23.2 s（已并行）、**§7.5 子区域标签 `region_records` 13–14 s**（已并行，新增 `[S8-TIME] region-records` 计时）、串行组装本身只有 1.8 s、界面 3.7 s、T 形修复 5.5 s、刷新 2.6 s。所以“S8 串行组装”不是热点，§6.2 第 3 条降级。(3) `region_records` 慢在 a9 的格子是**自相交实体**，判定走广义绕数，每次 O(全部面)。已否定：格胞盒不碰该实体任何三角形时跳过查询——§7.4 胞本来就在曲面旁，几乎从不触发，13.1 s 不变，已撤回。可行方向（待设计）：自相交实体按**闭合子壳**分别做射线奇偶，按子壳有向体积的符号求和（`w = Σ sign_s·[inside_s]`，与 GWN 对闭合不自交子壳等价，能处理空腔），同时加速 S6（a9 vertex parity 8.5 s）；难点是从排列后的面还原子壳——交线边上 4 面共边，不能简单按边连通。
   **实测与否定（2026-11-05）。** 计数器：a9 在 S8 之前共 1,016,772 次绕数判定，CPU 270 s（约 264 µs/次）；射线奇偶 490,631 次，0.65 s。(a) **层次绕数树（远场零阶近似 + 严格误差界 2Ar/(d−r)³，判不准退回全量求和）已否定**：自适应版 100 % 自行判定（1,252,651 次，0 次退回），输出逐字节相同，但不省时间——a9 的格子只有约 7,700 个细长面，查询点紧贴曲面，误差界迫使几乎全展开（S8 80.9 → 82.3 s）。已撤回。(b) 子壳还原有捷径：条件化曲面的 `component` 就是子壳 id（a9：1,604 面、28 个子壳），`ArrangedFace::source_triangle` 指回条件化面。 (c) **按子壳射线奇偶也已否定（对 a9）**：实现后 a9 的格子没有一个实体能启用——条件化的“连通分量”不是单根支杆，共享焊接顶点的支杆连成一个壳，壳 9 内部自身重叠（同一排列面出自同壳两个原始三角形），单壳既不闭合也不自身不相交，前提不成立；输出不变（逐字节）。已撤回。结论：自相交格子的内外判定要快，只能靠减少调用（例如同一 §7.4 格胞内被同一组分面片以外分隔的子区域共享该组分的侧别，按面片邻接传播），或者 GPU 化绕数求和；两者都列入 LS-7 待办，优先级低于 S9。


**2026-11-05，LS-5 初版落地：`background: auto` / `max_level: auto`。** `auto` 背景 = 0.05·D 拟合域盒（主计划远场尺度，不由最细特征反推），`auto` 级数 = 2；两者可与给定值任意组合，`inputs[].max_level: auto` 跟随全局；`[S4/RES]` 标明哪一半是 auto；runner `--ladder auto:auto`。单位立方体上 auto/auto = 背景 12 格 + L2。`--ladder auto:auto` 对比当前矩阵配置：

| 案例 | tets | on% | cover% | 墙钟 | 状态 |
|---|---|---|---|---|---|
| a1 | 36,830 → 19,023 | 100 → 100 | 100 → 100 | 2 → 1 s | 不变 |
| a2 | 131,612 → 48,418 | 100 → 100 | 100 → 100 | 4 → 2 s | 不变 |
| a3 | 139,747 → 87,283 | 99.991 → 99.997 | 99.978 → 99.975 | 10 → 7 s | `[V13]` FAIL（同矩阵） |
| a4 | 1,477,063 → 83,365 | 100 → 100 | 99.948 → 100 | 38 → 5 s | `[V13]` FAIL（同矩阵） |
| a7a | 96,306 → 86,004 | 100 → 100 | 100 → 100 | 5 → 5 s | 不变 |
| a8 | 620,120 → 208,612 | 99.999 → 99.672 | 97.831 → 97.919 | 26 → 10 s | `[V13]` FAIL（同矩阵） |
| p1 | 1,556,367 → 365,921 | 99.987 → 99.776 | 99.905 → 99.833 | 104 → 37 s | `[V13]` FAIL（同矩阵） |
| a12 | 85,765 → 61,562 | 99.918 → 99.978 | 99.936 → 99.977 | 10 → 5 s | `[V6]`、`[V9]` FAIL（见下） |

a8/p1 在 L≤2 下 on% 下降，是 L 上限对细支杆/细孔偏粗的代价，LS-5 后续的局部细化请求要处理它。**已查明（同日）**：a8/p1 auto 下没有任何几何尺寸源的请求低于最细级（按准则统计的“resolution-limited”打印在两例上都不触发，已撤回）；被上限截断的是 K1 的细化请求——`[S7/K1] 1748 / 1701 escalation(s) are at the h_min floor`，这一行就是它们的 `resolution_limited` 报告。所以在 L≤2 下提高 a8/p1 的贴面率不能靠“再细一级”，要靠这些升级胞在 S8 内被正确切出（M-2 的内核完备性），与补充计划 §3.4“锋利边/角走约束恢复，不走 h→0”一致。**a12 首跑暴露了一个与 auto 无关的面三角化缺陷**：拉伸后的格面上，翻边恢复线段时把刚翻出的边又翻回，循环至守卫次数，面被拒；这一个面作为种子把 5,113 个胞排除出 §7.4，on% 89.2 %、cover 45 %、两组分体积各丢约 21 %、T 形修复 73 s。修复（`opposite_edge`：不把刚翻出的边立即翻回）后如上表；原有九例 + a12 + a3r 的默认配置所有指标与 `acceptance_ls3` 完全相同。a12 auto 剩余：盒顶 z=0.6 处球、立方体与盒面交汇处 14 处 `[V6]`、1 个 `[V9]` 曲线节点。**定位（同日）**：全部来自格胞 24520——拉伸后它的一个面正好落在立方体的 y=0.678 面上，另一个面在盒顶。§7.4 四轮 Steiner 均失败（facet edge 不是四面体化的边 / 边界与面片都保不住），面片切分扇得到 `caps [0, 7]`（立方体盖全在胞面上被丢弃，球盖 7 个三角形），结果却只有一个区域、理由 `BUILT`，整胞标为背景——球的材料丢失，球的盒顶切线节点 9419 没有球材料（`[V9]`）。最可能是球盖的边缘在该胞边界（与立方体面重合的格面）上没有对应的迹线，两块沿同一边开口，被“鳍片”规则并回一块；属 M-2.3 的“曲面贴着胞面”类。已核对并否定“格面缺迹线”：`RUSTMSPT_FACE_PROBE=2261,2641,2642` 显示该格面在盒顶边上有迹线点 13349–13354、在另一条边上有交线点 14098–14101，三角化里有 13349–14098–14099–13354 这条链，交线确实在面上。所以问题在面片切分扇对“贴在格面上的边界三角形”分侧（这些三角形的节点都在两个曲面上），与 M-2.3 的 a12 记录同类。**已修复（同日）**：新增的 `[SPLIT-STEP]`/`[SPLIT-FIN]` 打印显示两块沿同一组边开口、开口边全在盒顶 z=0.6 上——被域盒截断的球由位于盒顶平面内的封顶面闭合，盒面上圆内的边界三角形正落在球的表面上，侧别取决于舍入。面片切分扇的点判定改为：采样点落在域盒平面上时，沿该轴往域内挪胞边长的 1e-6 再判定（只对盒面）。a12 auto：`[V6]` FAIL→PASS、`[V9]` FAIL→PASS、on% 99.978→99.997。矩阵 13 例（原九例 + a11/a12/a3r/p1）：11 例完全相同；a12 默认配置误标单元 18→8、cont% 99.9133→99.9175，on% 99.9184→99.9177（−0.0008 点，记录在案）。`[ONE-PIECE]` 诊断行现带切分理由和各组分盖面大小。

**2026-11-05，M-2.5（P3 残差审计）文字部分。** 去 LFS 后全矩阵（`acceptance_ls3`）的 `[V13]` 三项指标与失败条目数（条目数受验证器存储上限 50 截断）：

| 案例 | `[V13]` | cont% | cover% | on% | 越面面片 | 缺失输入面 | 离面节点 |
|---|---|---|---|---|---|---|---|
| a1 | PASS | 100.000 | 100.000 | 100.000 | 0 | 0 | 0 |
| a2 | PASS | 100.000 | 100.000 | 100.000 | 0 | 0 | 0 |
| a3 | FAIL | 99.988 | 99.978 | 99.991 | 34 | 16 | 0 |
| a4 | FAIL | 99.979 | 99.948 | 100.000 | 30 | 20 | 0 |
| a6a | FAIL | 99.999 | 99.576 | 100.000 | 22 | 9 | 5 |
| a6b | FAIL | 99.999 | 99.767 | 100.000 | 16 | 5 | 9 |
| a7a | PASS | 100.000 | 100.000 | 100.000 | 0 | 0 | 0 |
| a7b | PASS | 100.000 | 100.000 | 100.000 | 0 | 0 | 0 |
| a8 | FAIL | 99.928 | 97.831 | 99.999 | 3 | 47 | 0 |
| a6a_r | FAIL | 99.975 | 98.490 | 99.993 | 38 | 12 | 0 |
| a6b_r | FAIL | 99.982 | 99.081 | 99.996 | 43 | 7 | 0 |
| a7a_r | FAIL | 99.998 | 100.000 | 100.000 | 4 | 0 | 0 |
| a7b_r | FAIL | 100.000 | 100.000 | 100.000 | 5 | 0 | 0 |
| a8_r | FAIL | 99.826 | 96.292 | 99.969 | 0 | 50 | 0 |
| p1 | FAIL | 99.843 | 99.905 | 99.987 | 0 | 50 | 0 |
| a3r | FAIL | 99.993 | 99.962 | 99.995 | 27 | 23 | 0 |
| a4b | FAIL | 99.979 | 99.948 | 100.000 | 30 | 20 | 0 |
| a5 | FAIL | 100.000 | 100.000 | 100.000 | 48 | 0 | 0 |
| a9 | FAIL | 99.852 | 99.368 | 99.935 | 0 | 50 | 0 |
| a11 | SKIPPED | - | - | - | 0 | 0 | 0 |
| a12 | FAIL | 99.913 | 99.936 | 99.918 | 28 | 22 | 0 |
| a13p | PASS | 100.000 | 100.000 | 100.000 | 0 | 0 | 0 |
| a14a | PASS | 100.000 | 100.000 | 100.000 | 0 | 0 | 0 |
| a14b | PASS | 100.000 | 100.000 | 100.000 | 0 | 0 | 0 |
| a15 | FAIL | 100.000 | 100.000 | 83.333 | 0 | 0 | 50 |
| a16 | FAIL | 99.894 | 100.000 | 99.894 | 16 | 0 | 17 |

读法：(1) **cover 最差的是自相交格子与旋转接触**（a8_r 96.292、a8 97.831、a6a_r 98.490、a6b_r 99.081、a9 99.368）。覆盖率已经排除了埋在自身并集里的面积（`input_triangles_buried_in_own_union`），所以缺失是真的：a8 的缺失输入面都在支杆交接边附近（每面缺 4–16 %），即交线没被网格边恢复（G6-0）。(2) **cont/on 的残差是交线处的少量越面面片**（a3/a4/a12/a3r 20–35 个），量级 1e-4 以下。(3) a15 的 on% 83.333 是开口立方体的盖子未贴合（M-4.0b 已记），a16 是同体输入两次。(4) 多模态部分（同日）：`run_acceptance.py --focus a3 a8` 的输入/输出对照图存于 `data/output/m25_sheets/`。a8 整体形状正确，残差在支杆交接的凹角——输出有小切角与凸起，正是交线未被网格边恢复（与 (1) 一致）；a3 同类残差在球与立方体的交线上。M-2.5 的结论：剩余 P3 残差几乎全部是**交线/锐边的边链恢复**（G6-0 再开、补充计划 LS-4 的“完整胞内特征登记”），不是标签或尺寸问题。补充核对（同日）：a8 的 47 个缺失输入面，**0 个**与反向共面的输入面重合，所以不是“贴面并排的支杆”造成的度量假象；按最近四面体归因，27 个在 §7.4 成功网格化的胞旁、17 个在未切割格胞旁、3 个在 §6 表格胞旁——§7.4 胞也会漏，说明问题在胞内特征/边链的登记，而不只是哪些胞被送进 §7.4。线索（待核实）：a8 的 S2 报告 **431 个退化邻域**（72 处真相交、144 处共面重叠、864 次重合事件）。S6 按排列面整块判定是否被埋（576 个停用面）；若某邻域退化、面没有沿交线切开，部分被埋的面会被整块停用或整块保留，边界就缺一块（缺失比例 3.6–15.8 %/面与此相符）。**核实结果：否定（2026-11-06）。** 47 个缺失输入面中 42 个落在退化邻域的源三角形里——但 a8 一共只有 180 个输入三角形，其中 168 个（93 %）都在退化邻域里，89 % 只是基数，不构成相关。而且 `CollapsedContactSegment` 在接触分支里只是**记录**，后面照样生成交线段，并不阻止切面。线索不成立，a8 的缺失仍归于交线/锐边的边链恢复。教训：相关性先看基数。

**2026-11-06，M-4.6：`curve_cells` 重测（去 LFS 之后）。** 小集（a2/a3/a4/a6a/a7a/a8/a12）上 1 / 2 / 4：取 1 时 P3 与检查状态和 2 相同、单元数全降；取 4 时单元数升、a7a `[V13]` FAIL。全矩阵 `--curve-cells 1`（`m46_cc1_full`，对照 `acceptance_ls3`，a12 对照盒面修复后的 `ls5_check2`）：总 tets 11,022,919 → 10,233,738（−7 %）；a2 131,612 → 29,682、a5 141,607 → 39,193、a16 151,229 → 28,211、a6b_r 358,309 → 268,534；状态只有改善（a16 `[V13]` FAIL→PASS、`[V5]` WARN→PASS）；a6a_r cover 98.490 → 99.017、a6b_r 99.100 → 99.600；a7 系列体积误差约减半。代价（都在 1e-4 以下）：a12 cont% −0.005 点、a8 cont% −0.00005 点（误标 25→19）、a5 体积误差 2.8e-8 → 3.4e-7、p1 tets +0.16 %。**不是严格更好，作为 D-14 交 owner 决定是否把默认 `curve_cells` 改为 1。** runner 新增 `--curve-cells X`。

**2026-11-06，M-2.3：非星形块可从自身顶点作扇。** a9/p1 的整胞扇大多停在“非星形块从中心作扇会折叠”（a9 18/25、p1 10/14），而雕刻又恢复不了胞面上的边界边。面片切分扇在雕刻之前新增一步：按 key 序找一个能严格看见所有不与其相邻的边界三角形（且距平面超过 `tol`）的块顶点，以它为扇心，不新增节点。效果小：a9 整胞扇 25→24（on% +1.2e-5，cont% +1.2e-5），p1 14→14（tets −11）；其余 13 例完全相同。剩余的块从任何顶点都看不全，确属需要真正约束四面体化的一类。

**2026-11-06，更正 M-2.5：交线/锐边的边链大多已被承载。** `[V9] curve_not_carried` 把“几何上与低编号曲线完全重合的重复曲线”算作未承载：写出器每条网格边只标一个 `curve_id`（最低）。a8 恰有 576 条曲线的每一段都与更低编号曲线重合，正等于原报告的 576 条未承载。新增可选契约列 `CurveShadowedBy`（`curve_shadows`，contracts §2.3 已记录），`[V9]` 据此计数（新指标 `curves_carried_by_a_coincident_curve`）。网格与所有检查状态不变。真实未承载数：a8 0/972（原 576）、a9 28/3191（原 2,295）、a6a 1/34（原 11）、a3 8/114、p1 14/634、a12 3/74、a16 0/30。**因此上面 M-2.5 “a8 的残差是交线边链未恢复”的结论作废**：a8 的曲线全被承载，覆盖率 97.8 % 的缺口另有原因：按几何分类，47 个缺失输入面**全部**与其他支杆相接——37 个与另一支杆的面共面贴合（flush），41 个被另一支杆穿过（两者重叠 31 个）。即缺口在“共面贴合 + 穿插”处，属于 S2 共面重叠（a8 有 144 处）与 S6 按面判定是否被埋的组合，下一步应对照这些面的 S6 `active_face` 判定。补充：`[V13] boundary_missing` 条目的坐标是面的代表点而非未覆盖的采样点（按代表点分类：16 个在另一支杆面上、16 个在所有支杆外、15 个在另一支杆内，无法据此定因）；要定因，先让 `[V13]` 在诊断模式下打印每个未覆盖采样点；a3/p1/a9 的少量未承载曲线仍是 LS-4 的对象。教训：一个从未在重复曲线上校验过的计数，被拿来给整个阶段定性。

**2026-11-06，`[V13]` 覆盖率的采样修正：a8 的“覆盖缺口”大部分是度量假象。** 逐点打印未覆盖采样点（诊断）后发现：65 个中 59 个“两侧都没有材料”。根因是采样网格包含面的棱和角，那里相邻支杆的面恰好穿过采样点所在平面；点在某三角形平面内时立体角的分子为 0，结果取决于 ±0 的符号（Rust 判 0，Python 判 1）。修正：每个采样点先向本面质心挪面尺寸的 1e-6。全矩阵只有覆盖率变化、网格与检查状态全不变：a8 cover 97.831 → **99.694**（未覆盖面 47 → 8），a8_r 96.292 → **98.243**，a9 99.368 → 99.336（以前被误判为“被埋”的点现在如实计入，略降）。至此 a8 剩余 P3 残差很小；最大的覆盖缺口转为 a8_r（98.2）、a6a_r（98.5）。

**2026-11-06，a6a_r 覆盖缺口（98.49 %）定性。** `RUSTMSPT_V13_DIAG`（新增，打印每个未覆盖采样点及两侧材料）显示 22 个未覆盖点都是真边界（一侧有材料），附近有共面网格面但覆盖不到；19 个在细肢上：10 个在 90° 锐边上、9 个在矩形面的对角线（0°）上。`[V9]` 33 条曲线承载 32 条，`[V13]` 离面面积 98.6 % 在曲线附近（`off_surface_near_curve_share`）。即旋转输入下锐边旁的网格面略微离开曲面平面——属 M-2.6（倾斜 float32 输入的条件化），不是边链缺失。**节点来源（同日）**：38 个越面边界面的角点里，自由格点（`node_origin 0`、`constraint_kind 0`）出现 55 次，切割新增点 32 次，吸附到曲线的格点 19 次、吸附到曲面的 8 次；最常见的面是“两个自由格点 + 一个曲线吸附点”。即在细肢锐边旁，材料边界沿格子面走成台阶——细肢比格胞还薄（sheet 区），归 M-4.3（薄区）而非 M-2.6 的条件化。前一句“略微离开平面”的说法据此更正为“沿格子面成台阶”。

**owner 澄清（2026-11-05）：没有“高 SAMR”的运行记录；所指是单元密度高——可能级数不高，但自动尺寸很密。** LS-0 因此不再等外部 config。现有数据已经说明密度来自哪里：现有矩阵用 `h_*_frac` 推出背景，再叠加尺寸源；级数本身不是主要成本。

| 案例 | 现有矩阵配置 | 同样精确通过的最便宜 ladder | 比例 |
|---|---|---|---|
| a1 | 36,830（frac 推出 16³ 背景，0 源） | bg8 L1：22,451 | 0.61× |
| a2 | 131,612 | bg8 L0：3,422 | 0.026× |
| a4 | 1,477,063（`h_max_frac 0.0125` 推出约 46 格/轴背景） | bg8 L0：10,695 / bg16 L0：40,969 | 0.007× / 0.028× |
| a7a | 358,446 | bg12 L0：16,600 | 0.046× |

a4 是最明显的“级数不高、背景太密”：它的 fixture 例外把 `h_max_frac` 设为 0.0125，是为当年的旧网格器补体积误差，而现在 bg8 L0 已能精确通过。LS-5 的 `background:auto` 必须避免这种“细化挪进背景”。

**密度来源（全矩阵 `acceptance_ls1` 日志）。** 几何源只有几百个锁曲线源；真正撑大网格的是三样：(1) **间隙 LFS 源**——a3 5.1 万、a7a 8.7 万、a8 147 万、a9 181 万、p1 99 万；(2) **K1 加密轮**——a8/a9/p1 每轮上千个升级胞，加到下限仍有 1,566/7,299/2,166 个解不掉；(3) **a4 的背景本身**——`h_max_frac 0.0125` 铺出 262,144 个均匀叶胞。

**实验：不加 LFS 源（`data/output/patches/exp_no_lfs.diff`，未提交；`acceptance_nolfs` 对 `acceptance_ls1`，同一套 27 例）。**

| 案例 | tets | on% | cover% | 状态变化 |
|---|---|---|---|---|
| p1 | 3,099,176 → 1,556,391 | 99.990 → 99.987 | 99.885 → 99.905 | 体积误差 1.1e-4 → 2.8e-4 |
| a9 | 3,089,906 → 1,814,483 | 99.935 → 99.935 | 99.294 → 99.368 | — |
| a8 | 1,241,270 → 620,120 | 99.999 → 99.999 | 96.625 → 97.831 | — |
| a8_r | 1,349,145 → 1,032,192 | 99.980 → 99.969 | 96.266 → 96.292 | — |
| a7a | 358,446 → 96,306 | 99.994 → 100.000 | 100.000 | `[V13]` FAIL→PASS |
| a7b | 371,846 → 80,564 | 100.000 | 100.000 | 体积误差 8.7e-14 → 8.0e-6 |
| a3 | 209,198 → 139,747 | 99.991 → 99.991 | 99.962 → 99.978 | — |
| a12 | 152,179 → 85,703 | 99.924 → 99.848 | 99.913 → 99.940 | **`[V3]` PASS→FAIL**，`[V6]` FAIL→PASS |
| a6a_r | 506,938 → 494,749 | 99.993 | 98.589 → 98.490 | — |

其余案例不变（没有 LFS 源）。不是严格更好：a12 的 `[V3]` 失败是域盒顶面 z=0.6 正下方 1e-3–2e-3 处的 143 处边界泄漏（盒体积缺 2.2e-6），属于新分辨率下暴露的共形缺陷，无论最终是否保留 LFS 加密都要修。LFS 加密是 D-10(a) 已定的设计（薄材料区按种类处理），去不去掉由 owner 决定；数据表明在 §7.4 之后它是密度的主要来源，对表面精度的贡献在大多数案例上为零或为负。

## 1. 当前进度和问题：已核对的事实

本节来自 [当前进度卡](data/fixtures/meshgen/acceptance/atlas/progress.json)、主计划 §11、[函数参考](docs/en-us/reference/meshgen.md)；数字为已记录的 2026-10-18/19 实验，不是本次重测。

| 项目 | 当前状态 | 对本增量的意义 |
|---|---|---|
| 交付与共形 | S9/S10/S11、VTU/INP、比较器已存在；进度卡记录 `[V1]–[V3]` 通过、FEM 冒烟 29/29 | 不能再沿用“只到 S8、必然非零退出”的旧状态；冒烟通过不等于 P3/P4 全部达标 |
| 分辨率阶梯 | `background + max_level` 已支持；`L=0` 为均匀背景；任意轴向 cell 数可实现 | 直接复用 M-1.8；级数相对背景，不是绝对 octree 深度 |
| `auto` | **2026-11-05 已接入（LS-5 初版）**：`background: auto` = 0.05·D 拟合域盒，`max_level: auto` = 2，可与给定值任意组合；此前 `resolution()` 拒绝 auto | “Auto SAMR 极高”应先定位为当前 sizing/K1 的细化、外部驱动还是另一二进制；不能假称已找到一个现成 auto 控制器 |
| 近似模式 | `fidelity: {mode: approximate, tolerance_frac: 1e-3}` 已用于 **S9** 的平滑区域收缩/滑动 | 曲面抽稀尚未发生在切割之前，S2/S4/S8 成本已付出；当前角点/中点/重心采样不是连续 Hausdorff 证明 |
| 近似收益 | a1 不达标 tets 13,889 → 27，tets −35%；a3 → 615，tets −23%，`[V5]` WARN | 已证明值得延伸；27/615 仍非零，不能把它写成质量问题已解决 |
| 精确几何残余 | 最新整胞扇：a9 25、p1 15、a12 6、a8_r 2，a6a_r/a6b_r/a8/a11 各 1 | 仍有非星形块、环面块、共面 cap 等结构性困难；近似模式不能授权整胞扇丢特征或材料 |
| 锋利小特征 | p1 已记录约 7° 的输入刀片楔角，局部已到 sizing floor | 增加级数不是通用解；保角与 10° 最小二面角可能数学上冲突，仍属 D-7 |
| 薄区 | M-4.3、M-4.9、内聚层 M-6.7 未完成 | 不能让新 auto 默认依赖尚未通过验收的 sheet/cohesive 路径 |

**已有性能工作必须复用：** `polygons_near`、S2 registry 索引、`curve_pierce_points_grouped`、S6 跨 K1 的 classifier/精确坐标 memo、S9 `bad_list` 缓存、并行有序 VTU 格式化均已落地。S8 已分为 `cut/{plc_pass,assembly,plc_checks}.rs`；不要把这些当待开发的优化。

主计划 M-6.8 记录矩阵阶段时间从 2,193 s 降到约 1,200 s；后期一次分项仍有 S8 636 s、S9 151 s。它们是不同 revision/带并发验证的历史运行，不可拼成当前单案例基准。M-6.5 记录约 1,200–2,100 B/tet 的进程内存，远高于 `perf_envelope.py` 的约 300 B/tet 包络。S6 GPU 已实现，Iris Plus 655 上记录 13.4 → 10.2 s，不能再写“没有 GPU 内核”或许诺端到端数倍加速。

证据导航见 [审阅笔记](research_notes/低阶%20SAMR%20增量方案/current_audit.md)。尚缺用户所指高-SAMR 运行的具体 config、二进制身份和 stage log；LS-0 先取证，不阻塞本文方案。

## 2. 新的几何与级数合同

### 2.1 约束分层

| 对象 | 必须满足 | 允许变化 |
|---|---|---|
| 角点 | 稳定身份、位置、相邻曲线及材料扇区 | 仅数值构造包络内误差 |
| 锋利边、交线、开口 rim、接触边界 | 在输出中有连续网格边链，正确端点/分支/径向材料顺序 | 可细分；初版只删除能证明共线且不承担拓扑身份的冗余分点 |
| 平滑 patch | 有来源的双向距离上界、体积误差和无新相交 | 可减少三角片和改变面内连边，不跟随 STL 的每条剖分边 |
| 平面与接触面 | 平面、双方标签、接触关系保持 | 同一平面内可重剖分；同一几何面只维护一份 |
| 拓扑/材料/共形 | 无新增裂缝、重叠、反转、丢体、乱标签；共享面一致 | 不用近似容差豁免这些检查 |
| 薄壁/细孔/窄隙 | 保留原来的两侧与连通关系，或采用用户明确选择且已实现的建模语义 | 不因“足够接近”自动合并、封孔或消掉刀片 |

“精确保边角”是相对于输入的特征折线及冻结数值规则，不是声称从 STL 恢复了未知 CAD。`envelope.eps_frac` 是数值/条件化尺度，**不是曲面形状误差旋钮**。不得扩大焊接容差、改变 exact predicates 或将所有 STL 顶点锁成真实角点来实现本需求。

### 2.2 几何对象和误差账本

维护三个独立对象，禁止从最终输出反推验收目标：

1. `G_input`：不可变原始输入与文件 hash。
2. `G_ref`：条件化、精确 arrangement、优先级和域盒裁剪后的**有效参考边界**；保留原始来源，条件化造成的位移/拓扑修复单独记账。
3. `G_eff`：只在 approximate 新策略下，由 `G_ref` 生成的简化 meshing surface；在 S3–S9 运行前冻结、保存并散列。S6、S7、S8 必须使用一致的有效几何，不能对 `G_eff` 切割却拿 `G_input` 重判每个近边界子单元。

`D = domain diagonal`；现有调用实际传入的 `tolerance_frac * D` 继续作为用户模型误差 `δ_total`。报告同时给模型单位与归一化单位。对已裁剪/优先级隐藏的 patch，比较其真实可见部分；原始输入中的有意隐藏部分不算漏面。

条件化/重合合并也会消耗误差：若其对同一可见输入的双向位移上界是 `δ_cond`，剩余预算为 `δ_model = δ_total - δ_cond`；负值立即报告冲突。不能只记下条件化误差，却又把整份容差花第二次。原始缺陷修复改变拓扑或尚无位移证书时，必须声明原始输入合同未获认证，不将 repaired-model PASS 说成 original-input PASS。

建议初始分配 `δ_eff ≤ δ_model/2`、`δ_move ≤ δ_model/2`：

```text
d_H(G_ref, G_eff) <= δ_eff
d_H(boundary(M), G_eff) <= δ_move
d_H(boundary(M), G_ref) <= δ_model      # independently checked as well
d_H(boundary(M), visible(G_input)) <= δ_total
```

双向检查按对应 patch/组件及侧别进行；不得让邻近的另一孔壁“代替”本 patch 通过。首次落地令 `δ_move=0`，S9 对简化后的面仍用精确约束；这样先减少输入约束，不同时改两层几何。后续允许 S9 离开 `G_eff` 时，才启用剩余误差份额及新的近似验收合同。

**规范冲突显式处理：** 主计划 M-4.5b 目前设想 P3 对 `G_eff` 精确，现有 S9 又允许离面移动。本增量将 exact 的 P3 与 approximate 的“拓扑/特征硬约束 + 有界误差”分别定义。LS-1 修订 contracts §5、geometry 条件化/切割合同、numerics 的误差界；不把 exact 的 `[V13]` FAIL 全局降为 WARN。配置省略新策略时维持既有行为，明确迁移已有 S9-only approximate 用户。

### 2.3 0–2 级是有资源边界的目标

`h_bg,i = extent_i / background_cells_i`，相对级数 `L` 的边长为 `h_bg,i / 2^L`。输出必须同时包含：背景各轴 counts/实际边长、相对最大级数、绝对 octree 深度、各级 leaf 数、S8 后 tets、Steiner 点。

- 新的 bounded 策略默认 `L_cap=2`，从需求最低级开始，允许只用 0 或 1。
- 背景在 preflight 后冻结。不得为了“显示 L=2”把背景偷偷加密 10 倍；禁止重试时降低 `h_bg`。
- `background:auto` 初版按主计划的 far-field 尺度 `0.05D` 拟合域盒，再检查背景数预算；不由全局最小曲率半径/最薄间隙反推一个极密背景。
- 这与 M-4.6(c) 的 `h_bg <= h_need * 2^L` 有意不同：**只对新的 bounded 策略**取消这种暗中转移细化成本的规则，需在规范增量中列出。
- 所有合法输入不可能同时保证 L≤2、任意小特征精确、固定单元预算和统一质量下限。到达预算时输出带位置/特征 ID 的 `resolution_limited`、`feature_recovery_failed`、`quality_conflict` 或 `budget_exceeded`，而不是成功交付错误网格。状态名称为拟议接口。
- 全局 octree cap 不限制单胞 PLC 的复杂度；另设局部点数/尝试数/最终 tets cap。超限同样显式失败。

## 3. 具体算法

### 3.1 建立不能被简化跨越的特征图

复用 S1 的 feature 检测和 S2 的精确 registry，构造 `FeatureGraph + PatchAtlas`（拟议类型）。

1. 按原有 `feature_angle_deg` 检测 sharp，保留 rim、非流形边和交线；接触 patch、优先级可见边界、域盒交线加入语义约束。参考 S1 的真实 corner，而不是未经筛选的 `ArrangedSurface::corner_nodes`。
2. smooth patch 是由未锁边连接的面集合，不要求整块全局共面，否则球面又会碎成无数 patch。每个 patch 带组件集合、侧别、原始面来源和锁边界。
3. 粗糙 STL 的二面角不总是真实物理锐边。初版保守沿用当前检测，输出疑似伪特征统计；后续显式 feature override 必须用稳定的来源身份表示。禁止为压级数自动删除 p1 的尖鳍。
4. 每条曲线记录端点/分支与参数区间，每个 corner 记录其相邻曲线；生成独立 `FeatureObligation`。即使一个小实体完全落在一个背景胞内、胞角点均在外侧，也必须登记其面/曲线/角点约束。

### 3.2 在切割前构造有效曲面：受约束 QEM + 硬验收

**第一版插在精确 S2 之后、S3 之前。** 这是 M-4.5 的实施顺序调整：先知道交线与接触在哪里，再简化。直接在 S0 分别简化每个 STL 会移动两物体的交线，无法满足精准捕捉；S0 前置加速是后续可证明无交互区域的优化，不是第一版前提。

对每个可简化的 manifold smooth patch：

1. 为顶点累计面积加权平面二次型 `Q = Σ A_f p_f p_fᵀ`（`p_f` 为单位法向的四分量平面方程），以边收缩的 QEM 代价排序；平面/特征约束限制候选位置。QEM 仅用于排序，**不是 Hausdorff 误差证明**。[调研来源 R9](reports/低阶%20SAMR%20增量方案.md)
2. 队列按 `(cost.total_cmp, stable_edge_key)` 排序；初版顺序提交，邻域版本号使过期提案失效。纯候选计算可并行，浮点累计保持规范顺序。
3. 拒绝跨 patch、跨标签、跨材料侧、锁角/锁曲线改变、违反 link condition、退化或翻面、产生自交或新的跨组件相交的收缩。非流形区域原样保留，不能套 manifold link condition 假称已证明。
4. 对变更面的 swept box 做 broad phase，再对相关原始/有效面执行可靠窄相检查；仅检查最终位置不足以证明没有跨过邻壁。接触面共同重剖分，不能两侧独立简化。
5. 每次变更对不可变 `G_ref` 重新认证双向误差；反向检查覆盖该变更的全部 source footprint，并将不变 collar 纳入候选面集合。拒绝累积漂移，不能只比较“本次改前 vs 改后”。
6. 局部允许误差进一步受已认证间隙约束，例如 `δ_patch <= 0.1 * separation_lower_bound`（拟议保守常数）。无可用下界或靠近接触/薄区时锁住该邻域，不猜一个距离。两壁位移预算相加仍须小于原间隙，另验连通与接触关系。
7. 每个闭合可测实体维护顺序更新的有符号体积；全局检查每个可见材料区域的相对/绝对体积误差。自交与优先级重叠使用 union/priority-resolved 体积，不对原始三角汤盲用散度总和。若只具采样参考体积，报告其区间，不能包装为精确体积保证。
8. 满足目标误差后尽量降低面数；最短边/最小面片不是继续细化背景的自动理由。受锁边界所限无法继续简化时报告约束成本。保留旧点到新实体的多对多来源映射。

结束时重建/验证拓扑和查询索引，核对原特征图、接触图、组件身份与材料径向顺序；禁止将简化造成的新相交交给 S2 悄悄接纳。改变的只是允许近似的 patch，不能借新 arrangement 改模型。S4 曲率估计须按有效 smooth patch 的尺度计算，避免重新使用被 arrangement 截短的 chord。

### 3.3 连续误差认证：不能只采几个点

实现可复用的双向 triangle-to-patch 上界验证（拟议 `fidelity.rs`）：

```text
certify_triangle(T, target_patch, delta):
    c = deterministic representative point of T
    [d_lo, d_hi] = bounded distance(c, target_patch)
    rho = upper bound of max(|v-c| for vertices v of T)
    if d_hi + rho <= delta: ACCEPT
    if d_lo > delta: REJECT with witness c
    if certificate work budget exhausted: UNKNOWN
    split T at the longest edge, with canonical tie order; recurse
```

距离函数是 1-Lipschitz，故 `d_hi + rho` 是整个子三角形的上界。顶点/重心只能给下界线索；求最近点和 `rho` 的计算也要含舍入误差界，不能将普通 f64 值冒充 certified interval。可先用“整个 T 属于同一目标三角片/平面覆盖”的精确快路径降低认证成本。

两方向均执行，保留每个 patch 的最大下/上界、未决子面数和工作量。`UNKNOWN` 不是 PASS：简化操作回滚；最终验证未决则不交付合格结果。几何认证自身也受任务数/内存预算约束，避免把 meshing 省下的时间全部花在无限细分验证上。独立 `mesh-verify` 必须能读取冻结的 G_ref/G_eff、来源映射与 hash；缺少目标文件或 hash 不匹配不能跳过后算通过。

另外验证 feature chain 的完整参数区间覆盖、角点星邻域、孔/薄壁连通、材料侧别。**双向距离小不等于拓扑正确**；两片近邻曲面或小孔就是反例。

### 3.4 尺寸场与粗网格特征恢复

平滑区使用曲率弦高预测作为候选尺寸：

```text
chord sag ≈ kappa * ell^2 / 8
ell_candidate = sqrt(8 * delta_shape / max(kappa, kappa_floor))
L_candidate = clamp(ceil(log2(h_bg / h_candidate)), 0, L_cap)
```

这是局部光滑曲面的估算，不是离散 STL 的全局误差证书；最终以 §3.3 为准。`ell_candidate` 是曲面跨度，不直接等于胞边长：按胞的实际对角线和既有 snap 位移界换算 `h_candidate`；零曲率不产生额外 shape 细化，估计器的下限/噪声规则在 LS-1 命名。各向异性背景使用实际轴向尺度/面片跨度，不拿单个 longest edge 偷换最窄方向。曲率与局部特征估计复用现有 across-edge width 修正，不能退回“短 polar edge = 极大曲率”的旧误判。

**锋利边/角走约束恢复，不走 `h→0` 的逼近：**

- 将特征段与背景面/胞相交，face/edge 上的点由规范 registry 一次分配，进入 `FaceTriCache`；共享面仅由其完整约束决定，维持 J1。
- 胞内部的曲线段、角点、闭合 pocket 都进入局部 PLC，不以“是否已有胞边穿越/是否 S7 恰好捕捉”作为存在条件。交线节点同时关联所有相关 patch，不能猜一对组件。
- 复用 `constrained_face_triangulation`、`constrained_tets`、现有 facet recovery 与有守护的 fallback；补齐缺失约束/恢复能力，不重写一套 mesher。
- 必须有网格边链覆盖曲线全区间，位置和径向材料扇区均正确；“几个节点落在曲线上”不够，端点和中点都近曲线也不能替代整条曲线的覆盖。
- 局部恢复失败先分清缺失 trace、K1/pocket、非星形/环面、输入强迫低质量、预算不足。结构性失败记录 dump，不能一律转成更小 sizing source。
- 需要共享面新增点时，通过 face-owned 提案统一更新相邻胞并重试；不得在某胞内单方面往公共面插点。新点总量受资源合同约束。
- 不放宽 S7 的 `0.30*l_min` 移动上限，不重复已被否定的“不断 refine 就能捕获锁曲线”。

### 3.5 有界细化状态机

```text
prepare G_ref, FeatureGraph, immutable G_eff, query indexes
freeze background + resource limits
build a level-0..2 request field from shape estimates and admitted constraints
repeat with deterministic work limits:
    preflight predicted leaves/tets/peak bytes, including strong 2:1 closure
    mesh with existing S4..S9 and explicit feature obligations
    audit topology/materials/features/geometry/quality separately
    if all required gates pass: finalize, verify exported files, deliver
    classify failures by cause and produce local witnesses
    repair recoverable feature/quality neighborhoods at the same level
    if no certified progress and no admissible local refinement:
        emit named unresolved result + diagnostics; stop without success
    mark only failed neighborhoods that can benefit from refinement
    enforce strong 2:1 balance, respecting global and per-input caps
```

每个请求必须带 `reason`、source entity、失败量、预计额外 leaves/tets、可测改善指标。误差已经在预算内的光滑面不因“未逐片复刻原 STL”升级。质量优化按坏单元局部队列处理，不将统一质量失败直接升级整个模型。平衡传播的代价也进入预算。

有限性由级数上限、每胞 PLC/Steiner 上限、全局工作量上限和重复状态检测共同保证。单用 L≤2 不能阻止局部重试死循环。墙钟 watchdog 可中断并保存诊断，但不能决定哪一个几何结果算成功，避免线程速度影响结果。

## 4. 配置与报告接口（区分现有和拟议）

**现在已经可用的配置片段**，但它只设置现有 S9 approximate，不能代表上述算法已实现：

```yaml
meshgen:
  fidelity: {mode: approximate, tolerance_frac: 1.0e-3}
  sizing:
    background: {cells: [24, 24, 30]}
    max_level: 2
```

**以下是 LS-1 待冻结的扩展草案，当前不可执行。** 保留现有字段，新增字段在 parser、hash、验证器、文档与示例中一起落地；资源数值是开发用例示意，非所有模型的生产默认值。

```yaml
meshgen:
  cpu_max: 8                              # Proposed: one pipeline-wide worker budget
  fidelity:
    mode: approximate
    strategy: feature_envelope             # Proposed; absent preserves legacy semantics
    tolerance_frac: 1.0e-3
    volume_error_rel: 0.01                 # Proposed, per visible material; calibrate
  sizing:
    background: {cells: [24, 24, 30]}
    max_level: 2
  resources:                              # Proposed deterministic work/memory limits
    max_background_cells: 100000
    max_leaf_cells: 1000000
    max_tets: 4000000
    max_steiner_per_cell: 64
    max_plc_attempts_per_cell: 3
    max_adaptation_rounds: 6
    max_quality_passes: 6
    max_certificate_subtriangles: 1000000
    memory_limit_mb: 4096
```

`background:auto`、`max_level:auto` 随 LS-5 实现；新策略下 `auto_level_cap` 建议 2。先固定背景测试 0/1/2，再开放自动组合。每个字段须有单位、默认、非法值、互斥/依赖关系；新配置 typo 必须报错。`1e-3D` 和 1% 体积误差是**待校准初值**；LS-0 增加 `tolerance_frac = 1e-3 / 2.5e-3 / 5e-3` 的误差–成本表，选符合“大致曲面”要求的预设，而不是沿用过严阈值。小实体还需相对自身尺度的局部约束，不能被大域的容差吞没。全局认证/适应计数在整个 run 内累计，不能每次重试清零；每胞限制须说明父子胞 lineage 下如何累计。

报告至少包含：

- 输入/参考/有效曲面的 hash、patch/feature 来源关系、条件化改动、容差分配及已使用量。
- 每级 counts、实际最小边长、触发细化的原因直方图；被 cap 限制的请求及局部见证。
- 曲线覆盖的长度区间/缺口、角点偏差与邻接；双向几何误差的上下界及 unknown 数；每材料体积误差。
- 原始 P3 指标与新 profile 指标并列，明确 profile、目标几何及验证器版本；不比较两个不同合同的 PASS 数量。
- 阶段时间/累计重建次数、进程峰值内存、各阶段存活数据、最终 tets/nodes、局部 PLC 分支、缓存命中、CPU/GPU 实际后端。
- `complete` 必须由交付文件的验收决定；程序退出 0 或写出了 VTU 不能等价于任务完成。未达标文件只作明确标识的 diagnostic artifact。

## 5. FEniCS 可以借鉴什么

已检索并读取官方 DOLFINx/Basix/FFCx 文档；以 **DOLFINx 0.11.0** 固定版本为主要依据。详细出处及限制见 [FEniCS 调研](reports/低阶%20SAMR%20增量方案.md)。

| 可借鉴做法 | 本项目的落点 | 边界 |
|---|---|---|
| Topology 与 Geometry/coordinate map 分开 | `FeatureGraph/PatchAtlas`、有效曲面、体网格及来源映射分开；移动几何后只失效相关缓存 | 提高解空间阶数不会让当前 C3D4 的平面面片自动变曲面 |
| MeshTags、EntityMap、parent cell/facet | 将角/边/面/体身份及细化来源作为一等数据；S9、导出后仍能验锋利特征 | 单值 MeshTags 不能直接替代本项目多组件集合；需要字典键/旁表且不能丢 side orientation |
| Marker + skeleton closure 的局部细化 | 将“哪里误差超限”与“如何共形传播”分开，输出父子 lineage | DOLFINx 的 Plaza 细化不是任意 STL 特征恢复算法；本项目继续使用强 2:1 octree 和 J1 |
| 显式拓扑邻接与两阶段空间查询 | 有序 CSR/面邻接复用；AABB 候选后执行本项目可靠几何判定 | 不能把包围盒碰撞当曲面相交或材料内外；过大 padding 会毁掉查询复杂度 |
| `pack_constants/pack_coefficients` 复用不变数据 | 已有 S6 memo 等继续复用；为有效曲面、S9 star 查询建立有版本的 prepared 数据 | 只是预处理复用的设计借鉴，不移植 FEM assembly 的算法到切割 |
| FFCx/Basix 的 reference entity、orientation、专用 kernel | 共形表/排列和 patch 引用一次准备，热循环只处理局部结构 | 不引入 UFL/JIT 来执行不规则 PLC；不套用 FEM 浮点归约替代 exact predicate |
| strong/weak scaling + 分阶段基准 | 固定同一输入和几何合同测扩展率；将 setup、meshing、verify、I/O 分开 | MPI/PETSc 求解器速度不等于本 mesher 速度；先完成单机 Rayon 与内存工作 |

高阶几何是后续独立路线：要增加坐标节点、Jacobian 全单元检查、高阶导出及求解器兼容性，不能作为本次低 SAMR 的前提。Gmsh 负责官方 demo 中的网格生成；本方案的受约束 QEM/曲面误差认证是我们的算法组合，不归功于 FEniCS。

## 6. 性能计划：先少做，再复用，再并行

### 6.1 基准先成立

沿用 `run_acceptance.py`、`perf_envelope.py`，扩展而非再建一个互不兼容的 harness。

- release 二进制先构建一次，记录 commit/dirty/features/rustc、CPU/内存/GPU、配置和输入 hash。测试期间不得并行编译或跑其他矩阵。
- 同一 config、同一背景、同一 profile 在 1/2/4/8 workers（不超过可用物理预算）分别运行；`--jobs 1`，验证/渲染不得与下一案例计时重叠。
- 一次 first-process 结果单列；一次 warm-up 后至少五次计时，交错 A/B 顺序，报告原始值、median、范围/IQR。操作系统 page cache 没受控时只能称 first-run/warm，不能声称真正 cold-cache。
- 核心时间、含验证/I/O 的端到端时间分别报告；生产 timing 关闭 `RUSTMSPT_PLC_DIAG` 等重诊断，另做相同诊断条件的可复现检查。
- `perf_envelope.py` 当前取的是 **stage 边界采样 RSS 的最大值**，不保证捕获阶段内部峰值；补 `/usr/bin/time -v` 或子进程 VmHWM，阶段 RSS 保留但不能冒充阶段峰值。
- 指标：最终与峰值 tets/nodes、lattice faces、cut cells/PLC attempts、candidate pair 数、exact escalation、每次 K1 的增量和重建次数、分阶段耗时、live/peak bytes、实际 worker 数。只报 tets/s 会掩盖几何难度，必须带分支工作量。

两条独立比较线：**固定输出的性能优化**要求几何输出一致；**exact vs 新近似 profile**报告误差/特征/质量/单元数/成本的 Pareto 表，不能把更低精度称作同工作量加速。近似模式之间的优化在相同误差合同下比较。

### 6.2 按证据优先的工程任务

1. **少生成约束和单元（LS-2..5）**：减少 `G_eff` 面数、普通光滑区的 PLC 复杂度及无效 K1 重试。全体积均匀加一级理论上约 8 倍胞数，实际自适应不一定 8 倍；记录增长来源，不能直接套倍数。
2. **控制 S7/S8 的存活数据**：消费式移交、sparse trace、紧凑 incidence/CSR；局部 PLC 临时数据按字节预算分批，不把全部大 `CellResult` 同时留在内存。复用已做的 sparse chords 等优化，先测剩余副本。
3. **优化 S8 的剩余串行组装**：独立胞计算产生局部 symbolic IDs/有序提案 → 规范 key 去重与 prefix offsets → 按胞序提交。共享面 interning 仍单一权威；不能用 `Mutex<Vec<_>>` 竞争输出顺序。
4. **S9 局部维护**：复用 `bad_list` 缓存，用受影响 star 更新邻接/质量；先减少全网格 rebuild，再研究冲突图的独立操作批次。独立批次若改变旧贪心序列，即是算法改动，不能宣称字节不变；需单独几何/质量基线和 worker 确定性验收。
5. **运行期缓存**：已有 S6 跨 pass 缓存保留。新增 cache key 至少含 reference/effective geometry epoch、active-patch/priority、坐标、tolerance policy、拓扑 epoch；输出 ID 的 compact/remap 后重映射或失效。禁止仅按 node index 命中陈旧几何。
6. **一个 worker/内存预算**：`mesh` 全流程在一个 Rayon pool 中运行；原有 meshgen 未见独立 `cpu_max` 配置，LS-1/7 显式接入。每任务 scratch 随并发数计费，池内不再套池；成本小的循环需粒度阈值。
7. **GPU 按占比进入**：保留现有 certified S6 parity。只在新 profile 后仍热的候选搜索/批量距离上评估增量，统计传输、认证率、CPU 回退和总时间。GWN 用 signed crossings 替代已在 a8 被证伪，不重试该错误。禁止 CUDA 主路径及未经证书的 f32 决策。

预估内存按 `base geometry + topology + live mesh + caches + worker_scratch + in-flight plans + output staging` 计费，旧/新同时驻留的峰值不能漏掉。估计超过 cap 在分配前拒绝；增长点做 checked arithmetic、fallible reserve 和预算检查。进程 RSS/驱动开销另测，不能声称简单 B/tet 公式就严格控制操作系统峰值。

### 6.3 验收目标，不是预先兑现的速度承诺

- 硬门槛：新低阶策略不超过冻结背景、L cap、显式工作量预算；失败有原因；完整特征和拓扑不交换性能。
- 同输出优化：新鲜 baseline 上，若耗时/RSS 回归超过 `max(10%, 基线相对噪声阈值)`，做第二轮独立复测并解释；持续超过门槛不得以其他案例的平均提升掩盖。基线高噪声先重建测量环境。
- 首阶段优化目标：a9/p1 的峰值 RSS 降低 ≥30%，主要 S8/S9 热段降低 ≥20%；数字需 LS-0 后固定基线，**尚无本次测量证明能达到**。
- 低阶算法目标：普通曲面/锋利边角用例在 L≤2 达到 §7 全部合同，并给出对旧 exact 的单元和时间变化；不用“所有案例都减半”代替验收。
- 主计划 M-6.8 的端到端吞吐目标和 M-6.5 的预算仍存在；新基准要说明与旧主机/并发/I/O条件的可比性，不把旧目标静默改小。

## 7. 验收矩阵与反例

所有新 profile 的正例都验：正 Jacobian、无 folded-face/重叠、共享面/域盒闭合、正确材料/组件/标签、角点及完整边链、双向误差已认证、体积、FEM 质量、预算、1/8 workers 确定性。全局总量正确不能替代逐组件检查。`V1` 正定向和 `V3.folded_face` 也不能单独排除不相邻单元的空间重叠：变形/重连的局部事务须对外部邻域做碰撞守护，新增非相邻重叠负例验证该路径，最终审计不能只数共享面。

| 用例 | 要揭示的错误 |
|---|---|
| a1 球，粗/密两种 STL，同一背景 L=0/1/2 | 复杂度不应线性追逐无意义的输入剖分；允许边界不同，但均过同一误差合同 |
| a2 立方体 + 非整格平移/一般旋转 | 12 条锐边和 8 个角必须逐项有对应；不能仅轴对齐成功 |
| a3/a3r 球-立方体相交及优先级 | 交线不移动、不缺段，隐藏面不是漏面；重叠区域材料集合正确 |
| a4 小嵌套体 + 完全处于单胞内的封闭体 | 不以节点全外为由吃掉小体，不靠全局加密补救 |
| a6/a7 及 rotated 版本 | 接触图和两壁保持；窄隙不可因全局 Hausdorff 通过而焊接 |
| a8/a9、p1 | 真正困难的 PLC 与内存峰值；p1 锐楔应给出质量冲突见证，不能抹平它换 PASS |
| a12、a11 | 域盒共面、非立方拉伸、开放 sheet；共享 face-cache 和 rim 不破坏 |
| 新尖角/短折线/曲线闭环 | 删除一小段边链、圆化一个角、反转材料扇区，必须触发 feature FAIL |
| 新“所有采样点都近、三角片内部越界” | §3.3 连续上界能失败；只有旧的七点采样不得误报 PASS |
| 新近邻孔/薄壁、小孔封闭 | 双向距离可能很小但拓扑改变，必须失败 |
| budget/UNKNOWN/重复重试 | 不自动加深、不放宽精度、不返回完整成功；不覆盖上一份合格交付 |

质量仍用 owner 的 `min_dihedral >= 10°`、`AR < 10` 及原始 `[V4]` 报告。输入强迫的 <10° 楔角列为 `quality_conflict`，附局部输入角度与元素；D-7 未决定前不自行添加免检 PASS。

视觉验收继续使用 `render_focus.py`：原始/参考、有效面、最终材料边界同相机叠加，放大锐角、交线、薄区；颜色显示距离/实体身份。不得只渲染漂亮的最终网格。

FEM：复用已有 `fem_smoke.py`；增加可选 DOLFINx 0.11.0 读取坐标/连通 + cell/facet tags 的集成检查。P1 patch test/Poisson 证明可求解，不证明界面几何准确；增加具有曲面/材料界面敏感性的解析量或高保真参考解，在固定几何合同下比较误差/DOFs。高对比材料要验界面通量与总量。普通环境未安装 DOLFINx 时明确记录集成检查未执行，不让核心 Rust 测试依赖它。

## 8. 可执行分期与接手边界

每阶段提交前更新主计划对应 M 项、本文件状态、`AGENTS.md`、英文函数/算法/示例文档及中文镜像。新增函数带 `AI-FUNC-SUMMARY` 和索引行；只格式化改动的 Rust 文件。共享 VTU/render 文件在 `main` 先改再 merge；不要碰 `main` 上已有的 tet-repair 用户改动。

| 阶段 | 依赖 | 具体任务/落点（新增文件明确为拟议） | 完成证据 |
|---|---|---|---|
| **LS-0 测量与问题定位** | 无 | 核对用户高-SAMR binary/config/log；用现有 harness 固定背景 0/1/2，列 shape/feature/gap/K1/quality 触发源；补峰值与重复测量 | baseline JSON + config/input/build hashes；a1/a2/a3/a4 微集及 a9/p1 大集分开，失败原因不是猜测 |
| **LS-1 合同与非空验证** | LS-0 | 修改三份 SPEC 的 profile/误差/资源/状态语义；`config/meshgen.rs`、`config/mesh_verify.rs`、`verify.rs`；新增策略只在能力接好后启用 | exact 配置回归；新配置非法值测试；缺特征/错 patch/采样假通过/UNKNOWN 的负例先失败；记录 schema 兼容/版本决定 |
| **LS-2 有效面与来源图** | LS-1 | 拟议 `meshgen/effective_surface.rs`；复用 `surface/features/arrange/topo`；S2 后接入；patch/link/collision/volume 守护 | a1 面数下降，a2 特征及接触约束不变；不可简化邻域能保守保留；来源链完整 |
| **LS-3 几何认证** | LS-1，和 LS-2 联调 | 拟议 `meshgen/fidelity.rs`；双向有界查询、certificate 工作预算；S9/final verifier 共用底层计算但 verifier 独立重算 | 内部越界/两壁替代/逐步漂移/证书耗尽等负例；报告可核验误差上界，无 UNKNOWN PASS |
| **LS-4 粗网格特征恢复** | LS-2/3 | `snap.rs`、`facecache.rs`、`cut/plc_pass.rs`、`cdt.rs`、`cut/assembly.rs`；登记完整胞内特征和共享面提案 | off-grid/旋转 cube、a3/r、单胞内体，L≤2；边链全覆盖且 J1/材料扇区正确；每种失败有最小 dump |
| **LS-5 bounded sizing/auto** | LS-4 | `sizing.rs`、`lattice.rs`、`pipeline/meshgen.rs`；拟议 `refinement_policy.rs`；请求原因/局部重试/背景冻结 | 固定背景 cap、强平衡、无隐藏背景加密；四种 given/auto 组合；预算与不可满足请求拒绝测试 |
| **LS-6 质量与全交付验收** | LS-5 | `improve.rs` 对 G_eff 的约束；只有认证完善后才启用 δ_move；补 M-4.3/M-4.9 相关用例而不声称已完成 | §7 正例过完整门槛；困难案例不足被显式列出；原始/有效/输出视觉对照、FEM、exact 回归 |
| **LS-7 性能工程** | LS-0；可先做同输出优化 | S7/S8 内存存活、S8 有序组装、S9 local-star；harness、单池、cache epoch | §6 固定输出矩阵、1/2/4/8-worker、真实峰值、速度/RSS原始样本；不将改变算法的批次藏成纯优化 |
| **LS-8 集成与文档收口** | LS-6/7 | 可选 DOLFINx 读取/标签/PDE 实验；示例模板；主计划和进度卡真实更新 | 独立 Coding Agent 能按命令复现；未达标项和 D-7/薄区遗留有归属；无假完成标记 |

LS-2 的候选简化可开发，但 **LS-3 认证通过前不得进入生产交付**。LS-4 遇到 M-2 的真实 PLC 完备性缺口时，补其所属 M 项；无需等待无关 GPU/内聚层全完成才开始普通曲面路径。相反，不能把不支持的薄区选项写成已实现默认。

### 接手第一步的命令模板

下面是现有工具入口，仅建立 baseline，不启用拟议字段。工作目录为 `RustMSPT-meshgen`。选新输出目录，先确认不覆盖已有实验；构建完成后串行执行计时任务。

```bash
cargo build --release --offline

RAYON_NUM_THREADS=8 RUSTMSPT_ACCEPTANCE_WORK=data/output/low_samr_baseline \
  python3 data/fixtures/meshgen/acceptance/run_acceptance.py --path gated --jobs 1 a1 a2 a3 a4

python3 data/fixtures/meshgen/acceptance/perf_envelope.py \
  data/output/low_samr_baseline --json data/output/low_samr_baseline/perf.json

python3 data/fixtures/meshgen/acceptance/check_determinism.py \
  data/output/low_samr_baseline --path gated a1 a2 a3 a4

cargo test --release --offline --test meshgen_config_tests --test meshgen_sizing_tests \
  --test meshgen_features_tests --test meshgen_snap_tests --test meshgen_cut_tests --test mesh_verify_tests
```

已有 runner 生成的是现有各案例 config，**上述命令本身不是 0/1/2 sweep**。LS-0 保留这些 baseline，再复制 config 去掉 `h_*_frac`、固定 `background`，逐个设置 `max_level` 做 sweep；不能同时给 fractions 和 ladder。first-run/warm、真实峰值及生产诊断条件仍按 §6 补齐。

现有 `check_determinism.py` 为跨目录比较会滤掉 ConfigHash/路径行；报告应称“排除命名元数据后的相同”。新的严格 gate 在同一路径依次运行、归档结果再 byte-compare，不应靠无限扩大的忽略字段表维持绿色。

每个小改动先运行对应 Rust suites 和微集；阶段边界再跑完整 acceptance/reference、确定性、FEM/视觉。`full.sh` 在本次 checkout 未发现，不能把历史临时脚本当唯一复现入口。

## 9. 完成定义与优先级

**立即优先：LS-0 → LS-1 → LS-2/3 → LS-4 → LS-5；LS-7 的同输出优化从 LS-0 后穿插。**

本增量算法只有在普通曲面和锋利特征正例以固定背景、L≤2、有限资源满足完整合同，并且困难/不可满足案例有准确失败报告后，才可声明低阶 profile 可交付。FEniCS 集成通过不能替代几何验收，几何 PASS 也不能替代性能测量。

后续 Agent 每次结尾报告：完成了哪项及证据、下一项具体动作、已提交/已验证/受阻状态、需要 owner 的决定。D-7 等既有未决决策单独列出；不要为了“全部绿色”默认允许抹角、丢薄片或豁免质量。
