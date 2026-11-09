# 先光顺的四面体修复 —— `tet-repair` `mode: smooth`

先光顺局部修复（`src/geometry/tet_smooth/`）的参考文档。它是 Cohesive-Layer-Simulation 项目 `code/mesh/remesh_lab` 原型的正式移植：质量判据与光滑替代分数（`quality.rs`）、解析能量（`energy.rs`）、特征面与特征线（`surfaces.rs`）、带日志的补丁及其局部操作（`patch.rs`）、光顺器与精确抛光（`smoother.rs`），以及驱动、粗化、体积校正和记录（`mod.rs`）。流水线入口 `run_smooth` 见 [`pipeline-tet-repair.md`](pipeline-tet-repair.md)；算法见 [`algorithms/tet-repair.md`](../algorithms/tet-repair.md) 的“先光顺模式”一节。

> **待翻译：** 各函数条目与索引概述尚未翻译，以英文版 [`reference/geometry-tet-smooth.md`](../../en-us/reference/geometry-tet-smooth.md) 为准。下面的索引与英文版一致。

## 索引

| 项 | 源码 | 概述 |
|---|---|---|
| `SmoothRepairParams` | `src/geometry/tet_smooth/mod.rs:19` | Parameters of the smooth-first repair (remesh_lab RepairParams); carries no behaviour. |
| `SmoothRepairParams::new` | `src/geometry/tet_smooth/mod.rs:43` | Default parameters for the given thresholds (rings 2, cycles 4, the prototype's defaults). |
| `SmoothRepaired` | `src/geometry/tet_smooth/mod.rs:69` | Repaired mesh, kept / removed rows, node moves, patch of every new and removed cell, and the report; carries no behaviour. |
| `pts` | `src/geometry/tet_smooth/mod.rs:84` | Corner positions of a cell. |
| `Uf` | `src/geometry/tet_smooth/mod.rs:89` | Union-find over indices; carries the parent array. |
| `Uf::find` | `src/geometry/tet_smooth/mod.rs:92` | Root of a, with path compression. |
| `Uf::union` | `src/geometry/tet_smooth/mod.rs:106` | Join the sets of a and b (lower root wins). |
| `clusters` | `src/geometry/tet_smooth/mod.rs:116` | Connected components (shared nodes) of the seed cells, largest first. |
| `node_cells` | `src/geometry/tet_smooth/mod.rs:141` | CSR of the cells at every node. |
| `grow` | `src/geometry/tet_smooth/mod.rs:163` | Cells within `rings` node rings of the given cells, sorted. |
| `merge_overlapping` | `src/geometry/tet_smooth/mod.rs:195` | Grow every cluster by rings and merge clusters whose patches share a cell, largest first. |
| `lex_key` | `src/geometry/tet_smooth/mod.rs:229` | The six worst scores, descending, rounded to 1e-9 (the lexicographic acceptance key). |
| `lex_lt` | `src/geometry/tet_smooth/mod.rs:237` | Lexicographic a < b of two keys (shorter wins on a tie). |
| `eval_ids` | `src/geometry/tet_smooth/mod.rs:250` | Cells in the stars of the nodes of the given cells, and those nodes, both sorted. |
| `maxf` | `src/geometry/tet_smooth/mod.rs:261` | Largest value (-inf for none). |
| `fix_cell` | `src/geometry/tet_smooth/mod.rs:271` | Try the operations touching a cell and apply the best (remesh_lab repair._fix_cell). |
| `size_field` | `src/geometry/tet_smooth/mod.rs:338` | Target edge length per node: mean edge length outside the seed cells, the nearest outside node's value inside. |
| `coarsen` | `src/geometry/tet_smooth/mod.rs:425` | Coarsening pass of the Merge cleanup (remesh_lab coarsen.coarsen). |
| `targeted` | `src/geometry/tet_smooth/mod.rs:515` | Exact-surrogate smoothing of the cells round the still-bad cells (two node rings). |
| `feature_faces` | `src/geometry/tet_smooth/mod.rs:531` | Feature faces at a node among its cells: other-node pairs and surface index per face (-1 when not a listed surface). |
| `bounded_lsq` | `src/geometry/tet_smooth/mod.rs:560` | Bounded least squares min |M d + b|^2 with lo <= d <= hi by cyclic coordinate descent. |
| `volume_fix` | `src/geometry/tet_smooth/mod.rs:593` | Restore every domain's volume with one normal offset per feature surface (remesh_lab repair._volume_fix). |
| `repair_smooth` | `src/geometry/tet_smooth/mod.rs:696` | The smooth-first local repair of a tet mesh (port of the remesh_lab prototype). |
| `P4` | `src/geometry/tet_smooth/quality.rs:3` | Four corner positions of a tet; carries no behaviour. |
| `sub` | `src/geometry/tet_smooth/quality.rs:11` | a - b. |
| `add` | `src/geometry/tet_smooth/quality.rs:16` | a + b. |
| `scale` | `src/geometry/tet_smooth/quality.rs:21` | a times s. |
| `dot` | `src/geometry/tet_smooth/quality.rs:26` | Dot product. |
| `cross` | `src/geometry/tet_smooth/quality.rs:31` | Cross product. |
| `norm` | `src/geometry/tet_smooth/quality.rs:36` | Euclidean length. |
| `volume` | `src/geometry/tet_smooth/quality.rs:42` | Signed tet volume (positive for the FACES orientation). |
| `Exact` | `src/geometry/tet_smooth/quality.rs:48` | YAFEQ aspect ratio, smallest dihedral angle (deg), smallest height and signed volume of one cell; carries no behaviour. |
| `Limits` | `src/geometry/tet_smooth/quality.rs:57` | Bad-cell thresholds: aspect-ratio limit, smallest dihedral (deg), smallest height (length); carries no behaviour. |
| `face_normals` | `src/geometry/tet_smooth/quality.rs:65` | Twice-area normals of the four faces in FACES order (outward for a positive tet). |
| `exact` | `src/geometry/tet_smooth/quality.rs:78` | Exact criteria of one cell, as remesh_lab quality.exact. |
| `score` | `src/geometry/tet_smooth/quality.rs:125` | Exact score max(ar/limit, min_dihedral/dmin, min_height/h), inf for a non-positive cell (<= 1 is good). |
| `cell_score` | `src/geometry/tet_smooth/quality.rs:135` | Exact score of a cell from its corners. |
| `is_bad` | `src/geometry/tet_smooth/quality.rs:141` | Whether a cell breaks a threshold or is not positive (remesh_lab bad_mask). |
| `smooth_score` | `src/geometry/tet_smooth/quality.rs:151` | Smooth surrogate of the exact score (p-norms of the three ratios, C^1 where V > 0), as remesh_lab quality_fast. |
| `powi_sq` | `src/geometry/tet_smooth/energy.rs:6` | x to an integer power. |
| `mr_energy` | `src/geometry/tet_smooth/energy.rs:16` | Mean-ratio + smooth-height energy of one cell and its analytic gradient (remesh_lab energy.mr_energy). |
| `untangle_energy` | `src/geometry/tet_smooth/energy.rs:96` | Untangling energy max(0, V_ref - V)^2 / V_ref^2 and its gradient. |
| `gradients_match_finite_differences` | `src/geometry/tet_smooth/energy.rs:118` | Test: both energies' gradients match central differences. |
| `faces_of` | `src/geometry/tet_smooth/surfaces.rs:13` | Every face once as a sorted node triple with its owner cells. |
| `DomainSurfaces` | `src/geometry/tet_smooth/surfaces.rs:34` | Feature faces (interfaces first, then walls), their surface index, the sorted domain pairs, owners and the count of faces held by three or more cells; carries no behaviour. |
| `domain_surfaces` | `src/geometry/tet_smooth/surfaces.rs:48` | Feature surfaces from cell domains (remesh_lab features.domain_surfaces). |
| `node_pairs_of` | `src/geometry/tet_smooth/surfaces.rs:88` | Per node the sorted feature-surface indices it lies on. |
| `node_classes` | `src/geometry/tet_smooth/surfaces.rs:110` | Node classes FREE / SLIDE / FIXED and the slide surface per node. |
| `FeatureLines` | `src/geometry/tet_smooth/surfaces.rs:183` | Feature-line segments, their line ids, interior line node ids, neighbours and segment degree per node; carries no behaviour. |
| `feature_lines` | `src/geometry/tet_smooth/surfaces.rs:197` | Feature lines: edges of feature faces shared by two or more surfaces (remesh_lab features.feature_lines). |
| `ProjSet` | `src/geometry/tet_smooth/surfaces.rs:244` | Closest-point set over fixed triangles or segments (the original surfaces / lines) with area-weighted node normals; carries the BVH. |
| `ProjSet::triangles` | `src/geometry/tet_smooth/surfaces.rs:252` | Build a closest-point set over triangles and their unit area-weighted node normals. |
| `ProjSet::segments` | `src/geometry/tet_smooth/surfaces.rs:272` | Build a closest-point set over segments. |
| `ProjSet::project` | `src/geometry/tet_smooth/surfaces.rs:281` | Exact closest point on the set and its distance. |
| `compact` | `src/geometry/tet_smooth/surfaces.rs:291` | Compact vertex list and corner indices for the referenced nodes. |
| `oriented_pair_normals` | `src/geometry/tet_smooth/surfaces.rs:306` | Area-weighted node normals of one feature surface, from the lower domain into the higher (walls: outward), not normalised. |
| `Plan` | `src/geometry/tet_smooth/patch.rs:8` | A local operation: removed cells, new cells, their domains and the per-domain volume change (empty when exact); carries no behaviour. |
| `OpKind` | `src/geometry/tet_smooth/patch.rs:17` | Kinds of local operation; carries no behaviour. |
| `OpKind::name` | `src/geometry/tet_smooth/patch.rs:28` | Operation name as the prototype reports it. |
| `Jr` | `src/geometry/tet_smooth/patch.rs:41` | Journal entry of a patch edit (cell added / removed with its nodes); carries no behaviour. |
| `Patch` | `src/geometry/tet_smooth/patch.rs:47` | Mutable patch of cells with node stars, a journal for undo, frozen / movable / removable node masks and the surface tolerance; carries the topology state. |
| `pts` | `src/geometry/tet_smooth/patch.rs:64` | Corner positions of a cell. |
| `sorted4` | `src/geometry/tet_smooth/patch.rs:69` | Cell nodes sorted. |
| `Patch::new` | `src/geometry/tet_smooth/patch.rs:82` | Patch over the given rows. |
| `Patch::add` | `src/geometry/tet_smooth/patch.rs:113` | Add a cell (optionally journaled). |
| `Patch::unstar` | `src/geometry/tet_smooth/patch.rs:128` | Remove a cell id from its nodes' stars. |
| `Patch::remove` | `src/geometry/tet_smooth/patch.rs:138` | Remove a live cell (journaled). |
| `Patch::mark` | `src/geometry/tet_smooth/patch.rs:146` | Current journal length (an undo mark). |
| `Patch::undo` | `src/geometry/tet_smooth/patch.rs:151` | Undo journal entries back to a mark. |
| `Patch::commit` | `src/geometry/tet_smooth/patch.rs:170` | Drop the journal after an accepted operation. |
| `Patch::alive` | `src/geometry/tet_smooth/patch.rs:175` | Ids of live cells. |
| `Patch::cell` | `src/geometry/tet_smooth/patch.rs:181` | Nodes of a live cell (panics on a dead one). |
| `Patch::cells_array` | `src/geometry/tet_smooth/patch.rs:186` | Nodes of the given live cells. |
| `Patch::cells_of_edge` | `src/geometry/tet_smooth/patch.rs:191` | Live cells holding an edge. |
| `Patch::cells_of_face` | `src/geometry/tet_smooth/patch.rs:197` | Live cells holding a face. |
| `Patch::neighbours` | `src/geometry/tet_smooth/patch.rs:203` | Sorted nodes sharing a cell with v. |
| `Patch::scores` | `src/geometry/tet_smooth/patch.rs:218` | Exact scores of the given cells. |
| `Patch::valid_new` | `src/geometry/tet_smooth/patch.rs:223` | Whether new cells are positive, not duplicated (among themselves or with surviving cells) and leave no face with three owners. |
| `Patch::conserves` | `src/geometry/tet_smooth/patch.rs:255` | Whether the new cells keep the removed cells' signed volume to 1e-9 relative. |
| `Patch::node_pairs` | `src/geometry/tet_smooth/patch.rs:262` | Feature surfaces round a non-frozen node with the faces containing it, in first-seen order. |
| `Patch::dv_of` | `src/geometry/tet_smooth/patch.rs:299` | Per-domain volume change of replacing removed cells by new ones. |
| `Patch::plan_collapse` | `src/geometry/tet_smooth/patch.rs:316` | Plan collapsing node r onto k (k stays), as remesh_lab Patch.plan_collapse. |
| `Patch::plan_flip23` | `src/geometry/tet_smooth/patch.rs:407` | Plan a 2-3 flip through a face shared by two cells of one domain. |
| `Patch::ring` | `src/geometry/tet_smooth/patch.rs:437` | Ordered ring of nodes round edge (r, k) when its cells form a closed ring of one domain. |
| `Patch::plan_flip32` | `src/geometry/tet_smooth/patch.rs:489` | Plan a 3-2 flip round an edge of three cells. |
| `Patch::plan_flip44` | `src/geometry/tet_smooth/patch.rs:514` | Plan a 4-4 flip round an edge of four cells (diagonal 0 or 1). |
| `Patch::fan_cells` | `src/geometry/tet_smooth/patch.rs:544` | Two fans of tets (tri, a) and (tri, b) over the min-max-score triangulation of a polygon. |
| `Patch::plan_edge_remove` | `src/geometry/tet_smooth/patch.rs:578` | Plan the removal of an interior edge with a closed ring of five or more cells of one domain. |
| `Patch::plan_surface_swap` | `src/geometry/tet_smooth/patch.rs:597` | Plan swapping a feature-surface edge for the other diagonal of its two feature faces (remesh_lab plan_surface_swap). |
| `Patch::plan_cluster_collapse` | `src/geometry/tet_smooth/patch.rs:728` | Plan collapsing a cluster of nodes onto keep placed at point (feature-line micro-loops). |
| `Patch::apply` | `src/geometry/tet_smooth/patch.rs:767` | Apply a plan (journaled). |
| `Patch::unapply_dv` | `src/geometry/tet_smooth/patch.rs:778` | Take a plan's volume change back off the tally. |
| `Patch::candidates` | `src/geometry/tet_smooth/patch.rs:790` | Valid operation plans touching a cell, in the prototype's order. |
| `triangulate_polygon` | `src/geometry/tet_smooth/patch.rs:842` | Klincsek dynamic programme: triangulation of polygon 0..m-1 minimising the worst triangle score (m <= m_max). |
| `SmoothParams` | `src/geometry/tet_smooth/smoother.rs:14` | Smoother and polish parameters (remesh_lab SmoothParams); carries no behaviour. |
| `SmoothParams::new` | `src/geometry/tet_smooth/smoother.rs:38` | Default smoother parameters for the given thresholds and surface tolerance. |
| `Phase` | `src/geometry/tet_smooth/smoother.rs:65` | Smoothing phase: untangle, analytic mean-ratio, or finite differences of the exact surrogate; carries no behaviour. |
| `Stats` | `src/geometry/tet_smooth/smoother.rs:73` | Smoother counters; carries no behaviour. |
| `Smoother` | `src/geometry/tet_smooth/smoother.rs:82` | Patch smoother state: positions, original positions, node constraints, original surfaces and lines, movable / frozen masks, crease surfaces, parameters, counters; carries the coordinates being repaired. |
| `pts` | `src/geometry/tet_smooth/smoother.rs:101` | Corner positions of a cell. |
| `Smoother::new` | `src/geometry/tet_smooth/smoother.rs:108` | Smoother over the given positions and constraints. |
| `Smoother::constrained` | `src/geometry/tet_smooth/smoother.rs:141` | Whether a node slides on a surface or a line. |
| `Smoother::surface` | `src/geometry/tet_smooth/smoother.rs:146` | Original surface of index k, if any. |
| `Smoother::cell_energy` | `src/geometry/tet_smooth/smoother.rs:155` | Per-cell energy of the untangle or exact-surrogate phase. |
| `Smoother::fg` | `src/geometry/tet_smooth/smoother.rs:178` | Energy and projected gradient over the movable nodes. |
| `Smoother::project` | `src/geometry/tet_smooth/smoother.rs:255` | Remove the normal component of sliding nodes' gradients and keep only the tangent component of line nodes'. |
| `Smoother::vol_all_positive` | `src/geometry/tet_smooth/smoother.rs:278` | Whether every cell is positive. |
| `Smoother::smooth` | `src/geometry/tet_smooth/smoother.rs:288` | Smooth the movable nodes of a cell set together (remesh_lab PatchSmoother.smooth). |
| `Smoother::safe_set` | `src/geometry/tet_smooth/smoother.rs:439` | Move nodes to targets unless a cell inverts, then bisect node by node checking each node's own cells. |
| `Smoother::lbfgs` | `src/geometry/tet_smooth/smoother.rs:478` | L-BFGS (memory 10) with Armijo backtracking and a step cap of step_cap times the shortest edge. |
| `Smoother::set` | `src/geometry/tet_smooth/smoother.rs:576` | Write flat positions into x. |
| `Smoother::polish` | `src/geometry/tet_smooth/smoother.rs:583` | Gauss-Seidel exact polish of every movable (or crease) node of the given bad cells, max_rounds rounds. |
| `Smoother::polish_node` | `src/geometry/tet_smooth/smoother.rs:614` | Polish one node by Nelder-Mead on the p-norm of its star's exact scores (remesh_lab PatchSmoother.polish). |
| `nelder_mead_simplex` | `src/geometry/tet_smooth/smoother.rs:769` | scipy's non-adaptive Nelder-Mead from a given initial simplex (xatol, fatol, maxiter). |
