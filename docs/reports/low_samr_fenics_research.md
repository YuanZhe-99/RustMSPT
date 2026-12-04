# 低阶 SAMR 增量方案：FEniCS 调研依据

访问日期：2026-11-03。执行方案以根目录 [增量 PLAN](../../plan/PLAN_mesh_generation_low_samr.md) 为准；本文件保留外部依据、适用范围和研究结论。

## 结论

FEniCSx 最值得借鉴的是 **拓扑与几何解耦、实体身份/父子映射、局部误差驱动与共形闭合分开、预处理复用、可复现的性能基准**。官方资料没有提供一个可直接替换本项目 S2–S8 的“粗背景上精确保住任意 STL 锐边”的算法。

建议保持 Rust mesher，采用保特征有效曲面与有预算局部恢复；将 DOLFINx 用作可选的下游标签/求解验证环境。高阶曲面表示有价值，但当前 C3D4 的导出合同使它成为另一个项目阶段，而非当前低 SAMR 的捷径。

本次主要读取固定版本 DOLFINx/Basix/FFCx **0.11.0**。`main` 首页当时包含 0.12.0 draft，故不把 main 的 API 当稳定版本保证。没有安装或执行 FEniCS，没有做本机求解性能测量。

## 来源与可复用设计

### R1. Topology 与 Geometry

来源：[DOLFINx 0.11.0 — dolfinx.mesh](https://docs.fenicsproject.org/dolfinx/v0.11.0/python/generated/dolfinx.mesh.html)。

官方 `Mesh` 分别暴露 `topology` 与 `geometry`。`Topology` 提供按维度建立/读取 connectivity、实体排列、原始 cell index；`Geometry` 保存坐标、coordinate maps、geometry dofmaps 和 input global indices。`create_mesh` 接收连通数组与坐标/坐标单元。

**借鉴：**几何位置、拓扑关系、原始实体身份不是一个数据结构里的同一个概念。RustMSPT 可把不可变参考面、有效面、体网格及其来源映射分开；S9 更新坐标后显式失效依赖几何的缓存，拓扑没变的邻接继续复用。

**限制：**几何节点不一定等于拓扑顶点。以后若引入高阶坐标单元，不能继续假设一个 tet 永远只有四个几何节点。

### R2. 几何阶数与生成器的职责

来源：[DOLFINx 0.11.0 — Mesh generation with Gmsh](https://docs.fenicsproject.org/dolfinx/v0.11.0/python/demos/demo_gmsh.html)。

官方 demo 调用 Gmsh 创建/切割几何、生成网格，再用 `gmshio.model_to_mesh` 导入。示例 `model.mesh.setOrder(2)` 改为二次几何；输出 cell、facet、ridge、peak tags。

**借鉴：**把几何表示精度、有限元解空间精度及网格拓扑分别设计；角/边/面/体标签应完整流转。

**限制：**这是 Gmsh 的几何/网格生成功能，不能称为 DOLFINx 自带 STL 保特征 mesher。把 `functionspace(..., degree=2)` 加到一个线性几何网格上，不会把其边界变成曲面。高阶几何路线还需曲边 Jacobian、边界节点、导出和求解器支持。

### R3. 局部细化、共形传播与 lineage

来源：[DOLFINx 0.11.0 — C++ refinement](https://docs.fenicsproject.org/dolfinx/v0.11.0/cpp/refinement.html)，以及 R1 的 `refine`、`transfer_meshtag`。

官方列出 uniform/marked edge refinement、Plaza/Carey skeleton-based refinement、edge marker propagation、父 cell/facet 映射。`mark_maximum` 以给定 indicator 的最大值作相对标记；它本身不产生几何误差。`create_new_geometry` 描述从被标记边的中点生成点。

**借鉴：**将误差/失败指标的产生、待细化实体选择和共形传播三个步骤拆开。保存 lineage，继承材料/边界来源，不在每次细化后靠最近邻重猜标签。

**限制：**中点细化不能自动投影回未知 CAD/STL，也不能替代曲线约束恢复；高阶几何支持须按具体版本/单元另验。C++ `transfer_cell_meshtag/transfer_facet_meshtag` 文档注明不可在已 redistribution 的细化网格上直接使用、要求 `GhostMode::none`；不能把局部 parent index 当跨 rank 的永久身份。Python/C++ 页面对部分 ghost 默认描述并不完全一致，若实际接入，应固定版本并写最小通信测试，而不照搬默认假设。

### R4. MeshTags 与 EntityMap

来源：R1；R2 的多维 physical tags 导入示例。

`MeshTags` 是指定维度实体上的值；传给 `meshtags` 的实体索引应排序且无重复。`EntityMap` 描述 parent/sub-topology 间映射；文档指出 inverse 查询每次重建逆映射，频繁调用可能昂贵。

**借鉴：**稳定来源表、显式重编号/反向映射、单次构建多次使用；关键角/边身份在 remesh 后仍可审计。

**限制：**本项目一个界面可以携带多个组件及各自 orientation，不能塞进一个 scalar tag 后丢掉其他成员。适配 DOLFINx 时应给集合编码成稳定键，另带集合/侧别字典，并验证 roundtrip。

### R5. Broad phase 与真实几何查询分离

来源：[DOLFINx 0.11.0 — dolfinx.geometry](https://docs.fenicsproject.org/dolfinx/v0.11.0/python/generated/dolfinx.geometry.html)。

`compute_collisions_points` 返回包围盒候选，`compute_colliding_cells` 再筛选；`compute_closest_entity` 接受 entity tree 和 midpoint tree。`determine_point_ownership` 文档明确先 boxes 后 GJK，且警告过大 padding 可使运行时间增加数量级。

**借鉴：**复用 prepared spatial index，尽量紧的安全查询包围盒、批量查询和局部候选；同时统计候选数与实际命中数。当前 RustMSPT 的 `polygons_near` 已属于这一方向，不需重做。

**限制：**GJK 针对凸体；不能代替本项目一般闭合/自交表面的 inside 规则，更不能直接获得 exact-predicate 的正确性承诺。采样 nearest distance 也不是连续面片的 Hausdorff 上界。

### R6. 不变数据显式打包复用

来源：[DOLFINx 0.11.0 — assemble.py](https://github.com/FEniCS/dolfinx/blob/v0.11.0/python/dolfinx/fem/assemble.py)，本次读取其 [raw source](https://raw.githubusercontent.com/FEniCS/dolfinx/v0.11.0/python/dolfinx/fem/assemble.py)。

`pack_constants` 和 `pack_coefficients` 的 docstring 明确：用于多次组装且部分数据不变时的性能优化，打包数组由 assembler 复用。

**借鉴：**有效面/约束图冻结后，包围盒、邻接、活跃 patch、排列和纯查询 scratch 准备一次；几何或拓扑 epoch 改变时明确 invalidation。

**限制：**不是直接引入 FEM coefficient packing。本项目 S6 classifier/memo、S9 质量缓存已经存在；增量应覆盖新的 effective-surface 数据与剩余重复结构，而非再实现同一个 cache。

### R7. reference entity 与专用 kernel

来源：[Basix 0.11.0](https://docs.fenicsproject.org/basix/v0.11.0/python/)、[FFCx 0.11.0](https://docs.fenicsproject.org/ffcx/v0.11.0/)。

Basix 是有限元定义与 tabulation 库；FFCx 将 form 经分析、中间表示、代码生成形成 kernel。

**借鉴：**预先准备局部实体排列/表，把不变结构从热循环抽出去，并分别优化普通简单胞与复杂 PLC 胞。

**限制：**不规则几何恢复不是 variational-form 编译；不用 UFL/FFCx 重写 Rust 切割，也不借用激进浮点优化绕开 exact predicates。MPI/FEM 浮点归约允许的舍入差异不是本项目 R-P2 的豁免。

### R8. 性能测量和求解验收

来源：[FEniCS/performance-test](https://github.com/FEniCS/performance-test)，读取 [README](https://raw.githubusercontent.com/FEniCS/performance-test/main/README.md)；[DOLFINx 0.11.0 Poisson demo](https://docs.fenicsproject.org/dolfinx/v0.11.0/python/demos/demo_poisson.html)。performance-test 为可变 main 分支资料，复现实验时须另固定 commit。

官方性能项目分别做固定总 DOFs 的 strong scaling、固定每进程 DOFs 的 weak scaling，区分 mesh/connectivity、function space、assembly、solve、output，保留环境说明和 PETSc 日志。Poisson demo 给出 function space、边界 DOFs、变分问题、求解不收敛时报错的完整路径。

**借鉴：**同输入/同合同/同输出规模的扩展率、setup 和 I/O 单列；实际 worker/环境进入结果。FEM 侧做标签传递、P1 patch test、曲面/多材料敏感问题的误差–DOFs 对照。

**限制：**solve 往往是该 benchmark 的主要成本，本项目热点在切割/几何；不能将其 MPI/PETSc 或 GPU assembly 的倍数套到 mesher。线性 patch test 即使在形状近似不佳的界面上也可能通过，不能替代几何验收。

### R9. 本增量简化算法的独立来源

来源：[Michael Garland / Paul Heckbert — Surface Simplification Using Quadric Error Metrics](https://www.cs.cmu.edu/~garland/quadrics/quadrics.html)，作者页介绍 SIGGRAPH 1997 方法与后续研究。

该来源支持 QEM 作为三角曲面简化的候选排序方法。增量 PLAN 另行规定锁特征、link condition、禁止新相交、双向连续误差认证及体积/材料检查；不能声称原始 QEM 自动提供这些合同。第一版不做 unrestricted vertex-pair aggregation，而仅在允许的 smooth patch 内做合法 edge collapse。

## 采用顺序

1. 立即采用 R1/R4 的实体与来源分离、R5/R6 的 prepared 数据、R8 的基准设计。
2. 用 R3 的设计思想组织本项目的有限局部细化，但保持现有 octree/J1 共形机制。
3. 在可选环境用 DOLFINx 固定版本完成导入/标签/PDE 检查；Rust 核心不新增 FEniCS 运行依赖。
4. 高阶几何、分布式 MPI meshing、FFCx/JIT 与外部 GPU solver 均不作为此次低阶 profile 的前置条件。
