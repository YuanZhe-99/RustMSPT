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
