//! `SPEC_meshgen_geometry.md` §7.2–§7.4 — the local mesher for one cell, as a kernel.
//!
//! **Why this exists.** Gate G6-0 declined to build this and adopted the conforming centroid fan
//! instead. The fan is unconditionally valid, which is why the mesher is watertight everywhere,
//! but it abandons P3 by construction: it never cuts along the surface, so the material boundary
//! inside every cell it touches is off-surface by up to `h`. Phase P-3 re-opened that decision
//! with a measure that can see the damage (`[V13]`), and every cheaper route has now been tried
//! and closed with numbers — the `meets_inside` gate (fixed, and it was worth 26 % of the damage),
//! S7 curve conformity (unreachable by snapping at any cap), and driving the cap split from the
//! input's curve nodes (no gain, and it broke `[V3]`). What is left is the crease: ~75 % of the
//! remaining off-surface area lies within one element of a sharp edge of the input, and a **planar
//! cap cannot lie on a surface that creases inside the cell**. The crease has to be an edge of the
//! mesh, which means a mesher that takes the geometry as a *constraint* rather than approximating
//! it — this module.
//!
//! **The construction, and why not incremental Delaunay.** §7.4 asks for "constrained incremental
//! tetrahedralisation". What is normative there is the *properties* — determinism, constraints
//! respected, the Steiner rules — not the algorithm, and a Delaunay CDT with Steiner recovery is a
//! large amount of machinery whose failure modes are hard to bound. This kernel gets the same
//! properties from **successive convex clipping**: the cell is a tet, hence convex; clipping a
//! convex polyhedron by a plane yields two convex polyhedra; and a convex polyhedron tetrahedralises
//! by fanning from one of its own vertices with no Steiner point at all. Clip by every constraint
//! plane in a canonical order and every constraint surface comes out as a union of element faces,
//! which is exactly P3. Two patches that crease give two planes, and the crease is their
//! intersection line — an edge of the result by construction, without being special-cased.
//!
//! **What it does not do.** A patch is a bounded fragment and this clips by its whole supporting
//! plane, so a plane that only partly crosses the cell still cuts it all the way through. The extra
//! face is interior — both sides sample to the same region under §7.5 — so it costs elements and
//! never costs correctness. Bounding the cut to the fragment is what a true CDT buys and is the
//! next question this kernel makes askable, not one it answers.
//!
//! **Integration status.** The plane-clipping route through the cut-node planes (`subdivide_cell`,
//! once reachable under a `RUSTMSPT_CDT` gate handle) measured worse - a cell that clips puts an
//! edge on its boundary its unclipped neighbour lacks - and was deleted with the handle (plan
//! M-3.2). What ships is `constrained_tets_with_steiner` driven by the fragment's facets inside
//! `plc_attempt`, against boundaries whose faces SPEC §7.3's `FaceTriCache` (`facecache.rs`) has
//! already triangulated once for both owners - which is the J1 answer the clip route lacked - plus
//! the fragment-driven `subdivide_cell_by` and the facet-split fan as the declined arm.
//!
//! Determinism (R-P2, §7.4): planes are consumed in the caller's order, which is canonical by
//! construction; every vertex is interned through a `NodeKey` so a point computed twice is one
//! node; and each face's fan apex is its smallest key, so a face shared by two pieces is
//! triangulated identically from either side without negotiation (invariant J1).

use crate::meshgen::predicates::node_key;
use crate::meshgen::NodeKey;
use crate::types::Vec3;
use smallvec::SmallVec;
use std::collections::BTreeMap;

/// A convex polyhedron: vertices by node id, and faces as node-id loops wound outward.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ConvexCell {
    pub faces: Vec<Vec<u32>>,
}

/// Which side of a plane a point is on, decided once and reused, so a vertex can never be
/// classified two ways within one clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Below,
    On,
    Above,
}

/// An oriented plane through `point` with unit-ish `normal`; `Above` is the normal's side.
#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub point: Vec3,
    pub normal: Vec3,
}

impl Plane {
    // AI-FUNC-SUMMARY: The supporting plane of a triangle, or None when it is degenerate; returns Option<Plane>; side effects: none.
    pub fn of_triangle(t: [Vec3; 3]) -> Option<Plane> {
        let normal = t[1].sub(t[0]).cross(t[2].sub(t[0]));
        let length = normal.dot(normal).sqrt();
        (length > 0.0).then(|| Plane {
            point: t[0],
            normal: normal.scale(1.0 / length),
        })
    }

    // AI-FUNC-SUMMARY: Signed distance from the plane to a point; returns f64; side effects: none.
    fn distance(&self, p: Vec3) -> f64 {
        p.sub(self.point).dot(self.normal)
    }
}

thread_local! {
    /// Print-only: set while `plc_attempt` works on the cell named by `RUSTMSPT_PLC_CELL`, so the
    /// facet and hull diagnostics can be read for one cell instead of for every cell.
    pub static DIAG_CELL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Print-only: the Steiner round `constrained_tets_with_steiner` is in, and whether it is the
    /// last one, or `(-1, false)` outside it - so a census can read the refusal that stood.
    pub static DIAG_ROUND: std::cell::Cell<(i32, bool)> = const { std::cell::Cell::new((-1, false)) };
    /// Set by `facet_split_fan` when it declines only because a non-star piece's hull carving
    /// could not recover some of the piece's edges, all of them inside the cell (not edges of the
    /// cell's boundary): the caller may split those edges at their midpoints in every cap and retry
    /// (plan M-2.1). Empty otherwise.
    /// Set by `plc_attempt` for its last-resort retry only: remove tets whose four vertices are one
    /// facet's at that facet's planarity band (see `constrained_tets_detailed`).
    pub static BAND_FLAT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    pub static SPLIT_REQUEST: std::cell::RefCell<Vec<[u32; 2]>> = const { std::cell::RefCell::new(Vec::new()) };
}

// AI-FUNC-SUMMARY: Whether a print-only cdt diagnostic named by `var` is on for the current cell; returns bool; side effects: none.
fn diag_on(var: &str) -> bool {
    std::env::var_os(var).is_some() || DIAG_CELL.with(|c| c.get())
}

/// Interns points as nodes, so a point produced twice - by two clips, or by the two cells
/// sharing a face - is one node and not a coincident pair.
///
/// This is the whole conformity mechanism on the vertex side: the key is quantised
/// (`node_key`), so two cells computing the same intersection independently agree exactly,
/// which is what lets faces match without the cells talking to each other.
pub struct NodeArena {
    pub points: Vec<Vec3>,
    pub keys: Vec<NodeKey>,
    index: BTreeMap<NodeKey, u32>,
    pub quantum: f64,
}

impl NodeArena {
    // AI-FUNC-SUMMARY: Drop every node interned after the first `len`; returns nothing; side effects: shrinks points, keys and the key index.
    pub fn truncate(&mut self, len: usize) {
        for key in self.keys.drain(len.min(self.keys.len())..) {
            self.index.remove(&key);
        }
        self.points.truncate(len);
    }
    // AI-FUNC-SUMMARY: Start an arena over existing nodes, adopting their keys; returns NodeArena; side effects: none.
    pub fn new(points: Vec<Vec3>, quantum: f64) -> NodeArena {
        let keys: Vec<NodeKey> = points.iter().map(|p| node_key(*p, quantum)).collect();
        let mut index = BTreeMap::new();
        for (id, key) in keys.iter().enumerate() {
            index.entry(*key).or_insert(id as u32);
        }
        NodeArena {
            points,
            keys,
            index,
            quantum,
        }
    }

    // AI-FUNC-SUMMARY: The node id of a point, inserting it only if its key is new; returns u32; side effects: may push a node.
    pub fn intern(&mut self, p: Vec3) -> u32 {
        let key = node_key(p, self.quantum);
        if let Some(existing) = self.index.get(&key) {
            return *existing;
        }
        let id = self.points.len() as u32;
        self.points.push(p);
        self.keys.push(key);
        self.index.insert(key, id);
        id
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Split one convex cell by a plane, into the part below and the part above it.
// Inputs: the cell, the plane, the node arena, and the on-plane tolerance.
// Returns: `(below, above)`, either of which is None when the cell lies wholly on one side.
// Side effects: Interns the intersection points.
// Notes: Face by face. A face wholly on one side goes there untouched; a face the plane crosses is
//   cut into two, and the two new edges - one per side - are collected. Those edges bound the
//   **cap**, the new face lying in the plane, which is what makes the plane a face of the output
//   rather than something the elements merely straddle. The cap loop is recovered by walking the
//   collected edges end to end; a cap that does not close means the cell was not convex or the
//   predicate disagreed with itself, and the clip declines rather than emitting a broken cell.
pub fn clip(
    cell: &ConvexCell,
    plane: Plane,
    arena: &mut NodeArena,
    tol: f64,
) -> (Option<ConvexCell>, Option<ConvexCell>) {
    let side_of = |id: u32, arena: &NodeArena| -> Side {
        let d = plane.distance(arena.points[id as usize]);
        if d > tol {
            Side::Above
        } else if d < -tol {
            Side::Below
        } else {
            Side::On
        }
    };
    // Decided once per vertex, up front: a vertex classified separately per face can come out
    // Above on one and On on another, and then the two faces disagree about whether an edge
    // was cut. Every conformity bug in a clipper is some version of that.
    let mut sides: BTreeMap<u32, Side> = BTreeMap::new();
    for face in &cell.faces {
        for id in face {
            sides.entry(*id).or_insert_with(|| side_of(*id, arena));
        }
    }
    let any = |want: Side| sides.values().any(|s| *s == want);
    if !any(Side::Above) {
        return (Some(cell.clone()), None);
    }
    if !any(Side::Below) {
        return (None, Some(cell.clone()));
    }

    let mut below_faces: Vec<Vec<u32>> = Vec::new();
    let mut above_faces: Vec<Vec<u32>> = Vec::new();
    // The cut edges, as ordered pairs so the cap can be walked. Stored once; the two caps are
    // the same loop wound opposite ways.
    let mut cut_edges: Vec<(u32, u32)> = Vec::new();

    for face in &cell.faces {
        let mut below: Vec<u32> = Vec::new();
        let mut above: Vec<u32> = Vec::new();
        let mut crossings: Vec<u32> = Vec::new();
        for slot in 0..face.len() {
            let (a, b) = (face[slot], face[(slot + 1) % face.len()]);
            let (sa, sb) = (sides[&a], sides[&b]);
            match sa {
                Side::Below => below.push(a),
                Side::Above => above.push(a),
                Side::On => {
                    below.push(a);
                    above.push(a);
                    crossings.push(a);
                }
            }
            let straddles = matches!(
                (sa, sb),
                (Side::Below, Side::Above) | (Side::Above, Side::Below)
            );
            if straddles {
                let (pa, pb) = (arena.points[a as usize], arena.points[b as usize]);
                let (da, db) = (plane.distance(pa), plane.distance(pb));
                let denominator = da - db;
                if denominator == 0.0 {
                    return (None, None);
                }
                let t = da / denominator;
                let id = arena.intern(pa.add(pb.sub(pa).scale(t)));
                sides.insert(id, Side::On);
                below.push(id);
                above.push(id);
                crossings.push(id);
            }
        }
        if crossings.len() == 2 {
            cut_edges.push((crossings[0], crossings[1]));
        }
        if below.len() >= 3 {
            below_faces.push(below);
        }
        if above.len() >= 3 {
            above_faces.push(above);
        }
    }

    // Two faces sharing an edge that lies *in* the plane both report that edge as their
    // crossing, so the same cut edge arrives twice. Left in, it gives the walk a node with two
    // identical neighbours and the loop never closes - which showed up as "two crossing planes
    // cut the cell in four" failing at three, because a declined clip passes the piece through
    // whole. Undirected dedup, before the walk.
    cut_edges.sort_unstable_by_key(|(a, b)| (*a.min(b), *a.max(b)));
    cut_edges.dedup_by_key(|(a, b)| (*a.min(b), *a.max(b)));
    let Some(cap) = walk_loop(&cut_edges) else {
        return (None, None);
    };
    if cap.len() < 3 {
        return (None, None);
    }
    let mut reversed = cap.clone();
    reversed.reverse();
    below_faces.push(cap);
    above_faces.push(reversed);
    (
        Some(ConvexCell { faces: below_faces }),
        Some(ConvexCell { faces: above_faces }),
    )
}

// AI-FUNC-SUMMARY:
// Purpose: Walk a set of undirected edges into one closed loop.
// Inputs: the edge list.
// Returns: the loop's nodes in order, or None when the edges do not form exactly one closed loop.
// Side effects: None.
// Notes: Returning None rather than a partial loop is deliberate: a cap that does not close is
//   proof the clip went wrong, and emitting it would hand the caller a cell whose boundary has a
//   hole - which every downstream check would then report somewhere else, far from the cause.
fn walk_loop(edges: &[(u32, u32)]) -> Option<Vec<u32>> {
    if edges.len() < 3 {
        return None;
    }
    let mut adjacency: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for (a, b) in edges {
        if a == b {
            return None;
        }
        adjacency.entry(*a).or_default().push(*b);
        adjacency.entry(*b).or_default().push(*a);
    }
    if adjacency.values().any(|n| n.len() != 2) {
        return None;
    }
    // Start at the smallest node id, so the loop's rotation is a function of the edge set and
    // not of the order the faces produced it.
    let start = *adjacency.keys().next()?;
    let mut loop_nodes = vec![start];
    let mut previous = start;
    let mut current = adjacency[&start][0];
    while current != start {
        loop_nodes.push(current);
        let neighbours = adjacency.get(&current)?;
        let next = if neighbours[0] == previous {
            neighbours[1]
        } else {
            neighbours[0]
        };
        previous = current;
        current = next;
        if loop_nodes.len() > adjacency.len() {
            return None;
        }
    }
    (loop_nodes.len() == adjacency.len()).then_some(loop_nodes)
}

// AI-FUNC-SUMMARY:
// Purpose: Cut one cell by every constraint plane, so each plane becomes a face of the output.
// Inputs: the starting cell, the planes in canonical order, the arena, and the on-plane tolerance.
// Returns: the convex pieces.
// Side effects: Interns the intersection points.
// Notes: Successive clipping, every piece by every plane. The output is a convex decomposition
//   whose internal faces include all the constraint geometry - which is P3's requirement stated
//   as a construction rather than as a tolerance. The plane order does not change the *set* of
//   pieces (they are the arrangement's cells), only the order they come out in, and the caller's
//   order is canonical, so R-P2 holds either way.
pub fn subdivide(
    cell: &ConvexCell,
    planes: &[Plane],
    arena: &mut NodeArena,
    tol: f64,
) -> Vec<ConvexCell> {
    let mut pieces = vec![cell.clone()];
    for plane in planes {
        let mut next: Vec<ConvexCell> = Vec::with_capacity(pieces.len() + 1);
        for piece in &pieces {
            let (below, above) = clip(piece, *plane, arena, tol);
            match (below, above) {
                (None, None) => next.push(piece.clone()),
                (below, above) => next.extend(below.into_iter().chain(above)),
            }
        }
        pieces = next;
    }
    pieces
}

// AI-FUNC-SUMMARY:
// Purpose: Tetrahedralise a convex cell, with no Steiner point.
// Inputs: the cell and the arena (for keys and coordinates).
// Returns: positively-oriented tets.
// Side effects: None.
// Notes: Fan from the cell's smallest-key vertex, and within each face fan from *that face's*
//   smallest-key vertex. Both choices are functions of node keys alone, so the two cells sharing a
//   face triangulate it identically without negotiating - invariant J1, the same rule §4's SNK
//   states for quads. Faces containing the apex contribute nothing (their tets would be flat) and
//   are skipped, which is what makes the fan a partition rather than an overlap.
pub fn tetrahedralise(cell: &ConvexCell, arena: &NodeArena) -> Vec<[u32; 4]> {
    let mut vertices: Vec<u32> = cell.faces.iter().flatten().copied().collect();
    vertices.sort_unstable();
    vertices.dedup();
    if vertices.len() < 4 {
        return Vec::new();
    }
    let Some(&apex) = vertices.iter().min_by_key(|id| arena.keys[**id as usize]) else {
        return Vec::new();
    };
    let mut tets = Vec::new();
    for face in &cell.faces {
        if face.contains(&apex) || face.len() < 3 {
            continue;
        }
        let Some(&pivot) = face.iter().min_by_key(|id| arena.keys[**id as usize]) else {
            continue;
        };
        let at = face.iter().position(|id| *id == pivot).unwrap_or(0);
        for step in 1..face.len() - 1 {
            let b = face[(at + step) % face.len()];
            let c = face[(at + step + 1) % face.len()];
            if let Some(tet) = orient(&[apex, pivot, b, c], arena) {
                tets.push(tet);
            }
        }
    }
    tets
}

// AI-FUNC-SUMMARY: Order a tet's nodes so its signed volume is positive, or drop it when flat; returns Option<[u32; 4]>; side effects: none.
fn orient(tet: &[u32; 4], arena: &NodeArena) -> Option<[u32; 4]> {
    let p: Vec<Vec3> = tet.iter().map(|id| arena.points[*id as usize]).collect();
    let volume = p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0]));
    if volume > 0.0 {
        Some(*tet)
    } else if volume < 0.0 {
        Some([tet[1], tet[0], tet[2], tet[3]])
    } else {
        None
    }
}

// AI-FUNC-SUMMARY: Total volume of a tet set, for the volume-conservation guard; returns f64; side effects: none.
pub fn volume_of(tets: &[[u32; 4]], arena: &NodeArena) -> f64 {
    tets.iter()
        .map(|tet| {
            let p: Vec<Vec3> = tet.iter().map(|id| arena.points[*id as usize]).collect();
            p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0])).abs() / 6.0
        })
        .sum()
}

// AI-FUNC-SUMMARY: The four outward-wound faces of a tet, as a starting `ConvexCell`; returns ConvexCell; side effects: none.
pub fn cell_of_tet(tet: [u32; 4], arena: &NodeArena) -> ConvexCell {
    let p: Vec<Vec3> = tet.iter().map(|id| arena.points[*id as usize]).collect();
    let outward = p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0])) < 0.0;
    let faces = [[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]];
    ConvexCell {
        faces: faces
            .iter()
            .map(|f| {
                let mut face = vec![tet[f[0]], tet[f[1]], tet[f[2]]];
                if outward {
                    face.reverse();
                }
                face
            })
            .collect(),
    }
}

// AI-FUNC-SUMMARY:
// Purpose: The constraint planes of one cell, fitted through the cut nodes a component left on it.
// Inputs: the component's cut-node ids, the arena, and the coplanarity tolerance.
// Returns: one plane per coplanar group, in a canonical order.
// Side effects: None.
// Notes: **The planes are fitted to the cut nodes rather than taken from the input triangles, and
//   that is what makes the result conforming.** A plane through the cut nodes passes exactly
//   through the points where the surface crosses the cell's edges - the points the *neighbouring*
//   cell also has, because a cut node is a function of the edge and the component (invariant K2).
//   So clipping by it re-derives the nodes already on every shared face and interns no new one
//   there, which is the difference between a cut that conforms and a cut that cracks. Taking the
//   plane from the input triangle instead would be the same plane only where the patch is exactly
//   planar through those nodes, and would drift everywhere else.
//
//   Grouping is what handles the crease, which is the whole point: a component whose cut nodes are
//   **not** coplanar has more than one patch in this cell, and the groups are those patches. The
//   greedy pass seeds on the three smallest keys, claims every node within tolerance of their
//   plane, and repeats on the remainder - so a flat patch yields one plane, a creased pair yields
//   two, and the crease is their intersection line, an edge of the output by construction.
//
//   Seeding by smallest key rather than by any geometric preference is deliberate: it is the same
//   total order §4's SNK rule uses, so the grouping is a pure function of the node set (R-P2), and
//   two cells sharing these nodes group them identically.
pub fn planes_through_cut_nodes(nodes: &[u32], arena: &NodeArena, tol: f64) -> Vec<Plane> {
    let mut remaining: Vec<u32> = nodes.to_vec();
    remaining.sort_by_key(|id| arena.keys[*id as usize]);
    remaining.dedup();
    let mut planes: Vec<Plane> = Vec::new();
    // Bounded: every pass either fixes a plane and removes at least three nodes, or gives up.
    while remaining.len() >= 3 {
        let mut seed: Option<Plane> = None;
        // The first non-degenerate triple in key order.
        'outer: for i in 0..remaining.len() {
            for j in (i + 1)..remaining.len() {
                for k in (j + 1)..remaining.len() {
                    let tri = [
                        arena.points[remaining[i] as usize],
                        arena.points[remaining[j] as usize],
                        arena.points[remaining[k] as usize],
                    ];
                    if let Some(plane) = Plane::of_triangle(tri) {
                        seed = Some(plane);
                        break 'outer;
                    }
                }
            }
        }
        let Some(plane) = seed else { break };
        let (on, off): (Vec<u32>, Vec<u32>) = remaining
            .iter()
            .partition(|id| plane.distance(arena.points[**id as usize]).abs() <= tol);
        if on.len() < 3 {
            break;
        }
        planes.push(plane);
        remaining = off;
    }
    planes
}

/// One cell's subdivision, in the shape `split_escalated_cell` already hands downstream:
/// material pieces as closed triangle soups, plus the cap triangles tagged by component.
pub struct CellSubdivision {
    pub pieces: Vec<Vec<[u32; 3]>>,
    pub caps: Vec<([u32; 3], i32)>,
}

// AI-FUNC-SUMMARY:
// Purpose: Subdivide one escalated cell by the planes its surface FRAGMENT lies in, rather than by
//   the planes its edge crossings fit - §7.2's stated input, and the one case crossings cannot
//   express.
// Inputs: the cell's closed boundary soup, the fragment's triangles per component, the global node
//   table, the key quantum and the tolerance.
// Returns: the subdivision, or the named reason it declined - the refusal rate per reason is
//   what says which capability is still missing, so it is data rather than a bool.
// Side effects: None.
// Notes: Identical to the deleted cut-node route (plan M-3.2) in everything except where the planes come from, which is
//   the whole point: a body that crosses no edge of the cell leaves no crossing to fit a plane to
//   (PLAN §6.14), while its triangles lie in perfectly good planes. The refusals are the same and
//   they are what keep it conforming - most importantly, **the boundary must come back triangle for
//   triangle**. A fragment's plane cuts the face it passes through, so this will decline every
//   sub-cell body until the face's own triangulation already carries the trace as an edge
//   (`trace_on_face` + `chain_trace` + `triangulate_with_hole`). That refusal is the honest
//   statement of what is still missing, not a limitation to work around.
pub fn subdivide_cell_by_fragment(
    boundary: &[[u32; 3]],
    fragment: &[(i32, Vec<[Vec3; 3]>)],
    nodes: &[Vec3],
    quantum: f64,
    tol: f64,
) -> Result<CellSubdivision, &'static str> {
    let patch: Vec<[Vec3; 3]> = fragment.iter().flat_map(|(_, tris)| tris.iter().copied()).collect();
    subdivide_cell_by(boundary, nodes, quantum, tol, &patch, |arena, _| {
        let mut planes: Vec<(Plane, i32)> = Vec::new();
        for (component, tris) in fragment {
            for plane in planes_from_fragment(tris, arena.quantum) {
                planes.push((plane, *component));
            }
        }
        planes
    })
}

// AI-FUNC-SUMMARY:
// Purpose: The body both entry points share - everything except where the constraint planes come
//   from.
// Inputs: the boundary soup, the node table, the quantum, the tolerance, and a closure producing
//   the planes from the local arena and the global-to-local map.
// Returns: the subdivision, or the refusal that fired, named.
// Side effects: None.
// Notes: Factored out when the fragment-driven entry point landed, so the two cannot drift. Every
//   refusal below is load-bearing and each was added in response to a measured failure; duplicating
//   them into a second function is how one of them would quietly go missing.
fn subdivide_cell_by(
    boundary: &[[u32; 3]],
    nodes: &[Vec3],
    quantum: f64,
    tol: f64,
    patch: &[[Vec3; 3]],
    make_planes: impl FnOnce(&NodeArena, &BTreeMap<u32, u32>) -> Vec<(Plane, i32)>,
) -> Result<CellSubdivision, &'static str> {
    // A local arena over just this cell's nodes, keeping global ids. Building one over the whole
    // mesh per cell would be O(N log N) per cell, and the cell only ever touches its own nodes.
    let mut local: Vec<u32> = boundary.iter().flatten().copied().collect();
    local.sort_unstable();
    local.dedup();
    let mut arena = NodeArena::new(
        local.iter().map(|id| nodes[*id as usize]).collect(),
        quantum,
    );
    let to_local: BTreeMap<u32, u32> = local
        .iter()
        .enumerate()
        .map(|(slot, id)| (*id, slot as u32))
        .collect();
    let before = arena.points.len();

    let planes = make_planes(&arena, &to_local);
    if planes.is_empty() {
        return Err("no constraint plane");
    }

    let cell = ConvexCell {
        faces: boundary
            .iter()
            .filter_map(|t| {
                Some(vec![
                    *to_local.get(&t[0])?,
                    *to_local.get(&t[1])?,
                    *to_local.get(&t[2])?,
                ])
            })
            .collect(),
    };
    if cell.faces.len() != boundary.len() {
        return Err("boundary references a node outside the cell");
    }
    let only_planes: Vec<Plane> = planes.iter().map(|(p, _)| *p).collect();
    let pieces = subdivide(&cell, &only_planes, &mut arena, tol);
    // **Every new node the clip wants is on this cell's SHARED boundary - measured, not assumed.**
    // The guard refuses any arena growth, on the argument that a node invented here exists in this
    // cell and not in the neighbour. That argument is exactly right about a node on the boundary
    // and says nothing about one strictly INSIDE the cell, which no neighbour can see - and interior
    // nodes arise by construction once there are two planes, since the second crosses the face the
    // first one cut. So the test looked over-strict, and was relaxed to "no new node in the plane of
    // any boundary triangle" and measured: **the refusal counts did not move by one cell** on a8
    // (3,764), a3 (975) or a6a (459). Every blocked cell needs nodes on a face it shares.
    //
    // That is worth more than the relaxation would have been. It says the only way to reach these
    // cells is to put those nodes on the face FIRST, once, so both cells receive them - §7.3's
    // `FaceTriCache` and the `trace_on_face` -> `chain_trace` -> `triangulate_with_hole` chain - and
    // it rules out loosening this guard as a route. The simple test is kept because it is
    // equivalent here and cheaper.
    if arena.points.len() != before {
        // **Where the missing node is decides which mechanism has to supply it**, so the refusal
        // says which. The cell's boundary lies in four planes; a point in exactly one of them is
        // strictly inside a shared FACE, and one in two of them is on a shared lattice EDGE. A face
        // is shared by two cells and its triangulation is §7.3's `FaceTriCache` to fix; an edge is
        // shared by every cell around it and a node on one is `cut_index`'s business. Conflating
        // the two is how a face-side fix gets built for a population that needed an edge-side one.
        let mut boundary_planes: Vec<Plane> = Vec::new();
        for t in boundary {
            let Some(plane) = Plane::of_triangle([
                nodes[t[0] as usize],
                nodes[t[1] as usize],
                nodes[t[2] as usize],
            ]) else {
                continue;
            };
            // Deduplicated: a tet's boundary is four planes however many triangles carry them, and
            // counting one plane twice would read every face-interior point as an edge point.
            if !boundary_planes.iter().any(|seen| {
                seen.normal.sub(plane.normal).dot(seen.normal.sub(plane.normal)) <= tol
                    && seen.distance(plane.point).abs() <= tol
            }) {
                boundary_planes.push(plane);
            }
        }
        // **And whether the surface actually reaches that point.** A supporting plane is infinite
        // while the patch that produced it is not, so a plane can cross a lattice edge the surface
        // never touches - the OVER-CUT. The two have completely different fixes: an over-cut needs
        // the cut bounded to the patch (a PLC mesher), while a node the surface really does reach
        // means a crossing that should already have been interned and was not. Distinguishing them
        // is the difference between building the right thing and the wrong one.
        let reaches = |point: Vec3| -> bool {
            patch.iter().any(|t| {
                let (u, v) = (t[1].sub(t[0]), t[2].sub(t[0]));
                let normal = u.cross(v);
                let area2 = normal.dot(normal);
                if area2 <= 0.0 {
                    return false;
                }
                let rel = point.sub(t[0]);
                if normal.dot(rel).abs() > tol * area2.sqrt() {
                    return false;
                }
                // Barycentric, by the areas of the three sub-triangles against the whole.
                let a = u.cross(rel).dot(normal) / area2;
                let b = rel.cross(v).dot(normal) / area2;
                a >= -1.0e-9 && b >= -1.0e-9 && a + b <= 1.0 + 1.0e-9
            })
        };
        // The cell's own scale, so "close to an existing node" means the same thing at every
        // element size. A wanted node that sits on top of one the cell already has is a
        // near-duplicate the arena's quantum failed to absorb - a numerical question with a cheap
        // answer - while one standing alone is a crossing the pipeline never interned, which is
        // not. Reporting them as one number would hide a cheap fix inside an expensive diagnosis.
        let mut scale: f64 = 0.0;
        for a in 0..before {
            for b in (a + 1)..before {
                let d = arena.points[a].sub(arena.points[b]);
                scale = scale.max(d.dot(d).sqrt());
            }
        }
        let (mut on_face, mut on_edge, mut off_patch, mut duplicate) = (false, false, false, false);
        for id in before..arena.points.len() {
            let point = arena.points[id];
            let planes = boundary_planes
                .iter()
                .filter(|plane| plane.distance(point).abs() <= tol)
                .count();
            match planes {
                0 => {}
                1 => on_face = true,
                _ => on_edge = true,
            }
            if !patch.is_empty() && !reaches(point) {
                off_patch = true;
            }
            let nearest = (0..before)
                .map(|other| {
                    let d = arena.points[other].sub(point);
                    d.dot(d).sqrt()
                })
                .fold(f64::INFINITY, f64::min);
            if scale > 0.0 && nearest < scale * 1.0e-6 {
                duplicate = true;
            }
        }
        return Err(match (on_face, on_edge, off_patch) {
            _ if duplicate => "a NEAR-DUPLICATE of a node the cell already has",
            (_, _, true) => "the plane OVER-CUT: a node where the surface does not reach",
            (true, true, false) => "the clip wanted nodes on both a shared face and a shared edge",
            (false, true, false) => "the clip wanted a node on a shared EDGE",
            (true, false, false) => "the clip wanted a node inside a shared FACE",
            (false, false, false) => "the clip wanted a node strictly inside the cell",
        });
    }
    if pieces.len() < 2 {
        return Err("the planes do not separate the cell");
    }
    // **Interning no new node is not enough, and a8 proved it: `[V3]` failed anyway.** A plane
    // through existing nodes still *splits an existing boundary triangle* into two, and the
    // neighbour across that face - which did not clip - keeps it whole. Same vertices, different
    // edges, and the face no longer matches: a crack.
    //
    // So the boundary must come back unchanged, triangle for triangle. Every piece face that is
    // not in a constraint plane has to be one of the original boundary triangles; anything else
    // means the clip re-cut the cell's surface, and the cell is refused.
    //
    let back = |id: u32| -> u32 { local[id as usize] };
    // This is the invariant J1 problem in its proper form, and it is *why* SPEC §7.3 specifies a
    // `FaceTriCache` keyed on the face rather than on the cell: the crease trace has to be put
    // into the shared face's triangulation **once, by both cells**, before either meshes its
    // interior. Until that exists, the kernel can only take cells whose surface it does not need
    // to re-cut - which is the honest bound on this integration, not a tuning parameter.
    let original: std::collections::BTreeSet<[u32; 3]> = boundary
        .iter()
        .map(|t| {
            let mut k = *t;
            k.sort_unstable();
            k
        })
        .collect();
    for piece in &pieces {
        for face in &piece.faces {
            let in_plane = planes.iter().any(|(plane, _)| {
                face.iter()
                    .all(|id| plane.distance(arena.points[*id as usize]).abs() <= tol)
            });
            if in_plane {
                continue;
            }
            if face.len() != 3 {
                return Err("a piece face outside every plane is not a triangle");
            }
            let mut k = [back(face[0]), back(face[1]), back(face[2])];
            k.sort_unstable();
            if !original.contains(&k) {
                return Err("the cut re-split a shared boundary triangle");
            }
        }
    }

    let mut out = CellSubdivision {
        pieces: Vec::with_capacity(pieces.len()),
        caps: Vec::new(),
    };
    for piece in &pieces {
        let mut soup: Vec<[u32; 3]> = Vec::new();
        for face in &piece.faces {
            if face.len() < 3 {
                continue;
            }
            // Fanned from the face's own smallest key, so the two pieces sharing it - and the
            // two *cells* sharing it, when it is on the boundary - agree (invariant J1).
            let Some(&pivot) = face.iter().min_by_key(|id| arena.keys[**id as usize]) else {
                continue;
            };
            let at = face.iter().position(|id| *id == pivot).unwrap_or(0);
            for step in 1..face.len() - 1 {
                let tri = [
                    back(pivot),
                    back(face[(at + step) % face.len()]),
                    back(face[(at + step + 1) % face.len()]),
                ];
                if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
                    continue;
                }
                soup.push(tri);
                // A face lying in a constraint plane is the material boundary there, and is
                // what the caller tags as an interface triangle.
                if let Some((_, component)) = planes.iter().find(|(plane, _)| {
                    face.iter()
                        .all(|id| plane.distance(arena.points[*id as usize]).abs() <= tol)
                }) {
                    out.caps.push((tri, *component));
                }
            }
        }
        if soup.len() < 4 {
            return Err("a piece has fewer than four faces");
        }
        out.pieces.push(soup);
    }
    Ok(out)
}

// AI-FUNC-SUMMARY:
// Purpose: The distinct supporting planes of a surface fragment, so §7.2's kernel can be driven by
//   the geometry itself instead of by edge crossings.
// Inputs: the fragment's triangles in world coordinates, and the quantum used to decide when two
//   planes are the same one.
// Returns: one `Plane` per distinct supporting plane, in a canonical order.
// Side effects: None.
// Notes: **This is the input SPEC §7.2 always specified and the kernel has never had.** Its stated
//   inputs are "the cell's tet, its clipped surface fragments, and its curve segments" — edge
//   crossings are absent from that list, which is exactly why it can represent a body that crosses
//   no edge. `planes_through_cut_nodes` builds planes from crossing NODES and therefore cannot:
//   with no crossings there is nothing to fit a plane to.
//
//   Three properties matter and all three come from the same canonicalisation. A plane is stored
//   with its normal pointing to the positive-`d` side and quantised before comparison, so (a) the
//   two triangles of a folded sheet give **one** plane rather than two facing opposite ways,
//   (b) a fragment triangulated differently by two cells still yields the same plane set, and
//   (c) the order is a function of the geometry, not of the traversal — which is what R-P2 needs
//   and what makes the resulting subdivision reproducible.
//
//   Every piece `subdivide` returns from these planes is **convex**, hence star-shaped, hence
//   fannable — which is the property PLAN §6.23 found the centroid fan losing on traced pieces.
pub fn planes_from_fragment(tris: &[[Vec3; 3]], quantum: f64) -> Vec<Plane> {
    let key = |value: f64| -> i64 {
        let q = quantum.max(f64::MIN_POSITIVE);
        (value / q).round() as i64
    };
    let mut seen: std::collections::BTreeMap<[i64; 4], Plane> = std::collections::BTreeMap::new();
    for triangle in tris {
        let Some(plane) = Plane::of_triangle(*triangle) else {
            continue;
        };
        let d = plane.point.dot(plane.normal);
        // Point the normal at the positive-d side, so a plane and its mirror collapse into one.
        // At d == 0 the sign is decided by the first non-zero component instead, on the same rule.
        let flip = if d < 0.0 {
            true
        } else if d > 0.0 {
            false
        } else {
            let n = plane.normal;
            let lead = if n.x != 0.0 {
                n.x
            } else if n.y != 0.0 {
                n.y
            } else {
                n.z
            };
            lead < 0.0
        };
        let normal = if flip { plane.normal.scale(-1.0) } else { plane.normal };
        let d = if flip { -d } else { d };
        let id = [key(normal.x), key(normal.y), key(normal.z), key(d)];
        seen.entry(id).or_insert(Plane {
            point: normal.scale(d),
            normal,
        });
    }
    seen.into_values().collect()
}

// AI-FUNC-SUMMARY:
// Purpose: Subdivide a convex cell by a surface fragment rather than by crossing nodes.
// Inputs: the cell, the fragment's triangles, the shared node arena, and the clip tolerance.
// Returns: the convex pieces the fragment's supporting planes cut the cell into.
// Side effects: Interns clip points into the arena.
// Notes: Over-cuts by construction — a supporting plane is infinite while the triangle that
//   produced it is not — so a fragment that only grazes a corner still splits the whole cell. That
//   is intentional and is why the caller must classify each piece and merge: the pieces are the
//   finest partition the fragment can induce, and any coarser one is a union of them. Convexity is
//   what makes that safe, since a union of convex pieces sharing faces is meshed by meshing each.
pub fn subdivide_by_fragment(
    cell: &ConvexCell,
    tris: &[[Vec3; 3]],
    arena: &mut NodeArena,
    tol: f64,
) -> Vec<ConvexCell> {
    let planes = planes_from_fragment(tris, arena.quantum);
    subdivide(cell, &planes, arena, tol)
}

// AI-FUNC-SUMMARY:
// Purpose: The Delaunay tetrahedralisation of a point set — the substrate `SPEC_meshgen_geometry.md`
//   §7.4's constrained incremental tetrahedralisation is built on.
// Inputs: the points and their quantised keys, indexed alike.
// Returns: the tets as index quadruples, each positively oriented, in a canonical order; None when
//   the points are degenerate or an insertion produced an inconsistent cavity.
// Side effects: None — the four super-tet vertices are local and every tet touching one is dropped.
// Notes: **Bowyer-Watson, with the two determinism rules §7.4 states.** Points are inserted in
//   ascending `NodeKey` order, so the sequence is a function of the geometry and not of the
//   caller's indexing; and a point exactly ON a circumsphere is treated as NOT in the cavity, which
//   is the strict form of the in-sphere test. Both matter for the same reason: a cospherical set —
//   the eight corners of a cube, which is the ordinary case here, not a contrived one — admits
//   several valid triangulations, and R-P2 needs the same one every run. Strict exclusion makes the
//   earliest-inserted configuration win, and insertion order is key order, which is §7.4's
//   "ties broken by smallest NodeKey" in the only form that is also transitive.
//
//   **The cavity is flood-filled from the tet containing the point, never collected by scanning.**
//   Scanning finds the same set in exact arithmetic and a *disconnected* one the moment a predicate
//   disagrees with itself, and a disconnected cavity re-triangulates into overlapping tets that no
//   later check would obviously catch. Flooding through shared faces cannot leave the region
//   reachable from the seed, so the failure mode becomes "the cavity is smaller than it should be",
//   which the orientation check below does catch.
//
//   Every emitted tet is verified positively oriented before it is kept, and the whole
//   tetrahedralisation is refused if any is not. This is a kernel that must decline rather than
//   hand back something subtly wrong (§7.2's integration rule).
pub fn delaunay_tets(points: &[Vec3], keys: &[NodeKey]) -> Option<Vec<[u32; 4]>> {
    if points.len() < 4 || points.len() != keys.len() {
        return None;
    }
    // A super-tet that strictly contains every point, far enough out that it does not decide any
    // in-sphere question among the real points. Its vertices are appended to a LOCAL copy of the
    // point list and every tet touching one is dropped at the end, so no identity escapes (§7.2).
    let (mut lo, mut hi) = (points[0], points[0]);
    for p in points {
        lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
        hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
    }
    let centre = lo.add(hi).scale(0.5);
    let span = hi.sub(lo);
    let reach = span.dot(span).sqrt().max(f64::MIN_POSITIVE) * 1000.0;
    let mut work: Vec<Vec3> = points.to_vec();
    let base = work.len() as u32;
    for corner in [
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(1.0, -1.0, -1.0),
        Vec3::new(-1.0, 1.0, -1.0),
        Vec3::new(-1.0, -1.0, 1.0),
    ] {
        work.push(centre.add(corner.scale(reach)));
    }
    let oriented = |t: [u32; 4], points: &[Vec3]| -> Option<[u32; 4]> {
        let (a, b, c, d) = (
            points[t[0] as usize],
            points[t[1] as usize],
            points[t[2] as usize],
            points[t[3] as usize],
        );
        match crate::meshgen::predicates::orient3d_filtered(a, b, c, d).0 {
            0 => None,
            s if s > 0 => Some(t),
            _ => Some([t[1], t[0], t[2], t[3]]),
        }
    };
    // Plan LS-7: the tets carry their face neighbours (`nbr[t][i]` is across the face opposite
    // vertex `i`), so a point is located by walking and its cavity flooded through neighbours, not
    // by scanning the whole list. The cavity is the same SET either way: with exact predicates the
    // tets whose circumsphere strictly contains the point form one face-connected region holding
    // every tet that contains the point, so any seed in it floods to all of it - and the result is
    // canonicalised and sorted below, so the list order inside never reaches the output.
    const NONE: u32 = u32::MAX;
    let mut tets: Vec<[u32; 4]> = vec![oriented([base, base + 1, base + 2, base + 3], &work)?];
    let mut nbr: Vec<[u32; 4]> = vec![[NONE; 4]];
    let mut alive: Vec<bool> = vec![true];
    let mut last: u32 = 0;

    // Ascending key order, so the sequence is a function of the geometry (§7.4).
    let mut order: Vec<u32> = (0..points.len() as u32).collect();
    order.sort_by_key(|id| keys[*id as usize]);
    order.dedup_by_key(|id| keys[*id as usize]);

    let conflict = |t: [u32; 4], work: &[Vec3], point: Vec3| {
        crate::meshgen::predicates::insphere(
            work[t[0] as usize],
            work[t[1] as usize],
            work[t[2] as usize],
            work[t[3] as usize],
            point,
        ) > 0
    };
    let mut cavity: Vec<u32> = Vec::new();
    let mut in_cavity: Vec<bool> = Vec::new();
    for id in order {
        let point = work[id as usize];
        // Walk towards the point: leave through a face the point lies strictly beyond. In a
        // Delaunay triangulation this visibility walk terminates; a step budget guards it anyway.
        let mut at = last;
        let mut steps = 0usize;
        let located = loop {
            steps += 1;
            if steps > 4 * tets.len() + 16 {
                break None;
            }
            let t = tets[at as usize];
            let mut moved = false;
            for slot in 0..4 {
                let mut probe = t;
                probe[slot] = id;
                let side = crate::meshgen::predicates::orient3d_filtered(
                    work[probe[0] as usize],
                    work[probe[1] as usize],
                    work[probe[2] as usize],
                    work[probe[3] as usize],
                )
                .0;
                if side < 0 {
                    let next = nbr[at as usize][slot];
                    if next == NONE {
                        break;
                    }
                    at = next;
                    moved = true;
                    break;
                }
            }
            if !moved {
                break Some(at);
            }
        };
        // The containing tet is in conflict unless the point is one of its vertices, and then no
        // tet is. Anything the walk could not settle falls back to the scan the list once used.
        let seed = match located {
            Some(at) if conflict(tets[at as usize], &work, point) => Some(at),
            _ => (0..tets.len() as u32).find(|at| alive[*at as usize] && conflict(tets[*at as usize], &work, point)),
        };
        let Some(seed) = seed else {
            // Outside every circumsphere: the point is already a vertex of the triangulation or
            // coincides with one, and there is nothing to insert.
            continue;
        };
        cavity.clear();
        in_cavity.resize(tets.len(), false);
        in_cavity[seed as usize] = true;
        cavity.push(seed);
        let mut head = 0usize;
        while head < cavity.len() {
            let at = cavity[head];
            head += 1;
            for slot in 0..4 {
                let other = nbr[at as usize][slot];
                if other == NONE || in_cavity[other as usize] {
                    continue;
                }
                if conflict(tets[other as usize], &work, point) {
                    in_cavity[other as usize] = true;
                    cavity.push(other);
                }
            }
        }
        // The cavity's boundary: each cavity face whose neighbour is outside it. A new tet closes
        // each onto the point; its face opposite the point keeps the outside neighbour.
        let mut created: Vec<(u32, [u32; 3])> = Vec::new();
        for at in cavity.iter().copied() {
            let t = tets[at as usize];
            for slot in 0..4 {
                let other = nbr[at as usize][slot];
                if other != NONE && in_cavity[other as usize] {
                    continue;
                }
                let face = tet_faces(t)[slot];
                let Some(tet) = oriented([face[0], face[1], face[2], id], &work) else {
                    // The point is coplanar with a boundary face: a flat tet, which must never
                    // enter the triangulation. Nothing else can be salvaged from this insertion.
                    return None;
                };
                let index = tets.len() as u32;
                tets.push(tet);
                alive.push(true);
                in_cavity.push(false);
                let mut links = [NONE; 4];
                let point_slot = tet.iter().position(|v| *v == id).unwrap_or(3);
                links[point_slot] = other;
                nbr.push(links);
                if other != NONE {
                    for back in 0..4 {
                        if nbr[other as usize][back] == at {
                            nbr[other as usize][back] = index;
                        }
                    }
                }
                let mut key = face;
                key.sort_unstable();
                created.push((index, key));
            }
        }
        // New tets meet each other across faces through the point: pair them by the edge of the
        // boundary face such a face contains.
        let mut by_edge: std::collections::HashMap<[u32; 2], (u32, usize)> = std::collections::HashMap::new();
        for (index, _) in &created {
            let tet = tets[*index as usize];
            for slot in 0..4 {
                if tet[slot] == id {
                    continue;
                }
                let mut edge: smallvec::SmallVec<[u32; 2]> =
                    tet.iter().copied().filter(|v| *v != id && *v != tet[slot]).collect();
                edge.sort_unstable();
                let key = [edge[0], edge[1]];
                match by_edge.remove(&key) {
                    Some((other, other_slot)) => {
                        nbr[*index as usize][slot] = other;
                        nbr[other as usize][other_slot] = *index;
                    }
                    None => {
                        by_edge.insert(key, (*index, slot));
                    }
                }
            }
        }
        if !by_edge.is_empty() {
            return None;
        }
        for at in cavity.iter().copied() {
            alive[at as usize] = false;
            in_cavity[at as usize] = false;
        }
        last = created.last().map(|(index, _)| *index).unwrap_or(last);
    }
    let tets: Vec<[u32; 4]> = tets
        .into_iter()
        .zip(alive)
        .filter(|(_, live)| *live)
        .map(|(tet, _)| tet)
        .collect();

    // Drop everything touching the super-tet, then canonicalise: each tet rotated to start at its
    // smallest vertex with the orientation preserved, and the list sorted. R-P2 needs the output to
    // be a function of the input, and the insertion order alone does not give that.
    let mut out: Vec<[u32; 4]> = Vec::new();
    for tet in tets {
        if tet.iter().any(|id| *id >= base) {
            continue;
        }
        // Slot 0 is the smallest vertex and slot 1 the smallest of the rest; the remaining two are
        // then ordered by requiring positive orientation. That is unique given the four vertices,
        // so the same tet written any of its 24 ways canonicalises to one form - and swapping the
        // LAST two is the only orientation fix that leaves slots 0 and 1 alone.
        let mut rest: Vec<u32> = tet.iter().copied().filter(|id| *id != tet_min(tet)).collect();
        rest.sort_unstable();
        if rest.len() != 3 {
            // A repeated vertex: a degenerate tet that must not be emitted.
            return None;
        }
        let mut rotated = [tet_min(tet), rest[0], rest[1], rest[2]];
        match crate::meshgen::predicates::orient3d_filtered(
            points[rotated[0] as usize],
            points[rotated[1] as usize],
            points[rotated[2] as usize],
            points[rotated[3] as usize],
        )
        .0
        {
            0 => return None,
            s if s < 0 => rotated.swap(2, 3),
            _ => {}
        }
        out.push(rotated);
    }
    out.sort_unstable();
    out.dedup();
    // An empty result means every tet touched the super-tet, which means the real points span no
    // volume - they are coplanar or worse. That is a refusal, not an answer: an empty list reads as
    // "nothing to do" at the call site and would let a degenerate cell pass silently.
    if out.is_empty() {
        return None;
    }
    Some(out)
}

#[cfg(test)]
// AI-FUNC-SUMMARY: The original list-scanning Bowyer-Watson `delaunay_tets` replaced (plan LS-7), kept as the oracle its tests compare against; returns the same canonical tets; side effects: none.
fn delaunay_tets_reference(points: &[Vec3], keys: &[NodeKey]) -> Option<Vec<[u32; 4]>> {
    if points.len() < 4 || points.len() != keys.len() {
        return None;
    }
    // A super-tet that strictly contains every point, far enough out that it does not decide any
    // in-sphere question among the real points. Its vertices are appended to a LOCAL copy of the
    // point list and every tet touching one is dropped at the end, so no identity escapes (§7.2).
    let (mut lo, mut hi) = (points[0], points[0]);
    for p in points {
        lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
        hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
    }
    let centre = lo.add(hi).scale(0.5);
    let span = hi.sub(lo);
    let reach = span.dot(span).sqrt().max(f64::MIN_POSITIVE) * 1000.0;
    let mut work: Vec<Vec3> = points.to_vec();
    let base = work.len() as u32;
    for corner in [
        Vec3::new(1.0, 1.0, 1.0),
        Vec3::new(1.0, -1.0, -1.0),
        Vec3::new(-1.0, 1.0, -1.0),
        Vec3::new(-1.0, -1.0, 1.0),
    ] {
        work.push(centre.add(corner.scale(reach)));
    }
    let oriented = |t: [u32; 4], points: &[Vec3]| -> Option<[u32; 4]> {
        let (a, b, c, d) = (
            points[t[0] as usize],
            points[t[1] as usize],
            points[t[2] as usize],
            points[t[3] as usize],
        );
        match crate::meshgen::predicates::orient3d_filtered(a, b, c, d).0 {
            0 => None,
            s if s > 0 => Some(t),
            _ => Some([t[1], t[0], t[2], t[3]]),
        }
    };
    let mut tets: Vec<[u32; 4]> = vec![oriented([base, base + 1, base + 2, base + 3], &work)?];

    // Ascending key order, so the sequence is a function of the geometry (§7.4).
    let mut order: Vec<u32> = (0..points.len() as u32).collect();
    order.sort_by_key(|id| keys[*id as usize]);
    order.dedup_by_key(|id| keys[*id as usize]);

    for id in order {
        let point = work[id as usize];
        // The cavity: tets whose circumsphere strictly contains the point, flooded from one that
        // does. Any tet containing the point on its boundary also has it on its circumsphere's
        // interior or surface, so the seed search and the in-sphere test agree about where to start.
        let seed = tets.iter().position(|t| {
            crate::meshgen::predicates::insphere(
                work[t[0] as usize],
                work[t[1] as usize],
                work[t[2] as usize],
                work[t[3] as usize],
                point,
            ) > 0
        });
        let Some(seed) = seed else {
            // Outside every circumsphere: the point is already a vertex of the triangulation or
            // coincides with one, and there is nothing to insert.
            continue;
        };
        let mut cavity: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        let mut frontier = vec![seed];
        while let Some(at) = frontier.pop() {
            if !cavity.insert(at) {
                continue;
            }
            for other in 0..tets.len() {
                if cavity.contains(&other) || !share_a_face(tets[at], tets[other]) {
                    continue;
                }
                let t = tets[other];
                if crate::meshgen::predicates::insphere(
                    work[t[0] as usize],
                    work[t[1] as usize],
                    work[t[2] as usize],
                    work[t[3] as usize],
                    point,
                ) > 0
                {
                    frontier.push(other);
                }
            }
        }
        // The cavity's boundary: a face carried by exactly one cavity tet. Counted on the sorted
        // triple so two tets naming the same face in opposite windings are recognised as one.
        let mut faces: BTreeMap<[u32; 3], usize> = BTreeMap::new();
        for at in &cavity {
            for face in tet_faces(tets[*at]) {
                let mut key = face;
                key.sort_unstable();
                *faces.entry(key).or_insert(0) += 1;
            }
        }
        let mut next: Vec<[u32; 4]> = Vec::new();
        for (at, tet) in tets.iter().enumerate() {
            if !cavity.contains(&at) {
                next.push(*tet);
            }
        }
        for at in &cavity {
            for face in tet_faces(tets[*at]) {
                let mut key = face;
                key.sort_unstable();
                if faces.get(&key).copied().unwrap_or(0) != 1 {
                    continue;
                }
                // A face of the cavity's boundary, wound outward from the cavity by construction,
                // so the new tet closes onto the point with a consistent orientation.
                let Some(tet) = oriented([face[0], face[1], face[2], id], &work) else {
                    // The point is coplanar with a boundary face: a flat tet, which must never
                    // enter the triangulation. Nothing else can be salvaged from this insertion.
                    return None;
                };
                next.push(tet);
            }
        }
        tets = next;
    }

    // Drop everything touching the super-tet, then canonicalise: each tet rotated to start at its
    // smallest vertex with the orientation preserved, and the list sorted. R-P2 needs the output to
    // be a function of the input, and the insertion order alone does not give that.
    let mut out: Vec<[u32; 4]> = Vec::new();
    for tet in tets {
        if tet.iter().any(|id| *id >= base) {
            continue;
        }
        // Slot 0 is the smallest vertex and slot 1 the smallest of the rest; the remaining two are
        // then ordered by requiring positive orientation. That is unique given the four vertices,
        // so the same tet written any of its 24 ways canonicalises to one form - and swapping the
        // LAST two is the only orientation fix that leaves slots 0 and 1 alone.
        let mut rest: Vec<u32> = tet.iter().copied().filter(|id| *id != tet_min(tet)).collect();
        rest.sort_unstable();
        if rest.len() != 3 {
            // A repeated vertex: a degenerate tet that must not be emitted.
            return None;
        }
        let mut rotated = [tet_min(tet), rest[0], rest[1], rest[2]];
        match crate::meshgen::predicates::orient3d_filtered(
            points[rotated[0] as usize],
            points[rotated[1] as usize],
            points[rotated[2] as usize],
            points[rotated[3] as usize],
        )
        .0
        {
            0 => return None,
            s if s < 0 => rotated.swap(2, 3),
            _ => {}
        }
        out.push(rotated);
    }
    out.sort_unstable();
    out.dedup();
    // An empty result means every tet touched the super-tet, which means the real points span no
    // volume - they are coplanar or worse. That is a refusal, not an answer: an empty list reads as
    // "nothing to do" at the call site and would let a degenerate cell pass silently.
    if out.is_empty() {
        return None;
    }
    Some(out)
}

// AI-FUNC-SUMMARY:
// Purpose: Triangulate one lattice face so that every given segment is an edge of the result —
//   the face-side half of `SPEC_meshgen_geometry.md` §7.4, and what lets a cell's constrained
//   tetrahedralisation meet its neighbour's.
// Inputs: the face's three corners, every vertex on it (corners included), their keys, and the
//   constraint segments as index pairs.
// Returns: the triangles as index triples wound with the face's normal, or the named reason it
//   refused - the refusal rate per reason is what aims the next piece of work, so it is data.
// Side effects: None — it adds no points.
// Notes: A triangle of no area (height under 1e-9 of its longest edge, a point collinear with an edge
//   inside the face) is split with its neighbour across the long edge before the result is returned,
//   so no frozen boundary carries one.
//   **In 2D a constrained Delaunay triangulation always exists without Steiner points**, which
//   is why this half of §7.4 has no refusal case worth designing around while the 3D half does. A
//   segment is recovered by flipping the edges that cross it (Anglada): pop a crossing edge, flip
//   it if its quad is convex and push it back if not, and the loop terminates because every flip
//   strictly reduces the number of crossings that remain.
//
//   **The result is a function of the face and the surface, not of the cell asking.** The points
//   come from `trace_on_face`, which reads only the face and the surface; insertion is in ascending
//   `NodeKey` order; cocircular ties fall to the earliest-inserted configuration; and the crossing
//   list is sorted canonically before it is worked. So the two cells sharing a face derive the same
//   triangulation without communicating, which is invariant J1 and the thing four earlier attempts
//   got wrong by computing the equivalent quantity per cell (PLAN §6.23).
//
//   Every point must lie within the face: the triangulation fills the convex hull of the points,
//   and the face is that hull only if nothing sticks out of it.
pub fn constrained_face_triangulation(
    face: [Vec3; 3],
    points: &[Vec3],
    keys: &[NodeKey],
    segments: &[[u32; 2]],
    weld: f64,
) -> Result<Vec<[u32; 3]>, &'static str> {
    if points.len() < 3 || points.len() != keys.len() {
        return Err("the face has fewer than three points");
    }
    let axis = crate::meshgen::predicates::best_projection_axis(face[0], face[1], face[2]);
    let reference = face[1].sub(face[0]).cross(face[2].sub(face[0]));
    if reference.dot(reference) <= 0.0 {
        return Err("the face is degenerate");
    }
    // The face is convex, so "inside it" is the same sign against all three edges. A point beyond
    // one would put area in the result that is not part of the face.
    //
    // **Tolerated relatively, and the reason is not laziness.** A trace endpoint is produced by
    // clipping a chord to the face in floating point, so it lands within rounding of the edge it
    // ends on - often a few ULP on the wrong side. The exactness that matters here is not that the
    // point is mathematically inside; it is that BOTH CELLS COMPUTE THE SAME POINT, which the
    // quantised key gives. Refusing on an exact test measured 535 of a6a's 970 escalated cells and
    // 427 of a3's 1,088 - the largest face-side refusal by far, and every one of them a rounding
    // artefact rather than a geometry.
    //
    // **Bounded by the pipeline's own coincidence tolerance, not by a private constant.** This test
    // used to refuse at a barycentric coordinate below -1e-9 - a relative bound this one routine
    // invented. On a8 that rejected **two faces** whose worst point is 1.869e-9 of the face outside,
    // which at that case's element size is about 1e-11 in absolute terms: seven orders of magnitude
    // inside `eps`, the tolerance `coincidence: merge` uses to decide that two points ARE the same
    // point. So the pipeline's own rule says the point is on the face and only this line disagreed.
    //
    // The cost of disagreeing is not two faces. A face that will not triangulate excludes its
    // owners from §7.4, the exclusion spreads across augmented faces to their neighbours, and on a8
    // **3 seed cells become 46,596** - which then read §5.2, leave 8,930 split lattice edges whole,
    // and produce 113,859 hanging nodes and 2,268 leaks. Removing every exclusion takes a8 to 6
    // leaks and 66 hanging nodes, and its off-surface area from 0.07089 to 0.01089 against 0.11511
    // shipped, so the amplification is the whole of the failure.
    //
    // The test is now a distance: `|side| / |edge|` is how far the point lies off that edge's line
    // in the face's own projection, and `weld` is the distance below which this pipeline calls two
    // points one. It is the same quantity §6.35 found being used for the ORDERING quantum's job,
    // now supplied where a private relative constant had been standing in for it.
    let outward = crate::meshgen::predicates::orient2d_axis(face[0], face[1], face[2], axis);
    if outward == 0.0 {
        return Err("the face is degenerate");
    }
    use crate::meshgen::predicates::ProjectionAxis;
    let flat = |p: Vec3| match axis {
        ProjectionAxis::X => (p.y, p.z),
        ProjectionAxis::Y => (p.z, p.x),
        ProjectionAxis::Z => (p.x, p.y),
    };
    for point in points {
        for slot in 0..3 {
            let (a, b) = (face[slot], face[(slot + 1) % 3]);
            let side = crate::meshgen::predicates::orient2d_axis(a, b, *point, axis);
            if side / outward >= 0.0 {
                continue;
            }
            let (fa, fb) = (flat(a), flat(b));
            let length = ((fb.0 - fa.0).powi(2) + (fb.1 - fa.1).powi(2)).sqrt();
            if length <= 0.0 || side.abs() / length > weld {
                return Err("a point lies outside the face");
            }
        }
    }

    // --- Delaunay, seeded with the FACE itself ---
    //
    // **No super-triangle.** The usual trick wraps the points in a huge triangle and deletes
    // whatever touches it at the end, which is right only if that triangle is far enough away to
    // lose every in-circle test against the real points. "Far enough" is not a fixed multiple of
    // the span: a sliver triangle's circumradius grows as its height shrinks, and on a3 a face
    // 1e-2 across carried points 1e-7 apart, whose circumcircles have radius some 1e5 times the
    // face. At the customary 1000x span the super-triangle sat well inside them, so a corner
    // inserted late did not invalidate the outer triangles built before it, and the triangulation
    // came back covering a PENTAGON instead of the face - 220 of a3's 24,021 augmented faces,
    // 1,258 boundary leaks behind them (PLAN §6.39).
    //
    // None of that is needed here. Every point is already checked to lie inside the face, so the
    // face IS the convex hull and can be the initial triangulation. Coverage then holds by
    // construction rather than by a distance being large enough, and no test involves a point that
    // is not the caller's.
    // **A constraint that runs through a vertex is two constraints.** The flip recovery can never
    // produce an edge that passes through a third point - no triangulation has one - so a segment
    // whose interior contains a vertex of the face must be split there before recovery starts.
    // Measured on a6a: 216 of the 267 faces that failed to triangulate at all, and every one of
    // them a hanging node in the mesh (PLAN §6.32).
    let mut segments: Vec<[u32; 2]> = segments.to_vec();
    let mut split = 0usize;
    while split < segments.len() {
        let [a, b] = segments[split];
        let (p, q) = (points[a as usize], points[b as usize]);
        let along = q.sub(p);
        let len2 = along.dot(along);
        let through = if len2 > 0.0 {
            (0..points.len() as u32).find(|id| {
                if *id == a || *id == b {
                    return false;
                }
                let rel = points[*id as usize].sub(p);
                let t = rel.dot(along) / len2;
                let off = rel.sub(along.scale(t));
                off.dot(off) <= 1.0e-18 * len2 && (1.0e-9..=1.0 - 1.0e-9).contains(&t)
            })
        } else {
            None
        };
        match through {
            Some(id) => {
                segments[split] = [a, id];
                segments.push([id, b]);
            }
            None => split += 1,
        }
    }
    let segments = &segments[..];
    let work: &[Vec3] = points;
    let base = points.len() as u32;
    // The face's own corners, which the caller supplies among the points; without them there is no
    // hull to seed and the invariant this function rests on does not hold.
    let corner_at = |want: Vec3| -> Option<u32> {
        points
            .iter()
            .position(|p| p.x == want.x && p.y == want.y && p.z == want.z)
            .map(|slot| slot as u32)
    };
    let corners = [corner_at(face[0]), corner_at(face[1]), corner_at(face[2])];
    let (Some(c0), Some(c1), Some(c2)) = (corners[0], corners[1], corners[2]) else {
        return Err("the face's corners are not among its points");
    };
    let mut seed = [c0, c1, c2];
    if crate::meshgen::predicates::orient2d_axis(
        points[c0 as usize],
        points[c1 as usize],
        points[c2 as usize],
        axis,
    ) < 0.0
    {
        seed.swap(1, 2);
    }
    let mut tris: Vec<[u32; 3]> = vec![seed];
    // Which of the face's three edges each point lies on, as a bit per edge - a corner lies on two.
    // Relative to the edge's own length, which is the only scale at which "on it" means anything.
    let rim_of: Vec<u8> = points
        .iter()
        .map(|p| {
            let mut mask = 0u8;
            for slot in 0..3 {
                let (a, b) = (face[slot], face[(slot + 1) % 3]);
                let along = b.sub(a);
                let len2 = along.dot(along);
                if len2 <= 0.0 {
                    continue;
                }
                let rel = p.sub(a);
                let t = rel.dot(along) / len2;
                let off = rel.sub(along.scale(t));
                if off.dot(off) <= 1.0e-18 * len2 && (-1.0e-9..=1.0 + 1.0e-9).contains(&t) {
                    mask |= 1 << slot;
                }
            }
            mask
        })
        .collect();

    let mut order: Vec<u32> = (0..points.len() as u32)
        .filter(|id| *id != c0 && *id != c1 && *id != c2)
        .collect();
    order.sort_by_key(|id| keys[*id as usize]);
    order.dedup_by_key(|id| keys[*id as usize]);
    for id in order {
        let point = work[id as usize];
        // **Flooded from a seed, not filtered over the whole triangulation.** Bowyer-Watson's
        // cavity must be a connected, star-shaped region around the point: its boundary is then a
        // simple polygon and joining the point to each boundary edge retriangulates it exactly.
        // Taking every triangle whose circumcircle contains the point breaks that the moment one of
        // them is a sliver - a sliver's circumcircle is enormous, so a triangle on the far side of
        // the face joins the cavity, the cavity is no longer connected, and the "boundary" read off
        // it is two loops rather than one. The retriangulation then leaves a HOLE: on a3 the
        // triangles came back covering a pentagon instead of the face, 220 of 24,021 faces, and
        // every one of them handed both its owners an open boundary that the fan then coned into a
        // leak - 1,258 of them (PLAN §6.39).
        //
        // `delaunay_tets` has always flooded; this is the 2D half catching up with it.
        let inside = |at: usize| -> bool {
            let t = tris[at];
            crate::meshgen::predicates::incircle_axis(
                work[t[0] as usize],
                work[t[1] as usize],
                work[t[2] as usize],
                point,
                axis,
            ) > 0
        };
        let Some(seed) = (0..tris.len()).find(|at| inside(*at)) else {
            continue;
        };
        let mut cavity: Vec<usize> = Vec::new();
        let mut frontier = vec![seed];
        while let Some(at) = frontier.pop() {
            if cavity.contains(&at) {
                continue;
            }
            cavity.push(at);
            for other in 0..tris.len() {
                if cavity.contains(&other) || !share_an_edge(tris[at], tris[other]) {
                    continue;
                }
                if inside(other) {
                    frontier.push(other);
                }
            }
        }
        cavity.sort_unstable();
        if cavity.is_empty() {
            continue;
        }
        let mut carried: BTreeMap<[u32; 2], usize> = BTreeMap::new();
        for at in &cavity {
            for edge in tri_edges(tris[*at]) {
                *carried.entry(sorted_edge(edge)).or_insert(0) += 1;
            }
        }
        let mut next: Vec<[u32; 3]> = tris
            .iter()
            .enumerate()
            .filter(|(at, _)| !cavity.contains(at))
            .map(|(_, t)| *t)
            .collect();
        for at in &cavity {
            for edge in tri_edges(tris[*at]) {
                if carried.get(&sorted_edge(edge)).copied().unwrap_or(0) != 1 {
                    continue;
                }
                if edge[0] == id || edge[1] == id {
                    continue;
                }
                // **A triangle whose three points all lie on one edge of the face is skipped.**
                // Inserting a point that lies on a boundary edge puts that edge on the cavity's
                // rim; joining it to the point gives a triangle of no area, and dropping it is what
                // refines the rim from `(a,b)` into `(a,p)` and `(p,b)` - the two neighbouring new
                // triangles already carry those.
                //
                // **The test is membership of the edge, not a predicate on the triangle.** Asking
                // `orient2d` whether the three are collinear asks about a quantity of order 1e-19,
                // and a trace point that cut.rs has already placed ON an edge is only within
                // rounding of it: measured at 1.4e-17 off, which an exact predicate calls inside.
                // Each face would then decide for itself whether the point splits the rim - and the
                // two faces sharing that edge project along different axes and hold different other
                // points, so they decide differently and the boundary cracks. Membership is a
                // function of the EDGE, so they cannot (invariant J1).
                if (rim_of[edge[0] as usize] & rim_of[edge[1] as usize] & rim_of[id as usize]) != 0
                {
                    continue;
                }
                next.push([edge[0], edge[1], id]);
            }
        }
        tris = next;
    }
    if tris.is_empty() {
        return Err("the face triangulated to nothing");
    }

    // --- segment recovery by flipping (Anglada) ---
    for segment in segments {
        let (a, b) = (segment[0], segment[1]);
        if a == b || a >= base || b >= base {
            return Err("a segment names a point the face does not have");
        }
        let mut guard = 0usize;
        // **Never flip straight back.** The edge the last flip created may still cross the
        // segment and be the smallest crossing edge; flipping it restores the previous state
        // exactly and the loop cycles until the guard trips (a12 at an `auto` background: one
        // such face seeded the exclusion of 5,113 cells and a fifth of each body's volume). A run
        // that ever picked it never terminated, so skipping it changes no face that used to succeed.
        let mut recent: Option<[u32; 2]> = None;
        loop {
            if has_edge(&tris, a, b) {
                break;
            }
            let mut crossing: Vec<[u32; 2]> = Vec::new();
            for t in &tris {
                for edge in tri_edges(*t) {
                    let key = sorted_edge(edge);
                    if crossing.contains(&key) {
                        continue;
                    }
                    if crosses(key, [a, b], &work, axis) {
                        crossing.push(key);
                    }
                }
            }
            // Canonical order, so the flip sequence is a function of the geometry.
            crossing.sort_unstable();
            let Some(flipped) = crossing
                .iter()
                .filter(|edge| Some(**edge) != recent)
                .find_map(|edge| {
                    let created = opposite_edge(&tris, *edge);
                    flip_edge(&mut tris, *edge, &work, axis, &rim_of).then_some(created)
                })
            else {
                // Nothing crossing the segment can be flipped: every quad is non-convex, which for
                // a planar straight-line graph means the segment passes through a vertex. That is a
                // caller error - the point should have been supplied - not a geometry the flip
                // algorithm has to handle.
                return Err("a segment runs through a vertex and cannot be flipped to");
            };
            recent = flipped;
            guard += 1;
            if guard > tris.len() * tris.len() + 16 {
                return Err("the flip loop did not terminate");
            }
        }
    }

    // --- no triangle of no area ---
    //
    // **A point collinear with an edge INSIDE the face is split into it, not joined to it.** The rim
    // case is handled at insertion (`rim_of`), but a trace runs across the face as well: three trace
    // points on one chord, the middle one a rounding error off the line, and Bowyer-Watson joins it
    // to the outer two as a triangle of area 1e-17 x longest^2. Both cells then freeze that
    // triangle into their boundary, every tet on it is flat, §7.4 declines both and the whole-cell
    // fan leaves the curve node there without its body (reference case 3's `[V9]` node, face x = 0).
    // Such a triangle `(a, b, c)` with `b` on `ac` is removed with its neighbour `(a, c, d)` across
    // the long edge, which becomes `(a, b, d)` and `(b, c, d)` - the 2D ring split. The bound is the
    // one the segment split above already uses to call a point ON a segment (1e-9 of its length),
    // and the result is still a function of the face alone (J1). A degenerate triangle on the rim has
    // no neighbour and is left for the check below.
    let degenerate = |t: [u32; 3]| -> Option<(u32, u32, u32)> {
        let [p, q, r] = t.map(|id| points[id as usize]);
        let n = q.sub(p).cross(r.sub(p));
        let lengths = [(q.sub(p), 2usize), (r.sub(q), 0usize), (p.sub(r), 1usize)];
        let (long, apex) = lengths
            .iter()
            .map(|(d, apex)| (d.dot(*d), *apex))
            .fold((0.0f64, 0usize), |best, x| if x.0 > best.0 { x } else { best });
        if long <= 0.0 || n.dot(n).sqrt() > long * 1.0e-9 {
            return None;
        }
        Some((t[(apex + 1) % 3], t[apex], t[(apex + 2) % 3]))
    };
    // Every degenerate triangle is offered, in order, and the first one that can be split is: one
    // whose long edge borders ANOTHER degenerate triangle cannot be, and stopping there left a run
    // of collinear trace points half-repaired (a3 bg8 L0, face (356, 366, 438): 2367-2370 on the
    // cube's top edge, two triangles of area ~1e-15 x longest^2 frozen into cell 1713's boundary).
    for _round in 0..tris.len() {
        let mut done = false;
        let offered: Vec<(usize, (u32, u32, u32))> = tris
            .iter()
            .enumerate()
            .filter_map(|(at, t)| degenerate(*t).map(|abc| (at, abc)))
            .collect();
        for (at, (a, b, c)) in offered {
        let Some(other) = (0..tris.len()).find(|o| {
            *o != at && tris[*o].contains(&a) && tris[*o].contains(&c)
        }) else {
            continue;
        };
        let Some(d) = tris[other].iter().copied().find(|v| *v != a && *v != c) else { continue };
        let first = [a, b, d];
        let second = [b, c, d];
        let area = |t: [u32; 3]| {
            let [p, q, r] = t.map(|id| points[id as usize]);
            let n = q.sub(p).cross(r.sub(p));
            n.dot(n).sqrt()
        };
        if area(first) <= 0.0 || area(second) <= 0.0 || degenerate(first).is_some() || degenerate(second).is_some() {
            continue;
        }
        let (hi, lo) = (at.max(other), at.min(other));
        tris.remove(hi);
        tris.remove(lo);
        tris.push(first);
        tris.push(second);
        done = true;
        break;
        }
        if !done {
            break;
        }
    }

    // --- wind every triangle with the face ---
    let mut out: Vec<[u32; 3]> = Vec::with_capacity(tris.len());
    for t in tris {
        let (p, q, r) = (
            points[t[0] as usize],
            points[t[1] as usize],
            points[t[2] as usize],
        );
        let normal = q.sub(p).cross(r.sub(p));
        if normal.dot(normal) <= 0.0 {
            return Err("a triangle came out degenerate");
        }
        let mut t = t;
        if normal.dot(reference) < 0.0 {
            t.swap(1, 2);
        }
        let at = (0..3).min_by_key(|slot| t[*slot]).unwrap_or(0);
        out.push([t[at], t[(at + 1) % 3], t[(at + 2) % 3]]);
    }
    out.sort_unstable();
    out.dedup();
    Ok(out)
}

// AI-FUNC-SUMMARY: A triangle's three edges in order; returns them; side effects: none.
// AI-FUNC-SUMMARY: Whether two triangles share an edge; returns bool; side effects: none.
fn share_an_edge(a: [u32; 3], b: [u32; 3]) -> bool {
    a.iter().filter(|id| b.contains(id)).count() >= 2
}

fn tri_edges(t: [u32; 3]) -> [[u32; 2]; 3] {
    [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]]
}

// AI-FUNC-SUMMARY: An edge with its endpoints in ascending order; returns it; side effects: none.
fn sorted_edge(e: [u32; 2]) -> [u32; 2] {
    if e[0] <= e[1] { e } else { [e[1], e[0]] }
}

// AI-FUNC-SUMMARY: Whether some triangle carries the edge (a, b); returns bool; side effects: none.
fn has_edge(tris: &[[u32; 3]], a: u32, b: u32) -> bool {
    tris.iter()
        .any(|t| tri_edges(*t).iter().any(|e| sorted_edge(*e) == sorted_edge([a, b])))
}

// AI-FUNC-SUMMARY:
// Purpose: Whether two segments cross properly — sharing an endpoint does not count.
// Inputs: the two edges as index pairs, the point table, and the projection axis.
// Returns: bool.
// Side effects: None.
// Notes: Proper crossing only. Touching at an endpoint is how a segment meets the edges of the
//   triangles it ends in, and treating that as a crossing would put those edges on the flip list
//   forever.
fn crosses(e: [u32; 2], f: [u32; 2], points: &[Vec3], axis: crate::meshgen::predicates::ProjectionAxis) -> bool {
    if e.iter().any(|id| f.contains(id)) {
        return false;
    }
    let at = |id: u32| points[id as usize];
    let side = |p: u32, q: u32, r: u32| {
        crate::meshgen::predicates::orient2d_axis(at(p), at(q), at(r), axis)
    };
    let (d1, d2) = (side(e[0], e[1], f[0]), side(e[0], e[1], f[1]));
    let (d3, d4) = (side(f[0], f[1], e[0]), side(f[0], f[1], e[1]));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

// AI-FUNC-SUMMARY: The edge a flip of `edge` would create - its two triangles' apexes, sorted - or None when it is not shared by exactly two; side effects: none.
fn opposite_edge(tris: &[[u32; 3]], edge: [u32; 2]) -> Option<[u32; 2]> {
    let mut apexes = tris
        .iter()
        .filter(|t| tri_edges(**t).iter().any(|e| sorted_edge(*e) == edge))
        .filter_map(|t| t.iter().copied().find(|id| !edge.contains(id)));
    let (e, f) = (apexes.next()?, apexes.next()?);
    (apexes.next().is_none() && e != f).then(|| sorted_edge([e, f]))
}

// AI-FUNC-SUMMARY:
// Purpose: Flip one interior edge, if the quad around it is convex.
// Inputs: the triangles (modified in place), the edge, the point table and the projection axis.
// Returns: whether the flip happened.
// Side effects: Replaces the two triangles sharing the edge with the two across the other diagonal.
// Notes: A non-convex quad cannot be flipped without inverting a triangle, so it is left alone and
//   the caller tries another edge - which is what makes Anglada's loop terminate rather than thrash.
//   Nor is a flip taken whose new triangle has all three corners on one edge of the face
//   (`rim_of`, the face's rim mask): that triangle has no area, however the rounding reads it.
fn flip_edge(
    tris: &mut Vec<[u32; 3]>,
    edge: [u32; 2],
    points: &[Vec3],
    axis: crate::meshgen::predicates::ProjectionAxis,
    rim_of: &[u8],
) -> bool {
    let carrying: Vec<usize> = (0..tris.len())
        .filter(|at| tri_edges(tris[*at]).iter().any(|e| sorted_edge(*e) == edge))
        .collect();
    if carrying.len() != 2 {
        return false;
    }
    let apex = |t: [u32; 3]| -> Option<u32> {
        t.iter().copied().find(|id| !edge.contains(id))
    };
    let (Some(e), Some(f)) = (apex(tris[carrying[0]]), apex(tris[carrying[1]])) else {
        return false;
    };
    if e == f {
        return false;
    }
    let at = |id: u32| points[id as usize];
    let side = |p: u32, q: u32, r: u32| {
        crate::meshgen::predicates::orient2d_axis(at(p), at(q), at(r), axis)
    };
    // Convex exactly when the old diagonal's endpoints straddle the new one.
    if side(e, f, edge[0]) * side(e, f, edge[1]) >= 0.0 {
        return false;
    }
    // **No flip may lay a triangle along one edge of the face.** Points a trace put on a rim are
    // collinear only to rounding, so a quad with three of them passes the convexity test and the
    // flip emits a triangle of no area - a12's face (6675, 5888, 6698), whose edge lies in the
    // cube's top plane and carries 40 trace points, came out with two, and the cell beside it
    // could not close its boundary. Membership is the rim mask, a function of the edge (J1).
    let on_one_rim = |p: u32, q: u32, r: u32| (rim_of[p as usize] & rim_of[q as usize] & rim_of[r as usize]) != 0;
    if on_one_rim(e, f, edge[0]) || on_one_rim(e, f, edge[1]) {
        return false;
    }
    let (first, second) = (carrying[0].max(carrying[1]), carrying[0].min(carrying[1]));
    tris.remove(first);
    tris.remove(second);
    tris.push([e, f, edge[0]]);
    tris.push([f, e, edge[1]]);
    true
}

// AI-FUNC-SUMMARY:
// Purpose: Tetrahedralise one cell so that its frozen boundary and its surface facets are both
//   faces of the result — `SPEC_meshgen_geometry.md` §7.4's constrained tetrahedralisation.
// Inputs: the points and keys, the frozen boundary triangulation, and the constraint facets as
//   polygons of point indices.
// Returns: the tets, or the named reason the cell could not be meshed this way.
// Side effects: None — it adds no points, so §7.4's Steiner rule is satisfied vacuously.
// Notes: **This lands the VERIFYING half of recovery and refuses the rest, deliberately.** §7.4
//   permits Steiner points off the constraints, and recovering a missing constraint by flips or by
//   insertion is a large machine. Building it before knowing how often the plain Delaunay already
//   respects the constraints would be guessing at the size of the problem — the same mistake the
//   plane-driven route made twice (PLAN §6.24, §6.26). So this checks, and reports which check
//   failed, and the refusal histogram on real cells is what says whether a recovery machine is
//   needed and which kind.
//
//   Two constraints, and they fail differently. The **boundary** is frozen by J1, so the
//   tetrahedralisation's own outer faces must be exactly the triangles handed in — not merely cover
//   the same region, since a neighbour holding the other triangulation of the same quad is a crack.
//   A **facet** need only be a union of faces, because how it is triangulated is this cell's own
//   business; that is checked by area, which is the only test that catches both a facet the mesh
//   cuts through and one it covers twice.
//
//   The Delaunay of the vertex set fills their convex hull, and the cell is a tet with its corners
//   among the points, so "fills the cell" needs no separate check.
// AI-FUNC-SUMMARY:
// Purpose: Remove one edge from a tetrahedralisation by retriangulating the fan around it.
// Inputs: the tets, the points, and the edge as a node pair.
// Returns: the replacement tets, or None when no valid retriangulation exists.
// Side effects: None.
// Notes: The fan around a hull edge is an open strip whose link is a path from one hull
//   face's apex to the other's. Closing that path with the edge the flip creates gives a
//   polygon; every triangulation of it yields tets `(triangle, c)` and `(triangle, d)`,
//   and the triangulation is chosen by a dynamic program that only accepts triangles with
//   `c` and `d` strictly on opposite sides - which is what makes both tets non-degenerate
//   and interior. With a fan of two this is the ordinary 2-2 flip; the general case is the
//   reason a fan of three or more is recoverable at all.
fn remove_edge(
    tets: &[[u32; 4]],
    points: &[Vec3],
    edge: [u32; 2],
) -> Result<Vec<[u32; 4]>, &'static str> {
    let fan: Vec<usize> = tets
        .iter()
        .enumerate()
        .filter(|(_, tet)| tet.contains(&edge[0]) && tet.contains(&edge[1]))
        .map(|(at, _)| at)
        .collect();
    let added = remove_edge_local(tets, &fan, points, edge)?;
    Ok(replace_tets(tets, &fan, added))
}

// AI-FUNC-SUMMARY: The tets `tets` keeps when the ascending indices `removed` are replaced by `added`, in `remove_edge`/`flip_two_three`'s own order; returns the new list; side effects: none.
fn replace_tets(tets: &[[u32; 4]], removed: &[usize], added: Vec<[u32; 4]>) -> Vec<[u32; 4]> {
    let mut out: Vec<[u32; 4]> = Vec::with_capacity(tets.len() + added.len());
    for (at, tet) in tets.iter().enumerate() {
        if !removed.contains(&at) {
            out.push(*tet);
        }
    }
    out.extend(added);
    out
}

// AI-FUNC-SUMMARY:
// Purpose: `remove_edge` without the scan and the copy: the tets that replace the edge's fan.
// Inputs: the tets, the fan (every tet carrying the edge, ascending index), the points, the edge.
// Returns: the replacement tets in `remove_edge`'s order, or its refusal.
// Side effects: None.
// Notes: A search that tries many removals and keeps one (`improve_dihedral`) finds the fan from an
//   index and copies the whole cell only for the move it keeps (plan LS-7).
fn remove_edge_local(
    tets: &[[u32; 4]],
    fan: &[usize],
    points: &[Vec3],
    edge: [u32; 2],
) -> Result<Vec<[u32; 4]>, &'static str> {
    let (c, d) = (edge[0], edge[1]);
    let mut link: BTreeMap<u32, smallvec::SmallVec<[u32; 2]>> = BTreeMap::new();
    for at in fan.iter().copied() {
        let tet = &tets[at];
        let rest: Vec<u32> = tet.iter().copied().filter(|x| *x != c && *x != d).collect();
        if rest.len() != 2 {
            return Err("a tet on the edge has the wrong shape");
        }
        link.entry(rest[0]).or_default().push(rest[1]);
        link.entry(rest[1]).or_default().push(rest[0]);
    }
    if fan.len() < 2 {
        return Err("only one tet carries the edge");
    }
    // **Two ends means an open strip (a hull edge); no ends means a closed ring (an interior one).**
    // Both are the same operation on the same polygon - the link, closed by the edge the removal
    // creates - and the only difference is where the walk starts. An open fan of n tets has a link
    // of n+1 vertices and becomes 2(n-1) tets; a closed ring of n has a link of n and becomes
    // 2(n-2), which at n = 3 is the ordinary 3-2 flip. Boundary recovery only ever needed the first;
    // recovering a facet's edges needs the second, because the segment to be recovered runs through
    // the interior.
    let ends: Vec<u32> = link
        .iter()
        .filter(|(_, next)| next.len() == 1)
        .map(|(node, _)| *node)
        .collect();
    let closed = ends.is_empty() && link.values().all(|next| next.len() == 2);
    if ends.len() != 2 && !closed {
        return Err("the link is neither an open strip nor a closed ring");
    }
    let start = if closed {
        match link.keys().next() {
            Some(k) => *k,
            None => return Err("the link is empty"),
        }
    } else {
        ends[0]
    };
    let mut path: Vec<u32> = vec![start];
    let mut seen: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    seen.insert(start);
    loop {
        let Some(last) = path.last().copied() else {
            return Err("the link walk ran out");
        };
        let previous = if path.len() >= 2 { Some(path[path.len() - 2]) } else { None };
        let Some(neighbours) = link.get(&last) else {
            return Err("the link walk ran out");
        };
        let Some(next) = neighbours.iter().copied().find(|x| Some(*x) != previous) else {
            break;
        };
        if next == start {
            break;
        }
        if !seen.insert(next) {
            return Err("the link repeats a vertex");
        }
        path.push(next);
        if !closed && next == ends[1] {
            break;
        }
    }
    let want = if closed { fan.len() } else { fan.len() + 1 };
    if path.len() != want || path.len() < 3 {
        return Err("the link does not close into a polygon");
    }
    let n = path.len();
    let (pc, pd) = (points[c as usize], points[d as usize]);
    // A triangle is usable only if `c` and `d` fall strictly on opposite sides of it: then both
    // `(triangle, c)` and `(triangle, d)` are non-degenerate and lie on the two sides the fan
    // already occupies, so the pair covers the fan's region and nothing else. The score is the
    // rounder of the two tets it makes, measured as volume over longest edge cubed - scale-free, so
    // it means the same thing in a cell of any size.
    let score = |i: usize, k: usize, j: usize| -> f64 {
        let t = [
            points[path[i] as usize],
            points[path[k] as usize],
            points[path[j] as usize],
        ];
        let sc = crate::meshgen::predicates::orient3d_filtered(t[0], t[1], t[2], pc).0;
        let sd = crate::meshgen::predicates::orient3d_filtered(t[0], t[1], t[2], pd).0;
        if sc == 0 || sd == 0 || sc == sd {
            return f64::NEG_INFINITY;
        }
        let mut worst = f64::INFINITY;
        for apex in [pc, pd] {
            let p = [t[0], t[1], t[2], apex];
            let volume = p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0])).abs() / 6.0;
            let mut longest = 0.0f64;
            for a in 0..4 {
                for b in a + 1..4 {
                    let d = p[b].sub(p[a]);
                    longest = longest.max(d.dot(d).sqrt());
                }
            }
            worst = worst.min(volume / longest.powi(3).max(f64::MIN_POSITIVE));
        }
        worst
    };
    // **Max-min over the whole retriangulation, not the first split that works.** Every feasible
    // triangulation is equally correct, so choosing among them is free - and taking the first one
    // costs real quality: recovery flips quads that are coplanar only to rounding, so a careless
    // split makes a tet whose volume underflows in double even though its exact orientation is
    // positive. `[V1]` reads that as a negative volume, and it went 3 -> 7 before this.
    // `choice[i][j]` is the apex splitting the sub-polygon `path[i..=j]`, `usize::MAX` infeasible.
    let mut choice = vec![vec![usize::MAX; n]; n];
    let mut value = vec![vec![f64::NEG_INFINITY; n]; n];
    for i in 0..n - 1 {
        choice[i][i + 1] = i;
        value[i][i + 1] = f64::INFINITY;
    }
    for span in 2..n {
        for i in 0..n - span {
            let j = i + span;
            for k in i + 1..j {
                if choice[i][k] == usize::MAX || choice[k][j] == usize::MAX {
                    continue;
                }
                let here = score(i, k, j).min(value[i][k]).min(value[k][j]);
                if here > value[i][j] {
                    value[i][j] = here;
                    choice[i][j] = k;
                }
            }
        }
    }
    if choice[0][n - 1] == usize::MAX || !value[0][n - 1].is_finite() {
        return Err("the link polygon has no valid triangulation");
    }
    let mut triangles: Vec<(usize, usize, usize)> = Vec::new();
    let mut stack = vec![(0usize, n - 1)];
    while let Some((i, j)) = stack.pop() {
        if j <= i + 1 {
            continue;
        }
        let k = choice[i][j];
        triangles.push((i, k, j));
        stack.push((i, k));
        stack.push((k, j));
    }
    // **The replacement must occupy exactly the region it replaces, and that is checked, not
    // assumed.** The per-triangle test only asks that `c` and `d` fall either side; for an open fan
    // that is enough, but a closed ring's link polygon can be non-convex, and then a triangulation
    // the test admits can carry tets outside the fan. The two consequences are a hole and an
    // overlap, and both show up as nodes sitting on faces they are not vertices of - 33 hanging
    // nodes on a6a, where there had been none (PLAN §6.44). So: the boundary of the removed region
    // and the boundary of the added one must be the same set of faces, and the volumes must agree.
    let region_boundary = |group: &[[u32; 4]]| -> std::collections::BTreeSet<[u32; 3]> {
        let mut count: BTreeMap<[u32; 3], usize> = BTreeMap::new();
        for tet in group {
            for face in tet_faces(*tet) {
                let mut key = face;
                key.sort_unstable();
                *count.entry(key).or_insert(0) += 1;
            }
        }
        count
            .into_iter()
            .filter(|(_, n)| *n == 1)
            .map(|(face, _)| face)
            .collect()
    };
    let volume_of = |group: &[[u32; 4]]| -> f64 {
        group
            .iter()
            .map(|t| {
                let p = [
                    points[t[0] as usize],
                    points[t[1] as usize],
                    points[t[2] as usize],
                    points[t[3] as usize],
                ];
                p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0])).abs() / 6.0
            })
            .sum()
    };
    let removed: Vec<[u32; 4]> = fan.iter().map(|at| tets[*at]).collect();
    let mut added: Vec<[u32; 4]> = Vec::with_capacity(triangles.len() * 2);
    for (i, k, j) in triangles {
        let t = [path[i], path[k], path[j]];
        for apex in [c, d] {
            let mut piece = [t[0], t[1], t[2], apex];
            match crate::meshgen::predicates::orient3d_filtered(
                points[piece[0] as usize],
                points[piece[1] as usize],
                points[piece[2] as usize],
                points[piece[3] as usize],
            )
            .0
            {
                0 => return Err("a replacement tet is degenerate"),
                s if s < 0 => piece.swap(0, 1),
                _ => {}
            }
            added.push(piece);
        }
    }
    // The boundary test applies to an INTERIOR edge only. Removing one leaves the fan's boundary
    // faces `(c, vi, vi+1)` and `(d, vi, vi+1)` exactly where they were, so any change is the
    // triangulation escaping the region. Removing a HULL edge deliberately retriangulates the two
    // faces on the hull - that is the whole operation boundary recovery needs - so the same test
    // there would forbid the thing it is for.
    if closed && region_boundary(&removed) != region_boundary(&added) {
        return Err("the replacement does not cover the same region");
    }
    let (before, after) = (volume_of(&removed), volume_of(&added));
    if (before - after).abs() > before.max(after) * 1.0e-9 {
        return Err("the replacement does not preserve the volume");
    }
    Ok(added)
}

// AI-FUNC-SUMMARY:
// Purpose: The 2-3 flip - replace the two tets sharing an interior face with three sharing a new edge.
// Inputs: the tets, the points, and the shared face.
// Returns: the replacement tets, or None when the flip is not valid there.
// Side effects: None.
// Notes: **The inverse of edge removal, and the move the recovery was missing.** `remove_edge`
//   only ever takes edges away; a hull that stalls one or two faces short of the prescribed
//   boundary usually needs one put in, and on a6a *every* cell in that class stalls at one or two
//   faces (PLAN §6.48). Validity is the same question as everywhere else here: the three new tets
//   must each be non-degenerate and must together occupy exactly what the two replaced, which is
//   checked rather than argued.
fn flip_two_three(tets: &[[u32; 4]], points: &[Vec3], face: [u32; 3]) -> Option<Vec<[u32; 4]>> {
    let carriers: Vec<usize> = tets
        .iter()
        .enumerate()
        .filter(|(_, tet)| face.iter().all(|id| tet.contains(id)))
        .map(|(at, _)| at)
        .collect();
    let added = flip_two_three_local(tets, &carriers, points, face)?;
    Some(replace_tets(tets, &carriers, added))
}

// AI-FUNC-SUMMARY: `flip_two_three` without the scan and the copy: the three tets replacing the face's two carriers (ascending indices); returns them in its order, or None where it refuses; side effects: none.
fn flip_two_three_local(
    tets: &[[u32; 4]],
    carriers: &[usize],
    points: &[Vec3],
    face: [u32; 3],
) -> Option<Vec<[u32; 4]>> {
    if carriers.len() != 2 {
        return None;
    }
    let apex = |at: usize| -> Option<u32> {
        tets[at].iter().copied().find(|id| !face.contains(id))
    };
    let (d, e) = (apex(carriers[0])?, apex(carriers[1])?);
    if d == e {
        return None;
    }
    let mut added: Vec<[u32; 4]> = Vec::with_capacity(3);
    for slot in 0..3 {
        let (x, y) = (face[slot], face[(slot + 1) % 3]);
        let mut piece = [x, y, d, e];
        match crate::meshgen::predicates::orient3d_filtered(
            points[piece[0] as usize],
            points[piece[1] as usize],
            points[piece[2] as usize],
            points[piece[3] as usize],
        )
        .0
        {
            0 => return None,
            s if s < 0 => piece.swap(0, 1),
            _ => {}
        }
        added.push(piece);
    }
    let removed = [tets[carriers[0]], tets[carriers[1]]];
    let boundary_of = |group: &[[u32; 4]]| -> std::collections::BTreeSet<[u32; 3]> {
        let mut count: BTreeMap<[u32; 3], usize> = BTreeMap::new();
        for tet in group {
            for f in tet_faces(*tet) {
                let mut key = f;
                key.sort_unstable();
                *count.entry(key).or_insert(0) += 1;
            }
        }
        count.into_iter().filter(|(_, n)| *n == 1).map(|(f, _)| f).collect()
    };
    let volume_of = |group: &[[u32; 4]]| -> f64 {
        group
            .iter()
            .map(|t| {
                let p = [
                    points[t[0] as usize],
                    points[t[1] as usize],
                    points[t[2] as usize],
                    points[t[3] as usize],
                ];
                p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0])).abs() / 6.0
            })
            .sum()
    };
    if boundary_of(&removed) != boundary_of(&added) {
        return None;
    }
    let (before, after) = (volume_of(&removed), volume_of(&added));
    if (before - after).abs() > before.max(after) * 1.0e-9 {
        return None;
    }
    Some(added)
}

// AI-FUNC-SUMMARY:
// Purpose: Flip a tetrahedralisation's hull until it carries a prescribed boundary.
// Inputs: the tets, the points, and the frozen boundary as sorted node triples.
// Returns: the recovered tets, or None when some prescribed edge cannot be recovered.
// Side effects: None.
// Notes: The cell's region is a convex tet, so a boundary that uses only hull nodes covers
//   the same surface as the hull and differs from it only in how each planar facet is split
//   - measured on a6a, where every one of 2,028 declines was of that kind and none was a
//   node off the hull. Recovery is then 2D edge recovery per facet: for a prescribed edge
//   the hull lacks, remove a hull edge that properly crosses it. Each removal strictly
//   reduces the number of hull edges crossing that prescribed edge, which is what makes the
//   loop terminate rather than merely usually stop.
fn recover_boundary(
    tets: &[[u32; 4]],
    points: &[Vec3],
    frozen: &std::collections::BTreeSet<[u32; 3]>,
) -> Result<Vec<[u32; 4]>, &'static str> {
    let faces_of = |tets: &[[u32; 4]]| -> BTreeMap<[u32; 3], usize> {
        let mut carried: BTreeMap<[u32; 3], usize> = BTreeMap::new();
        for tet in tets {
            for face in tet_faces(*tet) {
                let mut key = face;
                key.sort_unstable();
                *carried.entry(key).or_insert(0) += 1;
            }
        }
        carried
    };
    // **Progress is (wrong faces, wrong hull edges), compared lexicographically.** Two
    // triangulations of one planar hexagon on a cell face differ in four faces, and going from one
    // to the other takes two or three diagonal flips during which the count of wrong FACES does not
    // move - so a search accepting only a lower face count stalls on every such cell (all 54 of
    // a1's "none brought the hull closer" on the checkerboard lattice: 6 coplanar nodes, 4 extra
    // against 4 wanted). A flip that replaces a diagonal the boundary does not have with one it
    // does lowers the second count while holding the first, and the pair still strictly decreases,
    // so the loop still terminates.
    let mut frozen_edge_set: std::collections::BTreeSet<[u32; 2]> =
        std::collections::BTreeSet::new();
    for face in frozen {
        for slot in 0..3 {
            let (x, y) = (face[slot], face[(slot + 1) % 3]);
            frozen_edge_set.insert(if x <= y { [x, y] } else { [y, x] });
        }
    }
    let wrong = |tets: &[[u32; 4]]| -> (usize, usize) {
        let carried = faces_of(tets);
        let hull: std::collections::BTreeSet<[u32; 3]> = carried
            .iter()
            .filter(|(_, n)| **n == 1)
            .map(|(face, _)| *face)
            .collect();
        let mut edges: std::collections::BTreeSet<[u32; 2]> = std::collections::BTreeSet::new();
        for face in &hull {
            for slot in 0..3 {
                let (x, y) = (face[slot], face[(slot + 1) % 3]);
                edges.insert(if x <= y { [x, y] } else { [y, x] });
            }
        }
        let wrong_edges = edges.difference(&frozen_edge_set).count();
        (hull.symmetric_difference(frozen).count(), wrong_edges)
    };
    let mut tets = tets.to_vec();
    let mut mismatch = wrong(&tets);
    // Every step strictly reduces the pair above, so the budget is a bound on a decreasing
    // quantity rather than a guess at how long a `loop` might run.
    for _round in 0..(mismatch.0 + mismatch.1).max(1) * 8 {
        if mismatch.0 == 0 {
            return Ok(tets);
        }
        let carried = faces_of(&tets);
        let hull: std::collections::BTreeSet<[u32; 3]> = carried
            .iter()
            .filter(|(_, n)| **n == 1)
            .map(|(face, _)| *face)
            .collect();

        // **Shaving, which is what the nearly-flat quads need.** A face of the cell carries points
        // that are only within rounding of its plane - 1.7e-14 of the shortest edge, measured - and
        // `delaunay_tets` decides coplanarity with an exact predicate. So a quad the frozen
        // boundary splits one way and the hull splits the other is not a flat quad at all but a
        // real, microscopic tet (orient3d = -1.4e-22 on a6a's first failing cell), and the two
        // boundaries bound genuinely different regions: the hull takes the convex side and the
        // frozen boundary the other. No flip crosses that gap, because a flip preserves volume.
        //
        // A tet every one of whose faces is either a hull face the frozen boundary does NOT want,
        // or a face it does, lies outside the frozen region: deleting it removes only unwanted hull
        // faces and exposes only wanted ones. That is the operation, and it is exact - no tolerance
        // decides it, only membership.
        let shave = (0..tets.len()).find(|at| {
            let mut removes = 0usize;
            for face in tet_faces(tets[*at]) {
                let mut key = face;
                key.sort_unstable();
                if frozen.contains(&key) {
                    continue;
                }
                if hull.contains(&key) {
                    removes += 1;
                    continue;
                }
                return false;
            }
            removes > 0
        });
        if let Some(at) = shave {
            let mut next = tets.clone();
            next.remove(at);
            let after = wrong(&next);
            if after < mismatch {
                tets = next;
                mismatch = after;
                continue;
            }
        }

        // **Then the flips.** A hull edge the frozen boundary does not want is a candidate; the one
        // that is taken is the first, in key order, whose removal leaves fewer hull faces wrong.
        // Selecting by the outcome rather than by an in-plane crossing test is what lets a quad
        // that is coplanar only to rounding be flipped at all - and it is the progress measure that
        // makes the loop terminate, so nothing is lost by dropping the geometric test.
        let mut frozen_edges: std::collections::BTreeSet<[u32; 2]> =
            std::collections::BTreeSet::new();
        for face in frozen {
            for slot in 0..3 {
                let (x, y) = (face[slot], face[(slot + 1) % 3]);
                frozen_edges.insert(if x <= y { [x, y] } else { [y, x] });
            }
        }
        let mut hull_edges: std::collections::BTreeSet<[u32; 2]> =
            std::collections::BTreeSet::new();
        for face in &hull {
            for slot in 0..3 {
                let (x, y) = (face[slot], face[(slot + 1) % 3]);
                hull_edges.insert(if x <= y { [x, y] } else { [y, x] });
            }
        }
        let mut moved = false;
        // Why each candidate failed, so the refusal can say whether the removal was impossible or
        // merely unhelpful. Those want different work: the first is a gap in `remove_edge`, the
        // second a gap in the search.
        let (mut refused, mut unhelpful) = (0usize, 0usize);
        let mut why: Option<&'static str> = None;
        for edge in hull_edges.iter().filter(|e| !frozen_edges.contains(*e)) {
            let next = match remove_edge(&tets, points, *edge) {
                Ok(next) => next,
                Err(reason) => {
                    // **A refused removal may be one enabling flip away.** A convex planar quad on
                    // a cell face whose hull diagonal carries a fan of three tets has a four-point
                    // link that no triangulation splits with the diagonal's ends strictly on both
                    // sides - on a6a every one of 1,900 such refusals was a strictly convex quad
                    // with a fan of three or four. A 2-3 flip on an interior face of the fan
                    // shrinks it without touching the hull, which is why the search never takes it
                    // alone; followed by the removal it is a composite move that does lower the
                    // measure. Faces in key order, first success taken.
                    let mut composite = None;
                    for (face, count) in carried.iter() {
                        if *count != 2 || !face.contains(&edge[0]) || !face.contains(&edge[1]) {
                            continue;
                        }
                        let Some(flipped) = flip_two_three(&tets, points, *face) else { continue };
                        if let Ok(removed) = remove_edge(&flipped, points, *edge) {
                            composite = Some(removed);
                            break;
                        }
                    }
                    match composite {
                        Some(next) => next,
                        None => {
                            refused += 1;
                            why = Some(reason);
                            continue;
                        }
                    }
                }
            };
            let after = wrong(&next);
            if after < mismatch {
                tets = next;
                mismatch = after;
                moved = true;
                break;
            }
            unhelpful += 1;
        }
        if !moved {
            let interior: Vec<[u32; 3]> = carried
                .iter()
                .filter(|(_, n)| **n == 2)
                .map(|(face, _)| *face)
                .collect();
            for face in interior {
                let Some(next) = flip_two_three(&tets, points, face) else { continue };
                let after = wrong(&next);
                if after < mismatch {
                    tets = next;
                    mismatch = after;
                    moved = true;
                    break;
                }
            }
        }
        if !moved {
            // **Which way the hull is wrong, because the two want opposite operations.** The hull
            // and the frozen boundary cover the same nodes, so their disagreement is either faces
            // the hull HAS that the boundary does not want - the hull is too big, and shaving is
            // the operation - or faces the boundary WANTS that the hull has not got, where the
            // hull is too small and nothing can be shaved off. Reporting "no flip" for both puts a
            // class the shave was built for and a class it can never touch under one name, and on
            // a6a that name carries 61.2 % of all the interface area the gated path strands
            // (PLAN §6.48).
            // Both directions are non-empty on every declining cell measured, so neither shaving
            // alone nor adding alone is the missing operation. What is left to ask is HOW FAR the
            // two are apart when the search stalls: a mismatch of one or two faces is a local
            // configuration the flip set does not happen to cover, while a mismatch of dozens means
            // the recovery never got started and the fault is upstream of it.
            let extra = hull.difference(frozen).count();
            let wanted = frozen.difference(&hull).count();
            // Print-only: the stalled disagreement - its size, its node set, and whether every
            // disagreeing face lies in one plane (a flat boundary region split two ways) or not.
            if diag_on("RUSTMSPT_HULL_DIAG") {
                let faces: Vec<[u32; 3]> = hull
                    .difference(frozen)
                    .chain(frozen.difference(&hull))
                    .copied()
                    .collect();
                let mut nodes: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
                for f in &faces {
                    nodes.extend(f.iter().copied());
                }
                let p0 = points[faces[0][0] as usize];
                let n = points[faces[0][1] as usize]
                    .sub(p0)
                    .cross(points[faces[0][2] as usize].sub(p0));
                let nl = n.dot(n).sqrt();
                let span = nodes
                    .iter()
                    .map(|v| points[*v as usize].sub(p0))
                    .map(|d| d.dot(d).sqrt())
                    .fold(0.0f64, f64::max);
                let off = nodes
                    .iter()
                    .map(|v| (n.dot(points[*v as usize].sub(p0)) / nl).abs())
                    .fold(0.0f64, f64::max);
                let ex: Vec<[u32; 3]> = hull.difference(frozen).copied().collect();
                let wa: Vec<[u32; 3]> = frozen.difference(&hull).copied().collect();
                if ex.len() == 2 && wa.len() == 2 {
                    let shared = |f: &[[u32; 3]]| -> Vec<u32> {
                        f[0].iter().copied().filter(|x| f[1].contains(x)).collect()
                    };
                    let (cd, ab) = (shared(&ex), shared(&wa));
                    if cd.len() == 2 && ab.len() == 2 {
                        let q = |i: u32| points[i as usize];
                        let lift = q(cd[0]).add(n.scale(1.0 / nl));
                        let side = |p: u32, l0: u32, l1: u32| {
                            let l = q(l0);
                            let m = q(l1);
                            let up = l.add(n.scale(1.0 / nl));
                            let _ = lift;
                            crate::meshgen::predicates::orient3d_filtered(l, m, up, q(p)).0
                        };
                        let fan = tets.iter().filter(|t| t.contains(&cd[0]) && t.contains(&cd[1])).count();
                        let len = |x: u32, y: u32| {
                            let d = q(y).sub(q(x));
                            d.dot(d).sqrt()
                        };
                        eprintln!(
                            "[HULL-QUAD] a,b vs cd: {} {} | c,d vs ab: {} {} | fan {} | |cd| {:.3e} |ab| {:.3e}",
                            side(ab[0], cd[0], cd[1]),
                            side(ab[1], cd[0], cd[1]),
                            side(cd[0], ab[0], ab[1]),
                            side(cd[1], ab[0], ab[1]),
                            fan,
                            len(cd[0], cd[1]),
                            len(ab[0], ab[1])
                        );
                    }
                }
                eprintln!(
                    "[HULL-DIAG] extra {} wanted {} nodes {} off-plane/span {:.3e} refused {} unhelpful {} why {:?} extra {:?} wanted {:?}",
                    extra, wanted, nodes.len(), off / span.max(1e-300), refused, unhelpful, why, ex, wa
                );
            }
            return Err(if refused == 0 && unhelpful == 0 {
                "no hull edge is a candidate for removal at all"
            } else if refused > 0 && unhelpful == 0 {
                // The last refusal reason stands for the class: with every candidate refused it is
                // the operation that is missing, not the choice among candidates.
                why.unwrap_or("every removable hull edge was refused by the fan retriangulation")
            } else if refused == 0 {
                "every hull edge removed cleanly and none brought the hull closer"
            } else {
                "some hull edges refuse to be removed and the rest do not help"
            });
        }
    }
    if mismatch.0 == 0 {
        return Ok(tets);
    }
    Err("boundary recovery did not converge")
}

// AI-FUNC-SUMMARY:
// Purpose: Whether an open segment properly crosses a triangle's interior.
// Inputs: the segment's ends and the triangle's three vertices.
// Returns: true only for a transversal crossing - touching a vertex, an edge or the plane is not one.
// Side effects: None.
// Notes: Exact throughout. The segment must straddle the triangle's plane strictly, and the three
//   `orient3d` values that place the segment's line against the triangle's edges must agree in sign,
//   which is the standard segment-triangle test written so that every degeneracy answers "no"
//   rather than guessing.
fn segment_crosses_triangle(a: Vec3, b: Vec3, p: Vec3, q: Vec3, r: Vec3) -> bool {
    let o = |w: Vec3, x: Vec3, y: Vec3, z: Vec3| {
        crate::meshgen::predicates::orient3d_filtered(w, x, y, z).0
    };
    let (sa, sb) = (o(p, q, r, a), o(p, q, r, b));
    if sa == 0 || sb == 0 || sa == sb {
        return false;
    }
    let (d1, d2, d3) = (o(a, b, p, q), o(a, b, q, r), o(a, b, r, p));
    d1 != 0 && d1 == d2 && d2 == d3
}

// AI-FUNC-SUMMARY:
// Purpose: The faces of a tetrahedralisation whose interiors a segment properly crosses.
// Inputs: the tets, the points, and the segment's two nodes.
// Returns: the crossed faces, deduplicated and in key order.
// Side effects: None.
// Notes: This is the progress measure segment recovery runs on: a segment is an edge of the mesh
//   exactly when nothing crosses it, so a flip that reduces this count has moved towards recovering
//   it and one that does not has not. Counting FACES rather than tets makes the measure independent
//   of how the region either side happens to be filled.
fn crossed_faces(tets: &[[u32; 4]], points: &[Vec3], a: u32, b: u32) -> Vec<[u32; 3]> {
    let (pa, pb) = (points[a as usize], points[b as usize]);
    let mut out: std::collections::BTreeSet<[u32; 3]> = std::collections::BTreeSet::new();
    for tet in tets {
        for face in tet_faces(*tet) {
            if face.contains(&a) || face.contains(&b) {
                continue;
            }
            let mut key = face;
            key.sort_unstable();
            if out.contains(&key) {
                continue;
            }
            if segment_crosses_triangle(
                pa,
                pb,
                points[face[0] as usize],
                points[face[1] as usize],
                points[face[2] as usize],
            ) {
                out.insert(key);
            }
        }
    }
    out.into_iter().collect()
}

// AI-FUNC-SUMMARY:
// Purpose: Make one segment an edge of the tetrahedralisation by removing what crosses it.
// Inputs: the tets, the points, the segment, and the edges that must not be removed.
// Returns: the recovered tets, or None when no removal makes progress.
// Side effects: None.
// Notes: The first half of facet recovery - a facet cannot be a union of mesh faces until its own
//   edges are edges of the mesh, and on a3 that is 853 of the declines. The move is the same edge
//   removal boundary recovery uses, now that it also handles the closed ring an interior edge has;
//   what changes is the choice of victim and the progress measure. A victim is an edge of a face
//   the segment crosses - anything else is not in the way - and a removal is kept only if it leaves
//   strictly fewer crossed faces, which is what makes the loop terminate rather than wander.
//
//   The boundary's own edges are protected. Removing one would retriangulate the cell's outer
//   surface, which its neighbours have already been promised (invariant J1), so a recovery that
//   needed it must fail instead.
fn recover_segment(
    tets: &[[u32; 4]],
    points: &[Vec3],
    a: u32,
    b: u32,
    protected: &std::collections::BTreeSet<[u32; 2]>,
) -> Option<Vec<[u32; 4]>> {
    let key_of = |x: u32, y: u32| if x <= y { [x, y] } else { [y, x] };
    let mut tets = tets.to_vec();
    let mut crossings = crossed_faces(&tets, points, a, b).len();
    for _round in 0..crossings.max(1) * 8 {
        if tets.iter().any(|t| t.contains(&a) && t.contains(&b)) {
            return Some(tets);
        }
        let faces = crossed_faces(&tets, points, a, b);
        if faces.is_empty() {
            // Nothing is in the way and the segment is still not an edge, which means the two nodes
            // are not connected through the region at all. No flip fixes that.
            return None;
        }
        let mut victims: std::collections::BTreeSet<[u32; 2]> =
            std::collections::BTreeSet::new();
        for face in &faces {
            for slot in 0..3 {
                let edge = key_of(face[slot], face[(slot + 1) % 3]);
                if !protected.contains(&edge) {
                    victims.insert(edge);
                }
            }
        }
        let mut moved = false;
        for edge in &victims {
            let Ok(next) = remove_edge(&tets, points, *edge) else { continue };
            let after = crossed_faces(&next, points, a, b).len();
            if after < crossings {
                tets = next;
                crossings = after;
                moved = true;
                break;
            }
        }
        if !moved {
            return None;
        }
    }
    None
}

// AI-FUNC-SUMMARY:
// Purpose: Fan a declined cell in pieces the facets separate, instead of over the whole cell.
// Inputs: the cell's boundary soup, its facets, the point list (which grows by one node per piece),
//   and the cell's relative tolerance.
// Returns: the tets and the piece each belongs to, or None when the facets do not separate the cell.
// Side effects: appends one centroid per piece to `points`.
// Notes: **The fallback is where the damage is, not the kernel.** Measured by path on A-3, the cells
//   §7.4 meshes carry 0.4 % of their interface area off the surface and the cells it declines carry
//   87 %; the declined arm is 95 % of ALL the off-surface area the gated path produces. The reason
//   is not that those cells are hard - it is that the fallback fans the whole cell over its boundary
//   soup and never looks at the surface, so the material boundary comes out as whatever the fan's
//   spokes happen to cut, up to half a cell off. §7.6 has said so in its own comment since P-3.2 and
//   splits escalated cells for exactly this reason; §7.4's decline path never got the same treatment.
//
//   Every piece is convex, which is what makes the fan exact rather than hopeful: the cell is a tet,
//   each facet is planar, and a convex body intersected with halfspaces stays convex - so a piece is
//   star-shaped about any interior point and the centroid fan is a genuine tetrahedralisation of it.
//   The construction is checked rather than argued: a boundary triangle that straddles a facet's
//   plane, a piece whose surface does not close, a degenerate fan tet, or pieces whose volumes do
//   not sum to the cell's, all decline and leave the caller its whole-cell fan.
//
//   `[R1]` is the rule this serves - "no fallback may abandon conformity to the interface" - and the
//   whole-cell fan abandons it by construction.
// Why the split fan declined, counted by reason. Print-only, and filled only when
// `RUSTMSPT_PLC_DIAG` is set: the split is the fallback that keeps the surface, so what stops it is
// exactly the ranking that says where the remaining off-surface area comes from.
static SPLIT_FAN_WHY: std::sync::Mutex<Option<BTreeMap<&'static str, u64>>> =
    std::sync::Mutex::new(None);
static SPLIT_FAN_DIAG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();

// AI-FUNC-SUMMARY:
// Purpose: Read the per-reason histogram of `facet_split_fan` outcomes.
// Inputs: none.
// Returns: reason -> count, most frequent first; empty unless the diagnostic is on.
// Side effects: None.
pub fn split_fan_refusals() -> Vec<(&'static str, u64)> {
    let guard = SPLIT_FAN_WHY.lock().unwrap_or_else(|e| e.into_inner());
    let mut out: Vec<(&'static str, u64)> = guard
        .as_ref()
        .map(|m| m.iter().map(|(k, v)| (*k, *v)).collect())
        .unwrap_or_default();
    out.sort_by(|a, b| b.1.cmp(&a.1));
    out
}

// AI-FUNC-SUMMARY: Record one `facet_split_fan` outcome from outside this module; side effects: bumps the diagnostic histogram.
pub fn note_split_public(reason: &'static str) {
    note_split(reason);
}

thread_local! {
    /// Print-only: the last `note_split` reason on this thread, so a caller can name why the
    /// facet-split fan declined one particular cell (`RUSTMSPT_SPLIT_DIAG`).
    pub static LAST_SPLIT: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
}

fn note_split(reason: &'static str) {
    LAST_SPLIT.with(|c| c.set(reason));
    // Print-only: every step the fan takes on a focused cell (`RUSTMSPT_PLC_CELL`), not just the last.
    if DIAG_CELL.with(|c| c.get()) {
        eprintln!("[SPLIT-STEP] {reason}");
    }
    if *SPLIT_FAN_DIAG.get_or_init(|| std::env::var_os("RUSTMSPT_PLC_DIAG").is_some()) {
        let mut guard = SPLIT_FAN_WHY.lock().unwrap_or_else(|e| e.into_inner());
        *guard.get_or_insert_with(BTreeMap::new).entry(reason).or_insert(0) += 1;
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Orient a closed triangle soup consistently, so its signed volume means something.
// Inputs: the soup.
// Returns: the same triangles with a consistent winding, or None when it is not a closed manifold.
// Side effects: None.
// Notes: **The volume test needs this and the closure test comes free with it.** A piece is built by
//   taking part of the cell's boundary and capping it with the surface's own triangles, and those
//   two arrive with unrelated windings - so summing `p0 . (p1 x p2)` over the raw soup measures
//   `outer - cap` on one side and `outer + cap` on the other, and the partition test then rejects
//   every split (1,314 of A-3's 1,835 cells, before this). Propagating one orientation across shared
//   edges fixes the winding and, in the same pass, refuses a soup that is not a closed manifold:
//   every edge must be walked once each way, which is exactly what a closed surface means.
// AI-FUNC-SUMMARY:
// Purpose: Say which way a triangle soup fails to be a closed orientable surface.
// Inputs: the soup.
// Returns: a fixed phrase naming the defect; "closed and orientable" when there is none.
// Side effects: None.
// Notes: Diagnostic only, and read only when `orient_soup` has already refused. The two failures
//   need different work - an edge carried once is a cut that does not span the cell, while a soup
//   in two parts is a cut that spans it twice - and a single refusal naming both cannot be acted
//   on. Same argument as `constrained_tets`' split of facet recovery into edges and interior.
fn soup_defect(soup: &[[u32; 3]]) -> &'static str {
    let mut uses: BTreeMap<[u32; 2], usize> = BTreeMap::new();
    for t in soup {
        for slot in 0..3 {
            let (a, b) = (t[slot], t[(slot + 1) % 3]);
            *uses.entry(if a <= b { [a, b] } else { [b, a] }).or_insert(0) += 1;
        }
    }
    if uses.values().any(|n| *n == 1) {
        return "  the soup has an edge carried once - the cut stops inside the cell";
    }
    if uses.values().any(|n| *n > 2) {
        return "  the soup has an edge carried three times or more";
    }
    // Every edge is carried twice, so the only ways left are more than one shell or a winding
    // that cannot be made consistent - a Möbius soup, which a real surface is not.
    let mut seen: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    let mut by_edge: BTreeMap<[u32; 2], Vec<usize>> = BTreeMap::new();
    for (at, t) in soup.iter().enumerate() {
        for slot in 0..3 {
            let (a, b) = (t[slot], t[(slot + 1) % 3]);
            by_edge
                .entry(if a <= b { [a, b] } else { [b, a] })
                .or_default()
                .push(at);
        }
    }
    let mut queue = vec![0usize];
    seen.insert(0);
    while let Some(at) = queue.pop() {
        for slot in 0..3 {
            let (a, b) = (soup[at][slot], soup[at][(slot + 1) % 3]);
            let key = if a <= b { [a, b] } else { [b, a] };
            for other in by_edge.get(&key).into_iter().flatten() {
                if seen.insert(*other) {
                    queue.push(*other);
                }
            }
        }
    }
    if seen.len() < soup.len() {
        "  the soup is closed but in more than one shell"
    } else {
        "  the soup is closed and connected but cannot be wound consistently"
    }
}

// AI-FUNC-SUMMARY:
// Purpose: `orient_soup` for a closed soup in which a solid touches ITSELF along an edge: four
//   triangles on one edge, paired radially so each pair bounds the same sector.
// Inputs: the soup and the point table.
// Returns: the soup consistently wound, or None when no radial pairing of its 4-valent edges orients it
//   (or an edge has a use count other than 2 or 4, or there are more than six 4-valent edges).
// Side effects: None.
// Notes: Around such an edge the solid and the space outside it alternate, so the two triangles bounding
//   one solid sector are radially adjacent: of the two adjacent pairings, the one that orients
//   consistently is the surface. `manifold_components` cannot separate this case - the sectors are
//   joined elsewhere (p1 cell 851340, edge 9-14) - so the piece stays one, pinched, polyhedron.
pub(crate) fn orient_soup_pinched(soup: &[[u32; 3]], points: &[Vec3]) -> Option<Vec<[u32; 3]>> {
    if soup.is_empty() {
        return None;
    }
    let mut by_edge: BTreeMap<[u32; 2], Vec<usize>> = BTreeMap::new();
    for (at, t) in soup.iter().enumerate() {
        for slot in 0..3 {
            let (x, y) = (t[slot], t[(slot + 1) % 3]);
            by_edge.entry(if x <= y { [x, y] } else { [y, x] }).or_default().push(at);
        }
    }
    if by_edge.values().any(|on| on.len() != 2 && on.len() != 4) {
        return None;
    }
    // Radial order of the four triangles around each 4-valent edge.
    let mut pinches: Vec<([u32; 2], [usize; 4])> = Vec::new();
    for (edge, on) in &by_edge {
        if on.len() != 4 {
            continue;
        }
        let a = points[edge[0] as usize];
        let axis = points[edge[1] as usize].sub(a);
        let al = axis.dot(axis).sqrt();
        if al <= 0.0 {
            return None;
        }
        let axis = axis.scale(1.0 / al);
        let opposite = |t: usize| -> Vec3 {
            let tri = soup[t];
            let c = tri.iter().copied().find(|v| *v != edge[0] && *v != edge[1]).unwrap_or(tri[0]);
            let d = points[c as usize].sub(a);
            d.sub(axis.scale(d.dot(axis)))
        };
        let reference = opposite(on[0]);
        let rl = reference.dot(reference).sqrt();
        if rl <= 0.0 {
            return None;
        }
        let u = reference.scale(1.0 / rl);
        let w = axis.cross(u);
        let mut order: Vec<(f64, usize)> = on
            .iter()
            .map(|t| {
                let d = opposite(*t);
                (d.dot(w).atan2(d.dot(u)), *t)
            })
            .collect();
        order.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
        pinches.push((*edge, [order[0].1, order[1].1, order[2].1, order[3].1]));
    }
    if pinches.is_empty() || pinches.len() > 6 {
        return None;
    }
    let walks = |t: [u32; 3], a: u32, b: u32| (0..3).any(|slot| t[slot] == a && t[(slot + 1) % 3] == b);
    for choice in 0..(1u32 << pinches.len()) {
        // partner[(triangle, edge)] for the 4-valent edges under this choice of pairings.
        let mut partner: BTreeMap<(usize, [u32; 2]), usize> = BTreeMap::new();
        for (k, (edge, r)) in pinches.iter().enumerate() {
            let pairs = if choice & (1 << k) == 0 { [(r[0], r[1]), (r[2], r[3])] } else { [(r[1], r[2]), (r[3], r[0])] };
            for (x, y) in pairs {
                partner.insert((x, *edge), y);
                partner.insert((y, *edge), x);
            }
        }
        let mut out: Vec<[u32; 3]> = soup.to_vec();
        let mut fixed = vec![false; soup.len()];
        let mut queue = vec![0usize];
        fixed[0] = true;
        let mut ok = true;
        'walk: while let Some(at) = queue.pop() {
            let here = out[at];
            for slot in 0..3 {
                let (x, y) = (here[slot], here[(slot + 1) % 3]);
                let key = if x <= y { [x, y] } else { [y, x] };
                let on = &by_edge[&key];
                let other = if on.len() == 2 {
                    match on.iter().copied().find(|o| *o != at) {
                        Some(o) => o,
                        None => {
                            ok = false;
                            break 'walk;
                        }
                    }
                } else {
                    partner[&(at, key)]
                };
                if fixed[other] {
                    if walks(out[other], x, y) == walks(here, x, y) {
                        ok = false;
                        break 'walk;
                    }
                    continue;
                }
                if walks(out[other], x, y) {
                    out[other].swap(0, 1);
                }
                fixed[other] = true;
                queue.push(other);
            }
        }
        if !(ok && fixed.iter().all(|f| *f)) {
            continue;
        }
        // Outward, then each pair must bound a SOLID sector: the partner's far corner lies behind
        // the triangle. The pairing of the empty sectors orients just as consistently and fails this.
        let volume: f64 = out
            .iter()
            .map(|t| points[t[0] as usize].cross(points[t[1] as usize]).dot(points[t[2] as usize]))
            .sum();
        if volume < 0.0 {
            for t in out.iter_mut() {
                t.swap(0, 1);
            }
        }
        let behind = partner.iter().all(|((x, edge), y)| {
            let t = out[*x];
            let far = soup[*y].iter().copied().find(|v| *v != edge[0] && *v != edge[1]).unwrap_or(t[0]);
            let (a, b, c) = (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
            b.sub(a).cross(c.sub(a)).dot(points[far as usize].sub(a)) < 0.0
        });
        if behind {
            return Some(out);
        }
    }
    None
}

pub(crate) fn orient_soup(soup: &[[u32; 3]]) -> Option<Vec<[u32; 3]>> {
    if soup.is_empty() {
        return None;
    }
    let mut by_edge: BTreeMap<[u32; 2], smallvec::SmallVec<[usize; 2]>> = BTreeMap::new();
    for (at, t) in soup.iter().enumerate() {
        for slot in 0..3 {
            let (x, y) = (t[slot], t[(slot + 1) % 3]);
            by_edge
                .entry(if x <= y { [x, y] } else { [y, x] })
                .or_default()
                .push(at);
        }
    }
    if by_edge.values().any(|on| on.len() != 2) {
        return None;
    }
    let mut out: Vec<[u32; 3]> = soup.to_vec();
    let mut fixed = vec![false; soup.len()];
    let mut queue = vec![0usize];
    fixed[0] = true;
    while let Some(at) = queue.pop() {
        let here = out[at];
        for slot in 0..3 {
            let (x, y) = (here[slot], here[(slot + 1) % 3]);
            let key = if x <= y { [x, y] } else { [y, x] };
            let Some(on) = by_edge.get(&key) else { return None };
            let Some(other) = on.iter().copied().find(|o| *o != at) else {
                return None;
            };
            // The neighbour must walk this edge the other way round. If it is already fixed and
            // does not, the soup is not orientable.
            let walks = |t: [u32; 3], a: u32, b: u32| {
                (0..3).any(|slot| t[slot] == a && t[(slot + 1) % 3] == b)
            };
            if fixed[other] {
                if walks(out[other], x, y) == walks(here, x, y) {
                    return None;
                }
                continue;
            }
            if walks(out[other], x, y) {
                out[other].swap(0, 1);
            }
            fixed[other] = true;
            queue.push(other);
        }
    }
    fixed.iter().all(|f| *f).then_some(out)
}

// AI-FUNC-SUMMARY:
// Purpose: Split a cap's free edges wherever the cell's boundary carries a node on them, so the two
//   spell the same line.
// Inputs: the cap's triangles, the nodes the cell's boundary uses, the point table and the cell's
//   relative tolerance.
// Returns: the cap with those edges subdivided; the same triangles when there is nothing to do.
// Side effects: None.
// Notes: **A piece closes only if the cap's rim and the boundary's trace are the same edges.** The
//   cap is the clipped surface polygon; the boundary is §5.2's trace on the cell's faces, and the
//   trace carries nodes a NEIGHBOURING cell interned which the polygon has never heard of. Where it
//   does, one cap edge (a, b) faces two boundary edges (a, m) and (m, b) and neither side closes -
//   a3 refuses 264 pieces on that, 213 of them open on an edge the cell's triangulation carries
//   against 110 open on one only the cap carries, which is the two-for-one this describes.
//
//   Only the cap's **free** edges are split. An interior edge is shared by two cap triangles and
//   splitting one of them alone would tear the cap; a free edge is carried once, so the split is
//   local. No node is created and none is moved: `m` already lies on the segment, so the cap stays
//   on the surface it came from and P3 is untouched.
fn conform_cap_rim(
    cap: &[[u32; 3]],
    boundary_nodes: &[u32],
    points: &[Vec3],
    tol: f64,
) -> Vec<[u32; 3]> {
    if cap.is_empty() || boundary_nodes.is_empty() {
        return cap.to_vec();
    }
    let mut out = cap.to_vec();
    let bound = boundary_nodes.len() * 4 + 8;
    for _round in 0..bound {
        let mut uses: BTreeMap<[u32; 2], usize> = BTreeMap::new();
        for t in &out {
            for slot in 0..3 {
                let (a, b) = (t[slot], t[(slot + 1) % 3]);
                *uses.entry(if a <= b { [a, b] } else { [b, a] }).or_insert(0) += 1;
            }
        }
        let mut split: Option<(usize, usize, u32)> = None;
        'search: for (at, t) in out.iter().enumerate() {
            for slot in 0..3 {
                let (a, b) = (t[slot], t[(slot + 1) % 3]);
                let key = if a <= b { [a, b] } else { [b, a] };
                if uses.get(&key).copied() != Some(1) {
                    continue;
                }
                let (p, q) = (points[a as usize], points[b as usize]);
                let along = q.sub(p);
                let length2 = along.dot(along);
                if length2 <= 0.0 {
                    continue;
                }
                for node in boundary_nodes {
                    if t.contains(node) {
                        continue;
                    }
                    let rel = points[*node as usize].sub(p);
                    let at_t = rel.dot(along) / length2;
                    if at_t <= 0.0 || at_t >= 1.0 {
                        continue;
                    }
                    let off = rel.sub(along.scale(at_t));
                    if off.dot(off) > tol * tol {
                        continue;
                    }
                    split = Some((at, slot, *node));
                    break 'search;
                }
            }
        }
        let Some((at, slot, node)) = split else {
            return out;
        };
        let t = out[at];
        let (a, b, c) = (t[slot], t[(slot + 1) % 3], t[(slot + 2) % 3]);
        out[at] = [a, node, c];
        out.push([node, b, c]);
    }
    out
}

// AI-FUNC-SUMMARY:
// Purpose: Triangulate a facet ring as a fan from the vertex whose fan's thinnest triangle is the
//   least thin, so a vertex lying on or near the segment between two others is not coned into a
//   sliver.
// Inputs: the facet's vertex ring and the node table.
// Returns: the fan triangles (ties go to the earliest apex in ring order).
// Side effects: None.
// Notes: Thinness is twice the area over the longest edge squared. Where two surfaces meet, a
//   facet can carry a vertex on the intersection line between two of its others (a3 cell 17931:
//   19, 25, 12, all on both surfaces), and the fan from the first vertex then puts a sliver in
//   the cap that lies along that line, has no side of the other surface, and is separated from
//   its partner - leaving the piece open along 12-19.
pub fn fan_facet_without_slivers(facet: &[u32], points: &[Vec3]) -> Vec<[u32; 3]> {
    let n = facet.len();
    if n < 3 {
        return Vec::new();
    }
    let thinness = |t: [u32; 3]| {
        let [a, b, c] = t.map(|id| points[id as usize]);
        let cross = b.sub(a).cross(c.sub(a));
        let longest = [b.sub(a), c.sub(b), a.sub(c)]
            .iter()
            .map(|d| d.dot(*d))
            .fold(0.0f64, f64::max);
        if longest > 0.0 { cross.dot(cross).sqrt() / longest } else { 0.0 }
    };
    let fan_from = |start: usize| -> Vec<[u32; 3]> {
        (1..n - 1)
            .map(|k| [facet[start], facet[(start + k) % n], facet[(start + k + 1) % n]])
            .collect()
    };
    let mut best = (f64::NEG_INFINITY, 0usize);
    for start in 0..n {
        let worst = fan_from(start).iter().map(|t| thinness(*t)).fold(f64::INFINITY, f64::min);
        if worst > best.0 {
            best = (worst, start);
        }
    }
    fan_from(best.1)
}
/// Work (vertices x front faces per candidate list) `fill_by_front` may spend before it gives up
/// (plan M-2.3).
const FRONT_BUDGET: usize = 1_000_000;
/// Interior points the front is retried with before the piece is refused (plan M-2.3).
const FRONT_STEINER_TRIES: usize = 400;
/// A loop two pieces share is patched around an interior point only when every vertex lies within
/// this fraction of the loop's size from the neighbouring cap's plane (plan M-2.3).
const LOOP_PLANAR_FRAC: f64 = 0.05;
/// Work all of one piece's retries with an interior point share (plan M-2.3).
const FRONT_STEINER_STATES: usize = 2_500_000;

// AI-FUNC-SUMMARY:
// Purpose: Tetrahedralise one closed piece by an advancing front with backtracking, using only its
//   own vertices and, optionally, one extra interior point.
// Inputs: the piece's consistently wound triangles, the points, the flatness tolerance, an optional
//   extra vertex id (already in `points`), a work budget (decremented, so several calls can share
//   one), and a slot for the face the search got stuck on.
// Returns: positively oriented tets whose volumes sum to the piece's, or None.
// Side effects: Decrements `budget`; records in `stuck` the front face with no legal vertex found at
//   the deepest point of the search.
// Notes: Plan M-2.3. The pieces the facet-split fan refused as "not star-shaped" are small (11-19
//   vertices) and almost all have a tetrahedralisation on their own vertices - checked against a
//   reference constrained mesher on a6a bg12 L0: 7 of 8 need no point, the eighth one interior point
//   - while the flip-based carve failed on every one. A front triangle takes a vertex that is on its
//   inner side, leaves no vertex inside the new tet, and whose new faces cross no front triangle;
//   the face with the fewest such vertices goes first, and a dead end backtracks. Every test is an
//   exact sign; a tet flatter than `tol` against its longest edge is refused. The front's faces never
//   leave the piece, so the cell's boundary is untouched (J1).
fn fill_by_front(
    piece: &[[u32; 3]],
    points: &[Vec3],
    tol: f64,
    extra: Option<u32>,
    budget: &mut usize,
    stuck: &mut Option<[u32; 3]>,
) -> Option<Vec<[u32; 4]>> {
    let at = |i: u32| points[i as usize];
    let unit = crate::meshgen::predicates::orient3d_filtered(
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    )
    .0;
    // +1 when `d` is on the side of (b - a) x (c - a).
    let o3 = |a: u32, b: u32, c: u32, d: u32| -> i8 {
        crate::meshgen::predicates::orient3d_filtered(at(a), at(b), at(c), at(d)).0 * unit
    };
    let o2 = |a: u32, b: u32, c: u32, axis: crate::meshgen::predicates::ProjectionAxis| -> i8 {
        let v = crate::meshgen::predicates::orient2d_axis(at(a), at(b), at(c), axis);
        if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 }
    };
    // Outward winding: the signed volume of a consistently wound closed soup is positive.
    let signed: f64 = piece
        .iter()
        .map(|t| at(t[0]).dot(at(t[1]).cross(at(t[2]))))
        .sum();
    if signed == 0.0 {
        return None;
    }
    let outward: Vec<[u32; 3]> = piece
        .iter()
        .map(|t| if signed > 0.0 { *t } else { [t[0], t[2], t[1]] })
        .collect();
    let mut verts: Vec<u32> = outward.iter().flatten().copied().collect();
    verts.sort_unstable();
    verts.dedup();
    if let Some(e) = extra {
        verts.push(e);
    }
    // Does segment (p, q) cross triangle t? Shared vertices are not crossings; a segment lying in
    // the triangle's plane crosses when it enters the triangle's interior.
    let coplanar_hit = |p: u32, q: u32, t: [u32; 3]| -> bool {
        let axis = crate::meshgen::predicates::best_projection_axis(at(t[0]), at(t[1]), at(t[2]));
        let inside = |x: u32| -> bool {
            if t.contains(&x) {
                return false;
            }
            let s = [o2(t[0], t[1], x, axis), o2(t[1], t[2], x, axis), o2(t[2], t[0], x, axis)];
            s.iter().all(|v| *v != 0) && s.iter().all(|v| *v == s[0])
        };
        if inside(p) || inside(q) {
            return true;
        }
        for k in 0..3 {
            let (u, v) = (t[k], t[(k + 1) % 3]);
            if [u, v].contains(&p) || [u, v].contains(&q) {
                continue;
            }
            if o2(p, q, u, axis) * o2(p, q, v, axis) < 0 && o2(u, v, p, axis) * o2(u, v, q, axis) < 0 {
                return true;
            }
        }
        // Both ends on the triangle's rim, through its interior (a chord).
        let on_rim = |x: u32| t.contains(&x);
        if on_rim(p) && on_rim(q) {
            return false;
        }
        false
    };
    let seg_hits = |p: u32, q: u32, t: [u32; 3]| -> bool {
        if t.contains(&p) && t.contains(&q) {
            return false;
        }
        let (sp, sq) = (o3(t[0], t[1], t[2], p), o3(t[0], t[1], t[2], q));
        if sp == 0 && sq == 0 {
            return coplanar_hit(p, q, t);
        }
        if t.contains(&p) || t.contains(&q) {
            return false;
        }
        if sp == sq || sp == 0 || sq == 0 {
            // An endpoint on the plane: a crossing only if it lies inside the triangle.
            if sp == 0 || sq == 0 {
                let x = if sp == 0 { p } else { q };
                let axis = crate::meshgen::predicates::best_projection_axis(at(t[0]), at(t[1]), at(t[2]));
                let s = [o2(t[0], t[1], x, axis), o2(t[1], t[2], x, axis), o2(t[2], t[0], x, axis)];
                return s.iter().all(|v| *v != 0) && s.iter().all(|v| *v == s[0]);
            }
            return false;
        }
        let d = [o3(p, q, t[0], t[1]), o3(p, q, t[1], t[2]), o3(p, q, t[2], t[0])];
        let nz: Vec<i8> = d.iter().copied().filter(|v| *v != 0).collect();
        nz.iter().all(|v| *v == nz[0])
    };
    // Boxes first: two triangles whose boxes are strictly apart cannot meet, and min/max are exact.
    let tri_box = |t: [u32; 3]| -> ([f64; 3], [f64; 3]) {
        let p = t.map(at);
        let lo = [p[0].x.min(p[1].x).min(p[2].x), p[0].y.min(p[1].y).min(p[2].y), p[0].z.min(p[1].z).min(p[2].z)];
        let hi = [p[0].x.max(p[1].x).max(p[2].x), p[0].y.max(p[1].y).max(p[2].y), p[0].z.max(p[1].z).max(p[2].z)];
        (lo, hi)
    };
    let tri_hits = |a: [u32; 3], b: [u32; 3]| -> bool {
        let ((alo, ahi), (blo, bhi)) = (tri_box(a), tri_box(b));
        if (0..3).any(|k| ahi[k] < blo[k] || bhi[k] < alo[k]) {
            return false;
        }
        (0..3).any(|k| seg_hits(a[k], a[(k + 1) % 3], b)) || (0..3).any(|k| seg_hits(b[k], b[(k + 1) % 3], a))
    };
    let flat = |t: [u32; 4]| -> bool {
        let p = t.map(at);
        let v = p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0])).abs();
        let mut l = 0.0f64;
        for i in 0..4 {
            for j in i + 1..4 {
                let d = p[j].sub(p[i]);
                l = l.max(d.dot(d).sqrt());
            }
        }
        v <= l * l * tol
    };
    let key = |f: [u32; 3]| sorted_tri(f);
    let mut front: BTreeMap<[u32; 3], [u32; 3]> = outward.iter().map(|t| (key(*t), *t)).collect();
    if front.len() != outward.len() {
        return None;
    }
    let candidates = |front: &BTreeMap<[u32; 3], [u32; 3]>, f: [u32; 3]| -> Vec<u32> {
        let [a, b, c] = f;
        let mut out = Vec::new();
        'v: for v in verts.iter().copied() {
            if f.contains(&v) || o3(a, b, c, v) >= 0 {
                continue;
            }
            let tet = [a, c, b, v];
            if flat(tet) {
                continue;
            }
            let corners = tet.map(at);
            let lo = [0, 1, 2].map(|k| corners.iter().map(|p| [p.x, p.y, p.z][k]).fold(f64::INFINITY, f64::min));
            let hi = [0, 1, 2].map(|k| corners.iter().map(|p| [p.x, p.y, p.z][k]).fold(f64::NEG_INFINITY, f64::max));
            for w in verts.iter().copied() {
                if tet.contains(&w) {
                    continue;
                }
                let q = at(w);
                let q = [q.x, q.y, q.z];
                if (0..3).any(|k| q[k] < lo[k] || q[k] > hi[k]) {
                    continue;
                }
                let s = [o3(a, c, b, w), o3(a, v, c, w), o3(c, v, b, w), o3(b, v, a, w)];
                if s.iter().all(|x| *x >= 0) {
                    continue 'v;
                }
            }
            for nf in [[a, b, v], [b, c, v], [c, a, v]] {
                if front.contains_key(&key(nf)) {
                    continue;
                }
                for (k, g) in front.iter() {
                    if *k == key(f) {
                        continue;
                    }
                    if tri_hits(nf, *g) {
                        continue 'v;
                    }
                }
            }
            out.push(v);
        }
        out
    };
    let mut tets: Vec<[u32; 4]> = Vec::new();
    let mut deepest = 0usize;
    // Explicit stack of (face, its candidates, next candidate index, faces removed, faces added).
    struct Frame {
        face: [u32; 3],
        options: Vec<u32>,
        next: usize,
        removed: Vec<([u32; 3], [u32; 3])>,
        added: Vec<[u32; 3]>,
    }
    let mut stack: Vec<Frame> = Vec::new();
    // Work, not states, is what the budget counts: one candidate list costs about (vertices x
    // front faces) exact tests, and a large piece would otherwise spend millions per state.
    let work = std::cell::Cell::new(0usize);
    let pick = |front: &BTreeMap<[u32; 3], [u32; 3]>| -> Option<([u32; 3], Vec<u32>)> {
        let mut best: Option<([u32; 3], Vec<u32>)> = None;
        for f in front.values() {
            work.set(work.get() + verts.len() * front.len());
            let options = candidates(front, *f);
            let done = options.len() <= 1;
            if best.as_ref().is_none_or(|(_, o)| options.len() < o.len()) {
                best = Some((*f, options));
            }
            if done {
                break;
            }
        }
        best
    };
    let mut pending = pick(&front);
    loop {
        if front.is_empty() {
            break;
        }
        let spent = work.replace(0).max(1);
        if *budget < spent {
            *budget = 0;
            return None;
        }
        *budget -= spent;
        if let Some((face, options)) = pending.take() {
            // The face nothing can be built on, at the deepest the search has reached: where a
            // point would help, if one can.
            if options.is_empty() && stack.len() >= deepest {
                deepest = stack.len();
                *stuck = Some(face);
            }
            stack.push(Frame { face, options, next: 0, removed: Vec::new(), added: Vec::new() });
        }
        let Some(frame) = stack.last_mut() else { return None };
        // Undo this frame's last choice, if any.
        if !frame.removed.is_empty() || !frame.added.is_empty() {
            for k in frame.added.drain(..) {
                front.remove(&k);
            }
            for (k, g) in frame.removed.drain(..) {
                front.insert(k, g);
            }
            tets.pop();
        }
        if frame.next >= frame.options.len() {
            stack.pop();
            continue;
        }
        let v = frame.options[frame.next];
        frame.next += 1;
        let [a, b, c] = frame.face;
        let fk = key(frame.face);
        if let Some(g) = front.remove(&fk) {
            frame.removed.push((fk, g));
        }
        for nf in [[a, b, v], [b, c, v], [c, a, v]] {
            let k = key(nf);
            if let Some(g) = front.remove(&k) {
                frame.removed.push((k, g));
            } else {
                front.insert(k, nf);
                frame.added.push(k);
            }
        }
        tets.push([a, c, b, v]);
        if front.is_empty() {
            break;
        }
        pending = pick(&front);
    }
    // Positive orientation and the piece's own volume, checked rather than assumed.
    let mut total = 0.0f64;
    let mut out = Vec::with_capacity(tets.len());
    for mut t in tets {
        match o3(t[0], t[1], t[2], t[3]) {
            0 => return None,
            s if s < 0 => t.swap(0, 1),
            _ => {}
        }
        let p = t.map(at);
        total += p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0])) / 6.0;
        out.push(t);
    }
    let want = signed.abs() / 6.0;
    if (total - want).abs() > 1.0e-9 * want.max(f64::MIN_POSITIVE) {
        return None;
    }
    Some(out)
}


// AI-FUNC-SUMMARY:
// Purpose: Tetrahedralise a closed piece that is not convex and not star-shaped, from its own nodes: the hull is
//   tetrahedralised with the piece's triangles as constraints and everything outside the piece is carved off.
// Inputs: the piece's triangles, the node table, the node keys, and the tolerance.
// Returns: tets in the node table's ids whose volumes sum to the piece's; or Err with the piece's edges
//   the kernel could not recover (in the node table's ids - empty when it failed for another reason).
// Side effects: None - no node is added.
// Notes: The constrained kernel takes a boundary that IS the hull of its points, which is why it refuses a
//   non-convex piece outright ("a boundary node is not on the hull"). Handing it the Delaunay hull as the
//   boundary and the piece's own triangles as facets asks the same question the cell-level kernel answers
//   for a cell: recover these faces inside this convex set. The facets then separate regions
//   (`regions_by_constraint`), and a region is kept when the generalised winding number of the piece at its
//   largest tet's centroid is about one - inside. The volume test (relative 1e-9) refuses anything else.
//   This is the fallback for a piece no apex sees whole (plan M-2.1, the reference cases' non-star class).
fn fill_non_convex(
    piece: &[[u32; 3]],
    points: &[Vec3],
    keys: &[NodeKey],
    tol: f64,
    extra: &[Vec3],
) -> Result<Vec<[u32; 4]>, Vec<[u32; 2]>> {
    let mut nodes: Vec<u32> = piece.iter().flatten().copied().collect();
    nodes.sort_unstable();
    nodes.dedup();
    if nodes.len() < 4 {
        return Err(Vec::new());
    }
    let local: BTreeMap<u32, u32> =
        nodes.iter().enumerate().map(|(slot, node)| (*node, slot as u32)).collect();
    let mut sub_points: Vec<Vec3> = nodes.iter().map(|n| points[*n as usize]).collect();
    let mut sub_keys: Vec<NodeKey> = Vec::with_capacity(nodes.len() + 8);
    // **The piece goes inside a box, so every one of its triangles is an interior facet.** Handed
    // the piece's own hull as the frozen boundary, the kernel cannot re-split a hull face the piece
    // splits on the other diagonal - which already happens on a plain cube. A box half again as
    // large adds eight corners that only tets OUTSIDE the piece can use, and those are carved off,
    // so the result still has no node the piece did not have. The corners are keyed with the
    // quantum the piece's own keys were made with.
    let quantum = nodes
        .iter()
        .filter(|n| (**n as usize) < keys.len())
        .map(|n| (points[*n as usize], keys[*n as usize]))
        .map(|(p, k)| {
            let (c, kk) = [(p.x, k.0), (p.y, k.1), (p.z, k.2)]
                .into_iter()
                .max_by_key(|(_, kk)| kk.unsigned_abs())
                .unwrap_or((0.0, 0));
            if kk != 0 { (c / kk as f64).abs() } else { 0.0 }
        })
        .fold(0.0f64, f64::max);
    if quantum <= 0.0 {
        return Err(Vec::new());
    }
    for n in &nodes {
        sub_keys.push(if (*n as usize) < keys.len() {
            keys[*n as usize]
        } else {
            crate::meshgen::predicates::node_key(points[*n as usize], quantum)
        });
    }
    // Interior Steiner points the caller offers (strictly inside the piece, so inside the cell and
    // on no face a neighbour shares): they become nodes only through the tets that keep them.
    let extra_start = sub_points.len() as u32;
    for q in extra {
        sub_points.push(*q);
        sub_keys.push(crate::meshgen::predicates::node_key(*q, quantum));
    }
    let (mut lo, mut hi) = (sub_points[0], sub_points[0]);
    for q in &sub_points {
        lo = Vec3::new(lo.x.min(q.x), lo.y.min(q.y), lo.z.min(q.z));
        hi = Vec3::new(hi.x.max(q.x), hi.y.max(q.y), hi.z.max(q.z));
    }
    let span = hi.sub(lo);
    let margin = span.x.max(span.y).max(span.z) * 0.5;
    let (lo, hi) = (
        Vec3::new(lo.x - margin, lo.y - margin, lo.z - margin),
        Vec3::new(hi.x + margin, hi.y + margin, hi.z + margin),
    );
    let corner_start = sub_points.len() as u32;
    for k in 0..8u32 {
        let corner = Vec3::new(
            if k & 1 == 0 { lo.x } else { hi.x },
            if k & 2 == 0 { lo.y } else { hi.y },
            if k & 4 == 0 { lo.z } else { hi.z },
        );
        sub_points.push(corner);
        sub_keys.push(crate::meshgen::predicates::node_key(corner, quantum));
    }
    let Some(delaunay) = delaunay_tets(&sub_points, &sub_keys) else { return Err(Vec::new()) };
    let mut uses: BTreeMap<[u32; 3], ([u32; 3], usize)> = BTreeMap::new();
    for tet in &delaunay {
        for face in tet_faces(*tet) {
            uses.entry(sorted_tri(face)).or_insert((face, 0)).1 += 1;
        }
    }
    let hull: Vec<[u32; 3]> =
        uses.values().filter(|(_, n)| *n == 1).map(|(face, _)| *face).collect();
    if hull.iter().flatten().any(|id| *id < corner_start) {
        return Err(Vec::new());
    }
    let sub_piece: Vec<[u32; 3]> =
        piece.iter().map(|t| [local[&t[0]], local[&t[1]], local[&t[2]]]).collect();
    let facets: Vec<Vec<u32>> = sub_piece.iter().map(|t| t.to_vec()).collect();
    let tets = match constrained_tets_detailed(&sub_points, &sub_keys, &hull, &facets, tol) {
        Ok(tets) => tets,
        Err((reason, at)) => {
            if reason != "a facet edge is not an edge of the tetrahedralisation" {
                return Err(Vec::new());
            }
            let mut present: std::collections::BTreeSet<[u32; 2]> = std::collections::BTreeSet::new();
            for t in &at {
                for i in 0..4 {
                    for j in i + 1..4 {
                        present.insert(sorted_edge([t[i], t[j]]));
                    }
                }
            }
            let mut missing: std::collections::BTreeSet<[u32; 2]> = std::collections::BTreeSet::new();
            for f in &sub_piece {
                for k in 0..3 {
                    let e = sorted_edge([f[k], f[(k + 1) % 3]]);
                    if !present.contains(&e) {
                        missing.insert(sorted_edge([nodes[e[0] as usize], nodes[e[1] as usize]]));
                    }
                }
            }
            return Err(missing.into_iter().collect());
        }
    };
    let regions = regions_by_constraint(&tets, &facets, &sub_points, tol);
    let volume = |t: &[u32; 4]| {
        let [a, b, c, d] = t.map(|id| sub_points[id as usize]);
        (b.sub(a).cross(c.sub(a)).dot(d.sub(a)) / 6.0).abs()
    };
    let winding = |q: Vec3| {
        sub_piece
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|id| sub_points[id as usize]);
                crate::meshgen::topo::solid_angle(a, b, c, q)
            })
            .sum::<f64>()
            .abs()
            / (4.0 * std::f64::consts::PI)
    };
    let mut largest: BTreeMap<u32, usize> = BTreeMap::new();
    for (at, region) in regions.iter().enumerate() {
        let entry = largest.entry(*region).or_insert(at);
        if volume(&tets[at]) > volume(&tets[*entry]) {
            *entry = at;
        }
    }
    let inside: std::collections::BTreeSet<u32> = largest
        .iter()
        .filter(|(_, at)| {
            let [a, b, c, d] = tets[**at].map(|id| sub_points[id as usize]);
            winding(a.add(b).add(c).add(d).scale(0.25)) > 0.5
        })
        .map(|(region, _)| *region)
        .collect();
    let kept: Vec<[u32; 4]> = tets
        .iter()
        .zip(regions.iter())
        .filter(|(_, region)| inside.contains(region))
        .map(|(t, _)| *t)
        .collect();
    if kept.iter().flatten().any(|id| *id >= corner_start) {
        return Err(Vec::new());
    }
    let base = points.len() as u32;
    let kept: Vec<[u32; 4]> = kept
        .iter()
        .map(|t| t.map(|id| if id < extra_start { nodes[id as usize] } else { base + (id - extra_start) }))
        .collect();
    let filled: f64 = tets
        .iter()
        .zip(regions.iter())
        .filter(|(_, region)| inside.contains(region))
        .map(|(t, _)| volume(t))
        .sum();
    let expected: f64 = sub_piece
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|id| sub_points[id as usize]);
            a.dot(b.cross(c)) / 6.0
        })
        .sum::<f64>()
        .abs();
    if !kept.is_empty() && (filled - expected).abs() <= expected * 1.0e-9 {
        Ok(kept)
    } else {
        Err(Vec::new())
    }
}

// AI-FUNC-SUMMARY:
// Purpose: A point in the kernel of a closed, consistently wound polyhedron - the region every
//   face sees from its inner side - as the mean of the kernel polytope's vertices.
// Inputs: the piece's oriented triangles and the node table.
// Returns: the mean of every intersection of three face planes that lies on the inner side of all
//   faces (within a relative tolerance), or None when there is none.
// Side effects: None.
// Notes: O(faces^4), used only on the few pieces the fixed candidate search could not fan; the
//   caller still checks the answer with the exact all-faces-one-sign test, so a tolerance here can
//   only cost a miss, never a folded fan. The inner side is taken from the sign the piece's own
//   vertex mean gives most faces, since the winding may be either way round.
fn kernel_vertex_mean(piece: &[[u32; 3]], points: &[Vec3]) -> Option<Vec3> {
    let planes: Vec<(Vec3, f64)> = piece
        .iter()
        .filter_map(|t| {
            let [a, b, c] = t.map(|id| points[id as usize]);
            let n = b.sub(a).cross(c.sub(a));
            let l = n.dot(n).sqrt();
            (l > 0.0).then(|| {
                let n = n.scale(1.0 / l);
                (n, n.dot(a))
            })
        })
        .collect();
    if planes.len() < 4 {
        return None;
    }
    let mut lo = points[piece[0][0] as usize];
    let mut hi = lo;
    let mut mean = Vec3::new(0.0, 0.0, 0.0);
    let mut count = 0.0;
    for t in piece {
        for id in t {
            let q = points[*id as usize];
            lo = Vec3::new(lo.x.min(q.x), lo.y.min(q.y), lo.z.min(q.z));
            hi = Vec3::new(hi.x.max(q.x), hi.y.max(q.y), hi.z.max(q.z));
            mean = mean.add(q);
            count += 1.0;
        }
    }
    let mean = mean.scale(1.0 / count);
    let span = hi.sub(lo);
    let scale = span.x.max(span.y).max(span.z);
    if scale <= 0.0 {
        return None;
    }
    // Inner side: the sign most faces give the vertex mean (the winding is either way round).
    let negative = planes.iter().filter(|(n, d)| n.dot(mean) - d < 0.0).count();
    let inner = if negative * 2 >= planes.len() { -1.0 } else { 1.0 };
    let tol = scale * 1.0e-12;
    let mut sum = Vec3::new(0.0, 0.0, 0.0);
    let mut found = 0usize;
    for i in 0..planes.len() {
        for j in i + 1..planes.len() {
            for k in j + 1..planes.len() {
                let (n1, d1) = planes[i];
                let (n2, d2) = planes[j];
                let (n3, d3) = planes[k];
                let det = n1.dot(n2.cross(n3));
                if det.abs() <= 1.0e-12 {
                    continue;
                }
                let x = n2
                    .cross(n3)
                    .scale(d1)
                    .add(n3.cross(n1).scale(d2))
                    .add(n1.cross(n2).scale(d3))
                    .scale(1.0 / det);
                if planes.iter().all(|(n, d)| (n.dot(x) - d) * inner >= -tol) {
                    sum = sum.add(x);
                    found += 1;
                }
            }
        }
    }
    (found > 0).then(|| sum.scale(1.0 / found as f64))
}

// AI-FUNC-SUMMARY:
// Purpose: Split a triangle soup into the parts joined across edges carried exactly twice, so two
//   solids that touch only along an edge (a pinch) come apart.
// Inputs: the soup.
// Returns: the parts, in order of their first triangle.
// Side effects: None.
// Notes: An edge carried four times joins nothing here; the caller keeps the split only if every
//   part then closes and orients on its own, and the pieces' volumes must still sum to the cell's.
fn manifold_components(soup: &[[u32; 3]]) -> Vec<Vec<[u32; 3]>> {
    let mut by_edge: BTreeMap<[u32; 2], Vec<usize>> = BTreeMap::new();
    for (at, t) in soup.iter().enumerate() {
        for slot in 0..3 {
            let (a, b) = (t[slot], t[(slot + 1) % 3]);
            by_edge.entry(if a <= b { [a, b] } else { [b, a] }).or_default().push(at);
        }
    }
    let mut part = vec![usize::MAX; soup.len()];
    let mut parts: Vec<Vec<[u32; 3]>> = Vec::new();
    for start in 0..soup.len() {
        if part[start] != usize::MAX {
            continue;
        }
        let id = parts.len();
        let mut members = Vec::new();
        let mut queue = vec![start];
        part[start] = id;
        while let Some(at) = queue.pop() {
            members.push(soup[at]);
            for slot in 0..3 {
                let (a, b) = (soup[at][slot], soup[at][(slot + 1) % 3]);
                let on = &by_edge[&if a <= b { [a, b] } else { [b, a] }];
                if on.len() != 2 {
                    continue;
                }
                for other in on {
                    if part[*other] == usize::MAX {
                        part[*other] = id;
                        queue.push(*other);
                    }
                }
            }
        }
        parts.push(members);
    }
    parts
}

// AI-FUNC-SUMMARY: A triangle's node ids in ascending order, as an orientation-free key; returns [u32; 3]; side effects: none.
fn sorted_tri(t: [u32; 3]) -> [u32; 3] {
    let mut k = t;
    k.sort_unstable();
    k
}

// AI-FUNC-SUMMARY:
// Purpose: A triangle fan closing the one simple loop two pieces are both open along.
// Inputs: the open edges, the two pieces, the cell's boundary triangles, the points, and an optional
//   interior point already in `points` to fan from instead of the loop's own vertices.
// Returns: the patch triangles, or None when the open edges are not one simple loop or no apex
//   fans it cleanly.
// Side effects: None.
// Notes: Plan M-2.3. Apexes are the loop's own vertices in order; a fan is refused when a triangle
//   is degenerate, is already in either piece, is coplanar with a boundary triangle it shares an
//   edge with (that would put the patch in a frozen cell face), or properly crosses a triangle of
//   either piece (exact test).
fn loop_patch(
    open: &std::collections::BTreeSet<[u32; 2]>,
    first: &[[u32; 3]],
    second: &[[u32; 3]],
    boundary: &[[u32; 3]],
    points: &[Vec3],
    centre: Option<u32>,
) -> Option<Vec<[u32; 3]>> {
    let mut next: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for e in open {
        next.entry(e[0]).or_default().push(e[1]);
        next.entry(e[1]).or_default().push(e[0]);
    }
    if next.len() < 3 || next.values().any(|n| n.len() != 2) {
        return None;
    }
    let start = *next.keys().next()?;
    let mut cycle = vec![start];
    let mut previous = u32::MAX;
    loop {
        let here = *cycle.last()?;
        let step = next[&here].iter().copied().find(|v| *v != previous)?;
        if step == start {
            break;
        }
        if cycle.contains(&step) {
            return None;
        }
        previous = here;
        cycle.push(step);
    }
    if cycle.len() != next.len() {
        return None;
    }
    let present: std::collections::BTreeSet<[u32; 3]> =
        first.iter().chain(second.iter()).map(|t| sorted_tri(*t)).collect();
    let at = |i: u32| points[i as usize];
    let in_frozen_face = |t: [u32; 3]| {
        boundary.iter().any(|b| {
            b.iter().filter(|v| t.contains(v)).count() >= 2
                && t.iter().all(|v| {
                    crate::meshgen::predicates::orient3d_filtered(at(b[0]), at(b[1]), at(b[2]), at(*v)).0 == 0
                })
        })
    };
    let n = cycle.len();
    let fans: Vec<Vec<[u32; 3]>> = match centre {
        // One interior point: a fan from it over every edge of the loop.
        Some(c) => vec![(0..n).map(|j| [c, cycle[j], cycle[(j + 1) % n]]).collect()],
        None => (0..n)
            .map(|k| (1..n - 1).map(|j| [cycle[k], cycle[(k + j) % n], cycle[(k + j + 1) % n]]).collect())
            .collect(),
    };
    'apex: for fan in fans {
        let mut patch = Vec::with_capacity(fan.len());
        for t in fan {
            let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
            let normal = b.sub(a).cross(c.sub(a));
            if normal.dot(normal) <= 0.0 || present.contains(&sorted_tri(t)) || in_frozen_face(t) {
                continue 'apex;
            }
            // A patch triangle may not pass through the pieces it closes (a3 bg8 L0 cell 1122: the
            // first apex's fan crossed two triangles of the piece and left it self-intersecting).
            let crosses = |u: [u32; 3], v: [u32; 3]| {
                (0..3).any(|e| {
                    let (p, q) = (u[e], u[(e + 1) % 3]);
                    !v.contains(&p) && !v.contains(&q) && segment_crosses_triangle(at(p), at(q), at(v[0]), at(v[1]), at(v[2]))
                })
            };
            if first.iter().chain(second.iter()).any(|o| crosses(t, *o) || crosses(*o, t)) {
                continue 'apex;
            }
            patch.push(t);
        }
        return Some(patch);
    }
    None
}

// AI-FUNC-SUMMARY:
// Purpose: The fallback when §7.4 declines a cell: split its frozen boundary soup by each
//   component's cap into closed pieces and tetrahedralise each piece, so the interface stays on
//   the surface and the cell stays conforming.
// Inputs: the cell's boundary triangles, one cap per component, node and triangle side oracles,
//   the node table (grown by fan apexes), the node keys, and the tolerance.
// Returns: the tets and a piece index per tet, or None - the caller then fans the whole cell.
// Side effects: pushes fan apexes onto `points`; records outcomes via `note_split`.
// Notes: A piece is filled by the constrained kernel with no facet first; otherwise it is fanned
//   from an apex that sees every face with one exact orientation sign - the centroid, or, when the
//   piece is not star-shaped from it, the first kernel point among the midpoints to its vertices
//   and a 5x5x5 grid over its box, and failing those the mean of the kernel polytope's vertices
//   (`kernel_vertex_mean`) (plan M-2.1 residue, 2026-09-29). The pieces' volumes must sum to
//   the cell's. A cell no cap separates is one piece when no cap triangle is left at all - the
//   surface lies in the cell's own faces (owner decision D-12); otherwise it is refused. A
//   boundary triangle placed by its centroid because every corner is on the surface is moved to
//   another piece when that closes the other and lowers its own open edges (D-13), singly or as an
//   edge-connected patch; a piece made only of triangles other pieces carry is dropped. The caller builds each cap with
//   `fan_facet_without_slivers`. A piece closed in several disjoint shells, or pinched along an
//   edge into sectors (`manifold_components`), becomes one piece per shell or sector; a piece that
//   does not close sheds triangles another piece also carries (flaps), singly or as an
//   edge-connected run, when that lowers its open edges; moves and shedding alternate for three
//   rounds. Two pieces open along the same edges whose union (shared triangles removed) closes are
//   merged into one. A node
//   a cap passes through takes no side of that cap's surface, and a cap triangle two facets offer
//   after rim conforming is kept once (plan M-2.1, 2026-09-30).
pub fn facet_split_fan(
    boundary: &[[u32; 3]],
    caps: &[Vec<[u32; 3]>],
    side_of: &dyn Fn(usize, u32) -> Option<bool>,
    side_of_point: &dyn Fn(usize, Vec3) -> Option<bool>,
    points: &mut Vec<Vec3>,
    keys: &[NodeKey],
    tol: f64,
) -> Option<(Vec<[u32; 4]>, Vec<u32>)> {
    // Where a triangle is asked about is the split's own question, so the oracle takes a point.
    // Pulling a boundary triangle's sample a quarter of the way toward the cell's centre - on the
    // argument that a face lying IN the surface has an arbitrary side at its own centroid - was
    // tried and is not the cure: a3's builds moved 1,307 -> 1,311 and a6a's fell 304 -> 279, so it
    // trades one case for another. The sample is the triangle's own centre for boundary and cap
    // alike.
    let side_of_face = |group: usize, t: [u32; 3]| -> Option<bool> {
        side_of_point(
            group,
            points[t[0] as usize]
                .add(points[t[1] as usize])
                .add(points[t[2] as usize])
                .scale(1.0 / 3.0),
        )
    };
    note_split(match caps.len() {
        0 => "the cell has no facet",
        1 => "offered: one surface",
        _ => "offered: two or more surfaces",
    });
    // **A cap is clipped to the piece it cuts, and may cut every one of them.** The cap is a whole
    // surface patch; adding all of it to both halves of two different pieces puts each of its
    // triangles into four, which `[V3]` reads exactly as it is - a face shared by four tets and six
    // non-manifold edges around it. Refusing the cell instead was the first answer and it is what
    // stranded the junctions: a3 refused 152 cells and a6a 71 on "a second surface cuts more than
    // one piece", and every `[V6]` step of two components on either case is in a cell this fallback
    // refused. What belongs in a piece is decided by the cuts that MADE the piece: a triangle is in
    // it when it is on the piece's own side of each of them. `history` carries those cuts, and a
    // triangle lying ON one of them - which is what the junction curve looks like, and what two
    // solids in exact contact look like everywhere - bounds both sides and is kept for either.
    //
    // The partition test at the end is what makes this safe to try: pieces that do not close, or
    // that do not sum to the cell, still refuse and still reach the caller's whole-cell fan.
    let on_cut = |t: &[u32; 3], group: usize| t.iter().all(|n| side_of(group, *n).is_none());
    let in_piece = |t: &[u32; 3], history: &[(usize, bool)]| -> bool {
        history
            .iter()
            .all(|(group, want)| on_cut(t, *group) || side_of_face(*group, *t) == Some(*want))
    };
    // **Two components whose caps are the same triangles are ONE surface.** Two solids in exact
    // contact share an arranged face, so S2 hands this cell the identical facet twice, once under
    // each component - and cutting by it twice is not a finer partition, it is the same plane
    // asked about with two different classifiers. The second pass then has to place boundary
    // triangles whose every node lies on ITS patch as well, which no side test can do, and the
    // pieces stop closing: a6a refuses 150 cells here and every `[V6]` step of two components on
    // that case is in one of them. Cutting once is the whole fix; which component's classifier
    // does the cutting does not matter, because the two name the same plane and the far side of
    // one is the near side of the other. The identity is exact - the same node ids in the same
    // triangles - so no tolerance decides it.
    let signature = |cap: &Vec<[u32; 3]>| -> std::collections::BTreeSet<[u32; 3]> {
        cap.iter()
            .map(|t| {
                let mut key = *t;
                key.sort_unstable();
                key
            })
            .collect()
    };
    let signatures: Vec<std::collections::BTreeSet<[u32; 3]>> = caps.iter().map(signature).collect();
    let boundary_nodes: Vec<u32> = {
        let mut nodes: Vec<u32> = boundary.iter().flatten().copied().collect();
        nodes.sort_unstable();
        nodes.dedup();
        nodes
    };
    let caps: Vec<Vec<[u32; 3]>> = caps
        .iter()
        .map(|cap| {
            let conformed = conform_cap_rim(cap, &boundary_nodes, points, tol);
            if conformed.len() != cap.len() {
                note_split("the cap's rim was split to the nodes the cell's boundary carries");
            }
            // One component's coplanar facets can overlap (a8's struts share face planes), and
            // splitting one facet's rim at the other's vertices makes them offer the SAME
            // triangle - cell 29842's [1, 6, 7] and [7, 6, 1]. It is one piece of surface, kept
            // once; the identity is exact node ids, so no tolerance decides it.
            let mut seen: std::collections::BTreeSet<[u32; 3]> = std::collections::BTreeSet::new();
            conformed.into_iter().filter(|t| seen.insert(sorted_tri(*t))).collect()
        })
        .collect();
    let caps = &caps;
    // **A node the cap passes through is ON the surface.** `conform_cap_rim` splits the cap's rim
    // at boundary nodes lying on it - trace points where the surface meets a cell face - and those
    // are not facet vertices, so the caller's oracle asks the classifier about a point exactly on
    // the surface and gets a coin toss (a8 cell 29842: node 5, in the strut face's plane to the
    // last digit, read "outside" and left a boundary triangle straddling).
    let on_cap: Vec<std::collections::BTreeSet<u32>> =
        caps.iter().map(|cap| cap.iter().flatten().copied().collect()).collect();
    let side_of = |group: usize, node: u32| -> Option<bool> {
        if on_cap[group].contains(&node) {
            return None;
        }
        side_of(group, node)
    };
    let mut pieces: Vec<(Vec<[u32; 3]>, Vec<(usize, bool)>)> =
        vec![(boundary.to_vec(), Vec::new())];
    // Boundary triangles whose side came from their own centroid because every corner is on the
    // surface - the one placement that is a coin toss when the triangle lies IN the surface.
    let mut placed_on_surface: std::collections::BTreeSet<[u32; 3]> =
        std::collections::BTreeSet::new();
    for (group, cap) in caps.iter().enumerate() {
        if cap.is_empty() {
            continue;
        }
        if (0..group).any(|other| signatures[other] == signatures[group]) {
            note_split("a second component's cap is the same triangles - one surface, cut once");
            continue;
        }
        let mut next: Vec<(Vec<[u32; 3]>, Vec<(usize, bool)>)> =
            Vec::with_capacity(pieces.len() + 1);
        for (piece, history) in pieces {
            let (mut above, mut below) = (Vec::new(), Vec::new());
            let mut refused: Option<&'static str> = None;
            for triangle in &piece {
                let mut side: Option<bool> = None;
                for node in triangle {
                    match side_of(group, *node) {
                        None => {}
                        Some(here) => match side {
                            None => side = Some(here),
                            Some(there) if there == here => {}
                            Some(_) => {
                                refused =
                                    Some("a boundary triangle straddles the surface with no node on it");
                                break;
                            }
                        },
                    }
                }
                if refused.is_some() {
                    if DIAG_CELL.with(|c| c.get()) {
                        eprintln!(
                            "[STRADDLE] group {group} triangle {:?} sides {:?} at {:?} cap {:?} in-piece-history {:?}",
                            triangle,
                            triangle.map(|n| side_of(group, n)),
                            triangle.map(|n| points[n as usize]),
                            caps[group],
                            history
                        );
                    }
                    break;
                }
                match side {
                    Some(true) => above.push(*triangle),
                    Some(false) => below.push(*triangle),
                    // Every corner on the surface does not mean the triangle has no side - a face
                    // the surface crosses twice is triangulated with both chords as edges, and the
                    // strip between them has all its corners on the surface while lying squarely in
                    // the material between. §7.6 learned this the same way; the thing being placed
                    // is the triangle's own interior, so ask about that.
                    //
                    // Taking the side from the RUN of boundary triangles the cap's rim does not
                    // separate was tried instead, on the argument that a cell face lying IN the
                    // surface has every triangle like this and gets an arbitrary answer here. It
                    // buys refusals (a3 334 -> 277) and no conformity: `[V6]`'s two-component steps
                    // do not move, a3 gains 731 tets and two duplicate nodes, and `[V9]` loses six.
                    // The rim and the boundary are not the same spelling of the same line often
                    // enough for the runs to be the separator the argument needs.
                    None => match side_of_face(group, *triangle) {
                        Some(true) => {
                            placed_on_surface.insert(sorted_tri(*triangle));
                            above.push(*triangle)
                        }
                        Some(false) => {
                            placed_on_surface.insert(sorted_tri(*triangle));
                            below.push(*triangle)
                        }
                        // Only a SHEET answers None here - a solid's side is the classifier's
                        // inside test, which always answers. A sheet separates no material, so a
                        // boundary triangle lying in it may go to either side: it is put above and
                        // recorded as placed, so the move that relocates on-surface triangles to the
                        // piece they close (D-13) can still take it (a11 cell 18241: the sheet runs
                        // along the cell's face, the split refused, and the whole-cell fan left a
                        // hole in the sheet - `[V8] pinhole_sheet`).
                        None => {
                            placed_on_surface.insert(sorted_tri(*triangle));
                            above.push(*triangle)
                        }
                    },
                }
            }
            if let Some(reason) = refused {
                note_split(reason);
                return None;
            }
            if above.is_empty() || below.is_empty() {
                next.push((piece, history));
                continue;
            }
            // The cap is the surface's own triangles, so the interface this fallback emits IS the
            // input surface rather than whatever a spoke happened to cut. Winding does not matter:
            // every fan tet is oriented positively below, and both the closure test and the volume
            // test are orientation-free.
            let here: Vec<[u32; 3]> = cap
                .iter()
                .copied()
                .filter(|t| in_piece(t, &history))
                .collect();
            if here.is_empty() {
                note_split("the cap reaches the piece's boundary but none of it lies inside");
                next.push((piece, history));
                continue;
            }
            above.extend(here.iter().copied());
            below.extend(here.iter().copied());
            let mut above_history = history.clone();
            above_history.push((group, true));
            let mut below_history = history;
            below_history.push((group, false));
            next.push((above, above_history));
            next.push((below, below_history));
        }
        pieces = next;
    }
    // **One piece is a cell, not a refusal** - when the surface lies in the cell's own faces, the
    // cell holds one material (on a8 most of 534 "no surface separates" declines). Declining sent it
    // to the whole-cell fan, which seeds every fan tet on its own; one piece is filled or fanned
    // below like any other and takes one label (plan M-2.3's population, 2026-09-29).
    if pieces.is_empty() {
        note_split("no surface separates the cell into two pieces");
        return None;
    }
    // Only when no cap is left at all: every triangle the surface offered lay in one of the cell's
    // own faces and was dropped, so nothing of it is inside. A cap that IS inside and still
    // separates nothing is a surface passing through the cell, and one label there is wrong - it
    // cost a8 a misattributed cell when this accepted any single piece.
    if pieces.len() == 1 {
        if caps.iter().any(|cap| !cap.is_empty()) {
            note_split("no surface separates the cell into two pieces");
            return None;
        }
        note_split("one piece: every cap lay in a cell face");
    }
    // A triangle carried twice by one piece is an edge carried four times, which `orient_soup`
    // cannot walk and the volume double-counts. It arises where a cap lies on an earlier cut and is
    // kept for both sides: two components in exact contact declare the same geometry twice.
    let mut pieces: Vec<Vec<[u32; 3]>> = pieces
        .into_iter()
        .map(|(mut soup, _)| {
            soup.sort_by_key(|t| {
                let mut key = *t;
                key.sort_unstable();
                key
            });
            soup.dedup_by_key(|t| {
                let mut key = *t;
                key.sort_unstable();
                key
            });
            soup
        })
        .collect();
    // The moves and the shedding below feed each other - a piece may close only once a sheet is
    // shed from it and then a triangle moved into it (reference case 2, cell 44176) - so they
    // run in alternation, a bounded number of rounds.
    for _round in 0..3 {
    // **A triangle lying IN the surface has no side, so its placement may be wrong - move it to
    // where it closes a piece.** A facet bent over a cell edge has part of itself in a cell face;
    // that part coincides with a boundary triangle whose corners are all on the surface, and the
    // centroid test that places it is asking about a point on the surface. On a4 it put the
    // triangle below, leaving the piece above open along two edges and the piece below carrying
    // it as an appendix (plan M-2.3, 2026-09-29). A move is kept when it closes the piece it goes
    // to and lowers the open-edge count of the piece it leaves; the flap shedding below finishes
    // that piece, and the partition check still decides (a3's four cells where a triangle both
    // components' caps share left a fin: 2026-09-30). Triangles are visited in key order.
    if pieces.len() > 1 && !placed_on_surface.is_empty() {
        let open_edges = |soup: &[[u32; 3]]| -> usize {
            let mut uses: BTreeMap<[u32; 2], usize> = BTreeMap::new();
            for t in soup {
                for slot in 0..3 {
                    let (a, b) = (t[slot], t[(slot + 1) % 3]);
                    *uses.entry(if a <= b { [a, b] } else { [b, a] }).or_insert(0) += 1;
                }
            }
            uses.values().filter(|n| **n % 2 == 1).count()
        };
        for key in &placed_on_surface {
            let Some(from) = pieces
                .iter()
                .position(|p| p.iter().any(|t| sorted_tri(*t) == *key))
            else {
                continue;
            };
            let at = pieces[from].iter().position(|t| sorted_tri(*t) == *key).unwrap_or(0);
            let before_from = open_edges(&pieces[from]);
            if before_from == 0 {
                continue;
            }
            let mut without = pieces[from].clone();
            let moved = without.remove(at);
            let after_from = open_edges(&without);
            let mut best: Option<(usize, usize)> = None;
            for to in 0..pieces.len() {
                if to == from || pieces[to].iter().any(|t| sorted_tri(*t) == *key) {
                    continue;
                }
                let mut with = pieces[to].clone();
                with.push(moved);
                let gain = (before_from + open_edges(&pieces[to]))
                    .saturating_sub(after_from + open_edges(&with));
                if after_from < before_from
                    && open_edges(&with) == 0
                    && best.is_none_or(|(_, g)| gain > g)
                {
                    best = Some((to, gain));
                }
            }
            if let Some((to, _)) = best {
                pieces[from] = without;
                pieces[to].push(moved);
                note_split("a triangle lying in the surface was moved to the piece it closes");
            }
        }
        // **A patch of such triangles moves as one.** Where a surface coincides with part of a
        // cell face (a8's struts on lattice planes: cell 425581's face x = 0.1713 carries the
        // surface over 0-4-1-2-5), every face triangle of that part is placed by its centroid, so
        // the patch can land whole in the wrong piece and no single-triangle move closes anything.
        // The on-surface triangles of one piece are grouped by shared edges and each group is
        // offered whole, under the same rule.
        for from in 0..pieces.len() {
            let before_from = open_edges(&pieces[from]);
            let members: Vec<usize> = (0..pieces[from].len())
                .filter(|at| placed_on_surface.contains(&sorted_tri(pieces[from][*at])))
                .collect();
            if members.len() < 2 {
                continue;
            }
            let mut group_of: Vec<usize> = (0..members.len()).collect();
            fn root(group_of: &mut [usize], mut x: usize) -> usize {
                while group_of[x] != x {
                    group_of[x] = group_of[group_of[x]];
                    x = group_of[x];
                }
                x
            }
            for a in 0..members.len() {
                for b in a + 1..members.len() {
                    let (ta, tb) = (pieces[from][members[a]], pieces[from][members[b]]);
                    // Joined across a shared edge only when the two lie in one plane: a patch of
                    // surface coinciding with a cell face is flat, and joining through a corner
                    // into the neighbouring faces' on-surface triangles merged reference case 3's
                    // cell 84796 patch with four triangles of other faces into one group that
                    // no move could place.
                    let coplanar = {
                        let [p0, p1, p2] = ta.map(|id| points[id as usize]);
                        let normal = p1.sub(p0).cross(p2.sub(p0));
                        let length = normal.dot(normal).sqrt();
                        let scale = [p1.sub(p0), p2.sub(p1), p0.sub(p2)]
                            .iter()
                            .map(|d| d.dot(*d).sqrt())
                            .fold(0.0f64, f64::max);
                        length > 0.0
                            && tb.iter().all(|id| {
                                (normal.scale(1.0 / length).dot(points[*id as usize].sub(p0))).abs()
                                    <= scale * 1.0e-9
                            })
                    };
                    if coplanar && ta.iter().filter(|n| tb.contains(n)).count() >= 2 {
                        let (ra, rb) = (root(&mut group_of, a), root(&mut group_of, b));
                        if ra != rb {
                            group_of[ra.max(rb)] = ra.min(rb);
                        }
                    }
                }
            }
            let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
            for slot in 0..members.len() {
                let r = root(&mut group_of, slot);
                groups.entry(r).or_default().push(members[slot]);
            }
            for group in groups.values() {
                if group.len() < 2 {
                    continue;
                }
                let moved: Vec<[u32; 3]> = group.iter().map(|at| pieces[from][*at]).collect();
                let keys: std::collections::BTreeSet<[u32; 3]> =
                    moved.iter().map(|t| sorted_tri(*t)).collect();
                let without: Vec<[u32; 3]> = pieces[from]
                    .iter()
                    .copied()
                    .filter(|t| !keys.contains(&sorted_tri(*t)))
                    .collect();
                let after_from = open_edges(&without);
                if after_from > before_from || (before_from > 0 && after_from == before_from) {
                    continue;
                }
                let target = (0..pieces.len()).find(|to| {
                    *to != from
                        && open_edges(&pieces[*to]) > 0
                        && !pieces[*to].iter().any(|t| keys.contains(&sorted_tri(*t)))
                        && {
                            let mut with = pieces[*to].clone();
                            with.extend(moved.iter().copied());
                            open_edges(&with) == 0
                        }
                });
                if let Some(to) = target {
                    pieces[from] = without;
                    pieces[to].extend(moved);
                    note_split("a patch of triangles lying in the surface was moved to the piece it closes");
                    break;
                }
            }
        }
    }
    // **A flap is a copy of a triangle the other side carries.** A cap is shared by both sides of
    // its own cut, and where two components meet one of its triangles can land in a piece it
    // does not bound, open along two edges (a3 cell 97751: [20, 14, 5], whose node 5 has all its
    // boundary triangles in the other piece). For a piece that does not close, a triangle that
    // another piece also carries is removed while that lowers the open-edge count; the piece is
    // kept so only if it ends closed, and restored otherwise.
    if pieces.len() > 1 {
        let open_edges = |soup: &[[u32; 3]]| -> usize {
            let mut uses: BTreeMap<[u32; 2], usize> = BTreeMap::new();
            for t in soup {
                for slot in 0..3 {
                    let (a, b) = (t[slot], t[(slot + 1) % 3]);
                    *uses.entry(if a <= b { [a, b] } else { [b, a] }).or_insert(0) += 1;
                }
            }
            uses.values().filter(|n| **n % 2 == 1).count()
        };
        // "Another piece carries it" is read from the pieces as they were BEFORE any shedding:
        // a fin of cap both halves received (reference case 1, cell 27812: [7, 4, 10] along the
        // cell edge 4-7) is a flap in both, and shedding it from the first piece must not stop the
        // second from shedding it too.
        let before_shedding: Vec<Vec<[u32; 3]>> = pieces.clone();
        for at in 0..pieces.len() {
            if open_edges(&pieces[at]) == 0 {
                continue;
            }
            let elsewhere: std::collections::BTreeSet<[u32; 3]> = before_shedding
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != at)
                .flat_map(|(_, p)| p.iter().map(|t| sorted_tri(*t)))
                .collect();
            // A piece made only of triangles other pieces carry bounds no volume: it is a sheet of
            // cap left where two components' caps coincide (a6a's contact plane, cells 29954 and
            // 49391 - a "piece" of one or three shared cap triangles). It is dropped.
            if pieces[at].iter().all(|t| elsewhere.contains(&sorted_tri(*t))) {
                pieces[at].clear();
                note_split("a piece made only of triangles other pieces carry was dropped");
                continue;
            }
            let mut trial = pieces[at].clone();
            loop {
                let open = open_edges(&trial);
                if open == 0 {
                    break;
                }
                let mut best: Option<(usize, usize)> = None;
                for (slot, t) in trial.iter().enumerate() {
                    if !elsewhere.contains(&sorted_tri(*t)) {
                        continue;
                    }
                    let mut without = trial.clone();
                    without.remove(slot);
                    let after = open_edges(&without);
                    if after < open && best.is_none_or(|(_, b)| after < b) {
                        best = Some((slot, after));
                    }
                }
                if let Some((slot, _)) = best {
                    trial.remove(slot);
                    continue;
                }
                // No single triangle helps: a SHEET another piece carries (reference case 2,
                // cell 44176 - five triangles where two components' caps coincide) opens more
                // edges when its middle goes first. Offer each edge-connected run of carried
                // triangles whole.
                let carried: Vec<usize> = (0..trial.len())
                    .filter(|slot| elsewhere.contains(&sorted_tri(trial[*slot])))
                    .collect();
                let mut run_of: Vec<usize> = (0..carried.len()).collect();
                fn root(run_of: &mut [usize], mut x: usize) -> usize {
                    while run_of[x] != x {
                        run_of[x] = run_of[run_of[x]];
                        x = run_of[x];
                    }
                    x
                }
                for a in 0..carried.len() {
                    for b in a + 1..carried.len() {
                        let (ta, tb) = (trial[carried[a]], trial[carried[b]]);
                        if ta.iter().filter(|n| tb.contains(n)).count() >= 2 {
                            let (ra, rb) = (root(&mut run_of, a), root(&mut run_of, b));
                            if ra != rb {
                                run_of[ra.max(rb)] = ra.min(rb);
                            }
                        }
                    }
                }
                let mut runs: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
                for slot in 0..carried.len() {
                    let r = root(&mut run_of, slot);
                    runs.entry(r).or_default().push(carried[slot]);
                }
                let mut best_run: Option<(Vec<usize>, usize)> = None;
                for run in runs.values().filter(|run| run.len() >= 2) {
                    let without: Vec<[u32; 3]> = trial
                        .iter()
                        .enumerate()
                        .filter(|(slot, _)| !run.contains(slot))
                        .map(|(_, t)| *t)
                        .collect();
                    let after = open_edges(&without);
                    if after < open && best_run.as_ref().is_none_or(|(_, b)| after < *b) {
                        best_run = Some((run.clone(), after));
                    }
                }
                let Some((run, _)) = best_run else { break };
                trial = trial
                    .iter()
                    .enumerate()
                    .filter(|(slot, _)| !run.contains(slot))
                    .map(|(_, t)| *t)
                    .collect();
            }
            // Kept when the piece closes, or - so a later move can finish it - when the shedding
            // at least lowered its open edges using only triangles other pieces carry.
            let before = open_edges(&pieces[at]);
            if trial.len() < pieces[at].len()
                && !trial.is_empty()
                && (open_edges(&trial) == 0 || open_edges(&trial) < before)
            {
                pieces[at] = trial;
                note_split("a flap carried by another piece was removed");
            }
        }
    }
    }
    pieces.retain(|piece| !piece.is_empty());
    // **Two pieces open along the same edges are one piece cut by a fin.** Where a surface lies in
    // part of a cell face and leaves it only as a cap that separates nothing (reference case 3,
    // cells 497208, 511260, 617572, 631524: the coincident face patch went to one piece by its
    // centroids and every other boundary triangle to the other), neither half closes and their
    // union, with the cap triangles both carry removed, is exactly the cell's boundary. Merged,
    // it is one piece - the same statement D-12 makes when no cap is left at all.
    let open_set = |soup: &[[u32; 3]]| -> std::collections::BTreeSet<[u32; 2]> {
        let mut uses: BTreeMap<[u32; 2], usize> = BTreeMap::new();
        for t in soup {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *uses.entry(if a <= b { [a, b] } else { [b, a] }).or_insert(0) += 1;
            }
        }
        uses.into_iter().filter(|(_, n)| n % 2 == 1).map(|(e, _)| e).collect()
    };
    let mut merged_any = false;
    'pairs: for a in 0..pieces.len() {
        let open_a = open_set(&pieces[a]);
        if open_a.is_empty() {
            continue;
        }
        for b in a + 1..pieces.len() {
            if open_set(&pieces[b]) != open_a {
                continue;
            }
            if DIAG_CELL.with(|c| c.get()) {
                let at = |id: u32| points[id as usize];
                eprintln!(
                    "[SPLIT-FIN] pieces {a} ({} tris) and {b} ({} tris) open along {:?}",
                    pieces[a].len(),
                    pieces[b].len(),
                    open_a.iter().map(|e| (e, at(e[0]), at(e[1]))).collect::<Vec<_>>()
                );
            }
            // **First, a hole both pieces share may be a missing piece of the cut between them**
            // (plan M-2.3, a3 bg8 L0 cell 1122: the sphere's cap stopped one quad short of the
            // corner where it meets the cube, the wedge inside the sphere and the cube-only rest
            // came out open along the same four edges, and merging them dropped the sphere's cut
            // and labelled the wedge cube-only). When the open edges are one simple loop, fan it
            // from one of its own vertices - no triangle coplanar with a boundary triangle it
            // shares an edge with, so nothing lands in a frozen cell face - and give the patch to
            // both. Kept only when both pieces then close; the partition check below still has
            // the last word. Otherwise the two are merged as before.
            let mut interior: Option<u32> = None;
            let mut found = loop_patch(&open_a, &pieces[a], &pieces[b], boundary, points, None);
            'interior: {
            if found.is_none() {
                // No fan from the loop's own vertices: one point at the mean of the loop's vertices,
                // which lies inside the cell whenever any of them does (a3 bg8 L0 cell 1122).
                let mut ids: Vec<u32> = open_a.iter().flatten().copied().collect();
                ids.sort_unstable();
                ids.dedup();
                let mean = ids
                    .iter()
                    .fold(Vec3::new(0.0, 0.0, 0.0), |s, i| s.add(points[*i as usize]))
                    .scale(1.0 / ids.len().max(1) as f64);
                // The patch is a piece of the cut, so its point belongs on the surface: onto the
                // plane of the first cap triangle (key order) sharing an edge with the loop. A mean
                // left off the surface anchors the patch's corner off it (a8 bg12 L0: on-surface
                // share 98.343 -> 97.585 % before this).
                let neighbour = caps
                    .iter()
                    .flatten()
                    .filter(|t| (0..3).any(|k| {
                        let (x, y) = (t[k], t[(k + 1) % 3]);
                        open_a.contains(&if x <= y { [x, y] } else { [y, x] })
                    }))
                    .min_by_key(|t| sorted_tri(**t))
                    .copied();
                // Only a loop lying (nearly) in that cap triangle's plane is a hole IN the surface;
                // a loop bent across several facets (a8's crossing struts) would put the patch off
                // it - a8 bg12 L0 lost 0.8 points of on-surface share and gained 0.9 % misattributed
                // volume when every loop was patched. Measured, the two populations sit far apart:
                // a3 cell 1122's loop is off the plane by 1.7 % of its size, a8's by 26-111 %.
                let planar = neighbour.and_then(|t| {
                    let [p0, p1, p2] = t.map(|i| points[i as usize]);
                    let n = p1.sub(p0).cross(p2.sub(p0));
                    let l2 = n.dot(n);
                    if l2 <= 0.0 {
                        return None;
                    }
                    let reach = ids
                        .iter()
                        .map(|i| points[*i as usize].sub(mean).dot(points[*i as usize].sub(mean)).sqrt())
                        .fold(0.0f64, f64::max);
                    let off = ids
                        .iter()
                        .map(|i| (points[*i as usize].sub(p0).dot(n) / l2.sqrt()).abs())
                        .fold(0.0f64, f64::max);
                    (off <= LOOP_PLANAR_FRAC * reach.max(f64::MIN_POSITIVE))
                        .then(|| mean.sub(n.scale(mean.sub(p0).dot(n) / l2)))
                });
                let Some(mean) = planar else {
                    found = None;
                    break 'interior;
                };
                let id = points.len() as u32;
                points.push(mean);
                found = loop_patch(&open_a, &pieces[a], &pieces[b], boundary, points, Some(id));
                if found.is_some() {
                    interior = Some(id);
                } else {
                    points.pop();
                }
            }
            }
            if let Some(patch) = found {
                let mut with_a = pieces[a].clone();
                let mut with_b = pieces[b].clone();
                with_a.extend(patch.iter().copied());
                with_b.extend(patch.iter().map(|t| [t[0], t[2], t[1]]));
                if open_set(&with_a).is_empty() && open_set(&with_b).is_empty() {
                    pieces[a] = with_a;
                    pieces[b] = with_b;
                    note_split(if interior.is_some() {
                        "two pieces open along the same loop were closed by a patch around one interior point"
                    } else {
                        "two pieces open along the same loop were closed by one patch"
                    });
                    continue 'pairs;
                }
                if interior.is_some() {
                    points.pop();
                }
            }
            let keys_b: BTreeMap<[u32; 3], usize> = pieces[b]
                .iter()
                .fold(BTreeMap::new(), |mut m, t| {
                    *m.entry(sorted_tri(*t)).or_insert(0) += 1;
                    m
                });
            let keys_a: std::collections::BTreeSet<[u32; 3]> =
                pieces[a].iter().map(|t| sorted_tri(*t)).collect();
            let union: Vec<[u32; 3]> = pieces[a]
                .iter()
                .filter(|t| !keys_b.contains_key(&sorted_tri(**t)))
                .chain(pieces[b].iter().filter(|t| !keys_a.contains(&sorted_tri(**t))))
                .copied()
                .collect();
            if !union.is_empty() && open_set(&union).is_empty() {
                pieces[a] = union;
                pieces[b].clear();
                merged_any = true;
                note_split("two pieces open along the same edges were one piece cut by a fin");
                continue 'pairs;
            }
        }
    }
    if merged_any {
        pieces.retain(|piece| !piece.is_empty());
    }
    if pieces.is_empty() {
        note_split("no surface separates the cell into two pieces");
        return None;
    }
    let soup_volume = |soup: &[[u32; 3]], points: &[Vec3]| -> f64 {
        let mut sum = 0.0;
        for t in soup {
            let p = [
                points[t[0] as usize],
                points[t[1] as usize],
                points[t[2] as usize],
            ];
            sum += p[0].cross(p[1]).dot(p[2]) / 6.0;
        }
        sum.abs()
    };
    // **The cell's own volume must be read from an ORIENTED soup too.** The boundary arrives as the
    // four faces' triangulations with no shared winding, and `p0 . (p1 x p2)` summed over an
    // unoriented soup is not a volume - it was the reference this test compared against, and it made
    // the comparison meaningless.
    let Some(oriented_boundary) = orient_soup(boundary) else {
        note_split("the cell's own boundary is not a closed manifold");
        return None;
    };
    let whole = soup_volume(&oriented_boundary, points);
    let mut tets: Vec<[u32; 4]> = Vec::new();
    let mut regions: Vec<u32> = Vec::new();
    let mut summed = 0.0;
    // **A piece closed in more than one shell is several pieces.** A cut can leave one side of a
    // cell as two disjoint solids that share no edge (a8: 6 cells refused as "closed but in more
    // than one shell"). Each shell that closes on its own becomes its own piece with its own region,
    // so the caller samples each for its material; a shell NESTED in another would double-count
    // volume and is still refused by the partition check below.
    let pieces: Vec<Vec<[u32; 3]>> = pieces
        .into_iter()
        .flat_map(|piece| {
            if orient_soup(&piece).is_some() {
                return vec![piece];
            }
            let shells = crate::meshgen::junction::split_soup_components(&piece);
            if shells.len() > 1 && shells.iter().all(|shell| orient_soup(shell).is_some()) {
                note_split("a piece closed in several shells was split into them");
                return shells.into_iter().map(|shell| shell.to_vec()).collect();
            }
            // **Two solids pinched along an edge.** Where a body's sharp edge lies on a cell edge
            // (S7 snapped it there), the side outside the body wraps round it in two sectors that
            // touch only along that edge: one soup whose pinch edge carries four triangles and
            // cannot be oriented (a3 cell 80037). Joining triangles only across edges carried
            // exactly twice separates the sectors; each must then close on its own.
            let pinched = manifold_components(&piece);
            if pinched.len() > 1 && pinched.iter().all(|shell| orient_soup(shell).is_some()) {
                note_split("a piece pinched along an edge was split into its sectors");
                pinched
            } else {
                vec![piece]
            }
        })
        .collect();
    'pieces: for (region, piece) in pieces.iter().enumerate() {
        // Closed and consistently wound, or the cap did not cover the cross-section and the piece
        // is not a body. Both questions are the one walk.
        let Some(piece) = orient_soup(piece).or_else(|| orient_soup_pinched(piece, points)) else {
            note_split("a piece's surface does not close - the cut does not span the cell");
            note_split(soup_defect(piece));
            if DIAG_CELL.with(|c| c.get()) {
                let mut uses: BTreeMap<[u32; 2], usize> = BTreeMap::new();
                for t in piece.iter() {
                    for k in 0..3 {
                        let (a, b) = (t[k], t[(k + 1) % 3]);
                        *uses.entry(if a <= b { [a, b] } else { [b, a] }).or_insert(0) += 1;
                    }
                }
                let heavy: Vec<([u32; 2], usize)> = uses.iter().filter(|(_, n)| **n != 2).map(|(e, n)| (*e, *n)).collect();
                let mut ids: Vec<u32> = piece.iter().flatten().copied().collect();
                ids.sort_unstable();
                ids.dedup();
                eprintln!(
                    "[BAD-PIECE] edges not twice {:?} tris {:?} points {:?}",
                    heavy,
                    piece,
                    ids.iter().map(|i| (*i, points[*i as usize])).collect::<Vec<_>>()
                );
            }
            // **And which side of the join the open edge is on.** An edge the CELL's own
            // triangulation carries and the cap does not is a cut that stops short of the boundary;
            // one only the cap carries is a cut that reaches past it, spelled with different nodes.
            // They need different work, and a3 shows 213 of the first against 107 of the second.
            {
                let cell_edges: std::collections::BTreeSet<[u32; 2]> = boundary
                    .iter()
                    .flat_map(|t| {
                        (0..3).map(move |slot| {
                            let (a, b) = (t[slot], t[(slot + 1) % 3]);
                            if a <= b { [a, b] } else { [b, a] }
                        })
                    })
                    .collect();
                let mut uses: BTreeMap<[u32; 2], usize> = BTreeMap::new();
                for t in piece {
                    for slot in 0..3 {
                        let (a, b) = (t[slot], t[(slot + 1) % 3]);
                        *uses.entry(if a <= b { [a, b] } else { [b, a] }).or_insert(0) += 1;
                    }
                }
                let (mut of_cell, mut of_cap) = (0usize, 0usize);
                for (edge, count) in &uses {
                    if *count != 1 {
                        continue;
                    }
                    if cell_edges.contains(edge) {
                        of_cell += 1;
                    } else {
                        of_cap += 1;
                    }
                }
                if of_cell > 0 {
                    note_split("    the open edge is one the CELL's triangulation carries");
                }
                if DIAG_CELL.with(|c| c.get()) {
                    for (edge, count) in &uses {
                        if *count != 2 {
                            eprintln!(
                                "[OPEN-EDGE] {:?} x{count} cell-edge {} at {:?} {:?}",
                                edge,
                                cell_edges.contains(edge),
                                points[edge[0] as usize],
                                points[edge[1] as usize]
                            );
                        }
                    }
                    for (group, cap) in caps.iter().enumerate() {
                        eprintln!("[OPEN-CAP] group {group} {:?}", cap);
                    }
                    eprintln!("[OPEN-PIECE] {:?}", piece);
                    let mut ids: Vec<u32> = piece.iter().flatten().copied().collect();
                    ids.sort_unstable();
                    ids.dedup();
                    for id in ids {
                        eprintln!("[OPEN-NODE] {id} {:?}", points[id as usize]);
                    }
                    eprintln!("[OPEN-BOUNDARY] {:?}", boundary);
                    for (other, soup) in pieces.iter().enumerate() {
                        eprintln!("[ALL-PIECES] {other} {:?}", soup);
                    }
                    eprintln!("[ON-SURFACE-PLACED] {:?}", placed_on_surface);
                }
                if of_cap > 0 {
                    note_split("    the open edge is one only the CAP carries");
                }
            }
            return None;
        };
        let piece = &piece;
        let mut nodes: Vec<u32> = piece.iter().flatten().copied().collect();
        nodes.sort_unstable();
        nodes.dedup();
        // **A piece is CONVEX with a prescribed boundary and no interior constraint, which is the
        // easy case of the very kernel that declined the cell.** The cell declined because of its
        // facets; here the facet has become part of the piece's own boundary, so the only thing left
        // to recover is the hull - and that succeeds far more often. The reward is threefold: no new
        // node, fewer tets, and a Delaunay tetrahedralisation instead of a fan of slivers. A fan
        // cones a flat-ish piece to one point and every tet it makes is a pancake, which is where
        // both the element count and the dihedral floor were going.
        let filled = (|| {
            if nodes.iter().any(|n| *n as usize >= keys.len()) {
                return None;
            }
            let local: BTreeMap<u32, u32> = nodes
                .iter()
                .enumerate()
                .map(|(slot, node)| (*node, slot as u32))
                .collect();
            let sub_points: Vec<Vec3> = nodes.iter().map(|n| points[*n as usize]).collect();
            let sub_keys: Vec<NodeKey> = nodes.iter().map(|n| keys[*n as usize]).collect();
            let sub_boundary: Vec<[u32; 3]> = piece
                .iter()
                .map(|t| [local[&t[0]], local[&t[1]], local[&t[2]]])
                .collect();
            constrained_tets(&sub_points, &sub_keys, &sub_boundary, &[], tol)
                .map_err(|reason| {
                    note_split(match reason {
                        "the boundary is split differently, but on the same nodes" => {
                            "piece refused: the hull splits the boundary differently"
                        }
                        "the boundary uses a node that is not on the hull" => {
                            "piece refused: a boundary node is not on the hull"
                        }
                        "the hull carries a node the boundary has never heard of" => {
                            "piece refused: the hull carries an extra node"
                        }
                        "a tet is thinner than the node quantum" => {
                            "piece refused: a tet is thinner than the node quantum"
                        }
                        "the points have no tetrahedralisation" => {
                            "piece refused: the points have no tetrahedralisation"
                        }
                        _ => "piece refused: some other reason",
                    })
                })
                .ok()
                .map(|sub| {
                    sub.iter()
                        .map(|t| {
                            [
                                nodes[t[0] as usize],
                                nodes[t[1] as usize],
                                nodes[t[2] as usize],
                                nodes[t[3] as usize],
                            ]
                        })
                        .collect::<Vec<[u32; 4]>>()
                })
        })();
        match filled {
            Some(sub) => {
                note_split("a piece was tetrahedralised, not fanned");
                for piece_tet in sub {
                    tets.push(piece_tet);
                    regions.push(region as u32);
                }
            }
            None => {
                let mut centroid = Vec3::new(0.0, 0.0, 0.0);
                for node in &nodes {
                    centroid = centroid.add(points[*node as usize]);
                }
                let centroid = centroid.scale(1.0 / nodes.len() as f64);
                // **The centre is one candidate apex, not the only one** (plan M-2.1 residue,
                // 2026-09-29). Any point strictly inside the piece's kernel fans it validly, and
                // for a point off the boundary "every face takes the same exact orientation sign"
                // IS the kernel test - so the guard below is unchanged and only the apex moves.
                // A non-star centroid was the fallback's largest refusal (a1 all of its stranded
                // area, a8 three quarters). Candidates in a fixed order, first that passes wins:
                // the centroid, the midpoints from it to each vertex, then a grid over the box.
                let sign_of = |apex: Vec3| -> Vec<i8> {
                    piece
                        .iter()
                        .map(|t| {
                            crate::meshgen::predicates::orient3d_filtered(
                                points[t[0] as usize],
                                points[t[1] as usize],
                                points[t[2] as usize],
                                apex,
                            )
                            .0
                        })
                        .collect()
                };
                let sees_all = |signs: &[i8]| {
                    !signs.is_empty()
                        && signs[0] != 0
                        && signs.iter().all(|s| *s == signs[0])
                };
                // **Seen from the right side is not enough; it must be seen from above `tol`.** An
                // apex a few ULP off a boundary triangle's plane passes the exact sign test and gives
                // a fan tet of height ~1e-23, whose orientation the write's denormalisation then
                // flips (a6b_r's cell 70169: `[V1]` -1.5e-23 and four folded faces around it). Same
                // bound as §7.4's thin-tet rule: height below `tol` is not an element.
                let clear_of = |apex: Vec3| -> bool {
                    piece.iter().all(|t| {
                        let (a, b, c) = (
                            points[t[0] as usize],
                            points[t[1] as usize],
                            points[t[2] as usize],
                        );
                        let n = b.sub(a).cross(c.sub(a));
                        let area2 = n.dot(n).sqrt();
                        area2 > 0.0 && (n.dot(apex.sub(a)) / area2).abs() > tol
                    })
                };
                // **Clear of the cell's other pieces too.** Each piece picks its apex alone, and an
                // apex can land on a sibling's fan face or put one of the sibling's nodes on its own
                // - a T-junction inside one cell that S8's repair may refuse (p1 under the feature
                // envelope, cell 668078: apex 322428 on the face (312740, 312743, 322429)). Within
                // `[V3]`'s own 1e-9 (S8 runs with diagonal 1), so it changes only an apex `[V3]`
                // would fail.
                let emitted: Vec<[u32; 4]> = tets.clone();
                let near = |p: Vec3, t: [Vec3; 3]| {
                    let q = crate::geometry::closest::closest_on_triangle(&[p.x, p.y, p.z], &[t[0].x, t[0].y, t[0].z], &[t[1].x, t[1].y, t[1].z], &[t[2].x, t[2].y, t[2].z]);
                    let d = Vec3::new(q[0] - p.x, q[1] - p.y, q[2] - p.z);
                    d.dot(d) <= 1.0e-18
                };
                let conflicts = |apex: Vec3| -> bool {
                    if emitted.is_empty() {
                        return false;
                    }
                    let mut old_nodes: Vec<u32> = emitted.iter().flatten().copied().collect();
                    old_nodes.sort_unstable();
                    old_nodes.dedup();
                    piece.iter().any(|t| {
                        [[t[0], t[1]], [t[1], t[2]], [t[2], t[0]]].iter().any(|e| {
                            let face = [points[e[0] as usize], points[e[1] as usize], apex];
                            old_nodes.iter().any(|n| !e.contains(n) && near(points[*n as usize], face))
                        })
                    })
                };
                let sees_all_clear = |apex: Vec3| sees_all(&sign_of(apex)) && clear_of(apex) && !conflicts(apex);
                let mut centre = centroid;
                if !sees_all_clear(centroid) {
                    let mut candidates: Vec<Vec3> = nodes
                        .iter()
                        .map(|n| centroid.add(points[*n as usize]).scale(0.5))
                        .collect();
                    let (mut lo, mut hi) = (centroid, centroid);
                    for n in &nodes {
                        let q = points[*n as usize];
                        lo = Vec3::new(lo.x.min(q.x), lo.y.min(q.y), lo.z.min(q.z));
                        hi = Vec3::new(hi.x.max(q.x), hi.y.max(q.y), hi.z.max(q.z));
                    }
                    for i in 1..6 {
                        for j in 1..6 {
                            for k in 1..6 {
                                let f = |a: f64, b: f64, s: usize| a + (b - a) * s as f64 / 6.0;
                                candidates.push(Vec3::new(
                                    f(lo.x, hi.x, i),
                                    f(lo.y, hi.y, j),
                                    f(lo.z, hi.z, k),
                                ));
                            }
                        }
                    }
                    if let Some(found) = candidates.into_iter().find(|c| sees_all_clear(*c)) {
                        note_split("a non-star piece was fanned from a kernel point, not its centre");
                        centre = found;
                    } else if let Some(found) = kernel_vertex_mean(piece, points)
                        .filter(|c| sees_all_clear(*c))
                    {
                        // The grid can step over a thin kernel; the kernel polytope's own vertices
                        // cannot. Their mean is interior whenever the kernel has an interior.
                        note_split("a non-star piece was fanned from its kernel's vertex mean");
                        centre = found;
                    }
                }
                // **A fan is valid only if the apex sees every face of the piece from the same
                // side** (plan MG-15). `piece` is consistently wound, so over a star-shaped piece
                // every face takes the same orientation sign against the apex. A face of the other
                // sign is one the apex sees from behind: its fan tet is inverted, and swapping two
                // of its nodes - which this loop used to do - makes it positive and lays it over
                // its neighbours. That was every one of the gated path's folded faces (a1 952, a3
                // 1,382, a8 1,766). The piece-volume test below cannot see it: it sums the piece's
                // own enclosed volume, not the fan's.
                // Only the centre. Fanning from one of the piece's own corners instead was tried
                // (2026-09-26): a sign test over the faces away from the corner is not sufficient
                // at a reflex corner, and it brought back 12 folded faces and an inverted tet on
                // a3. A piece its centre does not see whole is declined, and the cell takes the
                // whole-cell fan, which is always valid (a lattice cell is convex).
                let signs: Vec<i8> = piece
                    .iter()
                    .map(|t| {
                        crate::meshgen::predicates::orient3d_filtered(
                            points[t[0] as usize],
                            points[t[1] as usize],
                            points[t[2] as usize],
                            centre,
                        )
                        .0
                    })
                    .collect();
                if signs.iter().any(|s| *s == 0) {
                    note_split("a fan tet is degenerate");
                    return None;
                }
                if signs.iter().any(|s| *s != signs[0]) || !clear_of(centre) || conflicts(centre) {
                    // **A boundary vertex can be the apex** (plan M-2.3): a piece star-shaped from
                    // one of its own vertices is the cone of that vertex over every triangle not
                    // incident to it - no node is added, so J1 cannot notice. Vertices in key order;
                    // the first whose every opposite triangle is strictly on one side, and clear of
                    // its plane by `tol`, is taken.
                    let mut vertex_order: Vec<u32> = nodes.clone();
                    vertex_order.sort_by_key(|n| keys.get(*n as usize).copied());
                    let vertex_fan = vertex_order.iter().find_map(|v| {
                        let apex = points[*v as usize];
                        let opposite: Vec<[u32; 3]> =
                            piece.iter().filter(|t| !t.contains(v)).copied().collect();
                        if opposite.is_empty() {
                            return None;
                        }
                        let mut sign = 0i8;
                        for t in &opposite {
                            let (a, b, c) =
                                (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
                            let side = crate::meshgen::predicates::orient3d_filtered(a, b, c, apex).0;
                            if side == 0 || (sign != 0 && side != sign) {
                                return None;
                            }
                            sign = side;
                            let n = b.sub(a).cross(c.sub(a));
                            let len = n.dot(n).sqrt();
                            if !(len > 0.0) || (n.dot(apex.sub(a)) / len).abs() <= tol {
                                return None;
                            }
                        }
                        Some((*v, opposite))
                    });
                    if let Some((v, opposite)) = vertex_fan {
                        note_split("a non-star piece was fanned from one of its own vertices");
                        for t in opposite {
                            tets.push([t[0], t[1], t[2], v]);
                            regions.push(region as u32);
                        }
                        summed += soup_volume(piece, points);
                        continue;
                    }
                    // **An advancing front on the piece's own vertices** (plan M-2.3): what the
                    // carve below could not do on any of a6a bg12 L0's eight refused pieces, and
                    // seven of them need no new point at all.
                    let mut stuck: Option<[u32; 3]> = None;
                    let mut left = FRONT_BUDGET;
                    if let Some(filled) = fill_by_front(piece, points, tol, None, &mut left, &mut stuck) {
                        note_split("a non-star piece was filled by an advancing front");
                        for tet in filled {
                            tets.push(tet);
                            regions.push(region as u32);
                        }
                        summed += soup_volume(piece, points);
                        continue;
                    }
                    // No apex sees the whole piece: tetrahedralise its hull with the piece as a
                    // constraint and carve off the outside (`fill_non_convex`). When that stalls on
                    // piece edges that are all inside the cell, ask the caller to split them.
                    // **A missing edge on the cell's boundary gets help from inside** (plan M-2.3). It
                    // may not be split - its faces are frozen for the neighbour (J1) - but a point a
                    // little inside the piece beside it changes the hull's Delaunay there and lets the
                    // recovery reach it. Up to two rounds, each adding one point per edge still
                    // missing; nothing is kept unless the carve then succeeds.
                    let winding = |q: Vec3| {
                        piece
                            .iter()
                            .map(|t| {
                                let [a, b, c] = t.map(|id| points[id as usize]);
                                crate::meshgen::topo::solid_angle(a, b, c, q)
                            })
                            .sum::<f64>()
                            .abs()
                            / (4.0 * std::f64::consts::PI)
                    };
                    let mut extra: Vec<Vec3> = Vec::new();
                    let mut outcome = fill_non_convex(piece, points, keys, tol, &extra);
                    for _ in 0..2 {
                        let Err(missing) = outcome.clone() else { break };
                        if missing.is_empty() {
                            break;
                        }
                        let before = extra.len();
                        for e in &missing {
                            let (pa, pb) = (points[e[0] as usize], points[e[1] as usize]);
                            let mid = pa.add(pb).scale(0.5);
                            let length = pb.sub(pa).dot(pb.sub(pa)).sqrt();
                            let mut normal = Vec3::new(0.0, 0.0, 0.0);
                            for t in piece.iter().filter(|t| t.contains(&e[0]) && t.contains(&e[1])) {
                                let [a, b, c] = t.map(|id| points[id as usize]);
                                let n = b.sub(a).cross(c.sub(a));
                                let l = n.dot(n).sqrt();
                                if l > 0.0 {
                                    normal = normal.add(n.scale(1.0 / l));
                                }
                            }
                            let l = normal.dot(normal).sqrt();
                            if l <= 0.0 || length <= 0.0 {
                                continue;
                            }
                            // One point each side: the one inside the piece may become a node, the one
                            // outside only ever touches tets the carve removes (a kept tet lies in the
                            // piece, so no vertex of it can be outside).
                            for want_inside in [true, false] {
                                'place: for step in [0.25, 0.1, 0.03] {
                                    for sign in [1.0, -1.0] {
                                        let x = mid.add(normal.scale(sign * step * length / l));
                                        if (winding(x) > 0.5) == want_inside
                                            && !extra.iter().any(|y| y.sub(x).dot(y.sub(x)) < (0.02 * length).powi(2))
                                        {
                                            extra.push(x);
                                            break 'place;
                                        }
                                    }
                                }
                            }
                        }
                        if extra.len() == before {
                            break;
                        }
                        outcome = fill_non_convex(piece, points, keys, tol, &extra);
                        if DIAG_CELL.with(|c| c.get()) {
                            eprintln!(
                                "[CARVE-HELP] {} interior point(s) beside {:?}: now {:?}",
                                extra.len(),
                                missing,
                                outcome.as_ref().err()
                            );
                        }
                    }
                    match outcome {
                        Ok(carved) => {
                            note_split(if extra.is_empty() {
                                "a non-star piece was carved from its hull"
                            } else {
                                "a non-star piece was carved from its hull with interior points beside its unrecovered edges"
                            });
                            points.extend(extra.iter().copied());
                            for tet in carved {
                                tets.push(tet);
                                regions.push(region as u32);
                            }
                            summed += soup_volume(piece, points);
                            continue;
                        }
                        Err(missing) => {
                            let cell_edges: std::collections::BTreeSet<[u32; 2]> = boundary
                                .iter()
                                .flat_map(|t| (0..3).map(move |k| sorted_edge([t[k], t[(k + 1) % 3]])))
                                .collect();
                            if DIAG_CELL.with(|c| c.get()) {
                                let on_cell: Vec<&[u32; 2]> =
                                    missing.iter().filter(|e| cell_edges.contains(*e)).collect();
                                eprintln!(
                                    "[CARVE-MISSING] {} piece edge(s) not recovered {:?}, of which on the cell's boundary {:?}",
                                    missing.len(),
                                    missing,
                                    on_cell
                                );
                            }
                            if !missing.is_empty() && missing.iter().all(|e| !cell_edges.contains(e)) {
                                SPLIT_REQUEST.with(|r| *r.borrow_mut() = missing);
                            }
                        }
                    }
                    if DIAG_CELL.with(|c| c.get()) {
                        let mut ids: Vec<u32> = piece.iter().flatten().copied().collect();
                        ids.sort_unstable();
                        ids.dedup();
                        eprintln!(
                            "[NONSTAR-PIECE] tris {:?} points {:?}",
                            piece,
                            ids.iter().map(|i| (*i, points[*i as usize])).collect::<Vec<_>>()
                        );
                    }
                    // **Then the same front with one interior point** (plan M-2.3): the eighth
                    // piece needs one, as the reference mesher's does. Candidates are the midpoints
                    // and triple centroids of its vertices and each face's centroid pushed inward,
                    // nearest the piece's centre first; one strictly inside the piece is tried.
                    {
                        let mut ids: Vec<u32> = piece.iter().flatten().copied().collect();
                        ids.sort_unstable();
                        ids.dedup();
                        let centre = ids
                            .iter()
                            .fold(Vec3::new(0.0, 0.0, 0.0), |s, i| s.add(points[*i as usize]))
                            .scale(1.0 / ids.len() as f64);
                        let mut steiner: Vec<Vec3> = Vec::new();
                        for (x, a) in ids.iter().enumerate() {
                            for (y, b) in ids.iter().enumerate().skip(x + 1) {
                                steiner.push(points[*a as usize].add(points[*b as usize]).scale(0.5));
                                for c in ids.iter().skip(y + 1) {
                                    steiner.push(
                                        points[*a as usize]
                                            .add(points[*b as usize])
                                            .add(points[*c as usize])
                                            .scale(1.0 / 3.0),
                                    );
                                }
                            }
                        }
                        for t in piece {
                            let [a, b, c] = t.map(|i| points[i as usize]);
                            let n = b.sub(a).cross(c.sub(a));
                            let l = n.dot(n).sqrt();
                            let long = [b.sub(a), c.sub(b), a.sub(c)]
                                .iter()
                                .map(|d| d.dot(*d).sqrt())
                                .fold(0.0f64, f64::max);
                            if l > 0.0 {
                                for step in [0.1, 0.25, 0.5] {
                                    let mid = a.add(b).add(c).scale(1.0 / 3.0);
                                    steiner.push(mid.add(n.scale(step * long / l)));
                                    steiner.push(mid.sub(n.scale(step * long / l)));
                                }
                            }
                        }
                        // Nearest the face the plain search got stuck on, when it named one, and
                        // that face's own centroid pushed inward first.
                        let target = match stuck {
                            Some(face) => {
                                let [a, b, c] = face.map(|i| points[i as usize]);
                                let mid = a.add(b).add(c).scale(1.0 / 3.0);
                                let n = b.sub(a).cross(c.sub(a));
                                let l = n.dot(n).sqrt();
                                let long = [b.sub(a), c.sub(b), a.sub(c)]
                                    .iter()
                                    .map(|d| d.dot(*d).sqrt())
                                    .fold(0.0f64, f64::max);
                                if l > 0.0 {
                                    for step in [0.5, 0.25, 0.1] {
                                        steiner.insert(0, mid.add(n.scale(step * long / l)));
                                        steiner.insert(0, mid.sub(n.scale(step * long / l)));
                                    }
                                }
                                mid
                            }
                            None => centre,
                        };
                        let first = if stuck.is_some() { 6 } else { 0 };
                        steiner[first..].sort_by(|p, q| {
                            p.sub(target).dot(p.sub(target)).total_cmp(&q.sub(target).dot(q.sub(target)))
                        });
                        let inside: Vec<Vec3> = steiner
                            .into_iter()
                            .filter(|x| winding(*x) > 0.5)
                            .take(FRONT_STEINER_TRIES)
                            .collect();
                        let mut pool = FRONT_STEINER_STATES;
                        for x in inside {
                            if pool == 0 {
                                break;
                            }
                            let id = points.len() as u32;
                            points.push(x);
                            let mut left = FRONT_BUDGET.min(pool);
                            let before = left;
                            let mut ignored: Option<[u32; 3]> = None;
                            let filled = fill_by_front(piece, points, tol, Some(id), &mut left, &mut ignored);
                            pool -= before - left;
                            if let Some(filled) = filled {
                                note_split("a non-star piece was filled by an advancing front with one interior point");
                                for tet in filled {
                                    tets.push(tet);
                                    regions.push(region as u32);
                                }
                                summed += soup_volume(piece, points);
                                continue 'pieces;
                            }
                            points.pop();
                        }
                    }
                    note_split("a piece is not star-shaped from its centre - its fan would fold");
                    return None;
                }
                let apex = points.len() as u32;
                points.push(centre);
                for t in piece {
                    let mut piece_tet = [t[0], t[1], t[2], apex];
                    if signs[0] < 0 {
                        piece_tet.swap(0, 1);
                    }
                    tets.push(piece_tet);
                    regions.push(region as u32);
                }
            }
        }
        summed += soup_volume(piece, points);
    }
    // The pieces must partition the cell: neither overlapping nor leaving a hole. (It does NOT
    // catch a fan that folds - `soup_volume` measures the piece, not the fan; the star-shape test
    // above does that.)
    if (summed - whole).abs() > whole.max(summed) * 1.0e-9 {
        note_split("the pieces do not partition the cell");
        return None;
    }
    let _ = tol;
    note_split("BUILT");
    Some((tets, regions))
}

// AI-FUNC-SUMMARY:
// Purpose: A tet's smallest dihedral angle, in degrees.
// Inputs: its four points.
// Returns: the least angle between two of its faces, 0 for a degenerate tet.
// Side effects: None.
// Notes: The same quantity `[V4]` reports, computed the same way - the angle on edge (a, b) is
//   between the two other vertices once the edge direction is projected out. Written here so the
//   optimiser and the verifier are scoring the same thing; an optimiser tuned on a different measure
//   improves a number nobody checks.
fn min_dihedral_deg(p: [Vec3; 4]) -> f64 {
    let mut least = 180.0f64;
    for (a, b, c, d) in [
        (0, 1, 2, 3),
        (0, 2, 1, 3),
        (0, 3, 1, 2),
        (1, 2, 0, 3),
        (1, 3, 0, 2),
        (2, 3, 0, 1),
    ] {
        let axis = p[b].sub(p[a]);
        let length = axis.dot(axis).sqrt();
        if length <= 0.0 {
            return 0.0;
        }
        let axis = axis.scale(1.0 / length);
        let drop = |q: Vec3| {
            let rel = q.sub(p[a]);
            rel.sub(axis.scale(rel.dot(axis)))
        };
        let (u, v) = (drop(p[c]), drop(p[d]));
        let (nu, nv) = (u.dot(u).sqrt(), v.dot(v).sqrt());
        if nu <= 0.0 || nv <= 0.0 {
            return 0.0;
        }
        least = least.min((u.dot(v) / (nu * nv)).clamp(-1.0, 1.0).acos().to_degrees());
    }
    least
}

// AI-FUNC-SUMMARY:
// Purpose: The worst dihedral among the tets that carry a given face or edge.
// Inputs: the tets, the points, and a predicate selecting which tets count.
// Returns: the least dihedral over the selected tets, 180 when none.
// Side effects: None.
fn worst_dihedral(tets: &[[u32; 4]], points: &[Vec3], pick: &dyn Fn(&[u32; 4]) -> bool) -> f64 {
    tets.iter()
        .filter(|t| pick(t))
        .map(|t| {
            min_dihedral_deg([
                points[t[0] as usize],
                points[t[1] as usize],
                points[t[2] as usize],
                points[t[3] as usize],
            ])
        })
        .fold(180.0f64, f64::min)
}

// AI-FUNC-SUMMARY:
// Purpose: Flip slivers out of a finished cell without moving its boundary or its facets.
// Inputs: the tets, the points, the prescribed boundary, the facets, and a round budget.
// Returns: the improved tets, or the input when nothing helped.
// Side effects: None.
// Notes: **The third goal property, and the only one the gated path still loses on.** Charging bad
//   elements to the arm that emitted them says §5.2's table produces 0.02 % of tets below 10° on a1
//   and §7.4 produces 19.6 %, so this is the kernel's own problem and not the fallback's. The cause
//   is structural rather than a bug: every point of a PLC cell lies on its boundary or on a facet
//   that spans it, so there are NO interior points, and a Delaunay tetrahedralisation of points in
//   convex position is where slivers live.
//
//   Flips first, because they cost no elements - `[R2]` is a gate, and a Steiner point pays for
//   quality in the currency the goal also counts. A move is taken only when the least dihedral among
//   the tets it touches strictly improves, so the cell's own worst element is the measure and every
//   accepted move raises it. Both the boundary and the facets are protected: a 2-3 flip is offered
//   only interior faces, and edge removal only edges neither the hull nor a facet owns, so nothing
//   the recovery established can be undone here.
fn improve_dihedral(
    tets: &[[u32; 4]],
    points: &[Vec3],
    facets: &[Vec<u32>],
    rounds: usize,
) -> Vec<[u32; 4]> {
    let mut tets = tets.to_vec();
    let key_of = |x: u32, y: u32| if x <= y { [x, y] } else { [y, x] };
    // A face all of whose corners belong to one facet may lie IN that facet and carry the interface;
    // flipping it away would undo the recovery. Over-protecting here is free, since such faces are
    // few and a flip elsewhere is always available.
    let facet_nodes: Vec<std::collections::BTreeSet<u32>> = facets
        .iter()
        .map(|f| f.iter().copied().collect())
        .collect();
    let on_facet = |t: &[u32; 3]| {
        facet_nodes
            .iter()
            .any(|set| t.iter().all(|node| set.contains(node)))
    };
    let mut protected_edges: std::collections::BTreeSet<[u32; 2]> =
        std::collections::BTreeSet::new();
    for facet in facets {
        for slot in 0..facet.len() {
            protected_edges.insert(key_of(facet[slot], facet[(slot + 1) % facet.len()]));
        }
    }
    // Plan LS-7: a candidate's verdict reads only the tets at its own nodes, so a rejection stands
    // until a kept move touches one of them. `stamp` is the number of kept moves when each node's
    // tets last changed; a rejection taken after `c` moves is reused while every node's stamp is
    // still at most `c`. The maps are only looked up, never iterated.
    let mut stamp = vec![0u32; points.len()];
    let mut kept_moves = 0u32;
    let mut face_rejected: std::collections::HashMap<[u32; 3], u32> = std::collections::HashMap::new();
    let mut edge_rejected: std::collections::HashMap<[u32; 2], u32> = std::collections::HashMap::new();
    for _round in 0..rounds {
        // Each face with the number of tets carrying it, in key order (a sorted run-length count:
        // the same pairs, in the same order, a map would give).
        let mut all_faces: Vec<[u32; 3]> = Vec::with_capacity(tets.len() * 4);
        for tet in &tets {
            for face in tet_faces(*tet) {
                let mut key = face;
                key.sort_unstable();
                all_faces.push(key);
            }
        }
        all_faces.sort_unstable();
        let mut carried: Vec<([u32; 3], usize)> = Vec::with_capacity(all_faces.len());
        for face in all_faces {
            match carried.last_mut() {
                Some((last, count)) if *last == face => *count += 1,
                _ => carried.push((face, 1)),
            }
        }
        let mut hull_edges: std::collections::BTreeSet<[u32; 2]> =
            std::collections::BTreeSet::new();
        for (face, count) in &carried {
            if *count != 1 {
                continue;
            }
            for slot in 0..3 {
                hull_edges.insert(key_of(face[slot], face[(slot + 1) % 3]));
            }
        }
        let mut moved = false;
        // Plan LS-7: every candidate is evaluated from an index - the tets at each node, ascending,
        // and each tet's least dihedral - and only the move kept copies the cell. The tets a
        // candidate is scored over are exactly the ones the whole-list scan picked, and a minimum
        // does not depend on the order it is taken in, so the search is the same search.
        let mut node_start = vec![0usize; points.len() + 1];
        for tet in &tets {
            for node in tet {
                node_start[*node as usize + 1] += 1;
            }
        }
        for at in 1..node_start.len() {
            node_start[at] += node_start[at - 1];
        }
        let mut node_fill = node_start.clone();
        let mut node_tets = vec![0usize; tets.len() * 4];
        for (at, tet) in tets.iter().enumerate() {
            for node in tet {
                node_tets[node_fill[*node as usize]] = at;
                node_fill[*node as usize] += 1;
            }
        }
        let dihedral: Vec<f64> = tets
            .iter()
            .map(|t| {
                min_dihedral_deg([
                    points[t[0] as usize],
                    points[t[1] as usize],
                    points[t[2] as usize],
                    points[t[3] as usize],
                ])
            })
            .collect();
        let tets_at = |node: u32| &node_tets[node_start[node as usize]..node_start[node as usize + 1]];
        let worst_of = |set: &[[u32; 4]], pick: &dyn Fn(&[u32; 4]) -> bool| worst_dihedral(set, points, pick);
        // 2-3 first: it is the move that puts an edge IN, and a sliver is usually short of one.
        for (face, count) in &carried {
            if *count != 2 || on_facet(face) {
                continue;
            }
            if face_rejected
                .get(face)
                .is_some_and(|c| face.iter().all(|n| stamp[*n as usize] <= *c))
            {
                continue;
            }
            face_rejected.insert(*face, kept_moves);
            let carriers: smallvec::SmallVec<[usize; 2]> = tets_at(face[0])
                .iter()
                .copied()
                .filter(|at| face.iter().all(|n| tets[*at].contains(n)))
                .collect();
            let before = carriers.iter().map(|at| dihedral[*at]).fold(180.0f64, f64::min);
            let pick = |t: &[u32; 4]| {
                face.iter().filter(|n| t.contains(n)).count() >= 2
                    && t.iter().any(|n| !face.contains(n))
            };
            // A tet at two of the face's nodes is met twice here; a minimum does not mind.
            let kept = face
                .iter()
                .flat_map(|n| tets_at(*n).iter())
                .filter(|at| !carriers.contains(at) && pick(&tets[**at]))
                .map(|at| dihedral[*at])
                .fold(180.0f64, f64::min);
            // The score is a minimum that includes `kept`, so it cannot beat `before` when `kept`
            // does not: the flip is not built.
            if kept <= before {
                continue;
            }
            let Some(added) = flip_two_three_local(&tets, &carriers, points, *face) else { continue };
            let after = kept.min(worst_of(&added, &pick));
            if after > before {
                kept_moves += 1;
                for at in carriers.iter() {
                    for n in tets[*at] {
                        stamp[n as usize] = kept_moves;
                    }
                }
                for t in &added {
                    for n in t {
                        stamp[*n as usize] = kept_moves;
                    }
                }
                face_rejected.remove(face);
                tets = replace_tets(&tets, &carriers, added);
                moved = true;
                break;
            }
        }
        if moved {
            continue;
        }
        // Then edge removal, which takes an edge OUT. Only interior edges neither the hull nor a
        // facet owns, so the cell's outer surface and its interface both stay exactly as recovered.
        let mut edges: Vec<[u32; 2]> = Vec::with_capacity(tets.len() * 6);
        for tet in &tets {
            for pair in [[0usize, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]] {
                edges.push(key_of(tet[pair[0]], tet[pair[1]]));
            }
        }
        edges.sort_unstable();
        edges.dedup();
        for edge in &edges {
            if hull_edges.contains(edge) || protected_edges.contains(edge) {
                continue;
            }
            if edge_rejected
                .get(edge)
                .is_some_and(|c| edge.iter().all(|n| stamp[*n as usize] <= *c))
            {
                continue;
            }
            edge_rejected.insert(*edge, kept_moves);
            let fan: Vec<usize> = tets_at(edge[0])
                .iter()
                .copied()
                .filter(|at| tets[*at].contains(&edge[1]))
                .collect();
            let before = fan.iter().map(|at| dihedral[*at]).fold(180.0f64, f64::min);
            let ends: [u32; 2] = *edge;
            let pick = |t: &[u32; 4]| t.contains(&ends[0]) || t.contains(&ends[1]);
            let kept = tets_at(ends[0])
                .iter()
                .chain(tets_at(ends[1]).iter())
                .filter(|at| !fan.contains(at))
                .map(|at| dihedral[*at])
                .fold(180.0f64, f64::min);
            if kept <= before {
                continue;
            }
            let Ok(added) = remove_edge_local(&tets, &fan, points, *edge) else { continue };
            let after = kept.min(worst_of(&added, &pick));
            if after > before {
                kept_moves += 1;
                for at in fan.iter() {
                    for n in tets[*at] {
                        stamp[n as usize] = kept_moves;
                    }
                }
                for t in &added {
                    for n in t {
                        stamp[*n as usize] = kept_moves;
                    }
                }
                edge_rejected.remove(edge);
                tets = replace_tets(&tets, &fan, added);
                moved = true;
                break;
            }
        }
        if !moved {
            break;
        }
    }
    tets
}

// AI-FUNC-SUMMARY:
// Purpose: The mesh edges that properly cross a facet's interior.
// Inputs: the tets, the points, and one facet polygon.
// Returns: the crossing edges, deduplicated and in key order.
// Side effects: None.
// Notes: A facet is a union of mesh faces exactly when nothing crosses its interior, so this is the
//   progress measure interior recovery runs on - the same shape of measure `crossed_faces` is for a
//   segment, with the roles of edge and face exchanged. The facet is a triangle clipped by a tet,
//   so it is CONVEX and the fan from its first vertex covers it; every test is
//   `segment_crosses_triangle`, which is exact and answers "no" to every degeneracy, so an edge
//   lying IN the facet's plane or touching its rim is not counted - which is right, since neither
//   obstructs the facet.
fn facet_crossing_edges(
    tets: &[[u32; 4]],
    points: &[Vec3],
    facet: &[u32],
) -> std::collections::BTreeSet<[u32; 2]> {
    let mut out: std::collections::BTreeSet<[u32; 2]> = std::collections::BTreeSet::new();
    if facet.len() < 3 {
        return out;
    }
    let fan: Vec<[u32; 3]> = (1..facet.len() - 1)
        .map(|at| [facet[0], facet[at], facet[at + 1]])
        .collect();
    // A proper crossing point lies on the segment and in the facet, so it is in both boxes; min and
    // max are exact, so an edge whose box misses the facet's cannot cross it (plan LS-7).
    let (lo, hi) = facet.iter().fold(
        ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]),
        |(lo, hi), id| {
            let p = points[*id as usize];
            (
                [lo[0].min(p.x), lo[1].min(p.y), lo[2].min(p.z)],
                [hi[0].max(p.x), hi[1].max(p.y), hi[2].max(p.z)],
            )
        },
    );
    for tet in tets {
        for pair in [[0usize, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]] {
            let (x, y) = (tet[pair[0]], tet[pair[1]]);
            let key = if x <= y { [x, y] } else { [y, x] };
            if out.contains(&key) {
                continue;
            }
            let (a, b) = (points[x as usize], points[y as usize]);
            if a.x.max(b.x) < lo[0]
                || a.y.max(b.y) < lo[1]
                || a.z.max(b.z) < lo[2]
                || a.x.min(b.x) > hi[0]
                || a.y.min(b.y) > hi[1]
                || a.z.min(b.z) > hi[2]
            {
                continue;
            }
            for tri in &fan {
                if tri.contains(&x) || tri.contains(&y) {
                    continue;
                }
                if segment_crosses_triangle(
                    points[x as usize],
                    points[y as usize],
                    points[tri[0] as usize],
                    points[tri[1] as usize],
                    points[tri[2] as usize],
                ) {
                    out.insert(key);
                    break;
                }
            }
        }
    }
    out
}

// AI-FUNC-SUMMARY:
// Purpose: Make one facet's interior a union of mesh faces, its edges already being mesh edges.
// Inputs: the tets, the points, the facet, and the edges that may not be removed.
// Returns: the recovered tets, or None when no removal reduces the crossings.
// Side effects: None.
// Notes: **The second half of facet recovery, and the half that had never been built.** Recovering
//   a facet's EDGES leaves its interior still crossed, and on A-3 that residue is the largest single
//   decline class - 42.3 % of all the interface area the gated path strands, against 31.0 % for the
//   link polygon and 17.1 % for the edges themselves. The operation is the one already here: an edge
//   crossing the facet is removed, and the removal is kept only when strictly fewer edges cross
//   afterwards, so the measure is a decreasing integer and the loop's budget bounds it rather than
//   guesses at it. The hull's edges and every facet's edges are protected, so this cannot undo the
//   boundary recovery or the edge recovery that ran before it.
//
//   **It converts 14 of A-3's 1,849 declining cells and no more, and the reason is worth keeping.**
//   Almost every removal it wants is refused by `remove_edge`, on the one line that is 90.4 % of
//   ALL its refusals - "the link polygon has no valid triangulation". So this is not a weak
//   recovery, it is a recovery starved of its one operation, and what it measures is how much of
//   the facet-interior class sits behind that single refusal (PLAN §6.49).
fn recover_facet_interior(
    tets: &[[u32; 4]],
    points: &[Vec3],
    facet: &[u32],
    protected: &std::collections::BTreeSet<[u32; 2]>,
) -> Option<Vec<[u32; 4]>> {
    let mut tets = tets.to_vec();
    // Plan LS-7: the crossing set is kept, not recomputed. Removing an edge takes away that edge
    // alone - every other edge of its fan is an edge of the replacement - and adds only the
    // replacement's own edges, and whether an edge crosses the facet depends on its two ends and
    // nothing else (the exact test is symmetric in them). So the set after a removal is the set
    // before it, less the edge, plus whichever new edges cross: what `facet_crossing_edges` would
    // return for the new tets, without scanning them.
    let fan_tris: Vec<[u32; 3]> = if facet.len() < 3 {
        Vec::new()
    } else {
        (1..facet.len() - 1).map(|at| [facet[0], facet[at], facet[at + 1]]).collect()
    };
    let crosses = |key: [u32; 2]| {
        fan_tris.iter().any(|tri| {
            !tri.contains(&key[0])
                && !tri.contains(&key[1])
                && segment_crosses_triangle(
                    points[key[0] as usize],
                    points[key[1] as usize],
                    points[tri[0] as usize],
                    points[tri[1] as usize],
                    points[tri[2] as usize],
                )
        })
    };
    let mut crossing = facet_crossing_edges(&tets, points, facet);
    let mut crossings = crossing.len();
    for _round in 0..crossings.max(1) * 8 {
        if crossings == 0 {
            return Some(tets);
        }
        let mut moved = false;
        for edge in crossing.clone() {
            if protected.contains(&edge) {
                continue;
            }
            let fan: Vec<usize> = tets
                .iter()
                .enumerate()
                .filter(|(_, t)| t.contains(&edge[0]) && t.contains(&edge[1]))
                .map(|(at, _)| at)
                .collect();
            let Ok(added) = remove_edge_local(&tets, &fan, points, edge) else { continue };
            let mut next_crossing = crossing.clone();
            next_crossing.remove(&edge);
            for tet in &added {
                for pair in [[0usize, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]] {
                    let (x, y) = (tet[pair[0]], tet[pair[1]]);
                    let key = if x <= y { [x, y] } else { [y, x] };
                    if !next_crossing.contains(&key) && crosses(key) {
                        next_crossing.insert(key);
                    }
                }
            }
            let after = next_crossing.len();
            if after < crossings {
                tets = replace_tets(&tets, &fan, added);
                crossing = next_crossing;
                crossings = after;
                moved = true;
                break;
            }
        }
        if !moved {
            return None;
        }
    }
    None
}

// AI-FUNC-SUMMARY:
// Purpose: Make every facet's edges edges of the tetrahedralisation.
// Inputs: the tets, the points, the facets, and the boundary's edges, which are protected.
// Returns: the recovered tets, or None if any facet edge cannot be recovered.
// Side effects: None.
// Notes: All or nothing per call: a half-recovered facet is not a constraint the caller can use,
//   and `constrained_tets` re-checks everything afterwards anyway.
fn recover_facet_edges(
    tets: &[[u32; 4]],
    points: &[Vec3],
    facets: &[Vec<u32>],
    protected: &std::collections::BTreeSet<[u32; 2]>,
) -> Option<Vec<[u32; 4]>> {
    let key_of = |x: u32, y: u32| if x <= y { [x, y] } else { [y, x] };
    let mut tets = tets.to_vec();
    for facet in facets {
        if facet.len() < 3 {
            continue;
        }
        for slot in 0..facet.len() {
            let (a, b) = (facet[slot], facet[(slot + 1) % facet.len()]);
            if a == b {
                continue;
            }
            let mut present = tets.iter().any(|t| t.contains(&a) && t.contains(&b));
            if present {
                continue;
            }
            let mut guard = protected.clone();
            // The facet's own edges are protected too, so recovering one does not undo another.
            for other in 0..facet.len() {
                guard.insert(key_of(facet[other], facet[(other + 1) % facet.len()]));
            }
            tets = recover_segment(&tets, points, a, b, &guard)?;
            present = tets.iter().any(|t| t.contains(&a) && t.contains(&b));
            if !present {
                return None;
            }
        }
    }
    Some(tets)
}

// AI-FUNC-SUMMARY:
// Purpose: Remove flat tets (four nearly coplanar vertices) from a tetrahedralisation, so a facet is not read as covered twice.
// Inputs: the tets, the points, the relative thinness bound, and the edges that must not go (hull and facet edges).
// Returns: the tets with as many flat tets removed as the four moves manage.
// Side effects: None; prints `[FLAT-CLASS]` per skipped flat tet under `RUSTMSPT_FLAT_DIAG` (print-only).
// Notes: Four moves, tried in order per flat tet: (1) a vertex on an opposite edge splits that
//   edge's ring; (2) a flat quad whose one side's two neighbours share an apex is 2-2 flipped to the
//   other diagonal; (3) the cavity of the flat tet and its face-neighbours is re-coned from one of
//   its vertices, boundary kept; (4) one of the flat tet's unprotected edges - the diagonal neither
//   the hull nor a facet uses - is removed with `remove_edge`, kept only when the flat count
//   strictly falls. Every move preserves volume and orientation; (1) and (4) may raise the tet
//   count, so the caller accepts the result by flat count, not by length.
fn remove_flat_quad_tets(
    tets: &[[u32; 4]],
    points: &[Vec3],
    height: f64,
    protected: &std::collections::BTreeSet<[u32; 2]>,
) -> Vec<[u32; 4]> {
    let volume = |t: &[u32; 4]| {
        crate::meshgen::predicates::tet_signed_volume(
            points[t[0] as usize],
            points[t[1] as usize],
            points[t[2] as usize],
            points[t[3] as usize],
        )
    };
    let longest = |t: &[u32; 4]| {
        let mut l = 0.0f64;
        for a in 0..4 {
            for b in a + 1..4 {
                let d = points[t[b] as usize].sub(points[t[a] as usize]);
                l = l.max(d.dot(d).sqrt());
            }
        }
        l
    };
    let flat = |t: &[u32; 4]| {
        let l = longest(t);
        volume(t).abs() <= l * l * height
    };
    let mut tets = tets.to_vec();
    let mut skip: std::collections::BTreeSet<[u32; 4]> = std::collections::BTreeSet::new();
    for _round in 0..tets.len() {
        let Some(at) = tets.iter().position(|t| flat(t) && !skip.contains(t)) else { break };
        let f = tets[at];
        let mut face_of: BTreeMap<[u32; 3], Vec<usize>> = BTreeMap::new();
        for (i, t) in tets.iter().enumerate() {
            for face in tet_faces(*t) {
                let mut k = face;
                k.sort_unstable();
                face_of.entry(k).or_default().push(i);
            }
        }
        let neighbour = |face: [u32; 3]| -> Option<usize> {
            let mut k = face;
            k.sort_unstable();
            face_of.get(&k)?.iter().copied().find(|i| *i != at)
        };
        let mut done = false;
        // **A vertex on an opposite edge: split the edge's ring.** A Steiner midpoint inserted on a
        // facet edge that the Delaunay kept whole leaves flat tets holding the midpoint on that
        // edge (reference case 1, cell 1154: node 26 on edge 7-23, tets of volume 1e-22 and 8e-24,
        // the facet read covered twice). Every tet around the edge that lacks the point is split
        // there, the flat ones that hold it are dropped, and the result must preserve volume with
        // every new tet strictly oriented.
        'collinear: for (pa, pb) in [(0usize, 1usize), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
            let (a, b) = (f[pa], f[pb]);
            for v in f.iter().copied().filter(|v| *v != a && *v != b) {
                let (pa_, pb_, pv) = (points[a as usize], points[b as usize], points[v as usize]);
                let along = pb_.sub(pa_);
                let len2 = along.dot(along);
                if len2 <= 0.0 {
                    continue;
                }
                let t = pv.sub(pa_).dot(along) / len2;
                let off = pv.sub(pa_).sub(along.scale(t));
                if !(t > 1.0e-9 && t < 1.0 - 1.0e-9 && off.dot(off) <= len2 * height * height) {
                    continue;
                }
                let ring: Vec<usize> = (0..tets.len())
                    .filter(|i| tets[*i].contains(&a) && tets[*i].contains(&b))
                    .collect();
                let mut before = 0.0;
                let mut after = 0.0;
                let mut pieces: Vec<[u32; 4]> = Vec::new();
                let mut ok = true;
                for i in &ring {
                    let t0 = tets[*i];
                    before += volume(&t0).abs();
                    if t0.contains(&v) {
                        continue;
                    }
                    let first: [u32; 4] = t0.map(|x| if x == b { v } else { x });
                    let second: [u32; 4] = t0.map(|x| if x == a { v } else { x });
                    for piece in [first, second] {
                        let pv_ = volume(&piece);
                        let l = longest(&piece);
                        if pv_.abs() <= l * l * height || (pv_ > 0.0) != (volume(&t0) > 0.0) {
                            ok = false;
                        }
                        after += pv_.abs();
                        pieces.push(piece);
                    }
                }
                if !ok || (after - before).abs() > before.max(f64::MIN_POSITIVE) * 1.0e-9 {
                    continue;
                }
                let mut next: Vec<[u32; 4]> = tets
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !ring.contains(i))
                    .map(|(_, t)| *t)
                    .collect();
                next.extend(pieces);
                tets = next;
                done = true;
                break 'collinear;
            }
        }
        if done {
            continue;
        }
        // The two diagonals of the quad are the two vertex pairs not sharing a flat-tet face...
        // every pair of f's vertices is an edge; try each split of f into two faces sharing an edge.
        'pairs: for (p, q) in [(0usize, 1usize), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
            let (x, y) = (f[p], f[q]);
            let others: Vec<u32> = f.iter().copied().filter(|v| *v != x && *v != y).collect();
            let (m, n) = (others[0], others[1]);
            // Faces (x, y, m) and (x, y, n) on one side share edge xy.
            let (Some(t1), Some(t2)) = (neighbour([x, y, m]), neighbour([x, y, n])) else { continue };
            if t1 == t2 {
                continue;
            }
            let apex = |t: usize, face: [u32; 3]| tets[t].iter().copied().find(|v| !face.contains(v));
            let (Some(u1), Some(u2)) = (apex(t1, [x, y, m]), apex(t2, [x, y, n])) else { continue };
            if u1 != u2 {
                continue;
            }
            // Pyramid over the quad with apex u: retriangulate with diagonal mn.
            let before = volume(&tets[t1]).abs() + volume(&tets[t2]).abs();
            let new1 = [m, n, x, u1];
            let new2 = [m, n, y, u1];
            let (v1, v2) = (volume(&new1), volume(&new2));
            let (l1, l2) = (longest(&new1), longest(&new2));
            if v1.abs() <= l1 * l1 * height || v2.abs() <= l2 * l2 * height {
                continue;
            }
            if (v1.abs() + v2.abs() - before).abs() > before.max(f64::MIN_POSITIVE) * 1.0e-9 {
                continue;
            }
            let orient = |t: [u32; 4], like: [u32; 4]| {
                if (volume(&t) > 0.0) != (volume(&like) > 0.0) { [t[0], t[2], t[1], t[3]] } else { t }
            };
            let (o1, o2) = (orient(new1, tets[t1]), orient(new2, tets[t2]));
            let mut next: Vec<[u32; 4]> = tets
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != at && *i != t1 && *i != t2)
                .map(|(_, t)| *t)
                .collect();
            next.push(o1);
            next.push(o2);
            tets = next;
            done = true;
            break 'pairs;
        }
        // **Otherwise re-cone the cavity.** A flat quad whose four face-neighbours all have
        // different apexes admits no 2-2 flip (reference case 1 cell 1730: apexes 26, 0, 2, 15).
        // The flat tet and its face-neighbours form a cavity whose boundary is kept exactly -
        // so the cell's hull and everything outside are untouched - and whose interior is
        // re-coned from one of its own vertices when that vertex sees every boundary face not
        // holding it from the inner side, no new tet is flat, and the volume is preserved.
        if !done {
            let mut cavity: Vec<usize> = vec![at];
            for face in tet_faces(f) {
                if let Some(n) = neighbour(face) {
                    if !cavity.contains(&n) {
                        cavity.push(n);
                    }
                }
            }
            let mut count: BTreeMap<[u32; 3], usize> = BTreeMap::new();
            for i in &cavity {
                for face in tet_faces(tets[*i]) {
                    let mut k = face;
                    k.sort_unstable();
                    *count.entry(k).or_insert(0) += 1;
                }
            }
            let mut boundary: Vec<([u32; 3], u32, bool)> = Vec::new();
            let mut total = 0.0;
            let mut verts: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
            for i in &cavity {
                let t = tets[*i];
                total += volume(&t).abs();
                verts.extend(t.iter().copied());
                for face in tet_faces(t) {
                    let mut k = face;
                    k.sort_unstable();
                    if count[&k] != 1 {
                        continue;
                    }
                    let Some(inner) = t.iter().copied().find(|v| !face.contains(v)) else { continue };
                    boundary.push((face, inner, volume(&t) > 0.0));
                }
            }
            let orient = |p: [u32; 4]| volume(&p);
            'apex: for apex in verts {
                let mut cone: Vec<[u32; 4]> = Vec::new();
                for (face, inner, positive) in &boundary {
                    if face.contains(&apex) {
                        continue;
                    }
                    let want = orient([face[0], face[1], face[2], *inner]);
                    let got = orient([face[0], face[1], face[2], apex]);
                    if want == 0.0 || (want > 0.0) != (got > 0.0) || got == 0.0 {
                        continue 'apex;
                    }
                    let mut piece = [face[0], face[1], face[2], apex];
                    if (volume(&piece) > 0.0) != *positive {
                        piece.swap(1, 2);
                    }
                    let l = longest(&piece);
                    if volume(&piece).abs() <= l * l * height {
                        continue 'apex;
                    }
                    cone.push(piece);
                }
                if cone.is_empty() {
                    continue;
                }
                let got: f64 = cone.iter().map(|t| volume(t).abs()).sum();
                if (got - total).abs() > total.max(f64::MIN_POSITIVE) * 1.0e-9 {
                    continue;
                }
                let mut next: Vec<[u32; 4]> = tets
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| !cavity.contains(i))
                    .map(|(_, t)| *t)
                    .collect();
                next.extend(cone);
                tets = next;
                done = true;
                break 'apex;
            }
        }
        // **Otherwise remove the wrong diagonal.** A flat tet lying on a quad of the cell face
        // (two hull faces, the interior neighbours on the other diagonal with different apexes)
        // or deep inside with four different apexes admits neither flip nor re-cone, but one of
        // its edges - the diagonal the hull or the facet does not use - is an edge nothing needs.
        // Removing it retriangulates its whole ring. Hull and facet edges are protected, so the
        // hull cannot move; kept only when the number of flat tets strictly falls, which also
        // bounds the loop.
        if !done {
            let flat_count = tets.iter().filter(|t| flat(t)).count();
            for (pa, pb) in [(0usize, 1usize), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)] {
                let (x, y) = (f[pa], f[pb]);
                let edge = if x <= y { [x, y] } else { [y, x] };
                if protected.contains(&edge) {
                    continue;
                }
                let Ok(next) = remove_edge(&tets, points, edge) else { continue };
                if next.iter().filter(|t| flat(t)).count() < flat_count {
                    tets = next;
                    done = true;
                    break;
                }
            }
        }
        if !done {
            if diag_on("RUSTMSPT_FLAT_DIAG") {
                let hull = tet_faces(f).iter().filter(|face| neighbour(**face).is_none()).count();
                let apexes: std::collections::BTreeSet<u32> = tet_faces(f)
                    .iter()
                    .filter_map(|face| {
                        neighbour(*face).and_then(|t| tets[t].iter().copied().find(|v| !face.contains(v)))
                    })
                    .collect();
                let why: Vec<String> = [(0usize, 1usize), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]
                    .iter()
                    .map(|(pa, pb)| {
                        let (x, y) = (f[*pa], f[*pb]);
                        let edge = if x <= y { [x, y] } else { [y, x] };
                        if protected.contains(&edge) {
                            "P".to_string()
                        } else {
                            match remove_edge(&tets, points, edge) {
                                Err(e) => format!("E:{}", e),
                                Ok(n) => format!("ok:{}", n.iter().filter(|t| flat(t)).count()),
                            }
                        }
                    })
                    .collect();
                eprintln!("[FLAT-CLASS] hull {} distinct-apexes {} before {} edges {}", hull, apexes.len(), tets.iter().filter(|t| flat(t)).count(), why.join("|"));
            }
            if DIAG_CELL.with(|c| c.get()) {
                let info: Vec<String> = tet_faces(f)
                    .iter()
                    .map(|face| {
                        let n = neighbour(*face);
                        let apex = n.and_then(|t| tets[t].iter().copied().find(|v| !face.contains(v)));
                        format!("{:?}->{:?}", face, apex)
                    })
                    .collect();
                eprintln!("[FLAT-SKIP] {:?} {}", f, info.join(" "));
            }
            skip.insert(f);
        }
    }
    tets
}

// AI-FUNC-SUMMARY:
// Purpose: Remove tets thinner than a bound by edge removal, without touching protected edges.
// Inputs: the tets, the points, the thinness bound as a height, and the edges that must not go.
// Returns: the tets with as many thin ones removed as edge removal can manage.
// Side effects: None.
// Notes: **A conforming refusal is the correct fallback and a poor destination.** Declining a cell
//   for one unusable tet hands the whole cell to the centroid fan, and the fan is measured at four
//   thousand times the off-surface area per interface face - on a6a that one refusal became 47.6 %
//   of all the P3 area the gated path strands, from 88 cells (PLAN §6.47). Removing the tet keeps
//   the cell, and the machinery is the same edge removal facet recovery uses.
//
//   A removal is kept only if it strictly reduces the number of too-thin tets, so the loop cannot
//   trade one for another and cannot fail to terminate.
fn remove_thin_tets(
    tets: &[[u32; 4]],
    points: &[Vec3],
    height: f64,
    protected: &std::collections::BTreeSet<[u32; 2]>,
) -> Vec<[u32; 4]> {
    let thin = |t: &[u32; 4]| -> bool {
        let p = [
            points[t[0] as usize],
            points[t[1] as usize],
            points[t[2] as usize],
            points[t[3] as usize],
        ];
        let volume = crate::meshgen::predicates::tet_signed_volume(p[0], p[1], p[2], p[3]).abs();
        let mut longest = 0.0f64;
        for a in 0..4 {
            for b in a + 1..4 {
                let d = p[b].sub(p[a]);
                longest = longest.max(d.dot(d).sqrt());
            }
        }
        volume <= longest * longest * height
    };
    let mut tets = tets.to_vec();
    let mut count = tets.iter().filter(|t| thin(t)).count();
    for _round in 0..count.max(1) * 4 {
        if count == 0 {
            return tets;
        }
        let Some(at) = tets.iter().position(thin) else { return tets };
        let victim = tets[at];
        let mut moved = false;
        for pair in [[0usize, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]] {
            let (x, y) = (victim[pair[0]], victim[pair[1]]);
            let edge = if x <= y { [x, y] } else { [y, x] };
            if protected.contains(&edge) {
                continue;
            }
            let Ok(next) = remove_edge(&tets, points, edge) else { continue };
            let after = next.iter().filter(|t| thin(t)).count();
            if after < count {
                tets = next;
                count = after;
                moved = true;
                break;
            }
        }
        if !moved {
            return tets;
        }
    }
    tets
}

pub fn constrained_tets(
    points: &[Vec3],
    keys: &[NodeKey],
    boundary: &[[u32; 3]],
    facets: &[Vec<u32>],
    tol: f64,
) -> Result<Vec<[u32; 4]>, &'static str> {
    constrained_tets_detailed(points, keys, boundary, facets, tol).map_err(|(reason, _)| reason)
}

// AI-FUNC-SUMMARY:
// Purpose: Plan M-2.1 - `constrained_tets` with facet recovery by Steiner points ON the constraint, retried a bounded number of rounds.
// Inputs: the cell's node arena (points are interned into it), its frozen boundary, its facets (edited in place when a facet edge is split), the tolerance, the cell's own face planes and the plane tolerance, and the round limit.
// Returns: the tets, or the last refusal.
// Side effects: on success, interns Steiner points into `arena` and edits `facets`; on refusal,
//   restores both exactly (the arena is truncated to its entry length).
// Notes: Two moves, each only where recovery stalled. (a) A facet edge that is not an edge of the
//   tetrahedralisation, and does not lie in one of the cell's own face planes, is split at its
//   midpoint - accepted only when `intern` creates a NEW node, since a welded existing node is
//   not on the edge and bends the facet (a6a's `[V6]` regression) - and the midpoint is inserted into every facet
//   carrying that edge. (b) A facet whose edges are present but whose interior a mesh edge crosses
//   receives that edge's intersection with the facet plane, when it lies inside the facet. (c) On a
//   thin-tet or uncovered-facet refusal, every flat tet with a hull face and all four vertices on one
//   cell face (a Delaunay degeneracy of co-circular face nodes) gets a point strictly inside the cell,
//   a quarter of its longest edge in from its centre toward the cell's, and the Delaunay is re-run.
//   (d) On a hull-recovery refusal ("the link polygon has no valid triangulation", "neither the
//   boundary nor the facets survive"), each current hull face not in the frozen boundary gets such a
//   point, so the diagonal flip recovery could not make becomes a pyramid's 2-2 flip.
//   None of the moves ever places a point on a cell face - a facet lying wholly in one is skipped - so
//   the faces the neighbours share are untouched (Invariant J1).
pub fn constrained_tets_with_steiner(
    arena: &mut NodeArena,
    boundary: &[[u32; 3]],
    facets: &mut Vec<Vec<u32>>,
    tol: f64,
    cell_planes: &[(Vec3, f64)],
    plane_tol: f64,
    rounds: usize,
) -> Result<Vec<[u32; 4]>, &'static str> {
    let mut last: &'static str = "no attempt";
    // A refusal hands the cell to the facet-split fan, which must see the facets and nodes it would
    // have seen without this pass: its caps fan each facet from its first vertex, and a midpoint
    // inserted on a facet edge is collinear with that edge - a zero-area cap and, on a3, 32 extra
    // undeclared material-boundary faces. So the pass either succeeds or leaves no trace.
    let entry_facets = facets.clone();
    let entry_nodes = arena.points.len();
    if DIAG_CELL.with(|c| c.get()) {
        for tri in boundary {
            let [a, b, c] = tri.map(|id| arena.points[id as usize]);
            let area = b.sub(a).cross(c.sub(a)).dot(b.sub(a).cross(c.sub(a))).sqrt() * 0.5;
            let l = [b.sub(a), c.sub(b), a.sub(c)].iter().map(|d| d.dot(*d).sqrt()).fold(0.0f64, f64::max);
            if area <= l * l * 1.0e-9 {
                eprintln!("[BOUNDARY-DEGENERATE] {:?} area/longest^2 {:.3e} pts {:?} {:?} {:?}", tri, area / (l * l), a, b, c);
            }
        }
    }
    for round in 0..=rounds {
        DIAG_ROUND.with(|c| c.set((round as i32, round == rounds)));
        let outcome =
            constrained_tets_detailed(&arena.points, &arena.keys, boundary, facets, tol);
        DIAG_ROUND.with(|c| c.set((-1, false)));
        let (reason, tets) = match outcome {
            Ok(tets) => {
                if round > 0 {
                    note_split("steiner: a cell recovered after Steiner insertion");
                }
                return Ok(tets);
            }
            Err(failure) => failure,
        };
        last = reason;
        if DIAG_CELL.with(|c| c.get()) {
            eprintln!("[STEINER] round {} refused: {}", round, reason);
        }
        if round == rounds || tets.is_empty() {
            break;
        }
        let edge_class = reason == "a facet edge is not an edge of the tetrahedralisation";
        let interior_class = reason == "a facet's edges are all there but its interior is not covered";
        let thin_class = reason == "a tet is thinner than the node quantum";
        let hull_class = reason == "the link polygon has no valid triangulation"
            || reason == "neither the boundary nor the facets survive";
        if !edge_class && !interior_class && !thin_class && !hull_class {
            break;
        }
        // **(d) A hull diagonal the fan around it cannot give up.** Boundary recovery flips a
        // cell-face quad to the frozen diagonal by removing the current one, and that fails when
        // the tets around it admit no retriangulation of their link - the largest stranded class on
        // every case (49-97 % of the off-surface area §7.4 declines). A point strictly inside the
        // cell, a little in from the wrong hull face's centre, becomes the common apex over that
        // quad, so the flip is a pyramid's 2-2 flip. Same placement rules as (c).
        if hull_class {
            let frozen: std::collections::BTreeSet<[u32; 3]> = boundary
                .iter()
                .map(|t| {
                    let mut k = *t;
                    k.sort_unstable();
                    k
                })
                .collect();
            let mut face_count: BTreeMap<[u32; 3], usize> = BTreeMap::new();
            let mut used: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
            for t in &tets {
                used.extend(t.iter().copied());
                for face in tet_faces(*t) {
                    let mut k = face;
                    k.sort_unstable();
                    *face_count.entry(k).or_insert(0) += 1;
                }
            }
            let mut centre = Vec3::new(0.0, 0.0, 0.0);
            for id in &used {
                centre = centre.add(arena.points[*id as usize]);
            }
            centre = centre.scale(1.0 / used.len().max(1) as f64);
            let mut points_to_add: Vec<Vec3> = Vec::new();
            for (face, count) in &face_count {
                if *count != 1 || frozen.contains(face) {
                    continue;
                }
                let q = face.map(|id| arena.points[id as usize]);
                let longest = [q[1].sub(q[0]), q[2].sub(q[1]), q[0].sub(q[2])]
                    .iter()
                    .map(|d| d.dot(*d).sqrt())
                    .fold(0.0f64, f64::max);
                let mid = q[0].add(q[1]).add(q[2]).scale(1.0 / 3.0);
                let inward = centre.sub(mid);
                let len = inward.dot(inward).sqrt();
                if len <= 0.0 || longest <= 4.0 * tol {
                    continue;
                }
                let step = (0.25 * longest).min(0.5 * len);
                let x = mid.add(inward.scale(step / len));
                if cell_planes.iter().any(|(n, o)| (n.dot(x) - o).abs() <= plane_tol.max(tol)) {
                    continue;
                }
                // **A Steiner point beside an existing node is a sliver, not a repair.** a6b_r's cell
                // 71647 took one 7e-7 from a node the previous round had added: the two are one
                // point by `[V2]` and the tets between them are 1e-13 thick. Keep a new point at
                // least a tenth of its own step from every node and every other new point.
                let crowded = |y: Vec3| {
                    let d = y.sub(x);
                    d.dot(d) < (0.1 * step) * (0.1 * step)
                };
                if used.iter().any(|id| crowded(arena.points[*id as usize]))
                    || points_to_add.iter().any(|y| crowded(*y))
                {
                    continue;
                }
                let near_facet = facets.iter().any(|facet| {
                    if facet.len() < 3 {
                        return false;
                    }
                    let corner = |slot: usize| arena.points[facet[slot] as usize];
                    let mut want = Vec3::new(0.0, 0.0, 0.0);
                    for slot in 1..facet.len() - 1 {
                        want = want.add(corner(slot).sub(corner(0)).cross(corner(slot + 1).sub(corner(0))));
                    }
                    let l = want.dot(want).sqrt();
                    if l <= 0.0 {
                        return false;
                    }
                    let normal = want.scale(1.0 / l);
                    (normal.dot(x) - normal.dot(corner(0))).abs() <= (4.0 * tol).max(0.1 * step)
                        && inside_polygon(x, facet, &arena.points, normal, tol)
                });
                if !near_facet {
                    points_to_add.push(x);
                }
            }
            let mut inserted = 0usize;
            for x in points_to_add {
                let before = arena.points.len();
                arena.intern(x);
                if arena.points.len() > before {
                    inserted += 1;
                }
            }
            if inserted > 0 {
                note_split("steiner: interior points above hull faces recovery could not flip");
                continue;
            }
            break;
        }
        // **(c) A flat tet on a cell-face quad is a Delaunay degeneracy, not a constraint.** Four
        // co-circular nodes on a cell face (the lattice makes them common) give the Delaunay a
        // zero-volume tet lying on the quad; once the hull is recovered to the frozen diagonal the
        // interior keeps the other one, and when the two neighbours' apexes differ no flip, re-cone
        // or edge removal can take it out (`[FLAT-CLASS] hull 2`, reference case 3's `[V9]` node).
        // A point strictly inside the cell, a little in from the quad's centre, breaks the
        // co-circularity where it matters and the Delaunay is re-run. Never on a cell face (J1),
        // never within `tol` of a facet's plane inside the facet.
        if thin_class || interior_class {
            let mut face_count: BTreeMap<[u32; 3], usize> = BTreeMap::new();
            for t in &tets {
                for face in tet_faces(*t) {
                    let mut k = face;
                    k.sort_unstable();
                    *face_count.entry(k).or_insert(0) += 1;
                }
            }
            let mut centre = Vec3::new(0.0, 0.0, 0.0);
            let mut used: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
            for t in &tets {
                used.extend(t.iter().copied());
            }
            for id in &used {
                centre = centre.add(arena.points[*id as usize]);
            }
            centre = centre.scale(1.0 / used.len().max(1) as f64);
            let mut points_to_add: Vec<Vec3> = Vec::new();
            for t in &tets {
                let q = t.map(|id| arena.points[id as usize]);
                let volume = crate::meshgen::predicates::tet_signed_volume(q[0], q[1], q[2], q[3]).abs();
                let mut longest = 0.0f64;
                let mut shortest = f64::INFINITY;
                for a in 0..4 {
                    for b in a + 1..4 {
                        let d = q[b].sub(q[a]).dot(q[b].sub(q[a])).sqrt();
                        longest = longest.max(d);
                        shortest = shortest.min(d);
                    }
                }
                if volume > longest * longest * tol {
                    continue;
                }
                let hull = tet_faces(*t)
                    .iter()
                    .filter(|face| {
                        let mut k = **face;
                        k.sort_unstable();
                        face_count.get(&k) == Some(&1)
                    })
                    .count();
                if hull < 1
                    || !cell_planes.iter().any(|(normal, offset)| {
                        t.iter().all(|id| (normal.dot(arena.points[*id as usize]) - offset).abs() <= plane_tol)
                    })
                {
                    continue;
                }
                let mid = q[0].add(q[1]).add(q[2]).add(q[3]).scale(0.25);
                let inward = centre.sub(mid);
                let len = inward.dot(inward).sqrt();
                if len <= 0.0 || shortest <= 4.0 * tol {
                    continue;
                }
                let step = (0.25 * longest).min(0.5 * len);
                let x = mid.add(inward.scale(step / len));
                if cell_planes.iter().any(|(n, o)| (n.dot(x) - o).abs() <= plane_tol.max(tol)) {
                    continue;
                }
                // **A Steiner point beside an existing node is a sliver, not a repair.** a6b_r's cell
                // 71647 took one 7e-7 from a node the previous round had added: the two are one
                // point by `[V2]` and the tets between them are 1e-13 thick. Keep a new point at
                // least a tenth of its own step from every node and every other new point.
                let crowded = |y: Vec3| {
                    let d = y.sub(x);
                    d.dot(d) < (0.1 * step) * (0.1 * step)
                };
                if used.iter().any(|id| crowded(arena.points[*id as usize]))
                    || points_to_add.iter().any(|y| crowded(*y))
                {
                    continue;
                }
                let near_facet = facets.iter().any(|facet| {
                    if facet.len() < 3 {
                        return false;
                    }
                    let corner = |slot: usize| arena.points[facet[slot] as usize];
                    let mut want = Vec3::new(0.0, 0.0, 0.0);
                    for slot in 1..facet.len() - 1 {
                        want = want.add(corner(slot).sub(corner(0)).cross(corner(slot + 1).sub(corner(0))));
                    }
                    let l = want.dot(want).sqrt();
                    if l <= 0.0 {
                        return false;
                    }
                    let normal = want.scale(1.0 / l);
                    (normal.dot(x) - normal.dot(corner(0))).abs() <= (4.0 * tol).max(0.1 * step)
                        && inside_polygon(x, facet, &arena.points, normal, tol)
                });
                if near_facet {
                    continue;
                }
                if DIAG_CELL.with(|c| c.get()) { eprintln!("[STEINER-C] add {:?}", x); }
                points_to_add.push(x);
            }
            let mut inserted = 0usize;
            for x in points_to_add {
                let before = arena.points.len();
                arena.intern(x);
                if arena.points.len() > before {
                    inserted += 1;
                }
            }
            if inserted > 0 {
                note_split("steiner: interior points above flat cell-face quads");
                continue;
            }
            if thin_class {
                break;
            }
        }
        let on_one_cell_face = |ids: &[u32], points: &[Vec3]| {
            cell_planes.iter().any(|(normal, offset)| {
                ids.iter()
                    .all(|id| (normal.dot(points[*id as usize]) - offset).abs() <= plane_tol)
            })
        };
        let mut mesh_edges: std::collections::BTreeSet<[u32; 2]> = std::collections::BTreeSet::new();
        for t in &tets {
            for pair in [[0usize, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]] {
                let (x, y) = (t[pair[0]], t[pair[1]]);
                mesh_edges.insert(if x <= y { [x, y] } else { [y, x] });
            }
        }
        let mut inserted = 0usize;
        if edge_class {
            let mut to_split: std::collections::BTreeSet<[u32; 2]> = std::collections::BTreeSet::new();
            for facet in facets.iter() {
                if facet.len() < 3 || on_one_cell_face(facet, &arena.points) {
                    continue;
                }
                for slot in 0..facet.len() {
                    let (a, b) = (facet[slot], facet[(slot + 1) % facet.len()]);
                    let key = if a <= b { [a, b] } else { [b, a] };
                    if a == b || mesh_edges.contains(&key) || on_one_cell_face(&[a, b], &arena.points) {
                        continue;
                    }
                    to_split.insert(key);
                }
            }
            for [a, b] in to_split {
                let (pa, pb) = (arena.points[a as usize], arena.points[b as usize]);
                let d = pb.sub(pa);
                if d.dot(d).sqrt() <= 2.0 * tol {
                    continue;
                }
                // Only a NEW node: `intern` welds within the quantum, and an existing node it hands
                // back is not on this edge - inserting it bends the facet off its own plane.
                let before = arena.points.len();
                let mid = arena.intern(pa.add(pb).scale(0.5));
                if arena.points.len() == before {
                    continue;
                }
                if DIAG_CELL.with(|c| c.get()) { eprintln!("[STEINER-E] split {:?} at {:?}", [a, b], arena.points[mid as usize]); }
                for facet in facets.iter_mut() {
                    let n = facet.len();
                    let mut at = None;
                    for slot in 0..n {
                        let (x, y) = (facet[slot], facet[(slot + 1) % n]);
                        if (x == a && y == b) || (x == b && y == a) {
                            at = Some(slot + 1);
                            break;
                        }
                    }
                    if let Some(at) = at {
                        facet.insert(at, mid);
                        inserted += 1;
                    }
                }
            }
        } else {
            let mut points_to_add: Vec<Vec3> = Vec::new();
            for facet in facets.iter() {
                if facet.len() < 3 || on_one_cell_face(facet, &arena.points) {
                    continue;
                }
                let corner = |slot: usize| arena.points[facet[slot] as usize];
                let mut want = Vec3::new(0.0, 0.0, 0.0);
                for slot in 1..facet.len() - 1 {
                    want = want.add(corner(slot).sub(corner(0)).cross(corner(slot + 1).sub(corner(0))));
                }
                let len = want.dot(want).sqrt();
                if len <= 0.0 {
                    continue;
                }
                let normal = want.scale(1.0 / len);
                let offset = normal.dot(corner(0));
                for [u, v] in facet_crossing_edges(&tets, &arena.points, facet) {
                    let (pu, pv) = (arena.points[u as usize], arena.points[v as usize]);
                    let (du, dv) = (normal.dot(pu) - offset, normal.dot(pv) - offset);
                    if (du > 0.0) == (dv > 0.0) || du == dv {
                        continue;
                    }
                    let t = du / (du - dv);
                    let x = pu.add(pv.sub(pu).scale(t));
                    if !inside_polygon(x, facet, &arena.points, normal, -tol) {
                        continue;
                    }
                    if facet.iter().any(|id| {
                        let d = arena.points[*id as usize].sub(x);
                        d.dot(d).sqrt() <= tol
                    }) {
                        continue;
                    }
                    // Two crossing edges meeting near the facet cross it at nearly one point: keep
                    // one, or the pair is a `[V2]` duplicate with a 1e-13 sliver between (a6b_r's
                    // cell 71647, 7e-7 apart). A twentieth of the edge it was built on.
                    let sep = 0.05 * pv.sub(pu).dot(pv.sub(pu)).sqrt();
                    if points_to_add.iter().any(|y: &Vec3| {
                        let d = y.sub(x);
                        d.dot(d) < sep * sep
                    }) {
                        continue;
                    }
                    points_to_add.push(x);
                }
            }
            for x in points_to_add {
                let before = arena.points.len();
                arena.intern(x);
                if arena.points.len() > before {
                    inserted += 1;
                    if DIAG_CELL.with(|c| c.get()) { eprintln!("[STEINER-F] add {:?}", x); }
                }
            }
        }
        if inserted == 0 {
            break;
        }
        note_split(if edge_class {
            "steiner: facet edges split at their midpoints"
        } else {
            "steiner: facet-plane crossings inserted"
        });
    }
    *facets = entry_facets;
    arena.truncate(entry_nodes);
    Err(last)
}

// AI-FUNC-SUMMARY: `constrained_tets`, returning on refusal the tetrahedralisation it had reached as well as the reason (plan M-2.1 needs it to place Steiner points); side effects: none.
fn constrained_tets_detailed(
    points: &[Vec3],
    keys: &[NodeKey],
    boundary: &[[u32; 3]],
    facets: &[Vec<u32>],
    tol: f64,
) -> Result<Vec<[u32; 4]>, (&'static str, Vec<[u32; 4]>)> {
    let Some(tets) = delaunay_tets(points, keys) else {
        return Err(("the points have no tetrahedralisation", Vec::new()));
    };
    // **A facet edge that runs through a node is two facet edges.** The same rule
    // `constrained_face_triangulation` applies to its 2D constraints (§6.32), now applied in 3D
    // because the facet's rim comes from the faces and can therefore run along a lattice edge that a
    // trace point has split. Recovering such an edge *creates* it, which spans the split point and
    // puts a T-junction back into a cell that had none - 8 of them on a6a, and 33 hanging nodes
    // behind them (PLAN §6.44). Splitting first is a pure function of the facet and the points, so
    // it costs nothing and cannot disagree between cells.
    let facets: Vec<Vec<u32>> = facets
        .iter()
        .map(|facet| {
            if facet.len() < 3 {
                return facet.clone();
            }
            let mut out: Vec<u32> = Vec::with_capacity(facet.len());
            for slot in 0..facet.len() {
                let (a, b) = (facet[slot], facet[(slot + 1) % facet.len()]);
                out.push(a);
                let (p, q) = (points[a as usize], points[b as usize]);
                let along = q.sub(p);
                let len2 = along.dot(along);
                if len2 <= 0.0 {
                    continue;
                }
                let mut between: Vec<(f64, u32)> = (0..points.len() as u32)
                    .filter(|id| *id != a && *id != b && !facet.contains(id))
                    .filter_map(|id| {
                        let rel = points[id as usize].sub(p);
                        let t = rel.dot(along) / len2;
                        let off = rel.sub(along.scale(t));
                        (off.dot(off) <= 1.0e-18 * len2 && (1.0e-9..=1.0 - 1.0e-9).contains(&t))
                            .then_some((t, id))
                    })
                    .collect();
                between.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
                out.extend(between.into_iter().map(|(_, id)| id));
            }
            out
        })
        .collect();
    let facets = &facets[..];
    let frozen: std::collections::BTreeSet<[u32; 3]> = boundary
        .iter()
        .map(|t| {
            let mut k = *t;
            k.sort_unstable();
            k
        })
        .collect();
    // Faces carried by exactly one tet are the outer boundary; by two, interior.
    let faces_of = |tets: &[[u32; 4]]| -> BTreeMap<[u32; 3], usize> {
        let mut carried: BTreeMap<[u32; 3], usize> = BTreeMap::new();
        for tet in tets {
            for face in tet_faces(*tet) {
                let mut key = face;
                key.sort_unstable();
                *carried.entry(key).or_insert(0) += 1;
            }
        }
        carried
    };
    let hull_of = |carried: &BTreeMap<[u32; 3], usize>| -> std::collections::BTreeSet<[u32; 3]> {
        carried
            .iter()
            .filter(|(_, count)| **count == 1)
            .map(|(face, _)| *face)
            .collect()
    };
    let mut carried = faces_of(&tets);
    let mut outer = hull_of(&carried);
    let edges_of = |faces: &std::collections::BTreeSet<[u32; 3]>| {
        let mut out: std::collections::BTreeSet<[u32; 2]> = std::collections::BTreeSet::new();
        for face in faces {
            for slot in 0..3 {
                let (x, y) = (face[slot], face[(slot + 1) % 3]);
                out.insert(if x <= y { [x, y] } else { [y, x] });
            }
        }
        out
    };
    // **The Delaunay hull is not the prescribed boundary, and that is expected.** Both triangulate
    // the same convex surface on the same nodes; they disagree wherever a constraint edge on a face
    // is not the Delaunay diagonal. Recovering it is a flip problem, not a reason to give the cell
    // to the fan - and the fan is what carries every remaining conformity risk (PLAN §6.36).
    let mut tets = tets;
    let mut recovery_failed: Option<&'static str> = None;
    if outer != frozen {
        match recover_boundary(&tets, points, &frozen) {
            Ok(recovered) => {
                tets = recovered;
                carried = faces_of(&tets);
                outer = hull_of(&carried);
            }
            // Kept and reported instead of collapsed into one refusal: the three ways recovery can
            // stop want three different follow-ups, and a single name would hide which is the
            // population.
            Err(reason) => recovery_failed = Some(reason),
        }
    }
    // **Then the facet's edges, which is the first half of facet recovery.** A facet cannot be a
    // union of mesh faces until its own edges are edges of the mesh; that is 52 of a6a's declines
    // and 853 of a3's, against 216 and 602 where the edges are all present and only the interior is
    // uncovered (PLAN §6.44). The two halves need different machinery, and this is the one edge
    // removal already does. Attempted only when something is actually missing, so the common case
    // pays a set lookup.
    {
        let protected = edges_of(&outer);
        let missing = facets.iter().any(|facet| {
            facet.len() >= 3
                && (0..facet.len()).any(|slot| {
                    let (a, b) = (facet[slot], facet[(slot + 1) % facet.len()]);
                    a != b && !tets.iter().any(|t| t.contains(&a) && t.contains(&b))
                })
        });
        if missing {
            if let Some(recovered) = recover_facet_edges(&tets, points, facets, &protected) {
                tets = recovered;
                carried = faces_of(&tets);
                outer = hull_of(&carried);
            }
        }
    }
    // **And then the facet's INTERIOR, which is the other half.** Its edges being mesh edges does
    // not make a facet a union of mesh faces; something can still cross the middle of it, and on
    // A-3 that residue strands more interface area than any other refusal. Every facet is offered,
    // in order; a facet nothing crosses costs one pass over the edges and returns immediately, and
    // a recovery that cannot finish leaves the tets it was given rather than a half-recovered
    // complex. Protection is recomputed here because the edge recovery above may have moved the
    // hull.
    {
        let mut protected = edges_of(&outer);
        for facet in facets {
            for slot in 0..facet.len() {
                let (a, b) = (facet[slot], facet[(slot + 1) % facet.len()]);
                protected.insert(if a <= b { [a, b] } else { [b, a] });
            }
        }
        for facet in facets {
            if facet.len() < 3 || facet_crossing_edges(&tets, points, facet).is_empty() {
                continue;
            }
            if let Some(recovered) = recover_facet_interior(&tets, points, facet, &protected) {
                tets = recovered;
                carried = faces_of(&tets);
                outer = hull_of(&carried);
            }
        }
    }
    // **Then the slivers, which are the third goal property.** Nothing above this line looks at
    // element shape at all, and the measurement says it should: §5.2's table puts 0.02 % of a1's
    // tets below 10° and §7.4 puts 19.6 %. The pass only flips, so it costs no elements, and it is
    // guarded rather than trusted - if it moved the hull the cell keeps the tets it had, and the
    // facet checks below still run on whatever it produced.
    {
        let improved = improve_dihedral(&tets, points, facets, 24);
        let after = hull_of(&faces_of(&improved));
        if after == outer {
            tets = improved;
            carried = faces_of(&tets);
        }
    }
    // **Both checks always run, and the reason names the combination.** Returning on the first
    // failure would have made the second one unmeasurable: on a8 only 24 of 4,377 cells reach the
    // facet test if the boundary test can return early, so "facet recovery is never needed" would
    // have been a statement about 24 cells dressed up as one about the population.
    // **A flat tet on a quad facet covers the facet twice.** Its four vertices are the quad's, so its
    // faces are BOTH triangulations of it, and the facet reads `covered/want` 2.000 exactly -
    // reference case 1's largest refusal class. The neighbours on one side use one diagonal and the
    // neighbours on the other the other; flipping one side's pair to the other diagonal makes the
    // flat tet's two sides coincide, and it is then removed. Hull unchanged by construction; kept
    // only when every new tet orients and the volume is preserved.
    {
        let mut protected = edges_of(&outer);
        for facet in facets {
            for slot in 0..facet.len() {
                let (a, b) = (facet[slot], facet[(slot + 1) % facet.len()]);
                protected.insert(if a <= b { [a, b] } else { [b, a] });
            }
        }
        let flat_in = |set: &[[u32; 4]]| {
            set.iter()
                .filter(|t| {
                    let p = [points[t[0] as usize], points[t[1] as usize], points[t[2] as usize], points[t[3] as usize]];
                    let v = crate::meshgen::predicates::tet_signed_volume(p[0], p[1], p[2], p[3]).abs();
                    let mut l = 0.0f64;
                    for a in 0..4 {
                        for b in a + 1..4 {
                            let d = p[b].sub(p[a]);
                            l = l.max(d.dot(d).sqrt());
                        }
                    }
                    v <= l * l * tol
                })
                .count()
        };
        let flattened = remove_flat_quad_tets(&tets, points, tol, &protected);
        if DIAG_CELL.with(|c| c.get()) {
            eprintln!(
                "[FLAT-STAGE] flat {} -> {} hull kept {}",
                flat_in(&tets),
                flat_in(&flattened),
                hull_of(&faces_of(&flattened)) == outer
            );
        }
        if flat_in(&flattened) < flat_in(&tets) {
            let after = hull_of(&faces_of(&flattened));
            if after == outer {
                tets = flattened;
                carried = faces_of(&tets);
            }
        }
        // **A tet whose four vertices are one facet's is flat at THAT facet's band, not at `tol`.**
        // A facet is planar only to its own trace snap (`facet_plane`'s band, up to ~1e7 `tol` on
        // a9), so the slab between the two triangulations of a bent quad is too thick for the test
        // above and still covers the facet twice - `covered/want` 2.000 with `flat 0`, a9's
        // largest §7.4 refusal. The same removal at the band, accepted only if it lowers the count
        // of such tets with the hull kept, picks one diagonal for both sides. Only on the retry
        // `plc_attempt` makes when the facet-split fan has also refused (`BAND_FLAT`): such a slab
        // is ~1 % of an edge thick, not flat, and can be the only tet of its body at a curve node,
        // so the caller checks every on-surface node still has its body before it keeps the result.
        let facet_bands: Vec<(std::collections::BTreeSet<u32>, f64)> = facets
            .iter()
            .filter(|f| f.len() >= 4)
            .filter_map(|f| facet_plane(f, points, tol).map(|(_, _, band)| (f.iter().copied().collect(), band)))
            .filter(|(_, band)| *band > tol)
            .collect();
        let on_one_facet = |set: &[[u32; 4]]| {
            set.iter()
                .filter(|t| facet_bands.iter().any(|(nodes, _)| t.iter().all(|v| nodes.contains(v))))
                .count()
        };
        let before = if BAND_FLAT.with(|c| c.get()) { on_one_facet(&tets) } else { 0 };
        if before > 0 {
            let band = facet_bands.iter().map(|(_, b)| *b).fold(tol, f64::max);
            let flattened = remove_flat_quad_tets(&tets, points, band, &protected);
            if on_one_facet(&flattened) < before && hull_of(&faces_of(&flattened)) == outer {
                tets = flattened;
                carried = faces_of(&tets);
            }
        }
    }
    let boundary_ok = outer == frozen;
    // **Which KIND of mismatch, because they need different cures.** The cell's region is a convex
    // tet, so `delaunay_tets` puts on its hull exactly the points that lie on the tet's surface. If
    // every node the frozen boundary uses is still a hull node, the two boundaries cover the same
    // surface and differ only in how they split it - a combinatorial difference, and the constraint
    // edge that forces it is recoverable by flips. If a node is MISSING from the hull, the point
    // rounded to the inside of its face plane and `delaunay_tets` decided that with an exact
    // predicate, which has no rounding level to hide in; no amount of flipping puts an interior
    // point back on the hull. Naming the two separately is what stops the second being attacked
    // with the first's tools.
    let mut hull_nodes: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for face in &outer {
        hull_nodes.extend(face.iter().copied());
    }
    let structural = frozen
        .iter()
        .flat_map(|face| face.iter())
        .any(|node| !hull_nodes.contains(node));
    // **And the mismatch in the other direction, which had never been asked.** A node the HULL
    // carries and the frozen boundary does not is just as unflippable: the cell's outer surface has
    // a vertex on it that its neighbours have never heard of, and no flip or shave removes a point
    // from the convex hull of the points it was given. Those points come from the surface fragment,
    // whose rim is clipped to the tet and therefore lands ON the cell's faces - the same curve the
    // face's trace already put there, computed a second way. Naming it separately is what
    // distinguishes "the two boundaries split one surface differently" from "they are not the same
    // point set at all".
    let mut frozen_nodes: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for face in &frozen {
        frozen_nodes.extend(face.iter().copied());
    }
    let intruding = hull_nodes.iter().filter(|node| !frozen_nodes.contains(node)).count();

    let mut facets_ok = true;
    let mut facet_edges_missing = 0usize;
    let mut facet_interior_uncovered = 0usize;
    for facet in facets {
        if facet.len() < 3 {
            return Err(("a facet has fewer than three vertices", Vec::new()));
        }
        let corner = |slot: usize| points[facet[slot] as usize];
        let mut want = Vec3::new(0.0, 0.0, 0.0);
        for slot in 1..facet.len() - 1 {
            want = want.add(corner(slot).sub(corner(0)).cross(corner(slot + 1).sub(corner(0))));
        }
        let want_area = want.dot(want).sqrt() * 0.5;
        if want_area <= 0.0 {
            return Err(("a facet has no area", Vec::new()));
        }
        let Some((normal, offset, band)) = facet_plane(facet, points, tol) else {
            return Err(("a facet has no area", Vec::new()));
        };
        // Every face of the mesh lying ON the facet and inside its outline. Summed by PROJECTED
        // area, because a facet the mesh cuts through is short and one it covers twice is long, and
        // only an area test sees both - and projected because the facet is bent to its own snap
        // (`facet_plane`), and the projection of a triangulation of a bent polygon sums to the
        // polygon's vector area whichever way it is triangulated.
        let mut covered = 0.0;
        for face in carried.keys() {
            let p = [
                points[face[0] as usize],
                points[face[1] as usize],
                points[face[2] as usize],
            ];
            if !face_on_facet_plane(*face, facet, points, (normal, offset, band), tol) {
                continue;
            }
            let centre = p[0].add(p[1]).add(p[2]).scale(1.0 / 3.0);
            if !inside_polygon(centre, facet, points, normal, tol) {
                continue;
            }
            let area2 = p[1].sub(p[0]).cross(p[2].sub(p[0]));
            covered += area2.dot(normal).abs() * 0.5;
            if DIAG_CELL.with(|c| c.get()) {
                let owners: Vec<(usize, f64)> = tets
                    .iter()
                    .enumerate()
                    .filter(|(_, t)| face.iter().all(|v| t.contains(v)))
                    .map(|(i, t)| {
                        (i, crate::meshgen::predicates::tet_signed_volume(
                            points[t[0] as usize], points[t[1] as usize],
                            points[t[2] as usize], points[t[3] as usize]))
                    })
                    .collect();
                eprintln!("[COVER] facet {:?} face {:?} area {:.3e} owners {:?}", facet, face, area2.dot(normal).abs() * 0.5, owners);
            }
        }
        if (covered - want_area).abs() > want_area * 1.0e-9 {
            facets_ok = false;
            // **Which half of facet recovery is missing.** A constraint facet is recovered in two
            // stages: its EDGES must be edges of the tetrahedralisation, and then its interior must
            // be covered by faces. They need different machinery - edges are recovered by removing
            // what crosses them, interiors by flipping or by a Steiner point - so a single refusal
            // naming both is a refusal that cannot be acted on. Counted here, and reported as two
            // reasons below.
            let mut mesh_edges: std::collections::BTreeSet<[u32; 2]> =
                std::collections::BTreeSet::new();
            for tet in &tets {
                for pair in [[0usize, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]] {
                    let (x, y) = (tet[pair[0]], tet[pair[1]]);
                    mesh_edges.insert(if x <= y { [x, y] } else { [y, x] });
                }
            }
            let missing = (0..facet.len())
                .filter(|slot| {
                    let (x, y) = (facet[*slot], facet[(slot + 1) % facet.len()]);
                    let key = if x <= y { [x, y] } else { [y, x] };
                    !mesh_edges.contains(&key)
                })
                .count();
            if missing > 0 {
                facet_edges_missing += missing;
                // Print-only: for each missing facet edge, the node nearest to lying ON it
                // (perpendicular distance over length, strictly between the ends), whether the
                // mesh joins both ends to that node, and the facet's own bend over its length.
                if diag_on("RUSTMSPT_FACET_DIAG") {
                    let bend = facet
                        .iter()
                        .map(|v| (normal.dot(points[*v as usize]) - offset).abs())
                        .fold(0.0f64, f64::max);
                    for slot in 0..facet.len() {
                        let (x, y) = (facet[slot], facet[(slot + 1) % facet.len()]);
                        let key = if x <= y { [x, y] } else { [y, x] };
                        if mesh_edges.contains(&key) {
                            continue;
                        }
                        let (p, q) = (points[x as usize], points[y as usize]);
                        let along = q.sub(p);
                        let len2 = along.dot(along);
                        let mut best = (f64::INFINITY, u32::MAX, 0.0f64);
                        for (id, point) in points.iter().enumerate() {
                            let id = id as u32;
                            if id == x || id == y {
                                continue;
                            }
                            let rel = point.sub(p);
                            let t = rel.dot(along) / len2;
                            if !(0.0..=1.0).contains(&t) {
                                continue;
                            }
                            let off = rel.sub(along.scale(t));
                            let d = (off.dot(off) / len2).sqrt();
                            if d < best.0 {
                                best = (d, id, t);
                            }
                        }
                        let joined = best.1 != u32::MAX && {
                            let e = |a: u32, b: u32| mesh_edges.contains(&if a <= b { [a, b] } else { [b, a] });
                            e(x, best.1) && e(best.1, y)
                        };
                        let crossing = tets.iter().any(|tet| {
                            [[0usize, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]].iter().any(|pr| {
                                let (u, v) = (tet[pr[0]], tet[pr[1]]);
                                u != x && u != y && v != x && v != y && {
                                    let (a, b) = (points[u as usize], points[v as usize]);
                                    let n = b.sub(a).cross(along);
                                    let nn = n.dot(n);
                                    nn > 0.0 && {
                                        let w = p.sub(a);
                                        let dist = (w.dot(n)).abs() / nn.sqrt();
                                        let s1 = w.cross(along).dot(n) / nn;
                                        let t1 = w.cross(b.sub(a)).dot(n) / nn;
                                        dist <= 1.0e-9 * len2.sqrt() && (0.0..=1.0).contains(&s1) && (0.0..=1.0).contains(&t1)
                                    }
                                }
                            })
                        });
                        let frozen_edge = frozen.iter().any(|f| f.contains(&x) && f.contains(&y));
                        let hull_edge = outer.iter().any(|f| f.contains(&x) && f.contains(&y));
                        eprintln!(
                            "[EDGE-DIAG] round {:?} node-in-facet {:?} ends-on-boundary {} {} frozen-edge {} hull-edge {} facet n {} bend/len {:.3e} nearest node off/len {:.3e} at t {:.3} joined {} crossed-by-mesh-edge {}",
                            DIAG_ROUND.with(|c| c.get()),
                            facet.iter().position(|v| *v == best.1).map(|at| (at, slot, facet.len())),
                            frozen_nodes.contains(&x),
                            frozen_nodes.contains(&y),
                            frozen_edge,
                            hull_edge,
                            facet.len(),
                            bend / len2.sqrt(),
                            best.0,
                            best.2,
                            joined,
                            crossing
                        );
                    }
                }
            } else {
                facet_interior_uncovered += 1;
                // Print-only: what an uncovered facet looks like - its own bend against `tol`,
                // how much of it the faces cover, how many mesh edges cross it, how many reflex
                // corners it has. This is what showed the class was mostly a planarity artefact.
                if diag_on("RUSTMSPT_FACET_DIAG") {
                    let dev = facet
                        .iter()
                        .map(|v| (normal.dot(points[*v as usize]) - offset).abs())
                        .fold(0.0f64, f64::max);
                    let crossing = facet_crossing_edges(&tets, points, facet).len();
                    let mut reflex = 0usize;
                    for slot in 0..facet.len() {
                        let a = corner((slot + facet.len() - 1) % facet.len());
                        let b = corner(slot);
                        let c = corner((slot + 1) % facet.len());
                        if b.sub(a).cross(c.sub(b)).dot(normal) < 0.0 {
                            reflex += 1;
                        }
                    }
                    eprintln!(
                        "[FACET-DIAG] {:?} n {} dev/tol {:.3e} covered/want {:.6} crossing {} reflex {} flat {}",
                        facet,
                        facet.len(),
                        dev / tol,
                        covered / want_area,
                        crossing,
                        reflex,
                        tets.iter().filter(|t| {
                            let p = [points[t[0] as usize], points[t[1] as usize], points[t[2] as usize], points[t[3] as usize]];
                            let v = crate::meshgen::predicates::tet_signed_volume(p[0], p[1], p[2], p[3]).abs();
                            let mut l = 0.0f64;
                            for a in 0..4 { for b in a + 1..4 { let d = p[b].sub(p[a]); l = l.max(d.dot(d).sqrt()); } }
                            v <= l * l * tol
                        }).count()
                    );
                }
            }
        }
    }
    // **A tet whose volume cannot be computed in double is not an element.** `orient3d_filtered`
    // reports whether its own static error bound held; when it did not, the floating-point
    // determinant is inside the noise and only the exact fallback knows the sign. Those are exactly
    // the tets `[V1]` reads as a signed volume of +-0 - it computes in double, as any solver
    // assembling a Jacobian would. This is the predicate's own bound rather than a quality
    // threshold: there is no number here to tune.
    //
    // §7.4 declines the cell rather than emitting one, which sends it to the fan - a conforming
    // refusal, and the trade this project's own rule asks for. Three steps in a row bought
    // acceptance and paid for it in `[V1]` (3 -> 7 -> 19 -> 20), each recorded as "the same trade as
    // before" and never re-examined; this is where that stops (PLAN §6.45).
    // Thin tets are REMOVED before they are counted, and the cell is declined only for those that
    // survive. Protected: the boundary's edges and every facet's edges, so removal cannot undo
    // either recovery.
    {
        let mut protected = edges_of(&outer);
        for facet in facets {
            for slot in 0..facet.len() {
                let (a, b) = (facet[slot], facet[(slot + 1) % facet.len()]);
                protected.insert(if a <= b { [a, b] } else { [b, a] });
            }
        }
        tets = remove_thin_tets(&tets, points, tol, &protected);
        carried = faces_of(&tets);
        outer = hull_of(&carried);
    }
    let unmeasurable = tets.iter().any(|t| {
        let p = [
            points[t[0] as usize],
            points[t[1] as usize],
            points[t[2] as usize],
            points[t[3] as usize],
        ];
        // **Thinner than the node quantum is not an element.** Measured at emit time with the exact
        // predicate, §7.4 produces NO inverted tet - and `[V1]` finds sixteen in the written file,
        // so they are tipped over downstream rather than born that way. The bound is therefore not
        // about computing the volume here but about surviving a later nudge: a tet's volume changes
        // by about its face area times any displacement of a vertex, so one whose volume is below
        // `longest² × tol` has a height under `tol` and its orientation is at the mercy of whatever
        // moves a node next. `tol` is the cell's own relative tolerance, already a parameter - this
        // adds no number of its own.
        let volume = crate::meshgen::predicates::tet_signed_volume(p[0], p[1], p[2], p[3]).abs();
        let mut longest = 0.0f64;
        for a in 0..4 {
            for b in a + 1..4 {
                let d = p[b].sub(p[a]);
                longest = longest.max(d.dot(d).sqrt());
            }
        }
        volume <= longest * longest * tol
    });
    // Print-only: what the surviving thin tets are - hull faces they carry and protected edges.
    if unmeasurable && boundary_ok && facets_ok && std::env::var_os("RUSTMSPT_THIN_DIAG").is_some() {
        let hull_set: std::collections::BTreeSet<[u32; 3]> = outer.iter().copied().collect();
        let mut prot = edges_of(&outer);
        let boundary_edges = prot.len();
        for facet in facets {
            for slot in 0..facet.len() {
                let (a, b) = (facet[slot], facet[(slot + 1) % facet.len()]);
                prot.insert(if a <= b { [a, b] } else { [b, a] });
            }
        }
        let _ = boundary_edges;
        let bedges = edges_of(&outer);
        for t in &tets {
            let p = [points[t[0] as usize], points[t[1] as usize], points[t[2] as usize], points[t[3] as usize]];
            let volume = crate::meshgen::predicates::tet_signed_volume(p[0], p[1], p[2], p[3]).abs();
            let mut longest = 0.0f64;
            for a in 0..4 {
                for b in a + 1..4 {
                    let d = p[b].sub(p[a]);
                    longest = longest.max(d.dot(d).sqrt());
                }
            }
            if volume > longest * longest * tol {
                continue;
            }
            let hull_faces = tet_faces(*t)
                .iter()
                .filter(|f| {
                    let mut k = **f;
                    k.sort_unstable();
                    hull_set.contains(&k)
                })
                .count();
            let mut pe = 0;
            let mut be = 0;
            for pair in [[0usize, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]] {
                let (x, y) = (t[pair[0]], t[pair[1]]);
                let e = if x <= y { [x, y] } else { [y, x] };
                if prot.contains(&e) { pe += 1; }
                if bedges.contains(&e) { be += 1; }
            }
            let mut free = String::new();
            for pair in [[0usize, 1], [0, 2], [0, 3], [1, 2], [1, 3], [2, 3]] {
                let (x, y) = (t[pair[0]], t[pair[1]]);
                let e = if x <= y { [x, y] } else { [y, x] };
                if prot.contains(&e) {
                    continue;
                }
                let ring = tets.iter().filter(|u| u.contains(&x) && u.contains(&y)).count();
                let r = match remove_edge(&tets, points, e) {
                    Ok(_) => "ok".to_string(),
                    Err(w) => w.to_string(),
                };
                free.push_str(&format!(" ring {} -> {}", ring, r));
            }
            eprintln!(
                "[THIN-DIAG] height/longest {:.3e} hull_faces {} protected_edges {} boundary_edges {} facets {}{}",
                volume / (longest * longest) / longest, hull_faces, pe, be, facets.len(), free
            );
        }
    }
    let verdict: Result<(), &'static str> = match (boundary_ok, facets_ok, structural || intruding > 0) {
        (true, true, _) if unmeasurable => Err("a tet is thinner than the node quantum"),
        (true, true, _) => Ok(()),
        (false, true, false) => Err(recovery_failed
            .unwrap_or("the boundary is split differently, but on the same nodes")),
        (false, true, true) => Err(if structural {
            "the boundary uses a node that is not on the hull"
        } else {
            "the hull carries a node the boundary has never heard of"
        }),
        (true, false, _) => Err(if facet_edges_missing > 0 {
            "a facet edge is not an edge of the tetrahedralisation"
        } else {
            "a facet's edges are all there but its interior is not covered"
        }),
        (false, false, false) => Err("neither the boundary nor the facets survive"),
        (false, false, true) => Err("a boundary node is off the hull, and the facets fail too"),
    };
    match verdict {
        Ok(()) => Ok(tets),
        Err(reason) => Err((reason, tets)),
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Group a cell's tets into `SPEC_meshgen_geometry.md` §7.5's sub-regions — the connected
//   components of the tets NOT separated by a constraint face.
// Inputs: the tets, the constraint facets as index polygons, the point table and a tolerance.
// Returns: a region id per tet, numbered by the order the regions are first met.
// Side effects: None.
// Notes: **This is where the over-cut stops mattering, and it is worth stating plainly.** A facet
//   that does not separate the cell - a strut face ending at a rim inside it - leaves ONE region,
//   because material flows around the rim and the flood fill goes with it. The plane-driven route
//   could not express that at all: an infinite plane always separates, so a rim became a spurious
//   material boundary and the cell was refused rather than meshed (PLAN §6.26). Here the same
//   geometry simply produces one region and one label.
//
//   A face is a constraint exactly when it lies in a facet's plane AND its centroid is inside that
//   facet's outline. The outline test is what distinguishes a face on the facet from a face merely
//   coplanar with it somewhere else - which is the same distinction `fragment_in_cell` makes for
//   triangles, for the same reason.
pub fn regions_by_constraint(
    tets: &[[u32; 4]],
    facets: &[Vec<u32>],
    points: &[Vec3],
    tol: f64,
) -> Vec<u32> {
    // Each facet's plane once, so the per-face test is a handful of dot products.
    let planes: Vec<(Vec3, f64, f64, &Vec<u32>)> = facets
        .iter()
        .filter_map(|facet| {
            let (normal, offset, band) = facet_plane(facet, points, tol)?;
            Some((normal, offset, band, facet))
        })
        .collect();
    let blocked = |face: [u32; 3]| -> bool {
        let p = [
            points[face[0] as usize],
            points[face[1] as usize],
            points[face[2] as usize],
        ];
        let centre = p[0].add(p[1]).add(p[2]).scale(1.0 / 3.0);
        planes.iter().any(|(normal, offset, band, facet)| {
            face_on_facet_plane(face, facet, points, (*normal, *offset, *band), tol)
                && inside_polygon(centre, facet, points, *normal, tol)
        })
    };

    let mut carried: BTreeMap<[u32; 3], Vec<usize>> = BTreeMap::new();
    for (at, tet) in tets.iter().enumerate() {
        for face in tet_faces(*tet) {
            let mut key = face;
            key.sort_unstable();
            carried.entry(key).or_default().push(at);
        }
    }

    let mut region: Vec<u32> = vec![u32::MAX; tets.len()];
    let mut next = 0u32;
    for seed in 0..tets.len() {
        if region[seed] != u32::MAX {
            continue;
        }
        let mut frontier = vec![seed];
        while let Some(at) = frontier.pop() {
            if region[at] != u32::MAX {
                continue;
            }
            region[at] = next;
            for face in tet_faces(tets[at]) {
                let mut key = face;
                key.sort_unstable();
                if blocked(key) {
                    continue;
                }
                for other in carried.get(&key).into_iter().flatten() {
                    if region[*other] == u32::MAX {
                        frontier.push(*other);
                    }
                }
            }
        }
        next += 1;
    }
    region
}

// AI-FUNC-SUMMARY:
// Purpose: Whether a coplanar point lies inside a convex polygon.
// Inputs: the point, the polygon's indices, the point table, the polygon's unit normal, and a
//   tolerance.
// Returns: bool.
// Side effects: None.
// Notes: Convex by construction - the facets are triangles clipped to a tet - so the sign of the
//   cross product against the normal is the whole test, and a point on an edge counts as inside so
//   that two faces meeting along one are both credited.
// AI-FUNC-SUMMARY: Whether a mesh face lies ON a constraint facet's plane - every vertex either a facet vertex within the facet's own band or any other node within `tol`; returns bool; side effects: none.
// Notes: The band exists because the facet's own vertices are bent by their snap (`facet_plane`);
//   it must not extend to other nodes. Letting it did: a sliver tet lying flat along a bent facet
//   has its apex inside the band, so both of its faces counted as the facet and a8's cell 507267
//   read 1.416 of its facet covered - refused as "interior not covered" for being covered twice.
pub(crate) fn face_on_facet_plane(
    face: [u32; 3],
    facet: &[u32],
    points: &[Vec3],
    plane: (Vec3, f64, f64),
    tol: f64,
) -> bool {
    let (normal, offset, band) = plane;
    face.iter().all(|v| {
        let d = (normal.dot(points[*v as usize]) - offset).abs();
        if facet.contains(v) {
            d <= band
        } else {
            d <= tol
        }
    })
}

// AI-FUNC-SUMMARY:
// Purpose: A constraint facet's plane and the band within which a face lies ON the facet.
// Inputs: the facet as an index polygon, the point table and the cell's relative tolerance.
// Returns: (unit normal, offset, band), or None for a facet with no area.
// Side effects: None.
// Notes: **A facet is planar only to its own snap.** Its rim vertices are matched to the face
//   traces (§6.43), which moves them off the clipped triangle's plane by up to the weld distance,
//   so a facet of four to six vertices is a slightly bent polygon. Testing faces against `tol`
//   alone rejected every face of such a facet - on A-3, 90 % of the "interior is not covered"
//   refusals had no crossing edge at all and were covered to the digit by faces a few hundred to
//   a few million `tol` off the plane. The band is the facet's own deviation plus `tol`, so every
//   triangle of the facet's own vertices lies inside it by construction and nothing else is
//   widened beyond what the facet itself already is.
pub(crate) fn facet_plane(facet: &[u32], points: &[Vec3], tol: f64) -> Option<(Vec3, f64, f64)> {
    if facet.len() < 3 {
        return None;
    }
    let corner = |slot: usize| points[facet[slot] as usize];
    let mut normal = Vec3::new(0.0, 0.0, 0.0);
    for slot in 1..facet.len() - 1 {
        normal = normal.add(corner(slot).sub(corner(0)).cross(corner(slot + 1).sub(corner(0))));
    }
    let length = normal.dot(normal).sqrt();
    if length <= 0.0 {
        return None;
    }
    let normal = normal.scale(1.0 / length);
    let offset = normal.dot(corner(0));
    let deviation = facet
        .iter()
        .map(|v| (normal.dot(points[*v as usize]) - offset).abs())
        .fold(0.0f64, f64::max);
    Some((normal, offset, tol + deviation))
}

// AI-FUNC-SUMMARY:
// Purpose: The cap outline of one component whose facets in a cell all lie in one plane: the convex hull of their vertices.
// Inputs: the component's facets (node ids into `points`), `tol` (the arithmetic tolerance `facet_plane` widens by).
// Returns: the hull ring (no three collinear) when every facet lies in the first one's plane band, every facet vertex
//   lies on the hull's boundary, AND there are two or more facets or the one facet's ring crosses itself; `None`
//   otherwise.
// Side effects: None.
// Notes: A closed surface cannot end inside the cell, and with every facet of the component in one plane nothing out of
//   the plane continues it here, so the union's outline lies on the cell boundary: the union IS the plane's convex
//   cross-section of the tet, whose corners are facet vertices. Fanning the facets one by one is wrong when they overlap
//   (a8's struts share face planes) or when snapping rim vertices onto boundary nodes (M-2.2) left a ring crossing itself
//   (a8 cell 29842's [8, 6, 1, 7, 4], edges 8-6 and 1-7 crossing): the fans then cover part of the cross-section twice
//   and a piece does not close. A single simple facet is left to its own fan.
pub(crate) fn coplanar_cap_outline(facets: &[&[u32]], points: &[Vec3], tol: f64) -> Option<Vec<u32>> {
    let first = *facets.first()?;
    let (normal, offset, band) = facet_plane(first, points, tol)?;
    for facet in facets {
        let (other, _, _) = facet_plane(facet, points, tol)?;
        let off = other.cross(normal);
        if off.dot(off) > 1.0e-12 {
            return None;
        }
        if facet
            .iter()
            .any(|v| (normal.dot(points[*v as usize]) - offset).abs() > band)
        {
            return None;
        }
    }
    let axis_u = {
        let seed = if normal.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let u = seed.sub(normal.scale(seed.dot(normal)));
        u.scale(1.0 / u.dot(u).sqrt())
    };
    let axis_v = normal.cross(axis_u);
    let flat = |v: u32| {
        let p = points[v as usize];
        (p.dot(axis_u), p.dot(axis_v))
    };
    let turn = |o: (f64, f64), a: (f64, f64), b: (f64, f64)| {
        (a.0 - o.0) * (b.1 - o.1) - (a.1 - o.1) * (b.0 - o.0)
    };
    if facets.len() == 1 {
        let n = first.len();
        let mut crosses = false;
        for i in 0..n {
            for j in i + 2..n {
                if i == 0 && j == n - 1 {
                    continue;
                }
                let (a, b) = (flat(first[i]), flat(first[(i + 1) % n]));
                let (c, d) = (flat(first[j]), flat(first[(j + 1) % n]));
                if turn(a, b, c) * turn(a, b, d) < 0.0 && turn(c, d, a) * turn(c, d, b) < 0.0 {
                    crosses = true;
                }
            }
        }
        if !crosses {
            return None;
        }
    }
    let mut nodes: Vec<u32> = facets.iter().flat_map(|f| f.iter().copied()).collect();
    nodes.sort_unstable();
    nodes.dedup();
    let mut sorted: Vec<((f64, f64), u32)> = nodes.iter().map(|v| (flat(*v), *v)).collect();
    sorted.sort_by(|a, b| {
        a.0 .0
            .partial_cmp(&b.0 .0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.0 .1.partial_cmp(&b.0 .1).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.1.cmp(&b.1))
    });
    let mut hull: Vec<((f64, f64), u32)> = Vec::new();
    for pass in 0..2 {
        let start = hull.len();
        let order: Vec<((f64, f64), u32)> = if pass == 0 {
            sorted.clone()
        } else {
            sorted.iter().rev().copied().collect()
        };
        for p in order {
            while hull.len() >= start + 2
                && turn(hull[hull.len() - 2].0, hull[hull.len() - 1].0, p.0) <= 0.0
            {
                hull.pop();
            }
            hull.push(p);
        }
        hull.pop();
    }
    if hull.len() < 3 {
        return None;
    }
    // Every facet vertex must lie ON the outline. A vertex inside it is where something else
    // meets this plane - a3's cube face carries its intersection curve with the sphere - and a
    // fan of the outline would drop it, leaving the other component's cut nothing to separate
    // the cap by (a3's whole-cell fans 4 -> 54 when this was missing). The distance is taken in
    // the plane against the same band the coplanarity test used.
    let on_outline = |q: (f64, f64)| {
        (0..hull.len()).any(|slot| {
            let (a, b) = (hull[slot].0, hull[(slot + 1) % hull.len()].0);
            let length = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
            length > 0.0 && turn(a, b, q).abs() / length <= band
        })
    };
    if !sorted.iter().all(|p| on_outline(p.0)) {
        return None;
    }
    Some(hull.iter().map(|p| p.1).collect())
}

// AI-FUNC-SUMMARY: Whether every vertex of `a` lies in facet `b`'s plane band and inside its outline (edges included, within `tol`); returns bool; side effects: none.
pub(crate) fn facet_within(a: &[u32], b: &[u32], points: &[Vec3], tol: f64) -> bool {
    let Some((normal, offset, band)) = facet_plane(b, points, tol) else {
        return false;
    };
    a.iter().all(|v| {
        let p = points[*v as usize];
        (normal.dot(p) - offset).abs() <= band && inside_polygon(p, b, points, normal, tol)
    })
}

pub(crate) fn inside_polygon(point: Vec3, facet: &[u32], points: &[Vec3], normal: Vec3, tol: f64) -> bool {
    for slot in 0..facet.len() {
        let a = points[facet[slot] as usize];
        let b = points[facet[(slot + 1) % facet.len()] as usize];
        if b.sub(a).cross(point.sub(a)).dot(normal) < -tol {
            return false;
        }
    }
    true
}


// AI-FUNC-SUMMARY: The smallest vertex id of a tet; returns u32; side effects: none.
fn tet_min(t: [u32; 4]) -> u32 {
    t.iter().copied().min().unwrap_or(t[0])
}

// AI-FUNC-SUMMARY: The four faces of a tet, each wound outward; returns them; side effects: none.
fn tet_faces(t: [u32; 4]) -> [[u32; 3]; 4] {
    [
        [t[1], t[2], t[3]],
        [t[0], t[3], t[2]],
        [t[0], t[1], t[3]],
        [t[0], t[2], t[1]],
    ]
}

// AI-FUNC-SUMMARY: Whether two tets share three vertices; returns bool; side effects: none.
fn share_a_face(a: [u32; 4], b: [u32; 4]) -> bool {
    a.iter().filter(|id| b.contains(id)).count() == 3
}

// AI-FUNC-SUMMARY:
// Purpose: The surface fragment inside one lattice cell — the last of §7.2's three stated inputs
//   that the pipeline has never produced.
// Inputs: the cell's four corners, the candidate triangles, and a tolerance.
// Returns: those candidates whose intersection with the tet has positive area, in the order given.
// Side effects: None.
// Notes: **Measure-zero contact is not fragment, and excluding it is geometry rather than tuning.**
//   A triangle that meets the tet only along an edge or at a corner has no material inside it, and
//   `planes_from_fragment` would still hand back its supporting plane — which cuts the whole cell,
//   because a supporting plane is infinite while the triangle is not. One tangent triangle can
//   therefore double the piece count for nothing. The fragment is the part of the surface *in* the
//   cell, so a contact of zero area is not part of it.
//
//   The originals come back rather than the clipped polygons: the only consumer is
//   `planes_from_fragment`, a clipped piece has the same supporting plane as the triangle it came
//   from, and a sliver of a clipped piece has a numerically worse normal than the whole triangle
//   does. Input order is preserved and the caller's input order is fixed, which is what R-P2 needs.
pub fn fragment_in_cell(tet: [Vec3; 4], tris: &[[Vec3; 3]], tol: f64) -> Vec<[Vec3; 3]> {
    let Some(halfspaces) = tet_halfspaces(tet) else {
        return Vec::new();
    };
    tris.iter()
        .filter(|triangle| clip_to_halfspaces(&triangle[..], &halfspaces, tol).is_some())
        .copied()
        .collect()
}

// AI-FUNC-SUMMARY:
// Purpose: Merge each component's coplanar neighbouring triangles into convex polygons, so the
//   cut sees a flat face as one facet instead of the input file's arbitrary triangulation of it.
// Inputs: per component, its triangles (the same slice order as `components`), and the planarity
//   tolerance (a length: every vertex within it of the seed triangle's plane).
// Returns: per component, its polygons - convex, wound like the seed triangle, every original
//   vertex on their boundary kept (it is shared with a neighbour).
// Side effects: None.
//   `barriers`: edges never merged across - the arrangement's locked curves (a8_r: a curve where
//   two struts' coplanar faces meet, merged across, left two of its nodes with no strut material).
// Notes: **The diagonal of a rectangle in an STL file is not geometry** (owner, 2026-10-18): a
//   plate face stored as two triangles has its diagonal carried into the mesh as a constraint edge,
//   which every cell along it must recover, and the mesh shows it as a seam of small elements.
//   Merging stops at three kinds of edge, each of which IS geometry: an edge another component
//   also uses (an intersection curve or a contact rim, where that component's facets end), an edge
//   carried by more than two triangles, and an edge across which the union would stop being
//   convex - so a facet stays something clipping to half-spaces keeps convex. Deterministic: seeds
//   in triangle order, neighbours absorbed in polygon-edge order.
pub fn merge_coplanar_convex(components: &[&[[Vec3; 3]]], tol: f64, barriers: &[[Vec3; 2]]) -> Vec<Vec<Vec<Vec3>>> {
    type Key = (u64, u64, u64);
    let key = |v: Vec3| -> Key { (v.x.to_bits(), v.y.to_bits(), v.z.to_bits()) };
    let edge_key = |a: Vec3, b: Vec3| {
        let (ka, kb) = (key(a), key(b));
        if ka <= kb { (ka, kb) } else { (kb, ka) }
    };
    let barrier: std::collections::HashSet<(Key, Key)> = barriers.iter().map(|e| edge_key(e[0], e[1])).collect();
    let mut owners: std::collections::HashMap<(Key, Key), Vec<usize>> = std::collections::HashMap::new();
    for (c, tris) in components.iter().enumerate() {
        for t in tris.iter() {
            for k in 0..3 {
                let list = owners.entry(edge_key(t[k], t[(k + 1) % 3])).or_default();
                if !list.contains(&c) {
                    list.push(c);
                }
            }
        }
    }
    components
        .iter()
        .enumerate()
        .map(|(c, tris)| {
            let mut by_edge: std::collections::HashMap<(Key, Key), Vec<usize>> =
                std::collections::HashMap::new();
            for (i, t) in tris.iter().enumerate() {
                for k in 0..3 {
                    by_edge.entry(edge_key(t[k], t[(k + 1) % 3])).or_default().push(i);
                }
            }
            let mut used = vec![false; tris.len()];
            let mut out: Vec<Vec<Vec3>> = Vec::new();
            for seed in 0..tris.len() {
                if used[seed] {
                    continue;
                }
                used[seed] = true;
                let t = tris[seed];
                let raw = t[1].sub(t[0]).cross(t[2].sub(t[0]));
                let length = raw.dot(raw).sqrt();
                let mut polygon: Vec<Vec3> = t.to_vec();
                // A sliver - height within the tolerance - stays its own facet, as it was before
                // merging: clipping drops it for having no area, while merged into a polygon its
                // near-coincident vertices (1e-9 apart on rotated float32 input) would ride along
                // and fold the facet (a8_r: a strut corner lost its material, `[V9]` FAIL).
                let sliver = |t: &[Vec3; 3]| {
                    let n = t[1].sub(t[0]).cross(t[2].sub(t[0]));
                    let longest = (0..3)
                        .map(|k| t[(k + 1) % 3].sub(t[k]).dot(t[(k + 1) % 3].sub(t[k])))
                        .fold(0.0f64, f64::max)
                        .sqrt();
                    n.dot(n).sqrt() <= tol * longest
                };
                if length <= 0.0 || sliver(&t) {
                    out.push(polygon);
                    continue;
                }
                let normal = raw.scale(1.0 / length);
                let turn = |a: Vec3, b: Vec3, c: Vec3| normal.dot(b.sub(a).cross(c.sub(b)));
                let mut grown = true;
                while grown {
                    grown = false;
                    let m = polygon.len();
                    for k in 0..m {
                        let (a, b) = (polygon[k], polygon[(k + 1) % m]);
                        let ek = edge_key(a, b);
                        if barrier.contains(&ek) || owners.get(&ek).is_some_and(|o| o.len() > 1) {
                            continue;
                        }
                        let Some(sharing) = by_edge.get(&ek) else { continue };
                        if sharing.len() != 2 {
                            continue;
                        }
                        let Some(&j) = sharing.iter().find(|j| !used[**j]) else { continue };
                        let tj = tris[j];
                        if sliver(&tj) {
                            continue;
                        }
                        let Some(w) = tj.iter().copied().find(|v| key(*v) != key(a) && key(*v) != key(b)) else {
                            continue;
                        };
                        let nj = tj[1].sub(tj[0]).cross(tj[2].sub(tj[0]));
                        let lj = nj.dot(nj).sqrt();
                        if lj <= 0.0 || nj.dot(normal) / lj < 0.9999 || normal.dot(w.sub(t[0])).abs() > tol {
                            continue;
                        }
                        if polygon.iter().any(|v| key(*v) == key(w)) {
                            continue;
                        }
                        let prev = polygon[(k + m - 1) % m];
                        let next = polygon[(k + 2) % m];
                        let scale2 = (b.sub(a)).dot(b.sub(a));
                        // Strictly convex: a vertex left straight between its neighbours is a
                        // degenerate corner the facet's triangulation coned into a zero-area
                        // triangle (a12 cell 81481), so a merge that would make one is not taken.
                        let slack = 1.0e-9 * scale2;
                        if turn(prev, a, w) <= slack || turn(a, w, b) <= slack || turn(w, b, next) <= slack {
                            continue;
                        }
                        polygon.insert(k + 1, w);
                        used[j] = true;
                        grown = true;
                        break;
                    }
                }
                out.push(polygon);
            }
            let _ = c;
            out
        })
        .collect()
}

// AI-FUNC-SUMMARY:
// Purpose: The surface fragment inside one cell as BOUNDED facets — the clipped polygons
//   themselves, which is what `SPEC_meshgen_geometry.md` §7.2 means by "clipped surface fragments"
//   and what a constrained tetrahedralisation takes as its constraints.
// Inputs: the cell's four corners, the candidate triangles, and a tolerance.
// Returns: one convex polygon per triangle that meets the cell, in the order given.
// Side effects: None.
// Notes: **This is what makes the over-cut impossible rather than merely smaller** (PLAN §6.26). A
//   supporting plane is infinite, so cutting by one crosses the cell's edges where no surface is;
//   a clipped facet stops where the surface stops, so a strut whose face ends inside the cell
//   constrains only the part of the cell it actually passes through.
//
//   **Every vertex on the cell's boundary is shared with the neighbour by construction.** A facet
//   vertex is either a vertex of the original triangle - the same point in both cells, since both
//   read the same arranged surface - or the crossing of one of its edges with a face plane, which
//   is a function of that edge and that plane and of nothing cell-local. This is the property the
//   plane-driven route could not have: there the cut point depended on the cell's own plane SET,
//   which the neighbour does not share. Clipping a triangle by four half-spaces always yields a
//   convex polygon, so the facet needs no triangulation to be well defined.
pub fn fragment_facets_in_cell<P: AsRef<[Vec3]>>(
    tet: [Vec3; 4],
    tris: &[P],
    tol: f64,
) -> Vec<Vec<Vec3>> {
    let Some(halfspaces) = tet_halfspaces(tet) else {
        return Vec::new();
    };
    tris.iter()
        .filter_map(|polygon| clip_to_halfspaces(polygon.as_ref(), &halfspaces, tol))
        .collect()
}

// AI-FUNC-SUMMARY:
// Purpose: A tet's four faces as inward half-spaces.
// Inputs: the four corners.
// Returns: `(inward unit normal, offset)` per face, or None when the tet is degenerate.
// Side effects: None.
// Notes: Built from the cell's own corners, so a degenerate or inverted tet keeps nothing rather
//   than keeping everything - the failure that turns a clip into a no-op nobody notices.
pub fn tet_halfspaces_of(tet: [Vec3; 4]) -> Option<Vec<(Vec3, f64)>> {
    tet_halfspaces(tet)
}

fn tet_halfspaces(tet: [Vec3; 4]) -> Option<Vec<(Vec3, f64)>> {
    let mut out: Vec<(Vec3, f64)> = Vec::with_capacity(4);
    for skip in 0..4 {
        let face: Vec<Vec3> = (0..4).filter(|s| *s != skip).map(|s| tet[s]).collect();
        let normal = face[1].sub(face[0]).cross(face[2].sub(face[0]));
        let length = normal.dot(normal).sqrt();
        if length <= 0.0 {
            return None;
        }
        let normal = normal.scale(1.0 / length);
        // Point it at the corner that is not on this face, so "inside" is positive.
        let inward = if normal.dot(tet[skip].sub(face[0])) < 0.0 {
            normal.scale(-1.0)
        } else {
            normal
        };
        out.push((inward, inward.dot(face[0])));
    }
    Some(out)
}

// AI-FUNC-SUMMARY:
// Purpose: Clip one triangle to a set of half-spaces, keeping it only if what survives has area.
// Inputs: the triangle, the half-spaces, and a length tolerance.
// Returns: the clipped convex polygon, or None when the intersection has no area.
// Side effects: None.
// Notes: **Measure-zero contact is not fragment.** A triangle meeting the cell at a corner or along
//   an edge has no material inside it, and admitting it would hand the caller a degenerate facet -
//   and, on the plane-driven path, an infinite supporting plane that cuts the whole cell for
//   nothing. `tol` is a length, so it is squared to compare against an area.
fn clip_to_halfspaces(
    triangle: &[Vec3],
    halfspaces: &[(Vec3, f64)],
    tol: f64,
) -> Option<Vec<Vec3>> {
    // Every vertex strictly outside one half-space: that plane keeps nothing. Exactly the loop's
    // own answer, reached without allocating - most of a surface is far from any one cell.
    if halfspaces
        .iter()
        .any(|(normal, offset)| triangle.iter().all(|v| normal.dot(*v) - offset < 0.0))
    {
        return None;
    }
    let mut polygon: Vec<Vec3> = triangle.to_vec();
    for (normal, offset) in halfspaces {
        if polygon.is_empty() {
            return None;
        }
        let mut next: Vec<Vec3> = Vec::with_capacity(polygon.len() + 1);
        for slot in 0..polygon.len() {
            let (a, b) = (polygon[slot], polygon[(slot + 1) % polygon.len()]);
            let (da, db) = (normal.dot(a) - offset, normal.dot(b) - offset);
            if da >= 0.0 {
                next.push(a);
            }
            // A crossing, and only a strict one: an endpoint exactly on the plane is already
            // carried by the branch above and adding it twice makes a duplicate vertex.
            if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
                let t = da / (da - db);
                next.push(a.add(b.sub(a).scale(t)));
            }
        }
        polygon = next;
    }
    if polygon.len() < 3 {
        return None;
    }
    let mut area2 = Vec3::new(0.0, 0.0, 0.0);
    for slot in 1..polygon.len() - 1 {
        area2 = area2.add(polygon[slot].sub(polygon[0]).cross(polygon[slot + 1].sub(polygon[0])));
    }
    (area2.dot(area2).sqrt() * 0.5 > tol * tol).then_some(polygon)
}

// AI-FUNC-SUMMARY:
// Purpose: The surface's trace on one lattice face — where a fragment meets the face, as segments.
// Inputs: the face's three corners, the surface triangles to test, and a tolerance.
// Returns: the intersection segments, clipped to the face, in a canonical order.
// Side effects: None.
// Notes: **This is the piece that makes a fragment-driven cut conforming, and it works because of
//   what it does NOT depend on.** The trace on a face is a function of the face and the surface
//   alone — not of which cell you look at it from, not of how either cell clipped its own fragment,
//   not of the traversal. So the two cells sharing a face derive the same trace, intern the same
//   nodes for it, and their cuts meet. That is invariant J1's requirement, and four separate
//   attempts this session failed by computing the equivalent quantity per *cell* instead
//   (PLAN §6.23): the trace has to come from the face.
//
//   Each surface triangle contributes at most one segment: the chord where it crosses the face's
//   plane, clipped to the face's own triangle. A triangle lying *in* the plane contributes nothing
//   — its trace is an area, not a curve, and the coincident-surface case is §6's, not this one.
//   Endpoints are ordered within each segment and the segments among themselves, so the result is a
//   function of the geometry rather than of the order the caller supplies triangles in.
pub fn trace_on_face<P: AsRef<[Vec3]>>(face: [Vec3; 3], tris: &[P], tol: f64) -> Vec<[Vec3; 2]> {
    let normal = face[1].sub(face[0]).cross(face[2].sub(face[0]));
    let area2 = normal.dot(normal);
    if area2 <= 0.0 {
        return Vec::new();
    }
    let scale = area2.sqrt();
    // Inward half-planes of the face, for clipping a chord to it.
    let inside_face = |p: Vec3| -> bool {
        let edge = |u: Vec3, v: Vec3| normal.dot(v.sub(u).cross(p.sub(u))) >= -tol * scale;
        edge(face[0], face[1]) && edge(face[1], face[2]) && edge(face[2], face[0])
    };
    let mut out: Vec<[Vec3; 2]> = Vec::new();
    for polygon in tris {
        let triangle = polygon.as_ref();
        let n = triangle.len();
        // Wholly on one side, or lying in the plane: no chord. Decided before anything is
        // allocated - this runs for every polygon of the surface on every face.
        let (mut above, mut below, mut flat) = (true, true, true);
        for v in triangle {
            let x = normal.dot(v.sub(face[0])) / scale;
            above &= x > tol;
            below &= x < -tol;
            flat &= x.abs() <= tol;
        }
        if above || below || flat {
            continue;
        }
        let d: SmallVec<[f64; 8]> = triangle.iter().map(|v| normal.dot(v.sub(face[0])) / scale).collect();
        let mut hits: Vec<Vec3> = Vec::new();
        for k in 0..n {
            let (a, b) = (k, (k + 1) % n);
            if d[a].abs() <= tol {
                hits.push(triangle[a]);
            } else if (d[a] > tol && d[b] < -tol) || (d[a] < -tol && d[b] > tol) {
                let t = d[a] / (d[a] - d[b]);
                hits.push(triangle[a].add(triangle[b].sub(triangle[a]).scale(t)));
            }
        }
        if hits.len() < 2 {
            continue;
        }
        // A convex polygon meets the plane in one segment; with more than two hits (vertices lying
        // on the plane) its ends are the farthest pair, found in a fixed order.
        let (mut p, mut q) = (hits[0], hits[1]);
        let mut best = q.sub(p).dot(q.sub(p));
        for i in 0..hits.len() {
            for j in (i + 1)..hits.len() {
                let gap = hits[j].sub(hits[i]).dot(hits[j].sub(hits[i]));
                if gap > best {
                    best = gap;
                    p = hits[i];
                    q = hits[j];
                }
            }
        }
        // Clip the chord to the face by walking its parameter against the three edges.
        let along = q.sub(p);
        if along.dot(along) <= 0.0 {
            continue;
        }
        let (mut lo, mut hi) = (0.0f64, 1.0f64);
        for k in 0..3 {
            let (u, v) = (face[k], face[(k + 1) % 3]);
            let inward = normal.cross(v.sub(u));
            let denom = inward.dot(along);
            let value = inward.dot(p.sub(u));
            if denom.abs() <= f64::MIN_POSITIVE {
                if value < -tol * scale * scale {
                    lo = 1.0;
                    hi = 0.0;
                }
                continue;
            }
            let t = -value / denom;
            if denom > 0.0 {
                lo = lo.max(t);
            } else {
                hi = hi.min(t);
            }
        }
        if lo >= hi {
            continue;
        }
        let (a, b) = (p.add(along.scale(lo)), p.add(along.scale(hi)));
        if !inside_face(a.add(b.sub(a).scale(0.5))) {
            continue;
        }
        // Canonical endpoint order, so the segment is a function of the geometry.
        let key = |v: Vec3| (v.x.to_bits(), v.y.to_bits(), v.z.to_bits());
        out.push(if key(a) <= key(b) { [a, b] } else { [b, a] });
    }
    out.sort_by(|l, r| {
        let key = |v: Vec3| (v.x.to_bits(), v.y.to_bits(), v.z.to_bits());
        (key(l[0]), key(l[1])).cmp(&(key(r[0]), key(r[1])))
    });
    out.dedup_by(|l, r| {
        let key = |v: Vec3| (v.x.to_bits(), v.y.to_bits(), v.z.to_bits());
        key(l[0]) == key(r[0]) && key(l[1]) == key(r[1])
    });
    out
}

// AI-FUNC-SUMMARY:
// Purpose: Triangulate a planar polygon with one interior hole — a lattice face whose surface trace
//   is a closed loop strictly inside it.
// Inputs: the outer ring and the hole ring, both in the same plane, each in order.
// Returns: triangles as indices into `outer` followed by `hole`, or None if the rings are degenerate
//   or the ear clip cannot finish.
// Side effects: None.
// Notes: This is the face-side half of the sub-cell cut. A body that crosses no edge of a cell
//   leaves a **closed loop strictly inside** each face it passes through (PLAN §6.17 measured that
//   shape on every one of a8's and a6a's sub-cell cells), so the face has to carry that loop as
//   edges before any cell-level cut can follow it. 3,711 of a8's faces are in this state against
//   250,258 whose trace reaches the boundary and which §5.2 already expresses.
//
//   Bridge, then ear clip. The bridge joins the outer vertex and hole vertex that are closest,
//   turning the annulus into one simple polygon; ear clipping then finishes it. Ear clipping was
//   rejected for *caps* and correctly so — a cap is a piece of a curved surface and an ear test in
//   a fitted plane cuts ears that are not ears in space — but a lattice face **is** planar, so the
//   objection does not carry over. The hole is emitted with reversed orientation so the bridged
//   polygon is simple.
pub fn triangulate_with_hole(outer: &[Vec3], hole: &[Vec3]) -> Option<Vec<[u32; 3]>> {
    if outer.len() < 3 || hole.len() < 3 {
        return None;
    }
    // Work in the outer ring's plane, in 2D.
    let origin = outer[0];
    let normal = {
        let mut n = Vec3::new(0.0, 0.0, 0.0);
        for k in 0..outer.len() {
            let (a, b) = (outer[k], outer[(k + 1) % outer.len()]);
            n = n.add(a.sub(origin).cross(b.sub(origin)));
        }
        let len = n.dot(n).sqrt();
        if len <= 0.0 {
            return None;
        }
        n.scale(1.0 / len)
    };
    let axis_u = {
        let seed = if normal.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let u = seed.sub(normal.scale(seed.dot(normal)));
        let len = u.dot(u).sqrt();
        if len <= 0.0 {
            return None;
        }
        u.scale(1.0 / len)
    };
    let axis_v = normal.cross(axis_u);
    let flat = |p: Vec3| -> (f64, f64) {
        let r = p.sub(origin);
        (r.dot(axis_u), r.dot(axis_v))
    };
    let area = |ring: &[Vec3]| -> f64 {
        let mut sum = 0.0;
        for k in 0..ring.len() {
            let (a, b) = (flat(ring[k]), flat(ring[(k + 1) % ring.len()]));
            sum += a.0 * b.1 - b.0 * a.1;
        }
        sum * 0.5
    };
    // Outer counter-clockwise, hole clockwise: that is what makes the bridged polygon simple.
    let mut outer_ids: Vec<u32> = (0..outer.len() as u32).collect();
    if area(outer) < 0.0 {
        outer_ids.reverse();
    }
    let mut hole_ids: Vec<u32> = (0..hole.len() as u32).map(|k| k + outer.len() as u32).collect();
    if area(hole) > 0.0 {
        hole_ids.reverse();
    }
    let point = |id: u32| -> Vec3 {
        if (id as usize) < outer.len() {
            outer[id as usize]
        } else {
            hole[id as usize - outer.len()]
        }
    };
    // The bridge: the closest outer/hole pair, so the cut does not cross either ring.
    let mut best = (f64::INFINITY, 0usize, 0usize);
    for (i, o) in outer_ids.iter().enumerate() {
        for (j, h) in hole_ids.iter().enumerate() {
            let d = point(*o).sub(point(*h));
            let d2 = d.dot(d);
            if d2 < best.0 {
                best = (d2, i, j);
            }
        }
    }
    let (_, oi, hj) = best;
    let mut ring: Vec<u32> = Vec::with_capacity(outer_ids.len() + hole_ids.len() + 2);
    for k in 0..outer_ids.len() {
        ring.push(outer_ids[(oi + k) % outer_ids.len()]);
    }
    ring.push(outer_ids[oi]);
    for k in 0..hole_ids.len() {
        ring.push(hole_ids[(hj + k) % hole_ids.len()]);
    }
    ring.push(hole_ids[hj]);
    // Ear clipping on the bridged simple polygon.
    let cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| -> f64 {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    };
    let mut out: Vec<[u32; 3]> = Vec::new();
    let mut guard = ring.len() * ring.len() + 16;
    while ring.len() > 3 && guard > 0 {
        guard -= 1;
        let n = ring.len();
        let mut clipped = false;
        for k in 0..n {
            let (ia, ib, ic) = (ring[(k + n - 1) % n], ring[k], ring[(k + 1) % n]);
            let (a, b, c) = (flat(point(ia)), flat(point(ib)), flat(point(ic)));
            if cross(a, b, c) <= 0.0 {
                continue;
            }
            // No other vertex inside the candidate ear.
            let mut blocked = false;
            for other in ring.iter() {
                if *other == ia || *other == ib || *other == ic {
                    continue;
                }
                let p = flat(point(*other));
                if cross(a, b, p) >= 0.0 && cross(b, c, p) >= 0.0 && cross(c, a, p) >= 0.0 {
                    blocked = true;
                    break;
                }
            }
            if blocked {
                continue;
            }
            out.push([ia, ib, ic]);
            ring.remove(k);
            clipped = true;
            break;
        }
        if !clipped {
            return None;
        }
    }
    if ring.len() == 3 {
        out.push([ring[0], ring[1], ring[2]]);
    }
    (!out.is_empty()).then_some(out)
}

// AI-FUNC-SUMMARY:
// Purpose: Chain a face's trace segments into ordered closed loops.
// Inputs: the segments from `trace_on_face`, and the quantum that decides when two endpoints are
//   the same point.
// Returns: one ring per closed loop, each starting at its lowest-keyed point; None if any segment
//   fails to close into one.
// Side effects: None.
// Notes: `trace_on_face` returns one chord per surface triangle, in canonical order but otherwise
//   unrelated — `triangulate_with_hole` needs a ring. Endpoints are matched on the quantised key
//   rather than on exact equality because two adjacent surface triangles compute their shared
//   crossing from different arithmetic and agree only to within it; that is the same reason the
//   node arena quantises.
//
//   **Refusing to return an open chain is a correctness requirement, not tidiness.** A trace that
//   stays strictly inside a face is closed — it cannot reach the face's boundary, since reaching it
//   would mean crossing a lattice edge and the whole population is defined by not doing that
//   (PLAN §6.17). An open chain therefore means the trace is incomplete, and triangulating a hole
//   from it would put a spurious edge across the face. The caller must fall back, not patch it.
//
//   A face may carry several loops - two struts passing through one face - so this returns a Vec.
//   Each ring starts at its lowest-keyed point and runs in the direction of its lower-keyed
//   neighbour, so the ring is a function of the geometry and both cells derive it identically.
pub fn chain_trace(segments: &[[Vec3; 2]], quantum: f64) -> Option<Vec<Vec<Vec3>>> {
    if segments.is_empty() {
        return Some(Vec::new());
    }
    let q = quantum.max(f64::MIN_POSITIVE);
    let key = |p: Vec3| -> (i64, i64, i64) {
        (
            (p.x / q).round() as i64,
            (p.y / q).round() as i64,
            (p.z / q).round() as i64,
        )
    };
    let mut points: std::collections::BTreeMap<(i64, i64, i64), Vec3> =
        std::collections::BTreeMap::new();
    let mut links: std::collections::BTreeMap<(i64, i64, i64), Vec<(i64, i64, i64)>> =
        std::collections::BTreeMap::new();
    for segment in segments {
        let (a, b) = (key(segment[0]), key(segment[1]));
        if a == b {
            continue;
        }
        points.entry(a).or_insert(segment[0]);
        points.entry(b).or_insert(segment[1]);
        let ends = links.entry(a).or_default();
        if !ends.contains(&b) {
            ends.push(b);
        }
        let ends = links.entry(b).or_default();
        if !ends.contains(&a) {
            ends.push(a);
        }
    }
    if links.is_empty() {
        return Some(Vec::new());
    }
    // Every point on a closed loop has exactly two neighbours. Anything else is an open chain or a
    // junction, and neither can be triangulated as a hole.
    if links.values().any(|ends| ends.len() != 2) {
        return None;
    }
    let mut visited: std::collections::BTreeSet<(i64, i64, i64)> = std::collections::BTreeSet::new();
    let mut rings: Vec<Vec<Vec3>> = Vec::new();
    let starts: Vec<(i64, i64, i64)> = links.keys().copied().collect();
    for start in starts {
        if visited.contains(&start) {
            continue;
        }
        let mut ring: Vec<Vec3> = Vec::new();
        let mut current = start;
        // Of the two neighbours, take the lower-keyed one, so the direction is the geometry's.
        let mut previous: Option<(i64, i64, i64)> = None;
        loop {
            visited.insert(current);
            ring.push(points[&current]);
            let ends = &links[&current];
            let next = match previous {
                None => ends.iter().min().copied()?,
                Some(prev) => *ends.iter().find(|end| **end != prev)?,
            };
            if next == start {
                break;
            }
            if visited.contains(&next) {
                // Re-entered the loop somewhere other than its start: not a simple ring.
                return None;
            }
            previous = Some(current);
            current = next;
        }
        if ring.len() < 3 {
            return None;
        }
        rings.push(ring);
    }
    Some(rings)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// a12's lattice face (6675, 5888, 6698): one edge lies in the cube's top plane, so the trace
    /// runs ALONG it as a chain of 40 collinear points and constraint segments. The triangulation
    /// must keep that edge as a polyline through every point - no triangle of no area on the rim.
    #[test]
    fn a_rim_carrying_a_collinear_constraint_chain_has_no_flat_triangle() {
        let face = [Vec3::new(0.32547227745205964, 0.20342017340753726, 0.39056673294247163), Vec3::new(0.3356432861224365, 0.20342017340753726, 0.3808025646189098), Vec3::new(0.3356432861224365, 0.21359118207791414, 0.39056673294247163)];
        let points: Vec<Vec3> = vec![Vec3::new(0.32547227745205964, 0.20342017340753726, 0.39056673294247163), Vec3::new(0.3356432861224365, 0.20342017340753726, 0.3808025646189098), Vec3::new(0.3356432861224365, 0.21359118207791414, 0.39056673294247163), Vec3::new(0.3356432861224365, 0.20940886768921838, 0.3865517111293237), Vec3::new(0.3356432861224365, 0.2061140856297298, 0.38338872035221466), Vec3::new(0.33146097173374073, 0.20940886768921835, 0.39056673294247163), Vec3::new(0.3318490603920142, 0.20979695634749182, 0.39056673294247163), Vec3::new(0.3326147627603536, 0.21056265871583124, 0.39056673294247163), Vec3::new(0.33273880481132273, 0.21068670076680035, 0.39056673294247163), Vec3::new(0.3329573707545965, 0.21090526671007415, 0.39056673294247163), Vec3::new(0.33311853767297206, 0.2110664336284497, 0.39056673294247163), Vec3::new(0.3331955563218578, 0.21114345227733547, 0.39056673294247163), Vec3::new(0.33352386874558765, 0.21147176470106527, 0.39056673294247163), Vec3::new(0.3264775801788454, 0.20442547613432302, 0.39056673294247163), Vec3::new(0.32660713172833516, 0.20455502768381278, 0.39056673294247163), Vec3::new(0.3277137772365723, 0.20566167319204995, 0.39056673294247163), Vec3::new(0.3285741208007634, 0.20652201675624107, 0.39056673294247163), Vec3::new(0.3289228503387667, 0.20687074629424435, 0.39056673294247163), Vec3::new(0.3296253145094133, 0.2075732104648909, 0.39056673294247163), Vec3::new(0.3297904898628962, 0.20773838581837384, 0.39056673294247163), Vec3::new(0.3303231613434371, 0.20827105729891474, 0.39056673294247163), Vec3::new(0.33044033370295045, 0.20838822965842807, 0.39056673294247163), Vec3::new(0.33080638231875653, 0.20875427827423415, 0.39056673294247163), Vec3::new(0.3309280580646284, 0.20887595402010603, 0.39056673294247163), Vec3::new(0.33115050882081964, 0.2090984047762973, 0.39056673294247163), Vec3::new(0.3313107076963073, 0.20925860365178495, 0.39056673294247163), Vec3::new(0.33166352286535566, 0.2096114188208333, 0.39056673294247163), Vec3::new(0.3320164533779493, 0.20996434933342695, 0.39056673294247163), Vec3::new(0.3321305199515758, 0.21007841590705342, 0.39056673294247163), Vec3::new(0.332232097336899, 0.21017999329237666, 0.39056673294247163), Vec3::new(0.33233195887932493, 0.21027985483480255, 0.39056673294247163), Vec3::new(0.3324080797902212, 0.2103559757456988, 0.39056673294247163), Vec3::new(0.3325072049919095, 0.21045510094738712, 0.39056673294247163), Vec3::new(0.3328306918904657, 0.21077858784594333, 0.39056673294247163), Vec3::new(0.33335461029466323, 0.21130250625014085, 0.39056673294247163), Vec3::new(0.333622356732361, 0.21157025268783863, 0.39056673294247163), Vec3::new(0.3337179246081215, 0.21166582056359912, 0.39056673294247163), Vec3::new(0.33389866938465645, 0.21184656534013407, 0.39056673294247163), Vec3::new(0.33409298739694065, 0.2120408833524183, 0.39056673294247163), Vec3::new(0.33429551663417717, 0.2122434125896548, 0.39056673294247163), Vec3::new(0.33450171312232213, 0.21244960907779975, 0.39056673294247163), Vec3::new(0.334625931295893, 0.21257382725137067, 0.39056673294247163), Vec3::new(0.33472962305521, 0.2126775190106876, 0.39056673294247163), Vec3::new(0.33500797695753254, 0.21295587291301016, 0.39056673294247163), Vec3::new(0.33533470009153105, 0.21328259604700867, 0.39056673294247163)];
        let segments: Vec<[u32; 2]> = vec![[5, 3], [5, 6], [6, 7], [7, 8], [8, 9], [9, 10], [10, 11], [11, 12], [12, 2], [13, 14], [13, 4], [14, 15], [15, 16], [16, 17], [17, 18], [18, 19], [19, 20], [20, 21], [21, 22], [22, 23], [23, 24], [24, 25], [25, 5], [5, 26], [26, 6], [6, 27], [27, 28], [28, 29], [29, 30], [30, 31], [31, 32], [32, 7], [7, 8], [8, 33], [33, 9], [9, 10], [10, 11], [11, 34], [34, 12], [12, 35], [35, 36], [36, 37], [37, 38], [38, 39], [39, 40], [40, 41], [41, 42], [42, 43], [43, 44], [44, 2]];
        let keys: Vec<NodeKey> = points.iter().map(|p| node_key(*p, 1.0e-4 * 1.0e-6)).collect();
        let tris = constrained_face_triangulation(face, &points, &keys, &segments, 1.0e-4).expect("triangulates");
        for t in &tris {
            let [p, q, r] = t.map(|i| points[i as usize]);
            let n = q.sub(p).cross(r.sub(p));
            let long = [q.sub(p), r.sub(q), p.sub(r)].iter().map(|d| d.dot(*d)).fold(0.0f64, f64::max);
            assert!(n.dot(n).sqrt() > 1.0e-9 * long, "flat triangle {t:?}");
        }
        let area: f64 = tris
            .iter()
            .map(|t| {
                let [p, q, r] = t.map(|i| points[i as usize]);
                0.5 * q.sub(p).cross(r.sub(p)).dot(q.sub(p).cross(r.sub(p))).sqrt()
            })
            .sum();
        let whole = 0.5 * face[1].sub(face[0]).cross(face[2].sub(face[0])).dot(face[1].sub(face[0]).cross(face[2].sub(face[0]))).sqrt();
        assert!((area - whole).abs() <= 1.0e-12 * whole, "area {area} vs {whole}");
    }

    const QUANTUM: f64 = 1.0e-12;
    const TOL: f64 = 1.0e-12;


    /// Plan M-2.3: the advancing front fills a non-convex closed piece - an L prism, which no
    /// single apex sees whole - on its own vertices, with positive tets whose volumes sum to the
    /// piece's; it refuses, rather than fills wrongly, a twisted prism that needs an interior point
    /// and a soup that is not closed.
    #[test]
    fn an_advancing_front_fills_a_non_convex_piece_exactly() {
        // An L prism: footprint (0,0),(2,0),(2,1),(1,1),(1,2),(0,2), extruded to z = 1.
        let foot = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)];
        let mut points: Vec<Vec3> = Vec::new();
        for z in [0.0, 1.0] {
            for (x, y) in foot {
                points.push(Vec3::new(x, y, z));
            }
        }
        // Bottom and top, each the L in four triangles around its reflex corner 3.
        let mut soup: Vec<[u32; 3]> = Vec::new();
        for [a, b, c] in [[0u32, 3, 1], [1, 3, 2], [0, 5, 3], [3, 5, 4]] {
            soup.push([a, b, c]);
            soup.push([c + 6, b + 6, a + 6]);
        }
        // Side quads with diagonals running the same way round are a twisted (Schonhardt-type)
        // prism, which needs an interior point; alternating them makes it tetrahedralisable on its
        // own vertices (both checked against a reference constrained mesher).
        let mut twisted = soup.clone();
        for k in 0..6u32 {
            let (a, b) = (k, (k + 1) % 6);
            twisted.push([a, b, b + 6]);
            twisted.push([a, b + 6, a + 6]);
            if k % 2 == 1 {
                soup.push([a, b, a + 6]);
                soup.push([b, b + 6, a + 6]);
            } else {
                soup.push([a, b, b + 6]);
                soup.push([a, b + 6, a + 6]);
            }
        }
        assert!(
            fill_by_front(&twisted, &points, TOL, None, &mut FRONT_BUDGET.clone(), &mut None).is_none(),
            "a twisted prism has no tetrahedralisation on its own vertices"
        );
        let tets = fill_by_front(&soup, &points, TOL, None, &mut FRONT_BUDGET.clone(), &mut None).expect("the L fills");
        let volume: f64 = tets
            .iter()
            .map(|t| {
                let p = t.map(|i| points[i as usize]);
                let v = p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0])) / 6.0;
                assert!(v > 0.0, "tet {t:?} is not positive");
                v
            })
            .sum();
        assert!((volume - 3.0).abs() < 1.0e-12, "volume {volume}");
        let open: Vec<[u32; 3]> = soup[..soup.len() - 1].to_vec();
        assert!(fill_by_front(&open, &points, TOL, None, &mut FRONT_BUDGET.clone(), &mut None).is_none());
    }

    /// Plan LS-7: the walking, neighbour-flooding Bowyer-Watson returns exactly the list-scanning
    /// one's tets - on random clouds, and on the degenerate sets a lattice cell is made of: grid
    /// corners (cospherical by the dozen), points on a cell's faces and edges, and coplanar runs.
    #[test]
    fn the_walking_delaunay_equals_the_scanning_one() {
        let mut state: u64 = 0x9e3779b97f4a7c15;
        let mut next = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 11) as f64 / (1u64 << 53) as f64
        };
        let mut sets: Vec<Vec<Vec3>> = Vec::new();
        for n in [4usize, 5, 8, 13, 30, 60, 120] {
            for _ in 0..6 {
                sets.push((0..n).map(|_| Vec3::new(next(), next(), next())).collect());
            }
        }
        for m in [2usize, 3, 4] {
            let mut grid = Vec::new();
            for x in 0..m {
                for y in 0..m {
                    for z in 0..m {
                        grid.push(Vec3::new(x as f64, y as f64, z as f64));
                    }
                }
            }
            sets.push(grid);
        }
        for _ in 0..20 {
            let corners = [
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ];
            let mut set: Vec<Vec3> = corners.to_vec();
            for _ in 0..12 {
                let (u, v) = (next(), next());
                let (u, v) = if u + v > 1.0 { (1.0 - u, 1.0 - v) } else { (u, v) };
                let k = (next() * 4.0) as usize % 4;
                let [a, b, c] = [corners[k], corners[(k + 1) % 4], corners[(k + 2) % 4]];
                let on_face = a.add(b.sub(a).scale(u)).add(c.sub(a).scale(v));
                set.push(if next() < 0.3 { a.add(b.sub(a).scale(u)) } else { on_face });
            }
            for _ in 0..4 {
                set.push(Vec3::new(next() * 0.3, next() * 0.3, next() * 0.3));
            }
            sets.push(set);
        }
        let mut compared = 0usize;
        for points in &sets {
            let keys = keys_of(points);
            let fast = delaunay_tets(points, &keys);
            let slow = delaunay_tets_reference(points, &keys);
            assert_eq!(fast, slow, "differs on {} points", points.len());
            compared += usize::from(slow.is_some());
        }
        assert!(compared > sets.len() / 2, "only {compared} sets tetrahedralised");
    }

    // Helpers for the tetrahedralisation tests: keys at the module's usual quantum, and the volume
    // of a tet list read straight off the points.
    fn keys_of(points: &[Vec3]) -> Vec<NodeKey> {
        points.iter().map(|p| node_key(*p, QUANTUM)).collect()
    }

    fn tets_volume(tets: &[[u32; 4]], points: &[Vec3]) -> f64 {
        tets.iter()
            .map(|t| {
                let (a, b, c, d) = (
                    points[t[0] as usize],
                    points[t[1] as usize],
                    points[t[2] as usize],
                    points[t[3] as usize],
                );
                b.sub(a).cross(c.sub(a)).dot(d.sub(a)).abs() / 6.0
            })
            .sum()
    }

    // Nothing constrains the cell, so it is one region however many tets it happens to have.
    #[test]
    fn a_facet_bent_by_its_snap_still_owns_its_own_triangles() {
        // A quad whose fourth vertex the trace snap lifted by 1e-6 of its edge: `tol` alone
        // (1e-9) would reject both of its own triangles; the band must hold them, and must not
        // be wider than the bend itself plus `tol`.
        let lift = 1.0e-6;
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, lift),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let facet = [0u32, 1, 2, 3];
        let tol = 1.0e-9;
        let (normal, offset, band) = facet_plane(&facet, &points, tol).expect("has area");
        assert!(band > tol && band <= tol + lift, "band {band}");
        for triangle in [[0usize, 1, 2], [0, 2, 3], [0, 1, 3], [1, 2, 3]] {
            for at in triangle {
                assert!((normal.dot(points[at]) - offset).abs() <= band);
            }
        }
        assert!(facet_plane(&[0, 1, 1], &points, tol).is_none());
    }

    #[test]
    fn a_cell_with_no_constraint_is_one_region() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.2, 0.2, 0.2),
        ];
        let tets = delaunay_tets(&points, &keys_of(&points)).expect("tetrahedralisable");
        let regions = regions_by_constraint(&tets, &[], &points, 1.0e-9);
        assert!(regions.iter().all(|r| *r == 0), "one region, got {regions:?}");
    }

    // A facet that cuts right across the cell separates it into two, which is the ordinary case and
    // the one that produces a material boundary.
    #[test]
    fn a_facet_across_the_cell_gives_two_regions() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, 0.5),
            Vec3::new(0.5, 0.0, 0.5),
            Vec3::new(0.0, 0.5, 0.5),
        ];
        let tets = delaunay_tets(&points, &keys_of(&points)).expect("tetrahedralisable");
        let facet = vec![vec![4u32, 5, 6]];
        let regions = regions_by_constraint(&tets, &facet, &points, 1.0e-9);
        let distinct: std::collections::BTreeSet<u32> = regions.iter().copied().collect();
        assert_eq!(distinct.len(), 2, "the facet separates the cell, got {regions:?}");
        // And the split is the geometry's: everything above z = 0.5 on one side of it.
        for (at, tet) in tets.iter().enumerate() {
            let above = tet
                .iter()
                .all(|id| points[*id as usize].z >= 0.5 - 1.0e-12);
            if above {
                assert_ne!(
                    regions[at], regions[0],
                    "a tet above the facet must not share the region below it"
                );
            }
        }
    }

    // **The case the plane-driven route could not express at all.** A facet that ENDS inside the
    // cell does not separate it: material flows around the rim, so the flood fill goes with it and
    // the cell is one region with one label. An infinite plane always separates, which is why the
    // same geometry was a spurious material boundary there and a refusal here (PLAN §6.26).
    #[test]
    fn a_facet_that_ends_inside_the_cell_leaves_one_region() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.30, 0.05, 0.05),
            Vec3::new(0.05, 0.30, 0.05),
            Vec3::new(0.05, 0.05, 0.30),
        ];
        let tets = delaunay_tets(&points, &keys_of(&points)).expect("tetrahedralisable");
        let facet = vec![vec![4u32, 5, 6]];
        // The facet really is a face of this mesh - otherwise the test would pass vacuously.
        assert!(
            tets.iter().any(|t| tet_faces(*t).iter().any(|f| {
                let mut k = *f;
                k.sort_unstable();
                k == [4, 5, 6]
            })),
            "the facet must be present for this test to mean anything"
        );
        let regions = regions_by_constraint(&tets, &facet, &points, 1.0e-9);
        let distinct: std::collections::BTreeSet<u32> = regions.iter().copied().collect();
        assert_eq!(
            distinct.len(),
            1,
            "a facet with a free rim must not separate the cell, got {regions:?}"
        );
    }

    // A bare face is one triangle, and that is the case the cut takes 250,258 times on a8 - so it
    // must not gain a vertex, a diagonal, or an opinion.
    #[test]
    fn a_face_with_no_constraints_is_itself() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let points = face.to_vec();
        let tris = constrained_face_triangulation(face, &points, &keys_of(&points), &[], 0.0)
            .expect("a bare face triangulates");
        assert_eq!(tris.len(), 1);
    }

    // **The property the whole face side exists for.** A chord across the face must come back as an
    // EDGE of the triangulation - not merely covered by it - because that is what lets the cell's
    // constrained tetrahedralisation stop on the surface instead of straddling it.
    #[test]
    fn a_chord_across_the_face_comes_back_as_an_edge() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let mut points = face.to_vec();
        points.push(Vec3::new(0.5, 0.0, 0.0));
        points.push(Vec3::new(0.0, 0.5, 0.0));
        let tris = constrained_face_triangulation(
            face,
            &points,
            &keys_of(&points),
            &[[3, 4]],
            0.0,
        )
        .expect("a chord is recoverable");
        assert!(
            tris.iter().any(|t| {
                let mut on = t.iter().filter(|id| **id == 3 || **id == 4).count();
                on = on.min(2);
                on == 2
            }),
            "the chord (3, 4) must be an edge of some triangle"
        );
        // And the triangulation still covers the face exactly - no gap, no overlap.
        let area: f64 = tris
            .iter()
            .map(|t| {
                let (a, b, c) = (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
                let n = b.sub(a).cross(c.sub(a));
                n.dot(n).sqrt() * 0.5
            })
            .sum();
        assert!((area - 0.5).abs() < 1.0e-12, "the face's area is 0.5, got {area}");
    }

    // The interior loop, which `triangulate_with_hole` handled as a special case and this handles
    // as an ordinary one: a closed ring of constraint segments strictly inside the face. Every ring
    // edge must survive, and the face must still be covered exactly - the ring is a constraint, not
    // a hole to be removed.
    #[test]
    fn an_interior_loop_survives_as_edges_of_the_face() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 4.0, 0.0),
        ];
        let mut points = face.to_vec();
        for corner in [
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(2.0, 1.0, 0.0),
            Vec3::new(1.0, 2.0, 0.0),
        ] {
            points.push(corner);
        }
        let segments = [[3u32, 4], [4, 5], [5, 3]];
        let tris = constrained_face_triangulation(face, &points, &keys_of(&points), &segments, 0.0)
            .expect("an interior loop is recoverable");
        for segment in &segments {
            assert!(
                tris.iter().any(|t| {
                    tri_edges(*t)
                        .iter()
                        .any(|e| sorted_edge(*e) == sorted_edge(*segment))
                }),
                "loop edge {segment:?} must survive"
            );
        }
        let area: f64 = tris
            .iter()
            .map(|t| {
                let (a, b, c) = (points[t[0] as usize], points[t[1] as usize], points[t[2] as usize]);
                let n = b.sub(a).cross(c.sub(a));
                n.dot(n).sqrt() * 0.5
            })
            .sum();
        assert!((area - 8.0).abs() < 1.0e-12, "the face's area is 8, got {area}");
    }

    // **Invariant J1, as a test.** The two cells sharing a face pass their own point lists in their
    // own orders; the triangulation they get must be the same one, compared by COORDINATES since
    // the indices are what differ. Four earlier attempts in this project failed by computing the
    // equivalent quantity per cell (PLAN §6.23), and this is the property they were missing.
    #[test]
    fn both_cells_derive_the_same_face_triangulation() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(4.0, 0.0, 0.0),
            Vec3::new(0.0, 4.0, 0.0),
        ];
        let base = vec![
            face[0],
            face[1],
            face[2],
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
        ];
        let geometric = |tris: &[[u32; 3]], points: &[Vec3]| -> Vec<[NodeKey; 3]> {
            let mut out: Vec<[NodeKey; 3]> = tris
                .iter()
                .map(|t| {
                    let mut k = [
                        node_key(points[t[0] as usize], QUANTUM),
                        node_key(points[t[1] as usize], QUANTUM),
                        node_key(points[t[2] as usize], QUANTUM),
                    ];
                    k.sort_unstable();
                    k
                })
                .collect();
            out.sort_unstable();
            out
        };
        let reference = geometric(
            &constrained_face_triangulation(face, &base, &keys_of(&base), &[[3, 5], [5, 4]], 0.0)
                .expect("triangulable"),
            &base,
        );
        // The neighbour presents the same face with its points in a different order, and names the
        // same two segments by its own indices.
        for shift in 1..base.len() {
            let shuffled: Vec<Vec3> =
                (0..base.len()).map(|slot| base[(slot + shift) % base.len()]).collect();
            let find = |p: Vec3| {
                shuffled
                    .iter()
                    .position(|q| q.sub(p).dot(q.sub(p)) < 1.0e-24)
                    .expect("the same points") as u32
            };
            let segments = [[find(base[3]), find(base[5])], [find(base[5]), find(base[4])]];
            let tris =
                constrained_face_triangulation(face, &shuffled, &keys_of(&shuffled), &segments, 0.0)
                    .expect("triangulable");
            assert_eq!(
                geometric(&tris, &shuffled),
                reference,
                "the neighbour's ordering (shift {shift}) gave a different face"
            );
        }
    }

    // A point outside the face is refused rather than triangulated: the result fills the convex
    // hull of the points, and a point beyond the face would put area in it that the face does not
    // have - which the cell either side would then disagree about.
    #[test]
    fn a_point_outside_the_face_is_refused() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let mut points = face.to_vec();
        points.push(Vec3::new(1.0, 1.0, 0.0));
        assert_eq!(
            constrained_face_triangulation(face, &points, &keys_of(&points), &[], 0.0).err(),
            Some("a point lies outside the face")
        );
    }

    // **Two points at the same place on one edge become a zero-area triangle, and the caller's
    // obligation is to not present them.** Distinct keys mean distinct points by this function's
    // contract, so points a few times 1e-8 apart on a straight edge are legal input and get
    // triangulated - into a sliver whose three vertices are collinear. That sliver is the whole
    // of a6a's residual: it lies on the EDGE, so both faces sharing the edge emit the same one,
    // the cell's boundary lists a triangle twice, and the fan cones it into two tets carrying one
    // face - 18 faces carried by four tets, plus the holes beside them (PLAN §6.35). The cure is
    // upstream, where a trace point coincident with an existing node is interned AS that node;
    // this pins why that is required rather than merely tidy.
    #[test]
    fn coincident_points_on_an_edge_triangulate_to_a_sliver() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let mut points = face.to_vec();
        // Three all-but-identical points partway along the edge from (0,0) to (1,0).
        points.push(Vec3::new(0.5, 0.0, 0.0));
        points.push(Vec3::new(0.5 + 3.0e-8, 0.0, 0.0));
        points.push(Vec3::new(0.5 + 5.0e-8, 3.0e-9, 0.0));
        let tris = constrained_face_triangulation(face, &points, &keys_of(&points), &[], 0.0)
            .expect("near-coincident points are legal input and are triangulated");
        let area = |t: &[u32; 3]| -> f64 {
            let (a, b, c) = (
                points[t[0] as usize],
                points[t[1] as usize],
                points[t[2] as usize],
            );
            b.sub(a).cross(c.sub(a)).dot(Vec3::new(0.0, 0.0, 1.0)).abs() / 2.0
        };
        let slivers = tris.iter().filter(|t| area(t) < 1.0e-12).count();
        assert!(
            slivers > 0,
            "the coincident points must produce a degenerate triangle - if this ever stops being \
             true the upstream snap is no longer load-bearing and this test should say so"
        );
        // And it is a sliver ON THE EDGE, which is what makes it appear in both owners' boundaries.
        assert!(
            tris.iter().any(|t| {
                area(t) < 1.0e-12
                    && t.iter().all(|id| points[*id as usize].y.abs() <= 1.0e-8)
            }),
            "the degenerate triangle lies along the face edge, so both faces sharing it emit it"
        );
    }

    // **A triangulation must cover its face.** Taken verbatim from a3, where 220 of 24,021
    // augmented faces came back covering less than the face they were given - here a pentagon
    // instead of the triangle, missing a sliver strip worth 1.7e-5 of the area along one edge.
    // Points 3, 4 and 5 all lie strictly inside the face (barycentric 1.7e-5, 5.6e-6 and 8.7e-16
    // against the edge they crowd), so the convex hull of the input IS the face and there is no
    // question of what the answer should be.
    //
    // The consequence is not a small area error. A face that covers less than itself hands both of
    // its owners a boundary whose edges do not pair, the fan cones the hole, and a3 read 1,258
    // boundary leaks - every one of them charged to the fanned arm (PLAN §6.39).
    #[test]
    fn a_face_crowded_along_one_edge_is_still_covered() {
        let points = vec![
            Vec3::new(0.279654036638725, 0.18042195912175807, 0.18042195912175807),
            Vec3::new(0.2886751345948129, 0.18944305707784598, 0.18042195912175807),
            Vec3::new(0.2886762250124125, 0.18944305707784598, 0.18944305707784598),
            Vec3::new(0.2886756228037549, 0.18944290329192393, 0.1857332257025385),
            Vec3::new(0.288675909965015, 0.18944300690253296, 0.1872517525529728),
            Vec3::new(0.2886757765896766, 0.18944305707784598, 0.1857332256994687),
        ];
        let face = [points[0], points[1], points[2]];
        let segments = [[3u32, 5], [3, 4], [4, 2]];
        let tris = constrained_face_triangulation(face, &points, &keys_of(&points), &segments, 0.0)
            .expect("the face triangulates");
        let area = |a: Vec3, b: Vec3, c: Vec3| {
            let n = b.sub(a).cross(c.sub(a));
            n.dot(n).sqrt() / 2.0
        };
        let whole = area(face[0], face[1], face[2]);
        let covered: f64 = tris
            .iter()
            .map(|t| {
                area(
                    points[t[0] as usize],
                    points[t[1] as usize],
                    points[t[2] as usize],
                )
            })
            .sum();
        assert!(
            (covered - whole).abs() <= whole * 1.0e-12,
            "the triangles must cover the face: {covered:e} of {whole:e}, short by {:.3e} of it",
            (whole - covered) / whole
        );
        // And covering it is not enough - it has to be a triangulation. Every edge is shared by two
        // triangles unless it is on the face's rim, where it is shared by one. A face that fails
        // this hands both its owners a boundary whose edges do not pair.
        let mut edges: BTreeMap<[u32; 2], usize> = BTreeMap::new();
        for t in &tris {
            for slot in 0..3 {
                let (x, y) = (t[slot], t[(slot + 1) % 3]);
                *edges.entry(if x <= y { [x, y] } else { [y, x] }).or_insert(0) += 1;
            }
        }
        for (edge, count) in &edges {
            let on_rim = (0..3).any(|slot| {
                let (p, q) = (face[slot], face[(slot + 1) % 3]);
                let along = q.sub(p);
                let len2 = along.dot(along);
                edge.iter().all(|node| {
                    let rel = points[*node as usize].sub(p);
                    let t = rel.dot(along) / len2;
                    let off = rel.sub(along.scale(t));
                    off.dot(off) <= 1.0e-18 * len2 && (-1.0e-9..=1.0 + 1.0e-9).contains(&t)
                })
            });
            assert_eq!(
                *count,
                usize::from(!on_rim) + 1,
                "edge {edge:?} (on_rim={on_rim}) is carried {count} time(s) in {tris:?}"
            );
        }
    }

    // The simplest cell there is: a tet with nothing crossing it. One element, and its four faces
    // are exactly the frozen boundary.
    #[test]
    fn a_cell_with_no_constraints_is_one_tet() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let boundary = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
        let tets = constrained_tets(&points, &keys_of(&points), &boundary, &[], 1.0e-9)
            .expect("a tet with no constraints is one tet");
        assert_eq!(tets.len(), 1);
    }

    // **The J1 check, which is the one that makes a cell's mesh usable by its neighbour.** The
    // frozen boundary here splits the base across its diagonal one way; a tetrahedralisation whose
    // own outer faces split it the other way covers the same region and is still a crack, because
    // the neighbour holds the first triangulation.
    //
    // Both diagonals are now ACCEPTED, and that is the point: the Delaunay will choose one of them
    // and boundary recovery flips it to whichever was asked for. The test therefore checks the
    // thing that matters - that the tetrahedralisation handed back really does carry the boundary
    // it was given - rather than that one of the two is refused.
    #[test]
    fn either_diagonal_of_a_frozen_base_is_recovered() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.5, 0.5, 1.0),
        ];
        // A pyramid, with its square base deliberately split along the WRONG diagonal for whatever
        // the Delaunay will choose - one of the two must disagree, and the test asserts the refusal
        // names the boundary either way by trying both.
        let one = [[0, 2, 1], [0, 3, 2], [0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
        let other = [[0, 3, 1], [1, 3, 2], [0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]];
        let keys = keys_of(&points);
        let first = constrained_tets(&points, &keys, &one, &[], 1.0e-9);
        let second = constrained_tets(&points, &keys, &other, &[], 1.0e-9);
        for (asked, got) in [(&one[..], &first), (&other[..], &second)] {
            let tets = got.as_ref().expect("both diagonals must be recovered");
            let mut carried: BTreeMap<[u32; 3], usize> = BTreeMap::new();
            for tet in tets {
                for face in tet_faces(*tet) {
                    let mut key = face;
                    key.sort_unstable();
                    *carried.entry(key).or_insert(0) += 1;
                }
            }
            let hull: std::collections::BTreeSet<[u32; 3]> = carried
                .iter()
                .filter(|(_, n)| **n == 1)
                .map(|(face, _)| *face)
                .collect();
            let want: std::collections::BTreeSet<[u32; 3]> = asked
                .iter()
                .map(|t| {
                    let mut k = *t;
                    k.sort_unstable();
                    k
                })
                .collect();
            assert_eq!(hull, want, "the mesh must carry the boundary it was given");
        }
    }

    // A facet the Delaunay already respects is accepted — and this is the case the whole approach
    // is betting on. A small triangle strictly inside a tet comes out as a face of the
    // tetrahedralisation without any recovery at all, which is why the verifying half is worth
    // landing before the recovering half is built.
    #[test]
    fn a_facet_the_delaunay_already_respects_is_accepted() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.30, 0.05, 0.05),
            Vec3::new(0.05, 0.30, 0.05),
            Vec3::new(0.05, 0.05, 0.30),
        ];
        let boundary = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
        let facet = vec![vec![4u32, 5, 6]];
        let tets = constrained_tets(&points, &keys_of(&points), &boundary, &facet, 1.0e-9)
            .expect("this facet is already a face of the Delaunay");
        // And it really is a face, not merely tolerated: some tet carries exactly those three.
        assert!(
            tets.iter().any(|t| {
                tet_faces(*t).iter().any(|f| {
                    let mut k = *f;
                    k.sort_unstable();
                    k == [4, 5, 6]
                })
            }),
            "the facet must appear as a face"
        );
    }

    // A facet the mesh CUTS THROUGH is RECOVERED. Two points straddling the facet's centre and
    // close enough to be joined by an edge put that edge across it, so no set of faces covers the
    // facet as the Delaunay leaves it - and interior recovery removes the crossing edge and makes
    // the facet a union of faces. Until that recovery existed this case was refused by name, and
    // the refusal is what this test used to assert; the case is now the one the second half of
    // facet recovery is for, so the test asserts the cure rather than the symptom.
    #[test]
    fn a_facet_an_edge_crosses_is_recovered() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.50, 0.05, 0.05),
            Vec3::new(0.05, 0.50, 0.05),
            Vec3::new(0.05, 0.05, 0.50),
            Vec3::new(0.19, 0.19, 0.19),
            Vec3::new(0.21, 0.21, 0.21),
        ];
        let boundary = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
        let facet = vec![vec![4u32, 5, 6]];
        let tets = constrained_tets(&points, &keys_of(&points), &boundary, &facet, 1.0e-9)
            .expect("interior recovery must remove the edge that crosses the facet");
        assert!(
            facet_crossing_edges(&tets, &points, &facet[0]).is_empty(),
            "nothing may cross the facet once it is recovered"
        );
        // The crossing edge itself is gone, which is the operation that did it.
        assert!(
            !tets.iter().any(|t| t.contains(&7) && t.contains(&8)),
            "the edge across the facet must have been removed"
        );
    }

    #[test]
    fn four_points_tetrahedralise_to_one_tet() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let tets = delaunay_tets(&points, &keys_of(&points)).expect("a tet is tetrahedralisable");
        assert_eq!(tets.len(), 1);
        assert!((tets_volume(&tets, &points) - 1.0 / 6.0).abs() < 1.0e-15);
    }

    // The honest test of a tetrahedralisation is that it fills the hull: too little is a gap, too
    // much is an overlap. A cube is the case worth using because its eight corners are COSPHERICAL,
    // which is where a naive in-sphere test and an arbitrary tie rule both fall over.
    #[test]
    fn the_cube_is_filled_exactly_despite_its_corners_being_cospherical() {
        let mut points = Vec::new();
        for x in [0.0, 1.0] {
            for y in [0.0, 1.0] {
                for z in [0.0, 1.0] {
                    points.push(Vec3::new(x, y, z));
                }
            }
        }
        let tets = delaunay_tets(&points, &keys_of(&points)).expect("a cube is tetrahedralisable");
        assert!(
            (tets_volume(&tets, &points) - 1.0).abs() < 1.0e-15,
            "the tets must fill the cube exactly, got {}",
            tets_volume(&tets, &points)
        );
    }

    // Every tet positively oriented, and no tet degenerate. A flat tet has no interior, contributes
    // no volume, and breaks every downstream orientation argument.
    #[test]
    fn every_tet_comes_back_positively_oriented() {
        let mut points = vec![Vec3::new(0.5, 0.5, 0.5)];
        for x in [0.0, 1.0] {
            for y in [0.0, 1.0] {
                for z in [0.0, 1.0] {
                    points.push(Vec3::new(x, y, z));
                }
            }
        }
        let tets = delaunay_tets(&points, &keys_of(&points)).expect("tetrahedralisable");
        for t in &tets {
            let sign = crate::meshgen::predicates::orient3d_filtered(
                points[t[0] as usize],
                points[t[1] as usize],
                points[t[2] as usize],
                points[t[3] as usize],
            )
            .0;
            assert_eq!(sign, 1, "tet {t:?} is not positively oriented");
        }
        assert!((tets_volume(&tets, &points) - 1.0).abs() < 1.0e-15);
    }

    // The Delaunay property itself, stated as the test: no point of the set lies strictly inside
    // any tet's circumsphere. Points ON a circumsphere are permitted and are the cospherical case.
    #[test]
    fn no_point_lies_strictly_inside_another_tets_circumsphere() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.9, 0.8, 0.7),
            Vec3::new(0.3, 0.1, 0.6),
            Vec3::new(0.7, 0.2, 0.1),
        ];
        let tets = delaunay_tets(&points, &keys_of(&points)).expect("tetrahedralisable");
        for t in &tets {
            for (id, probe) in points.iter().enumerate() {
                if t.contains(&(id as u32)) {
                    continue;
                }
                assert!(
                    crate::meshgen::predicates::insphere(
                        points[t[0] as usize],
                        points[t[1] as usize],
                        points[t[2] as usize],
                        points[t[3] as usize],
                        *probe
                    ) <= 0,
                    "point {id} is inside tet {t:?}'s circumsphere"
                );
            }
        }
    }

    // **R-P2, and the reason §7.4 inserts in ascending NodeKey order.** The same point set handed
    // over in a different order must give the same tetrahedralisation - compared by COORDINATES,
    // since the indices are exactly what changed.
    #[test]
    fn the_result_is_a_function_of_the_points_not_of_their_order() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.9, 0.8, 0.7),
            Vec3::new(0.3, 0.1, 0.6),
            Vec3::new(0.7, 0.2, 0.1),
        ];
        let geometric = |tets: &[[u32; 4]], points: &[Vec3]| -> Vec<[NodeKey; 4]> {
            let mut out: Vec<[NodeKey; 4]> = tets
                .iter()
                .map(|t| {
                    let mut k = [
                        node_key(points[t[0] as usize], QUANTUM),
                        node_key(points[t[1] as usize], QUANTUM),
                        node_key(points[t[2] as usize], QUANTUM),
                        node_key(points[t[3] as usize], QUANTUM),
                    ];
                    k.sort_unstable();
                    k
                })
                .collect();
            out.sort_unstable();
            out
        };
        let reference = geometric(
            &delaunay_tets(&points, &keys_of(&points)).expect("tetrahedralisable"),
            &points,
        );
        // Every rotation of the input is a different indexing of the same geometry.
        for shift in 1..points.len() {
            let shuffled: Vec<Vec3> = (0..points.len())
                .map(|slot| points[(slot + shift) % points.len()])
                .collect();
            let tets = delaunay_tets(&shuffled, &keys_of(&shuffled)).expect("tetrahedralisable");
            assert_eq!(
                geometric(&tets, &shuffled),
                reference,
                "rotating the input by {shift} changed the tetrahedralisation"
            );
        }
    }

    // Fewer than four points, or four coplanar ones, have no tetrahedralisation - and that is a
    // refusal rather than an empty answer, because an empty answer reads as "nothing to do".
    #[test]
    fn a_degenerate_point_set_is_refused() {
        let flat = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0),
        ];
        assert!(delaunay_tets(&flat, &keys_of(&flat)).is_none());
        let too_few = flat[..3].to_vec();
        assert!(delaunay_tets(&too_few, &keys_of(&too_few)).is_none());
    }

    fn unit_tet() -> (NodeArena, ConvexCell) {
        let arena = NodeArena::new(
            vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
            QUANTUM,
        );
        let cell = cell_of_tet([0, 1, 2, 3], &arena);
        (arena, cell)
    }

    // With nothing to respect, the kernel must hand back the cell it was given - one tet,
    // positively oriented, at the parent's volume. A mesher that cannot do nothing correctly
    // cannot be trusted to do something.
    #[test]
    fn no_constraints_reproduces_the_parent_tet() {
        let (arena, cell) = unit_tet();
        let tets = tetrahedralise(&cell, &arena);
        assert_eq!(tets.len(), 1, "an unclipped tet is one tet");
        assert!((volume_of(&tets, &arena) - 1.0 / 6.0).abs() < 1.0e-15);
    }

    // The property P3 is asking for, stated as a test: after clipping, the constraint plane is
    // a *face* of the elements on both sides, not something they straddle.
    #[test]
    fn a_clipped_plane_becomes_a_face_of_both_sides() {
        let (mut arena, cell) = unit_tet();
        let plane = Plane {
            point: Vec3::new(0.0, 0.0, 0.25),
            normal: Vec3::new(0.0, 0.0, 1.0),
        };
        let (below, above) = clip(&cell, plane, &mut arena, TOL);
        let (below, above) = (below.expect("below"), above.expect("above"));

        for piece in [&below, &above] {
            let on_plane = piece
                .faces
                .iter()
                .filter(|face| {
                    face.iter()
                        .all(|id| plane.distance(arena.points[*id as usize]).abs() <= 1.0e-12)
                })
                .count();
            assert_eq!(on_plane, 1, "each side must gain exactly one face in the plane");
        }
        // And no element may cross it: every vertex is on its own side or exactly on the plane.
        for (piece, sign) in [(&below, -1.0), (&above, 1.0)] {
            for face in &piece.faces {
                for id in face {
                    let d = plane.distance(arena.points[*id as usize]) * sign;
                    assert!(d >= -1.0e-12, "vertex on the wrong side: {d}");
                }
            }
        }
    }

    // Volume conservation is the guard the frozen spec puts on every cut (§6's dry-run), and it
    // is what catches a clip that dropped or double-counted a piece.
    #[test]
    fn clipping_conserves_volume_and_orientation() {
        let (mut arena, cell) = unit_tet();
        let plane = Plane {
            point: Vec3::new(0.3, 0.2, 0.1),
            normal: Vec3::new(1.0, 1.0, 1.0).scale(1.0 / 3.0f64.sqrt()),
        };
        let (below, above) = clip(&cell, plane, &mut arena, TOL);
        let mut all = Vec::new();
        for piece in [below, above].into_iter().flatten() {
            all.extend(tetrahedralise(&piece, &arena));
        }
        assert!(!all.is_empty());
        assert!(
            (volume_of(&all, &arena) - 1.0 / 6.0).abs() < 1.0e-14,
            "pieces must sum to the parent: {}",
            volume_of(&all, &arena)
        );
    }

    // **The crease, which is the whole reason this module exists.** Two patches meeting at a
    // sharp edge give two planes; their intersection line must come out as an *edge* of the
    // mesh, because a planar face cannot lie on a creased surface any other way.
    #[test]
    fn two_planes_put_their_crease_on_a_mesh_edge() {
        let mut arena = NodeArena::new(
            vec![
                Vec3::new(-1.0, -1.0, -1.0),
                Vec3::new(1.0, -1.0, -1.0),
                Vec3::new(0.0, 1.0, -1.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
            QUANTUM,
        );
        let cell = cell_of_tet([0, 1, 2, 3], &arena);
        // Two planes crossing inside the cell along the line x = 0, z = 0.
        let first = Plane {
            point: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(1.0, 0.0, 0.0),
        };
        let second = Plane {
            point: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
        };
        let pieces = subdivide(&cell, &[first, second], &mut arena, TOL);
        assert!(pieces.len() >= 3, "two crossing planes cut the cell in four");

        let mut tets = Vec::new();
        for piece in &pieces {
            tets.extend(tetrahedralise(piece, &arena));
        }
        assert!(
            (volume_of(&tets, &arena) - volume_of(&tetrahedralise(&cell, &arena), &arena)).abs()
                < 1.0e-14,
            "the subdivision must conserve volume"
        );
        // The crease is the intersection line. Some element edge must run along it.
        let on_crease = |id: u32| {
            let p = arena.points[id as usize];
            p.x.abs() <= 1.0e-12 && p.z.abs() <= 1.0e-12
        };
        let crease_edges = tets
            .iter()
            .flat_map(|t| {
                [[t[0], t[1]], [t[0], t[2]], [t[0], t[3]], [t[1], t[2]], [t[1], t[3]], [t[2], t[3]]]
            })
            .filter(|[a, b]| on_crease(*a) && on_crease(*b) && a != b)
            .count();
        assert!(
            crease_edges > 0,
            "the two planes' crease must be carried by a mesh edge"
        );
    }

    // R-P2: the same input twice is the same output, bit for bit. The kernel's ordering rules -
    // vertices interned by key, loops started at the smallest id, fans pivoted on the smallest
    // key - exist for this and are worth asserting rather than assuming.
    #[test]
    fn subdivision_is_deterministic() {
        let run = || {
            let (mut arena, cell) = unit_tet();
            let planes = [
                Plane {
                    point: Vec3::new(0.0, 0.0, 0.25),
                    normal: Vec3::new(0.0, 0.0, 1.0),
                },
                Plane {
                    point: Vec3::new(0.3, 0.0, 0.0),
                    normal: Vec3::new(1.0, 0.5, 0.0),
                },
            ];
            let pieces = subdivide(&cell, &planes, &mut arena, TOL);
            let tets: Vec<[u32; 4]> = pieces
                .iter()
                .flat_map(|p| tetrahedralise(p, &arena))
                .collect();
            (arena.points.clone(), tets)
        };
        let (points_a, tets_a) = run();
        let (points_b, tets_b) = run();
        assert_eq!(tets_a, tets_b, "connectivity must be reproducible");
        for (a, b) in points_a.iter().zip(points_b.iter()) {
            assert_eq!(a.x.to_bits(), b.x.to_bits(), "coordinates must be bit-identical");
            assert_eq!(a.y.to_bits(), b.y.to_bits());
            assert_eq!(a.z.to_bits(), b.z.to_bits());
        }
    }

    // A point computed twice must be one node. This is the conformity mechanism on the vertex
    // side: two cells clipping their shared face by the same plane arrive at the same
    // intersection independently, and the quantised key is what makes those the same node
    // rather than a coincident pair `[V2]` would have to catch later.
    #[test]
    fn the_arena_interns_a_repeated_point_once() {
        let mut arena = NodeArena::new(vec![Vec3::new(0.0, 0.0, 0.0)], QUANTUM);
        let before = arena.points.len();
        let first = arena.intern(Vec3::new(0.5, 0.25, 0.125));
        let again = arena.intern(Vec3::new(0.5, 0.25, 0.125));
        assert_eq!(first, again);
        assert_eq!(arena.points.len(), before + 1);
        assert_eq!(arena.intern(Vec3::new(0.0, 0.0, 0.0)), 0, "existing nodes are adopted");
    }

    // **Invariant J1, which is what decides whether this can ever be wired in.** Two cells
    // sharing a face must triangulate that face identically, derived from the face alone and
    // without negotiating. Here that rests on one rule: a face is fanned from *its own*
    // smallest-key vertex, never from anything cell-level. Two tets glued on a square-ish
    // quad face, meshed independently, must induce the same triangles on it.
    #[test]
    fn two_cells_triangulate_their_shared_face_identically() {
        // A shared quad face, with a vertex above and a vertex below it.
        let mut arena = NodeArena::new(
            vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(1.0, 1.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.5, 0.5, 1.0),
                Vec3::new(0.5, 0.5, -1.0),
            ],
            QUANTUM,
        );
        let quad = vec![0u32, 1, 2, 3];
        let mut reversed = quad.clone();
        reversed.reverse();
        // The upper cell sees the quad one way round, the lower cell the other - as two real
        // neighbours do.
        let upper = ConvexCell {
            faces: vec![
                quad.clone(),
                vec![0, 1, 4],
                vec![1, 2, 4],
                vec![2, 3, 4],
                vec![3, 0, 4],
            ],
        };
        let lower = ConvexCell {
            faces: vec![
                reversed,
                vec![1, 0, 5],
                vec![2, 1, 5],
                vec![3, 2, 5],
                vec![0, 3, 5],
            ],
        };
        let induced = |cell: &ConvexCell, arena: &NodeArena| {
            let mut on_quad: Vec<[u32; 3]> = tetrahedralise(cell, arena)
                .iter()
                .flat_map(|t| {
                    [
                        [t[1], t[2], t[3]],
                        [t[0], t[3], t[2]],
                        [t[0], t[1], t[3]],
                        [t[0], t[2], t[1]],
                    ]
                })
                .filter(|f| f.iter().all(|id| quad.contains(id)))
                .map(|mut f| {
                    f.sort_unstable();
                    f
                })
                .collect::<Vec<_>>();
            on_quad.sort_unstable();
            on_quad.dedup();
            on_quad
        };
        let from_above = induced(&upper, &arena);
        let from_below = induced(&lower, &arena);
        assert!(!from_above.is_empty(), "the shared face must be triangulated");
        assert_eq!(
            from_above, from_below,
            "J1: both cells must derive the same triangles for the face they share"
        );
    }

    // Plane fitting is the integration's load-bearing step: one flat patch must give exactly one
    // plane, and a creased pair exactly two - that is how the crease survives into the mesh.
    #[test]
    fn cut_nodes_group_into_one_plane_per_patch() {
        let flat = NodeArena::new(
            vec![
                Vec3::new(0.0, 0.0, 0.5),
                Vec3::new(1.0, 0.0, 0.5),
                Vec3::new(0.0, 1.0, 0.5),
                Vec3::new(1.0, 1.0, 0.5),
            ],
            QUANTUM,
        );
        let planes = planes_through_cut_nodes(&[0, 1, 2, 3], &flat, 1.0e-9);
        assert_eq!(planes.len(), 1, "coplanar cut nodes are one patch");

        // Two patches meeting along y = 0: one in z = 0, one rising with y.
        let creased = NodeArena::new(
            vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, -1.0, 0.0),
                Vec3::new(1.0, -1.0, 0.0),
                Vec3::new(0.0, 1.0, 1.0),
                Vec3::new(1.0, 1.0, 1.0),
            ],
            QUANTUM,
        );
        let planes = planes_through_cut_nodes(&[0, 1, 2, 3, 4, 5], &creased, 1.0e-9);
        assert_eq!(planes.len(), 2, "a crease is two patches, hence two planes");
    }

    // A plane that misses the cell must leave it exactly alone - not clone it into two pieces,
    // and not renumber anything. Successive clipping does this once per plane per piece, so a
    // wrong answer here multiplies.
    #[test]
    fn a_plane_that_misses_the_cell_changes_nothing() {
        let (mut arena, cell) = unit_tet();
        let before = arena.points.len();
        let plane = Plane {
            point: Vec3::new(0.0, 0.0, 5.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
        };
        let (below, above) = clip(&cell, plane, &mut arena, TOL);
        assert_eq!(below.as_ref(), Some(&cell));
        assert!(above.is_none());
        assert_eq!(arena.points.len(), before, "a missed plane interns no node");
    }

    // A fragment lying in ONE plane, however many triangles it is cut into, must give exactly one
    // supporting plane - including when some of those triangles face the other way. This is what
    // lets two cells that triangulate the same fragment differently still clip identically.
    #[test]
    fn a_folded_sheet_and_a_split_one_give_the_same_single_plane() {
        let flat = [
            [Vec3::new(0.0, 0.0, 0.5), Vec3::new(1.0, 0.0, 0.5), Vec3::new(0.0, 1.0, 0.5)],
            // Same plane, opposite winding, and a different triangulation of the same region.
            [Vec3::new(1.0, 0.0, 0.5), Vec3::new(0.0, 1.0, 0.5), Vec3::new(1.0, 1.0, 0.5)],
            [Vec3::new(1.0, 1.0, 0.5), Vec3::new(0.0, 1.0, 0.5), Vec3::new(1.0, 0.0, 0.5)],
        ];
        let planes = planes_from_fragment(&flat, QUANTUM);
        assert_eq!(planes.len(), 1, "one plane, whatever the triangulation or winding");
        assert!(
            (planes[0].normal.z.abs() - 1.0).abs() < 1.0e-9,
            "the plane is z = 0.5, got normal {:?}",
            planes[0].normal
        );
    }

    // The property the whole approach turns on: a body crossing NO edge of the cell still cuts it.
    // `planes_through_cut_nodes` cannot do this - with no crossings there are no nodes to fit a
    // plane to - and it is why PLAN §6.14's sub-cell body has been unreachable.
    #[test]
    fn a_fragment_that_touches_no_edge_still_subdivides_the_cell() {
        let (mut arena, cell) = unit_tet();
        // A small triangle strictly inside the tet, near its centroid, touching no edge.
        let fragment = [[
            Vec3::new(0.20, 0.20, 0.20),
            Vec3::new(0.30, 0.22, 0.20),
            Vec3::new(0.22, 0.30, 0.26),
        ]];
        let pieces = subdivide_by_fragment(&cell, &fragment, &mut arena, TOL);
        assert!(
            pieces.len() >= 2,
            "the fragment's plane must cut the cell even though it crosses no edge, got {}",
            pieces.len()
        );
        // And the pieces must add back up to the parent - the same guard §6 puts on every cut.
        let volume = |c: &ConvexCell| -> f64 {
            tetrahedralise(c, &arena)
                .iter()
                .map(|t| {
                    let (a, b, cc, d) = (
                        arena.points[t[0] as usize],
                        arena.points[t[1] as usize],
                        arena.points[t[2] as usize],
                        arena.points[t[3] as usize],
                    );
                    b.sub(a).cross(cc.sub(a)).dot(d.sub(a)).abs() / 6.0
                })
                .sum()
        };
        let total: f64 = pieces.iter().map(volume).sum();
        assert!(
            (total - 1.0 / 6.0).abs() < 1.0e-9,
            "pieces must sum to the unit tet's volume, got {total}"
        );
    }

    // The cell-level entry point, with the boundary already carrying the trace as an edge - which
    // is the state the face side has to deliver. Then the fragment drives the whole cut: two
    // pieces, the plane is a face of both, the boundary comes back triangle for triangle, and the
    // volumes are the exact 1/48 and 7/48 the geometry says. This is the composition PLAN §6.24
    // says has to work before escalating anything into it.
    #[test]
    fn a_fragment_cuts_the_cell_when_the_boundary_already_carries_the_trace() {
        // A unit tet whose faces are pre-split along z = 0.5, as the two cells sharing each face
        // would have split it. 4..6 are the crossings on AD, BD and CD.
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.0, 0.5),
            Vec3::new(0.5, 0.0, 0.5),
            Vec3::new(0.0, 0.5, 0.5),
        ];
        let boundary = [
            [0, 2, 1],
            [5, 3, 4],
            [0, 1, 5],
            [0, 5, 4],
            [4, 3, 6],
            [0, 4, 6],
            [0, 6, 2],
            [6, 3, 5],
            [1, 2, 6],
            [1, 6, 5],
        ];
        let fragment = vec![(
            7,
            vec![[points[4], points[5], points[6]]],
        )];
        let out = subdivide_cell_by_fragment(&boundary, &fragment, &points, QUANTUM, 1.0e-9)
            .expect("the fragment must cut a cell whose boundary already carries its trace");
        assert_eq!(out.pieces.len(), 2, "one plane through the cell gives two pieces");

        let volume = |soup: &[[u32; 3]]| -> f64 {
            soup.iter()
                .map(|t| {
                    let (a, b, c) = (
                        points[t[0] as usize],
                        points[t[1] as usize],
                        points[t[2] as usize],
                    );
                    a.dot(b.cross(c)) / 6.0
                })
                .sum()
        };
        let mut volumes: Vec<f64> = out.pieces.iter().map(|p| volume(p).abs()).collect();
        volumes.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert!(
            (volumes[0] - 1.0 / 48.0).abs() < 1.0e-12 && (volumes[1] - 7.0 / 48.0).abs() < 1.0e-12,
            "the plane z = 0.5 cuts the unit tet into 1/48 and 7/48, got {volumes:?}"
        );

        // Every cap is in the fragment's plane and carries the component it came from - that is
        // what the caller tags as an interface triangle.
        assert!(!out.caps.is_empty(), "the cut must produce cap triangles");
        for (tri, component) in &out.caps {
            assert_eq!(*component, 7, "a cap carries its fragment's component");
            for id in tri {
                assert!(
                    (points[*id as usize].z - 0.5).abs() < 1.0e-12,
                    "a cap must lie in the fragment's plane"
                );
            }
        }
    }

    // The refusal, and the reason for it, pinned so nobody weakens the check to make the sub-cell
    // body pass. A fragment strictly inside a cell whose faces are WHOLE is declined - not because
    // the kernel cannot cut it, which the same fragment on the same cell proves it can, but because
    // the cut would need NODES THAT DO NOT EXIST, and the refusal says exactly where: on a shared
    // lattice EDGE. That is the over-cut in its sharpest form - the strut's supporting plane is
    // INFINITE while the strut is not, so the plane crosses the tet's edges even though the surface
    // never does. A node invented there exists in this cell and not in the five others around that
    // edge, which is a crack. Naming the refusal is what identified this: the guard that fires is
    // the arena's, one earlier than the shared-boundary check this comment used to claim, and the
    // node it wants is on an edge rather than inside a face - so the face's own triangulation would
    // not supply it either.
    #[test]
    fn the_subcell_body_is_refused_until_the_face_carries_its_trace() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let boundary = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];
        let tris = vec![[
            Vec3::new(0.05, 0.05, 0.25),
            Vec3::new(0.20, 0.05, 0.25),
            Vec3::new(0.05, 0.20, 0.25),
        ]];
        assert_eq!(
            subdivide_cell_by_fragment(&boundary, &[(1, tris.clone())], &points, QUANTUM, 1.0e-9)
                .err(),
            Some("the plane OVER-CUT: a node where the surface does not reach"),
            "a fragment needing a node the neighbour does not have must be refused, and the \
             refusal must name that rather than some later guard"
        );
        // ... and the refusal is the boundary check, not an inability to cut: the same fragment
        // subdivides the same cell perfectly well when nothing outside it has to agree.
        let mut arena = NodeArena::new(points.clone(), QUANTUM);
        let cell = cell_of_tet([0, 1, 2, 3], &arena);
        assert!(
            subdivide_by_fragment(&cell, &tris, &mut arena, TOL).len() >= 2,
            "the kernel itself cuts this cell; only the shared boundary stops the wrapper"
        );
    }

    // The three inputs SPEC §7.2 names are the tet, the fragment and the curve segments. The tet
    // the pipeline has; the fragment it has never produced. A triangle beyond one of the cell's own
    // face planes is no part of it.
    // A facet stops where the cell does. Every vertex of it is inside the tet or on its boundary -
    // which is the difference between a bounded constraint and an infinite supporting plane.
    #[test]
    fn a_facet_stops_where_the_cell_does() {
        let tet = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let tris = [[
            Vec3::new(-1.0, -1.0, 0.25),
            Vec3::new(3.0, -1.0, 0.25),
            Vec3::new(-1.0, 3.0, 0.25),
        ]];
        let facets = fragment_facets_in_cell(tet, &tris, TOL);
        assert_eq!(facets.len(), 1);
        for point in &facets[0] {
            assert!(
                point.x >= -1.0e-12
                    && point.y >= -1.0e-12
                    && point.z >= -1.0e-12
                    && point.x + point.y + point.z <= 1.0 + 1.0e-12,
                "facet vertex {point:?} is outside the cell"
            );
        }
        // The cross-section of the unit tet at z = 0.25 is a triangle of legs 0.75, area 0.28125.
        let mut area2 = Vec3::new(0.0, 0.0, 0.0);
        for slot in 1..facets[0].len() - 1 {
            area2 = area2.add(
                facets[0][slot]
                    .sub(facets[0][0])
                    .cross(facets[0][slot + 1].sub(facets[0][0])),
            );
        }
        assert!((area2.dot(area2).sqrt() * 0.5 - 0.28125).abs() < 1.0e-12);
    }

    // **The rim, which is the whole reason for bounding the facet.** A patch that ends inside the
    // cell comes back with its own boundary, touching none of the cell's faces - so it constrains
    // only where the surface is, and material flows round it. The plane through the same triangle
    // would have cut the cell in two (PLAN §6.26).
    #[test]
    fn a_facet_that_ends_inside_the_cell_keeps_its_rim() {
        let tet = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let tris = [[
            Vec3::new(0.05, 0.05, 0.25),
            Vec3::new(0.20, 0.05, 0.25),
            Vec3::new(0.05, 0.20, 0.25),
        ]];
        let facets = fragment_facets_in_cell(tet, &tris, TOL);
        assert_eq!(facets.len(), 1);
        assert_eq!(facets[0].len(), 3, "an interior triangle is its own facet");
        for point in &facets[0] {
            let on_boundary = point.x.abs() < 1.0e-12
                || point.y.abs() < 1.0e-12
                || point.z.abs() < 1.0e-12
                || (point.x + point.y + point.z - 1.0).abs() < 1.0e-12;
            assert!(!on_boundary, "the rim must not touch the cell's boundary");
        }
    }

    // **The conformity argument, as a test.** Where a facet meets a shared face, its boundary edge
    // there must be exactly the trace that face computes for itself - because the neighbour will
    // triangulate the face from its own `trace_on_face` and the two have to agree without talking.
    // The facet is clipped from the cell's side and the trace is computed from the face's side; if
    // they ever disagreed, a constrained tetrahedralisation would be conforming in one cell and not
    // in the other.
    #[test]
    fn the_facets_edge_on_a_face_is_exactly_that_faces_own_trace() {
        let tet = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let face = [tet[0], tet[1], tet[2]];
        // A surface standing on the plane x = 0.2, wide enough to cross the whole cell.
        let tris = [[
            Vec3::new(0.2, -1.0, -1.0),
            Vec3::new(0.2, 3.0, -1.0),
            Vec3::new(0.2, -1.0, 3.0),
        ]];
        let facets = fragment_facets_in_cell(tet, &tris, TOL);
        assert_eq!(facets.len(), 1);

        // The facet's edges lying in the face's plane, as unordered endpoint pairs.
        let mut from_cell: Vec<[Vec3; 2]> = Vec::new();
        for slot in 0..facets[0].len() {
            let (a, b) = (facets[0][slot], facets[0][(slot + 1) % facets[0].len()]);
            if a.z.abs() < 1.0e-12 && b.z.abs() < 1.0e-12 {
                from_cell.push([a, b]);
            }
        }
        let from_face = trace_on_face(face, &tris, TOL);
        assert_eq!(from_cell.len(), 1, "the facet crosses this face once");
        assert_eq!(from_face.len(), 1, "and the face sees one chord");

        let same = |p: Vec3, q: Vec3| p.sub(q).dot(p.sub(q)).sqrt() < 1.0e-12;
        let matched = (same(from_cell[0][0], from_face[0][0])
            && same(from_cell[0][1], from_face[0][1]))
            || (same(from_cell[0][0], from_face[0][1]) && same(from_cell[0][1], from_face[0][0]));
        assert!(
            matched,
            "the cell's facet edge {:?} and the face's own trace {:?} must be the same segment",
            from_cell[0], from_face[0]
        );
    }

    // A triangle beyond the cell contributes no facet, exactly as it contributes no plane.
    #[test]
    fn a_triangle_outside_the_cell_yields_no_facet() {
        let tet = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let tris = [[
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::new(1.0, 0.0, 2.0),
            Vec3::new(0.0, 1.0, 2.0),
        ]];
        assert!(fragment_facets_in_cell(tet, &tris, TOL).is_empty());
    }

    #[test]
    fn a_triangle_outside_the_cell_is_no_part_of_its_fragment() {
        let tet = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let tris = [[
            Vec3::new(0.0, 0.0, 2.0),
            Vec3::new(1.0, 0.0, 2.0),
            Vec3::new(0.0, 1.0, 2.0),
        ]];
        assert!(fragment_in_cell(tet, &tris, TOL).is_empty());
    }

    // A triangle that passes through the cell comes back WHOLE, not clipped: the only consumer is
    // `planes_from_fragment`, a clipped piece has the same supporting plane, and a sliver of one
    // has a numerically worse normal than the triangle it came from.
    #[test]
    fn a_triangle_through_the_cell_comes_back_whole() {
        let tet = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let tris = [[
            Vec3::new(-1.0, -1.0, 0.25),
            Vec3::new(2.0, -1.0, 0.25),
            Vec3::new(-1.0, 2.0, 0.25),
        ]];
        let fragment = fragment_in_cell(tet, &tris, TOL);
        assert_eq!(fragment.len(), 1);
        assert_eq!(fragment[0], tris[0], "the original triangle, not a clipped piece");
    }

    // **Measure-zero contact is not fragment**, and this is the test that keeps it that way. A
    // triangle meeting the tet only at one corner has no material inside it, but its supporting
    // plane is infinite and would cut the whole cell - one tangent triangle doubling the piece
    // count for nothing. Excluding it is geometry, not a threshold: the fragment is the part of the
    // surface IN the cell.
    #[test]
    fn a_triangle_touching_only_a_corner_is_not_fragment() {
        let tet = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        let tris = [[
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
        ]];
        assert!(
            fragment_in_cell(tet, &tris, TOL).is_empty(),
            "a corner touch has zero area and contributes no plane"
        );
    }

    // Why the clip has to exist at all, stated as a measurement rather than an assertion: the
    // kernel is driven by the fragment's PLANES, and handing it the whole surface hands it a plane
    // per distant patch. Every one of those cuts the cell, because a supporting plane is infinite.
    #[test]
    fn clipping_to_the_cell_is_what_makes_the_plane_set_small() {
        let tet = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ];
        // Two triangles of one strut crossing the cell, coplanar at z = 0.3 ...
        let mut tris = vec![
            [
                Vec3::new(-1.0, -1.0, 0.3),
                Vec3::new(2.0, -1.0, 0.3),
                Vec3::new(2.0, 2.0, 0.3),
            ],
            [
                Vec3::new(-1.0, -1.0, 0.3),
                Vec3::new(2.0, 2.0, 0.3),
                Vec3::new(-1.0, 2.0, 0.3),
            ],
        ];
        // ... and six more patches of the same surface, each far away and in its own plane.
        for (axis, at) in [(0usize, 5.0), (0, 6.0), (1, 5.0), (1, 6.0), (2, 5.0), (2, 6.0)] {
            let mut corner = [Vec3::new(0.0, 0.0, 0.0); 3];
            for (slot, point) in corner.iter_mut().enumerate() {
                let mut p = [0.0, 0.0, 0.0];
                p[axis] = at;
                p[(axis + 1) % 3] = slot as f64;
                p[(axis + 2) % 3] = (slot % 2) as f64;
                *point = Vec3::new(p[0], p[1], p[2]);
            }
            tris.push(corner);
        }
        let whole = planes_from_fragment(&tris, QUANTUM).len();
        let fragment = fragment_in_cell(tet, &tris, TOL);
        let clipped = planes_from_fragment(&fragment, QUANTUM).len();
        assert_eq!(fragment.len(), 2, "only the strut's two triangles meet the cell");
        assert_eq!(clipped, 1, "and they are coplanar, so they are one constraint");
        assert!(
            whole > clipped,
            "the unclipped surface must offer more planes ({whole}) than the fragment ({clipped})"
        );
    }

    // Every piece a fragment induces is convex, so it is star-shaped from any interior point and a
    // fan meshes it. That is precisely the property PLAN §6.23 found the centroid fan losing on
    // traced pieces - 1,628 cells rejected with "a node lies inside a fan face it is not a vertex
    // of" - and it is the reason this route answers that obstacle by construction rather than by a
    // guard.
    #[test]
    fn every_piece_a_fragment_induces_is_convex() {
        let (mut arena, cell) = unit_tet();
        let fragment = [
            [Vec3::new(0.0, 0.0, 0.4), Vec3::new(1.0, 0.0, 0.4), Vec3::new(0.0, 1.0, 0.4)],
            [Vec3::new(0.3, 0.0, 0.0), Vec3::new(0.3, 1.0, 0.0), Vec3::new(0.3, 0.0, 1.0)],
        ];
        let pieces = subdivide_by_fragment(&cell, &fragment, &mut arena, TOL);
        assert!(pieces.len() >= 3, "two crossing planes cut a tet into at least 3, got {}", pieces.len());
        for piece in &pieces {
            let nodes: Vec<u32> = {
                let mut n: Vec<u32> = piece.faces.iter().flatten().copied().collect();
                n.sort_unstable();
                n.dedup();
                n
            };
            for face in &piece.faces {
                let (a, b, c) = (
                    arena.points[face[0] as usize],
                    arena.points[face[1] as usize],
                    arena.points[face[2 % face.len()] as usize],
                );
                let normal = b.sub(a).cross(c.sub(a));
                if normal.dot(normal) <= 0.0 {
                    continue;
                }
                // Convex: every node of the piece is on one side of every face's plane.
                let mut lo = 0.0f64;
                let mut hi = 0.0f64;
                for node in &nodes {
                    let d = normal.dot(arena.points[*node as usize].sub(a));
                    lo = lo.min(d);
                    hi = hi.max(d);
                }
                let scale = normal.dot(normal).sqrt();
                assert!(
                    lo >= -1.0e-9 * scale || hi <= 1.0e-9 * scale,
                    "a piece is not convex: face straddled by {lo} .. {hi}"
                );
            }
        }
    }


    // The conformity property, stated as a test: the trace on a face is the same whichever cell
    // asks for it, because it is computed from the face and the surface and nothing else. Two
    // "cells" here are two different orderings and supersets of the triangle list - the difference
    // a real pair of neighbours would present.
    #[test]
    fn the_trace_on_a_face_is_the_same_from_either_side() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let wall = |y: f64| [
            [Vec3::new(-1.0, y, -1.0), Vec3::new(2.0, y, -1.0), Vec3::new(-1.0, y, 2.0)],
            [Vec3::new(2.0, y, -1.0), Vec3::new(2.0, y, 2.0), Vec3::new(-1.0, y, 2.0)],
        ];
        let mut a = wall(0.4).to_vec();
        // The neighbour sees the same wall plus a triangle far away, in a different order.
        let mut b = vec![[
            Vec3::new(5.0, 5.0, 5.0),
            Vec3::new(6.0, 5.0, 5.0),
            Vec3::new(5.0, 6.0, 5.0),
        ]];
        b.extend(wall(0.4).iter().rev().copied());
        a.reverse();
        let ta = trace_on_face(face, &a, TOL);
        let tb = trace_on_face(face, &b, TOL);
        assert!(!ta.is_empty(), "the wall crosses the face, so there is a trace");
        assert_eq!(ta.len(), tb.len(), "same trace from either side");
        for (l, r) in ta.iter().zip(tb.iter()) {
            for k in 0..2 {
                assert!(
                    l[k].sub(r[k]).dot(l[k].sub(r[k])) < 1.0e-20,
                    "trace endpoints must agree exactly: {:?} vs {:?}",
                    l[k],
                    r[k]
                );
            }
        }
    }

    // A body passing through the face's interior leaves a trace that never reaches the face's
    // boundary - which is what "it crosses no edge of the cell" means, seen from the face. This is
    // the shape PLAN §6.17 measured on a8 and a6a for every one of their sub-cell cells.
    #[test]
    fn a_body_through_the_interior_traces_inside_the_face_only() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        // A thin prism crossing the face well inside it.
        let tris = [
            [Vec3::new(0.2, 0.2, -1.0), Vec3::new(0.3, 0.2, 1.0), Vec3::new(0.2, 0.3, 1.0)],
            [Vec3::new(0.2, 0.2, -1.0), Vec3::new(0.2, 0.3, 1.0), Vec3::new(0.2, 0.3, -1.0)],
        ];
        let trace = trace_on_face(face, &tris, TOL);
        assert!(!trace.is_empty(), "the prism crosses the face");
        for segment in &trace {
            for point in segment {
                assert!(
                    point.x > 1.0e-9 && point.y > 1.0e-9 && point.x + point.y < 1.0 - 1.0e-9,
                    "the trace must stay strictly inside the face, got {point:?}"
                );
            }
        }
    }

    // A surface lying IN the face's plane has an area for a trace, not a curve. That is §6's
    // coincident-surface case and must not be reported here as a chord.
    #[test]
    fn a_coplanar_surface_traces_nothing() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let tris = [[
            Vec3::new(0.1, 0.1, 0.0),
            Vec3::new(0.6, 0.1, 0.0),
            Vec3::new(0.1, 0.6, 0.0),
        ]];
        assert!(trace_on_face(face, &tris, TOL).is_empty());
    }

    // A surface that misses the face entirely, and one that crosses its plane but outside its
    // triangle, must both trace nothing - the clip to the face is what makes the trace local.
    #[test]
    fn a_surface_beside_the_face_traces_nothing() {
        let face = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let away = [[
            Vec3::new(5.0, 5.0, -1.0),
            Vec3::new(6.0, 5.0, 1.0),
            Vec3::new(5.0, 6.0, 1.0),
        ]];
        assert!(trace_on_face(face, &away, TOL).is_empty(), "crosses the plane, misses the triangle");
        let far = [[
            Vec3::new(0.2, 0.2, 1.0),
            Vec3::new(0.3, 0.2, 2.0),
            Vec3::new(0.2, 0.3, 2.0),
        ]];
        assert!(trace_on_face(face, &far, TOL).is_empty(), "never reaches the plane");
    }


    // The area test is the honest one for a triangulation with a hole: the triangles must cover the
    // outer ring MINUS the hole, exactly. Too few and there is a gap; too many and something
    // overlaps; cover the hole as well and the loop is not a hole at all.
    #[test]
    fn a_face_with_an_interior_loop_triangulates_to_the_annulus() {
        let outer = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let hole = [
            Vec3::new(0.2, 0.2, 0.0),
            Vec3::new(0.4, 0.2, 0.0),
            Vec3::new(0.4, 0.4, 0.0),
            Vec3::new(0.2, 0.4, 0.0),
        ];
        let tris = triangulate_with_hole(&outer, &hole).expect("a triangle with a square hole");
        let point = |id: u32| -> Vec3 {
            if (id as usize) < outer.len() { outer[id as usize] } else { hole[id as usize - outer.len()] }
        };
        let total: f64 = tris
            .iter()
            .map(|t| {
                let (a, b, c) = (point(t[0]), point(t[1]), point(t[2]));
                b.sub(a).cross(c.sub(a)).dot(Vec3::new(0.0, 0.0, 1.0)).abs() / 2.0
            })
            .sum();
        let expected = 0.5 - 0.2 * 0.2;
        assert!(
            (total - expected).abs() < 1.0e-9,
            "the triangles must cover the face minus the loop: {total} vs {expected}"
        );
    }

    // Every edge of the hole must survive as an edge of the triangulation - that is the whole point.
    // If the loop is not an edge, the cell-level cut cannot follow it and the boundary chamfers,
    // which is the defect PLAN §6.22 traced to a fan piece carrying mixed labels.
    #[test]
    fn the_interior_loop_survives_as_edges() {
        let outer = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let hole = [
            Vec3::new(0.15, 0.15, 0.0),
            Vec3::new(0.45, 0.20, 0.0),
            Vec3::new(0.25, 0.50, 0.0),
        ];
        let tris = triangulate_with_hole(&outer, &hole).expect("a triangle with a triangular hole");
        let mut edges: std::collections::BTreeSet<(u32, u32)> = std::collections::BTreeSet::new();
        for t in &tris {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                edges.insert(if a <= b { (a, b) } else { (b, a) });
            }
        }
        for k in 0..hole.len() {
            let a = (outer.len() + k) as u32;
            let b = (outer.len() + (k + 1) % hole.len()) as u32;
            let key = if a <= b { (a, b) } else { (b, a) };
            assert!(edges.contains(&key), "hole edge {key:?} must be an edge of the triangulation");
        }
    }

    // Winding must not matter: the caller gets its rings from `trace_on_face`, whose order comes
    // from the geometry rather than from any orientation convention.
    #[test]
    fn the_hole_triangulates_whichever_way_round_it_is_given() {
        let outer = [
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ];
        let hole = [
            Vec3::new(0.2, 0.2, 0.0),
            Vec3::new(0.4, 0.2, 0.0),
            Vec3::new(0.3, 0.4, 0.0),
        ];
        let mut reversed = hole;
        reversed.reverse();
        let a = triangulate_with_hole(&outer, &hole).expect("forward");
        let b = triangulate_with_hole(&outer, &reversed).expect("reversed");
        let area = |tris: &[[u32; 3]], h: &[Vec3; 3]| -> f64 {
            let point = |id: u32| -> Vec3 {
                if (id as usize) < outer.len() { outer[id as usize] } else { h[id as usize - outer.len()] }
            };
            tris.iter()
                .map(|t| {
                    let (p, q, r) = (point(t[0]), point(t[1]), point(t[2]));
                    q.sub(p).cross(r.sub(p)).dot(Vec3::new(0.0, 0.0, 1.0)).abs() / 2.0
                })
                .sum()
        };
        assert!((area(&a, &hole) - area(&b, &reversed)).abs() < 1.0e-12, "same area either way round");
    }


    // The segments come back one per surface triangle, in canonical but otherwise unrelated order.
    // Chaining has to recover the ring regardless.
    #[test]
    fn scrambled_segments_chain_into_one_ring() {
        let p = |x: f64, y: f64| Vec3::new(x, y, 0.0);
        let square = [
            [p(0.4, 0.2), p(0.4, 0.4)],
            [p(0.2, 0.2), p(0.4, 0.2)],
            [p(0.2, 0.4), p(0.2, 0.2)],
            [p(0.4, 0.4), p(0.2, 0.4)],
        ];
        let rings = chain_trace(&square, QUANTUM).expect("a closed square chains");
        assert_eq!(rings.len(), 1);
        assert_eq!(rings[0].len(), 4, "four distinct corners");
    }

    // Two struts through one face give two loops, and they must come back separately - merging them
    // would put an edge across the face between two unrelated bodies.
    #[test]
    fn two_bodies_through_one_face_give_two_rings() {
        let p = |x: f64, y: f64| Vec3::new(x, y, 0.0);
        let tri = |ox: f64| {
            [
                [p(ox, 0.1), p(ox + 0.1, 0.1)],
                [p(ox + 0.1, 0.1), p(ox, 0.2)],
                [p(ox, 0.2), p(ox, 0.1)],
            ]
        };
        let mut segments = tri(0.1).to_vec();
        segments.extend(tri(0.5));
        let rings = chain_trace(&segments, QUANTUM).expect("two disjoint loops chain");
        assert_eq!(rings.len(), 2, "one ring per body");
        assert!(rings.iter().all(|r| r.len() == 3));
    }

    // An open chain means the trace is incomplete. Triangulating a hole from it would put a
    // spurious edge across the face, so the caller must be told to fall back rather than handed a
    // ring that closes a gap that is not there.
    #[test]
    fn an_open_chain_is_refused_rather_than_closed() {
        let p = |x: f64, y: f64| Vec3::new(x, y, 0.0);
        let open = [[p(0.2, 0.2), p(0.4, 0.2)], [p(0.4, 0.2), p(0.4, 0.4)]];
        assert!(chain_trace(&open, QUANTUM).is_none(), "an open chain must be refused");
    }

    // Endpoints computed by two adjacent surface triangles agree only to within the quantum, so
    // matching has to be quantised - exact equality would shatter every ring into open chains.
    #[test]
    fn endpoints_that_differ_below_the_quantum_still_chain() {
        let p = |x: f64, y: f64| Vec3::new(x, y, 0.0);
        let eps = QUANTUM * 0.25;
        let ring = [
            [p(0.2, 0.2), p(0.4, 0.2)],
            [p(0.4 + eps, 0.2), p(0.4, 0.4)],
            [p(0.4, 0.4 + eps), p(0.2, 0.2 - eps)],
        ];
        let rings = chain_trace(&ring, QUANTUM).expect("near-equal endpoints must still chain");
        assert_eq!(rings.len(), 1);
        assert_eq!(rings[0].len(), 3);
    }

    // A closed, outward-wound prism over a 2D outline, its vertices nudged off any common sphere or
    // plane (a lattice cell's pieces are not co-spherical; a cube's eight corners are, and the flip
    // recovery cannot choose between its diagonals).
    fn prism_piece(outline: &[(f64, f64)], cap: &[[u32; 3]], height: f64) -> (Vec<[u32; 3]>, Vec<Vec3>) {
        let n = outline.len() as u32;
        let jitter = |k: usize, axis: f64| 0.003 * ((k as f64 * 1.37 + axis * 2.11).sin());
        let mut points: Vec<Vec3> = outline
            .iter()
            .enumerate()
            .map(|(k, (x, y))| Vec3::new(*x + jitter(k, 0.0), *y + jitter(k, 1.0), jitter(k, 2.0)))
            .collect();
        points.extend(outline.iter().enumerate().map(|(k, (x, y))| {
            let k = k + outline.len();
            Vec3::new(*x + jitter(k, 0.0), *y + jitter(k, 1.0), height + jitter(k, 2.0))
        }));
        let mut piece: Vec<[u32; 3]> = Vec::new();
        for t in cap {
            piece.push([t[0] + n, t[1] + n, t[2] + n]);
            piece.push([t[0], t[2], t[1]]);
        }
        for i in 0..n {
            let j = (i + 1) % n;
            piece.push([i, j, j + n]);
            piece.push([i, j + n, i + n]);
        }
        (piece, points)
    }

    fn piece_volume(piece: &[[u32; 3]], points: &[Vec3]) -> f64 {
        piece
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|id| points[id as usize]);
                a.dot(b.cross(c)) / 6.0
            })
            .sum::<f64>()
            .abs()
    }

    // Carving the hull keeps exactly the piece: a box comes back as tets summing to its volume,
    // each one non-degenerate, using only the box's own nodes.
    #[test]
    fn a_closed_piece_is_carved_from_its_hull() {
        let (piece, points) = prism_piece(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            &[[0, 1, 2], [0, 2, 3]],
            1.0,
        );
        let tets = fill_non_convex(&piece, &points, &keys_of(&points), 1.0e-9, &[])
            .expect("a box is carved");
        let mut total = 0.0;
        for t in &tets {
            assert!(t.iter().all(|id| (*id as usize) < points.len()), "a box corner leaked: {t:?}");
            let [a, b, c, d] = t.map(|id| points[id as usize]);
            let v = (b.sub(a).cross(c.sub(a)).dot(d.sub(a)) / 6.0).abs();
            assert!(v > 1.0e-12, "a carved tet is flat: {t:?}");
            total += v;
        }
        assert!((total - piece_volume(&piece, &points)).abs() < 1.0e-12, "volumes sum to {total}");
    }

    // Where the flip recovery cannot reach a piece edge, the carving names the edges rather than
    // returning a wrong fill: a U prism (no apex sees it whole) either comes back exact or reports
    // the edges a caller may split.
    #[test]
    fn a_carving_that_stalls_names_the_edges_it_could_not_recover() {
        let (piece, points) = prism_piece(
            &[(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (2.0, 3.0), (2.0, 1.0), (1.0, 1.0), (1.0, 3.0), (0.0, 3.0)],
            &[[0, 1, 4], [0, 4, 5], [0, 5, 7], [5, 6, 7], [1, 2, 4], [2, 3, 4]],
            0.5,
        );
        match fill_non_convex(&piece, &points, &keys_of(&points), 1.0e-9, &[]) {
            Ok(tets) => {
                let total: f64 = tets
                    .iter()
                    .map(|t| {
                        let [a, b, c, d] = t.map(|id| points[id as usize]);
                        (b.sub(a).cross(c.sub(a)).dot(d.sub(a)) / 6.0).abs()
                    })
                    .sum();
                assert!((total - piece_volume(&piece, &points)).abs() < 1.0e-9);
            }
            Err(missing) => {
                let edges: std::collections::BTreeSet<[u32; 2]> = piece
                    .iter()
                    .flat_map(|t| (0..3).map(move |k| sorted_edge([t[k], t[(k + 1) % 3]])))
                    .collect();
                assert!(!missing.is_empty(), "a stalled carving must name what it could not recover");
                assert!(missing.iter().all(|e| edges.contains(e)), "{missing:?} are not piece edges");
            }
        }
    }


    // AI-FUNC-SUMMARY: A rectangle stored as two triangles merges into one quad, an L-shape stays split where the union would stop being convex, and an edge another component uses is never merged across (owner, 2026-10-18); returns nothing; side effects: none.
    #[test]
    fn coplanar_triangles_merge_into_convex_facets_and_stop_at_geometry() {
        let v = |x: f64, y: f64| Vec3::new(x, y, 0.0);
        let rect = [[v(0.0, 0.0), v(2.0, 0.0), v(2.0, 1.0)], [v(0.0, 0.0), v(2.0, 1.0), v(0.0, 1.0)]];
        let merged = merge_coplanar_convex(&[&rect], 1e-9, &[]);
        assert_eq!(merged[0].len(), 1, "the diagonal is not geometry");
        assert_eq!(merged[0][0].len(), 4);
        // An L of three unit squares (six triangles): no convex union of all of it exists.
        let l = [
            [v(0.0, 0.0), v(1.0, 0.0), v(1.0, 1.0)],
            [v(0.0, 0.0), v(1.0, 1.0), v(0.0, 1.0)],
            [v(1.0, 0.0), v(2.0, 0.0), v(2.0, 1.0)],
            [v(1.0, 0.0), v(2.0, 1.0), v(1.0, 1.0)],
            [v(0.0, 1.0), v(1.0, 1.0), v(1.0, 2.0)],
            [v(0.0, 1.0), v(1.0, 2.0), v(0.0, 2.0)],
        ];
        let merged = merge_coplanar_convex(&[&l], 1e-9, &[]);
        assert!(merged[0].len() >= 2 && merged[0].len() < 6, "{:?}", merged[0].len());
        let area = |p: &Vec<Vec3>| {
            let mut s = Vec3::new(0.0, 0.0, 0.0);
            for k in 1..p.len() - 1 {
                s = s.add(p[k].sub(p[0]).cross(p[k + 1].sub(p[0])));
            }
            s.z / 2.0
        };
        let total: f64 = merged[0].iter().map(area).sum();
        assert!((total - 3.0).abs() < 1e-12, "the polygons tile the L: {total}");
        for p in &merged[0] {
            for k in 0..p.len() {
                let (a, b, c) = (p[k], p[(k + 1) % p.len()], p[(k + 2) % p.len()]);
                assert!(b.sub(a).cross(c.sub(b)).z >= -1e-12, "convex");
            }
        }
        // The diagonal shared with another component (an intersection curve there) stays.
        let other = [[v(0.0, 0.0), v(2.0, 1.0), Vec3::new(1.0, 0.5, 1.0)]];
        let merged = merge_coplanar_convex(&[&rect, &other], 1e-9, &[]);
        assert_eq!(merged[0].len(), 2);
    }
}
