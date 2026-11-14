# Tetrahedral Mesh Repair

The `tet-repair` subcommand repairs the cells of a tetrahedral mesh that a solver
cannot take — inverted cells and cells over an aspect-ratio limit — by optional edge
splits, flips, optional edge collapses and node moves, without changing which material any part of the mesh
belongs to. It
is simHelper's `meshing/tet_repair.flip_repair` (its closure repairs) as native
code: on a closure mesh of 1,152,074 cells it takes 0.24 s for a repair that takes
minutes in Python, most of which went on building per-node sets and evaluating
one cell's quality at a time.

## Quality

The aspect ratio is YAFEQ's (`MESH_verification`): circumradius over three times
the inradius, 1 for a regular tetrahedron, the circumradius from
`|u|²(v×w) + |v|²(w×u) + |w|²(u×v)| / 12|V|` with `u, v, w` the edges to the fourth
corner. A cell with `|V| <= 1e-30` has an infinite ratio; a cell is *bad* when its
volume is not positive or its ratio is over `limit`.

## Score, thresholds and region

A cell's *score* (`cell_score`) is its aspect ratio unless one of two optional
thresholds is broken: with `min_dihedral` (degrees) the score is at least
`limit * min_dihedral / d` for a cell whose smallest dihedral angle is `d`, and with
`min_height` at least `limit * min_height / h` for a cell whose smallest height (three
times its volume over its largest face, the length an explicit solver's stable time step
scales with) is `h`. So a flat cell of a fine ratio, or a thin one, is bad as well, and
one number still orders the cells, decides which are bad and measures their excess.
Without either threshold the score is the aspect ratio and every step below is the one
it was (the same flips and moves to the bit; `tet-repair-v1` and `-v2` agree, `-v3`
without `collapse` is `-v2`, and `-v4` without `split` is `-v3`).

Everything below that says "ratio" means the score.

With `region` (cell indices) only those cells, grown by `rings` rings of node neighbours
(default 1), may change: no flip replaces a cell outside, and no node moves -- in the
move or the joint pass -- that has a cell outside round it. The cells a flip makes inside
the region are inside it.

With `no_worse` a node move is taken only when the worst score round the node does not
rise. The move's objective is the total excess (so one cell that cannot improve does not
block the rest), which can trade one cell for another; `no_worse` forbids the trade.

## Edge splits (`split`)

With `split`, before padding is decided and before any flip, the region's long edges are
split at their middle. `size` gives the edge length wanted at each input node (inf or 0:
never split there); an edge wants the smaller of its two nodes' sizes and is split when it
is over `split_ratio` (default 1.5) times that and is the longest edge of one of its cells
(longest-edge bisection: an edge that may not be split never drives splits of the edges
round it, so the sweeps end). Longest relative to its size first, sweep after sweep until
no such edge is left. The new node is unfixed, its size the mean of the edge's two; every
cell holding the edge is cut in two, each half keeping its density and sign. A middle node
of an edge on a wall or the outer surface lies on that surface, so faces between densities
and the outer surface keep their shape and every density keeps its volume. Never an edge
whose cells are not all in the region, whose two nodes are fixed, which lies in a face of the
bounding box (a new node there would miss the boundary node sets) or with a node on a layer.
The added nodes come after the given ones in `points`; the new cells are watched like the
cells flips make. Use: refine a thin layer (a squeezed film between two bodies) so its cells
stay round enough as it thins, which flips, collapses and moves alone cannot do.

## The rule

1. **Padding.** With `padding` given, a bad cell of no volume (`|V| <= 1e-9 L³`, `L`
   its longest edge) with a face on a padding cell and every corner on a padding cell
   is given to the padding. A flat cell with a corner inside the body stays: given
   away, it would leave a slit of no thickness in the body's outer surface, down to
   that corner.
2. **Flips**, worst watched cell first, in sweeps (at most `sweeps`): 2-3 through a
   face shared with one cell of the same density, 3-2 round an edge of three cells,
   4-4 round an edge of four (both diagonals tried). A flip is taken when every new
   cell is positive, the replaced cells' signed volume is kept (to `1e-9` relative),
   and the worst new ratio is below the worst old one; the lowest worst new ratio
   wins. Never between densities, never removing a face whose nodes are all fixed,
   an edge whose two nodes are fixed, or a face of the edge with a ring node that is
   all fixed.
3. **Moves.** A watched cell still bad moves one of its nodes to where the cells
   round it are all positive and their total excess over `limit` is least —
   Nelder-Mead from the node and from the mean of its neighbours, twice each
   (`xatol`/`fatol` `1e-6`, then `1e-7`) — if that is less than now. A free node (one
   density round it) moves anywhere; with `wall_tol > 0` a node between two
   densities moves only within `wall_tol` of the faces between them, and a fixed
   node on `layer` faces within `wall_tol` of those. Nodes on the bounding box stay.
4. **Edge collapses** (with `collapse`, after the flips), worst watched cell first, in
   sweeps: every edge of a cell still bad, both ways -- node `r` removed, node `k` kept
   where it is. The cells holding the edge go and every other cell round `r` keeps its
   density with `r` replaced by `k`. A node inside one density goes onto any neighbour:
   its star is re-made as a cone from `k`, so every density's volume is kept (checked to
   `1e-9` relative). A node on a wall between two densities or on the outer surface (a
   face held by one cell) goes only along that one kind of surface, onto a node of a
   surface face round it, and only when it lies within `collapse_tol` of the surface
   left (`collapse_tol` 0, the default, keeps every surface node). Never a fixed node, a
   node on the bounding box or on `layer`, or one with a cell outside the region round
   it. Taken when every new cell is positive, the link condition holds (the nodes next
   to both `r` and `k` are the nodes of the cells holding the edge), no face would be
   held by three cells nor a cell repeated round `k`, and the worst score round `r`
   drops; the lowest worst new score wins. The removed node stays in `points`, unused.
5. Flips, collapses and moves alternate until none helps, at most four times.
6. **Joint pass.** Cells still inverted, grouped by shared nodes, move all their
   movable nodes at once (a node between two densities along its wall, a layer node
   along its layer, a layer node on a wall along both, within `joint_tol`): a random
   search of 20,000 draws from a ChaCha8 generator seeded with `seed`, its step
   shrinking from 0.4 of the group's mean edge, then Nelder-Mead; taken when no cell
   round them is inverted and the score improves. Then flips, collapses and moves again.

Nelder-Mead is scipy's, non-adaptive (reflection 1, expansion 2, contraction and
shrink 0.5; the initial simplex steps each coordinate by 5 %, a zero one by
0.00025). On the closure mesh above every flip and every Nelder-Mead move is the
one simHelper's Python repair takes, to the reported four places.

## What differs from simHelper's Python

Two things, both choices among equally valid repairs, never a weaker result:

- **Order among ties.** Watched cells are visited worst first; cells of equal
  ratio (all inverted cells tie at infinity) go in index order here and in Python
  set order there.
- **The joint pass's draws** come from a seeded ChaCha8 generator here and from
  numpy's there, so its random search lands elsewhere. On the closure mesh the two
  nodes it moved ended 0.06 and 0.37 µm from Python's, both with no cell inverted
  and none over the limit.

A run is deterministic for a given seed and independent of the worker count.

## Parallelism

The repair itself is sequential — each flip or move changes what the next one
sees, and the bad cells are a handful — so its cost is in the native arithmetic,
not in threads. The full-mesh passes (the first quality of every cell, the search
for inverted cells, the final counts) run on rayon in the run's own pool
(`cpu_max`). There is no GPU path: the work that remains after the native rewrite
is a few thousand local evaluations, below what a dispatch costs.

## Inputs and outputs

See [`examples/tet-repair.md`](../examples/tet-repair.md) for a run and
[`reference/pipeline-tet-repair.md`](../reference/pipeline-tet-repair.md) for the
functions. Arrays travel as `.npy` files: `points` `(n, 3)` f64; `tets` `(m, 4)`,
`density` `(m)`, `fixed` `(n)` (0/1) non-negative integers; optional `layer`
`(k, 3)`. The outputs are `points.npy`, `tets.npy` (int64, the live cells in
order: the input's survivors, then the cells splits and flips made; `points.npy` has the
nodes splits added after the given ones), `density.npy` (int64)
and `report.json` (`method_version` `tet-repair-v4`, the build identity, the
parameters, counts, the repair report — cells bad before, cells given to the
padding, each edge split, each flip, each edge collapsed, each node moved, cells inverted and over the limit after, the
worst ratio after, the padding not counted — and wall times).

## Smooth mode (`mode: smooth`)

`mode: smooth` runs a different repair: the smooth-first local repair of
`geometry::tet_smooth`, the production port of the Cohesive-Layer-Simulation prototype
`code/mesh/remesh_lab` (2026-11-07/08). Its aim is to change as few cells as possible: nodes
move first, topology changes only where moving cannot help, and no node is added.

1. **Patches.** Bad cells (and the `region`; `region_only` uses the region alone) are grouped into
   clusters by shared nodes, each grown by `rings` node rings; clusters whose grown patches share a
   cell are merged. Nodes with a cell outside their patch are frozen.
2. **Feature surfaces** come from per-cell *domains* (`domain`, default `density`): a face between two
   domains or with one owner (unless all its nodes are fixed) is a feature face, labelled by the
   sorted domain pair. A node on one surface slides on it; on two or more, or fixed, it is held,
   except interior nodes of feature lines (edges shared by faces of two or more surfaces), which
   slide along their original polyline. A sliding node with a facet more than 15° off its principal
   normal is a crease and held.
3. **Per patch:** optional coarsening (`coarsen_beta > 0`, the Merge cleanup: short edges collapse
   towards the surrounding size, shortest first, kept when nothing round them gets worse than
   max(1.2, min(2, the worst before)) and no new edge exceeds `coarsen_gamma` times the target); then
   all movable nodes are smoothed together (L-BFGS on an analytic mean-ratio + height energy,
   untangling first when a cell is inverted; sliding nodes capped at 20 nm from their original
   position and projected back onto the original surface); then exact-criteria smoothing round the
   cells still bad; then at most four cycles of: for every bad cell, worst first, the cheapest local
   operation (interior collapse, 2-3 / 3-2 / 4-4 flip, edge removal, with `surface_collapse` also
   surface collapses and surface edge swaps within `surface_tol`) whose neighbourhood's sorted scores
   improve lexicographically after a short local smooth; whole-patch smoothing; and the exact polish
   (Nelder-Mead per node on a p-norm of its star's scores, feature facets within `surface_tol` of the
   original surface both ways, 50 nm cap).
4. **Afterwards:** every domain's volume is restored by one bounded normal offset per feature surface
   (at most `surface_tol` in total), and when at most 2000 cells are still bad they are polished once
   or twice more.

The score and the thresholds are the ones above (aspect-ratio `limit`, `min_dihedral`, `min_height`).
On the same inputs it reproduces the prototype's counts (the Cohesive-Layer tilted 5 % hand-over:
2274 → 0 bad, 182 cells replaced, 3521 nodes moved; 32 s against 463 s in Python); after the
operation phase begins, ties and the polish's random starts (ChaCha8 here, numpy there) can send the
two down different paths. Closest points on the original surfaces are exact (the `closest` BVH),
where the prototype searched the 16 nearest triangle centroids.

It cannot fix every cell: a squeezed film's cells that are too flat stay bad, because no node is
added. Callers run the flip repair (`mode: flip`) on what it leaves (Cohesive-Layer
`code/mesh/local_iqd.py --engine smooth`). Outputs, besides `points.npy`, `tets.npy`, `density.npy`
and `report.json` (`method_version` `tet-repair-smooth-v1`): `domain.npy`, `kept_rows.npy` (input
rows kept, in order; they come first in `tets.npy`), `removed_rows.npy`, `node_moved.npy`, and
`new_patch.npy` / `removed_patch.npy` (the patch of every new cell and every removed row: a new
cell comes from its patch's removed rows). Large patches print their phases to stderr.

## Local mode (`mode: local`)

`mode: local` is the local repair of `geometry::tet_local` (method version `tet-repair-local-v3`),
the production port of the `--no-merge --auto` path of the Cohesive-Layer-Simulation prototype
`code/mesh/seam_local_cut.py` (2026-11-10), extended in v2 (2026-11-12) so that the repair keeps
the geometry of the material interfaces and of the free faces, and in v3 (2026-11-13) so that it also
repairs meshes with seams between two non-matrix regions, acts only near the bad cells and adds edge
removal (see "Version 3" below). No remesher and no global
optimisation: only the cells near bad cells are touched, by three local operations (collapse an
edge, flip, move a node) and, as a last resort, an edge bisection. It may add nodes, so it also
repairs what `mode: smooth` leaves in a squeezed film.

**Quality.** One number `q` per cell (`quality_q`): `1 / AR` (the aspect ratio above), lowered to
`q_limit * dihedral / min_dihedral` and `q_limit * height / height_target` when those are smaller
(`q_limit = 1 / limit`), so `q < q_limit` exactly when a threshold is broken. A cell over the hard
ceiling (`ar_ceiling`, default `2 * limit`) has `q = 0.01 / AR`: it is below every other cell, so
an operation never accepts such a cell in exchange for a better dihedral or height. An inverted or
flat cell has `q = V / L³ < 0` (`L` its longest edge), which says how far from untangled it is.
The AR, dihedral and height are those of `tet_smooth::quality::exact` and of the prototype's
`remesh_lab/quality.py` (`tests/tet_local_tests.rs::q_agrees_with_the_exact_criteria`). A cell is
*bad* when `AR > limit`, its volume is not positive, or it is under `min_dihedral` / its height
target (`bad_at`). The height target is `min_height`, except for a *matrix* cell in a thin film
(next paragraphs).

**Reference surface** (`refsurf::RefSurface`). It is built once from the input mesh and never from
an intermediate state, so repeated rounds cannot drift. Its triangles are the faces between a
matrix cell (`matrix_density`) and a cell of another region, oriented into the matrix, and the
faces of one cell only (free faces), oriented out of the mesh. Since v3 the faces between two
non-matrix regions (seams) are reference triangles too, oriented out of the region with the smaller
label; they have a zero into-matrix normal, so they take no part in the film thickness. Each triangle
carries the area-weighted corner normals of its kind; there are three kinds (matrix interface, free
face, seam), so a seam that meets a wall does not bend the wall's normals. `RefTri::lift` evaluates a cubic PN triangle through the three input nodes: a
corner maps to itself, an edge's curve depends on its two ends only (so neighbouring triangles
agree along it), and a corner that is not smooth — some triangle of its kind at that node is more
than `feature_angle` (default 30°) from the node normal — or a normal more than 30° off the edge
keeps the chord. The patch may leave the flat triangle by at most `curve_max` (default the surface
tolerance; free faces use `max(curve_max, boundary_tol)`). `RefSurface::project(p, free, hint)` is
the nearest reference triangle of the wanted kind (interface or free) whose normal is not turned
away from the hint (`dot >= -0.2`, so the far side of a thin film or a fold is skipped), then the
lifted point.

**Surface nodes.** A *wall* node is a node on a face between two regions or on a free face. It
only sits on the reference surface: a smoothing move projects the candidate onto it, and a node
added by splitting a surface edge is projected onto it (the split is refused if a new cell would
not be positive). A wall node is *fixed* when its surface triangles are not a manifold fan
(`tag_walls`, `LocalPatch::fan`). A node on more than one kind of surface (a triple line) is a *line*
node (`LocalPatch::line`, v3): `smooth` never moves it, but it may be collapsed along an edge that
lies in every surface it is on. A node inside a seam only (faces between the same two non-matrix
regions) is a movable wall node that slides on the seam; v2 fixed it. `LocalPatch::fan` orients seam
triangles like the reference surface, and its manifold rule accepts, besides an edge with two
triangles of one kind, an edge between two line nodes that has one triangle of each of three or more
kinds (an edge of the line). With `seams: hold` the seam nodes and the line nodes are fixed, as in v2.

**Geometry check** (`geom_ok`), run on every move or collapse of a surface node, with the old and
the new surface triangles round the node:

- *forward:* the probes (centre, edge midpoints, three inner points) of the new triangles are
  within `max(tol, the old triangles' worst)` of the reference surface;
- *reverse:* every reference node inside the triangles' box is within `max(tol, its distance to
  the old triangles)` of the new ones.

Both are "no worse than before, or within `tol`", so repeated changes do not add up; the reverse
test keeps a bump of a rough surface (its apex is a reference node). `tol` is `local_surface_tol`
(default 0.0002) for interfaces and `boundary_tol` (default `local_surface_tol`) for free faces.

**Held nodes** never move and are never removed: the nodes of `fixed` and, with `boundary: hold`
(the default), the nodes of every face that belongs to one cell only (the outer surface and pore
surfaces). With `boundary: slide` the free-face nodes that are not in `fixed` are not held: they
slide, collapse and split on the free reference surface with the same checks (`LocalPatch::bnd`,
`closed`, `is_free`; the outside is the region label `VOID`). Faces that only look free inside a
patch (the patch border) are told from true free faces by `PatchSurface`.

**Thin films.** `RefSurface::node_gaps` gives the matrix thickness at every reference node: the
distance to the nearest reference triangle that faces it across the matrix, looked up within
`4 x min_height`. The height wanted of a *matrix* cell is `min(min_height, 0.7 x the smallest
thickness at its nodes)` (`HEIGHT_SHARE`, `LocalPatch::height_target`): a cell between two walls
cannot be higher than their distance. A cell below `min_height` only for that reason is counted in
`MeshSummary.thin_film`, not in `bad`. The short-edge threshold uses `beta x min(h0, 3 x thickness)`
(`local_size`, `FILM_SIZE`), so a film is not refined to its thickness.

**Rounds** (`repair_local`, at most `max_rounds`):

1. The bad cells that have a node not held are counted; those farther than half a `radius` from
   every earlier patch centre are *eligible*. A patch centre counts as earlier only if that patch
   removed no bad cell (its bad cells out are not fewer than in) or failed; a patch that did remove
   bad cells may be seeded again from the same place (`retry`, default `true`; with `retry: false` every
   patch centre counts, as in v2: a cell that was interior to a patch once and is still bad is not
   tried from the same place again).
2. Seeds are taken greedily, the eligible cell with the most eligible cells within `radius` first
   (ties: lower cell index). A seed's *patch* is every cell with a node within `radius` of the
   seed's centroid; a seed whose patch shares a cell with a patch already taken this round is
   skipped, as is one already within `radius` of a taken seed. At most `max_patches` per round.
3. The patches of a round are independent — a patch's nodes that also belong to a cell outside it
   are fixed, with the held nodes — and run in parallel (rayon, in the run's `cpu_max` pool).
4. The patches are put back in the order they were chosen: input nodes keep their rows (a node
   that a collapse removed stays in `points`, unused), new nodes are appended, the untouched cells
   keep their order and each patch's cells follow.

The next round is centred on what is left, so the cells a patch border cut through become interior.
It ends when no eligible cell is left, after `max_rounds`, or when `total_seconds` have passed
(checked between rounds).

**One patch** (`clean_patch`). It receives a `PatchSurface`: the reference triangles near the
patch, a free-node flag per node, the `closed` faces and the thickness per node. The size
reference `h0` is the median edge length of the patch's matrix cells. Then up to 30 passes of:

1. *Short edges:* every edge under `0.3 x local_size` (`0.3 h0` outside a thin film) with both ends
   in scope (see "Scope" below), shortest first, is collapsed if allowed — the freer node (not on a surface, not fixed) goes — when no
   surviving cell ends below `min(0.9 x the worst surviving cell before, 1.05 q_limit)`.
2. *Worst cells by collapse:* for every cell with `q < 1.05 q_limit`, worst first, its edges
   shortest first, either way round, the first collapse after which the star's worst cell is
   better than before (`try_collapse`).
3. *Worst cells by flips:* 3-2 round each edge, then 2-3 through each face, then 4-4 round each
   edge, then (v3) edge removal for rings of 5 to `edge_ring` cells (`LocalPatch::remove_edge`),
   inside one density, taken when the worst cell gets better and the volume is the same.
4. *Node moves:* every free node whose star's worst `q` is under `1.65 q_limit` tries the mean of
   its neighbours (full, half, quarter step) and keeps the best position that raises the star's
   worst `q` by 2 %; while that worst `q` is under `1.05 q_limit` a pattern search follows (26
   directions, steps 0.3 / 0.15 / 0.07 / 0.03 of the mean neighbour distance, up to three moves a
   step, 1 % gain each). Only nodes in scope move; a fixed node and a line node never do. A wall node is projected onto the reference surface and moves only when
   `geom_ok` accepts its new surface triangles.

A collapse `u -> v` (`LocalPatch::collapse`) is refused when `u` is fixed, when `u` is a wall
node and `v` is not, when the edge does not run in every density interface `u` is on, when the
link condition fails, when a moved cell would not be positive or would duplicate a cell, when a
face would get a third cell, when a face between two regions would not have all its nodes on the wall, when (v3) a face between
two non-matrix regions would be left at `v` where `u` was not on that seam already (`upairs`: so a
film is never closed by a collapse), or, for a wall node `u`, when the surface triangles at `v` are
not a manifold fan or fail `geom_ok`. A line node `u` is collapsed only along an edge that lies in
every surface it is on (the existing rule that the edge runs in every density interface `u` is on). A
refused collapse leaves the patch exactly as it was.

A pass *counts* when it collapsed an edge or reached a better state. After a pass that did not
count, the *rescue bisection* splits the longest edge of every cell still below a threshold (any
criterion, not only AR) once, if it is longer than `hmax x h0` (`0.6 h0`) and not between two fixed
nodes, up to `rescue_rounds` (default 6; 0: the repair never adds a node) times per patch; a node added that way is never collapsed again (`LocalPatch::keep`)
and on a surface it is put on the reference surface. The loop ends when a pass did not count and
nothing is left to bisect, after 30 passes, after `patch_seconds`, or when the patch has grown
past `max_growth` times its cells (`CleanInfo.stopped_by_growth`; it is no longer an error). The
patch is a valid mesh after every pass; the *best* state seen is returned — fewest cells over the
hard ceiling first (`hard_count`), then fewest over a threshold, then lowest AR max — and added
nodes no cell uses are dropped (`drop_unused`), so a refinement that did not pay off leaves no trace.

**Edge removal** (`LocalPatch::remove_edge`, v3). An interior edge of one region with a closed ring of
5 to `edge_ring` (at most 7) cells is removed: its cells are replaced by 2 (n - 2) cells made of the
best triangulation of the ring, each ring triangle joined to both ends of the edge (n = 5, 6, 7: 5, 14,
42 triangulations). A triangulation is skipped when one of its diagonals is an edge already or a new
cell is not positive; the one with the best worst cell is taken, and only when that is better than
the worst cell before. No node is added, moved or removed. `edge_ring: 4` turns it off (rings of 3 and
4 are the 3-2 and 4-4 flips).

**Scope** (`active_rings`, v3). `active_nodes` flags the nodes of the cells with `q < qbad` and the
nodes within `active_rings` further rings of cells (default 1). Short-edge collapses (both ends
flagged) and node moves (flagged nodes, and nodes added since) stay within that scope, so the good
cells elsewhere in the patch are left as they are. A value of 1000 or more in the YAML means the
whole patch, as in v2 (`CleanParams.rings = usize::MAX`).

**Checks and report.** After the last round the whole mesh is measured again: bad, inverted and
over-ceiling cells, AR max, dihedral min, height min, and the new `thin_film`, `over_limit` and
`dihedral_under` counts of `MeshSummary`; faces in more than two cells, boundary faces against the
input's, signed volume per density before and after, cells replaced and new (a cell is *old* when
the same four nodes at the same places form an input cell). The subcommand writes the mesh and the
report and then fails if a face has more than two cells or, with `boundary: hold` only, the
boundary face count changed. With `boundary: slide` the boundary face count may change and is only
reported.

**Determinism.** Every choice is by index order — sorted node and cell lists, never a hash
iteration — and the patches of a round do not see each other, so the result is the same on any
worker count. Only a time cap (`patch_seconds`, `total_seconds`) can make two runs differ.

**Keys.** Shared: `limit`, `min_dihedral`, `min_height`, `fixed`, `cpu_max`. Local only: `radius`,
`ar_ceiling`, `max_rounds`, `max_patches`, `patch_seconds`, `total_seconds`, `max_growth`,
`matrix_density`, the v2 keys `local_surface_tol` (0.0002), `boundary_tol` (default
`local_surface_tol`), `curve_max` (default `local_surface_tol`), `feature_angle` (30) and
`boundary` (`hold`, the default, or `slide`), and the v3 keys `active_rings` (1; 1000 or more: the
whole patch), `rescue_rounds` (6; 0: no node is ever added), `edge_ring` (7; 4: no edge removal),
`seams` (`move`, the default, or `hold`) and `retry` (`true`; `false`: the v2 rule). The older shared key `surface_tol` is **not read** by
local mode any more (it still belongs to smooth mode).

**Measured (v2).** The two real cases of the Cohesive-Layer chain (2026-11-12; `boundary: slide`,
`local_surface_tol` 0.0002, `boundary_tol` 0.002, limit 5, `min_dihedral` 10, `min_height` 0.02,
`radius` 0.5, 6 workers):

| Case | Cells | Bad before | Bad after | Inverted | Over AR 10 | AR max | Thin-film cells | Wall time |
|---|---|---|---|---|---|---|---|---|
| straight layout | 455,935 | 602 | 28 | 0 | 0 | 9.71 | 150 | 50 s |
| tilted layout | 470,008 | 1,986 | 31 | 0 | 0 | 8.25 | — | 41 s |

Interface nodes stay within 0.2 nm and face probes within 0.5 nm of the input surface, the SiC
volume changes by 1e-6 relative, and two runs give identical results. The v1 table below (other
input meshes) reached zero bad cells; v2 keeps the surface geometry within the tolerances above.

**Version 3** (2026-11-13). v3 repairs free surfaces, matrix films and seams between two non-matrix
regions in one pass, and touches fewer cells. Changes against v2: seams are reference surface and
their nodes move on it; a triple-line node is a line node that is collapsed along the line and never
moved; a collapse cannot close a film; the clean-up acts only within `active_rings` of the bad cells;
edge removal for rings of 5 to 7 cells; a patch that removed bad cells may be seeded again. It is not
ported to the YAFEQ / simHelper ports. A line node is collapsed only when the line stays within the
interface tolerance, so curved lines are rarely coarsened. Measured 2026-11-13 on Cohesive-Layer
inputs (6 workers; limit 5, `min_dihedral` 10, `min_height` 0.02 for the first two rows):

| Input | Cells | Version | Bad before | Bad after | AR max | Cells replaced | Nodes added | Wall time | Film change max |
|---|---|---|---|---|---|---|---|---|---|
| tilted 10.00 % restart | 477,096 | v2 | 1,593 | 84 | 9.21 | 41,648 | +245 | 66 s | 0.18 nm |
| tilted 10.00 % restart | 477,096 | v3 (defaults) | 1,593 | 7 | 6.08 | 27,297 | +74 | 32 s | 0.11 nm |
| straight 5.98 %, fold guard (`fold_angle` 30, `fold_tol` 0.01) | 455,935 | v2 | 635 | 28 | 9.71 | 31,628 | +430 | 71 s | 0.35 nm |
| straight 5.98 %, fold guard | 455,935 | v3 (defaults) | 635 | 39 | 9.71 | 17,354 | +140 | 28 s | 0.36 nm |
| mesh with new seams (a particle Merge), `min_height` 0.005 | 461,898 | v2 | 47 | 13 | 6.66 | | | | |
| mesh with new seams, `min_height` 0.005 | 461,898 | v3 | 47 | 4 | 5.40 | | | | |

No inverted cell and no cell over AR 10 in any of them; interfaces and the pore wall stay within the
same tolerances as v2. With `active_rings: 1000` (the whole patch) v3 leaves 8 bad cells on the
tilted input and 39 on the straight one and replaces 38,891 and 31,680 cells: the same quality with
more cells touched, hence the default 1.

**Against the prototype and v1.** The numbers below are v1 (`tet-repair-local-v1`, walls only,
other input meshes than the v2 table; limit 5, dihedral 10°, height 0.02 µm, radius 0.5 µm,
6 workers; Python on 6 processes):

| Case | Cells | Bad before | Rounds | Bad after | AR max | Dihedral min | Height min | Al volume | Wall time | Python |
|---|---|---|---|---|---|---|---|---|---|---|
| tilted 5 % (v1) | 477,302 | 2,274 | 5 | 0 | 4.969 | 10.11° | 20.12 nm | +0.047 µm³ | 1.4 s | 6 rounds, +0.046 µm³, 438 s |
| straight 5 % (v1) | 463,377 | 4,617 | 6 | 0 | 4.987 | 10.30° | 20.12 nm | +0.087 µm³ | 2.1 s | 6 rounds, +0.089 µm³, 790 s |

No cell over AR 10, none inverted, no face in more than two cells, boundary faces unchanged, every
held node where it was. The result is not cell for cell the prototype's, for these reasons:

- *Order.* The prototype walks Python sets and dicts (hash and insertion order) and sorts seeds
  with an unstable sort; here every order is by index. Same rules, different ties.
- *Refused collapses leave no trace.* The prototype undoes a refused collapse by re-adding the
  star under new ids, so the worst-first list of that pass loses every cell that was in the star
  of a refused collapse and they wait for the next pass. Here ids survive a refusal, so each pass
  tries every listed cell (1,204 collapses against 1,050 on the tilted case).
- *Limits scale.* `qbad`, `qfloor` and `qsmooth` are 0.21, 0.21 and 0.33 in the prototype whatever
  the limit; here they are 1.05, 1.05 and 1.65 times `1 / limit` (the same numbers at limit 5).
  The ceiling is a key (`ar_ceiling`); the prototype has `2 x limit` built in.
- *Thresholds apply one by one.* The prototype uses dihedral and height only when both are given.
- *A failed patch is not retried:* its centre counts as an earlier centre (the prototype would
  choose it again every round).
- *Regions are densities.* The prototype numbers SiC particles by connected components, which on
  a mesh without a particle array are the same sets as the densities.
- *Geometry (v2).* The prototype and v1 keep the surface by a closest-point distance to the input
  wall triangles; v2 keeps it by the two-way check against the smooth reference surface.

Not ported: the seam cut itself (`Seam`, the conform / rim / end-surface steps, `--surfaces`,
`--centres`).

Outputs: `points.npy`, `tets.npy`, `density.npy`, `is_old.npy` (1 for a cell the repair did not
touch) and `report.json` (`method_version` `tet-repair-local-v3`; `repair.rounds[]` with
`bad_before`, `bad_after`, `can_seed` and per patch its centre, cells and bad cells in and out and
the per-pass trend; `repair.before` / `after`, now with `thin_film`, `over_limit` and
`dihedral_under`; the checks; `volume_before` / `volume_after` per density; `stop`; seconds). One
progress line per round goes to stderr.

`surface_swap` (default `false`) additionally swaps a surface edge of a bad cell (`LocalPatch::surface_swap`: the cells round an interface or free-surface edge are reconnected region by region round the other diagonal) when the two new surface triangles pass the same geometry check. Measured 2026-11-12 on the two meshes above it left more bad cells (28 -> 111 and 31 -> 41, AR max 9.71 -> 8.42 and 8.25 -> 8.25), so it is off by default.

**Free-face fold guard** (`fold_angle`, off when absent or 0; added 2026-11-13). A free surface that folds under load (a notch of the pore closing) crushes the small cells at the root of the fold long before they fail the thresholds at a restart, so the repair leaves them alone and the next stage stops there. With `fold_angle` set, `RefSurface::fold_nodes` marks the ends of every free-surface edge whose two faces differ by more than that angle (notch or ridge), and a matrix cell with such a node (and no node in a thin film) must pass the thresholds tightened by `fold_factor` (default 0.6: AR <= 0.6 x limit, dihedral and height >= threshold / 0.6); `LocalPatch::strict_of` applies the same factor to q inside a patch. Free triangles whose box holds a fold node may leave the reference surface by `fold_tol` (default `boundary_tol`) instead of `boundary_tol`, so a kink of a few nm at the root (a mesh artefact, not geometry) can be flattened; interfaces keep `local_surface_tol`. The report counts in `fold_guard` the cells that are bad by the tightened thresholds only. Measured 2026-11-13 on the tilted pore8 restart at 10.00 % (fold_angle 30, fold_tol 0.01, boundary_tol 0.002): the fold where three stages had stopped went from 68 to 48 deg, its cells from AR max 4.7 / height min 21 nm to 2.7 / 36 nm; 195 guarded cells -> 2; film thickness change 0.18 nm (unchanged), pore wall at most 10.0 nm from the input (2 nm away from folds), Al volume +5e-6; no inverted cell, none over AR 10.
