# 当前状态审阅笔记

日期：2026-11-03。工作树 `/home/yuanzhe/workspace/src/RustMSPT-meshgen`，HEAD `4b783e87c2ca23d07ffd16afd56d3e8a982df6e9`。本次无新构建、网格运行或性能测量。原有未跟踪 `data/fixtures/meshgen/acceptance/__pycache__/` 保留。

## 读取依据（行号为本次增量之前）

- `data/fixtures/meshgen/acceptance/atlas/progress.json:2–57`：最新汇总日期 2026-10-19；交付/FEM、M-2 剩余整胞扇、M-4 未开始项、GPU 状态。HEAD 仅更新此进度卡，不能把主计划 §2 的 9 月审计当最新状态。
- `PLAN_mesh_generation.md:2703–2757`（§11）：任务最新记录；尤其 M-2.3、M-4.5b、M-4.6、M-5.4、M-6.5/M-6.8、M-7。
- `PLAN_mesh_generation.md:2262–2339`：原 M-4.6 的 auto 推导方案；给定 L、反推背景的公式会把最细需求移到背景，低阶 profile 必须禁止这种隐藏成本。
- `PLAN_mesh_generation.md:162–201`：原始/有效/坍缩几何区别、任意锐楔与统一最小二面角冲突、具名拒绝的合法性。
- `PLAN_mesh_generation.md:3026–3035`：mesh state 1.5 GB/20 M tets 的历史尺度预算；不能与进程 RSS 直接等同。
- `docs/en-us/reference/meshgen.md:307–333`：相对分辨率阶梯、轴向拉伸、当前 auto 拒绝、per-input caps。
- `src/config/meshgen.rs:446–530`：只为核对 auto 的边界情况读取 `resolution()`；457–476 行明确拒绝 auto/单边 ladder。不是已经工作的 auto 控制器。
- `docs/en-us/reference/meshgen.md:423–473`：S9、近似模式及采样容差；approximate 当前在末端而非切割前简化。
- `src/pipeline/meshgen.rs:1623` 的调用参数：容差为 `tolerance_frac * domain_diag`；参考页部分“input diagonal”文字不精确，新合同需统一单位。
- `docs/en-us/algorithms/meshgen-cut.md`：当前 S8 三路径、J1、现有 polygon index、guarded rescue 和待删除 whole-cell fan。
- `SPEC_meshgen_geometry.md`：rev 1.7.1；冻结规范优先，§5–§7 约束/共享面/PLC，§11 单调耦合。
- `SPEC_meshgen_contracts.md`：rev 1.4 schema v1；§0 版本控制、§4/§5 验证和精确几何合同。
- `SPEC_meshgen_numerics.md:32–81`：新增数值决策须登记，域对角线归一化并非将域映射成单位立方；G1 conversion 修复已作为 rev 1.4 的一部分记录。

## 不得重复当成未完成的性能项

主计划 M-6.8 已记录：S6 跨 K1 memo、S2 registry 索引、曲线穿面批量查询、S9 `bad_list` 缓存、并行 VTU 格式化。M-6.5 已记录 sparse chords、减少 `CellResult` inline 大小、按需诊断、s11 不再复制整文档。剩余应重新剖析 S8 组装/局部 PLC、S7 live memory、S9 star/rebuild 和实际认证成本。

历史阶段时间 2,193 → 约 1,200 s 与子阶段记录来自不同 patch/矩阵，部分 overlap 其他 case 的 verify，不能直接当 2026-11-03 的单案例吞吐保证。

## Harness 检查结果

- `run_acceptance.py:22–39`：`--path gated` 只是目录名，已无双 S8 路径；`--jobs 1` 才完全顺序；`--focus` 输出输入/结果对照。
- `run_acceptance.py:49–51`：可用 `RUSTMSPT_ACCEPTANCE_WORK` 指定新输出根，默认目录会重写相同案例，建立 baseline 时须另选目录。
- `perf_envelope.py:24–25`：进程包络是 `4 * 1.5e9 / 20e6 = 300 B/tet`。
- `perf_envelope.py:33–58`：只从 `[STAGE-RSS]` 取最大值，阶段内部短峰值可能漏掉；需进程 high-water 观测。
- `check_determinism.py:5–10,24–35`：跨目录命名元数据被滤掉，不能无说明地称全文件逐字节相同。
- 当前 checkout 未发现 `full.sh`；主计划中该命令属于历史运行上下文。应以已存在的 runner/test suite 为交接入口。

## 本次未确定的事项

- 用户高-SAMR 实例的精确 binary/config/log 尚未提供；不能确认来自现有 sizing/K1、应用封装或其他版本。
- 没有新鲜的单案例性能基线、内存峰值或低级数成功率；增量 PLAN 的数值目标均是待校准目标。
- D-7 输入强迫低质量、薄区/内聚层未完项仍存在；不以本次研究替 owner 作免检决定。

正式执行说明见 [增量 PLAN](../PLAN_mesh_generation_low_samr.md)；外部研究见 [FEniCS 调研](../../docs/reports/low_samr_fenics_research.md)。
