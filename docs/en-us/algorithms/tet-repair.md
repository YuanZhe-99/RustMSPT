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
