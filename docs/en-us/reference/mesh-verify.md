# Mesh Verification — the Check Catalog and the `mesh-verify` Pipeline

Reference for the verification slice of the mesh-generation tooling phase
(`PLAN_mesh_generation.md` phase GA, subtask GA-2): the exact-predicate and
element-quality primitives (`src/meshgen/predicates.rs`), the check catalog
(`src/meshgen/verify.rs`), and the `mesh-verify` subcommand
(`src/pipeline/mesh_verify.rs`, `src/config/mesh_verify.rs`).

The authoritative contract is [`SPEC_meshgen_contracts.md`](../../specs/SPEC_meshgen_contracts.md)
§4 (catalog, severities, gates) and §4.1 (JSON schema). Check codes and the JSON
shape are frozen: tests assert on them.

## Index

| Item | Source | Summary |
|---|---|---|
| `orient3d` | `src/meshgen/predicates.rs:843` | Exact-sign tetrahedron orientation `det[b-a, c-a, d-a]`; the **only** place `robust::orient3d`'s opposite sign convention is negated (Rule N10). |
| `tet_signed_volume` | `src/meshgen/predicates.rs:853` | `orient3d/6`; positive for a positively oriented tet. |
| `orient3d_sign_test` | `src/meshgen/predicates.rs:858` | Reference case pinning the orientation convention; a unit tet must be positive. |
| `TetQuality` | `src/meshgen/predicates.rs:874` | Volume, aspect ratio, radius ratio, min/max dihedral (degrees **and** cosine), scaled Jacobian, min altitude. |
| `verify_with_effective` / `EffectiveInput` / `check_effective` | `src/meshgen/verify.rs`, `src/pipeline/mesh_verify.rs` | Contracts §5.1, plan LS-3: a feature-envelope run freezes `G_eff` beside the delivered mesh as `<stem>_effective.stl` (model units, `snapshot::sibling_path`) and stamps its SHA-256 (`EffectiveSurfaceSha256`, 64 hex bytes) and invariant M1's weld quantum (`EffectiveWeld`) on the stage-11 document. `mesh_verify.effective_surface:` supplies it; `verify_file` hashes it and calls `verify_with_effective` (`verify_with_options` is that with None). [V13] then FAILs when it is missing (`V13.effective_missing`) or hashes differently (`V13.effective_mismatch`), and certifies every material-boundary face within the larger of 2q and `interface_on_surface_frac` of its longest edge - q the stamped weld quantum (S8's coplanar merge allows 2q, since a merged facet's vertices and member triangles each lie within q of the seed plane), the edge share the exact profile's own containment width, so this check is never stricter than exact P3 (a7a, nothing simplified, failed 37 faces at 2q alone) (budget 2^20; `effective_faces_on/off`, `effective_off_corner_max`, `effective_off_sag_max`, `effective_off_plc_path_<k>`, `V13.effective_off`, `V13.effective_off_face`). a1 at 2.5e-3: at q, 19 of 4,276 faces failed (17 from §7.4-meshed cells, 2 facet-split fan, corners within 3e-9); at the derived 2q all 4,276 are on it and `[V13]` PASSes. |
| `check_reference` | `src/meshgen/verify.rs` | Numerics §6A checked independently: a feature-envelope run also freezes `G_ref` as `<stem>_reference.stl` (as S2b left it, model units) and stamps `ReferenceSurfaceSha256`; `mesh_verify.reference_surface:` supplies it. Not supplied or a different hash FAILs (`V13.reference_missing`, `V13.reference_mismatch`); supplied, every effective triangle is certified within `FidelityDelta` of the reference and every reference triangle within it of the effective surface (budget 2^16), recomputed from the files, so a defect in the simplifier's per-face sources cannot pass (`V13.reference_bound`, `reference_*_rejected/unknown`). a1 at 2.5e-3: both ways certified, `[V13]` PASS. |
| `check_envelope` / `TriIndex::within` | `src/meshgen/verify.rs` | Contracts §5.1 / plan LS-3: under the feature-envelope profile (`FidelityProfile` = 1 and `FidelityDelta` in model units, stamped by the pipeline on the stage-11 document), [V13]'s exact rows are reported as INFO and the gate is a two-sided certificate (`certify_triangle`, budget 4,096): every material-boundary face against its component's input nearby, and every input facet visible whole (inside or on the domain box, not in a box plane, in no closed body of strictly higher precedence) against its component's boundary nearby. Rejected or UNKNOWN fails (`V13.envelope_face`, `V13.envelope_input`); a partly visible facet is counted (`envelope_inputs_unchecked`) and holds the section at WARN; a profile claimed without a positive bound fails (`V13.envelope_unstated`). a1 and a4 at 2.5e-3: every face and facet certified, `[V13]` PASS. `[V5]` still measures against the input. `[V5]` is profile-aware too: under the feature envelope the interface-distance gate is `abs_distance_max <= FidelityDelta` (`V5.interface_off_envelope`) instead of 2 % of a local edge, and a cell whose centroid lies within the bound of the input on the other side of its label is not mis- or over-attributed but counted as `side_ambiguous_within_envelope` (a1: 105). a1 at 2.5e-3 then warns on `[V4]` only. An input facet crossing the domain box is clipped to it (`clip_to_box`, Sutherland-Hodgman on the six planes, fanned) and its inside part certified (input facets at a verification budget of 2^20: a7a's 0.56-wide plate facets against 0.01 faces were UNKNOWN at 4,096); only one partly inside a body of higher precedence stays `envelope_inputs_unchecked` (a12: 0 unchecked). The reverse test counts tagged interface faces as covering (a16's coincident cubes and a14b's sheet: FAIL -> PASS) and leaves facets buried in their own component's union out, as the exact test does (wholly buried: not expected; partly: unchecked). |
| `tet_quality` | `src/meshgen/predicates.rs:893` | Compute [V4] metrics for one tet; `max_dihedral_cos` lets angle gates stay algebraic (no `acos` in a decision path). |
| `node_key` | `src/meshgen/predicates.rs:1012` | Quantized integer node key on a scale-relative grid; equal keys mean the same node. |
| `Severity` | `src/meshgen/verify.rs:21` | `Info < Warn < Fail`, with the contract spellings used in the log and JSON. |
| `CheckStatus` | `src/meshgen/verify.rs:40` | Per-section outcome: `PASS`/`WARN`/`FAIL`/`SKIPPED`; a skip always carries a reason. |
| `VerifyItem` | `src/meshgen/verify.rs:63` | One finding: severity, stable `code`, message, point/cell ids and coordinates (consumed by `mesh-render --highlight-from`). |
| `VerifySection` | `src/meshgen/verify.rs:88` | One catalog entry: status, named metrics, the **uncapped** `fail_count`/`warn_count`/`info_count` and `fired` code set, and a capped item list (`items_truncated`). `push` counts every finding and keeps only the `cap` most severe (contracts §4.3); `finish` sorts them into the contract order. |
| `VerifyGates` | `src/meshgen/verify.rs:200` | Configurable thresholds; all length tolerances are fractions of the bbox diagonal, so gates are scale-invariant. |
| `VerifyReport` | `src/meshgen/verify.rs:254` | Full result plus metadata echo; `passed`, `exit_code`, `fired_codes`, `section` accessors. |
| `VerifyOptions` | `src/meshgen/verify.rs:769` | Out-of-document verifier inputs: `expected_stage` (parsed from a snapshot filename) for the [V12] cross-check, `delivered` (hold the file to the domain box whatever its `StageIndex`, contracts §4.4), and the [V5]/[V13] `surfaces`. |
| `verify` | `src/meshgen/verify.rs:798` | Run the catalog over a contract or external VTU; returns one section per entry in contract order. |
| `verify_with_options` | `src/meshgen/verify.rs:809` | `verify` with out-of-document options; surface stages s00-s03 skip volume-only [V7]/[V8]/[V13]. |
| `BoundaryFace` | `src/meshgen/verify.rs:4135` | One material-boundary face as [V13] measures it: area, local edge length, mean/max \|distance\| and **signed** offset to the component's surface. |
| `FidelityAcc` | `src/meshgen/verify.rs:4167` | [V13]'s per-component accumulator; every sum is area-weighted so a coarse face cannot outvote a fine one by being counted once. |
| `absorb` | `src/meshgen/verify.rs:4184` | Fold one `BoundaryFace` into a `FidelityAcc`. |
| `check_v13` | `src/meshgen/verify.rs:4238` | [V13] interface fidelity: the material boundary read off the volume (region set vs region set, tags never consulted) and measured against the input surface. |
| `strict_domain_box` | `src/meshgen/verify.rs:1343` | [V3]'s two box conditions a free-face test cannot see: every used node inside `[DomainMin, DomainMax]` (`V3.outside_domain`) and the tets' volume equal to the box's (`V3.box_volume`). Runs wherever the pre-trim hull relaxation is not admitted. |
| `ContractStrength` / `contract_strength` | `src/meshgen/contract.rs:13/74` | §4.2's validation strength, chosen from the metadata alone: geometry-only (no `SchemaVersion`), primary volume (tets only with `region_key`), mixed contract (everything else that declares `SchemaVersion = 1`). |
| `validate_contract` | `src/meshgen/contract.rs:169` | Validate a document at that strength; returns every violated rule (`presence`, `type`, `counts`, `sentinel`, `key_range`, `set_offsets`, `table_length`, `component`, `sheet_volume`, `orientation_length`, `side_elems`, `cell_kind`, `cell_type`). [V12] reports each as a `V12.contract` FAIL. |
| `report_to_json` | `src/meshgen/verify.rs:2603` | Serialize the frozen JSON report (hand-rolled; the project carries no JSON dependency). |
| `report_to_log` | `src/meshgen/verify.rs:2712` | Sectioned human log with a `[PASS]/[WARN]/[FAIL]/[SKIP]` line per check and a summary. |
| `annotate` | `src/meshgen/verify.rs:2774` | Copy of the document carrying the quality arrays plus the `verify_flags` bitmask (bit *k* = `[V(k+1)]`). |
| `VerifyGateParams`/`MeshVerifyParams`/`MeshVerifyConfig` | `src/config/mesh_verify.rs:8` | The `mesh_verify:` YAML block: input, report/json/annotate destinations, gate overrides. |
| `gates_from_config` | `src/pipeline/mesh_verify.rs:21` | Overlay YAML overrides onto the contract defaults. |
| `verify_file` | `src/pipeline/mesh_verify.rs:53` | Load → validate → verify → write log/JSON/annotated VTU; returns the report. `delivered` (from the YAML `delivered: true`) sets `VerifyOptions::delivered`. |
| `MeshVerifyPipeline` | `src/pipeline/mesh_verify.rs:12` | The `mesh-verify` subcommand; returns an error (nonzero exit) when a gate fails. |

## What runs today

The catalog always reports **all thirteen** sections. Checks that need data the
document does not carry report `SKIPPED` with a reason naming the missing array
or the producing stage — a report never silently omits a check.

| Check | State | Notes |
|---|---|---|
| [V1] Cells | **full** | non-positive volume (exact predicate), repeated node in a cell, duplicate cells, non-finite coordinates |
| [V2] Nodes | **full** | coincident duplicates by quantized key (FAIL), unreferenced nodes (WARN) |
| [V3] Conformity | **full** | face shared by ≠2 tets, boundary leak (untagged face off every domain plane), hanging nodes (spatial-hash assisted), non-manifold edges (WARN), and **folded faces** (`V3.folded_face`: two tets sharing a face but lying on the same side of it — they overlap, which neither [V1] nor the face counts can see; A-3 carried 466 at `0a8eb1c`). **The domain box (contracts §4.4):** only at `StageIndex` 5–8, and never on a document verified with `delivered: true`, may a mesh that overhangs its box treat its own hull as the outside (INFO `V3.pre_trim_overhang` names the stage). Everywhere else every used node must lie inside the box (`V3.outside_domain`) and the tets must fill it (`V3.box_volume`, 1 %). The boundary-leak rule is still deferred at 5–7 (INFO `V3.deferred`); face sharing, hanging nodes, folds and manifoldness stay FAIL at every stage. |
| [V4] Quality | **full** | AR, radius ratio, dihedral extremes, scaled Jacobian, min altitude; distributions, worst-10, three gates. Since decision D-7 (2026-11-06) a tet below the dihedral floor only at edges the input forces - a declared curve edge whose two faces in the tet are both interface faces - is counted as `below_floor_input_forced` and reported as `V4.input_forced` (Info, with the forcing angle and up to ten elements), not as `V4.min_dihedral`; needs the contract document (`input_forced_tets`) |
| [V5] Geometric conformance | **full when `surfaces:` is set** | two-sided surface fit (mesh interface to input, and input back to interface) plus per-component volume. SKIPPED with a reason when no input surfaces are given, since there is nothing to conform *to*. Two denominators here were wrong once each and are worth knowing: the fit tolerance is a fraction of the **local interface edge length**, not the bbox diagonal; and `volume_expected` is the **priority-resolved** volume — the part of a component no higher-priority body covers — not its raw input volume. |
| [V6] ID semantics | **partial** | region-key legality, one priority per key, region adjacency, and **undeclared material boundary** (`V6.undeclared_boundary`, FAIL since plan M-1.0: a face across which a component is entered or left must carry a tag for it). The undeclared FAIL is deferred on the pre-cut stages 5–7, where no interface exists yet; the count is still reported. Faces are visited in key order, so the items kept and `undeclared_boundary_area` are identical on every run. Per-component volume error and the sampled audit need the input surfaces |
| [V7] Sheets & thin | **partial** | sheet-face weldedness runs on volume stages; s00-s03 report SKIPPED because they contain no tets; one-layer band, mid-surface and rim conformance land with G7-1. Since decision D-15 (2026-11-06) thin gaps are meshed by §7.4, not S8b's band templates, so the band half counts only band elements a producer declares (none in the delivered pipeline) and the section reports `V7.band_retired` (Info) |
| [V8] Partitions | **full on volume stages** | sheet-blocked flood fill recomputed and compared with `partition_id` (up to renumbering), pinhole-leak heuristic, `expected_partitions` gate; s00-s03 report SKIPPED |
| [V9] Junctions | **full** (since 2026-08-13) | every locked curve's mesh edges: a node on a curve carries the curve's components in its `N_ID` (`V9.curve_node_id`); a node whose missing body is absent from every tet at it but has material within `CoincidenceEps` (the run's coincidence tolerance, owner 2026-11-06) is reported as `V9.curve_node_within_eps` (WARN) instead, the radial patch count around a junction edge matches the arrangement's where two or more components meet (`V9.radial_patches`), and the tet fan around an interior curve edge closes (`V9.junction_fan`); negative fixtures `bad_curve_node_id`, `bad_radial_patches`, `bad_open_junction_fan` |
| [V10] Export completeness | **full when `inp:` is set** | the companion INP against the contract document by identity: node `i` = point `i-1` bit for bit, element `c` = tet cell `c-1`, every `REGION_k`/`PARTITION_p` ELSET, `COMPONENT_X` NSET and `IFACE_X_IN/OUT` surface recomputed from the document's arrays; unmapped regions INFO without sections, FAIL with them. SKIPPED without `inp:` |
| [V11] Compare mode | **`--compare A B [--mode strict\|topology]`** | two files of one run: strict = cells, every array and the coordinates bit-identical; topology = cells and integer arrays equal, coordinates within `1e-6 * diag`, float arrays within 1 %. `ConfigHash` (names the config file) is never compared; the mode defaults to B's `DeterminismMode`. SKIPPED in a single-file run |
| [V12] Provenance & stats | **full** | **contract validation** (contracts §4.2, plan MG-08) at the strength the metadata selects — every violated rule a `V12.contract` FAIL, the strength reported as INFO `V12.contract_strength` and metric `contract_strength` (0 geometry-only, 1 primary volume, 2 mixed contract); counts, metadata echo, `Counts`-vs-mesh agreement, `SchemaVersion` check, `StageIndex` range + filename cross-check (T-C6), and the **element-count attribution** the plan's P2 is steered on: per-`provenance` tet counts, and — when `parent_cell` is present under `RUSTMSPT_CUT_DIAG` — the S5 cells behind them and the emission rate per cell. The S5 cell is a lattice **tet**, so an untouched one emits exactly 1 and `tets_per_cell_*` reads directly as what that path costs over leaving the cell alone. |
| [V13] Interface fidelity | **full when `surfaces:` is set** | the plan's P3, measured as **containment** (plan M-1.5): every material-boundary face must lie inside the union of input facets coplanar with it (`contained_area_frac`, `V13.not_contained`), and every input facet no higher-precedence body hides and not on the domain box must be covered (a facet straddling such a body, or a domain-box plane, counts only its part outside the body and inside the box, judged per sample point like burial in its own union; every sample is pulled 1e-6 of the facet toward its centroid (`RUSTMSPT_V13_DIAG` prints each uncovered sample with the material on either side), because on a facet's edges a neighbouring body's face can pass through the sample in the plane of the burial step and the winding number there is a sign-of-zero coin toss) by the mesh's boundary or tagged faces (`input_covered_area_frac`, `V13.boundary_missing`). The corner test below is the necessary half and stays. `V13.off_surface` is a **FAIL** whenever any material-boundary area is off the surface (contracts rev 1.3; plan M-1.0), one finding per offending face. See below — it is not a variant of [V5]. |

**[V13] is what [V5] cannot be.** [V5] measures the *declared* interface: the tagged
`VTK_TRIANGLE` cells, whose nodes S7 snapped onto the input surface. Those nodes are on
the surface essentially exactly, so [V5] reports a near-perfect fit for a mesh whose real
material boundary — the faces between tets that disagree about which body they are inside
— is a staircase half a cell away and carries no tag at all. [V13] derives the boundary
from the volume and never consults a tag, which is why it is the check the goal's "exact
surfaces" property is read from.

**It is read at the face corners, and that matters.** A flat facet whose three vertices
are cut nodes on the surface is a *chord* of it — the best a mesh of flat facets can do,
with a sag that falls as `h²` and is what refinement buys. A facet whose vertices are
lattice nodes or a cell centroid is somewhere else entirely, and that is the staircase.
Measuring the whole facet at once conflates them: on the sphere fixture it charged the
mesher for 87% of its boundary area when most of that was irreducible faceting. The sag is
still reported, as `chord_mean` / `chord_max`, as its own number and not as a violation.

It reports two numbers because a boundary fails in two ways one distance cannot separate:

- **rough but centred** — it zigzags across the surface. Mean \|distance\| is large; the
  area-weighted **signed** offset is ~0.
- **smooth but displaced** — it is a clean sheet in the wrong place. Both are large.

`displacement_share` = \|offset\| / deviation is that discrimination as one number: ~0
rough, ~1 displaced. This exists because a change was once scored as a 26% improvement on
a proxy metric while it moved a fixture from the first failure to the second and made a
plate 2.6× thinner than the input — and nothing in the suite noticed. Both are P3
violations; the pair is for diagnosis, never for grading one as acceptable.

Design points worth knowing:

- **The item cap bounds what is stored, never what is counted** (contracts §4.3). Every
  finding raises its section's status and its severity count; only the `max_items_per_section`
  most severe are kept, and which ones survive does not depend on the order they were found.
  `passed()` reads the section statuses. Until plan M-1.0 the summary counted only the stored
  items, so `max_items_per_section: 0` on a failing mesh exited 0. Producers therefore push
  every finding rather than sampling with `.take(cap)` first.
- **A self-declared contract document is validated, not trusted** (contracts §4.2). Removing an
  array used to make its check SKIP, so a broken producer verified clean; now the metadata picks
  the strength and a missing or malformed array is a `V12.contract` FAIL.

- **[V5]'s surface priorities must mirror the mesher's.** `volume_expected` is the
  *priority-resolved* volume — the part of a component no higher-priority body covers
  — so a surface listed at the wrong rank makes [V5] mask a body the mesher never
  overrode, and the loss is reported as zero rather than measured. Each `surfaces:`
  entry is a bare path (priority 0) or `{stl, priority}`. Until 2026-08-07 the
  priority was derived from the *list index*, which silently absorbed a contained
  body: an acceptance case with a cube inside a sphere reported the cube as owning no
  elements at all, and the suite stayed green.
- **[V5]'s misattribution count honours priority too.** A cell whose centroid is inside a body
  but which does not carry it is not misattributed when a higher-priority body (lower number) also
  holds the point (R-A4). p1's ten cavities outrank the metal around them and every cavity cell
  read as missing metal - 249,772 cells whose volume summed to the cavities' own - until the
  check masked by priority (plan M-2.6; p1 now 349).
- **[V6] checks each tag's orientation** (plan M-4.8). `FaceTagSideElems` is the geometric
  `(elem+, elem-)` pair (elem+ on the positive side of the face as emitted) and each member's
  `FaceTagOrientation` names its inside (+1 elem+, -1 elem-). Where exactly one of the two tets carries
  the component, the orientation must name that one (`V6.tag_orientation`, metrics
  `tag_orientations_checked` / `tag_orientation_mismatches`). A document writing +1 for every member
  fails on every face two bodies share - a6a's pre-fix contract: 893 of 32,180.
- **[V5] switches denominators on self-intersecting input.** The divergence-theorem
  volume of a surface is exact only if the surface does not intersect itself. A body
  exported as a *union of overlapping parts* — a strut lattice, a bolted assembly —
  has every overlap counted once per part, so the exact sum is the sum of the parts
  while the mesh correctly contains the union. [V5] cross-checks the sum against a
  sampled estimate (generalized winding number, sampled per connected shell); when
  they disagree by more than 5 % it raises `V5.self_intersecting_input` and scores
  `volume_expected`/`volume_error` from the *estimate* instead. On one 15-box lattice
  that is the difference between a reported 18 % loss and a real 9 %. The exact sum
  stays the default everywhere else: it is right to fifteen digits on clean input,
  and the estimate carries ~0.5 % sampling noise.
- **`[V6]` checks region adjacency, and it is the check whose absence let material be
  lost silently.** Two tets sharing a face differ by crossing exactly one component's
  surface, so their inside-sets differ in exactly one member - unless two surfaces are
  *coincident* on that face, in which case the step may change by as many components as
  the face is tagged with. Background is the sentinel key `{0}`, read as the empty set.
  A face between `{1,2}` and `{0}` is impossible: the lens of two intersecting solids is
  interior to both. A-3 carried **521** of them (measured 2026-08-07) and the whole suite
  stayed green, because every check was measuring something else. The rule is skipped for
  a pair whose components carry different priorities, where a higher-priority label
  replaces the one beneath it and a two-member step is legitimate.
- **The partition comparison is up to renumbering.** Stored `partition_id` values
  need not match the recomputed component indices numerically; what must hold is a
  bijection between them. A fixture that labels two disconnected components with
  the same id therefore fails, while a valid mesh numbered differently does not.
- **Angle gates never call `acos`.** `tet_quality` returns the cosine of the
  smallest dihedral, and the gate compares cosines. Degrees are reported, never
  decided on — transcendentals are not correctly rounded and would make the gate
  platform-dependent (`SPEC_meshgen_numerics.md` §8.1 rule 4).
- **Surface snapshots are not final sheet meshes.** Stages s00-s03 intentionally
  contain tagged faces/curves and no volume cells. [V7]/[V8] therefore report
  `SKIPPED` for those stage indices instead of falsely flagging every face as
  unwelded or every open surface as a partition leak.

## Usage

```bash
# default config at data/input/mesh_verify_config.yaml
cargo run --release -- mesh-verify --input data/output/mesh.vtu

# with explicit outputs; exit status is nonzero when a gate fails
cargo run --release -- mesh-verify \
  --input data/fixtures/vtu/good_cube.vtu \
  --report data/output/mesh_verification.log \
  --json   data/output/mesh_verification.json \
  --annotate data/output/mesh_annotated.vtu
```

`inp: out/mesh.inp` turns `[V10]` on: point `input` at the `_contract.vtu` the INP was written beside, with `delivered: true` - that is the exported mesh the acceptance gate reads (PLAN §1.2).

`fidelity_vtu: out/compare.vtu` (needs `surfaces:`) writes the **input-versus-output
comparison surface**: the material boundary `[V13]` measured, each face with `dev_pct` (corner
distance to the input over the face's edge, in percent), `offset_pct` (signed) and `dev_class`
(grey < 2 %, yellow 2–10 %, orange 10–25 %, red ≥ 25 % in `mesh-render`'s categorical palette),
beside the input STL triangles (`source = 0`, split to the output's face size). Render it with
`color_by: dev_class` and an `array_range` filter on `source` to set input and output side by
side; `data/fixtures/meshgen/acceptance/render_focus.py` does this per case, including close-ups
of the worst clusters.

The annotated VTU carries `aspect_ratio`, `radius_ratio`, `min_dihedral_deg`,
`scaled_jacobian` and `verify_flags`, which `mesh-render` can colour by or filter
on (`{ kind: array_range, array: aspect_ratio, min: 10.0, max: 1.0e30 }`).

## Acceptance tooling

Scripts under `data/fixtures/meshgen/acceptance/` (all read a finished work directory and honour
`RUSTMSPT_BIN`):

| Script | What it answers |
|---|---|
| `run_acceptance.py [--path gated] [--focus] [--diag] [--curve-cells X] [--jobs N] [--ladder CELLS:L0,L1,...]` | The fifteen-case matrix on the S8 path (one since plan M-3.2) - the nine originals, their five rotated copies (`a6a_r` ... `a8_r`) and `p1`: P3 table (`cont%`, `cover%`, `on%`), P2 table, check statuses, per-stage timing; `--focus` runs `render_focus.py` per case. Meshing is serial; each case's `mesh-verify` and renders overlap the next case's meshing on up to `N` workers (default 3, `--jobs 1` fully serial). `RUSTMSPT_ACCEPTANCE_WORK` redirects the work directory. `--ladder 12:0,1,2` (plan LS-0) replaces each selected case's two fractions by a fixed background of `CELLS` cells along the longest axis and runs it once per maximum level, as `<case>_bg<CELLS>L<L>`, so a level sweep never moves refinement into a denser background. `--diag` sets `RUSTMSPT_PLC_DIAG` (the S8 census lines - print-only, a quarter of S8's time on a8); off by default since plan LS-7. `--curve-cells X` overrides `sizing.curve_cells` (default 1.0 since decision D-14; plan M-4.6's re-measurement). `--envelope TOL` runs the experimental feature-envelope profile at TOL of the diagonal and verifies against the frozen `<case>_effective.stl` / `<case>_reference.stl`. |
| `generate_rotated_cases.py` | Writes `<name>_r.stl`: a6a, a6b, a7a, a7b and a8 turned 23 degrees about (1, 2, 3) through the domain centre, unscaled, so no face, edge or contact plane lies along a lattice direction. Refuses if anything leaves the unit domain. |
| `p1/` | A metal body and its ten gas cavities, in millimetres (largest cavity with a 0.35 um waist); the cavities take priority 0 over the body's 1, the domain is the body's box plus 2 %. CASES entries accept `(path, priority)` and a `domain` override for this. |
| `render_focus.py <work> <case>` | Input STL beside the output material boundary, same camera, output coloured by deviation; defects clustered, ranked and rendered head-on / oblique (R9). A component whose input box lies strictly inside another component's (a pore in a body, a cube in a sphere) is hidden by the overview, so each such body also gets its own input / output / overlay panels from two corners, and when there are several a combined view with the outer body removed. |
| `run_reference.py` | The three reference cases at the reference tool's own background and per-section levels; element ratio and P3. One S8 path since plan M-3.2. Each case's `mesh-verify` overlaps the next case's meshing. |
| `check_determinism.py <work> --path P [--threads N] [--accel cpu|gpu|auto] [--out table]` | R-P2 on the matrix: each case re-meshed at `RAYON_NUM_THREADS=1`, delivered and contract files compared by SHA-256 with run-naming lines excluded. Tables: `determinism_{gated,default,reference}.txt`. `--threads N` re-runs at N workers instead of 1 and `--accel cpu|gpu|auto` under `RUSTMSPT_ACCELERATION` (plan GK-3): with a `--features gpu` binary in `RUSTMSPT_BIN`, a GPU-default matrix against `--accel cpu --threads 8` checks that GPU proposals never change the mesh - a4 and a9 byte-identical (2026-11-06, Iris Plus 655 / Vulkan: a4 549,044 of 549,250 first rays certified on the device). |
| `p2_equal_fidelity.py <work> [--out table]` | M-1.4: the default path's element count at the `h` that reaches the gated path's on-surface share (halving `h_max_frac`, `h_min_frac`, `eps_frac` together), stopping at the sizing leaf budget or 2 GB. Table: `p2_equal_fidelity.md`. |
| `node_dump.py <contract.vtu> <node>` | One node's coordinates, `constraint_kind`, `node_origin` and every incident tet with region set, provenance, `parent_cell`, `escalation_reason`, `plc_path` (the last three need `RUSTMSPT_CUT_DIAG=1` when meshing). |

Print-only diagnostics used with them (they change what is printed, never what is meshed):
`RUSTMSPT_CUT_DIAG`, `RUSTMSPT_JCT_DIAG`, `RUSTMSPT_PLC_DIAG`, `RUSTMSPT_PLC_CSV=<path>` (per-cell
§7.4 census), `RUSTMSPT_PLC_CELL=<lattice index>[,<index>...]` (turns the cdt facet/hull/flat-tet/side dumps on for those
cells), `RUSTMSPT_FACET_DIAG`, `RUSTMSPT_FLAT_DIAG`, `RUSTMSPT_HULL_DIAG`, `RUSTMSPT_SPLIT_DIAG` (the stranded-area census also names why the facet-split fan declined), `RUSTMSPT_TRACE_PROBE=x,y,z` (normalized frame: every lattice face through the point, its corners' `constraint_kind`/`on_cut`, trace chords and edge crossings), `RUSTMSPT_THIN_DIAG`, `RUSTMSPT_TIME_STAGES` (for `mesh-verify` it prints `[VERIFY-TIME]` per check; the checks run in parallel and the report is byte-identical to a serial run).

## Fixture suite

`data/fixtures/vtu/` holds the eleven hand-written fixtures frozen in
`SPEC_meshgen_contracts.md` §6 — one reference mesh and ten carrying a single
injected defect each. `tests/mesh_verify_tests.rs` asserts, for every fixture,
both the **exact** set of codes it fires and the presence of the check it is named
for, so a new false positive fails the suite as loudly as a missed defect.

Regenerate them (a no-op diff when the schema and fixtures agree):

```bash
uv run data/fixtures/vtu/generate_fixtures.py data/fixtures/vtu
```

## Related documents

- [`SPEC_meshgen_contracts.md`](../../specs/SPEC_meshgen_contracts.md) — the frozen catalog, JSON schema, accuracy table, fixture manifest.
- [`SPEC_meshgen_numerics.md`](../../specs/SPEC_meshgen_numerics.md) — predicate inventory and the arithmetic rules `predicates.rs` implements.
- [`SPEC_meshgen_geometry.md`](../../specs/SPEC_meshgen_geometry.md) — the orientation convention and the lattice templates the reference fixture is built from.
- [mesh-render-and-vtu.md](mesh-render-and-vtu.md) — the VTU reader/writer and the renderer that consumes annotated meshes.

**2026-11-07 (owner).** `[V13]` grades a finding whose deviation stays within the run's `CoincidenceEps` as `V13.within_eps` (WARN; metrics `within_eps_faces`, `within_eps_inputs`) instead of `V13.off_surface` / `V13.not_contained` / `V13.boundary_missing` (FAIL): a face by its worst corner, an uncovered input facet when every sample of it has a material-boundary face within `CoincidenceEps`. The measured shares (`on`, `contained`, `covered`) are unchanged; without `CoincidenceEps` the check stays exact. `[V4]` also reports the owner's quality targets over the whole mesh: `aspect_ratio_over_5`, `aspect_ratio_over_10`, `dihedral_below_10_deg`, `dihedral_below_5_deg` (counts only; the section's status still follows its configurable gates).

**2026-11-07 (owner: approximate mode is the main path for quality).** An approximate run (`fidelity.mode: approximate` without a strategy) stamps `FidelityProfile` = 2 and `FidelityDelta` = `tolerance_frac` x domain diagonal on the stage-11 document. `[V13]` then grades a finding within `max(CoincidenceEps, FidelityDelta)` as WARN: `V13.within_eps` when it is within `CoincidenceEps`, `V13.within_tolerance` otherwise. Beyond the bound the exact codes still fail; the measured shares are unchanged. The acceptance runner takes `--approx TOL`.

**2026-11-07, which AR the owner's targets count.** `aspect_ratio_over_5` and `aspect_ratio_over_10` now count the owner's AR (2026-10-18: Abaqus-style, longest edge over shortest altitude, regular tet 1; `improve::aspect_ratio`, the measure S9 optimises), reported as `worst_abaqus_aspect_ratio`. `worst_aspect_ratio` and the configurable `[V4]` gates keep `TetQuality`'s circumradius over three inradii. The two differ 5x to 500x on the matrix's worst tets (a1 approximate: 39 against 208), so the earlier counts were not the owner's gate.
