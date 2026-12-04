# RustMSPT 路线图（ROADMAP）

本文档记录 **RustMSPT** 已交付的核心能力，以及后续两大重点工程方向：**非 Mesh 管线全面性能优化（重点：Packing、多核与 GPU 利用）** 与 **Mesh 生成全量问题清零（性能、过密、贴合度、单元质量）**。

> 英文权威版本见仓库根目录 [ROADMAP.md](../../ROADMAP.md)。

## 已交付能力

- **开源分层多 Crate 工作区架构（MIT 许可证）**：
  - 9 个无环分层 Crate（`mspt-core`、`mspt-io`、`mspt-config`、`mspt-transfer`、`mspt-geom`、`mspt-meshgen`、`mspt-accel`、`mspt-pipeline`、`mspt-cli`）与 `xtask`（`cargo xtask docs-check`）；除 Unix 信号取消处理（`placement_control.rs`）外全工作区 `#![forbid(unsafe_code)]`；通过 `cargo deny --all-features check licenses` 校验；保持全部 16 个子命令、默认 `data/input/*.yaml` 配置及输入输出格式 100% 兼容。
- **微结构预处理、统计分析与离屏渲染**：
  - STL 连通分量拆分与几何/对数正态过滤（`split-filter`）、CT RAW/TIFF 端到端保类型 PCA 对齐裁剪（`crop`）、单位缩放（`scale`）、FFD 锻造变形（`forge`）、精确 FFT/直接壳层与蒙特卡洛 `S2(r)` 测量（`measure`）、多岛模拟退火优化（`optimize`）及 STL/VTU 离屏渲染（`render`、`mesh-render`）。
- **确定性放置与目标分布堆积（`pack`）**：
  - 双引擎支持：可复现、线程数无关、带孔隙排除/断点恢复/聚团接触生长/`free_space_guided`/`settle`/`compress`/体素标签导出的 `placement:` 引擎，以及传统目标粒径直方图与球形度引导 `packing:` 引擎。
- **网格传递、几何查询与局部四面体修复**：
  - BVH 四面体点定位（`state-map`）、精确最近三角形/线段查询（`closest`）、原生四面体修复（`tet-repair` 的 `flip`/`smooth`/`local` 三模式）与局部 CISAMR 挖腔/BCC 贴合/约束 Delaunay 过渡填充（`local-cisamr`）。
- **共形四面体网格生成与契约验证（已合入 `main` 主线）**：
  - 端到端 S0–S11 四面体网格生成器（`mesh`）、`[V1]`–`[V13]` 契约验证器与 `[V11]` 逐字节对比器（`mesh-verify`）、试验性保特征有效曲面（`effective_surface.rs`）、26 例验收套件及 `docs/specs/` 规范。
- **便携式 `wgpu`/WGSL GPU 加速（`--features mspt-cli/gpu`）**：
  - 经过 `f32` 误差带认证与 CPU `f64` 回退的 GPU 蒙特卡洛 S2、体素化、驻留壳层精确 S2、分块 CT 裁剪变换、不透明 STL/VTU 渲染、`state-map` 候选过滤、`closest` 种子查询与 `mesh` S6 奇偶分类。

---

## 规划方向

### 方向一（重点）：非 Mesh 管线全面性能优化（尤其 Packing、多核与 GPU 利用）

本方向所有优化均保持确定性管线 `1T == NT` 逐字节一致、严格实体碰撞语义与 IO 契约不变，并在 [docs/perf/](../perf/README.md) 记录可复现的 `--release` 性能基准。

#### 1.1 Packing 引擎深度优化（`pack`：`placement:` 与 `packing:`）

- **消除 `GeometryCache` 全局锁争用与世界坐标 QBVH 重复构建**（`crates/mspt-pipeline/src/placement_geometry.rs`）：
  - 当前 `GeometryCache::get` 在持有单个全局 `Mutex<CacheState>` 期间执行 `handle.reconstruct()` + `to_parry_trimesh()`（完整 QBVH 构建），并以 $O(N)$ 线性扫描 `BTreeMap` 驱逐 LRU 条目，严重阻塞并发工作线程。
  - 改造为无锁/分片共享缓存，并对每个规范源壳体仅构建一次不可变 QBVH，已放置实例通过刚体等距变换 + 均匀缩放（`Isometry3`）直接查询，消除逐实例世界网格重建与 QBVH 重建开销，显著降低内存占用与锁争用。
- **提升多核利用率与并行规模**：
  - 并行化 `FreeSpaceGuided` 模式（`crates/mspt-pipeline/src/placement_free_space.rs` 当前在 `placement.rs` 中被强制 `max_batch = 1` 串行运行）：实现脏格胞净空度并行刷新与多候选并行评估，同时保持确定性提交顺序与精确 RNG 回退。
  - 优化 `try_place_one` 的投机批量启动策略，避免前序尝试期间多核空转；为传统 `pack.rs` 引入确定性投机批量评估（当前外层完全串行，仅在邻居数 ≥ 32 时才启用并行检测）。
  - 在 `placement_settle`、`placement_compress` 与 `placement_aggregate_contact` 中引入空间不相交批次并行接触求解与确定性顺序提交。
- **为 Packing 引入便携式 `wgpu`/WGSL GPU 加速**：
  - 构建经保守误差带认证的 GPU 候选筛选内核（粗筛包围盒/球 + 外扩 `f32` 三角片间距 + 孔隙包含检测），对投机批量候选及 `settle`/`compress` 接触对在 GPU 上并行淘汰 95% 以上不可行样本，仅将通过或边界不确定样本交由 CPU `f64` 精确裁决，确保带种子运行逐字节一致。
  - 为 `FreeSpaceGuided` 增加基于 GPU 的三维空闲空间净空场/距离场增量更新内核，加速高体积分数填充。

#### 1.2 其余非 Mesh 管线的多核与 GPU 利用

- **`optimize`（多岛模拟退火）**：
  - 消除多岛共享单个 `Mutex<Option<GpuS2Pipeline>>` 的串行化瓶颈，支持跨岛批量 GPU S2 评估或流水线提交。
  - 将 GPU 加速扩展至 `optimize` 中的 `voxel_exact` 与 `voxel_mc`（利用 `VoxelCoverage` 增量更新；当前仅 `mesh_mc` 可用 GPU）。
- **`measure`（S2 两点相关）**：
  - 补齐 GPU 内核时间戳采样、真实集显/独显硬件验收（`hardware_gpu_acceptance`）、大半径下 GPU 直接壳层计数与 CPU FFT 的切换阈值标定，并评估便携式 WGSL GPU FFT / 实值 FFT 方案。
- **`crop`（CT 体数据 PCA 对齐与裁剪）**：
  - 在真实硬件 GPU 上标定分块变换阈值；在内存预算内提升多切片 TIFF/RAW 并行编解码并发度（突破当前固定 2 文件上限）并推进流式 I/O。
- **`render` 与 `mesh-render`**：
  - 为 `mesh-render` GPU 路径增加透明渲染支持（顺序无关/深度剥离混合，消除透明场景强制回退 CPU），并将多视角 GPU 渲染与跨视角并行 PNG 编码重叠流水化。
- **`tet-repair` 与 `local-cisamr`**：
  - 借鉴 `RustCISAMR` Wave 4 经验，引入顶层 AABB 层次树（`BoxTree`）与空间不相交子网格并行修复波次，加速 `tet-repair`（`flip`/`smooth`）与 `local-cisamr`（`y_cavity`、`fill_shell`、`conform_layer`），同时严格保持 `simHelper` 行为一致。
- **`state-map` 与 `closest`**：
  - 引入双缓冲异步 GPU 批次提交、多帧重网格化间的持久化 BVH 复用，以及基于真实硬件标定的 `auto` 调度阈值。
- **`split-filter`、`forge`、`scale` 与流式 I/O**：
  - 面向数百万三角片 STL 引入分块并行二进制读写与并行连通分量拆分。

---

### 方向二（重点）：解决 Mesh 生成（`mesh` / `mesh-verify`）全部问题

基于 2026-11-08 M-5 暂停基线（详见 [plan/PLAN_mesh_generation.md](../../plan/PLAN_mesh_generation.md) Part 0 与 §14，以及 [plan/PLAN_mesh_generation_low_samr.md](../../plan/PLAN_mesh_generation_low_samr.md)）。每一步均须在 26 例验收矩阵上保持零退步、通过 `[V1]`–`[V13]` 契约并维持 `1T == 8T` 逐字节确定性（`R-P2`）。

#### 2.1 单元质量过差问题（`[V4]` 质量门槛）

*暂停基线*：验收门槛为所有四面体同时满足 **Abaqus AR ≤ 10 且 最小二面角 ≥ 10°**。暂停时近似档 AR ≤ 10 达标 `16/26` 例（剩余 `1,035` 个坏单元，其中 `a9` 443 + `p1` 432 占 85%），但二面角 ≥ 10° 仅达标 `4/26` 例（`2,338` 个单元 < 10°）；精确档 AR 仅 `6/26`（`36,532` 个 > 10）、二面角仅 `2/26`（`35,645` 个 < 10°）。

- **S9 统一组合质量目标函数（`improve.rs`）**：将 S9 优化目标与验收脚本输出从单一 AR 切换为组合指标 $q = \max(\text{AR}/10,\, 10^\circ/\theta_{\min})$，使低二面角扁平单元与高 AR 单元被同等优化（§14 B-1）。
- **S8 上游面三角剖分质量改进（`M-5.2`）**：在 `a1`/`a6a` 上完成面内细化 GO/NO-GO 验证（目标：低角份额减半、单元增幅 ≤ 10%），从源头减少进入体切割的极扁面片。
- **S9 空腔重剖分与局部定向光顺（`M-5.4` / `LS-6`）**：在 S9 中增加节点星/边壳空腔重填（作扇/推进前沿，严格要求 $q$ 变好且满足表面偏移守卫 $\delta_{\text{move}}$）及残余坏单元节点的面内定向搜索，按 `a9`/`p1` → `a3`/`a3r` → `a8`/`a8_r`/`a12` → 旋转三例的顺序清空残差（§14 B-6）。
- **输入强迫亚单元特征区分（`D-7`）与 S9 测试/规范补全**：将输入几何自身强迫的极锐楔角（如 `p1` 约 7° 刀刃）单独诊断报告而非掩盖真实网格器缺陷，并补齐 S9 单元测试与规范章节（`M-0.2`）。

#### 2.2 贴合度与拓扑缺陷问题（`[V13]`、`[V6]`、`[V9]`）

*暂停基线*：精确档 `[V13]` 在 `9/26` 例上 FAIL（`a8`、`a8_r`、`a6a_r`、`a6b_r`、`a3r`、`a9`、`a12`、`p1`、`a15`），旋转接触/自交算例覆盖率下降（`a8_r` 98.2%、`a6a_r` 99.0%），且仍存在整胞扇回退（`a9` 25 处、`p1` 14 处）；`[V6]` 在 `a9`/`a12` 失败，`[V9]` 在 `p1` 报 7 处刀刃节点。

- **彻底清除整胞扇回退（`M-2.3`）**：修复 `cut` 中非星形块、环面块、共面 cap 等导致回退整胞扇的局部 PLC 场景（`a9`、`p1`、`a12`、`a8_r` 等），恢复精确面片与特征曲线贴合（§14 B-5）。
- **修复相邻标签与闭合缺陷（`[V6]` / `[V9]` / `a15`）**：通过 `parent_cell` 定位并消除 `a9`/`a12` 的 `[V6]` 相邻违规，修复 `a15` 借壳开口问题，核实 `a12` 体积守恒（§14 B-4、B-7）。
- **完善近似档双向几何认证（`LS-3`）**：打通基于冻结有效面/参考面（`G_eff`/`G_ref`）的双向 Hausdorff 与 $\delta_{\text{move}}$ 认证，补齐验证器负例测试套件。
- **消除网格方向敏感性与完善薄特征路径（`A-17` / `D-15` / `M-6.7`）**：构建 5 朝向倾斜薄间隙验收族（`A-17`）解决旋转算例（`a7a_r`/`a7b_r`）贴合度降级问题，最终确定 §7.4 PLC 与 S8b 带状模板（`thin.rs`）的交付架构并补全内聚层/界面切分交付。

#### 2.3 Mesh 过密与低阶 SAMR 控密问题（`P2`、`LS-2`、`LS-4`、`LS-5`）

*暂停基线*：26 例矩阵总单元数达 `10.1M`（`a4` 147 万、`p1` 151 万、`a9` 180 万）；仅在末端 S9 做近似简化仍需在 S2/S4/S8 阶段承担过密曲面与过深细化开销。

- **切割前保特征有效曲面抽稀（`LS-2`）**：将 `effective_surface.rs`（受约束 QEM + 双向 $\delta$ 包络证书）从试验档转正为生产路径，在 S2/S4/S8 切割**之前**统一受控缩减输入三角片、局部 Steiner 点与最终四面体数，同时严格保住锐边和角点。
- **有界尺寸场与按原因局部重试（`LS-5`）**：坚持 `background` 与低阶 `max_level`（`L0`–`L2`）显式受控，禁止通过加密全局背景隐藏细化成本；对出现 `resolution_limited` 的局部胞元仅重跑受影响邻域。
- **刷新同等保真度单元数基线（`M-1.4`）**：更新 `p2_equal_fidelity.py` 基线，在验收回归中同步门控单元总数与质量/贴合度。

#### 2.4 Mesh 生成性能、内存包络与确定性（`M-6.5`、`M-6.8`、`LS-7`、`R-P2`、`M-7`）

*暂停基线*：26 例矩阵耗时精确档 `1,064 s`、近似档 `1,471 s`（仅 `a9` 的 S9 即占 `609 s`）；50 万以上单元算例峰值常驻内存达 `0.9–1.1 kB/tet`，为设计包络（`300 B/tet`）的 3–4 倍。

- **S9 第二遍局部化与峰值内存压缩**：将 S9 第二遍限制在第一遍最终轮次修改过的 `dirty` 节点邻域，并在 S9 期间及时释放冗余文档数组，大幅缩短 `a9` 耗时并将峰值 RSS 压向 `~300 B/tet` 包络（§14 B-8）。
- **S8 逐胞内核提速与并行化（`LS-7`）**：优化 S8 中占时最高的逐胞约束 Delaunay / `improve_dihedral` 内核并推进胞间无关阶段并行化，同时补跑全矩阵 `check_determinism.py` 验证 `1T == 8T` 逐字节一致（`M-1.2`）。
- **硬件 GPU 奇偶/粗筛加速与规范同步（`M-7` / `M-0.2`）**：在独立显卡上标定并扩展 `s6_parity.wgsl` 等 GPU 阶段；按实际实现同步更新 `docs/specs/SPEC_meshgen_*.md` 规范文档。
