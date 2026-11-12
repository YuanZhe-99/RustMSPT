## Local mode (`mode: local`)

`mode: local` is the local repair of `geometry::tet_local` (method version `tet-repair-local-v2`),
the production port of the `--no-merge --auto` path of the Cohesive-Layer-Simulation prototype
`code/mesh/seam_local_cut.py` (2026-11-10), extended in v2 (2026-11-12) so that the repair keeps
the geometry of the material interfaces and of the free faces. No remesher and no global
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
faces of one cell only (free faces), oriented out of the mesh; faces between two non-matrix
regions (an existing seam) are not part of it. Each triangle carries the area-weighted corner
normals of its kind. `RefTri::lift` evaluates a cubic PN triangle through the three input nodes: a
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
not be positive). A wall node is *fixed* when it lies on more than one kind of surface (a triple
line), on a face between two non-matrix regions (an existing seam), or when its surface triangles
are not a manifold fan (`tag_walls`, `LocalPatch::fan`).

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
   every earlier patch centre are *eligible* (a cell that was interior to a patch once and is still
   bad is not tried from the same place again).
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

1. *Short edges:* every edge under `0.3 x local_size` (`0.3 h0` outside a thin film), shortest
   first, is collapsed if allowed — the freer node (not on a surface, not fixed) goes — when no
   surviving cell ends below `min(0.9 x the worst surviving cell before, 1.05 q_limit)`.
2. *Worst cells by collapse:* for every cell with `q < 1.05 q_limit`, worst first, its edges
   shortest first, either way round, the first collapse after which the star's worst cell is
   better than before (`try_collapse`).
3. *Worst cells by flips:* 3-2 round each edge, then 2-3 through each face, then 4-4 round each
   edge, inside one density, taken when the worst cell gets better and the volume is the same.
4. *Node moves:* every free node whose star's worst `q` is under `1.65 q_limit` tries the mean of
   its neighbours (full, half, quarter step) and keeps the best position that raises the star's
   worst `q` by 2 %; while that worst `q` is under `1.05 q_limit` a pattern search follows (26
   directions, steps 0.3 / 0.15 / 0.07 / 0.03 of the mean neighbour distance, up to three moves a
   step, 1 % gain each). A wall node is projected onto the reference surface and moves only when
   `geom_ok` accepts its new surface triangles.

A collapse `u -> v` (`LocalPatch::collapse`) is refused when `u` is fixed, when `u` is a wall
node and `v` is not, when the edge does not run in every density interface `u` is on, when the
link condition fails, when a moved cell would not be positive or would duplicate a cell, when a
face would get a third cell, when a face between two regions would not be a surface facet (one
side matrix or free, all nodes wall nodes), or, for a wall node `u`, when the surface triangles at
`v` are not a manifold fan or fail `geom_ok`. A refused collapse leaves the patch exactly as it was.

A pass *counts* when it collapsed an edge or reached a better state. After a pass that did not
count, the *rescue bisection* splits the longest edge of every cell still below a threshold (any
criterion, not only AR) once, if it is longer than `hmax x h0` (`0.6 h0`) and not between two fixed
nodes, up to 6 times per patch; a node added that way is never collapsed again (`LocalPatch::keep`)
and on a surface it is put on the reference surface. The loop ends when a pass did not count and
nothing is left to bisect, after 30 passes, after `patch_seconds`, or when the patch has grown
past `max_growth` times its cells (`CleanInfo.stopped_by_growth`; it is no longer an error). The
patch is a valid mesh after every pass; the *best* state seen is returned — fewest cells over the
hard ceiling first (`hard_count`), then fewest over a threshold, then lowest AR max — and added
nodes no cell uses are dropped (`drop_unused`), so a refinement that did not pay off leaves no trace.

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
`matrix_density`, and the v2 keys `local_surface_tol` (0.0002), `boundary_tol` (default
`local_surface_tol`), `curve_max` (default `local_surface_tol`), `feature_angle` (30) and
`boundary` (`hold`, the default, or `slide`). The older shared key `surface_tol` is **not read** by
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
touch) and `report.json` (`method_version` `tet-repair-local-v2`; `repair.rounds[]` with
`bad_before`, `bad_after`, `can_seed` and per patch its centre, cells and bad cells in and out and
the per-pass trend; `repair.before` / `after`, now with `thin_film`, `over_limit` and
`dihedral_under`; the checks; `volume_before` / `volume_after` per density; `stop`; seconds). One
progress line per round goes to stderr.
