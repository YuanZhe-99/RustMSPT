use serde::Deserialize;

// AI-FUNC-SUMMARY:
// Purpose: YAML parameters for the tet-repair subcommand: repair inverted cells and cells over an aspect-ratio limit by flips and node moves.
// Notes: Arrays are .npy files (C order, little endian). `points` (n, 3) f64; `tets` (m, 4), `density` (m) and `fixed` (n, 0/1)
//   non-negative integers; optional `layer` (k, 3) node triples (a cohesive layer's faces, along which a fixed node may slide).
//   Outputs `points.npy`, `tets.npy` (int64), `density.npy` (int64) and `report.json` under `output_dir`.
//   Optional `min_dihedral` (degrees) and `min_height` (length) make a cell bad below them as well as over `limit`;
//   optional `region` (k) cell indices, grown by `rings` rings of node neighbours, is the only part the repair may change;
//   `no_worse` (default false) takes a node move only when the worst score round the node does not rise;
//   `collapse` (default false) also collapses edges, a node on a wall or the outer surface only along it and within `collapse_tol`
//   (default 0: such nodes are not collapsed) of the surface left;
//   `split` (default false) first splits the region's edges longer than `split_ratio` (default 1.5) times `size` (n) f64, the edge length
//   wanted at each node (an edge takes the smaller of its two; inf or 0: never split there); the output then has the added nodes after the given ones.
//   `mode` "flip" (default) or "smooth": the smooth-first local repair (geometry::tet_smooth; limit, min_dihedral, min_height, region, rings,
//   fixed and `surface_tol` (default 0.005) apply; padding, layer, collapse and split do not); smooth only: `domain` (m) per-cell labels that
//   define the feature surfaces (default density), `surface_collapse` (default false) surface collapses and surface edge swaps,
//   `region_only` (default false: region plus every bad cell), `coarsen_beta` (> 0: coarsen edges under beta x the target size first,
//   the Merge cleanup) and `coarsen_gamma` (default 1.6, longest new edge over the target).
//   `mode` "local": rounds of disjoint patches round the bad cells, repaired by local operations in parallel (geometry::tet_local; limit,
//   min_dihedral, min_height, fixed and cpu_max apply, nothing else above, `surface_tol` included); local only: `radius` (default 0.5, patch = cells with
//   a node this close to the seed), `ar_ceiling` (default 2 x limit: a cell over it is never traded for a dihedral or a height),
//   `max_rounds` (12), `max_patches` (64, per round), `patch_seconds` (600), `total_seconds` (5400, no new round after it),
//   `max_growth` (6, a patch that grows past this many times its cells is left as it was) and `matrix_density` (1000, the film phase:
//   its faces against other densities are the walls, its cells give a patch's size reference).
//   Local mode v2 keeps interfaces and free faces on a reference surface of the input: `local_surface_tol` (0.0002, how far an
//   interface may leave it), `boundary_tol` (default local_surface_tol, the same for free faces), `curve_max` (default
//   local_surface_tol, largest bulge of the smooth patch over a flat reference triangle), `feature_angle` (30 deg) and `boundary`
//   ("hold": free-face nodes are held; "slide": those not in `fixed` slide on the free reference surface). `surface_swap`
//   (default false) also swaps surface edges of bad cells when the two new surface triangles keep the geometry; on the two
//   pore8 restart meshes it left more bad cells (28 -> 111, 31 -> 41), so it is off.
#[derive(Debug, Clone, Deserialize)]
pub struct TetRepairParams {
    pub points: String,
    pub tets: String,
    pub density: String,
    pub fixed: String,
    #[serde(default)]
    pub layer: Option<String>,
    pub output_dir: String,
    #[serde(default = "default_limit")]
    pub limit: f64,
    #[serde(default = "default_sweeps")]
    pub sweeps: usize,
    #[serde(default)]
    pub wall_tol: f64,
    #[serde(default)]
    pub padding: Option<i64>,
    #[serde(default)]
    pub joint_tol: Option<f64>,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub cpu_max: Option<i32>,
    #[serde(default)]
    pub min_dihedral: Option<f64>,
    #[serde(default)]
    pub min_height: Option<f64>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default = "default_rings")]
    pub rings: usize,
    #[serde(default)]
    pub no_worse: bool,
    #[serde(default)]
    pub collapse: bool,
    #[serde(default)]
    pub collapse_tol: f64,
    #[serde(default)]
    pub split: bool,
    #[serde(default)]
    pub size: Option<String>,
    #[serde(default = "default_split_ratio")]
    pub split_ratio: f64,
    #[serde(default = "default_mode")]
    pub mode: String,
    #[serde(default)]
    pub domain: Option<String>,
    #[serde(default = "default_surface_tol")]
    pub surface_tol: f64,
    #[serde(default)]
    pub surface_collapse: bool,
    #[serde(default)]
    pub region_only: bool,
    #[serde(default)]
    pub coarsen_beta: f64,
    #[serde(default = "default_coarsen_gamma")]
    pub coarsen_gamma: f64,
    #[serde(default = "default_radius")]
    pub radius: f64,
    #[serde(default)]
    pub ar_ceiling: Option<f64>,
    #[serde(default = "default_max_rounds")]
    pub max_rounds: usize,
    #[serde(default = "default_max_patches")]
    pub max_patches: usize,
    #[serde(default = "default_patch_seconds")]
    pub patch_seconds: f64,
    #[serde(default = "default_total_seconds")]
    pub total_seconds: f64,
    #[serde(default = "default_max_growth")]
    pub max_growth: f64,
    #[serde(default = "default_matrix_density")]
    pub matrix_density: i64,
    #[serde(default)]
    pub local_surface_tol: Option<f64>,
    #[serde(default)]
    pub curve_max: Option<f64>,
    #[serde(default)]
    pub boundary_tol: Option<f64>,
    #[serde(default = "default_surface_swap")]
    pub surface_swap: bool,
    #[serde(default = "default_feature_angle")]
    pub feature_angle: f64,
    // local mode, free-face fold guard (off when fold_angle is absent or 0): matrix cells at a node of a free-surface edge whose two faces
    // differ by more than fold_angle (deg) must pass the thresholds tightened by fold_factor (default 0.6: AR <= 0.6 x limit, dihedral and
    // height >= threshold / 0.6), and free triangles there may leave the reference surface by fold_tol (default boundary_tol)
    #[serde(default)]
    pub fold_angle: Option<f64>,
    #[serde(default)]
    pub fold_factor: Option<f64>,
    #[serde(default)]
    pub fold_tol: Option<f64>,
    // local mode v3: `active_rings` (default 1; "patch" semantics with a large number): the clean-up of a patch only collapses short edges and moves
    // nodes within this many rings of cells of its bad cells; `rescue_rounds` (default 6; 0: the repair never adds a node);
    // `edge_ring` (default 7; 4: no edge removal beyond the 3-2 and 4-4 flips)
    #[serde(default)]
    pub active_rings: Option<usize>,
    #[serde(default)]
    pub rescue_rounds: Option<usize>,
    #[serde(default)]
    pub edge_ring: Option<usize>,
    // local mode v3: `seams` "move" (default) or "hold" (seam nodes fixed, as v2); `retry` (default true: a patch that removed bad cells may be seeded again)
    #[serde(default)]
    pub seams: Option<String>,
    #[serde(default)]
    pub retry: Option<bool>,
    #[serde(default = "default_boundary")]
    pub boundary: String,
}

// AI-FUNC-SUMMARY: Default local-mode feature angle in degrees (a reference node whose triangles turn more than this from its normal does not bend the smooth patch); returns 30; side effects: none.
fn default_feature_angle() -> f64 {
    30.0
}

// AI-FUNC-SUMMARY: Default local-mode treatment of free-face nodes; returns "hold"; side effects: none.
fn default_boundary() -> String {
    "hold".into()
}

// AI-FUNC-SUMMARY: Default local-mode patch radius; returns 0.5; side effects: none.
fn default_radius() -> f64 {
    0.5
}

// AI-FUNC-SUMMARY: Default local-mode number of rounds; returns 12; side effects: none.
fn default_max_rounds() -> usize {
    12
}

// AI-FUNC-SUMMARY: Default local-mode patches per round; returns 64; side effects: none.
fn default_max_patches() -> usize {
    64
}

// AI-FUNC-SUMMARY: Default local-mode time cap of one patch in seconds; returns 600; side effects: none.
fn default_patch_seconds() -> f64 {
    600.0
}

// AI-FUNC-SUMMARY: Default local-mode total time cap in seconds; returns 5400; side effects: none.
fn default_total_seconds() -> f64 {
    5400.0
}

// AI-FUNC-SUMMARY: Default local-mode growth cap of a patch; returns 6; side effects: none.
fn default_max_growth() -> f64 {
    6.0
}

// AI-FUNC-SUMMARY: Default local-mode matrix (film phase) density; returns 1000; side effects: none.
fn default_matrix_density() -> i64 {
    1000
}

// AI-FUNC-SUMMARY: Default longest new edge over the target size in smooth-mode coarsening; returns 1.6; side effects: none.
fn default_coarsen_gamma() -> f64 {
    1.6
}

// AI-FUNC-SUMMARY: Default repair mode; returns "flip"; side effects: none.
fn default_mode() -> String {
    "flip".into()
}

// AI-FUNC-SUMMARY: Default smooth-mode surface tolerance; returns 0.005; side effects: none.
fn default_surface_tol() -> f64 {
    0.005
}

// AI-FUNC-SUMMARY: Default ratio over the wanted size at which an edge is split; returns 1.5; side effects: none.
fn default_split_ratio() -> f64 {
    1.5
}

// AI-FUNC-SUMMARY: Default number of node-neighbour rings a region grows by; returns 1; side effects: none.
fn default_rings() -> usize {
    1
}

// AI-FUNC-SUMMARY: Default aspect-ratio limit; returns 10; side effects: none.
fn default_limit() -> f64 {
    10.0
}

// AI-FUNC-SUMMARY: Default number of flip sweeps per pass; returns 20; side effects: none.
fn default_sweeps() -> usize {
    20
}

// AI-FUNC-SUMMARY: Top-level YAML document for tet-repair: the `tet_repair` block; carries no behaviour.
#[derive(Debug, Clone, Deserialize)]
pub struct TetRepairConfig {
    pub tet_repair: TetRepairParams,
}

// AI-FUNC-SUMMARY: Default local-mode surface edge swap switch; returns false (measured 2026-11-12 on two real meshes: more bad cells with it than without); side effects: none.
fn default_surface_swap() -> bool {
    false
}
