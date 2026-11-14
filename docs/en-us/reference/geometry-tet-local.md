# Local Tet Repair — `tet-repair` `mode: local`

Reference for the local repair (`src/geometry/tet_local/`, method version `tet-repair-local-v3`), the production port of the `--no-merge --auto` path of the
Cohesive-Layer-Simulation prototype `code/mesh/seam_local_cut.py`, extended so that the repair keeps the geometry of material interfaces and free faces (v2) and handles seams between two non-matrix regions, acts only near the bad cells and removes edges (v3): the reference surface built once from the input mesh, with the smooth cubic patch through the input nodes and the thin-film thickness at its nodes (`refsurf.rs`); the patch and its local operations — quality `q` with the film height target, edge split, checked edge collapse, flips 3-2 / 2-3 / 4-4, edge removal for rings of 5 to 7 cells, surface fans (with seams and line nodes) and free-face tests — (`patch.rs`); one patch's clean-up with the geometry check against the reference surface, the collapse check, the surface-constrained node moves, the scope of the clean-up (`active_nodes`), the rescue bisection and the best-state return (`cleanup.rs`); and the driver that picks the patches of every round, runs them in parallel, puts them back and checks the result (`mod.rs`). The exact criteria (aspect ratio, dihedral, height) are `tet_smooth::quality::exact`'s ([`geometry-tet-smooth.md`](geometry-tet-smooth.md));
the closest point on a triangle is `closest`'s ([`pipeline-closest.md`](pipeline-closest.md)). The pipeline entry is
`run_local` in [`pipeline-tet-repair.md`](pipeline-tet-repair.md). The algorithm is the *Local mode* section of
[`algorithms/tet-repair.md`](../algorithms/tet-repair.md). Tests: `tests/tet_local_tests.rs`.

## Index

| Item | Source | Summary |
|---|---|---|
| `LocalRepairParams` | `src/geometry/tet_local/mod.rs:27` | Parameters of the local repair: thresholds, hard AR ceiling, patch radius, round / patch / time / growth caps, surface tolerance (interfaces), matrix density, feature angle, whether free-face nodes slide, largest bulge of the smooth patch, free-face tolerance, fold guard (angle, factor, tolerance), v3: active rings, rescue rounds, largest edge-removal ring, whether seam nodes are held, whether a patch that made progress may be seeded again. |
| `LocalRepairParams::new` | `src/geometry/tet_local/mod.rs:47` | Defaults for the given thresholds (ceiling 2 x limit, radius 0.5, 12 rounds, 64 patches a round, 600 s a patch, 5400 s in all, growth 6, surface / free-face tolerance and largest patch bulge 0.0002, matrix density 1000, feature angle 30 deg, free-face nodes held, v3: active_rings 1, rescue_rounds 6, edge_ring 7, seams moved, retry on). |
| `LocalRepairParams::clean` | `src/geometry/tet_local/mod.rs:91` | The clean-up parameters of one patch that follow from these. |
| `MeshSummary` | `src/geometry/tet_local/mod.rs:111` | Whole-mesh numbers: cells, bad, inverted, cells over the hard ceiling (or inverted), and AR max / dihedral min / height min over the positive cells. |
| `PatchReport` | `src/geometry/tet_local/mod.rs:129` | One patch as reported: name, centre, cells and bad cells in and out, the clean-up's info, or why it failed (the patch was then left as it was). |
| `RoundReport` | `src/geometry/tet_local/mod.rs:142` | One round as reported: bad cells (not counting cells with four held nodes) before and after, how many could seed a patch, the patches, seconds since the start. |
| `LocalReport` | `src/geometry/tet_local/mod.rs:154` | Report of the local repair: parameters, rounds, whole mesh before and after, the validity checks, volume per density, why it stopped. |
| `LocalRepaired` | `src/geometry/tet_local/mod.rs:175` | Repaired mesh (input nodes keep their rows, new nodes follow; untouched cells first in input order, then each patch's cells), per-cell old flag, and the report. |
| `pts` | `src/geometry/tet_local/mod.rs:185` | Corner positions of a cell. |
| `bad_cell` | `src/geometry/tet_local/mod.rs:191` | Whether a cell is bad for the local repair: AR over the limit, not positive, AR not finite, or below a dihedral / height threshold that is set (> 0). |
| `bad_at` | `src/geometry/tet_local/mod.rs:197` | bad_cell, for a matrix cell (`film`) with the height threshold lowered to HEIGHT_SHARE x the matrix thickness at the cell's nodes (a cell in a film thinner than min_height cannot reach it). |
| `all_exact` | `src/geometry/tet_local/mod.rs:217` | Exact criteria of every cell, in cell order (parallel). |
| `summary` | `src/geometry/tet_local/mod.rs:222` | Whole-mesh summary from the per-cell criteria. |
| `volumes` | `src/geometry/tet_local/mod.rs:245` | Signed volume per density label, summed in cell order. |
| `sorted_faces` | `src/geometry/tet_local/mod.rs:254` | The four faces of every cell as ascending node triples, sorted (parallel sort). |
| `face_counts` | `src/geometry/tet_local/mod.rs:268` | From sorted faces: (faces in one cell only, faces in more than two cells, a flag per node on a one-cell face). |
| `Grid` | `src/geometry/tet_local/mod.rs:291` | Points binned in a uniform grid of the given cell size, for ball queries. |
| `Grid::new` | `src/geometry/tet_local/mod.rs:274` | Bin the points (indices ascending inside a bin). |
| `Grid::cell` | `src/geometry/tet_local/mod.rs:308` | Grid cell of a point. |
| `Grid::ball` | `src/geometry/tet_local/mod.rs:314` | Indices of the points within r (<=) of c, ascending. |
| `Job` | `src/geometry/tet_local/mod.rs:339` | One patch cut out of the mesh: its cells and nodes (global numbers, ascending), the local arrays, the centre and the bad cells in it. |
| `choose_patches` | `src/geometry/tet_local/mod.rs:359` | Choose the patches of one round: seeds are the eligible bad cells with the most eligible bad cells within the radius, taken greedily (ties by cell index) while their patches (cells with a node within the radius of the seed's centroid) share no cell. |
| `repair_local` | `src/geometry/tet_local/mod.rs:466` | Local repair of a tet mesh (tet-repair mode: local): rounds of disjoint patches round the densest clusters of bad cells, each cleaned by local operations with its border fixed, in parallel; a later round is centred on what is left, so cells a border cut through become interior. |
| `CleanParams` | `src/geometry/tet_local/cleanup.rs:14` | Parameters of one patch's clean-up (the prototype's defaults scaled to the AR limit). |
| `CleanParams::new` | `src/geometry/tet_local/cleanup.rs:47` | The prototype's clean-up parameters for an AR limit, a hard AR ceiling and the two optional thresholds (qbad = qfloor = 1.05 / limit, qsmooth = 1.65 / limit, beta 0.3, hmax 0.6, 6 rescue rounds, 30 passes, surface and free-face tolerance 0.0002, rings = whole patch, max_ring 7, seams moved). |
| `PassInfo` | `src/geometry/tet_local/cleanup.rs:78` | One clean-up pass as reported: cells, operations, worst values, whether it counted as an improvement. |
| `CleanInfo` | `src/geometry/tet_local/cleanup.rs:93` | What one patch's clean-up did: passes, rescue rounds, operation counts, size reference, the per-pass trend, seconds, whether the time cap stopped it. |
| `Cleaned` | `src/geometry/tet_local/cleanup.rs:120` | A cleaned patch: positions, cells, region per cell and the clean-up's info. |
| `dirs` | `src/geometry/tet_local/cleanup.rs:123` | The 26 unit directions of the pattern search, in the prototype's order (x, y, z each over -1, 0, 1). |
| `tag_walls` | `src/geometry/tet_local/cleanup.rs:146` | Find the surface nodes of a fresh patch: a node with a face between two regions or a free face is a wall node. A wall node is fixed when its surface triangles do not form a manifold fan; a node on more than one kind of surface (a triple line) is a line node (v3: never moved, collapsed only along the line; with hold_seams it is fixed, as in v2); a node inside a seam (faces between the same two non-matrix regions only) is a movable wall node (v3; fixed with hold_seams). |
| `fan_pts` | `src/geometry/tet_local/cleanup.rs:177` | Surface triangles at the given nodes as positions, with their free flags and the manifold flag (see LocalPatch::fan). |
| `tri_normal` | `src/geometry/tet_local/cleanup.rs:183` | Unit normal of a triangle (zero for a degenerate one). |
| `mean_normal` | `src/geometry/tet_local/cleanup.rs:190` | Unit mean normal of triangles, area weighted (None when it vanishes). |
| `deviation` | `src/geometry/tet_local/cleanup.rs:203` | Largest distance of the triangles' probes (centre, edge midpoints, three inner points) to the smooth reference surface (inf when a probe finds none). |
| `dist_tris` | `src/geometry/tet_local/cleanup.rs:232` | Distance of a point to a set of triangles (inf for none). |
| `geom_ok` | `src/geometry/tet_local/cleanup.rs:249` | Decide whether replacing the surface triangles `old` by `new` (same outline) keeps the geometry. |
| `size_reference` | `src/geometry/tet_local/cleanup.rs:300` | Median edge length of the matrix cells of the patch (every cell's six edges; all cells when there is no matrix cell). |
| `check` | `src/geometry/tet_local/cleanup.rs:334` | Decide a collapse u -> v from the cells it moved. |
| `try_collapse` | `src/geometry/tet_local/cleanup.rs:398` | Try the collapse a -> b with the quality, topology and geometry checks of `check`. |
| `smooth` | `src/geometry/tet_local/cleanup.rs:418` | Move the nodes of poor stars towards the mean of their neighbours when that raises the star's worst q; a wall node is put on the smooth reference surface and moves only when its surface triangles keep the geometry (geom_ok). |
| `FILM_SIZE` | `src/geometry/tet_local/cleanup.rs:515` | Lateral size wanted in a thin film, as a multiple of the film's thickness. |
| `local_size` | `src/geometry/tet_local/cleanup.rs:519` | Size reference of an edge: h0, lowered to FILM_SIZE x the matrix thickness at its ends in a thin film. |
| `region_quality` | `src/geometry/tet_local/cleanup.rs:524` | Worst values over the live cells: cells over a threshold (an inverted cell is over any), AR max (inf with an inverted cell), dihedral min (deg), height min. |
| `active_nodes` | `src/geometry/tet_local/cleanup.rs:544` | Per node whether it is within prm.rings rings of cells of a live cell with q < qbad (None for the whole patch, rings = usize::MAX); returns Option<Vec<bool>>; side effects: none. |
| `hard_count` | `src/geometry/tet_local/cleanup.rs:570` | Number of live cells over the hard AR ceiling or not positive. |
| `worst_first` | `src/geometry/tet_local/cleanup.rs:575` | Live cells as (q, id), worst first (ties by id). |
| `PatchSurface` | `src/geometry/tet_local/cleanup.rs:583` | What a patch knows of the mesh's surfaces: the reference triangles near it, per node whether it lies on a free face of the whole mesh, and the faces that only look free inside the patch. |
| `PatchSurface::closed_patch` | `src/geometry/tet_local/cleanup.rs:594` | A patch with no free face: the reference surface is built from the patch's own region interfaces. |
| `drop_unused` | `src/geometry/tet_local/cleanup.rs:602` | Renumber a patch so that added nodes no live cell uses are gone (input nodes keep their rows). |
| `split_edge` | `src/geometry/tet_local/cleanup.rs:637` | Bisect the edge a-b; on a surface (interface or free face) the new node is put on the smooth reference surface. |
| `clean_patch` | `src/geometry/tet_local/cleanup.rs:686` | Repair one patch by local operations only: per pass, collapse every edge shorter than beta x h0 (shortest first, the freer node goes), collapse an edge of each cell with q < qbad when the star's worst cell gets better, flip (3-2, 2-3, 4-4, edge removal for rings up to max_ring) round those cells, then move nodes (with `rings` set, short edges and node moves only within that many rings of cells of the cells with q < qbad); when a pass removes no node and gains nothing measurable, bisect the longest edge (longer than hmax x h0) of the cells still below a threshold, up to `rescue` times (v3: `rescue_rounds`; 0 adds no node) (a node added that way is not collapsed again; on a surface it is put on the reference surface). |
| `LFACES` | `src/geometry/tet_local/patch.rs:9` | Faces of a cell in the prototype's order (only the order of the flip attempts depends on it). |
| `Crit` | `src/geometry/tet_local/patch.rs:13` | What q carries besides 1 / AR: smallest dihedral (deg) and height wanted, the 1 / AR limit they are scaled to, and 1 / (hard AR ceiling). |
| `HEIGHT_SHARE` | `src/geometry/tet_local/patch.rs:22` | Share of the local matrix thickness a cell's height must reach where the film is thinner than min_height / HEIGHT_SHARE (a cell between two walls cannot be higher than their distance). |
| `Ops` | `src/geometry/tet_local/patch.rs:26` | Counters of the operations done on a patch. |
| `quality_q` | `src/geometry/tet_local/patch.rs:42` | Quality q of one cell: 1 / aspect ratio (YAFEQ: circumradius / (3 x inradius), regular tet 1), lowered to the dihedral and height ratios when `crit` is given. |
| `pair` | `src/geometry/tet_local/patch.rs:92` | Unordered pair of region labels, smaller first. |
| `key` | `src/geometry/tet_local/patch.rs:98` | The four nodes of a cell, ascending (its identity whatever the orientation). |
| `LocalPatch` | `src/geometry/tet_local/patch.rs:106` | Cells of one patch (dead cells keep their slot, ids only grow), cells at every node, fixed and wall flags, and operation counters. |
| `LocalPatch::new` | `src/geometry/tet_local/patch.rs:141` | Build a patch from local arrays. |
| `LocalPatch::add` | `src/geometry/tet_local/patch.rs:169` | Append a live cell and register it at its nodes. |
| `LocalPatch::kill` | `src/geometry/tet_local/patch.rs:182` | Remove a live cell from the node lists (its slot stays). |
| `LocalPatch::revive` | `src/geometry/tet_local/patch.rs:195` | Bring a killed cell back under its old id. |
| `LocalPatch::rollback` | `src/geometry/tet_local/patch.rs:204` | Drop every cell with id >= mark (the cells added since). |
| `LocalPatch::pts` | `src/geometry/tet_local/patch.rs:217` | Corner positions of a cell. |
| `LocalPatch::vol` | `src/geometry/tet_local/patch.rs:223` | Signed volume of a cell. |
| `LocalPatch::q` | `src/geometry/tet_local/patch.rs:229` | Quality q of a cell of region r with the patch's criteria (see quality_q; the height term uses height_target). |
| `LocalPatch::height_target` | `src/geometry/tet_local/patch.rs:251` | Height wanted of a cell of region r: min_height, for a matrix cell lowered to HEIGHT_SHARE x the smallest matrix thickness at its nodes in a thinner film. |
| `LocalPatch::q_ar` | `src/geometry/tet_local/patch.rs:261` | 1 / aspect ratio of a cell alone (negative when inverted). |
| `LocalPatch::min_q` | `src/geometry/tet_local/patch.rs:266` | Smallest q over the given cells (`default` for none). |
| `LocalPatch::length` | `src/geometry/tet_local/patch.rs:276` | Length of the edge u-v. |
| `LocalPatch::edges` | `src/geometry/tet_local/patch.rs:281` | Every edge of the live cells as (lower node, higher node), sorted. |
| `LocalPatch::around` | `src/geometry/tet_local/patch.rs:298` | Ids of the cells round the edge u-v, ascending. |
| `LocalPatch::has_edge` | `src/geometry/tet_local/patch.rs:305` | Whether a live cell has the edge u-v. |
| `LocalPatch::star` | `src/geometry/tet_local/patch.rs:310` | Ids of the cells at a node, ascending. |
| `LocalPatch::across` | `src/geometry/tet_local/patch.rs:317` | The cells other than `i` that have the three nodes of a face (one in a manifold mesh, none on the border). |
| `LocalPatch::neighbours` | `src/geometry/tet_local/patch.rs:326` | Nodes sharing a cell with n, ascending, without n. |
| `LocalPatch::face_pairs` | `src/geometry/tet_local/patch.rs:334` | Region pairs separated by the faces that contain the edge u-v, sorted. |
| `LocalPatch::node_pairs` | `src/geometry/tet_local/patch.rs:364` | Region pairs separated by the faces at node u, sorted. |
| `LocalPatch::is_free` | `src/geometry/tet_local/patch.rs:397` | Whether a face that has one cell in the patch is a free face of the whole mesh: its three nodes are free-face nodes and no cell outside the patch has it. |
| `LocalPatch::fan` | `src/geometry/tet_local/patch.rs:413` | The surface triangles at the given nodes: faces between two regions and free faces, each once, oriented out of the non-matrix cell (into the matrix; a seam between two non-matrix regions: out of the one with the smaller label) or out of the mesh. |
| `LocalPatch::split` | `src/geometry/tet_local/patch.rs:496` | Split the edge u-v at point p: every cell round the edge is bisected, so the mesh stays conforming. |
| `LocalPatch::collapse` | `src/geometry/tet_local/patch.rs:526` | Try the collapse u -> v (u disappears, v stays where it is). |
| `LocalPatch::swap` | `src/geometry/tet_local/patch.rs:596` | Replace old cells by new ones when the new ones fill the same volume and the worst cell gets better. |
| `LocalPatch::one_region` | `src/geometry/tet_local/patch.rs:636` | Whether the cells all have one region. |
| `LocalPatch::flip32` | `src/geometry/tet_local/patch.rs:641` | Flip 3-2: the three cells round the edge u-v (one region) become two on the ring's triangle. |
| `LocalPatch::flip44` | `src/geometry/tet_local/patch.rs:658` | Flip 4-4: the four cells round the edge u-v (one region) become four round one of the two diagonals of their ring. |
| `LocalPatch::remove_edge` | `src/geometry/tet_local/patch.rs:702` | Remove the edge u-v when 5 to max_ring cells of one region surround it: the cells are replaced by the cells on the best triangulation of their ring (v3). |
| `LocalPatch::flip23` | `src/geometry/tet_local/patch.rs:789` | Flip 2-3: the two cells on the face a-b-c (one region) become three round the edge joining their apexes. |
| `LocalPatch::arrays` | `src/geometry/tet_local/patch.rs:955` | Positions, live cells in id order and their regions. |
| `VOID` | `src/geometry/tet_local/refsurf.rs:12` | Region label of "no cell" (the other side of a free face). |
| `RefTri` | `src/geometry/tet_local/refsurf.rs:16` | One reference triangle: corners (input positions, oriented out of the non-matrix cell / out of the mesh), corner normals, whether each corner normal may bend the patch, its own unit normal, free-face flag and input node numbers. |
| `bary` | `src/geometry/tet_local/refsurf.rs:30` | Barycentric coordinates of a point of the triangle's plane (clamped to the triangle and renormalised). |
| `RefTri::lift` | `src/geometry/tet_local/refsurf.rs:54` | Point of the smooth patch over this triangle at barycentric coordinates b (cubic PN triangle). |
| `RefSurface` | `src/geometry/tet_local/refsurf.rs:98` | Reference triangles with their boxes, for projections onto the smooth surface and distance queries. |
| `tri_box` | `src/geometry/tet_local/refsurf.rs:107` | Box of three points. |
| `RefSurface::new` | `src/geometry/tet_local/refsurf.rs:120` | Wrap triangles and compute their boxes. |
| `RefSurface::len` | `src/geometry/tet_local/refsurf.rs:139` | Number of reference triangles. |
| `RefSurface::is_empty` | `src/geometry/tet_local/refsurf.rs:144` | Whether there is no reference triangle. |
| `RefSurface::build` | `src/geometry/tet_local/refsurf.rs:157` | Build the reference surface of a mesh: faces between a matrix cell and a cell of another region (oriented into the matrix), faces between two non-matrix regions (seams, v3: oriented out of the region with the smaller label, no into-matrix normal) and faces of one cell only (oriented out of the mesh), with area-weighted corner normals per kind (matrix interface, free face, seam). |
| `RefSurface::subset` | `src/geometry/tet_local/refsurf.rs:252` | The triangles whose box meets the box [lo, hi]. |
| `RefSurface::project` | `src/geometry/tet_local/refsurf.rs:268` | Put a point on the smooth reference surface: the nearest reference triangle of the wanted kind (free or interface) whose normal is not turned away from `hint`, then the smooth patch at the nearest point's barycentric coordinates. |
| `RefSurface::node_gaps` | `src/geometry/tet_local/refsurf.rs:335` | Thickness of the matrix at every reference node: its distance to the nearest reference triangle that faces it across the matrix. |
| `RefSurface::nodes_in` | `src/geometry/tet_local/refsurf.rs:380` | Input positions of the reference nodes of one kind inside the box [lo, hi], each once (by node number, ascending). |

## `src/geometry/tet_local/mod.rs`

### `struct LocalRepairParams`
- **Summary:** Parameters of the local repair: thresholds, hard AR ceiling, patch radius, round / patch / time / growth caps, surface tolerance (interfaces), matrix density, feature angle, whether free-face nodes slide, largest bulge of the smooth patch, free-face tolerance, fold guard (angle, factor, tolerance), v3: active rings, rescue rounds, largest edge-removal ring, whether seam nodes are held, whether a patch that made progress may be seeded again; carries no behaviour.

### `LocalRepairParams::new(lim: Limits) -> Self`
- **Summary:** Defaults for the given thresholds (ceiling 2 x limit, radius 0.5, 12 rounds, 64 patches a round, 600 s a patch, 5400 s in all, growth 6, surface / free-face tolerance and largest patch bulge 0.0002, matrix density 1000, feature angle 30 deg, free-face nodes held, v3: active_rings 1, rescue_rounds 6, edge_ring 7, seams moved, retry on); returns LocalRepairParams; side effects: none.

### `LocalRepairParams::clean(&self) -> CleanParams`
- **Summary:** The clean-up parameters of one patch that follow from these (including rings = active_rings, rescue = rescue_rounds, max_ring = edge_ring, hold_seams); returns CleanParams; side effects: none.

### `struct MeshSummary`
- **Summary:** Whole-mesh numbers: cells, bad, inverted, cells over the hard ceiling (or inverted), and AR max / dihedral min / height min over the positive cells; carries no behaviour.

### `struct PatchReport`
- **Summary:** One patch as reported: name, centre, cells and bad cells in and out, the clean-up's info, or why it failed (the patch was then left as it was); carries no behaviour.

### `struct RoundReport`
- **Summary:** One round as reported: bad cells (not counting cells with four held nodes) before and after, how many could seed a patch, the patches, seconds since the start; carries no behaviour.

### `struct LocalReport`
- **Summary:** Report of the local repair: parameters, rounds, whole mesh before and after, the validity checks, volume per density, why it stopped; carries no behaviour.

### `struct LocalRepaired`
- **Summary:** Repaired mesh (input nodes keep their rows, new nodes follow; untouched cells first in input order, then each patch's cells), per-cell old flag, and the report; carries no behaviour.

### `pts(x: &[[f64; 3]], c: &[u32; 4]) -> [[f64; 3]; 4]`
- **Summary:** Corner positions of a cell; returns P4; side effects: none.

### `bad_cell(e: &Exact, lim: &Limits) -> bool`
- **Summary:** Whether a cell is bad for the local repair: AR over the limit, not positive, AR not finite, or below a dihedral / height threshold that is set (> 0); returns bool; side effects: none.

### `bad_at(e: &Exact, c: &[u32; 4], film: bool, gap: &[f64], lim: &Limits) -> bool`
- **Summary:** bad_cell, for a matrix cell (`film`) with the height threshold lowered to HEIGHT_SHARE x the matrix thickness at the cell's nodes (a cell in a film thinner than min_height cannot reach it); returns bool; side effects: none.

### `all_exact(x: &[[f64; 3]], t: &[[u32; 4]]) -> Vec<Exact>`
- **Summary:** Exact criteria of every cell, in cell order (parallel); returns Vec<Exact>; side effects: none.

### `summary(q: &[Exact], t: &[[u32; 4]], d: &[i64], gap: &[f64], prm: &LocalRepairParams) -> MeshSummary`
- **Summary:** Whole-mesh summary from the per-cell criteria; returns MeshSummary; side effects: none.

### `volumes(q: &[Exact], density: &[i64]) -> BTreeMap<i64, f64>`
- **Summary:** Signed volume per density label, summed in cell order; returns BTreeMap<i64, f64>; side effects: none.

### `sorted_faces(t: &[[u32; 4]]) -> Vec<[u32; 3]>`
- **Summary:** The four faces of every cell as ascending node triples, sorted (parallel sort); returns Vec<[u32; 3]>; side effects: none.

### `face_counts(f: &[[u32; 3]], n: usize) -> (usize, usize, Vec<bool>)`
- **Summary:** From sorted faces: (faces in one cell only, faces in more than two cells, a flag per node on a one-cell face); returns (usize, usize, Vec<bool>); side effects: none.

### `struct Grid`
- **Summary:** Points binned in a uniform grid of the given cell size, for ball queries; carries the bins.

### `Grid::new(p: &[[f64; 3]], h: f64) -> Self`
- **Summary:** Bin the points (indices ascending inside a bin); returns Grid; side effects: none.

### `Grid::cell(q: &[f64; 3], h: f64) -> [i64; 3]`
- **Summary:** Grid cell of a point; returns [i64; 3]; side effects: none.

### `Grid::ball(&self, p: &[[f64; 3]], c: &[f64; 3], r: f64) -> Vec<u32>`
- **Summary:** Indices of the points within r (<=) of c, ascending; returns Vec<u32>; side effects: none.

### `struct Job`
- **Summary:** One patch cut out of the mesh: its cells and nodes (global numbers, ascending), the local arrays, the centre and the bad cells in it; carries no behaviour.

### `choose_patches(x: &[[f64; 3]], t: &[[u32; 4]], density: &[i64], hold: &[bool], bad: &[bool], elig: &[u32], prm: &LocalRepairParams, refs: &RefSurface, on_free: &[bool], gap: &[f64]) -> Vec<Job>`
- **Summary:** Purpose: Choose the patches of one round: seeds are the eligible bad cells with the most eligible bad cells within the radius, taken greedily (ties by cell index) while their patches (cells with a node within the radius of the seed's centroid) share no cell. Inputs: positions, cells, density, held nodes, bad flags, eligible bad cells, parameters. Returns: the jobs, in the order chosen. Side effects: None. Notes: A patch's fixed nodes are its nodes that also belong to a cell outside it, and the held nodes.

### `repair_local(points: &[f64], tets: &[u32], density: &[i64], fixed: &[bool], prm: &LocalRepairParams) -> Result<LocalRepaired>`
- **Summary:** Purpose: Local repair of a tet mesh (tet-repair mode: local): rounds of disjoint patches round the densest clusters of bad cells, each cleaned by local operations with its border fixed, in parallel; a later round is centred on what is left, so cells a border cut through become interior. Inputs: points (n x 3 flat), tets (m x 4 flat), density per cell (the region label; prm.matrix_density marks the film phase), fixed flag per node, parameters. Returns: LocalRepaired; an error for ragged arrays or an index out of range. Side effects: Prints one progress line per round to stderr. Uses the current Rayon pool. Notes: Held nodes (on a face that belongs to one cell only, or fixed) never move and are never removed. A bad cell within half a radius of the centre of an earlier patch that removed no bad cell (or failed) does not seed again (v3, `retry`; with retry false, of any earlier patch, as in v2). Stops when no bad cell can seed, after max_rounds, or after total_seconds (checked between rounds). Deterministic for a given input unless a time cap stops a patch or the run.

## `src/geometry/tet_local/cleanup.rs`

### `struct CleanParams`
- **Summary:** Parameters of one patch's clean-up (the prototype's defaults scaled to the AR limit; v3: rings, max_ring, hold_seams); carries no behaviour.

### `CleanParams::new(limit: f64, ceiling: f64, min_dihedral: f64, min_height: f64) -> Self`
- **Summary:** The prototype's clean-up parameters for an AR limit, a hard AR ceiling and the two optional thresholds (qbad = qfloor = 1.05 / limit, qsmooth = 1.65 / limit, beta 0.3, hmax 0.6, 6 rescue rounds, 30 passes, surface and free-face tolerance 0.0002, rings = whole patch, max_ring 7, seams moved); returns CleanParams; side effects: none.

### `struct PassInfo`
- **Summary:** One clean-up pass as reported: cells, operations, worst values, whether it counted as an improvement; carries no behaviour.

### `struct CleanInfo`
- **Summary:** What one patch's clean-up did: passes, rescue rounds, operation counts, size reference, the per-pass trend, seconds, whether the time cap stopped it; carries no behaviour.

### `type Cleaned`
- **Summary:** A cleaned patch: positions, cells, region per cell and the clean-up's info; carries no behaviour.

### `dirs() -> Vec<[f64; 3]>`
- **Summary:** The 26 unit directions of the pattern search, in the prototype's order (x, y, z each over -1, 0, 1); returns Vec<[f64; 3]>; side effects: none.

### `tag_walls(p: &mut LocalPatch, matrix: i64, hold_seams: bool) -> (usize, usize)`
- **Summary:** Purpose: Find the surface nodes of a fresh patch: a node with a face between two regions or a free face is a wall node. A wall node is fixed when its surface triangles do not form a manifold fan; a node on more than one kind of surface (a triple line) is a line node (v3: never moved, collapsed only along the line; with hold_seams it is fixed, as in v2); a node inside a seam (faces between the same two non-matrix regions only) is a movable wall node (v3; fixed with hold_seams). Inputs: the patch, the matrix region label. Returns: (wall nodes, nodes newly fixed). Side effects: Sets wall and fix flags on the patch.

### `fan_pts(p: &LocalPatch, nodes: &[u32], matrix: i64) -> (Vec<Tri>, Vec<bool>, bool)`
- **Summary:** Surface triangles at the given nodes as positions, with their free flags and the manifold flag (see LocalPatch::fan); returns (Vec<Tri>, Vec<bool>, bool); side effects: none.

### `tri_normal(t: &Tri) -> [f64; 3]`
- **Summary:** Unit normal of a triangle (zero for a degenerate one); returns [f64; 3]; side effects: none.

### `mean_normal(tris: &[Tri]) -> Option<[f64; 3]>`
- **Summary:** Unit mean normal of triangles, area weighted (None when it vanishes); returns Option<[f64; 3]>; side effects: none.

### `deviation(refs: &RefSurface, tris: &[Tri], free: &[bool]) -> f64`
- **Summary:** Largest distance of the triangles' probes (centre, edge midpoints, three inner points) to the smooth reference surface (inf when a probe finds none); returns f64; side effects: none.

### `dist_tris(q: &[f64; 3], tris: &[Tri]) -> f64`
- **Summary:** Distance of a point to a set of triangles (inf for none); returns f64; side effects: none.

### `geom_ok(refs: &RefSurface, old: &(Vec<Tri>, Vec<bool>), new: &(Vec<Tri>, Vec<bool>), prm: &CleanParams) -> bool`
- **Summary:** Purpose: Decide whether replacing the surface triangles `old` by `new` (same outline) keeps the geometry. Inputs: the reference surface, the triangles before and after with their free flags, the tolerance. Returns: true when (forward) the new triangles' probes are within max(tol, the old triangles' worst) of the smooth reference surface and (reverse) every reference node in the triangles' box is within max(tol, its distance to the old triangles) of the new ones. Side effects: None. Notes: Both tests are "no worse than before or within tol", so repeated changes cannot add up. The reverse test is what keeps a bump of a rough surface: its apex is a reference node and the new triangles may not leave it.

### `size_reference(p: &LocalPatch, matrix: i64) -> f64`
- **Summary:** Median edge length of the matrix cells of the patch (every cell's six edges; all cells when there is no matrix cell); returns f64; side effects: none.

### `check(p: &LocalPatch, moved: &[u32], qold: (f64, f64), prm: &CleanParams, improve: bool, v: u32, pre: Option<&(Vec<Tri>, Vec<bool>)>, refs: &RefSurface, upairs: &[(i64, i64)]) -> bool`
- **Summary:** Purpose: Decide a collapse u -> v from the cells it moved. Inputs: the patch after the collapse, the moved cells, (worst q of the surviving cells, of the whole star) before, parameters, improve (true: the worst cell of the star must get better; false: it may not fall below min(0.9 x before, qfloor)), the node v, the surface triangles at u and v before the collapse (None when u is not a wall node), the reference surface. Returns: true to keep the collapse. Side effects: None. Notes: Refuses a face shared by more than two cells, a face between two regions whose nodes are not all wall nodes, a face at v between two non-matrix regions unless the removed node u was on that seam already (`upairs`, its region pairs before: a film is never closed by a collapse), and, for a wall node u, surface triangles at v that are not a manifold fan or do not keep the geometry (geom_ok).

### `try_collapse(p: &mut LocalPatch, a: u32, b: u32, prm: &CleanParams, improve: bool, refs: &RefSurface) -> bool`
- **Summary:** Try the collapse a -> b with the quality, topology and geometry checks of `check`; returns true when done; side effects: edits the patch on success.

### `smooth(p: &mut LocalPatch, refs: &RefSurface, prm: &CleanParams, dirs: &[[f64; 3]], active: Option<&[bool]>) -> usize`
- **Summary:** Purpose: Move the nodes of poor stars towards the mean of their neighbours when that raises the star's worst q; a wall node is put on the smooth reference surface and moves only when its surface triangles keep the geometry (geom_ok). Inputs: the patch, the reference surface, parameters, the pattern-search directions, optional per-node scope flags (`active`, from active_nodes). Returns: number of nodes moved. Side effects: Moves nodes (never a fixed one or a line node, and with `active` only the flagged ones and nodes added since); counts them in ops.smooth. Notes: Nodes in index order, each seeing the moves before it. A star whose worst q stays below qbad is searched by a shrinking pattern (26 directions, steps 0.3 / 0.15 / 0.07 / 0.03 of the mean neighbour distance, up to three moves per step).

### `local_size(p: &LocalPatch, u: u32, v: u32, h0: f64) -> f64`
- **Summary:** Size reference of an edge: h0, lowered to FILM_SIZE x the matrix thickness at its ends in a thin film; returns f64; side effects: none.

### `region_quality(p: &LocalPatch, prm: &CleanParams) -> (usize, f64, f64, f64)`
- **Summary:** Worst values over the live cells: cells over a threshold (an inverted cell is over any), AR max (inf with an inverted cell), dihedral min (deg), height min; returns (usize, f64, f64, f64); side effects: none.

### `active_nodes(p: &LocalPatch, prm: &CleanParams) -> Option<Vec<bool>>`
- **Summary:** Per node whether it is within prm.rings rings of cells of a live cell with q < qbad (None for the whole patch, rings = usize::MAX); returns Option<Vec<bool>>; side effects: none.

### `hard_count(p: &LocalPatch, prm: &CleanParams) -> usize`
- **Summary:** Number of live cells over the hard AR ceiling or not positive; returns usize; side effects: none.

### `worst_first(p: &LocalPatch) -> Vec<(f64, u32)>`
- **Summary:** Live cells as (q, id), worst first (ties by id); returns Vec<(f64, u32)>; side effects: none.

### `struct PatchSurface`
- **Summary:** What a patch knows of the mesh's surfaces: the reference triangles near it, per node whether it lies on a free face of the whole mesh, and the faces that only look free inside the patch; carries no behaviour.

### `PatchSurface::closed_patch(x: &[[f64; 3]], tets: &[[u32; 4]], reg: &[i64], matrix: i64) -> Self`
- **Summary:** A patch with no free face: the reference surface is built from the patch's own region interfaces; returns PatchSurface; side effects: none.

### `drop_unused(p: LocalPatch, n_in: usize) -> LocalPatch`
- **Summary:** Renumber a patch so that added nodes no live cell uses are gone (input nodes keep their rows); returns LocalPatch; side effects: none.

### `split_edge(p: &mut LocalPatch, a: u32, b: u32, refs: &RefSurface, prm: &CleanParams) -> bool`
- **Summary:** Purpose: Bisect the edge a-b; on a surface (interface or free face) the new node is put on the smooth reference surface. Inputs: the patch, the edge, the reference surface, parameters. Returns: true when split; false when the surface point cannot be found or a new cell would not be positive (nothing is changed then). Side effects: Adds a node and cells on success.

### `clean_patch(x: &[[f64; 3]], tets: &[[u32; 4]], reg: &[i64], fixed: &[bool], surf: &PatchSurface, prm: &CleanParams) -> std::result::Result<Cleaned, String>`
- **Summary:** Purpose: Repair one patch by local operations only: per pass, collapse every edge shorter than beta x h0 (shortest first, the freer node goes), collapse an edge of each cell with q < qbad when the star's worst cell gets better, flip (3-2, 2-3, 4-4, edge removal for rings up to max_ring) round those cells, then move nodes (with `rings` set, short edges and node moves only within that many rings of cells of the cells with q < qbad); when a pass removes no node and gains nothing measurable, bisect the longest edge (longer than hmax x h0) of the cells still below a threshold, up to `rescue` times (v3: `rescue_rounds`; 0 adds no node) (a node added that way is not collapsed again; on a surface it is put on the reference surface). Inputs: local node positions, cells, region label per cell (the matrix label marks the film phase), fixed flag per node, what the patch knows of the surfaces, parameters. Returns: Ok((positions, cells, regions, info)) with the best state seen (fewest cells over the hard ceiling, then fewest over a threshold, then lowest AR max): input nodes keep their rows, new nodes follow (those no cell uses are dropped). Side effects: None beyond the returned arrays. Notes: A pass counts when it collapsed an edge or reached a better state. Stops after `passes`, `seconds`, or when the patch grew past max_growth (the patch is a valid mesh after every pass). Deterministic unless the time cap stops it. Never returns Err (kept for the caller's interface).

## `src/geometry/tet_local/patch.rs`

### `struct Crit`
- **Summary:** What q carries besides 1 / AR: smallest dihedral (deg) and height wanted, the 1 / AR limit they are scaled to, and 1 / (hard AR ceiling); carries no behaviour.

### `struct Ops`
- **Summary:** Counters of the operations done on a patch; carries no behaviour.

### `quality_q(p: &P4, crit: Option<&Crit>) -> f64`
- **Summary:** Purpose: Quality q of one cell: 1 / aspect ratio (YAFEQ: circumradius / (3 x inradius), regular tet 1), lowered to the dihedral and height ratios when `crit` is given. Inputs: corner positions; optional criteria. Returns: q > 0 for a positive cell (qlimit x dihedral / min_dihedral and qlimit x height / min_height enter as a minimum; below 1 / ceiling q is 0.01 / AR, so a cell over the hard ceiling is never traded for the other two); V / L^3 (at most -1e-12) for an inverted or flat cell. Side effects: None. Notes: A threshold of 0 drops its term. Same numbers as seam_local_cut.Patch.q with signed = True.

### `pair(a: i64, b: i64) -> (i64, i64)`
- **Summary:** Unordered pair of region labels, smaller first; returns (i64, i64); side effects: none.

### `key(t: &[u32; 4]) -> [u32; 4]`
- **Summary:** The four nodes of a cell, ascending (its identity whatever the orientation); returns [u32; 4]; side effects: none.

### `struct LocalPatch`
- **Summary:** Cells of one patch (dead cells keep their slot, ids only grow), cells at every node, fixed, wall and line flags (a line node is on a line where surfaces of different kinds meet, v3), and operation counters; carries the mesh the local operations edit.

### `LocalPatch::new(x: &[[f64; 3]], tets: &[[u32; 4]], reg: &[i64], fixed: &[bool]) -> Self`
- **Summary:** Purpose: Build a patch from local arrays. Inputs: node positions, cells (local node numbers), region label per cell, fixed flag per node. Returns: LocalPatch with no wall flag set and no criteria. Side effects: None.

### `LocalPatch::add(&mut self, t: [u32; 4], r: i64) -> u32`
- **Summary:** Append a live cell and register it at its nodes; returns its id; side effects: mutates the patch.

### `LocalPatch::kill(&mut self, i: u32)`
- **Summary:** Remove a live cell from the node lists (its slot stays); returns nothing; side effects: mutates the patch.

### `LocalPatch::revive(&mut self, i: u32)`
- **Summary:** Bring a killed cell back under its old id; returns nothing; side effects: mutates the patch.

### `LocalPatch::rollback(&mut self, mark: usize)`
- **Summary:** Drop every cell with id >= mark (the cells added since); returns nothing; side effects: mutates the patch.

### `LocalPatch::pts(&self, t: &[u32; 4]) -> P4`
- **Summary:** Corner positions of a cell; returns P4; side effects: none.

### `LocalPatch::vol(&self, t: &[u32; 4]) -> f64`
- **Summary:** Signed volume of a cell; returns f64; side effects: none.

### `LocalPatch::q(&self, t: &[u32; 4], r: i64) -> f64`
- **Summary:** Quality q of a cell of region r with the patch's criteria (see quality_q; the height term uses height_target); returns f64; side effects: none.

### `LocalPatch::height_target(&self, t: &[u32; 4], r: i64, min_height: f64) -> f64`
- **Summary:** Height wanted of a cell of region r: min_height, for a matrix cell lowered to HEIGHT_SHARE x the smallest matrix thickness at its nodes in a thinner film; returns f64; side effects: none.

### `LocalPatch::q_ar(&self, t: &[u32; 4]) -> f64`
- **Summary:** 1 / aspect ratio of a cell alone (negative when inverted); returns f64; side effects: none.

### `LocalPatch::min_q(&self, cells: &[([u32; 4], i64)], default: f64) -> f64`
- **Summary:** Smallest q over the given cells (`default` for none); returns f64; side effects: none.

### `LocalPatch::length(&self, u: u32, v: u32) -> f64`
- **Summary:** Length of the edge u-v; returns f64; side effects: none.

### `LocalPatch::edges(&self) -> Vec<(u32, u32)>`
- **Summary:** Every edge of the live cells as (lower node, higher node), sorted; returns Vec<(u32, u32)>; side effects: none.

### `LocalPatch::around(&self, u: u32, v: u32) -> Vec<u32>`
- **Summary:** Ids of the cells round the edge u-v, ascending; returns Vec<u32>; side effects: none.

### `LocalPatch::has_edge(&self, u: u32, v: u32) -> bool`
- **Summary:** Whether a live cell has the edge u-v; returns bool; side effects: none.

### `LocalPatch::star(&self, n: u32) -> Vec<u32>`
- **Summary:** Ids of the cells at a node, ascending; returns Vec<u32>; side effects: none.

### `LocalPatch::across(&self, i: u32, g: &[u32; 3]) -> Vec<u32>`
- **Summary:** The cells other than `i` that have the three nodes of a face (one in a manifold mesh, none on the border); returns Vec<u32>; side effects: none.

### `LocalPatch::neighbours(&self, n: u32) -> Vec<u32>`
- **Summary:** Nodes sharing a cell with n, ascending, without n; returns Vec<u32>; side effects: none.

### `LocalPatch::face_pairs(&self, u: u32, v: u32) -> Vec<(i64, i64)>`
- **Summary:** Region pairs separated by the faces that contain the edge u-v, sorted; returns Vec<(i64, i64)>; side effects: none.

### `LocalPatch::node_pairs(&self, u: u32) -> Vec<(i64, i64)>`
- **Summary:** Region pairs separated by the faces at node u, sorted; returns Vec<(i64, i64)>; side effects: none.

### `LocalPatch::is_free(&self, g: &[u32; 3]) -> bool`
- **Summary:** Whether a face that has one cell in the patch is a free face of the whole mesh: its three nodes are free-face nodes and no cell outside the patch has it; returns bool; side effects: none.

### `LocalPatch::fan(&self, nodes: &[u32], matrix: i64) -> (Vec<[u32; 3]>, Vec<bool>, bool)`
- **Summary:** Purpose: The surface triangles at the given nodes: faces between two regions and free faces, each once, oriented out of the non-matrix cell (into the matrix; a seam between two non-matrix regions: out of the one with the smaller label) or out of the mesh. Inputs: the nodes, the matrix label. Returns: (triangles as node triples, free flag of each, manifold): manifold is false when an edge at one of the nodes (not both ends fixed) has other than two of these triangles of one kind (region pair), unless it joins two line nodes and has one triangle of each of three or more kinds (an edge of the line). Side effects: None. Triangles in ascending order of their sorted nodes.

### `LocalPatch::split(&mut self, u: u32, v: u32, p: [f64; 3]) -> u32`
- **Summary:** Purpose: Split the edge u-v at point p: every cell round the edge is bisected, so the mesh stays conforming. Inputs: the edge, the new node's position (the new node is a wall node when the edge lies in a region interface or a free face, a free-face node when in a free face). Returns: the new node's number. Side effects: Adds a node and replaces the cells round the edge by twice as many.

### `LocalPatch::collapse<F: FnMut(&LocalPatch, &[u32], (f64, f64)) -> bool>(&mut self, u: u32, v: u32, mut check: F) -> bool`
- **Summary:** Purpose: Try the collapse u -> v (u disappears, v stays where it is). Inputs: the edge; check(patch, ids of the cells that moved to v, (worst q of the surviving cells before, worst q of the whole star before)) decides. Returns: true when done. Side effects: On success removes u's star and adds the moved cells; otherwise the patch is exactly as before (ids included). Notes: Refused without calling check when u is fixed, u is a wall node and v is not, the edge does not run in every region interface u is on, the link condition fails, a moved cell would not be positive, or a moved cell would duplicate a cell at v.

### `LocalPatch::swap(&mut self, old: &[u32], new: &[[u32; 4]], r: i64) -> bool`
- **Summary:** Purpose: Replace old cells by new ones when the new ones fill the same volume and the worst cell gets better. Inputs: ids of the old cells, the new cells (re-oriented here when negative), their region. Returns: true when done. Side effects: On success replaces the cells; otherwise none. Notes: Refused when the volumes differ by more than 1e-9 relative, the worst q does not rise, or a new cell exists already.

### `LocalPatch::one_region(&self, ids: &[u32]) -> bool`
- **Summary:** Whether the cells all have one region; returns bool; side effects: none.

### `LocalPatch::flip32(&mut self, u: u32, v: u32) -> bool`
- **Summary:** Flip 3-2: the three cells round the edge u-v (one region) become two on the ring's triangle; returns true when done; side effects: edits the patch on success.

### `LocalPatch::flip44(&mut self, u: u32, v: u32) -> bool`
- **Summary:** Flip 4-4: the four cells round the edge u-v (one region) become four round one of the two diagonals of their ring; returns true when done; side effects: edits the patch on success.

### `LocalPatch::remove_edge(&mut self, u: u32, v: u32, max_ring: usize) -> bool`
- **Summary:** Purpose: Remove the edge u-v when 5 to max_ring cells of one region surround it: the cells are replaced by the cells on the best triangulation of their ring (each ring triangle joined to u and to v), 2 (n - 2) cells for n. Inputs: the edge, the largest ring taken (at most 7: 42 triangulations). Returns: true when done. Side effects: On success replaces the cells; otherwise none. Notes: A triangulation is skipped when one of its diagonals is an edge already or a new cell is not positive; the one with the best worst cell is taken, and only when that beats the worst cell before (swap). No node is added, moved or removed; the edge must be interior to its region (a closed ring). Rings of 3 and 4 are flip32 and flip44.

### `LocalPatch::flip23(&mut self, a: u32, b: u32, c: u32) -> bool`
- **Summary:** Flip 2-3: the two cells on the face a-b-c (one region) become three round the edge joining their apexes; returns true when done; side effects: edits the patch on success.

### `LocalPatch::arrays(&self) -> (Vec<[f64; 3]>, Vec<[u32; 4]>, Vec<i64>)`
- **Summary:** Positions, live cells in id order and their regions; returns (Vec<[f64; 3]>, Vec<[u32; 4]>, Vec<i64>); side effects: none.

## `src/geometry/tet_local/refsurf.rs`

### `struct RefTri`
- **Summary:** One reference triangle: corners (input positions, oriented out of the non-matrix cell / out of the mesh), corner normals, whether each corner normal may bend the patch, its own unit normal, free-face flag and input node numbers; carries no behaviour.

### `bary(c: &[f64; 3], t: &[[f64; 3]; 3]) -> [f64; 3]`
- **Summary:** Barycentric coordinates of a point of the triangle's plane (clamped to the triangle and renormalised); returns [f64; 3]; side effects: none.

### `RefTri::lift(&self, b: &[f64; 3]) -> [f64; 3]`
- **Summary:** Purpose: Point of the smooth patch over this triangle at barycentric coordinates b (cubic PN triangle). Inputs: barycentric coordinates (sum 1). Returns: the point; a corner maps to itself, an edge's curve depends on that edge's two ends only (so neighbours agree along it). Side effects: None. Notes: The tangent control point at corner i towards j is (2 Pi + Pj - w Ni) / 3 with w = (Pj - Pi) . Ni; it stays on the chord when corner i is not smooth (a crease or a corner of the surface) or |w| > 0.5 |Pj - Pi| (normal more than 30 deg off).

### `struct RefSurface`
- **Summary:** Reference triangles with their boxes, for projections onto the smooth surface and distance queries; carries no behaviour.

### `tri_box(t: &[[f64; 3]; 3]) -> ([f64; 3], [f64; 3])`
- **Summary:** Box of three points; returns (lo, hi); side effects: none.

### `RefSurface::new(tris: Vec<RefTri>) -> Self`
- **Summary:** Wrap triangles and compute their boxes; returns RefSurface; side effects: none.

### `RefSurface::len(&self) -> usize`
- **Summary:** Number of reference triangles; returns usize; side effects: none.

### `RefSurface::is_empty(&self) -> bool`
- **Summary:** Whether there is no reference triangle; returns bool; side effects: none.

### `RefSurface::build(x: &[[f64; 3]], t: &[[u32; 4]], reg: &[i64], matrix: i64, feature_deg: f64, cap: f64, cap_free: f64) -> (RefSurface, Vec<bool>)`
- **Summary:** Purpose: Build the reference surface of a mesh: faces between a matrix cell and a cell of another region (oriented into the matrix), faces between two non-matrix regions (seams, v3: oriented out of the region with the smaller label, no into-matrix normal) and faces of one cell only (oriented out of the mesh), with area-weighted corner normals per kind (matrix interface, free face, seam). Inputs: positions, cells, region per cell, the matrix label, the feature angle (deg), the largest distance of the smooth patch from a flat triangle (interface, free face). Returns: (surface, per node: on a free face). Side effects: None. Deterministic (faces in sorted order). Notes: A corner is smooth when every reference triangle of its kind at that node is within the feature angle of the node's normal. A seam does not bend the normals of a wall it meets (separate corner normals per kind).

### `RefSurface::subset(&self, lo: &[f64; 3], hi: &[f64; 3]) -> RefSurface`
- **Summary:** The triangles whose box meets the box [lo, hi]; returns RefSurface; side effects: none.

### `RefSurface::project(&self, p: &[f64; 3], free: bool, hint: Option<&[f64; 3]>) -> Option<([f64; 3], f64, f64)>`
- **Summary:** Purpose: Put a point on the smooth reference surface: the nearest reference triangle of the wanted kind (free or interface) whose normal is not turned away from `hint`, then the smooth patch at the nearest point's barycentric coordinates. Inputs: the point, the kind, an optional unit normal (triangles with fnorm . hint < -0.2 are skipped: the far side of a film or fold). Returns: Some((point on the surface, its distance to p, distance of p to the flat triangle)), None without a candidate. Side effects: None. The first triangle wins a tie.

### `RefSurface::node_gaps(&self, n_nodes: usize, reach: f64) -> Vec<f64>`
- **Summary:** Purpose: Thickness of the matrix at every reference node: its distance to the nearest reference triangle that faces it across the matrix. Inputs: number of nodes, how far to look. Returns: per node the thickness (inf when no facing triangle within `reach`, or the node is not on the surface). Side effects: None. Deterministic (parallel over nodes, each independent). Notes: A triangle b faces node a when their into-matrix normals oppose (dot < -0.5) and b lies ahead of a along a's into-matrix normal.

### `RefSurface::nodes_in(&self, free: bool, lo: &[f64; 3], hi: &[f64; 3]) -> Vec<[f64; 3]>`
- **Summary:** Input positions of the reference nodes of one kind inside the box [lo, hi], each once (by node number, ascending); returns Vec<[f64; 3]>; side effects: none.
