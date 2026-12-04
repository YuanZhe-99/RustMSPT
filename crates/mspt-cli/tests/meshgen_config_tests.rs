//! G1-1 acceptance: the `mesh` subcommand config + parse-time rejects.
//!
//! Covers the frozen PLAN_mesh_generation §6.3 rejects (nonpositive domain,
//! t_sheet_factor >= t_layer_factor, eps_frac >= 0.5 * t_sheet_factor * h_min_frac,
//! duplicate component overrides) plus a run through S11.

use rustmspt::config::meshgen::{CoincidencePolicy, MeshGenConfig, MeshGenParams};
use rustmspt::io::save_stl;
use rustmspt::pipeline::meshgen::MeshGenPipeline;
use rustmspt::pipeline::Pipeline;
use rustmspt::types::{Mesh, Triangle, Vec3};

fn valid_minimal() -> MeshGenParams {
    // Same defaults as data/input/meshgen_config.yaml; built directly so the test
    // does not depend on a sample STL existing.
    let text = r#"
meshgen:
  inputs:
    - stl: data/input/particles.stl
  domain: { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }
  output: { vtu: data/output/mesh.vtu }
"#;
    let conf: MeshGenConfig = serde_yaml::from_str(text).unwrap();
    conf.meshgen
}

fn overrides(yaml_fragment: &str) -> MeshGenParams {
    // Fragment lines are top-level (e.g. "domain: { ... }"); indent each by two
    // spaces so they land under the `meshgen:` block.
    let indented: String = yaml_fragment
        .lines()
        .map(|l| format!("  {l}"))
        .collect::<Vec<_>>()
        .join("\n");
    let text = format!(
        "meshgen:\n  inputs:\n    - stl: data/input/particles.stl\n  domain: {{ min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }}\n  output: {{ vtu: data/output/mesh.vtu }}\n{indented}\n"
    );
    let conf: MeshGenConfig = serde_yaml::from_str(&text).unwrap();
    conf.meshgen
}

#[test]
fn example_config_loads_and_validates() {
    let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/input/meshgen_config.yaml")).unwrap();
    let conf: MeshGenConfig = serde_yaml::from_str(&text).unwrap();
    conf.meshgen.validate().expect("example config is valid");
}

#[test]
fn defaults_applied_and_valid() {
    let p = valid_minimal();
    p.validate().unwrap();
    assert_eq!(p.sizing.h_max_frac, 0.05);
    assert_eq!(p.sizing.h_min_frac, 0.002);
    assert_eq!(p.gaps.t_layer_factor, 1.0);
    assert_eq!(p.gaps.t_sheet_factor, 0.2);
    assert_eq!(p.envelope.eps_frac, 1.0e-4);
    assert!(matches!(
        p.repair.level,
        rustmspt::config::meshgen::RepairLevel::Conservative
    ));
    assert!(matches!(
        p.snapshots,
        rustmspt::config::meshgen::SnapshotMode::Key
    ));
    assert!(matches!(
        p.materials.unmapped,
        rustmspt::config::meshgen::UnmappedPolicy::Error
    ));
    assert_eq!(p.coincidence, CoincidencePolicy::Merge);
}

#[test]
fn coincidence_modes_parse_merge_reject_and_warn() {
    for (text, expected) in [
        ("merge", CoincidencePolicy::Merge),
        ("reject", CoincidencePolicy::Reject),
        ("warn", CoincidencePolicy::Warn),
    ] {
        let p = overrides(&format!("coincidence: {text}\n"));
        assert_eq!(p.coincidence, expected);
        p.validate().unwrap();
    }
}

// Unranked inputs must share one priority. Defaulting to the file index instead made every
// overlap a different-priority overlap, so R-A4 replaced the later body and R-A3 - the
// same-priority branch of SPEC_meshgen_geometry §9.2 - became unreachable from any config.
#[test]
fn resolved_priority_defaults_to_zero_for_every_input() {
    let text = "meshgen:
  inputs:
    - stl: a.stl
    - stl: b.stl
    - stl: c.stl
      priority: 2
  domain: { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }
  output: { vtu: data/output/mesh.vtu }
";
    let conf: MeshGenConfig = serde_yaml::from_str(text).unwrap();
    let p = conf.meshgen;
    let priorities: Vec<i64> = p.inputs.iter().map(|x| x.resolved_priority()).collect();
    assert_eq!(priorities, vec![0, 0, 2], "file order must not imply rank");
}

#[test]
fn rejects_nonpositive_domain() {
    let text = "meshgen:\n  inputs:\n    - stl: data/input/particles.stl\n  domain: { min: [0.0, 0.0, 0.0], max: [0.5, 0.0, 1.0] }\n  output: { vtu: data/output/mesh.vtu }\n";
    let p = serde_yaml::from_str::<MeshGenConfig>(text).unwrap().meshgen;
    let err = p.validate().unwrap_err().to_string();
    assert!(err.contains("nonpositive on axis"), "{err}");
    assert!(err.contains("axis 1"), "{err}");
}

#[test]
fn rejects_t_sheet_not_less_than_t_layer() {
    let p = overrides("gaps: { t_layer_factor: 1.0, t_sheet_factor: 1.0 }\n");
    let err = p.validate().unwrap_err().to_string();
    assert!(
        err.contains("t_sheet_factor") && err.contains("t_layer_factor"),
        "{err}"
    );
}

#[test]
fn rejects_eps_too_large() {
    let p = overrides("envelope: { eps_frac: 1.0e-3 }\n");
    let err = p.validate().unwrap_err().to_string();
    assert!(
        err.contains("eps_frac") && err.contains("load-bearing"),
        "{err}"
    );
}

// The R-A3 premise: two inputs at one priority must be *accepted*, because their overlap is
// meant to be preserved and carry both X. This was rejected as a "duplicate component
// override" until 2026-08-07, which is why no shipped mesh ever had a multi-X region key.
#[test]
fn accepts_equal_input_priorities() {
    let text = "meshgen:
  inputs:
    - stl: a.stl
      priority: 5
    - stl: b.stl
      priority: 5
  domain: { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }
  output: { vtu: data/output/mesh.vtu }
";
    let p = serde_yaml::from_str::<MeshGenConfig>(text).unwrap().meshgen;
    p.validate().expect("equal priorities are R-A3, not an error");
}

#[test]
fn rejects_negative_priority() {
    let text = "meshgen:
  inputs:
    - stl: a.stl
      priority: -1
  domain: { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }
  output: { vtu: data/output/mesh.vtu }
";
    let p = serde_yaml::from_str::<MeshGenConfig>(text).unwrap().meshgen;
    let err = p.validate().unwrap_err().to_string();
    assert!(err.contains("priority must be >= 0"), "{err}");
}

#[test]
fn rejects_duplicate_material_component_overrides() {
    let p = overrides("materials:\n  by_component: { 1: steel, 1: aluminium }\n");
    let err = p.validate().unwrap_err().to_string();
    assert!(
        err.contains("by_component") && err.contains("component 1"),
        "{err}"
    );
}

#[test]
fn rejects_empty_inputs() {
    let text = "meshgen:\n  inputs: []\n  domain: { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }\n  output: { vtu: data/output/mesh.vtu }\n";
    let p = serde_yaml::from_str::<MeshGenConfig>(text).unwrap().meshgen;
    let err = p.validate().unwrap_err().to_string();
    assert!(err.contains("at least one"), "{err}");
}

#[test]
fn rejects_wrong_domain_arity() {
    let text = "meshgen:\n  inputs:\n    - stl: data/input/particles.stl\n  domain: { min: [0.0, 0.0], max: [1.0, 1.0, 1.0] }\n  output: { vtu: data/output/mesh.vtu }\n";
    let p = serde_yaml::from_str::<MeshGenConfig>(text).unwrap().meshgen;
    let err = p.validate().unwrap_err().to_string();
    assert!(err.contains("3-component"), "{err}");
}

#[test]
fn kebab_case_unmapped_policy_parses() {
    let p = overrides("materials: { unmapped: elset-only }\n");
    p.validate().unwrap();
    assert!(matches!(
        p.materials.unmapped,
        rustmspt::config::meshgen::UnmappedPolicy::ElsetOnly
    ));
}

#[test]
fn pipeline_validates_and_exports_through_s11() {
    let temp = tempfile::tempdir().unwrap();
    let stl = temp.path().join("triangle.stl");
    let output = temp.path().join("mesh.vtu");
    save_stl(
        &stl,
        &Mesh {
            vertices: vec![
                Vec3::new(0.1, 0.1, 0.5),
                Vec3::new(0.9, 0.1, 0.5),
                Vec3::new(0.5, 0.9, 0.5),
            ],
            faces: vec![Triangle { a: 0, b: 1, c: 2 }],
        },
        "triangle",
    )
    .unwrap();
    let text = format!(
        "meshgen:\n  inputs:\n    - stl: {}\n  domain: {{ min: [0,0,0], max: [1,1,1] }}\n  output: {{ vtu: {} }}\n",
        stl.display(),
        output.display(),
    );
    let conf: MeshGenConfig = serde_yaml::from_str(&text).unwrap();
    // Plan M-6.2: a valid config runs to S11 and writes the exported mesh and its INP.
    MeshGenPipeline { config: conf }.run().unwrap();
    for exported in ["mesh.vtu", "mesh_contract.vtu", "mesh.inp"] {
        assert!(temp.path().join(exported).exists(), "{exported} missing");
    }
}

#[test]
fn pipeline_rejects_missing_input_stl() {
    let text = "meshgen:
  inputs:
    - stl: data/input/__does_not_exist__.stl
  domain: { min: [0,0,0], max: [1,1,1] }
  output: { vtu: data/output/mesh.vtu }
";
    let conf: MeshGenConfig = serde_yaml::from_str(text).unwrap();
    let err = MeshGenPipeline { config: conf }.run().unwrap_err();
    assert!(err.to_string().contains("failed to read STL"), "{}", err);
}

// --- plan M-1.8: resolution as a background and a maximum level --------------------------

fn ladder(fragment: &str, zmax: f64) -> Result<rustmspt::config::meshgen::Resolution, String> {
    let text = format!(
        "meshgen:\n  inputs:\n    - stl: data/input/particles.stl\n  domain: {{ min: [0.0, 0.0, 0.0], max: [1.0, 1.0, {zmax}] }}\n  output: {{ vtu: data/output/mesh.vtu }}\n  sizing:\n{fragment}\n"
    );
    let conf: MeshGenConfig = serde_yaml::from_str(&text).map_err(|e| e.to_string())?;
    conf.meshgen.validate().map_err(|e| e.to_string())?;
    conf.meshgen.resolution().map_err(|e| e.to_string())
}

#[test]
fn a_consistent_background_triple_is_realised_exactly() {
    let r = ladder("    background: {cells: [20, 20, 12]}\n    max_level: 1", 0.6).unwrap();
    let l = r.ladder.unwrap();
    assert_eq!(l.counts, [20, 20, 12]);
    assert!(l.overhang.iter().all(|o| o.abs() < 1e-12), "{:?}", l.overhang);
    assert_eq!(l.level, 1);
    assert_eq!(l.root_level, 5, "20 cells need a 32-cell root");
    assert!((l.h_bg - 0.05).abs() < 1e-15);
    assert!((r.h_min_frac * 2.0 - r.h_max_frac).abs() < 1e-15);
}

#[test]
fn any_triple_is_realised_by_stretching_an_axis() {
    // Plan M-6.2: [20, 20, 10] on a 1 x 1 x 0.6 domain used to be refused (no cubic cell gives
    // it); each axis is now stretched so its cells tile the extent, the longest cell being h_bg.
    let l = ladder("    background: {cells: [20, 20, 10]}\n    max_level: 1", 0.6).unwrap().ladder.unwrap();
    assert_eq!(l.counts, [20, 20, 10]);
    assert!((l.h_bg - 0.06).abs() < 1e-15, "the longest cell is 0.6 / 10, got {}", l.h_bg);
}

#[test]
fn level_zero_is_a_uniform_lattice_and_is_legal() {
    let r = ladder("    background: {cells: 20}\n    max_level: 0", 1.0).unwrap();
    assert_eq!(r.h_max_frac, r.h_min_frac);
    assert_eq!(r.ladder.unwrap().counts, [20, 20, 20]);
}

#[test]
fn seventeen_cells_are_not_rounded_to_a_power_of_two() {
    let l = ladder("    background: {cells: 17}\n    max_level: 2", 1.0).unwrap().ladder.unwrap();
    assert_eq!(l.counts, [17, 17, 17]);
    assert_eq!(l.root_level, 5);
    assert!((l.h_bg - 1.0 / 17.0).abs() < 1e-15);
}

#[test]
fn the_ladder_rejects_what_it_cannot_honour() {
    // both forms of one resolution
    let e = ladder("    h_max_frac: 0.05\n    background: {cells: 20}\n    max_level: 1", 1.0).unwrap_err();
    assert!(e.contains("give one"), "{e}");
    // one half only, and a word that is not `auto`
    assert!(ladder("    background: {cells: 20}", 1.0).unwrap_err().contains("only one"));
    assert!(ladder("    background: automatic\n    max_level: 2", 1.0).unwrap_err().contains("only word"));
    assert!(ladder("    background: {cells: 20}\n    max_level: deep", 1.0).unwrap_err().contains("only word"));
    // the level cap
    assert!(ladder("    background: {cells: 20}\n    max_level: 13", 1.0).unwrap_err().contains("cap"));
    // two background forms at once
    assert!(ladder("    background: {cells: 20, size: 0.05}\n    max_level: 1", 1.0).unwrap_err().contains("exactly one"));
    // the envelope rule, on the realised finest edge: eps_frac must stay under 0.5 * 0.2 * h_min
    let text = "meshgen:\n  inputs:\n    - stl: data/input/particles.stl\n  domain: { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }\n  output: { vtu: data/output/mesh.vtu }\n  sizing:\n    background: {cells: 20}\n    max_level: 12\n";
    let conf: MeshGenConfig = serde_yaml::from_str(text).unwrap();
    assert!(conf.meshgen.validate().unwrap_err().to_string().contains("eps_frac"));
}

#[test]
fn auto_is_the_far_field_background_and_two_levels() {
    // Plan LS-5, first version: `background: auto` is 0.05 of the diagonal fitted to the box,
    // `max_level: auto` is 2; either may be stated with the other given.
    let both = ladder("    background: auto\n    max_level: auto", 1.0).unwrap();
    let l = both.ladder.unwrap();
    assert!(l.background_auto && l.level_auto);
    assert_eq!(l.level, 2);
    let diag = 3.0f64.sqrt();
    assert_eq!(l.counts, [12, 12, 12], "ceil(1 / (0.05 * sqrt 3)) = 12");
    assert!((l.h_bg - 0.05 * diag).abs() < 1e-15);
    assert!((both.h_min_frac * 4.0 - both.h_max_frac).abs() < 1e-15);
    let mixed = ladder("    background: {cells: 8}\n    max_level: auto", 1.0).unwrap().ladder.unwrap();
    assert!(!mixed.background_auto && mixed.level_auto && mixed.level == 2);
    assert_eq!(mixed.counts, [8, 8, 8]);
    let other = ladder("    background: auto\n    max_level: 0", 1.0).unwrap().ladder.unwrap();
    assert!(other.background_auto && !other.level_auto && other.level == 0);
    // an input's `auto` level follows the global one
    let text = "meshgen:\n  inputs:\n    - stl: data/input/particles.stl\n      max_level: auto\n  domain: { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }\n  output: { vtu: data/output/mesh.vtu }\n  sizing:\n    background: auto\n    max_level: 1\n";
    let conf: MeshGenConfig = serde_yaml::from_str(text).unwrap();
    conf.meshgen.validate().unwrap();
    assert_eq!(conf.meshgen.resolution().unwrap().ladder.unwrap().input_levels, vec![1]);
}

#[test]
fn an_input_level_above_the_global_one_is_rejected() {
    let text = "meshgen:\n  inputs:\n    - stl: data/input/particles.stl\n      max_level: 3\n  domain: { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }\n  output: { vtu: data/output/mesh.vtu }\n  sizing:\n    background: {cells: 20}\n    max_level: 2\n";
    let conf: MeshGenConfig = serde_yaml::from_str(text).unwrap();
    assert!(conf.meshgen.validate().unwrap_err().to_string().contains("exceeds"));
}

#[test]
fn without_the_new_keys_the_fractions_resolve_unchanged() {
    let p = valid_minimal();
    let r = p.resolution().unwrap();
    assert!(r.ladder.is_none());
    assert_eq!((r.h_max_frac, r.h_min_frac), (0.05, 0.002));
}

#[test]
fn an_input_level_below_the_global_one_is_accepted_and_recorded() {
    let text = "meshgen:\n  inputs:\n    - stl: a.stl\n      max_level: 0\n    - stl: b.stl\n  domain: { min: [0.0, 0.0, 0.0], max: [1.0, 1.0, 1.0] }\n  output: { vtu: data/output/mesh.vtu }\n  sizing:\n    background: {cells: 16}\n    max_level: 2\n";
    let conf: MeshGenConfig = serde_yaml::from_str(text).unwrap();
    conf.meshgen.validate().unwrap();
    let l = conf.meshgen.resolution().unwrap().ladder.unwrap();
    assert_eq!(l.input_levels, vec![0, 2]);
}

// AI-FUNC-SUMMARY: `fidelity` defaults to exact, parses approximate with a tolerance, and refuses a tolerance outside (0, 0.1) (plan M-4.5b); returns nothing; side effects: none.
#[test]
fn fidelity_defaults_to_exact_and_validates_its_tolerance() {
    use rustmspt::config::meshgen::FidelityMode;
    let p = valid_minimal();
    assert_eq!(p.fidelity.mode, FidelityMode::Exact);
    assert!(p.validate().is_ok());
    let p = overrides("fidelity: { mode: approximate, tolerance_frac: 0.002 }");
    assert_eq!(p.fidelity.mode, FidelityMode::Approximate);
    assert_eq!(p.fidelity.tolerance_frac, 0.002);
    assert!(p.validate().is_ok());
    assert!(overrides("fidelity: { mode: approximate, tolerance_frac: 0.0 }").validate().is_err());
    assert!(overrides("fidelity: { mode: approximate, tolerance_frac: 0.5 }").validate().is_err());
}

// --- plan LS-1: one worker budget, resource limits, the proposed profile -------------------

#[test]
fn a_misspelled_top_level_key_is_refused() {
    let text = "meshgen:\n  inputs:\n    - stl: data/input/particles.stl\n  domain: { min: [0,0,0], max: [1,1,1] }\n  output: { vtu: data/output/mesh.vtu }\n  resoures: { max_tets: 10 }\n";
    let err = serde_yaml::from_str::<MeshGenConfig>(text).unwrap_err().to_string();
    assert!(err.contains("resoures"), "{err}");
    let text = "meshgen:\n  inputs:\n    - stl: data/input/particles.stl\n  domain: { min: [0,0,0], max: [1,1,1] }\n  output: { vtu: data/output/mesh.vtu }\n  resources: { max_tet: 10 }\n";
    let err = serde_yaml::from_str::<MeshGenConfig>(text).unwrap_err().to_string();
    assert!(err.contains("max_tet"), "{err}");
}

#[test]
fn cpu_max_and_enforced_limits_validate() {
    let p = overrides("cpu_max: 2\nresources: { max_tets: 1000, max_leaf_cells: 5000, max_background_cells: 64, max_adaptation_rounds: 0, max_quality_passes: 0, memory_limit_mb: 512 }\n");
    p.validate().unwrap();
    assert_eq!(p.cpu_max, Some(2));
    assert_eq!(p.resources.max_tets, Some(1000));
    overrides("cpu_max: -1\n").validate().unwrap();
    let err = overrides("cpu_max: 0\n").validate().unwrap_err().to_string();
    assert!(err.contains("cpu_max"), "{err}");
    let err = overrides("resources: { max_tets: 0 }\n").validate().unwrap_err().to_string();
    assert!(err.contains("max_tets"), "{err}");
}

#[test]
fn a_limit_nothing_enforces_and_the_proposed_profile_are_refused() {
    for fragment in [
        "resources: { max_steiner_per_cell: 64 }\n",
        "resources: { max_plc_attempts_per_cell: 3 }\n",
        "resources: { max_certificate_subtriangles: 1000000 }\n",
    ] {
        let err = overrides(fragment).validate().unwrap_err().to_string();
        assert!(err.contains("not implemented"), "{fragment}: {err}");
    }
    // The profile itself is experimental and accepted (LS-2); its volume bound needs it.
    overrides("fidelity: { strategy: feature_envelope, volume_error_rel: 0.02 }\n").validate().unwrap();
    let err = overrides("fidelity: { volume_error_rel: 0.01 }\n").validate().unwrap_err().to_string();
    assert!(err.contains("volume_error_rel"), "{err}");
    let err = overrides("fidelity: { strategy: feature_envelope, volume_error_rel: 1.5 }\n").validate().unwrap_err().to_string();
    assert!(err.contains("volume_error_rel"), "{err}");
}

#[test]
fn a_run_over_its_tet_budget_delivers_nothing() {
    let temp = tempfile::tempdir().unwrap();
    let stl = temp.path().join("triangle.stl");
    let output = temp.path().join("mesh.vtu");
    save_stl(
        &stl,
        &Mesh {
            vertices: vec![Vec3::new(0.1, 0.1, 0.5), Vec3::new(0.9, 0.1, 0.5), Vec3::new(0.5, 0.9, 0.5)],
            faces: vec![Triangle { a: 0, b: 1, c: 2 }],
        },
        "triangle",
    )
    .unwrap();
    let text = format!(
        "meshgen:\n  inputs:\n    - stl: {}\n  domain: {{ min: [0,0,0], max: [1,1,1] }}\n  cpu_max: 1\n  resources: {{ max_tets: 10 }}\n  output: {{ vtu: {} }}\n",
        stl.display(),
        output.display(),
    );
    let conf: MeshGenConfig = serde_yaml::from_str(&text).unwrap();
    let err = MeshGenPipeline { config: conf }.run().unwrap_err().to_string();
    assert!(err.contains("budget_exceeded") && err.contains("max_tets"), "{err}");
    assert!(!output.exists(), "a refused run must not deliver a mesh");
}

#[test]
fn a_background_over_its_budget_is_refused_before_meshing() {
    let text = "meshgen:\n  inputs:\n    - stl: data/input/__does_not_exist__.stl\n  domain: { min: [0,0,0], max: [1,1,1] }\n  sizing: { background: { cells: 24 }, max_level: 1 }\n  resources: { max_background_cells: 1000 }\n  output: { vtu: data/output/mesh.vtu }\n";
    let conf: MeshGenConfig = serde_yaml::from_str(text).unwrap();
    let err = MeshGenPipeline { config: conf }.run().unwrap_err().to_string();
    assert!(err.contains("budget_exceeded") && err.contains("13824"), "{err}");
}

// --- plan GK-3: the determinism gate inside `cargo test` --------------------------------------

/// R-P2 as a test rather than a matrix script: the same case meshed on two workers and on every
/// worker (`meshgen.cpu_max`) gives contract documents `[V11]` strict compare finds identical -
/// every point bit for bit, every cell and array. a3 crosses a cube and a sphere, so S8's
/// escalated cells (§7.4, the facet-split fan) are on the path, coarse enough to run in seconds.
/// Two workers rather than one: a different worker count is the property, and one worker took
/// 25 s of the test's 30.
#[test]
fn two_workers_and_many_mesh_identically() {
    use rustmspt::io::vtu::load_vtu;
    use rustmspt::meshgen::verify::{compare_report, CompareMode};
    let temp = tempfile::tempdir().unwrap();
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/fixtures/meshgen/acceptance");
    let run = |cpu: i32| {
        let out = temp.path().join(format!("a3_{}.vtu", if cpu == 2 { "two" } else { "many" }));
        let text = format!(
            "meshgen:\n  inputs:\n    - stl: {}\n    - stl: {}\n  domain: {{ min: [0,0,0], max: [1,1,1] }}\n  cpu_max: {cpu}\n  sizing: {{ h_max_frac: 0.15, h_min_frac: 0.05 }}\n  snapshots: none\n  output: {{ vtu: {} }}\n",
            here.join("a3_cube.stl").display(),
            here.join("a3_sphere.stl").display(),
            out.display(),
        );
        let conf: MeshGenConfig = serde_yaml::from_str(&text).unwrap();
        MeshGenPipeline { config: conf }.run().unwrap();
        let contract = out.with_file_name(format!("{}_contract.vtu", out.file_stem().unwrap().to_string_lossy()));
        let mut doc = load_vtu(&contract).unwrap();
        // The config hash names the run (it covers cpu_max), not the mesh.
        doc.field_data.retain(|a| a.name != "ConfigHash");
        doc
    };
    let (one, many) = (run(2), run(-1));
    let report = compare_report(&one, &many, Some(CompareMode::Strict), 64);
    assert_eq!(report.sections[0].status, rustmspt::meshgen::verify::CheckStatus::Pass, "{:?}", report.sections[0].items);
    assert!(one.types.iter().filter(|t| **t == rustmspt::io::vtu::VTK_TETRA).count() > 1000);
}
