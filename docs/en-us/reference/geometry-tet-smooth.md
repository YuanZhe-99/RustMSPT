# Smooth-First Tet Repair — `tet-repair` `mode: smooth`

Reference for the smooth-first local repair (`src/geometry/tet_smooth/`), the production port of the
Cohesive-Layer-Simulation `code/mesh/remesh_lab` prototype: quality and the smooth surrogate (`quality.rs`), analytic
energies (`energy.rs`), feature surfaces and lines (`surfaces.rs`), the journaled patch and its local operations
(`patch.rs`), the smoother and the exact polish (`smoother.rs`) and the driver with the coarsening pass, the volume
fix and the bookkeeping (`mod.rs`). The pipeline entry is `run_smooth` in
[`pipeline-tet-repair.md`](pipeline-tet-repair.md); the closest-point search is `closest`'s
([`pipeline-closest.md`](pipeline-closest.md)). The algorithm is the *Smooth mode* section of
[`algorithms/tet-repair.md`](../algorithms/tet-repair.md).

## Index

| Item | Source | Summary |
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

## `src/geometry/tet_smooth/mod.rs`

### `struct SmoothRepairParams`
- **Summary:** Parameters of the smooth-first repair (remesh_lab RepairParams); carries no behaviour.

### `SmoothRepairParams::new(lim: Limits) -> Self`
- **Summary:** Default parameters for the given thresholds (rings 2, cycles 4, the prototype's defaults); returns SmoothRepairParams; side effects: none.

### `struct SmoothRepaired`
- **Summary:** Repaired mesh, kept / removed rows, node moves, patch of every new and removed cell, and the report; carries no behaviour.

### `pts(x: &[[f64; 3]], c: &[u32; 4]) -> P4`
- **Summary:** Corner positions of a cell; returns P4; side effects: none.

### `struct Uf`
- **Summary:** Union-find over indices; carries the parent array.

### `Uf::find(&mut self, a: usize) -> usize`
- **Summary:** Root of a, with path compression; returns usize; side effects: compresses paths.

### `Uf::union(&mut self, a: usize, b: usize)`
- **Summary:** Join the sets of a and b (lower root wins); returns nothing; side effects: mutates the parents.

### `clusters(tets: &[[u32; 4]], seed: &[bool], n: usize) -> Vec<Vec<usize>>`
- **Summary:** Connected components (shared nodes) of the seed cells, largest first; returns Vec<Vec<usize>>; side effects: none.

### `node_cells(tets: &[[u32; 4]], n: usize) -> (Vec<usize>, Vec<u32>)`
- **Summary:** CSR of the cells at every node; returns (offsets, cells); side effects: none.

### `grow(tets: &[[u32; 4]], nc: &(Vec<usize>, Vec<u32>), cells: &[usize], rings: usize) -> Vec<usize>`
- **Summary:** Cells within `rings` node rings of the given cells, sorted; returns Vec<usize>; side effects: none.

### `merge_overlapping(tets: &[[u32; 4]], groups: &[Vec<usize>], n: usize, rings: usize) -> Vec<(Vec<usize>, Vec<usize>)>`
- **Summary:** Grow every cluster by rings and merge clusters whose patches share a cell, largest first; returns Vec<(cluster cells, patch cells)>; side effects: none.

### `lex_key(v: &[f64]) -> Vec<f64>`
- **Summary:** The six worst scores, descending, rounded to 1e-9 (the lexicographic acceptance key); returns Vec<f64>; side effects: none.

### `lex_lt(a: &[f64], b: &[f64]) -> bool`
- **Summary:** Lexicographic a < b of two keys (shorter wins on a tie); returns bool; side effects: none.

### `eval_ids(p: &Patch, cells: &[u32]) -> (Vec<u32>, Vec<u32>)`
- **Summary:** Cells in the stars of the nodes of the given cells, and those nodes, both sorted; returns (Vec<u32>, Vec<u32>); side effects: none.

### `maxf(v: &[f64]) -> f64`
- **Summary:** Largest value (-inf for none); returns f64; side effects: none.

### `fix_cell(p: &mut Patch, sm: &mut Smoother, cid: u32, prm: &SmoothRepairParams) -> Option<serde_json::Value>`
- **Purpose:** Try the operations touching a cell and apply the best (remesh_lab repair._fix_cell).
- **Inputs:** patch, smoother, cell, parameters.
- **Returns:** A record of the applied operation, or None.
- **Side effects:** Mutates the patch and the positions.
- **Notes:** Candidates are ranked by their worst score after the operation (cost first when it is good); the top_k are tried with a local smooth and taken when the neighbourhood's sorted scores improve lexicographically.

### `size_field(x: &[[f64; 3]], t: &[[u32; 4]], seed: &[bool]) -> Vec<f64>`
- **Summary:** Target edge length per node: mean edge length outside the seed cells, the nearest outside node's value inside; returns Vec<f64>; side effects: none.

### `coarsen(p: &mut Patch, sm: &mut Smoother, h_t: &[f64], prm: &SmoothRepairParams) -> Vec<serde_json::Value>`
- **Purpose:** Coarsening pass of the Merge cleanup (remesh_lab coarsen.coarsen).
- **Inputs:** patch, smoother, target sizes, parameters.
- **Returns:** Records of the accepted collapses.
- **Side effects:** Mutates the patch and the positions.
- **Notes:** Edges shorter than beta x the target, shortest relative first, both ways; kept when no new edge exceeds gamma x the target and no neighbourhood cell (after a short smooth) is worse than max(slack, min(cap, its worst before)). At most six passes.

### `targeted(p: &Patch, sm: &mut Smoother, prm: &SmoothRepairParams)`
- **Summary:** Exact-surrogate smoothing of the cells round the still-bad cells (two node rings); returns nothing; side effects: moves nodes.

### `feature_faces(nd: u32, cells: &[[u32; 4]], doms: &[i64], pairs: &HashMap<(i64, i64), usize>) -> (Vec<[u32; 2]>, Vec<i64>)`
- **Summary:** Feature faces at a node among its cells: other-node pairs and surface index per face (-1 when not a listed surface); returns (Vec<[u32; 2]>, Vec<i64>); side effects: none.

### `bounded_lsq(m: &[Vec<f64>], b: &[f64], lo: &[f64], hi: &[f64]) -> Vec<f64>`
- **Summary:** Bounded least squares min |M d + b|^2 with lo <= d <= hi by cyclic coordinate descent; returns Vec<f64>; side effects: none.

### `volume_fix( x: &mut [[f64; 3]], x0: &[[f64; 3]], t: &[[u32; 4]], domain: &[i64], tn: &[[u32; 4]], domn: &[i64], slide_id: &[i64], surf: &DomainSurfaces, tol: f64, active: &[bool], ) -> serde_json::Value`
- **Purpose:** Restore every domain's volume with one normal offset per feature surface (remesh_lab repair._volume_fix).
- **Inputs:** positions, originals, original cells and domains, new cells and domains, slide surfaces, surfaces, tolerance, active nodes.
- **Returns:** JSON record of the relative changes and offsets.
- **Side effects:** Moves sliding nodes along their original normals.
- **Notes:** Offsets are bounded by tol in total; each step is halved until every cell stays positive; at most four rounds.

### `repair_smooth(points: &[f64], tets: &[u32], density: &[i64], domain: Option<&[i64]>, fixed: &[bool], region: Option<&[u32]>, prm: &SmoothRepairParams) -> Result<SmoothRepaired>`
- **Purpose:** The smooth-first local repair of a tet mesh (port of the remesh_lab prototype).
- **Inputs:** points (n, 3) flat, cells (m, 4) flat, density, optional domain, fixed, optional region cells, parameters.
- **Returns:** SmoothRepaired, or an error for ragged arrays or an index out of range.
- **Side effects:** Prints progress to stderr when verbose.
- **Notes:** Bad cells (plus the region) -> clusters -> patches (rings, merged when overlapping) -> per patch: optional coarsening, smoothing, exact smoothing, cycles of operations and polish; then the volume fix and up to two polish passes over what is left (when at most 2000 cells). No node is added; kept cells keep their order and come first.


## `src/geometry/tet_smooth/quality.rs`

### `type P4`
- **Summary:** Four corner positions of a tet; carries no behaviour.

### `sub(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3]`
- **Summary:** a - b; returns [f64; 3]; side effects: none.

### `add(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3]`
- **Summary:** a + b; returns [f64; 3]; side effects: none.

### `scale(a: &[f64; 3], s: f64) -> [f64; 3]`
- **Summary:** a times s; returns [f64; 3]; side effects: none.

### `dot(a: &[f64; 3], b: &[f64; 3]) -> f64`
- **Summary:** Dot product; returns f64; side effects: none.

### `cross(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3]`
- **Summary:** Cross product; returns [f64; 3]; side effects: none.

### `norm(a: &[f64; 3]) -> f64`
- **Summary:** Euclidean length; returns f64; side effects: none.

### `volume(p: &P4) -> f64`
- **Summary:** Signed tet volume (positive for the FACES orientation); returns f64; side effects: none.

### `struct Exact`
- **Summary:** YAFEQ aspect ratio, smallest dihedral angle (deg), smallest height and signed volume of one cell; carries no behaviour.

### `struct Limits`
- **Summary:** Bad-cell thresholds: aspect-ratio limit, smallest dihedral (deg), smallest height (length); carries no behaviour.

### `face_normals(p: &P4) -> [[f64; 3]; 4]`
- **Summary:** Twice-area normals of the four faces in FACES order (outward for a positive tet); returns [[f64; 3]; 4]; side effects: none.

### `exact(p: &P4) -> Exact`
- **Purpose:** Exact criteria of one cell, as remesh_lab quality.exact.
- **Inputs:** corner positions.
- **Returns:** Exact (ar = inf when |V| <= 1e-30; dihedral from sign-corrected face normals).
- **Side effects:** None.

### `score(e: &Exact, lim: &Limits) -> f64`
- **Summary:** Exact score max(ar/limit, min_dihedral/dmin, min_height/h), inf for a non-positive cell (<= 1 is good); returns f64; side effects: none.

### `cell_score(p: &P4, lim: &Limits) -> f64`
- **Summary:** Exact score of a cell from its corners; returns f64; side effects: none.

### `is_bad(e: &Exact, lim: &Limits) -> bool`
- **Summary:** Whether a cell breaks a threshold or is not positive (remesh_lab bad_mask); returns bool; side effects: none.

### `smooth_score(p: &P4, lim: &Limits, pe: f64) -> (f64, f64)`
- **Purpose:** Smooth surrogate of the exact score (p-norms of the three ratios, C^1 where V > 0), as remesh_lab quality_fast.
- **Inputs:** corners, thresholds, exponent p.
- **Returns:** (score, signed volume); score inf when V <= 0.
- **Side effects:** None.
- **Notes:** Differentiated by finite differences in the exact smoothing phase.


## `src/geometry/tet_smooth/energy.rs`

### `powi_sq(x: f64, p: i32) -> f64`
- **Summary:** x to an integer power; returns f64; side effects: none.

### `mr_energy(x: &P4, q0: f64, h0: f64, p: i32, s_t: f64, w_s: f64) -> (f64, [[f64; 3]; 4])`
- **Purpose:** Mean-ratio + smooth-height energy of one cell and its analytic gradient (remesh_lab energy.mr_energy).
- **Inputs:** corners, q0, h0 (min height), exponent p, target s_t, weight w_s.
- **Returns:** (e, gradient per corner); e = inf and gradient 0 when V <= 0.
- **Side effects:** None.
- **Notes:** e = hinge(s - s_t)^2 + w_s s^2 with s = ((q0/q)^p + (h0/h_s)^p)^(1/p).

### `untangle_energy(x: &P4, vref: f64) -> (f64, [[f64; 3]; 4])`
- **Summary:** Untangling energy max(0, V_ref - V)^2 / V_ref^2 and its gradient; returns (f64, [[f64; 3]; 4]); side effects: none.

### `gradients_match_finite_differences()`
- **Summary:** Test: both energies' gradients match central differences; returns nothing; side effects: none.


## `src/geometry/tet_smooth/surfaces.rs`

### `faces_of(tets: &[[u32; 4]]) -> Vec<([u32; 3], Vec<u32>)>`
- **Summary:** Every face once as a sorted node triple with its owner cells; returns Vec<([u32; 3], Vec<u32>)> in sorted order; side effects: none.

### `struct DomainSurfaces`
- **Summary:** Feature faces (interfaces first, then walls), their surface index, the sorted domain pairs, owners and the count of faces held by three or more cells; carries no behaviour.

### `domain_surfaces(tets: &[[u32; 4]], domain: &[i64], fixed: &[bool]) -> DomainSurfaces`
- **Purpose:** Feature surfaces from cell domains (remesh_lab features.domain_surfaces).
- **Inputs:** cells, domain per cell, fixed per node.
- **Returns:** DomainSurfaces: faces between two domains and single-owner faces not all fixed, labelled by (d1, d2) or (d, -1).
- **Side effects:** None.
- **Notes:** Pairs are sorted, as numpy's unique.

### `node_pairs_of(n: usize, s: &DomainSurfaces) -> Vec<Vec<usize>>`
- **Summary:** Per node the sorted feature-surface indices it lies on; returns Vec<Vec<usize>>; side effects: none.

### `node_classes(x: &[[f64; 3]], s: &DomainSurfaces, npairs: &[Vec<usize>], fixed: &[bool], crease_deg: f64) -> (Vec<u8>, Vec<i64>)`
- **Purpose:** Node classes FREE / SLIDE / FIXED and the slide surface per node.
- **Inputs:** positions, surfaces, node surface lists, fixed, crease angle (deg).
- **Returns:** (classes, slide surface or -1).
- **Side effects:** None.
- **Notes:** A node on two or more surfaces or fixed is held; a sliding node with a facet more than crease_deg off its principal normal (largest eigenvector of the mean n n^T) is held too.

### `struct FeatureLines`
- **Summary:** Feature-line segments, their line ids, interior line node ids, neighbours and segment degree per node; carries no behaviour.

### `feature_lines(n: usize, s: &DomainSurfaces, fixed: &[bool]) -> FeatureLines`
- **Purpose:** Feature lines: edges of feature faces shared by two or more surfaces (remesh_lab features.feature_lines).
- **Inputs:** node count, surfaces, fixed.
- **Returns:** FeatureLines; a node is an interior line node with exactly two segments of one surface set and not fixed.
- **Side effects:** None.
- **Notes:** Line ids index the surface sets sorted lexicographically.

### `struct ProjSet`
- **Summary:** Closest-point set over fixed triangles or segments (the original surfaces / lines) with area-weighted node normals; carries the BVH.

### `ProjSet::triangles(x: &[[f64; 3]], tris: &[[u32; 3]]) -> Result<Self>`
- **Summary:** Build a closest-point set over triangles and their unit area-weighted node normals; returns Result<ProjSet>; side effects: none.

### `ProjSet::segments(x: &[[f64; 3]], segs: &[[u32; 2]]) -> Result<Self>`
- **Summary:** Build a closest-point set over segments; returns Result<ProjSet>; side effects: none.

### `ProjSet::project(&self, p: &[f64; 3]) -> ([f64; 3], f64)`
- **Summary:** Exact closest point on the set and its distance; returns ([f64; 3], f64); side effects: none.

### `compact(x: &[[f64; 3]], ids: impl Iterator<Item = u32>) -> (Vec<f64>, Vec<u32>, HashMap<u32, u32>)`
- **Summary:** Compact vertex list and corner indices for the referenced nodes; returns (flat vertices, corners, node map); side effects: none.

### `oriented_pair_normals(x: &[[f64; 3]], tets: &[[u32; 4]], domain: &[i64], s: &DomainSurfaces, p: usize) -> Vec<[f64; 3]>`
- **Summary:** Area-weighted node normals of one feature surface, from the lower domain into the higher (walls: outward), not normalised; returns Vec<[f64; 3]>; side effects: none.


## `src/geometry/tet_smooth/patch.rs`

### `struct Plan`
- **Summary:** A local operation: removed cells, new cells, their domains and the per-domain volume change (empty when exact); carries no behaviour.

### `enum OpKind`
- **Summary:** Kinds of local operation; carries no behaviour.

### `OpKind::name(self) -> &'static str`
- **Summary:** Operation name as the prototype reports it; returns &str; side effects: none.

### `enum Jr`
- **Summary:** Journal entry of a patch edit (cell added / removed with its nodes); carries no behaviour.

### `struct Patch`
- **Summary:** Mutable patch of cells with node stars, a journal for undo, frozen / movable / removable node masks and the surface tolerance; carries the topology state.

### `pts(x: &[[f64; 3]], c: &[u32; 4]) -> P4`
- **Summary:** Corner positions of a cell; returns P4; side effects: none.

### `sorted4(c: &[u32; 4]) -> [u32; 4]`
- **Summary:** Cell nodes sorted; returns [u32; 4]; side effects: none.

### `Patch::new(tets: &[[u32; 4]], domain: &[i64], rows: &[usize], movable: &[bool], fixed_user: &[bool], deg_all: &[u32], tol: f64) -> Self`
- **Purpose:** Patch over the given rows.
- **Inputs:** cells, domains, rows, movable, user-fixed, cells per node in the whole mesh, tolerance.
- **Returns:** Patch.
- **Side effects:** None.
- **Notes:** A node with a cell outside the patch is frozen: not movable and not removable.

### `Patch::add(&mut self, nodes: [u32; 4], mat: i64, orig: i64, journal: bool) -> u32`
- **Summary:** Add a cell (optionally journaled); returns its id; side effects: updates stars and journal.

### `Patch::unstar(&mut self, cid: u32, nodes: &[u32; 4])`
- **Summary:** Remove a cell id from its nodes' stars; returns nothing; side effects: mutates stars.

### `Patch::remove(&mut self, cid: u32)`
- **Summary:** Remove a live cell (journaled); returns nothing; side effects: mutates cells, stars, journal.

### `Patch::mark(&self) -> usize`
- **Summary:** Current journal length (an undo mark); returns usize; side effects: none.

### `Patch::undo(&mut self, mark: usize)`
- **Summary:** Undo journal entries back to a mark; returns nothing; side effects: restores cells and stars.

### `Patch::commit(&mut self)`
- **Summary:** Drop the journal after an accepted operation; returns nothing; side effects: clears the journal.

### `Patch::alive(&self) -> Vec<u32>`
- **Summary:** Ids of live cells; returns Vec<u32>; side effects: none.

### `Patch::cell(&self, cid: u32) -> [u32; 4]`
- **Summary:** Nodes of a live cell (panics on a dead one); returns [u32; 4]; side effects: none.

### `Patch::cells_array(&self, ids: &[u32]) -> Vec<[u32; 4]>`
- **Summary:** Nodes of the given live cells; returns Vec<[u32; 4]>; side effects: none.

### `Patch::cells_of_edge(&self, a: u32, b: u32) -> Vec<u32>`
- **Summary:** Live cells holding an edge; returns Vec<u32>; side effects: none.

### `Patch::cells_of_face(&self, a: u32, b: u32, c: u32) -> Vec<u32>`
- **Summary:** Live cells holding a face; returns Vec<u32>; side effects: none.

### `Patch::neighbours(&self, v: u32) -> Vec<u32>`
- **Summary:** Sorted nodes sharing a cell with v; returns Vec<u32>; side effects: none.

### `Patch::scores(&self, x: &[[f64; 3]], ids: &[u32], lim: &Limits) -> Vec<f64>`
- **Summary:** Exact scores of the given cells; returns Vec<f64>; side effects: none.

### `Patch::valid_new(&self, x: &[[f64; 3]], new: &[[u32; 4]], removed: &[u32]) -> bool`
- **Summary:** Whether new cells are positive, not duplicated (among themselves or with surviving cells) and leave no face with three owners; returns bool; side effects: none.

### `Patch::conserves(&self, x: &[[f64; 3]], new: &[[u32; 4]], removed: &[u32]) -> bool`
- **Summary:** Whether the new cells keep the removed cells' signed volume to 1e-9 relative; returns bool; side effects: none.

### `Patch::node_pairs(&self, r: u32) -> Vec<((i64, i64), Vec<[u32; 3]>)>`
- **Summary:** Feature surfaces round a non-frozen node with the faces containing it, in first-seen order; returns Vec<((i64, i64), Vec<[u32; 3]>)>; side effects: none.

### `Patch::dv_of(&self, x: &[[f64; 3]], removed: &[u32], new: &[[u32; 4]], mats: &[i64]) -> Vec<(i64, f64)>`
- **Summary:** Per-domain volume change of replacing removed cells by new ones; returns Vec<(i64, f64)>; side effects: none.

### `Patch::plan_collapse(&self, x: &[[f64; 3]], r: u32, k: u32, surface: bool) -> Option<Plan>`
- **Purpose:** Plan collapsing node r onto k (k stays), as remesh_lab Patch.plan_collapse.
- **Inputs:** positions, r, k, whether surface nodes may collapse.
- **Returns:** Plan or None.
- **Side effects:** None.
- **Notes:** Interior r: one domain round it, exact volume. Surface r: the edge on every surface of r, link condition, every sample (r and old facet centroids) within tol of the new facets; dv returned.

### `Patch::plan_flip23(&self, x: &[[f64; 3]], f: [u32; 3]) -> Option<Plan>`
- **Summary:** Plan a 2-3 flip through a face shared by two cells of one domain; returns Option<Plan>; side effects: none.

### `Patch::ring(&self, r: u32, k: u32) -> Option<(Vec<u32>, Vec<u32>)>`
- **Summary:** Ordered ring of nodes round edge (r, k) when its cells form a closed ring of one domain; returns Option<(cells, ring)>; side effects: none.

### `Patch::plan_flip32(&self, x: &[[f64; 3]], r: u32, k: u32) -> Option<Plan>`
- **Summary:** Plan a 3-2 flip round an edge of three cells; returns Option<Plan>; side effects: none.

### `Patch::plan_flip44(&self, x: &[[f64; 3]], r: u32, k: u32, which: usize) -> Option<Plan>`
- **Summary:** Plan a 4-4 flip round an edge of four cells (diagonal 0 or 1); returns Option<Plan>; side effects: none.

### `Patch::fan_cells(&self, x: &[[f64; 3]], ring: &[u32], a: u32, b: u32, lim: &Limits) -> Option<(f64, Vec<[u32; 4]>)>`
- **Summary:** Two fans of tets (tri, a) and (tri, b) over the min-max-score triangulation of a polygon; returns Option<(worst score, cells)>; side effects: none.

### `Patch::plan_edge_remove(&self, x: &[[f64; 3]], a: u32, b: u32, lim: &Limits) -> Option<Plan>`
- **Summary:** Plan the removal of an interior edge with a closed ring of five or more cells of one domain; returns Option<Plan>; side effects: none.

### `Patch::plan_surface_swap(&self, x: &[[f64; 3]], a: u32, b: u32, lim: &Limits) -> Option<Plan>`
- **Purpose:** Plan swapping a feature-surface edge for the other diagonal of its two feature faces (remesh_lab plan_surface_swap).
- **Inputs:** positions, edge (a, b), thresholds.
- **Returns:** Plan with dv, or None.
- **Side effects:** None.
- **Notes:** Both diagonals' midpoints within tol of the other triangulation; volume moves between the two sides by the tet (a, b, v1, vm).

### `Patch::plan_cluster_collapse(&self, x: &mut [[f64; 3]], nodes: &[u32], keep: u32, point: [f64; 3]) -> Option<Plan>`
- **Summary:** Plan collapsing a cluster of nodes onto keep placed at point (feature-line micro-loops); returns Option<Plan>; side effects: leaves x[keep] at point when a plan is returned, restores it otherwise.

### `Patch::apply(&mut self, plan: &Plan) -> Vec<u32>`
- **Summary:** Apply a plan (journaled); returns the new cell ids; side effects: mutates cells, stars, journal and the volume tally.

### `Patch::unapply_dv(&mut self, plan: &Plan)`
- **Summary:** Take a plan's volume change back off the tally; returns nothing; side effects: mutates the tally.

### `Patch::candidates(&self, x: &[[f64; 3]], cid: u32, surface: bool, allow: &[OpKind], lim: &Limits) -> Vec<(OpKind, Plan)>`
- **Purpose:** Valid operation plans touching a cell, in the prototype's order.
- **Inputs:** positions, cell, whether surface operations are allowed, allowed kinds, thresholds.
- **Returns:** Vec<(OpKind, Plan)>.
- **Side effects:** None.
- **Notes:** Per edge: collapses both ways, 3-2, 4-4; per face: 2-3; per edge again: edge removal and (surface) swap.

### `triangulate_polygon(m: usize, score_tri: &dyn Fn(usize, usize, usize) -> f64, m_max: usize) -> Option<(f64, Vec<(usize, usize, usize)>)>`
- **Summary:** Klincsek dynamic programme: triangulation of polygon 0..m-1 minimising the worst triangle score (m <= m_max); returns Option<(worst, triangles)>; side effects: none.


## `src/geometry/tet_smooth/smoother.rs`

### `struct SmoothParams`
- **Summary:** Smoother and polish parameters (remesh_lab SmoothParams); carries no behaviour.

### `SmoothParams::new(lim: Limits, tol: f64) -> Self`
- **Summary:** Default smoother parameters for the given thresholds and surface tolerance; returns SmoothParams; side effects: none.

### `enum Phase`
- **Summary:** Smoothing phase: untangle, analytic mean-ratio, or finite differences of the exact surrogate; carries no behaviour.

### `struct Stats`
- **Summary:** Smoother counters; carries no behaviour.

### `struct Smoother`
- **Summary:** Patch smoother state: positions, original positions, node constraints, original surfaces and lines, movable / frozen masks, crease surfaces, parameters, counters; carries the coordinates being repaired.

### `pts(x: &[[f64; 3]], c: &[u32; 4]) -> P4`
- **Summary:** Corner positions of a cell; returns P4; side effects: none.

### `Smoother::new( x: Vec<[f64; 3]>, slide_id: Vec<i64>, normals: Vec<[f64; 3]>, surfaces: Vec<Option<ProjSet>>, movable: Vec<bool>, line_id: Vec<i64>, tangents: Vec<[f64; 3]>, lines: HashMap<i64, ProjSet>, crease_pair: Vec<i64>, prm: SmoothParams, ) -> Self`
- **Summary:** Smoother over the given positions and constraints; returns Smoother; side effects: none.

### `Smoother::constrained(&self, v: usize) -> bool`
- **Summary:** Whether a node slides on a surface or a line; returns bool; side effects: none.

### `Smoother::surface(&self, k: i64) -> Option<&ProjSet>`
- **Summary:** Original surface of index k, if any; returns Option<&ProjSet>; side effects: none.

### `Smoother::cell_energy(&self, p: &P4, phase: Phase, vref: f64) -> f64`
- **Summary:** Per-cell energy of the untangle or exact-surrogate phase; returns f64 (inf for a non-positive cell in the latter); side effects: none.

### `Smoother::fg(&mut self, xm: &[f64], c: &[[u32; 4]], nodes: &[u32], x0m: &[f64], l: f64, phase: Phase, vref: &[f64]) -> (f64, Option<Vec<f64>>)`
- **Purpose:** Energy and projected gradient over the movable nodes.
- **Inputs:** positions (flat), cells, nodes, start positions, mean edge, phase, per-cell V_ref.
- **Returns:** (E, gradient) or (inf, None) when a cell is not positive.
- **Side effects:** Writes the positions into x.
- **Notes:** Adds the regulariser w |x - x0|^2 / L^2 (x10 for sliding nodes) and the steep penalty beyond the slide cap.

### `Smoother::project(&self, g: &mut [f64], nodes: &[u32])`
- **Summary:** Remove the normal component of sliding nodes' gradients and keep only the tangent component of line nodes'; returns nothing; side effects: mutates g.

### `Smoother::vol_all_positive(&self, c: &[[u32; 4]]) -> bool`
- **Summary:** Whether every cell is positive; returns bool; side effects: none.

### `Smoother::smooth(&mut self, c: &[[u32; 4]], max_iter: Option<usize>, rounds: Option<usize>, phase_mode: Phase, stars: Option<&[Vec<u32>]>)`
- **Purpose:** Smooth the movable nodes of a cell set together (remesh_lab PatchSmoother.smooth).
- **Inputs:** cells, max iterations, rounds, phase, optional patch stars.
- **Returns:** None.
- **Side effects:** Moves nodes in x.
- **Notes:** Only nodes whose whole star is in the set move. Per round: untangle if needed, L-BFGS, then the hard cap of constrained nodes to slide_cap from the original and projection onto the original surfaces / lines. The exact phase is undone when it spreads badness.

### `Smoother::safe_set(&mut self, sel: &[u32], q: &[[f64; 3]], c: &[[u32; 4]])`
- **Summary:** Move nodes to targets unless a cell inverts, then bisect node by node checking each node's own cells; returns nothing; side effects: moves nodes in x.

### `Smoother::lbfgs(&mut self, c: &[[u32; 4]], nodes: &[u32], x0m: &[f64], l: f64, lmin: f64, phase: Phase, vref: &[f64], max_iter: usize)`
- **Summary:** L-BFGS (memory 10) with Armijo backtracking and a step cap of step_cap times the shortest edge; returns nothing; side effects: moves nodes in x.

### `Smoother::set(&mut self, nodes: &[u32], x: &[f64])`
- **Summary:** Write flat positions into x; returns nothing; side effects: moves nodes in x.

### `Smoother::polish(&mut self, star_of: &dyn Fn(u32) -> Vec<[u32; 4]>, bad: &[[u32; 4]], max_rounds: usize, faces_of: &dyn Fn(u32) -> (Vec<[u32; 2]>, Vec<i64>)) -> usize`
- **Summary:** Gauss-Seidel exact polish of every movable (or crease) node of the given bad cells, max_rounds rounds; returns the number of nodes moved; side effects: moves nodes in x.

### `Smoother::polish_node(&mut self, nd: u32, crease: bool, c: &[[u32; 4]], faces_of: &dyn Fn(u32) -> (Vec<[u32; 2]>, Vec<i64>), prm: &SmoothParams) -> bool`
- **Purpose:** Polish one node by Nelder-Mead on the p-norm of its star's exact scores (remesh_lab PatchSmoother.polish).
- **Inputs:** node, crease flag, its cells, feature faces source, parameters.
- **Returns:** Whether the node moved.
- **Side effects:** Moves the node in x (restored when nothing better is found).
- **Notes:** Starts: the node, the best of 16 seeded random trials, the star centroid. Accepted when the objective drops, the star's worst does not rise and no cell turns bad. Feature nodes stay projected, within the cap, and every facet within dev_tol of the original surface both ways.

### `nelder_mead_simplex(f: &mut dyn FnMut(&[f64]) -> f64, mut sim: Vec<Vec<f64>>, xatol: f64, fatol: f64, maxiter: usize) -> Vec<f64>`
- **Summary:** scipy's non-adaptive Nelder-Mead from a given initial simplex (xatol, fatol, maxiter); returns the best vertex; side effects: calls the objective.
