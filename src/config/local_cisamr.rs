use serde::Deserialize;

// AI-FUNC-SUMMARY:
// Purpose: YAML parameters for the `local-cisamr` subcommand (`mode: y_cavity`, `mode: fill_shell`, or `mode: conform_layer`).
// Notes: Arrays are little-endian .npy files.
//   In `y_cavity` mode: reads `points` (n,3 f64), `tets` (m,4 int), `sheet_points` (ns,3 f64), `sheet_faces` (ms,3 int),
//   and optional `curve_points` / `curve_segments`; writes `sub_points.npy`, `sub_tets.npy`, `block_cells.npy`,
//   `stitch_fixed.npy`, `stitch_global.npy`, `outer_kept_cells.npy`, and `report.json` into `output_dir`.
//   In `fill_shell` mode: reads `points` (n,3 f64), `outer_faces` (k,3 int), optional `inner_faces` (l,3 int),
//   and optional `extra_nodes` (1D int Steiner indices into `points`);
//   writes `fill_tets.npy` and `report.json` into `output_dir`.
#[derive(Debug, Clone, Deserialize)]
pub struct LocalCisamrParams {
    #[serde(default = "default_mode")]
    pub mode: String,
    pub points: String,
    pub output_dir: String,
    #[serde(default)]
    pub tets: Option<String>,
    #[serde(default)]
    pub sheet_points: Option<String>,
    #[serde(default)]
    pub sheet_faces: Option<String>,
    #[serde(default)]
    pub curve_points: Option<String>,
    #[serde(default)]
    pub curve_segments: Option<String>,
    #[serde(default)]
    pub outer_faces: Option<String>,
    #[serde(default)]
    pub inner_faces: Option<String>,
    #[serde(default)]
    pub extra_nodes: Option<String>,
    #[serde(default)]
    pub cut_faces: Option<String>,
    #[serde(default)]
    pub fixed_nodes: Option<String>,
    #[serde(default)]
    pub fold_points: Option<String>,
    #[serde(default)]
    pub fold_segments: Option<String>,
    #[serde(default = "default_h")]
    pub h: f64,
    #[serde(default = "default_ring")]
    pub ring: f64,
    #[serde(default)]
    pub margin: Option<f64>,
    #[serde(default = "default_buf_um")]
    pub buf_um: f64,
    #[serde(default)]
    pub rounds: Option<usize>,
    #[serde(default)]
    pub smooth_iters: Option<usize>,
    #[serde(default)]
    pub max_ar: Option<f64>,
    #[serde(default)]
    pub min_dihedral: Option<f64>,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub allow_missing: bool,
    #[serde(default)]
    pub cpu_max: Option<i32>,
}

fn default_mode() -> String {
    "y_cavity".into()
}
fn default_h() -> f64 {
    0.75
}
fn default_ring() -> f64 {
    1.6
}
fn default_buf_um() -> f64 {
    2.0
}

// AI-FUNC-SUMMARY: Top-level YAML document for `local-cisamr`; carries no behaviour.
#[derive(Debug, Clone, Deserialize)]
pub struct LocalCisamrConfig {
    pub local_cisamr: LocalCisamrParams,
}
