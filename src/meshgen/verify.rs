//! Mesh verification check catalog — the core shared by in-pipeline stage
//! assertions and the standalone `mesh-verify` subcommand.
//!
//! Frozen contract: `SPEC_meshgen_contracts.md` §4 (catalog, severities, gates)
//! and §4.1 (JSON report schema). Check codes, severities, and the JSON shape are
//! part of that contract — tests assert on them, so they are not free to drift.
//!
//! Scope of this slice (GA-2): [V1]–[V4] complete, [V5] reported SKIPPED because
//! it needs the input surfaces, the VTU-only subsets of [V6]/[V7]/[V8], and [V12].
//! Every deferred check reports SKIPPED naming what it is waiting for, so a report
//! never silently omits a check.

use crate::io::vtu::{ArrayData, VtuDoc, VTK_POLY_LINE, VTK_TETRA, VTK_TRIANGLE};
use crate::meshgen::predicates::{node_key, orient3d, tet_quality, TetQuality};
use crate::types::Vec3;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;

// AI-FUNC-SUMMARY: Severity of a single verifier finding; ordering is Info < Warn < Fail; side effects: none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Severity {
    Info,
    Warn,
    Fail,
}

impl Severity {
    // AI-FUNC-SUMMARY: Contract spelling used in the JSON report and human log; returns &'static str; side effects: none.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Info => "INFO",
            Severity::Warn => "WARN",
            Severity::Fail => "FAIL",
        }
    }
}

// AI-FUNC-SUMMARY: Outcome of one catalog section; SKIPPED always carries a reason; side effects: none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckStatus {
    Pass,
    Warn,
    Fail,
    Skipped,
}

impl CheckStatus {
    // AI-FUNC-SUMMARY: Contract spelling used in the JSON report; returns &'static str; side effects: none.
    pub fn as_str(self) -> &'static str {
        match self {
            CheckStatus::Pass => "PASS",
            CheckStatus::Warn => "WARN",
            CheckStatus::Fail => "FAIL",
            CheckStatus::Skipped => "SKIPPED",
        }
    }
}

// AI-FUNC-SUMMARY:
// Purpose: One verifier finding, carrying enough location data for `mesh-render --highlight-from`.
// Notes: `code` is the stable contract identifier ("V3.hanging_node"); tests assert on it.
#[derive(Clone, Debug)]
pub struct VerifyItem {
    pub severity: Severity,
    pub code: String,
    pub message: String,
    pub point_ids: Vec<i64>,
    pub cell_ids: Vec<i64>,
    pub coordinates: Vec<Vec3>,
}

impl VerifyItem {
    // AI-FUNC-SUMMARY: Build an item with no attached location; returns VerifyItem; side effects: none.
    fn bare(severity: Severity, code: &str, message: String) -> Self {
        VerifyItem {
            severity,
            code: code.to_string(),
            message,
            point_ids: Vec::new(),
            cell_ids: Vec::new(),
            coordinates: Vec::new(),
        }
    }
}

// AI-FUNC-SUMMARY: One catalog section ([V1]…[V12]) with its status, metrics and bounded item list; side effects: none.
#[derive(Clone, Debug)]
pub struct VerifySection {
    pub id: String,
    pub title: String,
    pub status: CheckStatus,
    pub skipped_reason: Option<String>,
    pub metrics: Vec<(String, f64)>,
    pub items: Vec<VerifyItem>,
    pub items_truncated: bool,
    pub fail_count: usize,
    pub warn_count: usize,
    pub info_count: usize,
    pub fired: BTreeSet<String>,
}

impl VerifySection {
    // AI-FUNC-SUMMARY: Start an empty PASS section; returns VerifySection; side effects: none.
    fn new(id: &str, title: &str) -> Self {
        VerifySection {
            id: id.to_string(),
            title: title.to_string(),
            status: CheckStatus::Pass,
            skipped_reason: None,
            metrics: Vec::new(),
            items: Vec::new(),
            items_truncated: false,
            fail_count: 0,
            warn_count: 0,
            info_count: 0,
            fired: BTreeSet::new(),
        }
    }

    // AI-FUNC-SUMMARY: Start a SKIPPED section naming what the check is waiting for; returns VerifySection; side effects: none.
    fn skipped(id: &str, title: &str, reason: &str) -> Self {
        let mut s = Self::new(id, title);
        s.status = CheckStatus::Skipped;
        s.skipped_reason = Some(reason.to_string());
        s
    }

    // AI-FUNC-SUMMARY: Record a named metric on this section; side effects: mutates self.
    fn metric(&mut self, name: &str, value: f64) {
        self.metrics.push((name.to_string(), value));
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Record one finding: raise the section status and count it, then store it only if it is among the `cap` most severe (contracts §4.3).
    // Inputs: the finding; `cap` = max_items_per_section.
    // Returns: None.
    // Side effects: mutates status, the three counts, `fired`, and the bounded item store.
    // Notes: Counts and status cover every finding whatever the cap. Retention is by
    //   `retention_key`, so which items survive the cap never depends on push order;
    //   `finish` then sorts them into the contract's output order.
    fn push(&mut self, item: VerifyItem, cap: usize) {
        self.status = match (self.status, item.severity) {
            (CheckStatus::Fail, _) | (_, Severity::Fail) => CheckStatus::Fail,
            (CheckStatus::Warn, _) | (_, Severity::Warn) => CheckStatus::Warn,
            (s, _) => s,
        };
        match item.severity {
            Severity::Fail => self.fail_count += 1,
            Severity::Warn => self.warn_count += 1,
            Severity::Info => self.info_count += 1,
        }
        if item.severity >= Severity::Warn && !self.fired.contains(&item.code) {
            self.fired.insert(item.code.clone());
        }
        if self.items.len() < cap {
            self.items.push(item);
            return;
        }
        self.items_truncated = true;
        let worst = self
            .items
            .iter()
            .enumerate()
            .max_by(|a, b| retention_key(a.1).cmp(&retention_key(b.1)))
            .map(|(i, _)| i);
        if let Some(i) = worst {
            if retention_key(&item) < retention_key(&self.items[i]) {
                self.items[i] = item;
            }
        }
    }

    // AI-FUNC-SUMMARY: Sort the stored items into the contract's order, ascending (code, first point id, first cell id, message); side effects: mutates self.items.
    fn finish(&mut self) {
        self.items.sort_by(|a, b| output_key(a).cmp(&output_key(b)));
    }
}

// AI-FUNC-SUMMARY: Which items survive the item cap: most severe first, then the contract's output order; returns a comparable key; side effects: none.
fn retention_key(i: &VerifyItem) -> (std::cmp::Reverse<Severity>, &str, Option<i64>, Option<i64>, &str) {
    let (code, p, c, m) = output_key(i);
    (std::cmp::Reverse(i.severity), code, p, c, m)
}

// AI-FUNC-SUMMARY: The contract's item order (contracts §4.1): code, first point id, first cell id, then message as the tie-break; returns a comparable key; side effects: none.
fn output_key(i: &VerifyItem) -> (&str, Option<i64>, Option<i64>, &str) {
    (
        i.code.as_str(),
        i.point_ids.first().copied(),
        i.cell_ids.first().copied(),
        i.message.as_str(),
    )
}

// AI-FUNC-SUMMARY:
// Purpose: Configurable gates and tolerances for the catalog (SPEC_meshgen_contracts §4).
// Notes: All length tolerances are fractions of the mesh bounding-box diagonal, so every
//   gate is scale-invariant. Defaults are the contract defaults.
#[derive(Clone, Copy, Debug)]
pub struct VerifyGates {
    pub max_ar_warn: f64,
    pub min_dihedral_deg: f64,
    pub low_dihedral_deg: f64,
    pub low_dihedral_share: f64,
    pub duplicate_node_tol_frac: f64,
    pub plane_tol_frac: f64,
    pub hanging_tol_frac: f64,
    /// [V5]'s surface-conformance gate: the largest interface-node distance to the input
    /// surfaces, as a fraction of that node's **local interface edge length** (PLAN §15,
    /// and the reference implementation's [4]). Local, not global: the mesh is graded, so
    /// one global denominator makes a well-fitted node in a fine region indistinguishable
    /// from a badly-fitted one in a coarse region.
    pub surface_distance_frac: f64,
    /// [V13]'s numerical width of the word "on": a material-boundary face counts as lying
    /// **on** the input surface when every sample on it is within this fraction of the
    /// face's own edge length. Not a licence — P3 admits no displacement — only the
    /// tolerance below which a cut node snapped onto the surface reads as being there;
    /// such nodes measure ~1e-15 against it.
    pub interface_on_surface_frac: f64,
    /// [V13]'s displacement gate: the area-weighted **signed** offset of a component's
    /// material boundary, as a fraction of local edge length. Roughness cancels in that
    /// average and displacement does not, so this gate fires only on a boundary that is
    /// systematically in the wrong place.
    pub interface_offset_frac: f64,
    pub max_items_per_section: usize,
    pub expected_partitions: Option<i64>,
    pub warn_is_fatal: bool,
}

impl Default for VerifyGates {
    fn default() -> Self {
        VerifyGates {
            max_ar_warn: 20.0,
            min_dihedral_deg: 5.0,
            low_dihedral_deg: 10.0,
            low_dihedral_share: 1.0e-4,
            duplicate_node_tol_frac: 1.0e-6,
            plane_tol_frac: 1.0e-9,
            hanging_tol_frac: 1.0e-9,
            surface_distance_frac: 0.02,
            interface_on_surface_frac: 0.02,
            interface_offset_frac: 0.005,
            max_items_per_section: 50,
            expected_partitions: None,
            warn_is_fatal: false,
        }
    }
}

// AI-FUNC-SUMMARY: One material-boundary face as [V13] measured it, exported so the boundary can be drawn against the input surface (plan R9); side effects: none.
#[derive(Clone, Debug)]
pub struct FaceFidelity {
    /// The face's three node ids in the verified document.
    pub nodes: [usize; 3],
    /// The component (0-based index into the surfaces) whose surface the face is measured against.
    pub component: usize,
    /// Largest corner distance to that surface, over the face's own longest edge.
    pub deviation_frac: f64,
    /// Area-weighted signed corner offset over the edge: + outside the body, - inside.
    pub offset_frac: f64,
    pub area: f64,
    pub centroid: Vec3,
}

// AI-FUNC-SUMMARY:
// Purpose: Complete verification result for one mesh: metadata echo, section list and totals.
// Notes: `exit_code()` implements the subcommand contract (nonzero on FAIL, or on WARN when gated fatal).
#[derive(Clone, Debug)]
pub struct VerifyReport {
    pub input: String,
    pub schema_version: Option<i64>,
    pub stage_index: Option<i64>,
    pub config_hash: Option<u64>,
    pub determinism_mode: Option<i64>,
    pub generator_version: Option<[i64; 3]>,
    pub sections: Vec<VerifySection>,
    pub fail: usize,
    pub warn: usize,
    pub info: usize,
    pub checks_run: usize,
    pub checks_skipped: usize,
    pub warn_is_fatal: bool,
    /// [V13]'s per-face measurements (empty when [V13] did not run).
    pub fidelity: Vec<FaceFidelity>,
}

impl VerifyReport {
    // AI-FUNC-SUMMARY: True when nothing failed (and no gated-fatal warning fired); returns bool; side effects: none.
    pub fn passed(&self) -> bool {
        let failed = self.sections.iter().any(|s| s.status == CheckStatus::Fail);
        let warned = self.sections.iter().any(|s| s.status == CheckStatus::Warn);
        !failed && self.fail == 0 && !(self.warn_is_fatal && (warned || self.warn > 0))
    }

    // AI-FUNC-SUMMARY: Process exit status for the subcommand (0 pass, 1 otherwise); returns i32; side effects: none.
    pub fn exit_code(&self) -> i32 {
        if self.passed() {
            0
        } else {
            1
        }
    }

    // AI-FUNC-SUMMARY: All item codes that fired, sorted and deduplicated (the unit-test handle); returns Vec<String>; side effects: none.
    pub fn fired_codes(&self) -> Vec<String> {
        let mut v: Vec<String> = self
            .sections
            .iter()
            .flat_map(|s| s.fired.iter().cloned())
            .collect();
        v.sort();
        v.dedup();
        v
    }

    // AI-FUNC-SUMMARY: Look up one section by contract id ("V3"); returns Option<&VerifySection>; side effects: none.
    pub fn section(&self, id: &str) -> Option<&VerifySection> {
        self.sections.iter().find(|s| s.id == id)
    }
}

// ----------------------------------------------------------------- internals

struct MeshView<'a> {
    doc: &'a VtuDoc,
    tets: Vec<usize>,
    faces: Vec<usize>,
    curves: Vec<usize>,
    diag: f64,
    domain: Option<(Vec3, Vec3)>,
}

// AI-FUNC-SUMMARY:
// Purpose: `SPEC_meshgen_contracts.md` §5.2 `[V9]` - the junction checks, on the curves the
//   mesh declares it carries.
// Inputs: the mesh view and the item cap.
// Returns: the `[V9]` section.
// Side effects: None.
// Notes: Three clauses, in the contract's order.
//   1. **A curve node's `N_ID` contains the curve's components.** `PLAN_mesh_generation.md`
//      §5.3 defines `N_ID` as the union of incident element labels and incident face tags,
//      so a node on the curve where components 3 and 5 meet must read `{.., 3, 5}`. This is
//      the clause that was unanswerable while `n_id_key` was a stub of zeros - and it would
//      have *passed* vacuously, since an empty declared set is contained in anything.
//   2. **The radial patch count matches.** S2's `radial_patch_order` says how many patches
//      it put around the curve, so the mesh must show that many material sectors around an
//      edge lying on it. Asked only where **two or more components** meet: around a sharp
//      edge of one solid the sectors are inside and outside whatever the patch count is, so
//      the identity does not hold there and asserting it would be a check that fails for a
//      reason other than the one it names.
//   3. **The edge fan closes.** "Multi-surface cell conformity across the shared-face cache"
//      is, in the written mesh, the statement that the tets around a junction edge form a
//      closed fan: every face incident to the edge is shared by exactly two of them. `[V3]`
//      does not cover it - it counts owners per face over the whole mesh, which a fan that
//      is open *along the edge* still satisfies.
//   A curve the mesh carries no edge for is reported, not failed: gate G6-0 decided against
//   constrained edge recovery in favour of the conforming fan, so the mesh is not required
//   to reproduce every curve as a chain of edges, and failing it here would gate a design
//   decision rather than a defect.
fn check_v9(
    view: &MeshView,
    owners: &HashMap<[i64; 3], Vec<usize>>,
    gates: &VerifyGates,
    cap: usize,
) -> VerifySection {
    let mut s = VerifySection::new("V9", "Junctions");
    let Some(curve_id) = cell_i64(view.doc, "curve_id") else {
        s.status = CheckStatus::Skipped;
        s.skipped_reason =
            Some("cell array 'curve_id' absent (produced by the mesh pipeline)".to_string());
        return s;
    };
    let curve_components = decode_set_table(view.doc, "CurveComp");
    let radial = field_i64(view.doc, "CurveRadialPatches");
    // Absent table means an external VTU that never declared its curves - there is nothing
    // to check against. An *empty* table means the arrangement found no curves, which is a
    // fact about the geometry (a lone sphere has none), and reporting that as a skip is how
    // a check comes to look unrun when it has actually answered.
    if view.doc.field_array("CurveCompOffsets").is_none() {
        s.status = CheckStatus::Skipped;
        s.skipped_reason = Some(
            "field array 'CurveCompOffsets' absent; nothing declares what meets along a curve"
                .to_string(),
        );
        return s;
    }
    let n_id_sets = decode_set_table(view.doc, "NIdSet");
    let n_id_key: Vec<i64> = view
        .doc
        .point_array("n_id_key")
        .map(|a| (0..a.data.len()).map(|i| a.data.get_i64(i)).collect())
        .unwrap_or_default();
    let region_key = cell_i64(view.doc, "region_key").unwrap_or_default();
    let plane_tol = gates.plane_tol_frac * view.diag;
    let hull = view.domain.and_then(|(lo, hi)| {
        let mut min = view.doc.points.first().copied()?;
        let mut max = min;
        for p in &view.doc.points {
            min = Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
            max = Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
        }
        let overhangs = min.x < lo.x - plane_tol
            || min.y < lo.y - plane_tol
            || min.z < lo.z - plane_tol
            || max.x > hi.x + plane_tol
            || max.y > hi.y + plane_tol
            || max.z > hi.z + plane_tol;
        overhangs.then_some((min, max))
    });

    // The junction edges, and the nodes on them.
    let mut edges: Vec<(usize, [i64; 2])> = Vec::new();
    let mut on_curve: HashSet<i64> = HashSet::new();
    for &c in &view.curves {
        // A curve cell is a *polyline*, so every consecutive pair of its nodes is an edge
        // of the curve. Reading only two-node cells would silently ignore any curve written
        // as a chain, which is how the contract allows them to be written.
        let n = view.doc.cell(c);
        let key = curve_id.get(c).copied().unwrap_or(-1);
        if key < 0 || n.len() < 2 {
            continue;
        }
        for pair in n.windows(2) {
            let (a, b) = (pair[0].min(pair[1]), pair[0].max(pair[1]));
            if a == b {
                continue;
            }
            edges.push((key as usize, [a, b]));
            on_curve.insert(a);
            on_curve.insert(b);
        }
    }
    s.metric("curves_declared", curve_components.len() as f64);
    s.metric("curve_edges", edges.len() as f64);
    let mut carried: HashSet<usize> = edges.iter().map(|(key, _)| *key).collect();
    // A curve whose every segment a lower curve also runs along shares that curve's mesh edges,
    // which carry the lower `curve_id` (`CurveShadowedBy`, additive, plan LS-4).
    let shadow: Vec<i64> = view
        .doc
        .field_array("CurveShadowedBy")
        .map(|a| (0..a.data.len()).map(|i| a.data.get_i64(i)).collect())
        .unwrap_or_default();
    let shadowed: Vec<usize> = (0..shadow.len())
        .filter(|c| !carried.contains(c) && shadow[*c] >= 0 && carried.contains(&(shadow[*c] as usize)))
        .collect();
    s.metric("curves_carried_by_a_coincident_curve", shadowed.len() as f64);
    carried.extend(shadowed);
    s.metric("curves_carried", carried.len() as f64);

    // --- clause 1: a curve node's N_ID contains the curve's components ---
    // A body the mesher welded away within its coincidence tolerance (`CoincidenceEps`) is not
    // missing: when every absent component has material within that distance of the node, the
    // node is reported as a sub-eps loss (WARN) rather than a failure (owner, 2026-11-06). The
    // distance is measured to the material, so the exemption is earned geometrically, not claimed.
    let coincidence = field_f64(view.doc, "CoincidenceEps").first().copied().filter(|e| *e > 0.0);
    let region_sets = decode_set_table(view.doc, "RegionSet");
    // A tet AT the node that carries the body means the node's N_ID is simply wrong, which is
    // the clause's own defect and is never exempt; only a body absent from every tet at the node
    // and present within the tolerance of it is a weld-scale loss.
    let material_within = |node: i64, component: i64, reach: f64| -> bool {
        let q = view.doc.points[node as usize];
        let holds = |c: usize| {
            region_key
                .get(c)
                .copied()
                .and_then(|k| usize::try_from(k).ok())
                .and_then(|k| region_sets.get(k))
                .is_some_and(|set| set.contains(&component))
        };
        let at_node = view.tets.iter().any(|c| holds(*c) && view.doc.cell(*c).contains(&node));
        !at_node
            && view.tets.iter().any(|c| {
                holds(*c)
                    && view.doc.cell(*c).iter().any(|v| {
                        let d = view.doc.points[*v as usize].sub(q);
                        d.dot(d) <= reach * reach
                    })
            })
    };
    let mut within_eps = 0usize;
    let mut missing = 0usize;
    let mut reported: HashSet<(usize, i64)> = HashSet::new();
    for (key, edge) in &edges {
        let Some(want) = curve_components.get(*key) else {
            continue;
        };
        for node in edge {
            let set = n_id_key
                .get(*node as usize)
                .copied()
                .and_then(|k| usize::try_from(k).ok())
                .and_then(|k| n_id_sets.get(k));
            let held: Vec<i64> = set.cloned().unwrap_or_default();
            let absent: Vec<i64> = want
                .iter()
                .copied()
                .filter(|x| !held.contains(x))
                .collect();
            if absent.is_empty() || !reported.insert((*key, *node)) {
                continue;
            }
            if let Some(reach) = coincidence {
                if absent.iter().all(|x| material_within(*node, *x, reach)) {
                    within_eps += 1;
                    let mut item = VerifyItem::bare(
                        Severity::Warn,
                        "V9.curve_node_within_eps",
                        format!(
                            "node {node} lies on curve {key}, where component(s) {want:?} meet; its \
                             N_ID is {held:?}, and {absent:?} has material within the coincidence \
                             tolerance {reach:.3e} of it - a feature thinner than that was welded away"
                        ),
                    );
                    item.coordinates.push(view.doc.points[*node as usize]);
                    s.push(item, cap);
                    continue;
                }
            }
            missing += 1;
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V9.curve_node_id",
                format!(
                    "node {node} lies on curve {key}, where component(s) {want:?} meet, but its \
                     N_ID is {held:?} and does not contain {absent:?}; a node on a curve belongs \
                     to every body that meets along it"
                ),
            );
            item.coordinates.push(view.doc.points[*node as usize]);
            s.push(item, cap);
        }
    }
    s.metric("curve_nodes_missing_id", missing as f64);
    s.metric("curve_nodes_within_eps", within_eps as f64);

    // --- the fan of tets around each junction edge ---
    let mut fan: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
    for &c in &view.tets {
        let n = view.doc.cell(c);
        for i in 0..4 {
            for j in (i + 1)..4 {
                let (a, b) = (n[i].min(n[j]), n[i].max(n[j]));
                if on_curve.contains(&a) && on_curve.contains(&b) {
                    fan.entry([a, b]).or_default().push(c);
                }
            }
        }
    }

    // --- clause 2: the radial patch count ---
    let mut sector_mismatch = 0usize;
    let mut single_component = 0usize;
    for (key, edge) in &edges {
        let want = radial.get(*key).copied().unwrap_or(0);
        let components = curve_components.get(*key).map(|x| x.len()).unwrap_or(0);
        if components < 2 {
            single_component += 1;
            continue;
        }
        if want <= 0 {
            continue;
        }
        let Some(tets) = fan.get(edge) else { continue };
        let mut sectors: Vec<i64> = tets
            .iter()
            .map(|c| region_key.get(*c).copied().unwrap_or(-1))
            .collect();
        sectors.sort_unstable();
        sectors.dedup();
        if sectors.len() as i64 == want {
            continue;
        }
        sector_mismatch += 1;
        let mut item = VerifyItem::bare(
            Severity::Fail,
            "V9.radial_patches",
            format!(
                "edge {edge:?} lies on curve {key}, around which the arrangement ordered {want} \
                 patch(es), but the mesh shows {} material sector(s) ({} tet(s) around it); the \
                 mesh does not reproduce the junction's radial structure",
                sectors.len(),
                tets.len()
            ),
        );
        item.coordinates.push(view.doc.points[edge[0] as usize]);
        s.push(item, cap);
    }
    s.metric("radial_mismatches", sector_mismatch as f64);
    s.metric("single_component_curve_edges", single_component as f64);

    // --- clause 3: the edge fan closes ---
    let mut open_fans = 0usize;
    let mut boundary_edges = 0usize;
    for (_, edge) in &edges {
        let Some(tets) = fan.get(edge) else { continue };
        let mut incident: HashMap<[i64; 3], usize> = HashMap::new();
        // An edge on the **domain's** boundary cannot have a closed fan, and a locked curve
        // sitting there is the ordinary case for a solid whose surface reaches the box. Only
        // an edge in the interior is required to close. (A solid's own sharp edge is interior
        // to the mesh, because the background is meshed too - which is why this exempts
        // nothing on the acceptance cases and everything on a bare-cube fixture.)
        //
        // The test is `on_domain_plane`, the same one `[V3]` uses, and **not** "some incident
        // face has one owner". That weaker form was the first version and it is self-
        // defeating: an open fan *is* a fan with a singly-owned face, so exempting on that
        // condition makes the clause unable to fire in exactly the case it exists for. Found
        // by trying to build the negative fixture for it, which is the point of building one.
        let mut on_domain = false;
        for c in tets {
            let n = view.doc.cell(*c);
            for i in 0..4 {
                let face: Vec<i64> = (0..4).filter(|k| *k != i).map(|k| n[k]).collect();
                if face.contains(&edge[0]) && face.contains(&edge[1]) {
                    let key = face_key(face[0], face[1], face[2]);
                    if owners.get(&key).map(|list| list.len()) == Some(1)
                        && on_domain_plane(view, &key, plane_tol, hull)
                    {
                        on_domain = true;
                    }
                    *incident.entry(key).or_insert(0) += 1;
                }
            }
        }
        if on_domain {
            boundary_edges += 1;
            continue;
        }
        let open: Vec<[i64; 3]> = incident
            .iter()
            .filter(|(_, count)| **count != 2)
            .map(|(face, _)| *face)
            .collect();
        if open.is_empty() {
            continue;
        }
        open_fans += 1;
        let mut item = VerifyItem::bare(
            Severity::Fail,
            "V9.junction_fan",
            format!(
                "the {} tet(s) around junction edge {edge:?} do not close: {} of the face(s) \
                 incident to it are carried by one tet only",
                tets.len(),
                open.len()
            ),
        );
        item.coordinates.push(view.doc.points[edge[0] as usize]);
        s.push(item, cap);
    }
    s.metric("open_junction_fans", open_fans as f64);
    s.metric("boundary_curve_edges", boundary_edges as f64);

    let uncarried = curve_components.len() - carried.len();
    if uncarried > 0 {
        s.push(
            VerifyItem::bare(
                Severity::Info,
                "V9.curve_not_carried",
                format!(
                    "{uncarried} of {} declared curve(s) are carried by no chain of mesh edges; \
                     gate G6-0 adopted the conforming fan over constrained edge recovery, so this \
                     is the cost that decision names and not a failure of this check",
                    curve_components.len()
                ),
            ),
            cap,
        );
    }
    s
}

// AI-FUNC-SUMMARY: Read a field-data array as i64 values; returns Vec<i64> (empty when absent); side effects: none.
fn field_i64(doc: &VtuDoc, name: &str) -> Vec<i64> {
    doc.field_array(name)
        .map(|a| (0..a.data.len()).map(|i| a.data.get_i64(i)).collect())
        .unwrap_or_default()
}

// AI-FUNC-SUMMARY: Read a cell-data array as i64 values; returns Option<Vec<i64>>; side effects: none.
fn point_i64(doc: &VtuDoc, name: &str) -> Option<Vec<i64>> {
    doc.point_array(name)
        .map(|a| (0..a.data.len()).map(|i| a.data.get_i64(i)).collect())
}

fn cell_i64(doc: &VtuDoc, name: &str) -> Option<Vec<i64>> {
    doc.cell_array(name)
        .map(|a| (0..a.data.len()).map(|i| a.data.get_i64(i)).collect())
}

// AI-FUNC-SUMMARY: Decode a §2.3 end-offset set table into per-key member lists; returns Vec<Vec<i64>>; side effects: none.
fn decode_set_table(doc: &VtuDoc, prefix: &str) -> Vec<Vec<i64>> {
    let offsets = field_i64(doc, &format!("{prefix}Offsets"));
    let comps = field_i64(doc, &format!("{prefix}Components"));
    let mut out = Vec::with_capacity(offsets.len());
    let mut start = 0usize;
    for &end in &offsets {
        let end = (end.max(0) as usize).min(comps.len());
        out.push(if start <= end {
            comps[start..end].to_vec()
        } else {
            Vec::new()
        });
        start = end;
    }
    out
}

impl<'a> MeshView<'a> {
    // AI-FUNC-SUMMARY: Partition cells by kind and derive the scale and domain box; returns MeshView; side effects: none.
    fn new(doc: &'a VtuDoc) -> Self {
        let mut tets = Vec::new();
        let mut faces = Vec::new();
        let mut curves = Vec::new();
        for (i, &t) in doc.types.iter().enumerate() {
            match t {
                VTK_TETRA => tets.push(i),
                VTK_TRIANGLE => faces.push(i),
                VTK_POLY_LINE => curves.push(i),
                _ => {}
            }
        }
        let dmin = field_f64(doc, "DomainMin");
        let dmax = field_f64(doc, "DomainMax");
        let domain = if dmin.len() == 3 && dmax.len() == 3 {
            Some((
                Vec3::new(dmin[0], dmin[1], dmin[2]),
                Vec3::new(dmax[0], dmax[1], dmax[2]),
            ))
        } else {
            None
        };
        let (mut lo, mut hi) = (
            Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY),
            Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY),
        );
        for p in &doc.points {
            if p.x.is_finite() && p.y.is_finite() && p.z.is_finite() {
                lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
            }
        }
        let diag = if lo.x.is_finite() && hi.x.is_finite() {
            vec_len(hi.sub(lo)).max(f64::MIN_POSITIVE)
        } else {
            1.0
        };
        MeshView {
            doc,
            tets,
            faces,
            curves,
            diag,
            domain,
        }
    }

    // AI-FUNC-SUMMARY: Corner points of tet cell `c`; returns [Vec3; 4]; side effects: none.
    fn tet_points(&self, c: usize) -> [Vec3; 4] {
        let n = self.doc.cell(c);
        [
            self.doc.points[n[0] as usize],
            self.doc.points[n[1] as usize],
            self.doc.points[n[2] as usize],
            self.doc.points[n[3] as usize],
        ]
    }
}

// AI-FUNC-SUMMARY: Read a field-data array as f64 values; returns Vec<f64> (empty when absent); side effects: none.
fn field_f64(doc: &VtuDoc, name: &str) -> Vec<f64> {
    doc.field_array(name)
        .map(|a| (0..a.data.len()).map(|i| a.data.get_f64(i)).collect())
        .unwrap_or_default()
}

// AI-FUNC-SUMMARY: Euclidean length of a vector (types::Vec3 exposes only dot/cross); returns f64; side effects: none.
fn vec_len(v: Vec3) -> f64 {
    v.dot(v).sqrt()
}

// AI-FUNC-SUMMARY: Squared Euclidean length of a vector; returns f64; side effects: none.
fn vec_len2(v: Vec3) -> f64 {
    v.dot(v)
}

// AI-FUNC-SUMMARY: Sorted 3-node key identifying a triangular face regardless of winding; returns [i64; 3]; side effects: none.
fn face_key(a: i64, b: i64, c: i64) -> [i64; 3] {
    let mut k = [a, b, c];
    k.sort_unstable();
    k
}

const TET_FACES: [[usize; 3]; 4] = [[1, 2, 3], [0, 3, 2], [0, 1, 3], [0, 2, 1]];

// AI-FUNC-SUMMARY: Squared distance from a point to a triangle (closest-point clamp); returns f64; side effects: none.
pub(crate) fn point_triangle_dist2(p: Vec3, a: Vec3, b: Vec3, c: Vec3) -> f64 {
    let ab = b.sub(a);
    let ac = c.sub(a);
    let ap = p.sub(a);
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    if d1 <= 0.0 && d2 <= 0.0 {
        return ap.dot(ap);
    }
    let bp = p.sub(b);
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return bp.dot(bp);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let t = d1 / (d1 - d3);
        return vec_len2(p.sub(a.add(ab.scale(t))));
    }
    let cp = p.sub(c);
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return cp.dot(cp);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let t = d2 / (d2 - d6);
        return vec_len2(p.sub(a.add(ac.scale(t))));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let t = (d4 - d3) / ((d4 - d3) + (d5 - d6));
        return vec_len2(p.sub(b.add(c.sub(b).scale(t))));
    }
    let denom = 1.0 / (va + vb + vc);
    let v = vb * denom;
    let w = vc * denom;
    vec_len2(p.sub(a.add(ab.scale(v)).add(ac.scale(w))))
}

// ------------------------------------------------------------------- checks

// AI-FUNC-SUMMARY:
// Purpose: Optional verifier inputs that need out-of-document context.
// Notes: `expected_stage` is parsed from a snapshot filename (`sNN`) by the
//   pipeline and cross-checked against `StageIndex` by [V12] (SPEC §3, T-C6).
//   `None` (the default) skips the filename cross-check, for non-snapshot inputs.
#[derive(Debug, Clone, Default)]
pub struct VerifyOptions {
    pub expected_stage: Option<u8>,
    /// The document is being verified **as the deliverable** (contracts §4.4): `[V3]` then
    /// tests the domain box strictly whatever `StageIndex` says - every used node inside it,
    /// every free face on it, and the tets filling it. Stated by the caller, never inferred.
    pub delivered: bool,
    /// The input surfaces, per component, in the mesh's own coordinates. Empty makes
    /// [V5] report SKIPPED with the reason, exactly as before it was implementable.
    pub surfaces: Vec<SurfaceComponent>,
    /// The companion Abaqus INP's text, when one is given (`mesh_verify.inp`): `[V10]` cross-checks
    /// it against the document by identity - node `i` is point `i-1`, element `c` is tet cell `c-1` -
    /// and every set and surface against the arrays it was written from. `None` leaves [V10]
    /// SKIPPED with the reason.
    pub inp: Option<String>,
}

impl VerifyOptions {
    // AI-FUNC-SUMMARY: Build options from a snapshot filename's parsed stage; returns VerifyOptions; side effects: none.
    pub fn from_path(path: &std::path::Path) -> Self {
        VerifyOptions {
            expected_stage: crate::meshgen::snapshot::Stage::from_path(path).map(|s| s.index()),
            delivered: false, inp: None,
            surfaces: Vec::new(),
        }
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Run the check catalog over a contract or external VTU.
// Inputs: the loaded document and the configured gates.
// Returns: VerifyReport with one section per catalog entry, in contract order.
// Side effects: None.
// Notes: Checks that need data this document does not carry report SKIPPED with a
//   reason naming the missing array or the producing stage - never silently omitted.
pub fn verify(doc: &VtuDoc, gates: &VerifyGates) -> VerifyReport {
    verify_with_options(doc, gates, VerifyOptions::default())
}

// AI-FUNC-SUMMARY:
// Purpose: Run the check catalog with out-of-document options (e.g. the snapshot
//   stage parsed from the filename, for the [V12] StageIndex cross-check).
// Inputs: the loaded document, the configured gates, and the options.
// Returns: VerifyReport with one section per catalog entry, in contract order.
// Side effects: None; with `RUSTMSPT_TIME_STAGES` set, prints `[VERIFY-TIME]` per check.
// Notes: `verify` delegates here with default options for backward compatibility. `[V1]`-`[V3]`
//   run together, then every later check as its own rayon task; the sections are assembled in
//   contract order and each check is a pure function of the view, so the report is byte-identical
//   to a serial run.
pub fn verify_with_options(
    doc: &VtuDoc,
    gates: &VerifyGates,
    options: VerifyOptions,
) -> VerifyReport {
    verify_with_effective(doc, gates, options, None)
}

/// The frozen effective surface a feature-envelope mesh names (contracts §5.1): its file's
/// SHA-256 as the caller computed it, and its triangles.
#[derive(Debug, Clone)]
pub struct EffectiveInput {
    pub sha256: String,
    pub tris: Vec<[Vec3; 3]>,
    /// The frozen reference (`<stem>_reference.stl`) the effective surface was simplified from,
    /// when supplied: its hash and triangles.
    pub reference: Option<(String, Vec<[Vec3; 3]>)>,
}

// AI-FUNC-SUMMARY:
// Purpose: `verify_with_options` with the frozen effective surface a feature-envelope mesh names, when the caller has it.
// Inputs: the document, the gates, the options, and the effective surface (None: not supplied).
// Returns: VerifyReport.
// Side effects: None.
// Notes: [V13] fails a document that names an effective surface (`EffectiveSurfaceSha256`) when
//   none is supplied or the supplied one's hash differs; a missing target is never skipped into a pass.
pub fn verify_with_effective(
    doc: &VtuDoc,
    gates: &VerifyGates,
    options: VerifyOptions,
    effective: Option<&EffectiveInput>,
) -> VerifyReport {
    let view = MeshView::new(doc);
    let cap = gates.max_items_per_section;
    let options_inp = options.inp.clone();
    let stage_index = field_i64(doc, "StageIndex").first().copied();
    let surface_stage = matches!(stage_index, Some(0..=3));
    // The delivered file (contracts §1, D-18) is the tets-only volume: it carries the
    // contract's tables but none of the tagged faces or curve cells they index, so the
    // checks that read those cells - [V6]'s declaration rules, [V7], [V9] - have nothing to
    // measure there and would report the missing cells as defects. They run on the
    // `_contract.vtu` beside it; here they skip with that reason.
    let primary_volume = matches!(
        crate::meshgen::contract::contract_strength(doc),
        crate::meshgen::contract::ContractStrength::PrimaryVolume
    ) && view.faces.is_empty()
        && view.curves.is_empty();
    const ON_CONTRACT: &str = "the delivered tets-only volume carries no tagged faces or curve \
        cells; this check reads them and runs on the `_contract.vtu` beside it (contracts D-18)";

    let quality: Vec<TetQuality> = {
        use rayon::prelude::*;
        view.tets.par_iter().map(|&c| tet_quality(view.tet_points(c))).collect()
    };
    let mut fidelity: Vec<FaceFidelity> = Vec::new();

    // **Every check is a pure function of the same read-only view, so they run at once.**
    // `mesh-verify` was single-threaded and dominated an acceptance matrix's wall time; the
    // checks after `[V3]` (whose face-owner map several of them read) are independent, so each
    // runs as its own rayon task and the sections are assembled in their fixed order afterwards.
    // Nothing a check computes depends on another's result or on scheduling, so the report is
    // byte-identical to the serial one.
    let timing = std::env::var_os("RUSTMSPT_TIME_STAGES").is_some();
    let timed = |name: &str, run: &dyn Fn() -> VerifySection| -> VerifySection {
        let start = std::time::Instant::now();
        let out = run();
        if timing {
            eprintln!("[VERIFY-TIME] {name} {:.2}s", start.elapsed().as_secs_f64());
        }
        out
    };
    let start = std::time::Instant::now();
    let ((v1, v2), (v3, face_owners)) = rayon::join(
        || {
            rayon::join(
                || timed("V1", &|| check_v1(&view, &quality, cap)),
                || timed("V2", &|| check_v2(&view, gates, cap)),
            )
        },
        || check_v3(&view, gates, cap, stage_index, options.delivered),
    );
    if timing {
        eprintln!("[VERIFY-TIME] V1-V3 {:.2}s", start.elapsed().as_secs_f64());
    }
    let face_owners = &face_owners;
    let mut slots: [Option<VerifySection>; 9] = Default::default();
    let mut v13_fidelity: Vec<FaceFidelity> = Vec::new();
    {
        let [s4, s5, s6, s7, s8, s9, s12, s13, _] = &mut slots;
        let v13_fidelity = &mut v13_fidelity;
        rayon::scope(|scope| {
            scope.spawn(|_| *s4 = Some(timed("V4", &|| check_v4(&view, &quality, gates, cap))));
            scope.spawn(|_| {
                *s5 = Some(timed("V5", &|| check_v5(&view, &options.surfaces, gates, cap)))
            });
            scope.spawn(|_| {
                *s6 = Some(timed("V6", &|| {
                    check_v6(&view, face_owners, surface_stage, stage_index, primary_volume, cap)
                }))
            });
            scope.spawn(|_| {
                *s7 = Some(if primary_volume {
                    VerifySection::skipped("V7", "Sheets & thin", ON_CONTRACT)
                } else if surface_stage {
                    VerifySection::skipped(
                        "V7",
                        "Sheets & thin",
                        "surface-stage snapshots s00-s03 do not contain the volume cells required by V7",
                    )
                } else {
                    timed("V7", &|| check_v7(&view, face_owners, cap))
                })
            });
            scope.spawn(|_| {
                *s8 = Some(if surface_stage && !primary_volume {
                    VerifySection::skipped(
                        "V8",
                        "Partitions",
                        "surface-stage snapshots s00-s03 do not contain partitions required by V8",
                    )
                } else {
                    timed("V8", &|| check_v8(&view, face_owners, gates, cap))
                })
            });
            scope.spawn(|_| {
                *s9 = Some(if primary_volume {
                    VerifySection::skipped("V9", "Junctions", ON_CONTRACT)
                } else if surface_stage {
                    VerifySection::skipped(
                        "V9",
                        "Junctions",
                        "surface-stage snapshots s00-s03 carry no volume cells, so there are no junction edges to check",
                    )
                } else {
                    timed("V9", &|| check_v9(&view, face_owners, gates, cap))
                })
            });
            scope.spawn(|_| *s12 = Some(timed("V12", &|| check_v12(&view, cap, &options))));
            scope.spawn(|_| {
                *s13 = Some(if surface_stage {
                    VerifySection::skipped(
                        "V13",
                        "Interface fidelity",
                        "surface-stage snapshots s00-s03 carry no volume cells, so they have no material \
                         boundary to measure",
                    )
                } else {
                    let start = std::time::Instant::now();
                    let out = check_v13(&view, face_owners, &options.surfaces, gates, cap, v13_fidelity, effective);
                    if timing {
                        eprintln!("[VERIFY-TIME] V13 {:.2}s", start.elapsed().as_secs_f64());
                    }
                    out
                })
            });
        });
    }
    fidelity.extend(v13_fidelity);
    let take = |slot: &mut Option<VerifySection>| slot.take().expect("every check slot is filled");
    let mut sections = vec![v1, v2, v3];
    sections.push(take(&mut slots[0]));
    sections.push(take(&mut slots[1]));
    sections.push(take(&mut slots[2]));
    sections.push(take(&mut slots[3]));
    sections.push(take(&mut slots[4]));
    sections.push(take(&mut slots[5]));
    sections.push(check_v10(doc, options_inp.as_deref(), cap));
    sections.push(VerifySection::skipped(
        "V11",
        "Compare mode",
        "compares two files; run `mesh-verify --compare a.vtu b.vtu [--mode strict|topology]`",
    ));
    sections.push(take(&mut slots[6]));
    sections.push(take(&mut slots[7]));
    if timing {
        eprintln!("[VERIFY-TIME] total {:.2}s", start.elapsed().as_secs_f64());
    }

    let (mut fail, mut warn, mut info) = (0, 0, 0);
    let (mut run, mut skipped) = (0, 0);
    for s in &mut sections {
        s.finish();
        if s.status == CheckStatus::Skipped {
            skipped += 1;
        } else {
            run += 1;
        }
        fail += s.fail_count;
        warn += s.warn_count;
        info += s.info_count;
    }

    let gv = field_i64(doc, "GeneratorVersion");
    VerifyReport {
        input: String::new(),
        schema_version: field_i64(doc, "SchemaVersion").first().copied(),
        stage_index,
        config_hash: field_i64(doc, "ConfigHash").first().map(|&v| v as u64),
        determinism_mode: field_i64(doc, "DeterminismMode").first().copied(),
        generator_version: (gv.len() == 3).then(|| [gv[0], gv[1], gv[2]]),
        sections,
        fail,
        warn,
        info,
        checks_run: run,
        checks_skipped: skipped,
        warn_is_fatal: gates.warn_is_fatal,
        fidelity,
    }
}

// AI-FUNC-SUMMARY: [V1] Cells — non-positive volume, repeated nodes, duplicate cells, non-finite coordinates; returns VerifySection; side effects: none.
fn check_v1(view: &MeshView, quality: &[TetQuality], cap: usize) -> VerifySection {
    let mut s = VerifySection::new("V1", "Cells");
    let mut negative = 0usize;

    for (p, i) in view.doc.points.iter().zip(0i64..) {
        if !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()) {
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V1.non_finite",
                format!("point {i} has a non-finite coordinate"),
            );
            item.point_ids.push(i);
            s.push(item, cap);
        }
    }

    for (idx, &c) in view.tets.iter().enumerate() {
        if quality[idx].volume <= 0.0 {
            negative += 1;
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V1.negative_volume",
                format!("tet cell {c} has signed volume {:.6e}", quality[idx].volume),
            );
            item.cell_ids.push(c as i64);
            item.coordinates.push(centroid(view, c));
            s.push(item, cap);
        }
    }

    for &c in view.tets.iter().chain(view.faces.iter()) {
        let nodes = view.doc.cell(c);
        let mut sorted = nodes.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        if sorted.len() != nodes.len() {
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V1.repeated_node",
                format!("cell {c} references the same node more than once"),
            );
            item.cell_ids.push(c as i64);
            s.push(item, cap);
        }
    }

    let mut seen: HashMap<(u8, Vec<i64>), usize> = HashMap::new();
    for c in 0..view.doc.num_cells() {
        let mut key = view.doc.cell(c).to_vec();
        key.sort_unstable();
        if let Some(&first) = seen.get(&(view.doc.types[c], key.clone())) {
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V1.duplicate_cell",
                format!("cell {c} duplicates cell {first}"),
            );
            item.cell_ids.extend([c as i64, first as i64]);
            s.push(item, cap);
        } else {
            seen.insert((view.doc.types[c], key), c);
        }
    }

    s.metric("tets", view.tets.len() as f64);
    s.metric("negative_volume", negative as f64);
    s
}

// AI-FUNC-SUMMARY: Centroid of a cell's nodes; returns Vec3; side effects: none.
fn centroid(view: &MeshView, c: usize) -> Vec3 {
    let n = view.doc.cell(c);
    let mut acc = Vec3::new(0.0, 0.0, 0.0);
    for &i in n {
        acc = acc.add(view.doc.points[i as usize]);
    }
    acc.scale(1.0 / n.len().max(1) as f64)
}

// AI-FUNC-SUMMARY: [V2] Nodes — coincident duplicates (quantized key) and unreferenced nodes; returns VerifySection; side effects: none.
fn check_v2(view: &MeshView, gates: &VerifyGates, cap: usize) -> VerifySection {
    let mut s = VerifySection::new("V2", "Nodes");
    let q = gates.duplicate_node_tol_frac * view.diag;
    let mut seen: HashMap<(i64, i64, i64), usize> = HashMap::new();
    let mut dups = 0usize;
    for (i, p) in view.doc.points.iter().enumerate() {
        if !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()) {
            continue;
        }
        let key = node_key(*p, q);
        if let Some(&first) = seen.get(&key) {
            dups += 1;
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V2.duplicate_node",
                format!("node {i} is coincident with node {first}"),
            );
            item.point_ids.extend([i as i64, first as i64]);
            item.coordinates.push(*p);
            s.push(item, cap);
        } else {
            seen.insert(key, i);
        }
    }

    let mut used = vec![false; view.doc.points.len()];
    for &n in &view.doc.connectivity {
        if n >= 0 && (n as usize) < used.len() {
            used[n as usize] = true;
        }
    }
    let unref = used.iter().filter(|&&u| !u).count();
    for (i, u) in used.iter().enumerate() {
        if !u {
            let mut item = VerifyItem::bare(
                Severity::Warn,
                "V2.unreferenced_node",
                format!("node {i} is not referenced by any cell"),
            );
            item.point_ids.push(i as i64);
            item.coordinates.push(view.doc.points[i]);
            s.push(item, cap);
        }
    }
    s.metric("points", view.doc.points.len() as f64);
    s.metric("duplicate_nodes", dups as f64);
    s.metric("unreferenced_nodes", unref as f64);
    s
}

// AI-FUNC-SUMMARY:
// Purpose: [V3] Conformity — face sharing, boundary leaks, hanging nodes, non-manifold edges.
// Returns: the section plus the tet-face ownership map, reused by [V7] and [V8].
// Side effects: None.
fn check_v3(
    view: &MeshView,
    gates: &VerifyGates,
    cap: usize,
    stage_index: Option<i64>,
    delivered: bool,
) -> (VerifySection, HashMap<[i64; 3], Vec<usize>>) {
    // Before the cut (S8) the mesh is the background lattice, whose boundary is the
    // octree hull rather than the domain box: the lattice covers a cube around the
    // domain and overhangs it by up to one coarse cell per axis, which is exactly
    // what S8 trims. Reporting that as a leak would fail every pre-cut snapshot on a
    // non-cubic domain. Face sharing, hanging nodes and manifoldness - the real
    // content of Theorem T1 - still apply and are still FAIL.
    let pre_cut = matches!(stage_index, Some(5..=7));
    let mut s = VerifySection::new("V3", "Conformity");
    let v3_timing = std::env::var_os("RUSTMSPT_TIME_STAGES").is_some();
    let mut v3_clock = std::time::Instant::now();
    let mut owners: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for &c in &view.tets {
        let n = view.doc.cell(c).to_vec();
        for f in TET_FACES.iter() {
            owners
                .entry(face_key(n[f[0]], n[f[1]], n[f[2]]))
                .or_default()
                .push(c);
        }
    }

    let tagged: std::collections::HashSet<[i64; 3]> = view
        .faces
        .iter()
        .map(|&c| {
            let n = view.doc.cell(c);
            face_key(n[0], n[1], n[2])
        })
        .collect();

    let plane_tol = gates.plane_tol_frac * view.diag;
    // The background lattice is a cube around the domain and overhangs it by up to one coarse
    // cell per axis, so on such a mesh the outer boundary is the octree hull and a single-sided
    // face out in the overhang is the mesh's own outside rather than a leak. That is admitted
    // **only while the overhang is legitimate** - `StageIndex` 5-8, before the trim - and never
    // on a document verified as delivered (contracts §4.4, plan MG-03). At `891badc` the hull
    // was built whenever the mesh's own extent exceeded the declared domain, at every stage, so
    // a final mesh twice the size of its box passed: a mesh past the box is a leak, not a
    // bigger box.
    let relaxable = !delivered && matches!(stage_index, Some(5..=8));
    let hull = view.domain.and_then(|(lo, hi)| {
        let mut min = view.doc.points.first().copied()?;
        let mut max = min;
        for p in &view.doc.points {
            min = Vec3::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
            max = Vec3::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
        }
        let overhangs = min.x < lo.x - plane_tol
            || min.y < lo.y - plane_tol
            || min.z < lo.z - plane_tol
            || max.x > hi.x + plane_tol
            || max.y > hi.y + plane_tol
            || max.z > hi.z + plane_tol;
        overhangs.then_some((min, max))
    });
    let hull = match hull {
        Some(h) if relaxable => {
            s.push(
                VerifyItem::bare(
                    Severity::Info,
                    "V3.pre_trim_overhang",
                    format!(
                        "the mesh overhangs the domain box; single-sided faces on its own hull are \
                         accepted because StageIndex {} precedes the trim (contracts §4.4)",
                        stage_index.unwrap_or(-1)
                    ),
                ),
                cap,
            );
            s.metric("hull_relaxation_stage", stage_index.unwrap_or(-1) as f64);
            Some(h)
        }
        _ => None,
    };
    let strict_box = !relaxable && view.domain.is_some();
    if strict_box {
        strict_domain_box(view, plane_tol, cap, &mut s);
    }
    if v3_timing {
        eprintln!("[VERIFY-TIME] V3 owners+box {:.2}s", v3_clock.elapsed().as_secs_f64());
        v3_clock = std::time::Instant::now();
    }
    let (mut multi, mut leaks, mut boundary) = (0usize, 0usize, 0usize);
    let mut interface_cracks = 0usize;
    let mut keys: Vec<&[i64; 3]> = owners.keys().collect();
    keys.sort_unstable();
    for k in keys {
        let cells = &owners[k];
        if cells.len() >= 3 {
            multi += 1;
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V3.multi_shared_face",
                format!(
                    "face ({}, {}, {}) is shared by {} tets",
                    k[0],
                    k[1],
                    k[2],
                    cells.len()
                ),
            );
            item.point_ids.extend_from_slice(k);
            item.cell_ids.extend(cells.iter().map(|&c| c as i64));
            item.coordinates.push(face_centroid(view, k));
            s.push(item, cap);
        } else if cells.len() == 1 {
            boundary += 1;
            // A face with one adjacent tet is legitimate only on the domain boundary.
            // Being *tagged* does not excuse it: an interface between two materials sits
            // inside the volume and must have an element on each side. Excusing tagged
            // faces here made every crack along an interface invisible to `[V3]` - the
            // mesh reported "conformity clean" while ParaView's Feature Edges showed the
            // whole interface web, because those faces really were surface boundaries.
            // A cracked mesh is not a mesh a solver can assemble.
            let on_boundary = on_domain_plane(view, k, plane_tol, hull);
            if tagged.contains(k) && !on_boundary {
                interface_cracks += 1;
                if !pre_cut {
                    let mut item = VerifyItem::bare(
                        Severity::Fail,
                        "V3.interface_crack",
                        format!(
                            "tagged face ({}, {}, {}) has only one adjacent tet - the volume is open along the interface here",
                            k[0], k[1], k[2]
                        ),
                    );
                    item.point_ids.extend_from_slice(k);
                    item.cell_ids.push(cells[0] as i64);
                    item.coordinates.push(face_centroid(view, k));
                    s.push(item, cap);
                }
            }
            if !tagged.contains(k) && !on_boundary {
                leaks += 1;
                if pre_cut {
                    continue;
                }
                let mut item = VerifyItem::bare(
                    Severity::Fail,
                    "V3.boundary_leak",
                    format!(
                        "face ({}, {}, {}) has one adjacent tet but is neither tagged nor on a domain plane",
                        k[0], k[1], k[2]
                    ),
                );
                item.point_ids.extend_from_slice(k);
                item.cell_ids.push(cells[0] as i64);
                item.coordinates.push(face_centroid(view, k));
                s.push(item, cap);
            }
        }
    }

    // Folded faces (plan M-1.0, found by the MG-08 validator's side-element rule): two tets
    // sharing a face must lie on OPPOSITE sides of it. Each can be positively oriented and the
    // face can have exactly two owners while both apexes sit on the same side - the two
    // elements then overlap, and neither `[V1]` (one tet at a time) nor the face-count rules
    // above (combinatorics only) can see it. A-3 at `0a8eb1c` carries 466 such faces, every
    // one between two junction pieces, and its tets sum to 1 + 3.4e-6 of the unit box.
    if v3_timing {
        eprintln!("[VERIFY-TIME] V3 face scan {:.2}s", v3_clock.elapsed().as_secs_f64());
        v3_clock = std::time::Instant::now();
    }
    let mut folded = 0usize;
    let mut fold_keys: Vec<&[i64; 3]> = owners.keys().filter(|k| owners[*k].len() == 2).collect();
    fold_keys.sort_unstable();
    for k in fold_keys {
        let cells = &owners[k];
        let p = |n: i64| view.doc.points[n as usize];
        let side = |c: usize| {
            let t = view.doc.cell(c);
            let apex = t.iter().copied().find(|n| !k.contains(n)).unwrap_or(k[0]);
            orient3d(p(k[0]), p(k[1]), p(k[2]), p(apex))
        };
        let (a, b) = (side(cells[0]), side(cells[1]));
        if a == 0.0 || b == 0.0 || (a > 0.0) != (b > 0.0) {
            continue;
        }
        folded += 1;
        let mut item = VerifyItem::bare(
            Severity::Fail,
            "V3.folded_face",
            format!(
                "tets {} and {} share face ({}, {}, {}) but lie on the same side of it - the two \
                 elements overlap",
                cells[0], cells[1], k[0], k[1], k[2]
            ),
        );
        item.point_ids.extend_from_slice(k);
        item.cell_ids.push(cells[0] as i64);
        item.cell_ids.push(cells[1] as i64);
        item.coordinates.push(face_centroid(view, k));
        s.push(item, cap);
    }
    s.metric("folded_faces", folded as f64);

    if v3_timing {
        eprintln!("[VERIFY-TIME] V3 folded {:.2}s", v3_clock.elapsed().as_secs_f64());
        v3_clock = std::time::Instant::now();
    }
    // hanging nodes: a node lying on a face triangle it is not a vertex of
    let tol = gates.hanging_tol_frac * view.diag;
    let hanging = hanging_nodes(view, &owners, tol);
    for (node, face) in hanging.iter() {
        let mut item = VerifyItem::bare(
            Severity::Fail,
            "V3.hanging_node",
            format!(
                "node {node} lies on face ({}, {}, {}) without being one of its vertices",
                face[0], face[1], face[2]
            ),
        );
        item.point_ids.push(*node);
        item.coordinates.push(view.doc.points[*node as usize]);
        s.push(item, cap);
    }

    if v3_timing {
        eprintln!("[VERIFY-TIME] V3 hanging {:.2}s", v3_clock.elapsed().as_secs_f64());
        v3_clock = std::time::Instant::now();
    }
    // non-manifold edges: around an interior edge the incident face count must equal
    // the incident tet count; a boundary edge has exactly one more face than tets
    // Built as sorted vectors rather than a map of sets: every (edge, tet) and (edge, face)
    // incidence is listed, sorted in parallel and run-length counted. The counts, and the
    // ascending edge order the findings are reported in, are the map's exactly.
    use rayon::prelude::*;
    let mut edge_tet: Vec<(i64, i64)> = Vec::with_capacity(view.tets.len() * 6);
    let mut edge_face: Vec<((i64, i64), [i64; 3])> = Vec::with_capacity(view.tets.len() * 12);
    for &c in &view.tets {
        let n = view.doc.cell(c).to_vec();
        for i in 0..4 {
            for j in (i + 1)..4 {
                edge_tet.push((n[i].min(n[j]), n[i].max(n[j])));
            }
        }
        for f in TET_FACES.iter() {
            let k = face_key(n[f[0]], n[f[1]], n[f[2]]);
            for i in 0..3 {
                for j in (i + 1)..3 {
                    edge_face.push(((k[i].min(k[j]), k[i].max(k[j])), k));
                }
            }
        }
    }
    edge_tet.par_sort_unstable();
    edge_face.par_sort_unstable();
    edge_face.dedup();
    let mut nonmanifold = 0usize;
    let mut at_face = 0usize;
    let mut at_tet = 0usize;
    while at_tet < edge_tet.len() {
        let e = edge_tet[at_tet];
        let mut nt = 0usize;
        while at_tet < edge_tet.len() && edge_tet[at_tet] == e {
            nt += 1;
            at_tet += 1;
        }
        while at_face < edge_face.len() && edge_face[at_face].0 < e {
            at_face += 1;
        }
        let (mut nf, mut bnd) = (0usize, 0usize);
        while at_face < edge_face.len() && edge_face[at_face].0 == e {
            nf += 1;
            if owners.get(&edge_face[at_face].1).map(|v| v.len()) == Some(1) {
                bnd += 1;
            }
            at_face += 1;
        }
        let e = &e;
        let expected = if bnd == 0 { nt } else { nt + 1 };
        if nf != expected {
            nonmanifold += 1;
            let mut item = VerifyItem::bare(
                Severity::Warn,
                "V3.non_manifold_edge",
                format!(
                    "edge ({}, {}) has {nf} incident faces around {nt} tets (expected {expected})",
                    e.0, e.1
                ),
            );
            item.point_ids.extend([e.0, e.1]);
            s.push(item, cap);
        }
    }

    if pre_cut {
        s.push(
            VerifyItem::bare(
                Severity::Info,
                "V3.deferred",
                format!(
                    "{leaks} boundary face(s) off the domain planes are the pre-cut lattice hull, \
                     not leaks; the domain trim is stage S8"
                ),
            ),
            cap,
        );
    }
    s.metric("interior_faces", (owners.len() - boundary) as f64);
    s.metric("boundary_faces", boundary as f64);
    s.metric("multi_shared_faces", multi as f64);
    s.metric("boundary_leaks", leaks as f64);
    s.metric("interface_cracks", interface_cracks as f64);
    s.metric("hanging_nodes", hanging.len() as f64);
    s.metric("non_manifold_edges", nonmanifold as f64);
    (s, owners)
}

// AI-FUNC-SUMMARY: Centroid of a face key's three nodes; returns Vec3; side effects: none.
fn face_centroid(view: &MeshView, k: &[i64; 3]) -> Vec3 {
    view.doc.points[k[0] as usize]
        .add(view.doc.points[k[1] as usize])
        .add(view.doc.points[k[2] as usize])
        .scale(1.0 / 3.0)
}

// AI-FUNC-SUMMARY:
// Purpose: Contracts §4.4's two box conditions a free-face test cannot see: every node some tet uses lies inside [DomainMin, DomainMax], and the tets' total volume equals the box's.
// Inputs: the view (with a declared domain), the plane tolerance, the item cap, the [V3] section.
// Returns: None.
// Side effects: pushes `V3.outside_domain` (one per node) and `V3.box_volume`; records `nodes_outside_domain` and `box_volume_error`.
// Notes: Run only where the hull relaxation is not admitted. The volume test uses `[V6]`'s 1 %
//   relative tolerance, as §4.4 states; an interior cavity is also a boundary leak.
fn strict_domain_box(view: &MeshView, tol: f64, cap: usize, s: &mut VerifySection) {
    let Some((lo, hi)) = view.domain else {
        return;
    };
    let mut used = vec![false; view.doc.points.len()];
    let mut volume = 0.0f64;
    for &c in &view.tets {
        let n = view.doc.cell(c);
        for &i in n {
            used[i as usize] = true;
        }
        let p = view.tet_points(c);
        volume += p[1].sub(p[0]).cross(p[2].sub(p[0])).dot(p[3].sub(p[0])).abs() / 6.0;
    }
    let mut outside = 0usize;
    for (i, p) in view.doc.points.iter().enumerate() {
        if !used[i] {
            continue;
        }
        let inside = p.x >= lo.x - tol
            && p.y >= lo.y - tol
            && p.z >= lo.z - tol
            && p.x <= hi.x + tol
            && p.y <= hi.y + tol
            && p.z <= hi.z + tol;
        if inside {
            continue;
        }
        outside += 1;
        let mut item = VerifyItem::bare(
            Severity::Fail,
            "V3.outside_domain",
            format!("node {i} lies outside the domain box, and this stage has no overhang to excuse it"),
        );
        item.point_ids.push(i as i64);
        item.coordinates.push(*p);
        s.push(item, cap);
    }
    s.metric("nodes_outside_domain", outside as f64);
    if view.tets.is_empty() {
        return;
    }
    let d = hi.sub(lo);
    let box_volume = d.x * d.y * d.z;
    if box_volume <= 0.0 {
        return;
    }
    let error = (volume - box_volume).abs() / box_volume;
    s.metric("box_volume_error", error);
    if error > 0.01 {
        s.push(
            VerifyItem::bare(
                Severity::Fail,
                "V3.box_volume",
                format!(
                    "the tets fill {volume:.6e} against the domain box's {box_volume:.6e} ({:.3}% \
                     off); the delivered mesh must fill its box exactly",
                    error * 100.0
                ),
            ),
            cap,
        );
    }
}

// AI-FUNC-SUMMARY: True when all three face nodes lie on one domain-box plane within tol, or on one plane of the octree hull when the mesh overhangs the box; returns bool; side effects: none.
fn on_domain_plane(view: &MeshView, k: &[i64; 3], tol: f64, hull: Option<(Vec3, Vec3)>) -> bool {
    let Some((lo, hi)) = view.domain else {
        return false;
    };
    let p: Vec<Vec3> = k.iter().map(|&i| view.doc.points[i as usize]).collect();
    for axis in 0..3 {
        let get = |v: &Vec3| match axis {
            0 => v.x,
            1 => v.y,
            _ => v.z,
        };
        if p.iter().all(|v| (get(v) - get(&lo)).abs() <= tol)
            || p.iter().all(|v| (get(v) - get(&hi)).abs() <= tol)
        {
            return true;
        }
        // The background lattice is a cube *around* the domain and overhangs it by up
        // to one coarse cell per axis, so on such a mesh the outer boundary is the
        // octree hull rather than the domain box, and a single-sided face on that
        // hull is the mesh's own outside rather than a leak - 128 of them on a
        // two-plate fixture whose mesh has no hole in it at all. The hull is taken as
        // the mesh's own bounding box, and only when it actually exceeds the domain;
        // testing "beyond the domain plane" instead would also swallow a detached
        // component sitting outside the box, which is a real defect and is what
        // `bad_detached_component.vtu` is for.
        if let Some((hull_lo, hull_hi)) = hull {
            if p.iter().all(|v| (get(v) - get(&hull_lo)).abs() <= tol)
                || p.iter().all(|v| (get(v) - get(&hull_hi)).abs() <= tol)
            {
                return true;
            }
        }
    }
    false
}

// AI-FUNC-SUMMARY:
// Purpose: Find nodes lying on a tet face they are not a vertex of (T-junctions).
// Inputs: mesh view, the face-ownership map, and an absolute distance tolerance.
// Returns: (node id, face key) pairs, deterministically ordered.
// Side effects: None.
// Notes: Candidate nodes come from a uniform spatial hash sized to the mean face extent,
//   so the scan is near-linear rather than points × faces.
fn hanging_nodes(
    view: &MeshView,
    owners: &HashMap<[i64; 3], Vec<usize>>,
    tol: f64,
) -> Vec<(i64, [i64; 3])> {
    let n_pts = view.doc.points.len();
    if n_pts == 0 || owners.is_empty() {
        return Vec::new();
    }
    let cell = (view.diag / (n_pts as f64).cbrt().max(1.0)).max(f64::MIN_POSITIVE);
    let hash = |p: Vec3| {
        (
            (p.x / cell).floor() as i64,
            (p.y / cell).floor() as i64,
            (p.z / cell).floor() as i64,
        )
    };
    let mut grid: HashMap<(i64, i64, i64), Vec<i64>> = HashMap::new();
    for (i, p) in view.doc.points.iter().enumerate() {
        if p.x.is_finite() && p.y.is_finite() && p.z.is_finite() {
            grid.entry(hash(*p)).or_default().push(i as i64);
        }
    }

    let mut keys: Vec<&[i64; 3]> = owners.keys().collect();
    keys.sort_unstable();
    // Each face is searched on its own; collected per face in key order and flattened, so the
    // list is the serial one on any thread count.
    use rayon::prelude::*;
    let per_face: Vec<Vec<(i64, [i64; 3])>> = keys.par_iter().map(|k| {
        let k = *k;
        let mut out = Vec::new();
        let (a, b, c) = (
            view.doc.points[k[0] as usize],
            view.doc.points[k[1] as usize],
            view.doc.points[k[2] as usize],
        );
        let lo = Vec3::new(
            a.x.min(b.x).min(c.x) - tol,
            a.y.min(b.y).min(c.y) - tol,
            a.z.min(b.z).min(c.z) - tol,
        );
        let hi = Vec3::new(
            a.x.max(b.x).max(c.x) + tol,
            a.y.max(b.y).max(c.y) + tol,
            a.z.max(b.z).max(c.z) + tol,
        );
        let (l, h) = (hash(lo), hash(hi));
        let mut candidates = Vec::new();
        for gx in l.0..=h.0 {
            for gy in l.1..=h.1 {
                for gz in l.2..=h.2 {
                    if let Some(v) = grid.get(&(gx, gy, gz)) {
                        candidates.extend_from_slice(v);
                    }
                }
            }
        }
        candidates.sort_unstable();
        candidates.dedup();
        for p in candidates {
            if k.contains(&p) {
                continue;
            }
            let pt = view.doc.points[p as usize];
            if pt.x < lo.x
                || pt.x > hi.x
                || pt.y < lo.y
                || pt.y > hi.y
                || pt.z < lo.z
                || pt.z > hi.z
            {
                continue;
            }
            if point_triangle_dist2(pt, a, b, c) <= tol * tol {
                out.push((p, *k));
            }
        }
        out
    }).collect();
    per_face.into_iter().flatten().collect()
}

// AI-FUNC-SUMMARY: [V4] Quality — aspect ratio, dihedral, scaled Jacobian distributions and gates; returns VerifySection; side effects: none.
fn check_v4(
    view: &MeshView,
    quality: &[TetQuality],
    gates: &VerifyGates,
    cap: usize,
) -> VerifySection {
    let mut s = VerifySection::new("V4", "Quality");
    if quality.is_empty() {
        s.status = CheckStatus::Skipped;
        s.skipped_reason = Some("no tetrahedral cells present".to_string());
        return s;
    }
    let n = quality.len() as f64;
    let mut worst_ar = 0.0f64;
    let mut min_dihedral = 180.0f64;
    let mut max_dihedral: f64 = 0.0;
    let mut min_sj = f64::INFINITY;
    let mut ar_over = 0usize;
    let mut low_dihedral = 0usize;
    // The owner's quality targets (2026-11-07), counted at fixed values beside the configurable
    // gates: max AR above 5 warns and above 10 fails; min dihedral below 10 deg warns and below
    // 5 deg fails. Counts only - the section's status still follows the gates. The AR here is the
    // owner's (2026-10-18: Abaqus-style, longest edge over shortest altitude, regular tet 1), the
    // one S9 optimises - not `TetQuality`'s circumradius over three inradii, which the gates and
    // `worst_aspect_ratio` keep. The two differ 5x to 500x on the matrix's worst tets.
    use rayon::prelude::*;
    let abaqus: Vec<f64> = view.tets.par_iter().map(|&c| crate::meshgen::improve::aspect_ratio(view.tet_points(c))).collect();
    let worst_abaqus = abaqus.iter().copied().fold(0.0f64, f64::max);
    let (mut ar_over_5, mut ar_over_10, mut dihedral_below_10, mut dihedral_below_5) = (0usize, 0usize, 0usize, 0usize);
    let (cos_10, cos_5) = (10.0f64.to_radians().cos(), 5.0f64.to_radians().cos());
    // gate on cosine, not on the reported degrees (SPEC_meshgen_numerics §8.1 rule 4)
    let low_cos = gates.low_dihedral_deg.to_radians().cos();
    let floor_cos = gates.min_dihedral_deg.to_radians().cos();
    let mut below_floor = 0usize;
    let mut below_floor_tets: Vec<usize> = Vec::new();
    for (i, q) in quality.iter().enumerate() {
        worst_ar = worst_ar.max(q.aspect_ratio);
        min_dihedral = min_dihedral.min(q.min_dihedral_deg);
        max_dihedral = max_dihedral.max(q.max_dihedral_deg);
        min_sj = min_sj.min(q.scaled_jacobian);
        if q.aspect_ratio > gates.max_ar_warn {
            ar_over += 1;
        }
        if q.max_dihedral_cos > low_cos {
            low_dihedral += 1;
        }
        ar_over_5 += usize::from(abaqus[i] > 5.0);
        ar_over_10 += usize::from(abaqus[i] > 10.0);
        dihedral_below_10 += usize::from(q.max_dihedral_cos > cos_10);
        dihedral_below_5 += usize::from(q.max_dihedral_cos > cos_5);
        if q.max_dihedral_cos > floor_cos {
            below_floor += 1;
            below_floor_tets.push(i);
        }
    }
    // Decision D-7: an angle the input forces is reported, not gated.
    let forced = input_forced_tets(view, &below_floor_tets, gates.min_dihedral_deg);
    let below_floor = below_floor - forced.len();

    let mut order: Vec<usize> = (0..quality.len()).collect();
    order.sort_by(|&a, &b| {
        quality[b]
            .aspect_ratio
            .partial_cmp(&quality[a].aspect_ratio)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(view.tets[a].cmp(&view.tets[b]))
    });
    for &i in order.iter().take(10) {
        if quality[i].aspect_ratio <= gates.max_ar_warn {
            break;
        }
        let c = view.tets[i];
        let mut item = VerifyItem::bare(
            Severity::Warn,
            "V4.aspect_ratio",
            format!(
                "tet cell {c}: aspect ratio {:.3} exceeds {:.3}",
                quality[i].aspect_ratio, gates.max_ar_warn
            ),
        );
        item.cell_ids.push(c as i64);
        item.coordinates.push(centroid(view, c));
        s.push(item, cap);
    }
    if !forced.is_empty() {
        let worst = forced.iter().map(|f| f.1).fold(f64::INFINITY, f64::min);
        s.push(
            VerifyItem::bare(
                Severity::Info,
                "V4.input_forced",
                format!(
                    "{} tets have a dihedral below the {:.1}° floor at an edge the input forces - a declared curve whose two faces in the tet are both interface faces (worst forcing angle {:.3}°); reported, not gated (decision D-7)",
                    forced.len(),
                    gates.min_dihedral_deg,
                    worst
                ),
            ),
            cap,
        );
        let mut order: Vec<&(usize, f64)> = forced.iter().collect();
        order.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal).then(a.0.cmp(&b.0)));
        for (i, angle) in order.into_iter().take(10) {
            let c = view.tets[*i];
            let mut item = VerifyItem::bare(
                Severity::Info,
                "V4.input_forced_element",
                format!("tet cell {c}: input-forced dihedral {angle:.3}°"),
            );
            item.cell_ids.push(c as i64);
            item.coordinates.push(centroid(view, c));
            s.push(item, cap);
        }
    }
    if below_floor > 0 {
        s.push(
            VerifyItem::bare(
                Severity::Warn,
                "V4.min_dihedral",
                format!(
                    "{below_floor} tets have a dihedral angle below the {:.1}° floor (worst {:.3}°)",
                    gates.min_dihedral_deg, min_dihedral
                ),
            ),
            cap,
        );
    }
    let share = low_dihedral as f64 / n;
    if share > gates.low_dihedral_share {
        s.push(
            VerifyItem::bare(
                Severity::Warn,
                "V4.low_dihedral_share",
                format!(
                    "{:.4}% of tets are below {:.1}° (gate {:.4}%)",
                    share * 100.0,
                    gates.low_dihedral_deg,
                    gates.low_dihedral_share * 100.0
                ),
            ),
            cap,
        );
    }

    s.metric("worst_aspect_ratio", worst_ar);
    s.metric("min_dihedral_deg", min_dihedral);
    s.metric("max_dihedral_deg", max_dihedral);
    s.metric("min_scaled_jacobian", min_sj);
    s.metric("aspect_ratio_over_gate", ar_over as f64);
    s.metric("below_low_dihedral", low_dihedral as f64);
    s.metric("worst_abaqus_aspect_ratio", worst_abaqus);
    s.metric("aspect_ratio_over_5", ar_over_5 as f64);
    s.metric("aspect_ratio_over_10", ar_over_10 as f64);
    s.metric("dihedral_below_10_deg", dihedral_below_10 as f64);
    s.metric("dihedral_below_5_deg", dihedral_below_5 as f64);
    s.metric("below_floor_input_forced", forced.len() as f64);
    s
}

// AI-FUNC-SUMMARY:
// Purpose: Decision D-7 - which of the tets below the dihedral floor are below it because the input is.
// Inputs: the mesh view, the indices (into `view.tets`) of the tets below the floor, the floor in degrees.
// Returns: (index into `view.tets`, the smallest forcing angle in degrees) for each forced tet, in input order.
// Side effects: None.
// Notes: A tet is input-forced when EVERY one of its edges whose dihedral is below the floor is an
//   edge of a declared curve (a polyline cell) and both of the tet's faces meeting at that edge are
//   tagged interface faces. Then the angle is the angle between two pieces of the input's surface
//   meeting along a sharp edge - a wedge thinner than the floor, which no element at that edge can
//   open. A tet with any other low edge is an ordinary quality defect and stays gated. Needs the
//   contract document: the tets-only delivered file has no faces or curves, so nothing is forced there.
fn input_forced_tets(view: &MeshView, below: &[usize], floor_deg: f64) -> Vec<(usize, f64)> {
    if below.is_empty() || view.faces.is_empty() || view.curves.is_empty() {
        return Vec::new();
    }
    let mut curve_edges: HashSet<[i64; 2]> = HashSet::new();
    for &c in &view.curves {
        let n = view.doc.cell(c);
        for w in n.windows(2) {
            curve_edges.insert([w[0].min(w[1]), w[0].max(w[1])]);
        }
    }
    let tagged: HashSet<[i64; 3]> = view
        .faces
        .iter()
        .map(|&c| {
            let n = view.doc.cell(c);
            face_key(n[0], n[1], n[2])
        })
        .collect();
    // The gate is on the cosine, as `[V4]`'s own (SPEC_meshgen_numerics §8.1 rule 4); `acos` only
    // reports the angle.
    let floor_cos = floor_deg.to_radians().cos();
    let mut out = Vec::new();
    for &i in below {
        let t = view.doc.cell(view.tets[i]);
        if t.len() != 4 {
            continue;
        }
        let p = |k: usize| view.doc.points[t[k] as usize];
        let mut forced_angle = f64::INFINITY;
        let mut all_forced = true;
        let mut any_low = false;
        for (a, b, c, d) in [(0, 1, 2, 3), (0, 2, 1, 3), (0, 3, 1, 2), (1, 2, 0, 3), (1, 3, 0, 2), (2, 3, 0, 1)] {
            let (pa, pb) = (p(a), p(b));
            let axis = pb.sub(pa);
            let l2 = axis.dot(axis);
            if l2 <= 0.0 {
                all_forced = false;
                break;
            }
            let perp = |q: Vec3| {
                let r = q.sub(pa);
                r.sub(axis.scale(r.dot(axis) / l2))
            };
            let (u, v) = (perp(p(c)), perp(p(d)));
            let den = (u.dot(u) * v.dot(v)).sqrt();
            let cos = if den > 0.0 { (u.dot(v) / den).clamp(-1.0, 1.0) } else { 1.0 };
            if cos <= floor_cos {
                continue;
            }
            let angle = cos.acos();
            any_low = true;
            let edge = [t[a].min(t[b]), t[a].max(t[b])];
            let on_curve = curve_edges.contains(&edge);
            let faces_tagged = tagged.contains(&face_key(t[a], t[b], t[c])) && tagged.contains(&face_key(t[a], t[b], t[d]));
            if on_curve && faces_tagged && angle > 0.0 {
                forced_angle = forced_angle.min(angle.to_degrees());
            } else {
                all_forced = false;
                break;
            }
        }
        if any_low && all_forced {
            out.push((i, forced_angle));
        }
    }
    out
}

// AI-FUNC-SUMMARY:
// Purpose: The components whose material boundary crosses a face without the face declaring them.
// Inputs: the inside-sets of the two tets sharing the face, and the components tagged on the face.
// Returns: the components of the symmetric difference the face does not declare, sorted and unique.
// Side effects: None.
// Notes: This is the predicate `[V6]`'s region-adjacency rule cannot express. That rule compares
//   the *size* of the step against the number of components declared on the face and floors the
//   allowance at 1, so a single-component step across an untagged face satisfies it. Here the
//   question is per component and not per count: if crossing this face enters or leaves component
//   x, the face is a boundary of x and must name x.
fn undeclared_components(a: &[i64], b: &[i64], tags: Option<&BTreeSet<i64>>) -> Vec<i64> {
    let mut out: Vec<i64> = a
        .iter()
        .filter(|x| !b.contains(x))
        .chain(b.iter().filter(|x| !a.contains(x)))
        .filter(|x| !tags.is_some_and(|t| t.contains(x)))
        .copied()
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

// AI-FUNC-SUMMARY: Area of the triangle a face key names; returns f64 (0.0 if a node id is out of range); side effects: none.
fn face_area(points: &[Vec3], fk: &[i64; 3]) -> f64 {
    let corner = |i: usize| points.get(fk[i] as usize).copied();
    let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
        return 0.0;
    };
    let n = b.sub(a).cross(c.sub(a));
    0.5 * n.dot(n).sqrt()
}

// AI-FUNC-SUMMARY:
// Purpose: [V10] Export completeness - the companion INP cross-checked against the contract document by identity.
// Inputs: the contract document, the INP text (None skips), the item cap.
// Returns: VerifySection.
// Side effects: None.
// Notes: Independent of the writer: every expectation is recomputed from the document's own arrays.
//   Node `i` must be point `i-1` bit for bit, element `c` tet cell `c-1` node for node; each
//   `REGION_k` / `PARTITION_p` set exactly the tets carrying `k` / `p`; each `COMPONENT_X` exactly the
//   nodes whose N_ID holds X; each `IFACE_X_IN/OUT` entry a face of its element that is a tagged face
//   carrying X on that side (X's inside read through its orientation), and every such side present. The unmapped audit reports regions with no
//   section - INFO when the INP has no sections at all (no `materials:` block), FAIL otherwise.
fn check_v10(doc: &VtuDoc, inp: Option<&str>, cap: usize) -> VerifySection {
    let Some(text) = inp else {
        return VerifySection::skipped(
            "V10",
            "Export completeness",
            "no companion INP given (`mesh_verify.inp`)",
        );
    };
    let mut s = VerifySection::new("V10", "Export completeness");
    let fail = |s: &mut VerifySection, code: &str, message: String| {
        s.push(VerifyItem::bare(Severity::Fail, code, message), cap);
    };
    let parsed = match crate::meshgen::export::parse_inp(text) {
        Ok(p) => p,
        Err(e) => {
            fail(&mut s, "V10.unreadable", e.to_string());
            return s;
        }
    };
    let tets: Vec<usize> = (0..doc.types.len()).filter(|c| doc.types[*c] == VTK_TETRA).collect();
    s.metric("inp_nodes", parsed.nodes.len() as f64);
    s.metric("inp_elements", parsed.elements.len() as f64);
    // A split export (plan M-6.6) carries copies; each is checked against its welded original
    // through the map, never by count equality alone.
    let welded_of: BTreeMap<usize, usize> = parsed.split.iter().map(|(c, w)| (*c, *w)).collect();
    s.metric("split_copies", welded_of.len() as f64);
    let resolve = |id: usize| welded_of.get(&id).copied().unwrap_or(id);
    if parsed.nodes.len() != doc.points.len() + welded_of.len() {
        fail(&mut s, "V10.node_count", format!("INP has {} node(s), the document {}", parsed.nodes.len(), doc.points.len()));
    }
    let mut node_mismatch = 0usize;
    for (id, p) in &parsed.nodes {
        let w = resolve(*id);
        let ok = w >= 1
            && doc.points.get(w - 1).is_some_and(|q| q.x == p[0] && q.y == p[1] && q.z == p[2]);
        if !ok {
            node_mismatch += 1;
            if node_mismatch <= 8 {
                fail(&mut s, "V10.node_mismatch", format!("INP node {id} is not document point {}", id.wrapping_sub(1)));
            }
        }
    }
    if parsed.elements.len() != tets.len() {
        fail(&mut s, "V10.element_count", format!("INP has {} element(s), the document {} tet(s)", parsed.elements.len(), tets.len()));
    }
    let mut element_mismatch = 0usize;
    for (id, nodes) in &parsed.elements {
        let ok = *id >= 1
            && tets.get(id - 1).is_some_and(|c| {
                let n = doc.cell(*c);
                (0..4).all(|k| n[k] + 1 == resolve(nodes[k]) as i64)
            });
        if !ok {
            element_mismatch += 1;
            if element_mismatch <= 8 {
                fail(&mut s, "V10.element_mismatch", format!("INP element {id} is not document tet {}", id.wrapping_sub(1)));
            }
        }
    }
    s.metric("node_mismatches", node_mismatch as f64);
    s.metric("element_mismatches", element_mismatch as f64);
    // Element sets.
    let compare_sets = |s: &mut VerifySection, prefix: &str, values: &[i64]| -> usize {
        let mut expected: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (at, c) in tets.iter().enumerate() {
            let v = values.get(*c).copied().unwrap_or(0);
            expected.entry(format!("{prefix}_{v}")).or_default().push(at + 1);
        }
        let mut bad = 0usize;
        let got: BTreeMap<&String, Vec<usize>> = parsed
            .elsets
            .iter()
            .filter(|(name, _)| name.starts_with(&format!("{prefix}_")))
            .map(|(name, ids)| {
                let mut ids = ids.clone();
                ids.sort_unstable();
                (name, ids)
            })
            .collect();
        for (name, ids) in &expected {
            if got.get(name) != Some(ids) {
                bad += 1;
                s.push(
                    VerifyItem::bare(Severity::Fail, "V10.elset", format!("ELSET {name} does not hold exactly the {} tet(s) the document gives it", ids.len())),
                    cap,
                );
            }
        }
        for name in got.keys() {
            if !expected.contains_key(*name) {
                bad += 1;
                s.push(VerifyItem::bare(Severity::Fail, "V10.elset", format!("ELSET {name} names nothing in the document")), cap);
            }
        }
        bad
    };
    let region_key = cell_i64(doc, "region_key").unwrap_or_default();
    let partition = cell_i64(doc, "partition_id").unwrap_or_default();
    let region_bad = compare_sets(&mut s, "REGION", &region_key);
    let partition_bad = compare_sets(&mut s, "PARTITION", &partition);
    s.metric("region_sets", parsed.elsets.keys().filter(|k| k.starts_with("REGION_")).count() as f64);
    s.metric("partition_sets", parsed.elsets.keys().filter(|k| k.starts_with("PARTITION_")).count() as f64);
    s.metric("elset_mismatches", (region_bad + partition_bad) as f64);
    // Node sets from N_ID.
    let n_id_key = doc.point_array("n_id_key").map(|a| (0..a.data.len()).map(|i| a.data.get_i64(i)).collect::<Vec<_>>()).unwrap_or_default();
    let offsets = field_i64(doc, "NIdSetOffsets");
    let members = field_i64(doc, "NIdSetComponents");
    let mut expected_nsets: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (node, key) in n_id_key.iter().enumerate() {
        let k = *key as usize;
        let start = if k == 0 { 0 } else { offsets.get(k - 1).copied().unwrap_or(0) as usize };
        let end = offsets.get(k).copied().unwrap_or(0) as usize;
        for x in members.get(start.min(members.len())..end.min(members.len())).into_iter().flatten() {
            if *x > 0 {
                expected_nsets.entry(format!("COMPONENT_{x}")).or_default().push(node + 1);
            }
        }
    }
    let mut nset_bad = 0usize;
    for (name, ids) in &expected_nsets {
        let mut got: Vec<usize> = parsed.nsets.get(name).into_iter().flatten().map(|id| resolve(*id)).collect();
        got.sort_unstable();
        got.dedup();
        if &got != ids {
            nset_bad += 1;
            fail(&mut s, "V10.nset", format!("NSET {name} does not hold exactly the {} node(s) whose N_ID names it", ids.len()));
        }
    }
    s.metric("nset_mismatches", nset_bad as f64);
    // Surfaces.
    let face_tag_key = cell_i64(doc, "face_tag_key").unwrap_or_default();
    let tag_offsets = field_i64(doc, "FaceTagOffsets");
    let tag_members = field_i64(doc, "FaceTagComponents");
    let side = field_i64(doc, "FaceTagSideElems");
    let orientation = field_i64(doc, "FaceTagOrientation");
    let mut expected_faces: BTreeMap<String, BTreeSet<(usize, usize)>> = BTreeMap::new();
    for c in 0..doc.types.len() {
        if doc.types[c] != VTK_TRIANGLE {
            continue;
        }
        let key = face_tag_key.get(c).copied().unwrap_or(-1);
        if key < 0 {
            continue;
        }
        let k = key as usize;
        let n = doc.cell(c);
        let start = if k == 0 { 0 } else { tag_offsets.get(k - 1).copied().unwrap_or(0) as usize };
        let end = tag_offsets.get(k).copied().unwrap_or(0) as usize;
        for (m, x) in tag_members.get(start.min(tag_members.len())..end.min(tag_members.len())).into_iter().flatten().enumerate() {
            let o = orientation.get(start + m).copied().unwrap_or(1);
            for (slot, suffix) in [(0usize, "IN"), (1, "OUT")] {
                let slot = if o < 0 { 1 - slot } else { slot };
                let elem = side.get(2 * k + slot).copied().unwrap_or(-1);
                if elem < 0 || elem as usize >= tets.len() {
                    continue;
                }
                if let Some(face) = crate::meshgen::export::c3d4_face_of(doc.cell(elem as usize), [n[0], n[1], n[2]]) {
                    expected_faces.entry(format!("IFACE_{x}_{suffix}")).or_default().insert((elem as usize + 1, face));
                }
            }
        }
    }
    let mut surface_bad = 0usize;
    for (name, faces) in &expected_faces {
        let got: BTreeSet<(usize, usize)> = parsed.surfaces.get(name).into_iter().flatten().copied().collect();
        if &got != faces {
            surface_bad += 1;
            fail(&mut s, "V10.surface", format!("SURFACE {name} does not hold exactly the {} tagged face side(s) the document records", faces.len()));
        }
    }
    for name in parsed.surfaces.keys() {
        if !expected_faces.contains_key(name) {
            surface_bad += 1;
            fail(&mut s, "V10.surface", format!("SURFACE {name} names no tagged face side of the document"));
        }
    }
    s.metric("surfaces", parsed.surfaces.len() as f64);
    s.metric("surface_mismatches", surface_bad as f64);
    // Unmapped audit.
    let regions: Vec<&String> = parsed.elsets.keys().filter(|k| k.starts_with("REGION_")).collect();
    let unmapped: Vec<&&String> = regions.iter().filter(|r| !parsed.sections.contains_key(**r)).collect();
    s.metric("unmapped_regions", unmapped.len() as f64);
    if !unmapped.is_empty() {
        let severity = if parsed.sections.is_empty() { Severity::Info } else { Severity::Fail };
        s.push(
            VerifyItem::bare(
                severity,
                "V10.unmapped_region",
                format!(
                    "{} region set(s) carry no section{}",
                    unmapped.len(),
                    if parsed.sections.is_empty() { " (no `materials:` block: sets only)" } else { "" }
                ),
            ),
            cap,
        );
    }
    s
}

// AI-FUNC-SUMMARY: [V6] ID semantics (VTU-only subset) — region-key legality and one priority per key; returns VerifySection; side effects: none.
fn check_v6(
    view: &MeshView,
    owners: &HashMap<[i64; 3], Vec<usize>>,
    surface_stage: bool,
    stage_index: Option<i64>,
    primary_volume: bool,
    cap: usize,
) -> VerifySection {
    let mut s = VerifySection::new("V6", "ID semantics");
    let Some(region_key) = cell_i64(view.doc, "region_key") else {
        s.status = CheckStatus::Skipped;
        s.skipped_reason =
            Some("cell array 'region_key' absent (produced by the mesh pipeline)".to_string());
        return s;
    };
    let sets = decode_set_table(view.doc, "RegionSet");
    if sets.is_empty() {
        s.status = CheckStatus::Skipped;
        s.skipped_reason =
            Some("field arrays 'RegionSetOffsets'/'RegionSetComponents' absent".to_string());
        return s;
    }
    let priority = field_i64(view.doc, "RegionSetPriority");
    let comp_x = field_i64(view.doc, "ComponentX");
    let comp_y = field_i64(view.doc, "ComponentY");
    let y_of: HashMap<i64, i64> = comp_x.iter().copied().zip(comp_y.iter().copied()).collect();

    let mut illegal = 0usize;
    for &c in &view.tets {
        let k = region_key.get(c).copied().unwrap_or(-1);
        if k < 0 || k as usize >= sets.len() {
            illegal += 1;
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V6.illegal_region_key",
                format!(
                    "tet cell {c} has region_key {k}, outside the {}-entry region-set table",
                    sets.len()
                ),
            );
            item.cell_ids.push(c as i64);
            item.coordinates.push(centroid(view, c));
            s.push(item, cap);
        }
    }

    let mut mismatches = 0usize;
    for (k, members) in sets.iter().enumerate() {
        let declared = priority.get(k).copied();
        let mut ys: Vec<i64> = members
            .iter()
            .filter_map(|x| y_of.get(x).copied())
            .collect();
        ys.sort_unstable();
        ys.dedup();
        if ys.len() > 1 {
            mismatches += 1;
            s.push(
                VerifyItem::bare(
                    Severity::Fail,
                    "V6.priority_mismatch",
                    format!("region set {k} mixes components with priorities {ys:?}"),
                ),
                cap,
            );
        } else if let (Some(d), Some(&y)) = (declared, ys.first()) {
            if d != y && !members.iter().all(|&x| x == 0) {
                mismatches += 1;
                s.push(
                    VerifyItem::bare(
                        Severity::Fail,
                        "V6.priority_mismatch",
                        format!(
                            "region set {k} declares priority {d} but its components carry {y}"
                        ),
                    ),
                    cap,
                );
            }
        }
    }

    // --- region adjacency ---
    // Two tets sharing a face differ by crossing exactly one component's surface, so
    // their inside-sets differ in exactly one member. Where every component in play
    // carries the same priority, the region key *is* the inside-set (`resolve()`'s
    // minimum-priority filter keeps all of them), so the rule is exact and checkable
    // here. Under mixed priorities it is not: crossing out of a high-priority body
    // re-exposes the low-priority label underneath, which changes the key by two
    // members legitimately. Those pairs are counted and reported, not failed.
    //
    // Background is the sentinel key `{0}`, which means "no component owns this" - the
    // empty set, not a set containing component 0. Comparing it literally would make
    // every ordinary material boundary look like a two-member jump.
    let inside_set = |k: i64| -> Vec<i64> {
        match sets.get(k as usize) {
            Some(members) => members.iter().copied().filter(|x| *x != 0).collect(),
            None => Vec::new(),
        }
    };
    // How many distinct components each tagged interface face carries. A step of two
    // is legal exactly where two surfaces are **coincident**: two solids meeting at an
    // exactly shared face have one mesh face that is both their boundaries, so crossing
    // it leaves one body and enters the other with no void in between. A-6's cube and
    // limb share the plane x = 0.5817 and are precisely this case.
    // The tags are per (component, face): two solids in exact contact declare the same
    // mesh face twice, once each. Union them - taking the last write would report one
    // component for a face that carries two, which is the exemption this reads for.
    let face_tag_sets = decode_set_table(view.doc, "FaceTag");
    let mut tags_on_face: HashMap<[i64; 3], BTreeSet<i64>> = HashMap::new();
    if let Some(face_tag_key) = cell_i64(view.doc, "face_tag_key") {
        for &c in &view.faces {
            let key = face_tag_key.get(c).copied().unwrap_or(-1);
            if key < 0 {
                continue;
            }
            let Some(members) = face_tag_sets.get(key as usize) else {
                continue;
            };
            let n = view.doc.cell(c);
            tags_on_face
                .entry(face_key(n[0], n[1], n[2]))
                .or_default()
                .extend(members.iter().copied().filter(|x| *x != 0));
        }
    }
    let components_on_face: HashMap<[i64; 3], usize> = tags_on_face
        .iter()
        .map(|(key, set)| (*key, set.len()))
        .collect();

    let mut face_order: Vec<&[i64; 3]> = owners.keys().collect();
    face_order.sort_unstable();
    let mut bad_adjacent = 0usize;
    let mut skipped_mixed_priority = 0usize;
    // Both rules below judge a step against the tags on the face crossed, and the delivered
    // volume carries no tag at all (contracts D-18): there every contact face would read as
    // an illegal two-component step and every material boundary as undeclared. They run on
    // the contract document; region-key legality and priorities above still run here.
    if primary_volume {
        s.push(
            VerifyItem::bare(
                Severity::Info,
                "V6.deferred",
                "region adjacency and undeclared-boundary rules read the interface tags, which the \
                 delivered tets-only volume does not carry; they run on the `_contract.vtu`"
                    .to_string(),
            ),
            cap,
        );
    }
    if !surface_stage && !primary_volume {
        for fk in face_order.iter().copied() {
            let cells = &owners[fk];
            if cells.len() != 2 {
                continue;
            }
            let (left, right) = (cells[0], cells[1]);
            let (ka, kb) = (
                region_key.get(left).copied().unwrap_or(-1),
                region_key.get(right).copied().unwrap_or(-1),
            );
            if ka == kb || ka < 0 || kb < 0 {
                continue;
            }
            let (a, b) = (inside_set(ka), inside_set(kb));
            let mut priorities: Vec<i64> = a
                .iter()
                .chain(b.iter())
                .filter_map(|x| y_of.get(x).copied())
                .collect();
            priorities.sort_unstable();
            priorities.dedup();
            if priorities.len() > 1 {
                skipped_mixed_priority += 1;
                continue;
            }
            let difference = a
                .iter()
                .filter(|x| !b.contains(x))
                .chain(b.iter().filter(|x| !a.contains(x)))
                .count();
            let tagged = components_on_face.get(fk).copied();
            let allowed = tagged.unwrap_or(1).max(1);
            if difference <= allowed {
                continue;
            }
            bad_adjacent += 1;
            let carries = match tagged {
                Some(n) => format!("the face is tagged with {n} component(s)"),
                None => "the face carries no interface tag at all".to_string(),
            };
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V6.region_adjacency",
                format!(
                    "tets {left} and {right} share a face across region keys {a:?} and {b:?}, \
                     which differ by {difference} components, but {carries}; a step may only \
                     change the inside-set by as many components as are coincident on the face \
                     crossed, and every material boundary must be a declared interface"
                ),
            );
            item.cell_ids.push(left as i64);
            item.cell_ids.push(right as i64);
            item.coordinates.push(centroid(view, left));
            s.push(item, cap);
        }
    }

    // --- undeclared material boundary ---
    // The rule above judges a step by its **size** against what the face declares, and floors
    // `allowed` at 1. So a one-component step across a face carrying no tag at all passes it:
    // entering component 2 from the void through an undeclared face is legal to `[V6]`. That is
    // exactly what a §7.6 fan leaves between two pieces of one escalated cell whose material
    // boundary runs through its interior, so the suite had no number for it and the defect was
    // argued about from renders instead. This measures it: a face across which a component is
    // entered or left is a boundary of that component, and every material boundary must be a
    // declared interface.
    //
    // A FAIL finding since contracts rev 1.3 (plan M-1.0): every material boundary must be a
    // declared interface (plan §9's invariant). The record's caution still applies to using it
    // as a *steering* metric - it measures declaration, not placement - but as a gate it asks
    // exactly its own question. Mixed priorities are excluded on the same grounds as above:
    // there the inside-set difference is not the material boundary, because a higher-priority
    // label replaces the one beneath it. Faces are visited in key order so the area sum and the
    // stored items are the same on every run (numerics D-17).
    // Interfaces are declared by the cut (S8). Before it - `s05`-`s07`, the classified
    // staircase - no face carries a tag by construction, so the count is reported and the
    // FAIL is deferred, exactly as `[V3]` defers its boundary-leak rule there.
    let pre_cut = matches!(stage_index, Some(5..=7)) || primary_volume;
    let parent_cell = cell_i64(view.doc, "parent_cell");
    let mut undeclared_faces = 0usize;
    let mut undeclared_area = 0.0f64;
    let mut undeclared_same_cell = 0usize;
    let mut undeclared_mixed_priority = 0usize;
    if !surface_stage && !primary_volume {
        for fk in face_order.iter().copied() {
            let cells = &owners[fk];
            if cells.len() != 2 {
                continue;
            }
            let (left, right) = (cells[0], cells[1]);
            let (ka, kb) = (
                region_key.get(left).copied().unwrap_or(-1),
                region_key.get(right).copied().unwrap_or(-1),
            );
            if ka == kb || ka < 0 || kb < 0 {
                continue;
            }
            let (a, b) = (inside_set(ka), inside_set(kb));
            let missing = undeclared_components(&a, &b, tags_on_face.get(fk));
            if missing.is_empty() {
                continue;
            }
            let mut priorities: Vec<i64> = a
                .iter()
                .chain(b.iter())
                .filter_map(|x| y_of.get(x).copied())
                .collect();
            priorities.sort_unstable();
            priorities.dedup();
            if priorities.len() > 1 {
                undeclared_mixed_priority += 1;
                continue;
            }
            undeclared_faces += 1;
            undeclared_area += face_area(&view.doc.points, fk);
            if pre_cut {
                continue;
            }
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V6.undeclared_boundary",
                format!(
                    "face ({}, {}, {}) between tets {left} and {right} enters or leaves                      component(s) {missing:?} (region keys {a:?} and {b:?}) without carrying an                      interface tag for them; every material boundary must be a declared interface",
                    fk[0], fk[1], fk[2]
                ),
            );
            item.point_ids.extend_from_slice(fk);
            item.cell_ids.push(left as i64);
            item.cell_ids.push(right as i64);
            item.coordinates.push(face_centroid(view, fk));
            s.push(item, cap);
            // Both sides coming from one lattice cell is the §7.6 signature: the split handed
            // back a piece spanning the boundary and the fan turned that boundary into a
            // staircase of interior faces. Only available under `RUSTMSPT_CUT_DIAG`.
            if let Some(parents) = &parent_cell {
                if parents.get(left).is_some() && parents.get(left) == parents.get(right) {
                    undeclared_same_cell += 1;
                }
            }
        }
    }

    s.metric("region_sets", sets.len() as f64);
    s.metric("illegal_region_keys", illegal as f64);
    s.metric("priority_mismatches", mismatches as f64);
    // **Each tag's orientation names its own inside** (plan M-4.8): `FaceTagSideElems` is the
    // geometric (elem+, elem-) pair and a member's `FaceTagOrientation` (+1 elem+, -1 elem-) says
    // which of the two is the component's inside. Where exactly one of the two tets carries the
    // component, that one must be the side the orientation names - which is what a document
    // writing +1 for every member gets wrong on every face two bodies share.
    {
        let tag_key = cell_i64(view.doc, "face_tag_key");
        let offsets = field_i64(view.doc, "FaceTagOffsets");
        let members = field_i64(view.doc, "FaceTagComponents");
        let orientation = field_i64(view.doc, "FaceTagOrientation");
        let kinds = field_i64(view.doc, "FaceTagKind");
        let side = field_i64(view.doc, "FaceTagSideElems");
        let region = cell_i64(view.doc, "region_key");
        let set_offsets = field_i64(view.doc, "RegionSetOffsets");
        let set_members = field_i64(view.doc, "RegionSetComponents");
        let carries = |cell: i64, x: i64| -> bool {
            let Some(region) = region.as_ref() else { return false };
            let k = region.get(cell as usize).copied().unwrap_or(-1);
            if k < 0 {
                return false;
            }
            let k = k as usize;
            let start = if k == 0 { 0 } else { set_offsets.get(k - 1).copied().unwrap_or(0) as usize };
            let end = set_offsets.get(k).copied().unwrap_or(0) as usize;
            set_members.get(start.min(set_members.len())..end.min(set_members.len())).is_some_and(|m| m.contains(&x))
        };
        let (mut checked, mut wrong) = (0usize, 0usize);
        if let Some(tag_key) = &tag_key {
            for &c in &view.faces {
                let key = tag_key.get(c).copied().unwrap_or(-1);
                if key < 0 || kinds.get(key as usize).copied() != Some(0) || orientation.len() != members.len() {
                    continue;
                }
                let k = key as usize;
                let (plus, minus) = (side.get(2 * k).copied().unwrap_or(-1), side.get(2 * k + 1).copied().unwrap_or(-1));
                if plus < 0 || minus < 0 {
                    continue;
                }
                let start = if k == 0 { 0 } else { offsets.get(k - 1).copied().unwrap_or(0) as usize };
                let end = offsets.get(k).copied().unwrap_or(0) as usize;
                for m in start..end.min(members.len()) {
                    let x = members[m];
                    let (in_plus, in_minus) = (carries(plus, x), carries(minus, x));
                    if in_plus == in_minus {
                        continue;
                    }
                    checked += 1;
                    let named_plus = orientation[m] > 0;
                    if named_plus != in_plus {
                        wrong += 1;
                        let mut item = VerifyItem::bare(
                            Severity::Fail,
                            "V6.tag_orientation",
                            format!(
                                "face cell {c}: component {x}'s orientation {} names elem{} as its inside, but the tet carrying {x} is elem{}",
                                orientation[m],
                                if named_plus { "+" } else { "-" },
                                if in_plus { "+" } else { "-" }
                            ),
                        );
                        item.cell_ids.push(c as i64);
                        s.push(item, cap);
                    }
                }
            }
        }
        s.metric("tag_orientations_checked", checked as f64);
        s.metric("tag_orientation_mismatches", wrong as f64);
    }
    s.metric("undeclared_boundary_faces", undeclared_faces as f64);
    s.metric("undeclared_boundary_area", undeclared_area);
    s.metric(
        "undeclared_boundary_mixed_priority",
        undeclared_mixed_priority as f64,
    );
    if parent_cell.is_some() {
        s.metric("undeclared_boundary_same_cell", undeclared_same_cell as f64);
    }
    s.metric("region_adjacency_violations", bad_adjacent as f64);
    s.metric(
        "region_adjacency_mixed_priority",
        skipped_mixed_priority as f64,
    );
    if skipped_mixed_priority > 0 {
        s.push(
            VerifyItem::bare(
                Severity::Info,
                "V6.adjacency_mixed_priority",
                format!(
                    "{skipped_mixed_priority} interface(s) join keys whose components carry \
                     different priorities; a higher-priority body's label replaces the one beneath \
                     it, so the one-component step does not apply and they are not judged here"
                ),
            ),
            cap,
        );
    }
    s.push(
        VerifyItem::bare(
            Severity::Info,
            "V6.deferred",
            "per-component volume error and the sampled priority audit need the input surfaces (stage S11)".to_string(),
        ),
        cap,
    );
    s
}

// AI-FUNC-SUMMARY: [V7] Sheets (VTU-only subset) — sheet faces must be welded to two tets sharing all three nodes; returns VerifySection; side effects: none.
fn check_v7(view: &MeshView, owners: &HashMap<[i64; 3], Vec<usize>>, cap: usize) -> VerifySection {
    let mut s = VerifySection::new("V7", "Sheets & thin features");
    let Some(face_tag_key) = cell_i64(view.doc, "face_tag_key") else {
        s.status = CheckStatus::Skipped;
        s.skipped_reason =
            Some("cell array 'face_tag_key' absent (produced by the mesh pipeline)".to_string());
        return s;
    };
    let kinds = field_i64(view.doc, "FaceTagKind");
    let mut sheets = 0usize;
    let mut unwelded = 0usize;
    for &c in &view.faces {
        let key = face_tag_key.get(c).copied().unwrap_or(-1);
        let kind = if key >= 0 {
            kinds.get(key as usize).copied()
        } else {
            None
        };
        if kind != Some(1) {
            continue;
        }
        sheets += 1;
        let n = view.doc.cell(c);
        let fk = face_key(n[0], n[1], n[2]);
        let adjacent = owners.get(&fk).map(|v| v.len()).unwrap_or(0);
        if adjacent != 2 {
            unwelded += 1;
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V7.unwelded_sheet_face",
                format!(
                    "sheet face cell {c} has {adjacent} adjacent tets sharing all three nodes (expected 2)"
                ),
            );
            item.cell_ids.push(c as i64);
            item.point_ids.extend_from_slice(&fk);
            item.coordinates.push(centroid(view, c));
            s.push(item, cap);
        }
    }
    s.metric("sheet_faces", sheets as f64);
    s.metric("unwelded_sheet_faces", unwelded as f64);
    check_v7_bands(&mut s, view, cap);
    s.push(
        VerifyItem::bare(
            Severity::Info,
            "V7.band_retired",
            "thin gaps are meshed by §7.4, not by S8b's band templates (decision D-15), so the band metrics count only band elements a producer declares".to_string(),
        ),
        cap,
    );
    s.push(
        VerifyItem::bare(
            Severity::Info,
            "V7.deferred",
            "sheet-node mid-surface distance and rim conformance land with G7-2".to_string(),
        ),
        cap,
    );
    s
}

// AI-FUNC-SUMMARY:
// Purpose: [V7]'s band half (G7-1) - the one-layer check, the band quality ranges, the Steiner count
//   and the `[THIN-SKIP]` inventory.
// Inputs: the section being built, the mesh view and the item cap.
// Returns: nothing; appends items and metrics to `s`.
// Side effects: None beyond `s`.
// Notes: The one-layer property is checked through the *nodes*, not through element adjacency, and
//   that is what makes it a VTU-only check. A band spans its gap with a single layer exactly when no
//   node of a band element lies strictly inside the gap: every corner is on one wall or the other,
//   and a wall is a tagged face. A second layer necessarily introduces the mid-gap nodes it is built
//   on, which is precisely what `bad_stacked_band.vtu` contains. The Steiner rung
//   (`regime = 2`, `SPEC_meshgen_contracts.md` §2.1) is the one legitimate interior node, so a
//   `regime = 2` element is allowed exactly one - a second would mean the fan was not built on the
//   cell's own boundary.
fn check_v7_bands(s: &mut VerifySection, view: &MeshView, cap: usize) {
    let Some(regime) = cell_i64(view.doc, "regime") else {
        s.push(
            VerifyItem::bare(
                Severity::Info,
                "V7.band_absent",
                "cell array 'regime' absent, so the mesh declares no band elements".to_string(),
            ),
            cap,
        );
        return;
    };
    let band_region = cell_i64(view.doc, "band_region").unwrap_or_default();
    let mut wall_nodes: HashSet<i64> = HashSet::new();
    for &c in &view.faces {
        for &node in view.doc.cell(c) {
            wall_nodes.insert(node);
        }
    }
    let mut n_band = 0usize;
    let mut n_steiner = 0usize;
    let mut stacked = 0usize;
    let mut regions: BTreeSet<i64> = BTreeSet::new();
    let mut worst_dihedral = f64::INFINITY;
    let mut worst_ar: f64 = 0.0;
    for &c in &view.tets {
        let code = regime.get(c).copied().unwrap_or(255);
        if code != 1 && code != 2 {
            continue;
        }
        n_band += 1;
        if code == 2 {
            n_steiner += 1;
        }
        if let Some(region) = band_region.get(c).copied() {
            if region >= 0 {
                regions.insert(region);
            }
        }
        let q = tet_quality(view.tet_points(c));
        worst_dihedral = worst_dihedral.min(q.min_dihedral_deg);
        worst_ar = worst_ar.max(q.aspect_ratio);
        let interior: Vec<i64> = view
            .doc
            .cell(c)
            .iter()
            .copied()
            .filter(|node| !wall_nodes.contains(node))
            .collect();
        let allowance = if code == 2 { 1 } else { 0 };
        if interior.len() > allowance {
            stacked += 1;
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V7.band_layers",
                format!(
                    "band element {c} has {} node(s) strictly inside the gap (at most {allowance} allowed for regime {code}): the band is more than one layer thick",
                    interior.len()
                ),
            );
            item.cell_ids.push(c as i64);
            item.point_ids.extend(interior.iter().copied());
            item.coordinates.push(centroid(view, c));
            s.push(item, cap);
        }
    }
    s.metric("band_elements", n_band as f64);
    s.metric("band_steiner_elements", n_steiner as f64);
    s.metric("band_regions", regions.len() as f64);
    s.metric("band_stacked_elements", stacked as f64);
    if n_band > 0 {
        s.metric("band_min_dihedral_deg", worst_dihedral);
        s.metric("band_max_aspect_ratio", worst_ar);
    }
    let skipped = field_i64(view.doc, "ThinSkipRegion");
    s.metric("thin_skip_regions", skipped.len() as f64);
    if !skipped.is_empty() {
        s.push(
            VerifyItem::bare(
                Severity::Info,
                "V7.thin_skip",
                format!(
                    "[THIN-SKIP] {} region(s) fell back to volumetric: {:?}",
                    skipped.len(),
                    skipped
                ),
            ),
            cap,
        );
    }
}

// AI-FUNC-SUMMARY:
// Purpose: [V8] Partitions — recompute the sheet-blocked flood fill and compare it with `partition_id`;
//   report the pinhole-leak heuristic and the optional expected-partition gate.
// Returns: VerifySection.
// Side effects: None.
fn check_v8(
    view: &MeshView,
    owners: &HashMap<[i64; 3], Vec<usize>>,
    gates: &VerifyGates,
    cap: usize,
) -> VerifySection {
    let mut s = VerifySection::new("V8", "Partitions");
    let stored = cell_i64(view.doc, "partition_id");
    let face_tag_key = cell_i64(view.doc, "face_tag_key");
    let kinds = field_i64(view.doc, "FaceTagKind");

    // adjacency is blocked only by sheet-tagged faces (§5.4)
    let mut blocked: std::collections::HashSet<[i64; 3]> = std::collections::HashSet::new();
    let mut sheet_faces: Vec<usize> = Vec::new();
    if let Some(tags) = &face_tag_key {
        for &c in &view.faces {
            let key = tags.get(c).copied().unwrap_or(-1);
            if key >= 0 && kinds.get(key as usize).copied() == Some(1) {
                let n = view.doc.cell(c);
                blocked.insert(face_key(n[0], n[1], n[2]));
                sheet_faces.push(c);
            }
        }
    }

    let index_of: HashMap<usize, usize> =
        view.tets.iter().enumerate().map(|(i, &c)| (c, i)).collect();
    let mut label = vec![usize::MAX; view.tets.len()];
    let mut next = 0usize;
    for start in 0..view.tets.len() {
        if label[start] != usize::MAX {
            continue;
        }
        let mut stack = vec![start];
        label[start] = next;
        while let Some(t) = stack.pop() {
            let c = view.tets[t];
            let n = view.doc.cell(c).to_vec();
            for f in TET_FACES.iter() {
                let k = face_key(n[f[0]], n[f[1]], n[f[2]]);
                if blocked.contains(&k) {
                    continue;
                }
                for &other in owners.get(&k).into_iter().flatten() {
                    if other == c {
                        continue;
                    }
                    if let Some(&oi) = index_of.get(&other) {
                        if label[oi] == usize::MAX {
                            label[oi] = next;
                            stack.push(oi);
                        }
                    }
                }
            }
        }
        next += 1;
    }

    let mut mismatches = 0usize;
    if let Some(stored) = &stored {
        // the stored numbering may differ from ours only by a bijection
        let mut map: HashMap<i64, usize> = HashMap::new();
        let mut rev: HashMap<usize, i64> = HashMap::new();
        for (i, &c) in view.tets.iter().enumerate() {
            let sid = stored.get(c).copied().unwrap_or(-1);
            let ours = label[i];
            let bad = match (map.get(&sid), rev.get(&ours)) {
                (Some(&m), Some(&r)) => m != ours || r != sid,
                (None, None) => {
                    map.insert(sid, ours);
                    rev.insert(ours, sid);
                    false
                }
                _ => true,
            };
            if bad {
                mismatches += 1;
                let mut item = VerifyItem::bare(
                    Severity::Fail,
                    "V8.partition_mismatch",
                    format!(
                        "tet cell {c} stores partition_id {sid} but the recomputed flood fill puts it in component {ours}"
                    ),
                );
                item.cell_ids.push(c as i64);
                item.coordinates.push(centroid(view, c));
                s.push(item, cap);
            }
        }
    } else {
        s.push(
            VerifyItem::bare(
                Severity::Info,
                "V8.no_stored_partitions",
                "cell array 'partition_id' absent; reporting the recomputed component count only"
                    .to_string(),
            ),
            cap,
        );
    }

    // pinhole heuristic: a sheet's boundary edges must be rim, intersection-curve or
    // box-clip edges; a boundary edge strictly interior to the domain is a leak
    let mut pinholes = 0usize;
    if !sheet_faces.is_empty() {
        let mut edge_count: HashMap<(i64, i64), usize> = HashMap::new();
        for &c in &sheet_faces {
            let n = view.doc.cell(c);
            for i in 0..3 {
                let (a, b) = (n[i], n[(i + 1) % 3]);
                *edge_count.entry((a.min(b), a.max(b))).or_insert(0) += 1;
            }
        }
        let curve_edges = curve_edge_set(view);
        let plane_tol = gates.plane_tol_frac * view.diag;
        let mut open: Vec<(i64, i64)> = edge_count
            .iter()
            .filter(|(_, &n)| n == 1)
            .map(|(&e, _)| e)
            .collect();
        open.sort_unstable();
        for e in open {
            if curve_edges.contains(&e) {
                continue;
            }
            if edge_on_domain_boundary(view, e, plane_tol) {
                continue;
            }
            pinholes += 1;
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V8.pinhole_sheet",
                format!(
                    "sheet boundary edge ({}, {}) is interior to the domain and is not a declared curve",
                    e.0, e.1
                ),
            );
            item.point_ids.extend([e.0, e.1]);
            item.coordinates.push(
                view.doc.points[e.0 as usize]
                    .add(view.doc.points[e.1 as usize])
                    .scale(0.5),
            );
            s.push(item, cap);
        }
    }

    if let Some(expected) = gates.expected_partitions {
        if next as i64 != expected {
            s.push(
                VerifyItem::bare(
                    Severity::Warn,
                    "V8.expected_partitions",
                    format!("found {next} partitions, expected {expected}"),
                ),
                cap,
            );
        }
    }

    s.metric("partitions", next as f64);
    s.metric("partition_mismatches", mismatches as f64);
    s.metric("sheet_pinholes", pinholes as f64);
    s
}

// AI-FUNC-SUMMARY: Edge set covered by the document's curve cells; returns a sorted-pair set; side effects: none.
fn curve_edge_set(view: &MeshView) -> std::collections::HashSet<(i64, i64)> {
    let mut out = std::collections::HashSet::new();
    for &c in &view.curves {
        let n = view.doc.cell(c);
        for w in n.windows(2) {
            out.insert((w[0].min(w[1]), w[0].max(w[1])));
        }
    }
    out
}

// AI-FUNC-SUMMARY: True when both edge endpoints lie on one domain-box plane; returns bool; side effects: none.
fn edge_on_domain_boundary(view: &MeshView, e: (i64, i64), tol: f64) -> bool {
    let Some((lo, hi)) = view.domain else {
        return false;
    };
    let (a, b) = (view.doc.points[e.0 as usize], view.doc.points[e.1 as usize]);
    for axis in 0..3 {
        let get = |v: &Vec3| match axis {
            0 => v.x,
            1 => v.y,
            _ => v.z,
        };
        for plane in [get(&lo), get(&hi)] {
            if (get(&a) - plane).abs() <= tol && (get(&b) - plane).abs() <= tol {
                return true;
            }
        }
    }
    false
}

// AI-FUNC-SUMMARY: [V12] Provenance & statistics — counts, metadata echo, stage/count agreement, schema/stage checks (T-C6); returns VerifySection; side effects: none.
fn check_v12(view: &MeshView, cap: usize, options: &VerifyOptions) -> VerifySection {
    let mut s = VerifySection::new("V12", "Provenance & statistics");
    s.metric("points", view.doc.points.len() as f64);
    s.metric("cells", view.doc.num_cells() as f64);
    s.metric("tets", view.tets.len() as f64);
    s.metric("tagged_faces", view.faces.len() as f64);
    s.metric("curve_cells", view.curves.len() as f64);
    // Plan LS-5 / contracts §5.1: where invariant K1 asked for refinement the run could not give -
    // at the size floor, or out of adaptation rounds. Reported with places, never as a pass of
    // the geometry there: the mesh is delivered with that region known to be under-resolved.
    let limited = field_i64(view.doc, "ResolutionLimitedCount").first().copied().unwrap_or(0);
    let exhausted = field_i64(view.doc, "AdaptationRoundsExhaustedCount").first().copied().unwrap_or(0);
    s.metric("resolution_limited", limited as f64);
    s.metric("adaptation_rounds_exhausted", exhausted as f64);
    if limited > 0 || exhausted > 0 {
        let mut item = VerifyItem::bare(
            Severity::Info,
            "V12.resolution_limited",
            format!("{limited} refinement request(s) at the size floor and {exhausted} still open when the adaptation rounds ran out (resolution_limited)"),
        );
        let pts = field_f64(view.doc, "ResolutionLimitedPoints");
        for p in pts.chunks(3).filter(|c| c.len() == 3) {
            item.coordinates.push(Vec3::new(p[0], p[1], p[2]));
        }
        s.push(item, cap);
    }
    s.metric("bbox_diagonal", view.diag);

    // Where the elements came from (P-1.2, requirement R2). P2 - the fewest elements that
    // satisfy P3 and P4 - needs the total *attributed*, not just counted: a 3.6x gap against
    // the reference is not actionable until it is split into the escalation fallback's
    // emission rate, the volume-filling lattice, and the table cuts. The `provenance` array
    // is contract cell data (§2.1) and carries exactly that split; `parent_cell` is the
    // diagnostic array under `RUSTMSPT_CUT_DIAG` and turns the counts into per-lattice-cell
    // *rates*, which is the form the comparison is made in.
    let provenance = cell_i64(view.doc, "provenance");
    let parent = cell_i64(view.doc, "parent_cell");
    if let Some(provenance) = &provenance {
        // The names are `Provenance`'s (classify.rs): 0 lattice, 1 cut, 2 arbitrated,
        // 3 junction - the escalated cells the conforming centroid fan owns - 4 band.
        const KINDS: [(i64, &str); 5] = [
            (0, "lattice"),
            (1, "cut"),
            (2, "arbitrated"),
            (3, "junction"),
            (4, "band"),
        ];
        for (code, name) in KINDS {
            let tets = view
                .tets
                .iter()
                .filter(|&&c| provenance.get(c).copied() == Some(code))
                .count();
            s.metric(&format!("tets_provenance_{name}"), tets as f64);
            if let Some(parent) = &parent {
                let cells: HashSet<i64> = view
                    .tets
                    .iter()
                    .filter(|&&c| provenance.get(c).copied() == Some(code))
                    .filter_map(|&c| parent.get(c).copied())
                    .filter(|&p| p >= 0)
                    .collect();
                s.metric(&format!("cells_provenance_{name}"), cells.len() as f64);
                // Elements emitted per S5 cell of this kind. The S5 cell is a lattice *tet*,
                // not a hex, so an uncut one passes through as exactly 1 and the ratios below
                // read directly as "what this path costs against leaving the cell alone".
                // That is the number R2 asks for: the fallback's emission rate.
                s.metric(
                    &format!("tets_per_cell_{name}"),
                    if cells.is_empty() {
                        0.0
                    } else {
                        tets as f64 / cells.len() as f64
                    },
                );
            }
        }
    }
    // Per escalation reason (P-3.1): how many cells took each gap in the §6 table, and how
    // many elements that cost. Paired with `[V13]`'s per-reason off-surface area, this is
    // what says whether a reason is worth designing against - a reason that escalates many
    // cells and damages no surface is not.
    if let Some(reason) = cell_i64(view.doc, "escalation_reason") {
        // The ordinals are `Escalation`'s, in declaration order (cut.rs).
        const REASONS: [(i64, &str); 5] = [
            (0, "junction"),
            (1, "multi_crossing"),
            (2, "inconsistent"),
            (3, "dry_run"),
            (4, "quality"),
        ];
        for (code, name) in REASONS {
            let tets: Vec<usize> = view
                .tets
                .iter()
                .copied()
                .filter(|&c| reason.get(c).copied() == Some(code))
                .collect();
            s.metric(&format!("escalated_tets_{name}"), tets.len() as f64);
            if let Some(parent) = &parent {
                let cells: HashSet<i64> = tets
                    .iter()
                    .filter_map(|&c| parent.get(c).copied())
                    .filter(|&p| p >= 0)
                    .collect();
                s.metric(&format!("escalated_cells_{name}"), cells.len() as f64);
            }
        }
    }
    if let Some(parent) = &parent {
        let cells: HashSet<i64> = view
            .tets
            .iter()
            .filter_map(|&c| parent.get(c).copied())
            .filter(|&p| p >= 0)
            .collect();
        s.metric("lattice_cells", cells.len() as f64);
        s.metric(
            "tets_per_lattice_cell",
            if cells.is_empty() {
                0.0
            } else {
                view.tets.len() as f64 / cells.len() as f64
            },
        );
    }

    // Contract validation (contracts §4.2, plan MG-08): the strength comes from the metadata,
    // and every violated rule is a FAIL of its own. At `891badc` removing an array made its
    // check SKIP, so a broken producer's output verified clean.
    let stage = field_i64(view.doc, "StageIndex").first().copied();
    let (strength, violations) = crate::meshgen::contract::validate_contract(view.doc, stage);
    s.metric("contract_strength", strength.code());
    s.push(
        VerifyItem::bare(
            Severity::Info,
            "V12.contract_strength",
            format!("validated as a {} document (contracts §4.2)", strength.as_str()),
        ),
        cap,
    );
    s.metric("contract_violations", violations.len() as f64);
    for v in violations {
        s.push(
            VerifyItem::bare(
                Severity::Fail,
                "V12.contract",
                format!("[{}] {}", v.rule, v.message),
            ),
            cap,
        );
    }

    // Schema version (SPEC §2.4, T-C6): a present-but-wrong value is a named FAIL.
    let schema = field_i64(view.doc, "SchemaVersion");
    if !schema.is_empty() && schema[0] != 1 {
        s.push(
            VerifyItem::bare(
                Severity::Fail,
                "V12.schema_version_mismatch",
                format!(
                    "SchemaVersion is {} but the contract schema is 1",
                    schema[0]
                ),
            ),
            cap,
        );
    }

    // StageIndex range and filename cross-check (SPEC §3, T-C6).
    let stage = field_i64(view.doc, "StageIndex");
    if !stage.is_empty() {
        let idx = stage[0];
        if !(0..=11).contains(&idx) {
            s.push(
                VerifyItem::bare(
                    Severity::Fail,
                    "V12.stage_index_out_of_range",
                    format!("StageIndex {idx} is outside the frozen enumeration 0..=11"),
                ),
                cap,
            );
        }
        if let Some(expected) = options.expected_stage {
            if idx as u8 != expected {
                s.push(
                    VerifyItem::bare(
                        Severity::Fail,
                        "V12.stage_index_filename_mismatch",
                        format!(
                            "StageIndex {idx} disagrees with the filename stage s{:02} ({expected})",
                            expected
                        ),
                    ),
                    cap,
                );
            }
        }
    }

    let counts = field_i64(view.doc, "Counts");
    if counts.len() == 4 {
        let actual = [
            view.doc.points.len() as i64,
            view.tets.len() as i64,
            view.faces.len() as i64,
            view.curves.len() as i64,
        ];
        if counts != actual {
            s.push(
                VerifyItem::bare(
                    Severity::Warn,
                    "V12.count_mismatch",
                    format!("metadata Counts {counts:?} disagree with the mesh {actual:?}"),
                ),
                cap,
            );
        }
    } else {
        s.push(
            VerifyItem::bare(
                Severity::Info,
                "V12.no_metadata",
                "metadata 'Counts' absent; treating the input as an external VTU".to_string(),
            ),
            cap,
        );
    }
    s
}

// ------------------------------------------------------------------ outputs

// AI-FUNC-SUMMARY: Escape a string for JSON string context; returns String; side effects: none.
fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

// AI-FUNC-SUMMARY: Format an f64 for JSON, mapping non-finite values to null; returns String; side effects: none.
fn json_num(v: f64) -> String {
    if v.is_finite() {
        format!("{v}")
    } else {
        "null".to_string()
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Serialize a report as the frozen JSON document (SPEC_meshgen_contracts §4.1).
// Inputs: the report.
// Returns: JSON text.
// Side effects: None.
// Notes: Hand-rolled (the project carries no JSON dependency, matching the VTU writer);
//   item order within a section is the deterministic order they were produced in.
pub fn report_to_json(report: &VerifyReport) -> String {
    let mut out = String::new();
    out.push_str("{\n  \"schema\": 1,\n  \"tool\": \"mesh-verify\",\n");
    let _ = writeln!(out, "  \"input\": \"{}\",", json_escape(&report.input));
    match report.generator_version {
        Some(v) => {
            let _ = writeln!(
                out,
                "  \"generator_version\": [{}, {}, {}],",
                v[0], v[1], v[2]
            );
        }
        None => out.push_str("  \"generator_version\": null,\n"),
    }
    match report.schema_version {
        Some(v) => {
            let _ = writeln!(out, "  \"schema_version\": {v},");
        }
        None => out.push_str("  \"schema_version\": null,\n"),
    }
    match report.stage_index {
        Some(v) => {
            let _ = writeln!(out, "  \"stage_index\": {v},");
        }
        None => out.push_str("  \"stage_index\": null,\n"),
    }
    match report.config_hash {
        Some(v) => {
            let _ = writeln!(out, "  \"config_hash\": \"0x{v:016x}\",");
        }
        None => out.push_str("  \"config_hash\": null,\n"),
    }
    let mode = match report.determinism_mode {
        Some(0) => "\"strict\"".to_string(),
        Some(1) => "\"fast\"".to_string(),
        Some(other) => format!("\"unknown({other})\""),
        None => "null".to_string(),
    };
    let _ = writeln!(out, "  \"determinism_mode\": {mode},");
    let _ = writeln!(
        out,
        "  \"summary\": {{ \"fail\": {}, \"warn\": {}, \"info\": {}, \"checks_run\": {}, \"checks_skipped\": {} }},",
        report.fail, report.warn, report.info, report.checks_run, report.checks_skipped
    );
    out.push_str("  \"sections\": [\n");
    for (si, s) in report.sections.iter().enumerate() {
        out.push_str("    {\n");
        let _ = writeln!(out, "      \"id\": \"{}\",", json_escape(&s.id));
        let _ = writeln!(out, "      \"title\": \"{}\",", json_escape(&s.title));
        let _ = writeln!(out, "      \"status\": \"{}\",", s.status.as_str());
        match &s.skipped_reason {
            Some(r) => {
                let _ = writeln!(out, "      \"skipped_reason\": \"{}\",", json_escape(r));
            }
            None => out.push_str("      \"skipped_reason\": null,\n"),
        }
        out.push_str("      \"metrics\": {");
        for (i, (k, v)) in s.metrics.iter().enumerate() {
            let _ = write!(
                out,
                "{}\"{}\": {}",
                if i == 0 { " " } else { ", " },
                json_escape(k),
                json_num(*v)
            );
        }
        out.push_str(" },\n      \"items\": [\n");
        for (ii, item) in s.items.iter().enumerate() {
            out.push_str("        {");
            let _ = write!(
                out,
                " \"severity\": \"{}\", \"code\": \"{}\", \"message\": \"{}\"",
                item.severity.as_str(),
                json_escape(&item.code),
                json_escape(&item.message)
            );
            let ids = |v: &Vec<i64>| {
                v.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let _ = write!(out, ", \"point_ids\": [{}]", ids(&item.point_ids));
            let _ = write!(out, ", \"cell_ids\": [{}]", ids(&item.cell_ids));
            let coords: Vec<String> = item
                .coordinates
                .iter()
                .map(|p| format!("[{}, {}, {}]", json_num(p.x), json_num(p.y), json_num(p.z)))
                .collect();
            let _ = write!(out, ", \"coordinates\": [{}] }}", coords.join(", "));
            out.push_str(if ii + 1 == s.items.len() { "\n" } else { ",\n" });
        }
        let _ = writeln!(out, "      ],");
        let _ = writeln!(out, "      \"items_truncated\": {}", s.items_truncated);
        out.push_str(if si + 1 == report.sections.len() {
            "    }\n"
        } else {
            "    },\n"
        });
    }
    out.push_str("  ]\n}\n");
    out
}

// AI-FUNC-SUMMARY:
// Purpose: Render the sectioned human-readable log (reference-style `[PASS]/[WARN]/[FAIL]`).
// Inputs: the report.
// Returns: log text.
// Side effects: None.
pub fn report_to_log(report: &VerifyReport) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "=== mesh-verify: {} ===", report.input);
    if let Some(v) = report.stage_index {
        let _ = writeln!(
            out,
            "stage index: {v}    schema: {:?}",
            report.schema_version
        );
    }
    for s in &report.sections {
        let tag = match s.status {
            CheckStatus::Pass => "[PASS]",
            CheckStatus::Warn => "[WARN]",
            CheckStatus::Fail => "[FAIL]",
            CheckStatus::Skipped => "[SKIP]",
        };
        let _ = writeln!(out, "\n{tag} [{}] {}", s.id, s.title);
        if let Some(r) = &s.skipped_reason {
            let _ = writeln!(out, "       reason: {r}");
        }
        if !s.metrics.is_empty() {
            let joined: Vec<String> = s
                .metrics
                .iter()
                .map(|(k, v)| format!("{k}={}", json_num(*v)))
                .collect();
            let _ = writeln!(out, "       {}", joined.join("  "));
        }
        for item in &s.items {
            let _ = writeln!(
                out,
                "       {} {}: {}",
                item.severity.as_str(),
                item.code,
                item.message
            );
        }
        if s.items_truncated {
            let _ = writeln!(out, "       … more items omitted (item cap reached)");
        }
    }
    let _ = writeln!(
        out,
        "\nSUMMARY  fail={} warn={} info={}  checks_run={} skipped={}  -> {}",
        report.fail,
        report.warn,
        report.info,
        report.checks_run,
        report.checks_skipped,
        if report.passed() { "PASS" } else { "FAIL" }
    );
    out
}

// AI-FUNC-SUMMARY:
// Purpose: Produce an annotated copy of the document carrying the [V4] quality arrays
//   and the per-cell `verify_flags` bitmask (SPEC_meshgen_contracts §2.1).
// Inputs: the source document and its report.
// Returns: a new VtuDoc with the Ann arrays appended (existing arrays preserved).
// Side effects: None.
// Notes: bit k of `verify_flags` is set when check V(k+1) produced an item naming that cell.
pub fn annotate(doc: &VtuDoc, report: &VerifyReport) -> VtuDoc {
    use crate::io::vtu::{ArrayData, DataArray};
    let view = MeshView::new(doc);
    let n = doc.num_cells();
    let (mut ar, mut rr, mut dih, mut sj) = (
        vec![0.0f32; n],
        vec![0.0f32; n],
        vec![0.0f32; n],
        vec![0.0f32; n],
    );
    for &c in &view.tets {
        let q = tet_quality(view.tet_points(c));
        ar[c] = if q.aspect_ratio.is_finite() {
            q.aspect_ratio as f32
        } else {
            f32::MAX
        };
        rr[c] = q.radius_ratio as f32;
        dih[c] = q.min_dihedral_deg as f32;
        sj[c] = q.scaled_jacobian as f32;
    }
    let mut flags = vec![0u32; n];
    for s in &report.sections {
        let Some(bit) = s.id.strip_prefix('V').and_then(|d| d.parse::<u32>().ok()) else {
            continue;
        };
        let mask = 1u32 << (bit.saturating_sub(1)).min(31);
        for item in &s.items {
            if item.severity < Severity::Warn {
                continue;
            }
            for &c in &item.cell_ids {
                if c >= 0 && (c as usize) < n {
                    flags[c as usize] |= mask;
                }
            }
        }
    }
    let mut out = doc.clone();
    for (name, data) in [
        ("aspect_ratio", ArrayData::F32(ar)),
        ("radius_ratio", ArrayData::F32(rr)),
        ("min_dihedral_deg", ArrayData::F32(dih)),
        ("scaled_jacobian", ArrayData::F32(sj)),
    ] {
        out.cell_data.retain(|a| a.name != name);
        out.cell_data.push(DataArray::scalar(name, data));
    }
    out.cell_data.retain(|a| a.name != "verify_flags");
    out.cell_data
        .push(DataArray::scalar("verify_flags", ArrayData::U32(flags)));
    out
}

// ---------------------------------------------------------------------------
// [V5] Geometric conformance - the mesh measured against the input surfaces
// ---------------------------------------------------------------------------

/// One input component as [V5] sees it: its triangles and the priority that decides
/// which body wins where two overlap (lower number wins, PLAN R-A3/R-A4).
#[derive(Debug, Clone, Default)]
pub struct SurfaceComponent {
    pub priority: u32,
    pub closed: bool,
    pub tris: Vec<[Vec3; 3]>,
}

/// A uniform grid over triangles, for nearest-surface queries.
pub(crate) struct TriIndex {
    tris: Vec<[Vec3; 3]>,
    normals: Vec<Vec3>,
    /// The triangles' own bounding box (empty set -> the unit box), for `contains`' early reject.
    lo: Vec3,
    hi: Vec3,
    origin: Vec3,
    cell: f64,
    dims: [i64; 3],
    buckets: Vec<Vec<u32>>,
}

// AI-FUNC-SUMMARY: Unit normal of a triangle, or None when it is degenerate; returns Option<Vec3>; side effects: none.
fn tri_normal(t: [Vec3; 3]) -> Option<Vec3> {
    let n = t[1].sub(t[0]).cross(t[2].sub(t[0]));
    let len = n.dot(n).sqrt();
    (len > 0.0).then(|| n.scale(1.0 / len))
}

// AI-FUNC-SUMMARY:
// Purpose: Squared distance from a point to a triangle (closest point on the closed triangle).
// Inputs: the point and the triangle.
// Returns: squared distance.
// Side effects: None.
// Notes: The standard region decomposition on the triangle's barycentric plane, clamped edge by
//   edge. Degenerate triangles fall through to the vertex/edge cases rather than dividing by zero.
fn point_tri_distance_sq(p: Vec3, t: [Vec3; 3]) -> f64 {
    let (a, b, c) = (t[0], t[1], t[2]);
    let ab = b.sub(a);
    let ac = c.sub(a);
    let ap = p.sub(a);
    let d1 = ab.dot(ap);
    let d2 = ac.dot(ap);
    let sq = |v: Vec3| v.dot(v);
    if d1 <= 0.0 && d2 <= 0.0 {
        return sq(ap);
    }
    let bp = p.sub(b);
    let d3 = ab.dot(bp);
    let d4 = ac.dot(bp);
    if d3 >= 0.0 && d4 <= d3 {
        return sq(bp);
    }
    let vc = d1 * d4 - d3 * d2;
    if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 {
        let denom = d1 - d3;
        let v = if denom != 0.0 { d1 / denom } else { 0.0 };
        return sq(ap.sub(ab.scale(v)));
    }
    let cp = p.sub(c);
    let d5 = ab.dot(cp);
    let d6 = ac.dot(cp);
    if d6 >= 0.0 && d5 <= d6 {
        return sq(cp);
    }
    let vb = d5 * d2 - d1 * d6;
    if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 {
        let denom = d2 - d6;
        let w = if denom != 0.0 { d2 / denom } else { 0.0 };
        return sq(ap.sub(ac.scale(w)));
    }
    let va = d3 * d6 - d5 * d4;
    if va <= 0.0 && (d4 - d3) >= 0.0 && (d5 - d6) >= 0.0 {
        let denom = (d4 - d3) + (d5 - d6);
        let w = if denom != 0.0 { (d4 - d3) / denom } else { 0.0 };
        return sq(bp.sub(c.sub(b).scale(w)));
    }
    let denom = va + vb + vc;
    if denom == 0.0 {
        return sq(ap);
    }
    let v = vb / denom;
    let w = vc / denom;
    sq(ap.sub(ab.scale(v)).sub(ac.scale(w)))
}

impl TriIndex {
    // AI-FUNC-SUMMARY: Bucket triangles into a uniform grid sized from their count; returns TriIndex; side effects: none.
    pub(crate) fn build(tris: Vec<[Vec3; 3]>) -> TriIndex {
        let mut lo = Vec3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
        let mut hi = Vec3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for t in &tris {
            for p in t {
                lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
            }
        }
        if tris.is_empty() {
            lo = Vec3::new(0.0, 0.0, 0.0);
            hi = Vec3::new(1.0, 1.0, 1.0);
        }
        let span = hi.sub(lo);
        let longest = span.x.max(span.y).max(span.z).max(f64::MIN_POSITIVE);
        let side = ((tris.len() as f64).cbrt().ceil().max(1.0) as i64).clamp(1, 96);
        let cell = longest / side as f64;
        let dim = |s: f64| ((s / cell).ceil() as i64 + 1).clamp(1, side);
        let dims = [dim(span.x), dim(span.y), dim(span.z)];
        let normals = tris
            .iter()
            .map(|t| tri_normal(*t).unwrap_or(Vec3::new(0.0, 0.0, 1.0)))
            .collect();
        let mut index = TriIndex {
            tris,
            normals,
            lo,
            hi,
            origin: lo,
            cell,
            dims,
            buckets: vec![Vec::new(); (dims[0] * dims[1] * dims[2]) as usize],
        };
        for i in 0..index.tris.len() {
            let t = index.tris[i];
            let mut tlo = t[0];
            let mut thi = t[0];
            for p in &t {
                tlo = Vec3::new(tlo.x.min(p.x), tlo.y.min(p.y), tlo.z.min(p.z));
                thi = Vec3::new(thi.x.max(p.x), thi.y.max(p.y), thi.z.max(p.z));
            }
            for key in index.cells_in(tlo, thi) {
                index.buckets[key].push(i as u32);
            }
        }
        index
    }

    // AI-FUNC-SUMMARY: Bucket keys overlapping an AABB; returns Vec<usize>; side effects: none.
    fn cells_in(&self, lo: Vec3, hi: Vec3) -> Vec<usize> {
        let ax = |v: f64, o: f64, d: i64| (((v - o) / self.cell).floor() as i64).clamp(0, d - 1);
        let l = [
            ax(lo.x, self.origin.x, self.dims[0]),
            ax(lo.y, self.origin.y, self.dims[1]),
            ax(lo.z, self.origin.z, self.dims[2]),
        ];
        let h = [
            ax(hi.x, self.origin.x, self.dims[0]),
            ax(hi.y, self.origin.y, self.dims[1]),
            ax(hi.z, self.origin.z, self.dims[2]),
        ];
        let mut out = Vec::new();
        for z in l[2]..=h[2] {
            for y in l[1]..=h[1] {
                for x in l[0]..=h[0] {
                    out.push((z * self.dims[1] * self.dims[0] + y * self.dims[0] + x) as usize);
                }
            }
        }
        out
    }

    // AI-FUNC-SUMMARY: Every triangle registered in a grid cell a box touches, sorted by index and unique; returns Vec<[Vec3; 3]>; side effects: none.
    pub(crate) fn within(&self, lo: Vec3, hi: Vec3) -> Vec<[Vec3; 3]> {
        if self.tris.is_empty() {
            return Vec::new();
        }
        let mut ids: Vec<u32> = self.cells_in(lo, hi).into_iter().flat_map(|c| self.buckets[c].iter().copied()).collect();
        ids.sort_unstable();
        ids.dedup();
        ids.into_iter().map(|i| self.tris[i as usize]).collect()
    }

    // AI-FUNC-SUMMARY:
    // Purpose: Nearest triangle to a point, as (distance, triangle index).
    // Side effects: None.
    // Notes: Rings outward one grid shell at a time and stops only once the best distance found is
    //   inside the shell already searched, so the answer is exact and not "whatever the first
    //   non-empty bucket held".
    // AI-FUNC-SUMMARY:
    // Purpose: The distance from `p` to the first triangle a ray hits, within `limit`.
    // Inputs: the ray's origin and unit direction, and how far to look.
    // Returns: the hit distance, or None when the ray leaves the limit unobstructed.
    // Side effects: None.
    // Notes: Phase P-4 needs the **local feature size** at a face, not the distance to the nearest
    //   surface: the claim under test is that the never-cut damage sits where a body is thinner
    //   than one element, and "thinner than" is a two-sided measurement. Casting both ways from a
    //   face centroid and adding the hits gives the body's thickness (or the gap's width) through
    //   that point, which is the quantity `h` has to resolve. Bucket-walked over the segment's own
    //   AABB rather than marched cell by cell: `limit` is a small multiple of `h`, so the box spans
    //   a handful of buckets and the simpler code is not the slower one. An epsilon floor on `t`
    //   keeps the origin's own surface - the face is *on* the boundary - from being reported as a
    //   zero-thickness hit.
    fn first_hit(&self, origin: Vec3, dir: Vec3, limit: f64) -> Option<f64> {
        if self.tris.is_empty() || limit <= 0.0 {
            return None;
        }
        let far = origin.add(dir.scale(limit));
        let lo = Vec3::new(
            origin.x.min(far.x),
            origin.y.min(far.y),
            origin.z.min(far.z),
        );
        let hi = Vec3::new(
            origin.x.max(far.x),
            origin.y.max(far.y),
            origin.z.max(far.z),
        );
        let ax = |v: f64, o: f64, d: i64| (((v - o) / self.cell).floor() as i64).clamp(0, d - 1);
        let (klo, khi) = (
            [
                ax(lo.x, self.origin.x, self.dims[0]),
                ax(lo.y, self.origin.y, self.dims[1]),
                ax(lo.z, self.origin.z, self.dims[2]),
            ],
            [
                ax(hi.x, self.origin.x, self.dims[0]),
                ax(hi.y, self.origin.y, self.dims[1]),
                ax(hi.z, self.origin.z, self.dims[2]),
            ],
        );
        let eps = limit * 1.0e-6;
        let mut best = f64::INFINITY;
        for z in klo[2]..=khi[2] {
            for y in klo[1]..=khi[1] {
                for x in klo[0]..=khi[0] {
                    let flat = ((z * self.dims[1] + y) * self.dims[0] + x) as usize;
                    let Some(bucket) = self.buckets.get(flat) else {
                        continue;
                    };
                    for index in bucket {
                        let t = self.tris[*index as usize];
                        // Moller-Trumbore, one-sided test disabled: the ray may hit a triangle
                        // from either face, and which side the input's winding presents is not
                        // something a feature-size measurement may depend on.
                        let (e1, e2) = (t[1].sub(t[0]), t[2].sub(t[0]));
                        let pv = dir.cross(e2);
                        let det = e1.dot(pv);
                        if det.abs() <= f64::MIN_POSITIVE {
                            continue;
                        }
                        let inv = 1.0 / det;
                        let tv = origin.sub(t[0]);
                        let u = tv.dot(pv) * inv;
                        if !(-1.0e-9..=1.0 + 1.0e-9).contains(&u) {
                            continue;
                        }
                        let qv = tv.cross(e1);
                        let v = dir.dot(qv) * inv;
                        if v < -1.0e-9 || u + v > 1.0 + 1.0e-9 {
                            continue;
                        }
                        let hit = e2.dot(qv) * inv;
                        if hit > eps && hit < best && hit <= limit {
                            best = hit;
                        }
                    }
                }
            }
        }
        best.is_finite().then_some(best)
    }

    // AI-FUNC-SUMMARY: Nearest triangle to a point by expanding grid shells; returns (distance, triangle index) or None when empty; side effects: none.
    pub(crate) fn nearest(&self, p: Vec3) -> Option<(f64, usize)> {
        if self.tris.is_empty() {
            return None;
        }
        let ax = |v: f64, o: f64, d: i64| (((v - o) / self.cell).floor() as i64).clamp(0, d - 1);
        let c = [
            ax(p.x, self.origin.x, self.dims[0]),
            ax(p.y, self.origin.y, self.dims[1]),
            ax(p.z, self.origin.z, self.dims[2]),
        ];
        let max_ring = self.dims[0].max(self.dims[1]).max(self.dims[2]);
        let mut best = f64::INFINITY;
        let mut best_tri = 0usize;
        let mut ring = 0i64;
        while ring <= max_ring {
            let mut touched = false;
            for z in (c[2] - ring)..=(c[2] + ring) {
                if z < 0 || z >= self.dims[2] {
                    continue;
                }
                for y in (c[1] - ring)..=(c[1] + ring) {
                    if y < 0 || y >= self.dims[1] {
                        continue;
                    }
                    for x in (c[0] - ring)..=(c[0] + ring) {
                        if x < 0 || x >= self.dims[0] {
                            continue;
                        }
                        let on_shell = ring == 0
                            || (x - c[0]).abs() == ring
                            || (y - c[1]).abs() == ring
                            || (z - c[2]).abs() == ring;
                        if !on_shell {
                            continue;
                        }
                        touched = true;
                        let key = (z * self.dims[1] * self.dims[0] + y * self.dims[0] + x) as usize;
                        for t in &self.buckets[key] {
                            let d = point_tri_distance_sq(p, self.tris[*t as usize]);
                            if d < best {
                                best = d;
                                best_tri = *t as usize;
                            }
                        }
                    }
                }
            }
            // One extra ring past the first hit: the true nearest can sit just outside
            // the shell that produced the current best.
            if best.is_finite() && (ring as f64) * self.cell > best.sqrt() {
                break;
            }
            if !touched && ring > max_ring {
                break;
            }
            ring += 1;
        }
        best.is_finite().then(|| (best.sqrt(), best_tri))
    }
}

// AI-FUNC-SUMMARY:
// Purpose: [V5] geometric conformance - measure the cut surface the mesher produced against the
//   input surfaces it was asked to follow.
// Inputs: the mesh view, the input triangles, the gates, and the report item cap.
// Returns: the [V5] section.
// Side effects: None.
// Notes: Two directions, and they fail differently, which is the whole point of measuring both.
//   **mesh -> input** catches an interface that drifted off the surface; it is bounded by S7's snap
//   and is usually small. **input -> mesh** catches material the mesher *lost* - a patch of input
//   surface with no interface face near it - and that is the direction a chamfered or fragmented
//   result shows up in, the one `[V3]` and `[V4]` both pass. A mesh can be perfectly conforming,
//   perfectly shaped, and simply not be the geometry that was asked for.
//
//   Distances are reported both absolutely and as a fraction of the mesh bbox diagonal, so the
//   numbers are scale-invariant (PLAN §15's convention). The gate is on the *relative* figure.
fn check_v5(
    view: &MeshView,
    surfaces: &[SurfaceComponent],
    gates: &VerifyGates,
    cap: usize,
) -> VerifySection {
    let mut s = VerifySection::new("V5", "Geometric conformance");
    if surfaces.is_empty() {
        s.status = CheckStatus::Skipped;
        s.skipped_reason =
            Some("no input surfaces supplied; pass them as `surfaces:` in the config".to_string());
        return s;
    }
    let kinds = field_i64(view.doc, "FaceTagKind");
    let mut interface: Vec<[u32; 3]> = Vec::new();
    for (slot, &c) in view.faces.iter().enumerate() {
        let n = view.doc.cell(c);
        if n.len() != 3 {
            continue;
        }
        // Box caps are the domain boundary, not input geometry; they have no counterpart.
        if kinds.get(slot).copied() == Some(2) {
            continue;
        }
        interface.push([n[0] as u32, n[1] as u32, n[2] as u32]);
    }
    if interface.is_empty() {
        s.status = CheckStatus::Skipped;
        s.skipped_reason = Some("the mesh carries no tagged interface faces to compare".to_string());
        return s;
    }

    let per_component: Vec<TriIndex> = surfaces
        .iter()
        .map(|c| TriIndex::build(c.tris.clone()))
        .collect();
    let v5_timing = std::env::var_os("RUSTMSPT_TIME_STAGES").is_some();
    let mut v5_clock = std::time::Instant::now();
    let all: Vec<[Vec3; 3]> = surfaces.iter().flat_map(|c| c.tris.clone()).collect();
    let input = TriIndex::build(all.clone());
    let diag = view.diag.max(f64::MIN_POSITIVE);

    // --- [V5].1 interface-node distance, relative to LOCAL interface edge length ---
    //
    // The denominator is the contract's (PLAN §15) and the reference implementation's
    // [4]: the interface edge length at that node, not the bounding-box diagonal. It has
    // to be local, because the whole question is "did the cut land on the surface at the
    // resolution used *here*" - and the mesh is graded, so one global denominator makes a
    // well-fitted node in a fine region look identical to a badly-fitted one in a coarse
    // region. Normalising by the diagonal understated a 3x-refined region by exactly the
    // refinement factor.
    if v5_timing {
        eprintln!("[VERIFY-TIME] V5 index build {:.2}s", v5_clock.elapsed().as_secs_f64());
        v5_clock = std::time::Instant::now();
    }
    let mut edge_sum: std::collections::BTreeMap<u32, (f64, usize)> = std::collections::BTreeMap::new();
    for f in &interface {
        for k in 0..3 {
            let (a, b) = (f[k], f[(k + 1) % 3]);
            let len = view.doc.points[a as usize]
                .sub(view.doc.points[b as usize])
                .dot(view.doc.points[a as usize].sub(view.doc.points[b as usize]))
                .sqrt();
            for node in [a, b] {
                let e = edge_sum.entry(node).or_insert((0.0, 0));
                e.0 += len;
                e.1 += 1;
            }
        }
    }
    // Bins are the reference implementation's [4]: <1, 1-5, 5-10, 10-25, 25-50, 50-100, >100 %.
    const BIN_EDGES: [f64; 6] = [0.01, 0.05, 0.10, 0.25, 0.50, 1.00];
    let mut bins = [0usize; 7];
    let mut rel_max = 0.0f64;
    let mut abs_max = 0.0f64;
    let mut rel_sum = 0.0f64;
    let mut worst: Vec<(f64, Vec3)> = Vec::new();
    for (node, (sum, count)) in &edge_sum {
        let p = view.doc.points[*node as usize];
        let Some((d, _)) = input.nearest(p) else {
            continue;
        };
        let local = if *count > 0 { sum / *count as f64 } else { diag };
        let rel = if local > 0.0 { d / local } else { 0.0 };
        abs_max = abs_max.max(d);
        rel_max = rel_max.max(rel);
        rel_sum += rel;
        let mut slot = BIN_EDGES.len();
        for (i, edge) in BIN_EDGES.iter().enumerate() {
            if rel < *edge {
                slot = i;
                break;
            }
        }
        bins[slot] += 1;
        if rel >= 0.10 {
            worst.push((rel, p));
        }
    }
    let nodes = edge_sum.len().max(1);
    let over_10 = bins[3] + bins[4] + bins[5] + bins[6];
    let over_10_share = over_10 as f64 / nodes as f64;

    // --- [V5].2 interface face-normal deviation, orientation-agnostic ---
    let mut dev30 = 0usize;
    let mut dev45 = 0usize;
    let mut dev60 = 0usize;
    for f in &interface {
        let tri = [
            view.doc.points[f[0] as usize],
            view.doc.points[f[1] as usize],
            view.doc.points[f[2] as usize],
        ];
        let centroid = tri[0].add(tri[1]).add(tri[2]).scale(1.0 / 3.0);
        if let (Some(n), Some((_, t))) = (tri_normal(tri), input.nearest(centroid)) {
            let cos = n.dot(input.normals[t]).abs().clamp(0.0, 1.0);
            let deg = cos.acos().to_degrees();
            if deg > 30.0 {
                dev30 += 1;
            }
            if deg > 45.0 {
                dev45 += 1;
            }
            if deg > 60.0 {
                dev60 += 1;
            }
        }
    }

    // --- [V5].3 the reverse direction: input surface with no interface near it ---
    //
    // Not part of the reference implementation's report, and added here because it is the
    // only direction that catches material the mesher *lost* - a chamfered or fragmented
    // result passes [V1]-[V4] and the forward direction untouched. It is reported as INFO,
    // not gated, for two reasons: it is sampled (vertices + centroid per input triangle),
    // so a coarse input triangle reports its own sampling error; and a patch of surface
    // that a higher-priority body contains is *supposed* to be absent (R-A3/R-A4), which
    // is masked below rather than counted as loss.
    let mesh_tris: Vec<[Vec3; 3]> = interface
        .iter()
        .map(|f| {
            [
                view.doc.points[f[0] as usize],
                view.doc.points[f[1] as usize],
                view.doc.points[f[2] as usize],
            ]
        })
        .collect();
    if v5_timing {
        eprintln!("[VERIFY-TIME] V5 edge+normal {:.2}s", v5_clock.elapsed().as_secs_f64());
        v5_clock = std::time::Instant::now();
    }
    let mesh_index = TriIndex::build(mesh_tris);
    let mut lost_max = 0.0f64;
    let mut overridden = 0usize;
    if v5_timing {
        eprintln!("[VERIFY-TIME] V5 mesh index {:.2}s", v5_clock.elapsed().as_secs_f64());
        v5_clock = std::time::Instant::now();
    }
    let mut lost_items: Vec<(f64, Vec3)> = Vec::new();
    for (index, component) in surfaces.iter().enumerate() {
        for tri in &component.tris {
            let centroid = tri[0].add(tri[1]).add(tri[2]).scale(1.0 / 3.0);
            for p in tri.iter().chain(std::iter::once(&centroid)) {
                let masked = surfaces.iter().enumerate().any(|(other, rival)| {
                    other != index
                        && rival.closed
                        && rival.priority < component.priority
                        && per_component[other].contains(*p)
                });
                if masked {
                    overridden += 1;
                    continue;
                }
                if let Some((d, _)) = mesh_index.nearest(*p) {
                    if d > lost_max {
                        lost_max = d;
                    }
                    lost_items.push((d, *p));
                }
            }
        }
    }

    // --- [V5].4 per-component volume: did the right material get the right amount? ---
    //
    // The interface can sit exactly on the surface and the mesh still be wrong, because
    // nothing above asks *which side of it got which material*. A feature thinner than
    // the sizing floor is the case that matters: S6 classifies by per-vertex parity, so
    // a body no lattice vertex ever lands inside forms no region at all - the surface
    // around it is perfect and its material is simply absent. Measured on a 0.0180-thick
    // limb against `h_min = 0.0208`: 2 region keys where there should be 3, every other
    // check passing.
    //
    // A body a *higher-priority* body contains is supposed to have no volume (R-A3/R-A4),
    // so it is masked here exactly as the reverse-distance direction masks it.
    if v5_timing {
        eprintln!("[VERIFY-TIME] V5 lost {:.2}s", v5_clock.elapsed().as_secs_f64());
        v5_clock = std::time::Instant::now();
    }
    let set_offsets = field_i64(view.doc, "RegionSetOffsets");
    let set_components = field_i64(view.doc, "RegionSetComponents");
    let region_key = cell_i64(view.doc, "region_key").unwrap_or_default();
    let mut meshed: std::collections::BTreeMap<i32, f64> = std::collections::BTreeMap::new();
    if !set_offsets.is_empty() {
        for (slot, &c) in view.tets.iter().enumerate() {
            let key = region_key.get(c).copied().unwrap_or(-1);
            if key < 0 {
                continue;
            }
            let k = key as usize;
            if k >= set_offsets.len() {
                continue;
            }
            let start = if k == 0 { 0 } else { set_offsets[k - 1] as usize };
            let end = set_offsets[k] as usize;
            let n = view.doc.cell(c);
            if n.len() != 4 {
                continue;
            }
            let p: Vec<Vec3> = n.iter().map(|i| view.doc.points[*i as usize]).collect();
            let vol = p[1]
                .sub(p[0])
                .cross(p[2].sub(p[0]))
                .dot(p[3].sub(p[0]))
                .abs()
                / 6.0;
            let _ = slot;
            for x in &set_components[start.min(set_components.len())..end.min(set_components.len())]
            {
                if *x != 0 {
                    *meshed.entry(*x as i32).or_insert(0.0) += vol;
                }
            }
        }
    }
    let mut volume_losses = 0usize;
    for (index, component) in surfaces.iter().enumerate() {
        // Signed volume of the closed input surface, by the divergence theorem.
        let stl: f64 = component
            .tris
            .iter()
            .map(|t| t[0].cross(t[1]).dot(t[2]) / 6.0)
            .sum::<f64>()
            .abs();
        if !component.closed || stl <= 0.0 {
            continue;
        }
        // Which X this component is: the surfaces are listed in `meshgen.inputs` order
        // and components are numbered from 1 in that order.
        let x = index as i32 + 1;
        let got = meshed.get(&x).copied().unwrap_or(0.0);
        let centroid = {
            let mut c = Vec3::new(0.0, 0.0, 0.0);
            for t in &component.tris {
                c = c.add(t[0].add(t[1]).add(t[2]).scale(1.0 / 3.0));
            }
            c.scale(1.0 / component.tris.len().max(1) as f64)
        };
        let masked = surfaces.iter().enumerate().any(|(other, rival)| {
            other != index
                && rival.closed
                && rival.priority < component.priority
                && per_component[other].contains(centroid)
        });
        s.metric(&format!("component_{x}_volume_input"), stl);
        s.metric(&format!("component_{x}_volume_meshed"), got);
        if masked {
            continue;
        }
        // The *expected* volume is not the input volume when bodies overlap: a
        // higher-priority body wins where they meet (R-A3/R-A4), so component X is
        // entitled only to the part of itself no higher-priority body covers. Comparing
        // against the raw input volume reported a sphere-overlapped cube as 28.9% short
        // when almost all of that is the priority rule doing its job. Estimated by
        // stratified point sampling, which is enough resolution for a 10% gate and needs
        // no boolean geometry.
        // The divergence-theorem sum is exact only for a surface that does not intersect
        // itself. A component built as a *union of overlapping parts* - a strut lattice,
        // a bolted assembly exported as one body - has every overlap region counted once
        // per part, so `stl` is the sum of the parts while the mesh correctly contains the
        // union. On the 15-box lattice that gap alone read as **12 %** of "lost" volume at
        // every resolution - a plateau that looked like a mesher defect and was entirely
        // the denominator, constant by construction because the overlap does not shrink
        // with `h`.
        //
        // The sampled estimate is union-correct (winding number, per shell), so it is the
        // only sound basis once self-intersection is detected. It stays a fallback rather
        // than the default because it is far too coarse to replace the exact sum on clean
        // input - ~0.4 % at this sample count, against errors of that same order.
        let sampled = sampled_volume(&per_component[index], &component.tris);
        s.metric(&format!("component_{x}_volume_sampled"), sampled);
        let self_intersecting = sampled > 0.0 && (stl - sampled).abs() / sampled > 0.05;
        if self_intersecting {
            s.push(
                VerifyItem::bare(
                    Severity::Info,
                    "V5.self_intersecting_input",
                    format!(
                        "component {x}: the input's divergence-theorem volume {stl:.6e} disagrees \
                         with a union-correct sampled estimate {sampled:.6e} by {:.1}%, so the \
                         surface intersects itself and its exact volume is the sum of its \
                         overlapping parts, not the union it encloses. `volume_expected` and \
                         `volume_error` for this component are computed from the sampled \
                         estimate instead, and so carry its ~0.5% sampling noise.",
                        (stl - sampled).abs() / sampled * 100.0
                    ),
                ),
                cap,
            );
        }
        let basis = if self_intersecting { sampled } else { stl };
        let expected = expected_volume(surfaces, &per_component, index, basis);
        s.metric(&format!("component_{x}_volume_expected"), expected);
        if expected <= 0.0 {
            continue;
        }
        let error = (got - expected).abs() / expected;
        s.metric(&format!("component_{x}_volume_error"), error);
        if got <= 0.0 {
            volume_losses += 1;
            s.push(
                VerifyItem::bare(
                    Severity::Fail,
                    "V5.component_volume_lost",
                    format!(
                        "component {x} has input volume {stl:.6e} but owns no element in the mesh - \
                         its material is absent. The usual cause is a feature thinner than the \
                         sizing floor: S6 classifies by per-vertex parity, so a body no lattice \
                         vertex lands inside never forms a region."
                    ),
                ),
                cap,
            );
        } else if error > 0.10 {
            volume_losses += 1;
            s.push(
                VerifyItem::bare(
                    Severity::Warn,
                    "V5.component_volume_error",
                    format!(
                        "component {x} meshed volume {got:.6e} differs from its priority-resolved \
                         expected volume {expected:.6e} (raw input {stl:.6e}) by {:.2}%",
                        error * 100.0
                    ),
                ),
                cap,
            );
        }
    }
    s.metric("component_volume_failures", volume_losses as f64);

    // Cross-check on this check itself: the sum over *every* tet, independent of region
    // attribution. If that matches the mesh's own hull volume while the per-component
    // figures do not add up, the defect is in attribution; if it does not match, the
    // per-component figures are measuring a mesh that is already short and the fault is
    // upstream. Reported always, because a checker whose bias has never been bounded is
    // not evidence.
    let mut total = 0.0f64;
    for &c in &view.tets {
        let n = view.doc.cell(c);
        if n.len() != 4 {
            continue;
        }
        let p: Vec<Vec3> = n.iter().map(|i| view.doc.points[*i as usize]).collect();
        total += p[1]
            .sub(p[0])
            .cross(p[2].sub(p[0]))
            .dot(p[3].sub(p[0]))
            .abs()
            / 6.0;
    }
    s.metric("mesh_total_volume", total);
    // Which cells are *misattributed*: centroid strictly inside a component, region set
    // not naming it. This is the defect `mesh_total_volume` proves must exist whenever a
    // component's meshed volume is short while the mesh itself is complete - the material
    // is present and wearing the wrong label. Counting it directly turns a volume
    // discrepancy into a list of cells someone can look at.
    let mut misattributed = 0usize;
    let mut misattributed_volume = 0.0f64;
    // **The mirror, and `[V5]` was blind to it until 2026-08-16.** The loop below skips every
    // cell that *does* name the component (`if named { continue }`), so it can only ever find
    // material the mesh **dropped** — never material the mesh **added**. Those are different
    // defects with different fixes, and the second is exactly what a8 has: `[V13]` reads its
    // boundary as displaced *outward* (signed offset +2.17 % of a local edge against a mean
    // deviation of 2.70 %, displacement 0.863), and every one of its 1,138 dominant off-surface
    // faces lies wholly outside the input with no corner on the far side. A body that is
    // uniformly fatter than its input passes the old check with `misattributed_cells = 0`,
    // which a8 does. Symmetry here is not tidiness — it is the only way the check can see the
    // failure that is actually present.
    let mut overattributed = 0usize;
    let mut overattributed_volume = 0.0f64;
    let mut overattributed_never_cut = 0usize;
    let mut overattributed_never_cut_volume = 0.0f64;
    let provenance_of = cell_i64(view.doc, "provenance");
    let escalation_of = cell_i64(view.doc, "escalation_reason");
    let mut overattributed_table = 0usize;
    let mut overattributed_table_volume = 0.0f64;
    let mut worst_overattributed: Vec<(f64, Vec3, i32)> = Vec::new();
    // The worst offenders, so the finding names places rather than a number. Ranked by the
    // cell's own volume: the biggest misattributed element is the one worth looking at.
    // Whether each tet's centroid is inside each closed component, computed once and in parallel:
    // the three scans below all ask it, and it is most of `[V5]`'s time on a large mesh. Indexed
    // by tet slot and collected in order, so it is the same table on any thread count.
    if v5_timing {
        eprintln!("[VERIFY-TIME] V5 volumes {:.2}s", v5_clock.elapsed().as_secs_f64());
        v5_clock = std::time::Instant::now();
    }
    let centroid_inside: Vec<Vec<bool>> = {
        use rayon::prelude::*;
        surfaces
            .iter()
            .enumerate()
            .map(|(index, component)| {
                if !component.closed {
                    return Vec::new();
                }
                view.tets
                    .par_iter()
                    .map(|&c| {
                        let n = view.doc.cell(c);
                        if n.len() != 4 {
                            return false;
                        }
                        let p: Vec<Vec3> =
                            n.iter().map(|i| view.doc.points[*i as usize]).collect();
                        let centroid = p[0].add(p[1]).add(p[2]).add(p[3]).scale(0.25);
                        per_component[index].contains(centroid)
                    })
                    .collect()
            })
            .collect()
    };
    if v5_timing {
        eprintln!("[VERIFY-TIME] V5 centroid table {:.2}s", v5_clock.elapsed().as_secs_f64());
        v5_clock = std::time::Instant::now();
    }
    let mut worst_misattributed: Vec<(f64, Vec3, i32)> = Vec::new();
    // Contracts §5.1: under the feature-envelope profile the mesh's boundary may lie anywhere within
    // the stamped bound of the input, so a cell whose centroid is that close to the input surface
    // has no side to be wrong about; only one farther in or out is a labelling error.
    let envelope_band = (field_i64(view.doc, "FidelityProfile").first() == Some(&1))
        .then(|| field_f64(view.doc, "FidelityDelta").first().copied().unwrap_or(0.0))
        .filter(|d| *d > 0.0);
    let mut within_envelope = 0usize;
    for (index, component) in surfaces.iter().enumerate() {
        if !component.closed {
            continue;
        }
        let x = index as i32 + 1;
        for (slot, &c) in view.tets.iter().enumerate() {
            let n = view.doc.cell(c);
            if n.len() != 4 {
                continue;
            }
            let key = region_key.get(c).copied().unwrap_or(-1);
            let named = if key < 0 || set_offsets.is_empty() {
                false
            } else {
                let k = key as usize;
                let start = if k == 0 { 0 } else { set_offsets[k - 1] as usize };
                let end = set_offsets[k].min(set_components.len() as i64) as usize;
                set_components[start.min(set_components.len())..end].contains(&(x as i64))
            };
            let p: Vec<Vec3> = n.iter().map(|i| view.doc.points[*i as usize]).collect();
            let centroid = p[0].add(p[1]).add(p[2]).add(p[3]).scale(0.25);
            let inside = centroid_inside[index][slot];
            if let Some(band) = envelope_band {
                if named != inside && per_component[index].nearest(centroid).is_some_and(|(d, _)| d <= band) {
                    within_envelope += 1;
                    continue;
                }
            }
            if named {
                // Carries the component, centroid strictly outside it: material the mesh added.
                if !inside {
                    let volume = p[1]
                        .sub(p[0])
                        .cross(p[2].sub(p[0]))
                        .dot(p[3].sub(p[0]))
                        .abs()
                        / 6.0;
                    overattributed += 1;
                    overattributed_volume += volume;
                    // Was this cell ever opened by the cut? A cell the cut *split* and then
                    // over-filled is a §6 table defect; a cell the cut never touched which
                    // nevertheless carries the component is an S6 **classification** defect, and
                    // they are fixed in different stages. `provenance` 0 is `Lattice`.
                    if provenance_of
                        .as_ref()
                        .and_then(|a| a.get(c).copied())
                        .is_some_and(|v| v == 0)
                    {
                        overattributed_never_cut += 1;
                        overattributed_never_cut_volume += volume;
                    }
                    // And which stage owns it: `escalation_reason` -1 is §6's frozen table
                    // deciding the child's side combinatorially from the row; anything else is
                    // §7.5 seeding a piece by sampling its interior. The fix differs.
                    if escalation_of
                        .as_ref()
                        .and_then(|a| a.get(c).copied())
                        .is_some_and(|v| v < 0)
                    {
                        overattributed_table += 1;
                        overattributed_table_volume += volume;
                    }
                    worst_overattributed.push((volume, centroid, x));
                }
                continue;
            }
            // **Inside a body is not owed to it when a higher-priority body also holds the point**
            // (R-A4: the winner takes the overlap). p1's ten cavities outrank the metal around them,
            // and every cavity cell read as metal missing - 249,772 cells whose volume summed to the
            // cavities' own, to the digit.
            let masked = surfaces.iter().enumerate().any(|(other, rival)| {
                other != index
                    && rival.closed
                    && rival.priority < component.priority
                    && centroid_inside[other][slot]
            });
            if inside && !masked {
                misattributed += 1;
                let volume = p[1]
                    .sub(p[0])
                    .cross(p[2].sub(p[0]))
                    .dot(p[3].sub(p[0]))
                    .abs()
                    / 6.0;
                misattributed_volume += volume;
                worst_misattributed.push((volume, centroid, x));
            }
        }
    }
    // **Is an over-attributed tet a defect, or an artefact of testing tets against a PIECE-level
    // decision?** §7.5 seeds a whole piece from one interior sample and the piece is then fanned;
    // a fan tet of a non-convex piece can have its own centroid outside the body while the piece
    // is correctly labelled. The discriminator is the rest of its own group: tets sharing a parent
    // cell and a region key are one labelled body, so if ANY of them has a centroid inside, the
    // label is right; if NONE does, the whole group sits outside the geometry and the label itself
    // is wrong.
    //
    // **Both halves are real defects — they are different ones.** Group-outside is a LABELLING
    // fault: material the input does not have, wearing a body's name. Lobe-outside is a SHAPE
    // fault: the piece is correctly labelled and its boundary simply extends past the surface,
    // which is precisely what `[V13]` measures as an outward-displaced material boundary. Reading
    // the second as an artefact of the check would discard a8's actual P3 damage. On a8 the split
    // is 26 cells / 1.784e-05 labelling against 632 cells / 1.012e-05 shape, and the 26 coincide
    // exactly with the cells §6's table decided — so the two questions separate cleanly by stage.
    let mut overattributed_lonely = 0usize;
    let mut overattributed_lonely_volume = 0.0f64;
    if overattributed > 0 {
        if let Some(parent) = cell_i64(view.doc, "parent_cell") {
            let mut group_has_inside: std::collections::HashMap<(i64, i64), bool> =
                std::collections::HashMap::new();
            for (index, component) in surfaces.iter().enumerate() {
                if !component.closed {
                    continue;
                }
                for (slot, &c) in view.tets.iter().enumerate() {
                    let n = view.doc.cell(c);
                    if n.len() != 4 {
                        continue;
                    }
                    let key = (
                        parent.get(c).copied().unwrap_or(-1),
                        region_key.get(c).copied().unwrap_or(-1) as i64,
                    );
                    let entry = group_has_inside.entry(key).or_insert(false);
                    *entry = *entry || centroid_inside[index][slot];
                }
            }
            for (volume, centroid, _) in &worst_overattributed {
                // Re-find the cell by its centroid is not possible here, so the group test is
                // applied over the same scan below; this loop only totals the lonely ones.
                let _ = (volume, centroid);
            }
            for (index, component) in surfaces.iter().enumerate() {
                if !component.closed {
                    continue;
                }
                let x = index as i32 + 1;
                for (slot, &c) in view.tets.iter().enumerate() {
                    let n = view.doc.cell(c);
                    if n.len() != 4 {
                        continue;
                    }
                    let key = region_key.get(c).copied().unwrap_or(-1);
                    let named = if key < 0 || set_offsets.is_empty() {
                        false
                    } else {
                        let k = key as usize;
                        let start = if k == 0 { 0 } else { set_offsets[k - 1] as usize };
                        let end = set_offsets[k].min(set_components.len() as i64) as usize;
                        set_components[start.min(set_components.len())..end].contains(&(x as i64))
                    };
                    if !named {
                        continue;
                    }
                    let p: Vec<Vec3> = n.iter().map(|i| view.doc.points[*i as usize]).collect();
                    if centroid_inside[index][slot] {
                        continue;
                    }
                    let group = (
                        parent.get(c).copied().unwrap_or(-1),
                        region_key.get(c).copied().unwrap_or(-1) as i64,
                    );
                    if !group_has_inside.get(&group).copied().unwrap_or(false) {
                        overattributed_lonely += 1;
                        overattributed_lonely_volume += p[1]
                            .sub(p[0])
                            .cross(p[2].sub(p[0]))
                            .dot(p[3].sub(p[0]))
                            .abs()
                            / 6.0;
                    }
                }
            }
        }
    }
    if v5_timing {
        eprintln!("[VERIFY-TIME] V5 misattr {:.2}s", v5_clock.elapsed().as_secs_f64());
        v5_clock = std::time::Instant::now();
    }
    // **The mechanism, tested directly (P-4.4).** A-8's parent cell 98213 is a single unsplit
    // tet, all four nodes lattice, labelled component 1 — while two of those nodes sit 0.219 h and
    // 0.583 h OUTSIDE the surface and the other two were snapped onto it by S7. A cell whose nodes
    // are all outside-or-on has no edge crossing (an edge from an on-surface node to an outside
    // node does not cross), so no cut is offered and the cell is classified wholesale. Classified
    // as *inside*, it hands the body a cell's worth of material the input does not have, and the
    // material boundary lands on its outer faces, up to 0.58 h off the geometry.
    //
    // The test is "no node is strictly inside": a body genuinely occupying a cell puts at least
    // one node in it. Counting cells that carry a component on no such evidence sizes the defect
    // without assuming the mechanism — a cell with a node strictly inside is legitimately claimed
    // however its boundary is drawn.
    // Per NODE, not per tet corner: a node is a corner of some twenty tets, and the scan below
    // asked the point-in-solid question once for each of them. Computed once, in parallel,
    // indexed by node - the same table on any thread count.
    let node_inside: Vec<Vec<bool>> = {
        use rayon::prelude::*;
        surfaces
            .iter()
            .enumerate()
            .map(|(index, component)| {
                if !component.closed {
                    return Vec::new();
                }
                view.doc
                    .points
                    .par_iter()
                    .map(|q| per_component[index].contains(*q))
                    .collect()
            })
            .collect()
    };
    let mut claimed_without_evidence = 0usize;
    let mut claimed_without_evidence_volume = 0.0f64;
    for (index, component) in surfaces.iter().enumerate() {
        if !component.closed {
            continue;
        }
        let x = index as i32 + 1;
        for &c in &view.tets {
            let n = view.doc.cell(c);
            if n.len() != 4 {
                continue;
            }
            let key = region_key.get(c).copied().unwrap_or(-1);
            let named = if key < 0 || set_offsets.is_empty() {
                false
            } else {
                let k = key as usize;
                let start = if k == 0 { 0 } else { set_offsets[k - 1] as usize };
                let end = set_offsets[k].min(set_components.len() as i64) as usize;
                set_components[start.min(set_components.len())..end].contains(&(x as i64))
            };
            if !named {
                continue;
            }
            if n.iter().any(|i| node_inside[index][*i as usize]) {
                continue;
            }
            let p: Vec<Vec3> = n.iter().map(|i| view.doc.points[*i as usize]).collect();
            claimed_without_evidence += 1;
            claimed_without_evidence_volume += p[1]
                .sub(p[0])
                .cross(p[2].sub(p[0]))
                .dot(p[3].sub(p[0]))
                .abs()
                / 6.0;
        }
    }
    s.metric("claimed_with_no_node_inside", claimed_without_evidence as f64);
    s.metric("claimed_with_no_node_inside_volume", claimed_without_evidence_volume);
    s.metric("overattributed_cells_whole_group_outside", overattributed_lonely as f64);
    s.metric("overattributed_volume_whole_group_outside", overattributed_lonely_volume);
    s.metric("overattributed_cells", overattributed as f64);
    s.metric("overattributed_cells_never_cut", overattributed_never_cut as f64);
    s.metric("overattributed_volume_never_cut", overattributed_never_cut_volume);
    s.metric("overattributed_cells_table", overattributed_table as f64);
    s.metric("overattributed_volume_table", overattributed_table_volume);
    s.metric("overattributed_volume", overattributed_volume);
    s.metric(
        "overattributed_volume_share",
        if meshed.values().sum::<f64>() > 0.0 {
            overattributed_volume / meshed.values().sum::<f64>()
        } else {
            0.0
        },
    );
    s.metric("misattributed_cells", misattributed as f64);
    s.metric("misattributed_volume", misattributed_volume);
    s.metric(
        "misattributed_volume_share",
        if meshed.values().sum::<f64>() > 0.0 {
            misattributed_volume / meshed.values().sum::<f64>()
        } else {
            0.0
        },
    );
    s.metric("meshed_sum_over_components", meshed.values().sum::<f64>());
    s.metric("interface_nodes", nodes as f64);
    if envelope_band.is_some() {
        s.metric("side_ambiguous_within_envelope", within_envelope as f64);
    }
    s.metric("rel_distance_max", rel_max);
    s.metric("rel_distance_mean", rel_sum / nodes as f64);
    s.metric("abs_distance_max", abs_max);
    s.metric("bin_under_1pct", bins[0] as f64);
    s.metric("bin_1_to_5pct", bins[1] as f64);
    s.metric("bin_5_to_10pct", bins[2] as f64);
    s.metric("bin_10_to_25pct", bins[3] as f64);
    s.metric("bin_25_to_50pct", bins[4] as f64);
    s.metric("bin_50_to_100pct", bins[5] as f64);
    s.metric("bin_over_100pct", bins[6] as f64);
    s.metric("over_10pct_share", over_10_share);
    s.metric("normal_dev_over_30deg", dev30 as f64);
    s.metric("normal_dev_over_45deg", dev45 as f64);
    s.metric("normal_dev_over_60deg", dev60 as f64);
    s.metric("normal_dev_over_60deg_share", dev60 as f64 / interface.len() as f64);
    s.metric("input_to_interface_max", lost_max);
    s.metric("input_to_interface_max_frac", lost_max / diag);
    s.metric("samples_overridden_by_priority", overridden as f64);
    s.metric("input_triangles", all.len() as f64);
    s.metric("interface_faces", interface.len() as f64);

    // Gates, all from the contract: max relative distance, the >10% share, and the
    // >60-degree normal share. `surface_distance_frac` overrides the max-distance gate.
    // **Reported, not just measured.** The metric has been computed since G7-3 and never
    // surfaced as a finding, which is exactly why the suite is blind to this failure mode:
    // the nodes are right, the mesh is watertight and conforming, `[V1]`/`[V2]`/`[V3]` all
    // pass, and the only symptom is that elements at a body's edges and corners carry the
    // background label. The aggregate volume error can stay under its gate while the
    // silhouette is visibly notched, because the deficit is a thin shell over a large area.
    //
    // (`check_v5` used to end with `if !fired { s.status = Pass }`, an unconditional reset
    // that discarded any finding pushed above the gates while the summary still counted it.
    // Removed at plan M-1.0: the status is whatever the findings say, contracts §4.3.)
    if overattributed > 0 {
        s.push(
            VerifyItem::bare(
                Severity::Warn,
                "V5.overattributed_material",
                format!(
                    "{overattributed} cell(s) carry a component their centroid is strictly \
                     outside, totalling {overattributed_volume:e} of material the input does not \
                     have; the mesh's body is fatter than the geometry there, which `[V13]` sees \
                     as a boundary displaced outward"
                ),
            ),
            cap,
        );
        worst_overattributed
            .sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (volume, centroid, x) in worst_overattributed.iter().take(8) {
            let mut item = VerifyItem::bare(
                Severity::Warn,
                "V5.overattributed_material",
                format!(
                    "a cell of volume {volume:.4e} carries component {x} and its centroid is \
                     outside it"
                ),
            );
            item.coordinates.push(*centroid);
            s.push(item, cap);
        }
    }
    if misattributed > 0 {
        s.push(
            VerifyItem::bare(
                Severity::Warn,
                "V5.misattributed_material",
                format!(
                    "{misattributed} cell(s) have a centroid strictly inside a component and do \
                     not carry it, totalling {misattributed_volume:.6e} of material; the element \
                     exists and the mesh is conforming, so the region label is what is wrong"
                ),
            ),
            cap,
        );
        worst_misattributed
            .sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (volume, centroid, x) in worst_misattributed.iter().take(8) {
            let mut item = VerifyItem::bare(
                Severity::Warn,
                "V5.misattributed_material",
                format!(
                    "a cell of volume {volume:.4e} sits inside component {x} and is labelled \
                     without it"
                ),
            );
            item.coordinates.push(*centroid);
            s.push(item, cap);
        }
    }
    // Contracts §5.1: under the feature-envelope profile a node's distance is held to the stamped
    // bound, not to a share of its local edge - a simplified patch is off the input by design.
    let envelope = field_i64(view.doc, "FidelityProfile").first() == Some(&1);
    let envelope_delta = field_f64(view.doc, "FidelityDelta").first().copied().unwrap_or(0.0);
    if envelope {
        s.metric("envelope_delta", envelope_delta);
        if !(abs_max <= envelope_delta) {
            s.push(
                VerifyItem::bare(
                    Severity::Warn,
                    "V5.interface_off_envelope",
                    format!("an interface node is {abs_max:.3e} from the nearest input surface, past the profile's bound {envelope_delta:.3e}"),
                ),
                cap,
            );
        }
    }
    if !envelope && rel_max > gates.surface_distance_frac {
        worst.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        for (rel, p) in worst.iter() {
            let mut item = VerifyItem::bare(
                Severity::Warn,
                "V5.interface_off_surface",
                format!(
                    "interface node is {:.1}% of its local interface edge length from the nearest input surface",
                    rel * 100.0
                ),
            );
            item.coordinates.push(*p);
            s.push(item, cap);
        }
    }
    if !envelope && over_10_share > 0.05 {
        s.push(
            VerifyItem::bare(
                Severity::Warn,
                "V5.interface_distance_distribution",
                format!(
                    "{:.2}% of interface nodes are more than 10% of a local edge from the surface (gate 5%)",
                    over_10_share * 100.0
                ),
            ),
            cap,
        );
    }
    if dev60 as f64 / interface.len() as f64 > 0.05 {
        s.push(
            VerifyItem::bare(
                Severity::Warn,
                "V5.normal_deviation",
                format!(
                    "{dev60} interface face(s) ({:.2}%) deviate more than 60 deg from the surface they sit on (gate 5%)",
                    dev60 as f64 / interface.len() as f64 * 100.0
                ),
            ),
            cap,
        );
    }
    s
}

impl TriIndex {
    // AI-FUNC-SUMMARY:
    // Purpose: Whether a point is strictly inside this closed surface, by ray-crossing parity.
    // Inputs: the query point.
    // Returns: true when the +X ray crosses an odd number of triangles.
    // Side effects: None.
    // Notes: [V5] needs this for one job only - deciding whether a patch of input surface was
    //   *legitimately* removed because a higher-priority body contains it. A fixed +X ray is enough
    //   at that job's tolerance - *provided the ray is not axis-aligned*. A +X ray grazes every
    //   face of an axis-aligned box and counts those hits inconsistently; see the direction below.
    fn contains(&self, p: Vec3) -> bool {
        // Generalized winding number, not ray parity. Parity counts crossings, so on a
        // surface that intersects itself - a lattice built as overlapping struts, an
        // assembly exported as one body - a ray through an overlap picks up the extra
        // shells and the answer flips. That is the same defect S6 needs the winding
        // number for, and it made this function read 0.01288 against an analytic union
        // of 0.01787 on the strut lattice.
        //
        // Solid angle per triangle by Van Oosterom-Strackee, summed and normalised. A
        // point inside k overlapping shells has winding k, so the test is `>= 0.5`
        // rather than `== 1`, which is exactly what makes a union measurable.
        // A point strictly outside the triangles' bounding box is outside their convex hull, so
        // the whole surface lies in an open half-space not containing it and subtends less than
        // 2*pi: |winding| < 0.5 and the answer is `false` exactly, for an open surface too. The
        // sum below would say the same after visiting every triangle; this says it first.
        if self.tris.is_empty()
            || p.x < self.lo.x
            || p.y < self.lo.y
            || p.z < self.lo.z
            || p.x > self.hi.x
            || p.y > self.hi.y
            || p.z > self.hi.z
        {
            return false;
        }
        let mut total = 0.0f64;
        for tri in &self.tris {
            let a = tri[0].sub(p);
            let b = tri[1].sub(p);
            let c = tri[2].sub(p);
            let (la, lb, lc) = (
                a.dot(a).sqrt(),
                b.dot(b).sqrt(),
                c.dot(c).sqrt(),
            );
            if la == 0.0 || lb == 0.0 || lc == 0.0 {
                return true; // the point is a vertex of the surface
            }
            let numerator = a.dot(b.cross(c));
            let denominator =
                la * lb * lc + a.dot(b) * lc + a.dot(c) * lb + b.dot(c) * la;
            total += 2.0 * numerator.atan2(denominator);
        }
        (total / (4.0 * std::f64::consts::PI)).abs() >= 0.5
    }
}

// AI-FUNC-SUMMARY:
// Purpose: The volume component `index` is entitled to once higher-priority bodies have taken their
//   share (R-A3/R-A4).
// Inputs: every component, their triangle indices, the component of interest, and its raw volume.
// Returns: the priority-resolved expected volume.
// Side effects: None.
// Notes: Stratified sampling over the component's bounding box rather than boolean geometry: the
//   gate it feeds is 10%, and a deterministic lattice of samples is reproducible run to run, which
//   a random one would not be (R-P2). When no higher-priority body overlaps at all the raw volume is
//   returned untouched, so the common single-body case costs nothing and stays exact.
fn expected_volume(
    surfaces: &[SurfaceComponent],
    indices: &[TriIndex],
    index: usize,
    raw: f64,
) -> f64 {
    let me = &surfaces[index];
    let rivals: Vec<usize> = surfaces
        .iter()
        .enumerate()
        .filter(|(other, r)| *other != index && r.closed && r.priority < me.priority)
        .map(|(other, _)| other)
        .collect();
    if rivals.is_empty() {
        return raw;
    }
    let mut lo = me.tris[0][0];
    let mut hi = me.tris[0][0];
    for t in &me.tris {
        for p in t {
            lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
    }
    let span = hi.sub(lo);
    const N: usize = 48;
    // Integer counts per slab, summed: the same totals on any thread count.
    use rayon::prelude::*;
    let (inside_me, inside_and_free) = (0..N)
        .into_par_iter()
        .map(|i| {
            let (mut me_n, mut free_n) = (0usize, 0usize);
            for j in 0..N {
                for k in 0..N {
                    let p = Vec3::new(
                        lo.x + span.x * (i as f64 + 0.5) / N as f64,
                        lo.y + span.y * (j as f64 + 0.5) / N as f64,
                        lo.z + span.z * (k as f64 + 0.5) / N as f64,
                    );
                    if !indices[index].contains(p) {
                        continue;
                    }
                    me_n += 1;
                    if !rivals.iter().any(|r| indices[*r].contains(p)) {
                        free_n += 1;
                    }
                }
            }
            (me_n, free_n)
        })
        .reduce(|| (0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    if inside_me == 0 {
        return raw;
    }
    raw * inside_and_free as f64 / inside_me as f64
}


// AI-FUNC-SUMMARY:
// Purpose: Union-correct volume estimate of one component, sampling each connected shell separately.
// Inputs: the component's triangles and an index over all of them.
// Returns: the estimate; 0 when there is nothing to sample.
// Side effects: None.
// Notes: Sampling the *component's* bounding box is what made the first version useless on a strut
//   lattice: a 0.05 strut inside a 0.5366 box gets ~4.5 samples across at any affordable count, and
//   a thin feature at that density is systematically under-counted (measured 19% low). Splitting
//   into connected shells first and sampling each shell's own bounds puts the full sample budget
//   across the feature instead - 48 samples across the same strut rather than 4.5.
//
//   Overlaps are counted once by charging each sample to the *first* shell that contains it, so the
//   result is the union rather than the sum of parts, which is the whole point. Deterministic
//   lattice, so the figure is reproducible run to run (R-P2).
fn sampled_volume(index: &TriIndex, tris: &[[Vec3; 3]]) -> f64 {
    let shells = connected_shells(tris);
    const N: usize = 48;
    let mut volume = 0.0f64;
    for (order, shell) in shells.iter().enumerate() {
        let mut lo = tris[shell[0]][0];
        let mut hi = tris[shell[0]][0];
        for t in shell {
            for p in &tris[*t] {
                lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
                hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
            }
        }
        let span = hi.sub(lo);
        if span.x <= 0.0 || span.y <= 0.0 || span.z <= 0.0 {
            continue;
        }
        let own = TriIndex::build(shell.iter().map(|t| tris[*t]).collect());
        let earlier: Vec<TriIndex> = shells[..order]
            .iter()
            .map(|s| TriIndex::build(s.iter().map(|t| tris[*t]).collect()))
            .collect();
        use rayon::prelude::*;
        let inside: usize = (0..N)
            .into_par_iter()
            .map(|i| {
                let mut n = 0usize;
                for j in 0..N {
                    for k in 0..N {
                        let p = Vec3::new(
                            lo.x + span.x * (i as f64 + 0.5) / N as f64,
                            lo.y + span.y * (j as f64 + 0.5) / N as f64,
                            lo.z + span.z * (k as f64 + 0.5) / N as f64,
                        );
                        if own.contains(p) && !earlier.iter().any(|e| e.contains(p)) {
                            n += 1;
                        }
                    }
                }
                n
            })
            .sum();
        volume += span.x * span.y * span.z * inside as f64 / (N * N * N) as f64;
    }
    let _ = index;
    volume
}

// AI-FUNC-SUMMARY: Split a triangle soup into connected shells by shared vertex position; returns one index list per shell; side effects: none.
fn connected_shells(tris: &[[Vec3; 3]]) -> Vec<Vec<usize>> {
    let key = |p: Vec3| {
        (
            (p.x * 1.0e9).round() as i64,
            (p.y * 1.0e9).round() as i64,
            (p.z * 1.0e9).round() as i64,
        )
    };
    let mut at_vertex: HashMap<(i64, i64, i64), Vec<usize>> = HashMap::new();
    for (index, tri) in tris.iter().enumerate() {
        for p in tri {
            at_vertex.entry(key(*p)).or_default().push(index);
        }
    }
    let mut seen = vec![false; tris.len()];
    let mut out: Vec<Vec<usize>> = Vec::new();
    for start in 0..tris.len() {
        if seen[start] {
            continue;
        }
        let mut shell = Vec::new();
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(t) = stack.pop() {
            shell.push(t);
            for p in &tris[t] {
                if let Some(neighbours) = at_vertex.get(&key(*p)) {
                    for n in neighbours {
                        if !seen[*n] {
                            seen[*n] = true;
                            stack.push(*n);
                        }
                    }
                }
            }
        }
        shell.sort_unstable();
        out.push(shell);
    }
    out
}

// ---------------------------------------------------------------------------
// [V13] Interface fidelity - the material boundary measured against the input
// ---------------------------------------------------------------------------

/// One material-boundary face, already charged to the component whose surface it is
/// supposed to lie on, measured in two groups that must not be mixed.
///
/// **Corners** answer P3: is this face *anchored to* the surface? A face whose three
/// vertices are cut nodes on the surface is a chord of it, which is what a mesh of flat
/// facets can be; a face whose vertices are lattice nodes or a cell centroid is somewhere
/// else entirely, which is the staircase.
///
/// **Interior** (edge midpoints and centroid) answers a different question: given that the
/// face is anchored, how far does it sag across the curvature between its corners? That is
/// chord error, it falls as `h^2`, and it is traded against P2 by refinement — reporting it
/// as a P3 violation would declare every curved surface unmeshable and hide the staircase
/// inside a number that can never reach zero.
struct BoundaryFace {
    component: usize,
    area: f64,
    local_h: f64,
    /// Unit normal, for P-4's two-sided feature-size cast. Its sign is the face's own winding
    /// and is not meaningful here — the measurement casts both ways and adds the hits.
    normal: Vec3,
    /// The face's three node ids, so P-4 can ask `node_origin` what kind of node each corner is.
    nodes: [usize; 3],
    /// Which corner carries `deviation_max` — the one actually off the surface.
    worst_corner: usize,
    /// Mean |distance| over the three corners — roughness *and* displacement together.
    deviation: f64,
    /// Largest |distance| over the corners; "on the surface" is read from this.
    deviation_max: f64,
    /// Mean **signed** corner distance; + is outside the body, − is inside it. This is the
    /// term that survives averaging over a displaced boundary and cancels over a rough one.
    offset: f64,
    /// Mean |distance| over the interior samples: the chord sag.
    chord: f64,
    /// Largest |distance| over the interior samples.
    chord_max: f64,
    /// Why the cell behind this face escalated, when the mesh says so: the `Escalation`
    /// ordinal of the lowest-numbered reason among the face's owners, or -1 when neither
    /// owner escalated. Diagnostic only — present under `RUSTMSPT_CUT_DIAG`.
    escalation: i64,
    centroid: Vec3,
}

/// Per-component accumulator, all sums area-weighted so a coarse face cannot outvote a
/// fine one by being counted once.
#[derive(Default)]
struct FidelityAcc {
    area: f64,
    on_surface_area: f64,
    deviation: f64,
    deviation_frac: f64,
    deviation_max: f64,
    deviation_max_frac: f64,
    offset: f64,
    offset_frac: f64,
    chord: f64,
    chord_frac: f64,
    chord_max: f64,
    chord_max_frac: f64,
    faces: usize,
}

// AI-FUNC-SUMMARY: Fold one boundary face into an accumulator, area-weighted; side effects: mutates acc.
fn absorb(acc: &mut FidelityAcc, f: &BoundaryFace, tol: f64) {
    let h = if f.local_h > 0.0 { f.local_h } else { 1.0 };
    acc.faces += 1;
    acc.area += f.area;
    acc.deviation += f.area * f.deviation;
    acc.deviation_frac += f.area * f.deviation / h;
    acc.offset += f.area * f.offset;
    acc.offset_frac += f.area * f.offset / h;
    acc.deviation_max = acc.deviation_max.max(f.deviation_max);
    acc.deviation_max_frac = acc.deviation_max_frac.max(f.deviation_max / h);
    acc.chord += f.area * f.chord;
    acc.chord_frac += f.area * f.chord / h;
    acc.chord_max = acc.chord_max.max(f.chord_max);
    acc.chord_max_frac = acc.chord_max_frac.max(f.chord_max / h);
    if f.deviation_max <= tol * h {
        acc.on_surface_area += f.area;
    }
}

// AI-FUNC-SUMMARY:
// Purpose: `PLAN_mesh_generation.md` P3 - every material boundary in the mesh lies **on** the input
//   surface - measured as displacement, on the volume, per component.
// Inputs: the mesh view, the tet face-owner map from `[V3]`, the input surfaces, the gates, the cap.
// Returns: the `[V13]` section.
// Side effects: None.
// Notes: This exists because `[V5]` cannot answer P3 and the record shows what that costs.
//   `[V5]` measures the *declared* interface - the tagged triangle cells - against the input, and
//   those nodes are snapped onto the surface by S7, so it reads essentially exact on a mesh whose
//   real material boundary is a staircase half a cell away. The staircase is undeclared: it is a
//   face between two tets whose region sets differ and which carries no tag. P3 is a statement
//   about *that* face, so this check derives the boundary from the volume - region set against
//   region set - and never consults a tag.
//
//   **Corners, not the whole face.** P3 is read from the face's three vertices. A face whose
//   vertices are cut nodes on the surface is a *chord* of it - the best a flat facet can do, with
//   a sag that falls as `h^2` and is traded against P2 by refinement. A face whose vertices are
//   lattice nodes or a cell centroid is somewhere else entirely, and that is the staircase P3
//   forbids. Measuring the whole face at once mixes them: on the sphere it charged the mesher for
//   87 % of its boundary area when most of that was irreducible faceting. The sag is still
//   reported, as `chord_*`, as its own number.
//
//   **Two numbers, not one, and that pairing is the point.** A boundary can be wrong in two ways
//   that no single distance separates: *rough but centred* (it zigzags across the surface) and
//   *smooth but displaced* (it is a clean sheet in the wrong place). Both raise mean |distance|.
//   Only the **signed** mean separates them - roughness cancels, displacement does not. A recorded
//   change traded the first for the second on one fixture, reported a 26 % improvement on a proxy,
//   and made the plate 2.6x thinner than true; nothing in the suite noticed. `displacement_share`
//   (|offset| / deviation) is that discrimination as a single number: ~0 is rough, ~1 is displaced.
//   Both violate P3 - the pairing is for diagnosis, not for grading one as acceptable.
//
//   The sign convention is + outside the body, - inside, taken from the nearest input triangle's
//   plane and corrected by the component's enclosed signed volume, since an STL states its winding
//   but does not guarantee it. Open sheets have no inside, so their offset is reported with the
//   raw winding and is meaningful only in magnitude.
fn check_v13(
    view: &MeshView,
    owners: &HashMap<[i64; 3], Vec<usize>>,
    surfaces: &[SurfaceComponent],
    gates: &VerifyGates,
    cap: usize,
    export: &mut Vec<FaceFidelity>,
    effective: Option<&EffectiveInput>,
) -> VerifySection {
    let mut s = VerifySection::new("V13", "Interface fidelity");
    // Contracts §5.1: under the feature-envelope profile the exact rows are reported, not gated;
    // the gate is the two-sided certificate within the stamped `FidelityDelta`.
    let envelope = field_i64(view.doc, "FidelityProfile").first() == Some(&1);
    let exact_fail = if envelope { Severity::Info } else { Severity::Fail };
    let exact_warn = if envelope { Severity::Info } else { Severity::Warn };
    if surfaces.is_empty() {
        s.status = CheckStatus::Skipped;
        s.skipped_reason =
            Some("no input surfaces supplied; pass them as `surfaces:` in the config".to_string());
        return s;
    }
    let Some(region_key) = cell_i64(view.doc, "region_key") else {
        s.status = CheckStatus::Skipped;
        s.skipped_reason = Some(
            "cell array 'region_key' absent; the material boundary is defined by which element \
             owns which material, so there is nothing to measure without it"
                .to_string(),
        );
        return s;
    };
    let sets = decode_set_table(view.doc, "RegionSet");
    if sets.is_empty() {
        s.status = CheckStatus::Skipped;
        s.skipped_reason =
            Some("field arrays 'RegionSetOffsets'/'RegionSetComponents' absent".to_string());
        return s;
    }

    let per_component: Vec<TriIndex> = surfaces
        .iter()
        .map(|c| TriIndex::build(c.tris.clone()))
        .collect();
    let orientation: Vec<f64> = surfaces
        .iter()
        .map(|c| {
            let v: f64 = c.tris.iter().map(|t| t[0].cross(t[1]).dot(t[2]) / 6.0).sum();
            if v < 0.0 {
                -1.0
            } else {
                1.0
            }
        })
        .collect();
    // Reported so P-1.2's element-count gate has an input-side denominator: elements per unit
    // interface area has to be normalised by something both meshers see identically, and the
    // *mesh's* own boundary area is not that - a fanned staircase has more of it than the
    // surface it approximates, which would flatter exactly the construction under audit.
    let input_area: f64 = surfaces
        .iter()
        .flat_map(|c| c.tris.iter())
        .map(|t| {
            let n = t[1].sub(t[0]).cross(t[2].sub(t[0]));
            0.5 * n.dot(n).sqrt()
        })
        .sum();

    let inside_set = |k: i64| -> Vec<i64> {
        if k < 0 {
            return Vec::new();
        }
        match sets.get(k as usize) {
            Some(members) => members.iter().copied().filter(|x| *x != 0).collect(),
            None => Vec::new(),
        }
    };

    // Diagnostic, present only under `RUSTMSPT_CUT_DIAG`: which gap in the §6 table sent
    // each tet to the fallback. Gate P-3.1 needs the P3 damage attributed per reason, not
    // per cell count, because a reason that escalates many cells and costs no surface area
    // is not the one to design against.
    let escalation_reason = cell_i64(view.doc, "escalation_reason");
    let reason_of = |cells: &[usize]| -> i64 {
        escalation_reason.as_ref().map_or(-1, |per_cell| {
            cells
                .iter()
                .filter_map(|c| per_cell.get(*c).copied())
                .filter(|r| *r >= 0)
                .min()
                .unwrap_or(-1)
        })
    };

    let plane_tol = gates.plane_tol_frac * view.diag;
    let mut keys: Vec<&[i64; 3]> = owners.keys().collect();
    keys.sort_unstable();
    let mut boundary: Vec<BoundaryFace> = Vec::new();
    let mut boundary_owners: Vec<Vec<usize>> = Vec::new();
    let mut void_faces = 0usize;
    for k in keys {
        let cells = &owners[k];
        // The material boundary, read off the volume: a face whose two tets disagree about
        // which components they are inside, or a face with one tet that is inside something
        // and is not the domain box. Nothing here consults a face tag - a boundary the mesher
        // failed to declare is still a boundary, and is precisely the case that has been
        // invisible.
        let mut candidates: Vec<i64> = match cells.len() {
            2 => {
                let a = inside_set(region_key.get(cells[0]).copied().unwrap_or(-1));
                let b = inside_set(region_key.get(cells[1]).copied().unwrap_or(-1));
                a.iter()
                    .filter(|x| !b.contains(x))
                    .chain(b.iter().filter(|x| !a.contains(x)))
                    .copied()
                    .collect()
            }
            1 => {
                if on_domain_plane(view, k, plane_tol, None) {
                    continue;
                }
                let a = inside_set(region_key.get(cells[0]).copied().unwrap_or(-1));
                if !a.is_empty() {
                    void_faces += 1;
                }
                a
            }
            _ => continue,
        };
        candidates.sort_unstable();
        candidates.dedup();
        if candidates.is_empty() {
            continue;
        }

        let p = [
            view.doc.points[k[0] as usize],
            view.doc.points[k[1] as usize],
            view.doc.points[k[2] as usize],
        ];
        let normal = p[1].sub(p[0]).cross(p[2].sub(p[0]));
        let area = 0.5 * normal.dot(normal).sqrt();
        if area <= 0.0 {
            continue;
        }
        let local_h = [p[1].sub(p[0]), p[2].sub(p[1]), p[0].sub(p[2])]
            .iter()
            .map(|e| e.dot(*e).sqrt())
            .sum::<f64>()
            / 3.0;
        let unit_normal = normal.scale(1.0 / (2.0 * area));
        let centroid = p[0].add(p[1]).add(p[2]).scale(1.0 / 3.0);
        // Two sample groups, kept apart on purpose — see `BoundaryFace`. The corners say
        // whether the face is anchored to the surface (P3); the interior says how far a
        // face that *is* anchored sags across the curvature between them (chord error,
        // which falls as h^2 and is P2's business, not P3's).
        let corners = [p[0], p[1], p[2]];
        let interior = [
            p[0].add(p[1]).scale(0.5),
            p[1].add(p[2]).scale(0.5),
            p[2].add(p[0]).scale(0.5),
            centroid,
        ];

        // Which component's surface this face is supposed to be: the nearest candidate at the
        // centroid. Where the symmetric difference names two - a high-priority body's boundary
        // re-exposing the label underneath - the face is a boundary of both, lying on either
        // satisfies P3, and charging it to the far one would report a displacement that is not
        // there.
        let mut chosen: Option<(f64, usize)> = None;
        for x in &candidates {
            let Ok(index) = usize::try_from(*x - 1) else {
                continue;
            };
            if index >= surfaces.len() {
                continue;
            }
            if let Some((d, _)) = per_component[index].nearest(centroid) {
                if chosen.is_none_or(|(best, _)| d < best) {
                    chosen = Some((d, index));
                }
            }
        }
        let Some((_, index)) = chosen else {
            continue;
        };

        let tri_index = &per_component[index];
        let orient = orientation[index];
        let (mut sum, mut max, mut signed) = (0.0f64, 0.0f64, 0.0f64);
        let mut worst_corner = 0usize;
        for (slot, q) in corners.iter().enumerate() {
            let Some((d, t)) = tri_index.nearest(*q) else {
                continue;
            };
            sum += d;
            if d > max {
                max = d;
                // Which corner carries `deviation_max`, so P-4 can ask what kind of node *it* is.
                // Attributing the face by "any lattice corner is bound" over-credits the bound
                // bucket: a face can have one corner sitting exactly on the surface and another
                // half an element off it, and only the second one is the defect.
                worst_corner = slot;
            }
            let side = q.sub(tri_index.tris[t][0]).dot(tri_index.normals[t]) * orient;
            signed += if side < 0.0 { -d } else { d };
        }
        let (mut chord, mut chord_max) = (0.0f64, 0.0f64);
        for q in &interior {
            let Some((d, _)) = tri_index.nearest(*q) else {
                continue;
            };
            chord += d;
            chord_max = chord_max.max(d);
        }
        boundary.push(BoundaryFace {
            component: index,
            area,
            local_h,
            normal: unit_normal,
            nodes: [k[0] as usize, k[1] as usize, k[2] as usize],
            worst_corner,
            deviation: sum / corners.len() as f64,
            deviation_max: max,
            offset: signed / corners.len() as f64,
            chord: chord / interior.len() as f64,
            chord_max,
            escalation: reason_of(cells),
            centroid,
        });
        boundary_owners.push(cells.clone());
    }

    if boundary.is_empty() {
        s.status = CheckStatus::Skipped;
        s.skipped_reason = Some(
            "the mesh has no material boundary: every tet carries the same region set, so there \
             is no interface to measure"
                .to_string(),
        );
        return s;
    }

    let tol = gates.interface_on_surface_frac;
    let mut per: std::collections::BTreeMap<usize, FidelityAcc> = std::collections::BTreeMap::new();
    let mut all = FidelityAcc::default();
    for f in &boundary {
        absorb(per.entry(f.component).or_default(), f, tol);
        absorb(&mut all, f, tol);
    }

    let norm = |acc: &FidelityAcc, v: f64| if acc.area > 0.0 { v / acc.area } else { 0.0 };
    s.metric("material_boundary_faces", all.faces as f64);
    s.metric("material_boundary_area", all.area);
    s.metric("input_surface_area", input_area);
    s.metric("void_boundary_faces", void_faces as f64);
    let on_frac = norm(&all, all.on_surface_area);
    s.metric("on_surface_area_frac", on_frac);
    s.metric("off_surface_area_frac", 1.0 - on_frac);
    s.metric("deviation_max", all.deviation_max);
    s.metric("deviation_max_frac_h", all.deviation_max_frac);
    s.metric("deviation_mean", norm(&all, all.deviation));
    s.metric("deviation_mean_frac_h", norm(&all, all.deviation_frac));
    s.metric("offset_mean", norm(&all, all.offset));
    s.metric("offset_mean_frac_h", norm(&all, all.offset_frac));
    // Chord sag, kept separate from everything above: this is what a flat facet costs
    // across curvature *given* that its corners are on the surface, it falls as h^2, and
    // it is what `chord_error_frac` already steers. It is not a P3 violation.
    s.metric("chord_mean", norm(&all, all.chord));
    s.metric("chord_mean_frac_h", norm(&all, all.chord_frac));
    s.metric("chord_max", all.chord_max);
    s.metric("chord_max_frac_h", all.chord_max_frac);
    // The discrimination, as one number: ~0 the boundary is rough about the right place,
    // ~1 it is a clean sheet in the wrong place. Undefined when the boundary is exact.
    let deviation_mean = norm(&all, all.deviation);
    s.metric(
        "displacement_share",
        if deviation_mean > 0.0 {
            norm(&all, all.offset).abs() / deviation_mean
        } else {
            0.0
        },
    );

    // P-3.1's second question: is the off-surface area at the surface's *creases*?
    //
    // A cap triangle can represent a flat patch of surface exactly, and cannot represent a
    // patch with a sharp edge running through it at all — the crease needs a mesh edge along
    // it. So where S7 fails to carry a feature curve as a chain of mesh edges, the cut slices
    // *across* the crease and the boundary must leave the surface no matter how good the
    // subdivision is. That is a different defect from the fallback's, it lives upstream in S7
    // rather than in the cut, and no local mesher fixes it.
    //
    // Measured as: off-surface area whose face centroid lies within one local edge length of
    // a curve the mesh declares (the `VTK_POLY_LINE` cells), against the rest.
    // Measured against the **input's** sharp edges, not the curves the mesh declares. The
    // first version of this used `view.curves` and reported a8 at 26.8 % near-curve — but a8
    // carries only 24 of its 1,404 locked segments as mesh edges, so that number was the
    // share near the few curves the mesh *kept*, which is not the question. The creases are a
    // property of the input and are derived from it here: an edge shared by two input
    // triangles whose normals differ by more than the feature angle.
    let curve_segments: Vec<(Vec3, Vec3)> = {
        let quant = |p: Vec3| {
            (
                (p.x * 1.0e9).round() as i64,
                (p.y * 1.0e9).round() as i64,
                (p.z * 1.0e9).round() as i64,
            )
        };
        let mut by_edge: HashMap<((i64, i64, i64), (i64, i64, i64)), Vec<(Vec3, Vec3, Vec3)>> =
            HashMap::new();
        for component in surfaces {
            for t in &component.tris {
                for k in 0..3 {
                    let (a, b) = (t[k], t[(k + 1) % 3]);
                    let (ka, kb) = (quant(a), quant(b));
                    let key = if ka <= kb { (ka, kb) } else { (kb, ka) };
                    by_edge.entry(key).or_default().push((a, b, tri_normal(*t).unwrap_or(
                        Vec3::new(0.0, 0.0, 1.0),
                    )));
                }
            }
        }
        // 45 degrees, the sizing default `feature_angle_deg`.
        const SHARP_COS: f64 = std::f64::consts::FRAC_1_SQRT_2;
        let mut out = Vec::new();
        for uses in by_edge.values() {
            let sharp = uses.len() < 2
                || uses.iter().enumerate().any(|(i, (_, _, na))| {
                    uses[i + 1..]
                        .iter()
                        .any(|(_, _, nb)| na.dot(*nb).abs() < SHARP_COS)
                });
            if sharp {
                out.push((uses[0].0, uses[0].1));
            }
        }
        out
    };
    if !curve_segments.is_empty() {
        let near_curve = |p: Vec3, radius: f64| -> bool {
            curve_segments.iter().any(|(a, b)| {
                let ab = b.sub(*a);
                let len2 = ab.dot(ab);
                let t = if len2 > 0.0 {
                    (p.sub(*a).dot(ab) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let d = p.sub(a.add(ab.scale(t)));
                d.dot(d) <= radius * radius
            })
        };
        let (mut near, mut away) = (0.0f64, 0.0f64);
        for f in &boundary {
            if f.deviation_max <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                continue;
            }
            if near_curve(f.centroid, f.local_h) {
                near += f.area;
            } else {
                away += f.area;
            }
        }
        s.metric("off_surface_area_near_curve", near);
        s.metric("off_surface_area_away_from_curve", away);
        s.metric(
            "off_surface_near_curve_share",
            if near + away > 0.0 { near / (near + away) } else { 0.0 },
        );
    }

    // P-3.1's third question, and the fork for what to do about it: was the off-surface face
    // ever *cut*, or is it a raw lattice face? `provenance` (§2.1) is `Lattice` on a tet the
    // cut never touched. A material boundary between two such tets means no cut was attempted
    // there at all — the surface passed through a cell S6 classified by vertex parity and S8
    // never opened, so the boundary is a staircase of untouched lattice faces. That is a
    // sizing/classification failure (Phase P-4), and no subdivision scheme reaches it.
    // A boundary between tets the cut *did* touch is the opposite: the cut ran and put the
    // face in the wrong place, which is P-3's to fix.
    if let Some(provenance) = cell_i64(view.doc, "provenance") {
        let (mut untouched, mut touched) = (0.0f64, 0.0f64);
        for (f, cells) in boundary.iter().zip(boundary_owners.iter()) {
            if f.deviation_max <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                continue;
            }
            // 0 is `Provenance::Lattice` — the cut never wrote this tet.
            if cells
                .iter()
                .all(|c| provenance.get(*c).copied().unwrap_or(0) == 0)
            {
                untouched += f.area;
            } else {
                touched += f.area;
            }
        }
        s.metric("off_surface_area_never_cut", untouched);
        s.metric("off_surface_area_cut_wrong", touched);
        // **Phase P-4's first measurement, and it is a falsifiable one.** The never-cut area is
        // charged to sizing on the argument that these are bodies no lattice vertex lands inside -
        // so no cut is offered and the material boundary is a raw lattice face. That argument
        // predicts something checkable: the geometry there should be **thinner than one element**.
        // Local feature size is measured two-sidedly, by casting from the face centroid along
        // +/- its own normal and adding the first hits, which is the body's thickness (or the
        // gap's width) through that point - the quantity `h` has to resolve. Binned against the
        // face's own edge length:
        //
        //   t/h < 1   the feature cannot be resolved at this h at all - the claim holds
        //   1 <= t/h < 2   marginal; one refinement level would settle it
        //   t/h >= 2   resolved, and still wrong - which the claim does NOT explain
        //
        // The third bin is why this is worth measuring rather than asserting. If it is large, the
        // never-cut damage is not a sizing failure and P-4 is aimed at the wrong thing.
        let all_tris: Vec<[Vec3; 3]> = surfaces.iter().flat_map(|c| c.tris.iter().copied()).collect();
        if !all_tris.is_empty() {
            let index = TriIndex::build(all_tris);
            let (mut thin, mut marginal, mut resolved, mut open) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
            let mut ratio_area = 0.0f64;
            let mut ratio_sum = 0.0f64;
            for (f, cells) in boundary.iter().zip(boundary_owners.iter()) {
                if f.deviation_max <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                    continue;
                }
                if !cells
                    .iter()
                    .all(|c| provenance.get(*c).copied().unwrap_or(0) == 0)
                {
                    continue;
                }
                let h = f.local_h.max(f64::MIN_POSITIVE);
                // Eight elements is far enough to settle "thin or not" and keeps the bucket walk
                // to a handful of cells; anything past it is not a resolution question.
                let limit = 8.0 * h;
                let normal = f.normal;
                let (a, b) = (
                    index.first_hit(f.centroid, normal, limit),
                    index.first_hit(f.centroid, normal.scale(-1.0), limit),
                );
                match (a, b) {
                    (Some(a), Some(b)) => {
                        let ratio = (a + b) / h;
                        ratio_area += f.area;
                        ratio_sum += ratio * f.area;
                        if ratio < 1.0 {
                            thin += f.area;
                        } else if ratio < 2.0 {
                            marginal += f.area;
                        } else {
                            resolved += f.area;
                        }
                    }
                    // Nothing within eight elements on one side: not a thin feature at all.
                    _ => open += f.area,
                }
            }
            // **Where the rest of it is.** With the never-cut bin measured at 0.3 % of the total,
            // the no-escalation damage is almost entirely faces the cut DID produce. `regime`
            // says which machinery produced them: 0 normal, 2 the collapsed/band path. Splitting
            // the off-surface area by it is what separates "S8 cut it wrong" from "S3/S4 handed
            // S8 a thin region it then represented as designed".
            if let Some(regime) = cell_i64(view.doc, "regime") {
                let (mut normal, mut banded, mut mixed) = (0.0f64, 0.0f64, 0.0f64);
                for (f, cells) in boundary.iter().zip(boundary_owners.iter()) {
                    if f.deviation_max <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                        continue;
                    }
                    let any_band = cells
                        .iter()
                        .any(|c| regime.get(*c).copied().unwrap_or(0) != 0);
                    let all_band = cells
                        .iter()
                        .all(|c| regime.get(*c).copied().unwrap_or(0) != 0);
                    if all_band {
                        banded += f.area;
                    } else if any_band {
                        mixed += f.area;
                    } else {
                        normal += f.area;
                    }
                }
                s.metric("off_surface_area_regime_normal", normal);
                s.metric("off_surface_area_regime_band", banded);
                s.metric("off_surface_area_regime_mixed", mixed);
            }
            // **P-4.1: what kind of NODES does an off-surface material boundary stand on?** This
            // is the question `provenance` could not answer, and §6.1's wrong mechanism came from
            // asking it of the cells. A face whose three corners are all lattice nodes is a
            // staircase - the boundary is running along the background grid. A face standing on
            // cut nodes is a cut that ran and landed in the wrong place. The two need opposite
            // fixes, and the split is the first thing P-4.1 has to know.
            if let Some(origin) = point_i64(view.doc, "node_origin") {
                let (mut lattice, mut cut, mut mixed) = (0.0f64, 0.0f64, 0.0f64);
                let (mut lattice_faces, mut cut_faces, mut mixed_faces) = (0usize, 0usize, 0usize);
                for f in boundary.iter() {
                    if f.deviation_max <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                        continue;
                    }
                    let interned = f
                        .nodes
                        .iter()
                        .filter(|n| origin.get(**n).copied().unwrap_or(0) != 0)
                        .count();
                    match interned {
                        0 => {
                            lattice += f.area;
                            lattice_faces += 1;
                        }
                        3 => {
                            cut += f.area;
                            cut_faces += 1;
                        }
                        _ => {
                            mixed += f.area;
                            mixed_faces += 1;
                        }
                    }
                    let _ = f.worst_corner;
                }
                s.metric("off_surface_area_on_lattice_nodes", lattice);
                s.metric("off_surface_area_on_cut_nodes", cut);
                s.metric("off_surface_area_on_mixed_nodes", mixed);
                s.metric("off_surface_faces_on_lattice_nodes", lattice_faces as f64);
                s.metric("off_surface_faces_on_cut_nodes", cut_faces as f64);
                s.metric("off_surface_faces_on_mixed_nodes", mixed_faces as f64);
                // **How far off, relative to the element.** A lattice corner a few per cent off is
                // a snap that nearly landed; one at half an element is the background grid showing
                // through, and one at a whole element is the surface a full cell away from where
                // the boundary was drawn. The three want different answers, so P-4 may not treat
                // them as one population.
                let mut bins = [0.0f64; 4];
                let mut worst_area = 0.0f64;
                let mut worst_sum = 0.0f64;
                for f in boundary.iter() {
                    let h = f.local_h.max(f64::MIN_POSITIVE);
                    if f.deviation_max <= tol * h {
                        continue;
                    }
                    // The population a snap would have to reach: the offending corner is a
                    // lattice node S7 left free. Binning the wider "any lattice corner" set
                    // describes a different population and would misprice the lever.
                    let node = f.nodes[f.worst_corner];
                    if origin.get(node).copied().unwrap_or(0) != 0 {
                        continue;
                    }
                    let ratio = f.deviation_max / h;
                    worst_area += f.area;
                    worst_sum += ratio * f.area;
                    let slot = if ratio < 0.25 {
                        0
                    } else if ratio < 0.5 {
                        1
                    } else if ratio < 1.0 {
                        2
                    } else {
                        3
                    };
                    bins[slot] += f.area;
                }
                s.metric("lattice_corner_off_under_quarter_h", bins[0]);
                s.metric("lattice_corner_off_quarter_to_half_h", bins[1]);
                s.metric("lattice_corner_off_half_to_one_h", bins[2]);
                s.metric("lattice_corner_off_over_one_h", bins[3]);
                if worst_area > 0.0 {
                    s.metric("lattice_corner_off_mean_over_h", worst_sum / worst_area);
                }
                // **The decisive split for P-4.** `constraint_kind` is S7's own record of what each
                // node was bound to: 0 free, 1 on a surface, 2 on a curve, 3 a corner. An
                // off-surface material boundary standing on a node S7 marked *free* is a staircase
                // the pipeline never claimed to have placed - a resolution or classification
                // question. One standing on a node S7 marked as **on a surface** is different in
                // kind: the mesher recorded that node as lying on the geometry and `[V13]` measures
                // it half an element away, so S7's own contract is not being met and no amount of
                // refinement fixes it.
                if let Some(kind) = point_i64(view.doc, "constraint_kind") {
                    let (mut free, mut bound) = (0.0f64, 0.0f64);
                    let (mut free_faces, mut bound_faces) = (0usize, 0usize);
                    for f in boundary.iter() {
                        if f.deviation_max <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                            continue;
                        }
                        // The corner that IS off the surface, not merely some corner of the face.
                        let node = f.nodes[f.worst_corner];
                        if origin.get(node).copied().unwrap_or(0) != 0 {
                            continue;
                        }
                        if kind.get(node).copied().unwrap_or(0) != 0 {
                            bound += f.area;
                            bound_faces += 1;
                        } else {
                            free += f.area;
                            free_faces += 1;
                        }
                    }
                    // **Is the off-surface boundary a face BETWEEN two parent lattice cells, or a face
                // inside one?** This is the split a8 needs. A boundary inside one parent cell is a
                // cap — §7.6 cut the cell and put its material boundary somewhere; if that is off
                // the surface, the cut is wrong. A boundary between two parents is the shared
                // lattice face itself: neither cell put a cap there, they simply disagree about
                // the material across a face that was never cut, and the staircase runs along the
                // background grid. `[JCT-FALLBACK]` is only 118 of a8's 2,613 escalated cells, so
                // "the fan chamfered it" cannot be the explanation and this tells us what is.
                if let Some(parent) = cell_i64(view.doc, "parent_cell") {
                    let (mut between, mut within) = (0.0f64, 0.0f64);
                    for (f, cells) in boundary.iter().zip(boundary_owners.iter()) {
                        if f.deviation_max <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                            continue;
                        }
                        let mut parents: Vec<i64> = cells
                            .iter()
                            .map(|c| parent.get(*c).copied().unwrap_or(-1))
                            .collect();
                        parents.sort_unstable();
                        parents.dedup();
                        if parents.len() > 1 {
                            between += f.area;
                        } else {
                            within += f.area;
                        }
                    }
                    s.metric("off_surface_area_between_parent_cells", between);
                    s.metric("off_surface_area_within_one_parent_cell", within);
                    // Cross-tabulated with the node kind, because neither split alone names the
                    // population: a8 is 46/54 between/within and 76/24 lattice/interned, and those
                    // are compatible with several different defects. The four-way table is what
                    // says which one.
                    let mut cross = [0.0f64; 4];
                    for (f, cells) in boundary.iter().zip(boundary_owners.iter()) {
                        if f.deviation_max <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                            continue;
                        }
                        let mut parents: Vec<i64> = cells
                            .iter()
                            .map(|c| parent.get(*c).copied().unwrap_or(-1))
                            .collect();
                        parents.sort_unstable();
                        parents.dedup();
                        let interned =
                            origin.get(f.nodes[f.worst_corner]).copied().unwrap_or(0) != 0;
                        cross[usize::from(parents.len() > 1) * 2 + usize::from(interned)] += f.area;
                    }
                    // The dominant a8 bucket, listed rather than counted, because "an uncut shared
                    // face separating different materials" is a shape that has to be looked at
                    // before it can be explained. Print-only.
                    if std::env::var_os("RUSTMSPT_V13_DIAG").is_some() {
                        let mut worst: Vec<(f64, usize)> = boundary
                            .iter()
                            .enumerate()
                            .filter(|(i, f)| {
                                if f.deviation_max <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                                    return false;
                                }
                                let cells = &boundary_owners[*i];
                                let mut ps: Vec<i64> = cells
                                    .iter()
                                    .map(|c| parent.get(*c).copied().unwrap_or(-1))
                                    .collect();
                                ps.sort_unstable();
                                ps.dedup();
                                // P-3.8: the puzzling combination — a structurally displaced
                                // boundary INSIDE one parent cell standing on lattice corners. A
                                // cap's corners are on the surface by construction, so this is not
                                // a cap, and it is half of a8's structural residue.
                                ps.len() == 1
                                    && f.deviation_max
                                        > 0.25 * f.local_h.max(f64::MIN_POSITIVE)
                                    && origin
                                        .get(f.nodes[f.worst_corner])
                                        .copied()
                                        .unwrap_or(0)
                                        == 0
                            })
                            .map(|(i, f)| (f.area, i))
                            .collect();
                        worst.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
                        let straddles = |f: &BoundaryFace| -> bool {
                            let idx = &per_component[f.component];
                            let mut pos = false;
                            let mut neg = false;
                            for n in &f.nodes {
                                let q = view.doc.points[*n];
                                let Some((d, t)) = idx.nearest(q) else { continue };
                                if d <= tol * f.local_h.max(f64::MIN_POSITIVE) {
                                    continue;
                                }
                                let side =
                                    q.sub(idx.tris[t][0]).dot(idx.normals[t]) * orientation[f.component];
                                if side < 0.0 {
                                    neg = true;
                                } else {
                                    pos = true;
                                }
                            }
                            pos && neg
                        };
                        let (mut n_straddle, mut a_straddle) = (0usize, 0.0f64);
                        for (_, i) in &worst {
                            if straddles(&boundary[*i]) {
                                n_straddle += 1;
                                a_straddle += boundary[*i].area;
                            }
                        }
                        println!(
                            "[V13-DIAG] {} structurally displaced face(s) INSIDE one parent cell on a lattice corner; \
                             {} of them ({:.5} of area) have corners on BOTH sides of the surface - the face is \
                             crossed and the crossing was lost",
                            worst.len(),
                            n_straddle,
                            a_straddle
                        );
                        for (_, i) in worst.iter().take(8) {
                            let f = &boundary[*i];
                            let cells = &boundary_owners[*i];
                            let info: Vec<String> = cells
                                .iter()
                                .map(|c| {
                                    format!(
                                        "cell {c} parent {} prov {} esc {}",
                                        parent.get(*c).copied().unwrap_or(-1),
                                        provenance.get(*c).copied().unwrap_or(-1),
                                        cell_i64(view.doc, "escalation_reason")
                                            .and_then(|a| a.get(*c).copied())
                                            .unwrap_or(-9)
                                    )
                                })
                                .collect();
                            // Signed distance per corner, orientation-corrected: + outside the
                            // body, - inside. If the two unsnapped corners straddle the surface,
                            // the face IS crossed and the crossing was lost; if they are both
                            // outside, the face is genuinely outside and the neighbour's material
                            // assignment is what is wrong. The two need opposite fixes.
                            let signs: Vec<f64> = f
                                .nodes
                                .iter()
                                .map(|n| {
                                    let q = view.doc.points[*n];
                                    let idx = &per_component[f.component];
                                    match idx.nearest(q) {
                                        Some((d, t)) => {
                                            let side = q
                                                .sub(idx.tris[t][0])
                                                .dot(idx.normals[t])
                                                * orientation[f.component];
                                            let v = if side < 0.0 { -d } else { d };
                                            (v / f.local_h.max(f64::MIN_POSITIVE) * 1000.0).round()
                                                / 1000.0
                                        }
                                        None => f64::NAN,
                                    }
                                })
                                .collect();
                            println!("[V13-DIAG]   signed d/h per corner: {signs:?}");
                            println!(
                                "[V13-DIAG]   area {:.3e} dev/h {:.1}% nodes {:?} at {:?} | {}",
                                f.area,
                                100.0 * f.deviation_max / f.local_h.max(f64::MIN_POSITIVE),
                                f.nodes,
                                f.nodes
                                    .iter()
                                    .map(|n| {
                                        let p = view.doc.points[*n];
                                        (
                                            (p.x * 1.0e5).round() / 1.0e5,
                                            (p.y * 1.0e5).round() / 1.0e5,
                                            (p.z * 1.0e5).round() / 1.0e5,
                                        )
                                    })
                                    .collect::<Vec<_>>(),
                                info.join(" | ")
                            );
                        }
                    }
                    s.metric("off_surface_within_parent_worst_is_lattice", cross[0]);
                    s.metric("off_surface_within_parent_worst_is_interned", cross[1]);
                    s.metric("off_surface_between_parents_worst_is_lattice", cross[2]);
                    s.metric("off_surface_between_parents_worst_is_interned", cross[3]);
                }
                // **P-3.6: how far off are the INTERNED corners?** After refinement a8's damage is
                // 37.7 % faces whose worst corner is a node the cut interned, all of them inside a
                // single parent cell (the between-parents share is 0.0 %). Two very different
                // things produce such a node: a *meeting point*, the closest approach of two cut
                // chords, which is an estimate of where the surfaces meet and should be within a
                // small fraction of an element; and a *centroid* — a face's centre or a piece's —
                // which is off the surface by construction and by about half an element. The
                // distance separates them, and they need different fixes: sharpen the estimate, or
                // stop coning to a centre.
                let mut interned_bins = [0.0f64; 3];
                for f in boundary.iter() {
                    let h = f.local_h.max(f64::MIN_POSITIVE);
                    if f.deviation_max <= tol * h {
                        continue;
                    }
                    let node = f.nodes[f.worst_corner];
                    if origin.get(node).copied().unwrap_or(0) == 0 {
                        continue;
                    }
                    let ratio = f.deviation_max / h;
                    let slot = if ratio < 0.1 {
                        0
                    } else if ratio < 0.3 {
                        1
                    } else {
                        2
                    };
                    interned_bins[slot] += f.area;
                }
                // **P-3.7: what would P3 read at a looser tolerance?** `interface_on_surface_frac`
                // is 0.02 - a corner counts as on the surface within 2 % of its own edge length -
                // and after the P-4.5 refinement more than half of a8's interned-corner damage sits
                // between that and 0.1 h. So the question "is the residue a structural defect or a
                // placement that is nearly right" has a direct answer: sweep the tolerance and see
                // where the number goes. A structural staircase sits at 0.2-0.6 h and barely moves;
                // a near-miss population collapses.
                for (label, factor) in [("05", 0.05f64), ("10", 0.10), ("25", 0.25)] {
                    let on: f64 = boundary
                        .iter()
                        .filter(|f| {
                            f.deviation_max <= factor * f.local_h.max(f64::MIN_POSITIVE)
                        })
                        .map(|f| f.area)
                        .sum();
                    let total: f64 = boundary.iter().map(|f| f.area).sum();
                    if total > 0.0 {
                        s.metric(&format!("on_surface_area_frac_at_{label}pct_h"), on / total);
                    }
                }
                // **P-3.8: decompose the STRUCTURAL core on its own.** P-3.7 showed the residue is
                // three different populations wearing one number, and that the part which matters
                // is the boundary sitting more than a quarter of an element off the geometry -
                // real displacement, not a placement that is nearly right. Everything measured so
                // far has been over the whole off-surface set, which on a1 and a4 is entirely
                // near-miss and on a8 is a mixture. This restricts the same questions to the
                // structural part, so the next fix is aimed at what is actually left.
                {
                    let structural = |f: &BoundaryFace| {
                        f.deviation_max > 0.25 * f.local_h.max(f64::MIN_POSITIVE)
                    };
                    let mut total = 0.0f64;
                    let (mut lattice_c, mut interned_c) = (0.0f64, 0.0f64);
                    let (mut between, mut within) = (0.0f64, 0.0f64);
                    for (f, cells) in boundary.iter().zip(boundary_owners.iter()) {
                        if !structural(f) {
                            continue;
                        }
                        total += f.area;
                        if origin.get(f.nodes[f.worst_corner]).copied().unwrap_or(0) == 0 {
                            lattice_c += f.area;
                        } else {
                            interned_c += f.area;
                        }
                        if let Some(parent) = cell_i64(view.doc, "parent_cell") {
                            let mut ps: Vec<i64> = cells
                                .iter()
                                .map(|c| parent.get(*c).copied().unwrap_or(-1))
                                .collect();
                            ps.sort_unstable();
                            ps.dedup();
                            if ps.len() > 1 {
                                between += f.area;
                            } else {
                                within += f.area;
                            }
                        }
                    }
                    s.metric("structural_off_surface_area", total);
                    s.metric("structural_worst_corner_lattice", lattice_c);
                    s.metric("structural_worst_corner_interned", interned_c);
                    s.metric("structural_between_parent_cells", between);
                    s.metric("structural_within_one_parent_cell", within);
                }
                s.metric("interned_corner_off_under_tenth_h", interned_bins[0]);
                s.metric("interned_corner_off_tenth_to_third_h", interned_bins[1]);
                s.metric("interned_corner_off_over_third_h", interned_bins[2]);
                s.metric("off_surface_area_lattice_corner_bound", bound);
                    s.metric("off_surface_area_lattice_corner_free", free);
                    s.metric("off_surface_faces_lattice_corner_bound", bound_faces as f64);
                    s.metric("off_surface_faces_lattice_corner_free", free_faces as f64);
                }
            }
            s.metric("never_cut_area_thinner_than_h", thin);
            s.metric("never_cut_area_within_2h", marginal);
            s.metric("never_cut_area_resolved", resolved);
            s.metric("never_cut_area_unbounded", open);
            if ratio_area > 0.0 {
                s.metric("never_cut_feature_size_over_h_mean", ratio_sum / ratio_area);
            }
        }
        s.metric(
            "off_surface_never_cut_share",
            if untouched + touched > 0.0 {
                untouched / (untouched + touched)
            } else {
                0.0
            },
        );
    }

    // P-3.1's census: the off-surface boundary area, charged to the escalation reason that
    // produced it. A face is charged to the lowest-numbered reason among its two owners, so
    // nothing is double counted; `escalation_-1` is the area no escalated cell touches, and
    // it is the interesting one - that is P3 damage the §6 table produced on its own, which
    // no replacement for the fallback would fix.
    if escalation_reason.is_some() {
        let mut per_reason: std::collections::BTreeMap<i64, (f64, f64, usize)> =
            std::collections::BTreeMap::new();
        for f in &boundary {
            let entry = per_reason.entry(f.escalation).or_default();
            entry.0 += f.area;
            if f.deviation_max > tol * f.local_h.max(f64::MIN_POSITIVE) {
                entry.1 += f.area;
                entry.2 += 1;
            }
        }
        for (reason, (area, off, faces)) in &per_reason {
            s.metric(&format!("escalation_{reason}_boundary_area"), *area);
            s.metric(&format!("escalation_{reason}_off_surface_area"), *off);
            s.metric(&format!("escalation_{reason}_off_surface_faces"), *faces as f64);
        }
    }

    let mut displaced: Vec<(i64, f64, f64)> = Vec::new();
    for (index, acc) in &per {
        let x = *index as i64 + 1;
        s.metric(&format!("component_{x}_boundary_area"), acc.area);
        s.metric(
            &format!("component_{x}_on_surface_area_frac"),
            norm(acc, acc.on_surface_area),
        );
        s.metric(
            &format!("component_{x}_deviation_mean"),
            norm(acc, acc.deviation),
        );
        s.metric(
            &format!("component_{x}_deviation_mean_frac_h"),
            norm(acc, acc.deviation_frac),
        );
        s.metric(
            &format!("component_{x}_deviation_max_frac_h"),
            acc.deviation_max_frac,
        );
        s.metric(
            &format!("component_{x}_chord_mean_frac_h"),
            norm(acc, acc.chord_frac),
        );
        s.metric(&format!("component_{x}_offset_mean"), norm(acc, acc.offset));
        let offset_frac = norm(acc, acc.offset_frac);
        s.metric(&format!("component_{x}_offset_mean_frac_h"), offset_frac);
        if offset_frac.abs() > gates.interface_offset_frac {
            displaced.push((x, norm(acc, acc.offset), offset_frac));
        }
    }

    // Gates. P3 admits no displacement, so the off-surface share is reported whenever it is
    // nonzero rather than against a tolerance on how much is allowed; `interface_on_surface_frac`
    // is only the numerical width of the word "on", and cut nodes that really are on the surface
    // measure ~1e-15 against it.
    // **A deviation within the run's coincidence tolerance is a weld-scale loss, reported, not
    // failed** (owner, 2026-11-07, after inspecting a3 bg8 L0: the faces left chamfer the
    // cube-sphere crease by ~1e-4). `CoincidenceEps` is what the mesher itself treats as one point;
    // absent, the check stays exact. The measured shares above are unchanged - only how a finding
    // that never leaves `eps` is graded.
    let eps_only = field_f64(view.doc, "CoincidenceEps").first().copied().filter(|e| *e > 0.0);
    // Approximate mode (`FidelityProfile` 2, owner 2026-11-07): smooth surfaces are held to the
    // input within `FidelityDelta`, so a deviation inside that bound is the profile working as
    // specified - graded like an eps-scale one, under its own code.
    let tolerance = (field_i64(view.doc, "FidelityProfile").first() == Some(&2))
        .then(|| field_f64(view.doc, "FidelityDelta").first().copied())
        .flatten()
        .filter(|d| *d > 0.0);
    let coincidence = match (eps_only, tolerance) {
        (Some(e), Some(d)) => Some(e.max(d)),
        (e, d) => e.or(d),
    };
    let within_eps = |deviation: f64| coincidence.is_some_and(|e| deviation <= e);
    let graded_code = |deviation: f64| {
        if eps_only.is_some_and(|e| deviation <= e) { "V13.within_eps" } else { "V13.within_tolerance" }
    };
    let eps_grade = if envelope { Severity::Info } else { Severity::Warn };
    let mut within_eps_faces = 0usize;
    if all.on_surface_area < all.area {
        let mut worst: Vec<&BoundaryFace> = boundary
            .iter()
            .filter(|f| f.deviation_max > tol * f.local_h.max(f64::MIN_POSITIVE))
            .collect();
        worst.sort_by(|a, b| {
            (b.deviation_max / b.local_h.max(f64::MIN_POSITIVE))
                .partial_cmp(&(a.deviation_max / a.local_h.max(f64::MIN_POSITIVE)))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let all_within = worst.iter().all(|f| within_eps(f.deviation_max));
        s.push(
            VerifyItem::bare(
                if all_within { eps_grade } else { exact_fail },
                if all_within { graded_code(all.deviation_max) } else { "V13.off_surface" },
                format!(
                    "{:.2}% of the material-boundary area is not anchored to the input surface \
                     (worst face has a corner {:.3e} away, {:.1}% of its own edge length; \
                     area-weighted mean {:.3e}). Measured on the face corners, so a flat facet \
                     chording a curved patch is not counted here - its sag is reported \
                     separately as `chord_mean`. P3 admits none of this: a face parallel to the \
                     surface and a fraction of h away is a violation, however small the fraction.",
                    (1.0 - on_frac) * 100.0,
                    all.deviation_max,
                    all.deviation_max_frac * 100.0,
                    deviation_mean,
                ),
            ),
            cap,
        );
        for f in worst.iter() {
            let eps_scale = within_eps(f.deviation_max);
            if eps_scale {
                within_eps_faces += 1;
            }
            let mut item = VerifyItem::bare(
                if eps_scale { eps_grade } else { exact_fail },
                if eps_scale { graded_code(f.deviation_max) } else { "V13.off_surface" },
                format!(
                    "a material-boundary face of area {:.3e} has a corner {:.3e} ({:.1}% of its \
                     own edge length) off component {}'s surface",
                    f.area,
                    f.deviation_max,
                    f.deviation_max / f.local_h.max(f64::MIN_POSITIVE) * 100.0,
                    f.component as i64 + 1,
                ),
            );
            item.coordinates.push(f.centroid);
            s.push(item, cap);
        }
    }
    for (x, offset, frac) in &displaced {
        let direction = if *offset < 0.0 { "into" } else { "out of" };
        s.push(
            VerifyItem::bare(
                exact_warn,
                "V13.displaced",
                format!(
                    "component {x}'s material boundary is displaced {direction} the body by \
                     {:.3e} on area-weighted average ({:.2}% of a local edge). A boundary that is \
                     merely rough averages to zero here, so this is the surface in the wrong \
                     place, not the surface roughly placed - the material on that side is \
                     systematically {}.",
                    offset.abs(),
                    frac.abs() * 100.0,
                    if *offset < 0.0 { "short" } else { "surplus" },
                ),
            ),
            cap,
        );
    }
    // **P3 as containment (contracts §5, plan M-1.5 / MG-02).** The corner test above is
    // necessary and not sufficient: three corners on a piecewise-planar surface do not put the
    // triangle they span on it - `good_cube.vtu` against a unit-cube STL reads 100 % "on" while
    // two of its interface triangles cut straight through the cube. A material-boundary face
    // meets P3 only if it lies inside the union of the input's facets, and the input meets it
    // only if every facet some body does not hide is covered by the mesh's boundary. Both
    // directions are measured here.
    let tagged: Vec<[usize; 3]> = view
        .faces
        .iter()
        .map(|&c| {
            let n = view.doc.cell(c);
            [n[0] as usize, n[1] as usize, n[2] as usize]
        })
        .collect();
    let cover = containment(view, &boundary, &tagged, surfaces, &per_component, gates.interface_on_surface_frac);
    s.metric("contained_area_frac", cover.contained_area_frac);
    s.metric("faces_not_contained", cover.not_contained.len() as f64);
    s.metric("input_covered_area_frac", cover.input_covered_area_frac);
    s.metric("input_triangles_uncovered", cover.uncovered_inputs.len() as f64);
    s.metric("input_triangles_hidden_by_priority", cover.hidden as f64);
    s.metric("input_triangles_buried_in_own_union", cover.buried as f64);
    for (i, frac) in &cover.not_contained {
        let f = &boundary[*i];
        let eps_scale = within_eps(f.deviation_max);
        if eps_scale {
            within_eps_faces += 1;
        }
        let mut item = VerifyItem::bare(
            if eps_scale { eps_grade } else { exact_fail },
            if eps_scale { graded_code(f.deviation_max) } else { "V13.not_contained" },
            format!(
                "a material-boundary face of area {:.3e} is {:.1}% outside the union of the input's \
                 facets: no input facet coplanar with it covers it (a face across a crease, or off \
                 the surface)",
                f.area,
                frac * 100.0
            ),
        );
        item.point_ids.extend(f.nodes.iter().map(|n| *n as i64));
        item.coordinates.push(f.centroid);
        s.push(item, cap);
    }
    // An input facet counts as weld-scale when every sample of it has a material-boundary face
    // within `CoincidenceEps`: the surface is there, a weld's width away.
    let mesh_faces = coincidence.map(|_| {
        let pts = &view.doc.points;
        TriIndex::build(
            boundary
                .iter()
                .map(|f| [pts[f.nodes[0]], pts[f.nodes[1]], pts[f.nodes[2]]])
                .chain(tagged.iter().map(|n| [pts[n[0]], pts[n[1]], pts[n[2]]]))
                .collect(),
        )
    });
    let mut within_eps_inputs = 0usize;
    for (x, t, frac, centroid) in &cover.uncovered_inputs {
        let eps_scale = match (coincidence, mesh_faces.as_ref()) {
            (Some(e), Some(index)) => surfaces
                .get(*x)
                .and_then(|c| c.tris.get(*t))
                .is_some_and(|tri| {
                    tri_samples(*tri, 6).iter().all(|p| {
                        let pad = Vec3::new(e, e, e);
                        index
                            .within(p.sub(pad), p.add(pad))
                            .iter()
                            .any(|q| point_triangle_dist2(*p, q[0], q[1], q[2]) <= e * e)
                    })
                }),
            _ => false,
        };
        if eps_scale {
            within_eps_inputs += 1;
        }
        let mut item = VerifyItem::bare(
            if eps_scale { eps_grade } else { exact_fail },
            if eps_scale { if tolerance.is_some() { "V13.within_tolerance" } else { "V13.within_eps" } } else { "V13.boundary_missing" },
            format!(
                "input facet {t} of component {} is {:.1}% uncovered by the mesh's boundary: \
                 the surface is there in the input and not in the mesh",
                x + 1,
                frac * 100.0
            ),
        );
        item.coordinates.push(*centroid);
        s.push(item, cap);
    }
    s.metric("within_eps_faces", within_eps_faces as f64);
    s.metric("within_eps_inputs", within_eps_inputs as f64);
    if envelope {
        let delta = field_f64(view.doc, "FidelityDelta").first().copied().unwrap_or(0.0);
        check_envelope(view, &boundary, surfaces, &per_component, delta, &mut s, cap);
        check_effective(view, &boundary, owners, effective, gates.interface_on_surface_frac, &mut s, cap);
    }
    export.extend(boundary.iter().map(|f| FaceFidelity {
        nodes: f.nodes,
        component: f.component,
        deviation_frac: f.deviation_max / f.local_h.max(f64::MIN_POSITIVE),
        offset_frac: f.offset / f.local_h.max(f64::MIN_POSITIVE),
        area: f.area,
        centroid: f.centroid,
    }));
    s
}

// AI-FUNC-SUMMARY: The part of a triangle inside the domain box (Sutherland-Hodgman on its six planes), fanned into triangles; returns Vec<[Vec3; 3]> (empty when nothing is inside, the triangle itself when there is no box); side effects: none.
fn clip_to_box(t: &[Vec3; 3], domain: Option<(Vec3, Vec3)>) -> Vec<[Vec3; 3]> {
    let Some((lo, hi)) = domain else { return vec![*t] };
    let mut poly: Vec<Vec3> = t.to_vec();
    for axis in 0..3 {
        for (bound, keep_below) in [([lo.x, lo.y, lo.z][axis], false), ([hi.x, hi.y, hi.z][axis], true)] {
            if poly.is_empty() {
                return Vec::new();
            }
            let c = |p: &Vec3| [p.x, p.y, p.z][axis];
            let inside = |p: &Vec3| if keep_below { c(p) <= bound } else { c(p) >= bound };
            let mut out = Vec::new();
            for k in 0..poly.len() {
                let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
                if inside(&a) {
                    out.push(a);
                }
                if inside(&a) != inside(&b) {
                    let s = (bound - c(&a)) / (c(&b) - c(&a));
                    out.push(a.add(b.sub(a).scale(s)));
                }
            }
            poly = out;
        }
    }
    if poly.len() < 3 {
        return Vec::new();
    }
    (1..poly.len() - 1).map(|k| [poly[0], poly[k], poly[k + 1]]).collect()
}

// AI-FUNC-SUMMARY:
// Purpose: Numerics §6A, checked independently: the frozen effective surface within the profile's bound of the frozen reference it was simplified from, both ways.
// Inputs: the view, the supplied effective surface (with its reference, when given), the section and the item cap.
// Returns: nothing; pushes metrics and items into `s`.
// Side effects: None beyond `s`.
// Notes: The document names the reference by hash (`ReferenceSurfaceSha256`); not supplied or a
//   different hash FAILs. Supplied and matching, every effective triangle is certified within
//   `FidelityDelta` of the reference and every reference triangle within it of the effective one -
//   the simplifier certified each collapse the same way, but this recomputes the whole surface
//   from the files, so a defect in the simplifier's bookkeeping (its per-face sources) cannot pass.
fn check_reference(view: &MeshView, eff: &EffectiveInput, s: &mut VerifySection, cap: usize) {
    use crate::meshgen::effective_surface::{certify_triangle, Certificate};
    use rayon::prelude::*;
    let named = match view.doc.field_data.iter().find(|a| a.name == "ReferenceSurfaceSha256").map(|a| &a.data) {
        Some(crate::io::vtu::ArrayData::U8(bytes)) => String::from_utf8_lossy(bytes).to_string(),
        _ => return,
    };
    let Some((sha, reference)) = &eff.reference else {
        s.push(VerifyItem::bare(Severity::Fail, "V13.reference_missing", format!("the effective surface was simplified from the reference {named}; pass it as `reference_surface:`")), cap);
        return;
    };
    if *sha != named {
        s.push(VerifyItem::bare(Severity::Fail, "V13.reference_mismatch", format!("the supplied reference hashes to {sha}, the mesh names {named}")), cap);
        return;
    }
    let delta = field_f64(view.doc, "FidelityDelta").first().copied().unwrap_or(0.0);
    let one_way = |from: &[[Vec3; 3]], to: &[[Vec3; 3]]| -> (usize, usize) {
        let index = TriIndex::build(to.to_vec());
        let pad = Vec3::new(delta, delta, delta);
        let answers: Vec<Certificate> = from
            .par_iter()
            .map(|t| {
                let lo = Vec3::new(t[0].x.min(t[1].x).min(t[2].x), t[0].y.min(t[1].y).min(t[2].y), t[0].z.min(t[1].z).min(t[2].z));
                let hi = Vec3::new(t[0].x.max(t[1].x).max(t[2].x), t[0].y.max(t[1].y).max(t[2].y), t[0].z.max(t[1].z).max(t[2].z));
                certify_triangle(*t, &index.within(lo.sub(pad), hi.add(pad)), delta, 1 << 16)
            })
            .collect();
        (answers.iter().filter(|a| **a == Certificate::Reject).count(), answers.iter().filter(|a| **a == Certificate::Unknown).count())
    };
    let (er, eu) = one_way(&eff.tris, reference);
    let (rr, ru) = one_way(reference, &eff.tris);
    s.metric("reference_effective_rejected", er as f64);
    s.metric("reference_effective_unknown", eu as f64);
    s.metric("reference_reference_rejected", rr as f64);
    s.metric("reference_reference_unknown", ru as f64);
    if er + eu + rr + ru > 0 {
        s.push(
            VerifyItem::bare(
                Severity::Fail,
                "V13.reference_bound",
                format!(
                    "the effective surface is not proved within {delta:.3e} of its reference: {er} effective triangle(s) rejected and {eu} undecided, {rr} reference triangle(s) rejected and {ru} undecided"
                ),
            ),
            cap,
        );
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Contracts §5.1: the frozen effective surface a feature-envelope mesh names - is it the one supplied, and is the mesh's material boundary on it?
// Inputs: the view, the material-boundary faces, the supplied effective surface (or None), the section and the item cap.
// Returns: nothing; pushes metrics and items into `s`.
// Side effects: None beyond `s`.
// Notes: The document carries the effective surface's SHA-256 as 64 hex bytes
//   (`EffectiveSurfaceSha256`). Not supplied, or a different hash, FAILs - a missing target is
//   never skipped into a pass. Supplied and matching, every boundary face is certified within the
//   stamped weld quantum (`EffectiveWeld`, invariant M1) of it: the first landing moves no node off
//   `G_eff` (numerics §6A `δ_move = 0`) and S8 cuts facets coplanar within the quantum as one plane
//   (a1: 55 faces bent across such a crease by up to that width while every corner was 7e-9 from
//   it), so a face farther off is evidence S3-S9 meshed something else.
fn check_effective(view: &MeshView, boundary: &[BoundaryFace], owners: &HashMap<[i64; 3], Vec<usize>>, effective: Option<&EffectiveInput>, on_frac: f64, s: &mut VerifySection, cap: usize) {
    use crate::meshgen::effective_surface::{certify_triangle, Certificate};
    use rayon::prelude::*;
    let named: Vec<u8> = match view.doc.field_data.iter().find(|a| a.name == "EffectiveSurfaceSha256").map(|a| &a.data) {
        Some(crate::io::vtu::ArrayData::U8(bytes)) => bytes.clone(),
        _ => return,
    };
    let named = String::from_utf8_lossy(&named).to_string();
    let Some(eff) = effective else {
        s.push(VerifyItem::bare(Severity::Fail, "V13.effective_missing", format!("the mesh was built on the effective surface {named}; pass it as `effective_surface:` to verify against it")), cap);
        return;
    };
    if eff.sha256 != named {
        s.push(VerifyItem::bare(Severity::Fail, "V13.effective_mismatch", format!("the supplied effective surface hashes to {}, the mesh names {named}", eff.sha256)), cap);
        return;
    }
    let index = TriIndex::build(eff.tris.clone());
    // Twice the stamped weld quantum q (invariant M1), derived from how S8 builds its facets:
    // `merge_coplanar_convex` absorbs a triangle into a facet when its new vertex lies within q of
    // the seed triangle's plane, so every facet vertex and every member triangle lie within q of
    // that plane, and a triangle the kernel fans across the facet's vertices lies within 2q of the
    // member triangles it spans. Measured: a1's 19 faces bent past q all came from §7.4-meshed
    // (17) and facet-split-fan (2) cells, every corner within 3e-9 of G_eff. Unstated, 1e-6 of
    // the diagonal.
    let tol = field_f64(view.doc, "EffectiveWeld").first().copied().filter(|w| *w > 0.0).map(|q| 2.0 * q).unwrap_or(1e-6 * view.diag);
    s.metric("effective_tolerance", tol);
    let pts = &view.doc.points;
    // "On" is as wide here as it is for the exact profile's containment test: the larger of 2q and
    // `interface_on_surface_frac` of the face's own longest edge. With 2q alone this check was
    // stricter than exact P3 itself - a7a's mesh, identical to the exact profile's (nothing was
    // simplified), failed 37 faces bent 1e-4 that the exact test accepts.
    let answers: Vec<Certificate> = boundary
        .par_iter()
        .map(|f| {
            let t = [pts[f.nodes[0]], pts[f.nodes[1]], pts[f.nodes[2]]];
            let longest = [t[1].sub(t[0]), t[2].sub(t[1]), t[0].sub(t[2])].iter().map(|d| d.dot(*d).sqrt()).fold(0.0f64, f64::max);
            let tol = tol.max(on_frac * longest);
            let pad = Vec3::new(tol, tol, tol);
            let lo = Vec3::new(t[0].x.min(t[1].x).min(t[2].x), t[0].y.min(t[1].y).min(t[2].y), t[0].z.min(t[1].z).min(t[2].z));
            let hi = Vec3::new(t[0].x.max(t[1].x).max(t[2].x), t[0].y.max(t[1].y).max(t[2].y), t[0].z.max(t[1].z).max(t[2].z));
            // A verification budget, not a per-candidate one: this runs once per face, and a face
            // bent across a coplanar-merged crease to ~90 % of the quantum needs a fine split.
            certify_triangle(t, &index.within(lo.sub(pad), hi.add(pad)), tol, 1 << 20)
        })
        .collect();
    check_reference(view, eff, s, cap);
    let off = answers.iter().filter(|a| **a != Certificate::Accept).count();
    s.metric("effective_faces_on", (answers.len() - off) as f64);
    s.metric("effective_faces_off", off as f64);
    // How far off: the largest corner distance among the faces not on it, against the diagonal.
    let worst = boundary
        .iter()
        .zip(&answers)
        .filter(|(_, a)| **a != Certificate::Accept)
        .flat_map(|(f, _)| f.nodes.iter().map(|n| index.nearest(pts[*n]).map(|(d, _)| d).unwrap_or(f64::INFINITY)).collect::<Vec<_>>())
        .fold(0.0f64, f64::max);
    s.metric("effective_off_corner_max", worst);
    let sag = boundary
        .iter()
        .zip(&answers)
        .filter(|(_, a)| **a != Certificate::Accept)
        .flat_map(|(f, _)| {
            let t = [pts[f.nodes[0]], pts[f.nodes[1]], pts[f.nodes[2]]];
            [t[0].add(t[1]).scale(0.5), t[1].add(t[2]).scale(0.5), t[2].add(t[0]).scale(0.5), t[0].add(t[1]).add(t[2]).scale(1.0 / 3.0)]
                .map(|q| index.nearest(q).map(|(d, _)| d).unwrap_or(f64::INFINITY))
        })
        .fold(0.0f64, f64::max);
    s.metric("effective_off_sag_max", sag);
    // Which S8 path made the faces that are off it (`plc_path` of the tets owning them), so a FAIL
    // names the stage to look at.
    if let Some(path) = cell_i64(view.doc, "plc_path") {
        let mut by_path: BTreeMap<i64, usize> = BTreeMap::new();
        for (f, a) in boundary.iter().zip(&answers) {
            if *a == Certificate::Accept {
                continue;
            }
            let key = face_key(f.nodes[0] as i64, f.nodes[1] as i64, f.nodes[2] as i64);
            let mut paths: Vec<i64> = owners.get(&key).map(|v| v.iter().filter_map(|c| path.get(*c).copied()).collect()).unwrap_or_default();
            paths.sort_unstable();
            paths.dedup();
            for p in paths {
                *by_path.entry(p).or_default() += 1;
            }
        }
        for (p, n) in by_path {
            s.metric(&format!("effective_off_plc_path_{p}"), n as f64);
        }
    }
    for (f, a) in boundary.iter().zip(&answers) {
        if *a != Certificate::Accept {
            let mut item = VerifyItem::bare(Severity::Fail, "V13.effective_off_face", format!("a material-boundary face of component {} is not on the effective surface", f.component + 1));
            item.point_ids.extend(f.nodes.iter().map(|n| *n as i64));
            item.coordinates.push(f.centroid);
            s.push(item, cap);
        }
    }
    if off > 0 {
        s.push(VerifyItem::bare(Severity::Fail, "V13.effective_off", format!("{off} material-boundary face(s) are not on the frozen effective surface the mesh names - S3-S9 meshed something else")), cap);
    }
}

// AI-FUNC-SUMMARY:
// Purpose: Contracts §5.1 / numerics §6A: [V13]'s gate under the feature-envelope profile - the material boundary and the input certified within `delta` of each other, both ways.
// Inputs: the view, the material-boundary faces, the input surfaces and their indices, the stamped bound (model units), the section, the item cap.
// Returns: nothing; pushes metrics and items into `s`.
// Side effects: None beyond `s`.
// Notes: Forward, every boundary face against its own component's input triangles near it;
//   reverse, every input triangle visible whole - every corner and its centroid inside the domain
//   box or on it, not lying in a box plane, and inside no closed body of strictly higher precedence - against the
//   boundary faces of its component near it. The certificate is `effective_surface::certify_triangle`
//   (convex-corner bound, centroid reject, longest-edge split, budget 4,096). Rejected or UNKNOWN
//   faces FAIL: UNKNOWN is never a pass. An input triangle crossing the domain box is clipped to
//   it (a convex part, `clip_to_box`) and its pieces are certified; one partly inside a body of
//   higher precedence, or partly buried in its own component's union (material on both sides by
//   its winding - a self-intersecting strut lattice), has a non-convex visible part this test
//   cannot clip, so it is counted
//   (`envelope_inputs_unchecked`) and keeps the section from passing (WARN) rather than being
//   skipped silently.
fn check_envelope(
    view: &MeshView,
    boundary: &[BoundaryFace],
    surfaces: &[SurfaceComponent],
    per_component: &[TriIndex],
    delta: f64,
    s: &mut VerifySection,
    cap: usize,
) {
    use crate::meshgen::effective_surface::{certify_triangle, Certificate};
    use rayon::prelude::*;
    s.metric("envelope_delta", delta);
    if !(delta > 0.0) {
        s.push(VerifyItem::bare(Severity::Fail, "V13.envelope_unstated", "the document claims the feature-envelope profile without a positive `FidelityDelta`".to_string()), cap);
        return;
    }
    let pts = &view.doc.points;
    let tri_of = |n: [usize; 3]| [pts[n[0]], pts[n[1]], pts[n[2]]];
    let pad = Vec3::new(delta, delta, delta);
    let bounds = |t: &[Vec3; 3]| {
        let lo = Vec3::new(t[0].x.min(t[1].x).min(t[2].x), t[0].y.min(t[1].y).min(t[2].y), t[0].z.min(t[1].z).min(t[2].z));
        let hi = Vec3::new(t[0].x.max(t[1].x).max(t[2].x), t[0].y.max(t[1].y).max(t[2].y), t[0].z.max(t[1].z).max(t[2].z));
        (lo.sub(pad), hi.add(pad))
    };
    let forward: Vec<Certificate> = boundary
        .par_iter()
        .map(|f| {
            let t = tri_of(f.nodes);
            let (lo, hi) = bounds(&t);
            let targets = per_component.get(f.component).map(|idx| idx.within(lo, hi)).unwrap_or_default();
            certify_triangle(t, &targets, delta, 4096)
        })
        .collect();
    let mut by_component: Vec<Vec<[Vec3; 3]>> = vec![Vec::new(); surfaces.len()];
    for f in boundary {
        if let Some(list) = by_component.get_mut(f.component) {
            list.push(tri_of(f.nodes));
        }
    }
    // The tagged interface faces cover the input too, as they do for the exact containment test: a
    // face where two equal bodies coincide (a16) or a sheet lies inside a body (a14b) is declared,
    // not a material step, and is still the input's surface in the mesh. A tagged face counts for
    // every component, since the reverse test only asks that the input is near some mesh face.
    let tagged: Vec<[Vec3; 3]> = view
        .faces
        .iter()
        .map(|&c| {
            let n = view.doc.cell(c);
            [pts[n[0] as usize], pts[n[1] as usize], pts[n[2] as usize]]
        })
        .collect();
    for list in by_component.iter_mut() {
        list.extend(tagged.iter().copied());
    }
    let boundary_index: Vec<TriIndex> = by_component.into_iter().map(TriIndex::build).collect();
    let domain = view.domain;
    let tol = 1e-9 * view.diag;
    let inside_box = |p: &Vec3| match domain {
        // On the box counts as inside: a wall meeting the box's floor is visible down to it.
        Some((lo, hi)) => p.x >= lo.x - tol && p.x <= hi.x + tol && p.y >= lo.y - tol && p.y <= hi.y + tol && p.z >= lo.z - tol && p.z <= hi.z + tol,
        None => true,
    };
    let on_box_plane = |t: &[Vec3; 3]| match domain {
        Some((lo, hi)) => (0..3).any(|k| {
            let c = |p: &Vec3| [p.x, p.y, p.z][k];
            let (l, h) = ([lo.x, lo.y, lo.z][k], [hi.x, hi.y, hi.z][k]);
            t.iter().all(|p| (c(p) - l).abs() <= tol) || t.iter().all(|p| (c(p) - h).abs() <= tol)
        }),
        None => false,
    };
    let inputs: Vec<(usize, [Vec3; 3])> =
        surfaces.iter().enumerate().flat_map(|(x, c)| c.tris.iter().map(move |t| (x, *t))).collect();
    // 0 certified, 1 rejected, 2 unknown, 3 partly visible (unchecked), 4 not expected at all.
    let reverse: Vec<u8> = inputs
        .par_iter()
        .map(|(x, t)| {
            if on_box_plane(t) {
                return 4;
            }
            let centroid = t[0].add(t[1]).add(t[2]).scale(1.0 / 3.0);
            let samples = [t[0], t[1], t[2], centroid];
            let hidden = |p: &Vec3| {
                surfaces.iter().enumerate().any(|(y, c)| y != *x && c.closed && c.priority < surfaces[*x].priority && per_component[y].contains(*p))
            };
            let visible: Vec<bool> = samples.iter().map(|p| inside_box(p) && !hidden(p)).collect();
            if visible.iter().all(|v| !*v) && samples.iter().all(|p| !hidden(p)) && clip_to_box(t, domain).is_empty() {
                return 4;
            }
            if samples.iter().any(|p| hidden(p)) {
                // Partly inside a body of higher precedence: the visible part is not a convex clip,
                // so it stays counted and keeps the section from passing.
                return if samples.iter().all(|p| hidden(p)) { 4 } else { 3 };
            }
            // Buried in its own component's union (material on both sides by its own winding,
            // samples pulled a millionth toward the centre as the exact test does): no boundary
            // should cover it (a8's struts pass through each other). Wholly buried is not
            // expected; partly buried has a non-convex visible part and stays counted.
            let normal = t[1].sub(t[0]).cross(t[2].sub(t[0]));
            let length = normal.dot(normal).sqrt();
            if length > 0.0 {
                let step = normal.scale(1.0e-6 * view.diag / length);
                let buried: Vec<bool> = samples
                    .iter()
                    .map(|p| {
                        let q = p.add(centroid.sub(*p).scale(1.0e-6));
                        per_component[*x].contains(q.add(step)) && per_component[*x].contains(q.sub(step))
                    })
                    .collect();
                if buried.iter().all(|b| *b) {
                    return 4;
                }
                if buried.iter().any(|b| *b) {
                    return 3;
                }
            }
            // Visible but crossing the domain box: certify the part inside it, which is convex.
            let pieces = if visible.iter().all(|v| *v) { vec![*t] } else { clip_to_box(t, domain) };
            if pieces.is_empty() {
                return 4;
            }
            let mut worst = 0u8;
            for piece in &pieces {
                let (lo, hi) = bounds(piece);
                let targets = boundary_index[*x].within(lo, hi);
                // A verification budget: an input facet far larger than the mesh's faces (a7a's plate,
                // 0.56 across against faces of 0.01) must be split down to their size to be covered.
                let c = match certify_triangle(*piece, &targets, delta, 1 << 20) {
                    Certificate::Accept => 0,
                    Certificate::Reject => 1,
                    Certificate::Unknown => 2,
                };
                worst = if c == 1 || worst == 1 { 1 } else { worst.max(c) };
            }
            worst
        })
        .collect();
    let count = |v: &[Certificate], c: Certificate| v.iter().filter(|x| **x == c).count();
    let (fa, fr, fu) = (count(&forward, Certificate::Accept), count(&forward, Certificate::Reject), count(&forward, Certificate::Unknown));
    let rc = |k: u8| reverse.iter().filter(|x| **x == k).count();
    s.metric("envelope_faces_certified", fa as f64);
    s.metric("envelope_faces_rejected", fr as f64);
    s.metric("envelope_faces_unknown", fu as f64);
    s.metric("envelope_inputs_certified", rc(0) as f64);
    s.metric("envelope_inputs_rejected", rc(1) as f64);
    s.metric("envelope_inputs_unknown", rc(2) as f64);
    s.metric("envelope_inputs_unchecked", rc(3) as f64);
    for (f, c) in boundary.iter().zip(&forward) {
        if *c != Certificate::Accept {
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V13.envelope_face",
                format!("a material-boundary face is {} within {delta:.3e} of component {}'s input", if *c == Certificate::Reject { "proved not" } else { "not provably" }, f.component + 1),
            );
            item.point_ids.extend(f.nodes.iter().map(|n| *n as i64));
            item.coordinates.push(f.centroid);
            s.push(item, cap);
        }
    }
    for ((x, t), c) in inputs.iter().zip(&reverse) {
        if *c == 1 || *c == 2 {
            let mut item = VerifyItem::bare(
                Severity::Fail,
                "V13.envelope_input",
                format!("an input facet of component {} is {} within {delta:.3e} of the mesh's boundary", x + 1, if *c == 1 { "proved not" } else { "not provably" }),
            );
            item.coordinates.push(t[0].add(t[1]).add(t[2]).scale(1.0 / 3.0));
            s.push(item, cap);
        }
    }
    if rc(3) > 0 {
        s.push(
            VerifyItem::bare(
                Severity::Warn,
                "V13.envelope_unchecked",
                format!("{} input facet(s) are only partly visible (clipped by the box or partly inside a body of higher precedence) and were not certified", rc(3)),
            ),
            cap,
        );
    }
}

/// What [V13]'s containment test found (contracts §5, plan M-1.5).
struct Containment {
    /// (boundary face index, uncovered share of its samples).
    not_contained: Vec<(usize, f64)>,
    contained_area_frac: f64,
    /// (component, input triangle index, uncovered share, centroid).
    uncovered_inputs: Vec<(usize, usize, f64, Vec3)>,
    input_covered_area_frac: f64,
    hidden: usize,
    /// Input facets inside their own component's union (both sides material), excluded too.
    buried: usize,
}

/// Barycentric sample points of a triangle: a regular grid of `n` steps per edge, corners and
/// edges included - 28 points at n = 6.
fn tri_samples(t: [Vec3; 3], n: usize) -> Vec<Vec3> {
    let mut out = Vec::with_capacity((n + 1) * (n + 2) / 2);
    for i in 0..=n {
        for j in 0..=(n - i) {
            let k = n - i - j;
            let (a, b, c) = (i as f64 / n as f64, j as f64 / n as f64, k as f64 / n as f64);
            out.push(t[0].scale(a).add(t[1].scale(b)).add(t[2].scale(c)));
        }
    }
    out
}

fn longest_edge(t: [Vec3; 3]) -> f64 {
    (0..3)
        .map(|k| {
            let e = t[(k + 1) % 3].sub(t[k]);
            e.dot(e).sqrt()
        })
        .fold(0.0, f64::max)
}

/// Every corner of `face` within `tol` of `facet`'s plane.
fn coplanar(face: [Vec3; 3], facet: [Vec3; 3], tol: f64) -> bool {
    let Some(n) = tri_normal(facet) else {
        return false;
    };
    face.iter().all(|p| p.sub(facet[0]).dot(n).abs() <= tol)
}

// AI-FUNC-SUMMARY:
// Purpose: P3's containment half and its coverage half (contracts §5, plan M-1.5): is every material-boundary face inside the union of the input's facets, and is every input facet no higher-priority body hides covered by the mesh's boundary?
// Inputs: the view, [V13]'s boundary faces, the tagged face cells (they carry sheets and declared interfaces), the input surfaces and their indexes, and the "on" tolerance as a fraction of a face's longest edge.
// Returns: a Containment.
// Side effects: None.
// Notes: A facet counts for a face only if all three of the face's corners are within the tolerance of the facet's plane, so a face across a crease - even a shallow one on a faceted sphere - is not contained: the plan's position is that carrying the crease makes the face exact. Coverage is sampled (a 28-point barycentric grid per triangle), so an uncovered sliver finer than a sixth of an edge can be missed; the answer is a function of the geometry alone and does not depend on evaluation order. Input facets whose centroid lies outside the domain box are not expected, nor the parts of a facet outside it; parts of facets inside a closed body of strictly higher precedence (lower priority number, R-A4) are not expected either, judged per sample point, and a facet hidden at every sample is counted as hidden.
fn containment(
    view: &MeshView,
    boundary: &[BoundaryFace],
    tagged: &[[usize; 3]],
    surfaces: &[SurfaceComponent],
    per_component: &[TriIndex],
    frac: f64,
) -> Containment {
    use rayon::prelude::*;
    let pts = &view.doc.points;
    let tri_of = |n: [usize; 3]| [pts[n[0]], pts[n[1]], pts[n[2]]];
    let inputs: Vec<(usize, usize, [Vec3; 3])> = surfaces
        .iter()
        .enumerate()
        .flat_map(|(x, c)| c.tris.iter().enumerate().map(move |(i, t)| (x, i, *t)))
        .collect();
    let input_index = TriIndex::build(inputs.iter().map(|(_, _, t)| *t).collect());
    let mesh_faces: Vec<[Vec3; 3]> = boundary
        .iter()
        .map(|f| tri_of(f.nodes))
        .chain(tagged.iter().map(|n| tri_of(*n)))
        .collect();
    let mesh_index = TriIndex::build(mesh_faces.clone());
    let near = |index: &TriIndex, t: [Vec3; 3], pad: f64| -> Vec<usize> {
        let mut lo = t[0];
        let mut hi = t[0];
        for p in &t {
            lo = Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z));
            hi = Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z));
        }
        let pad = Vec3::new(pad, pad, pad);
        let mut ids: Vec<usize> = index
            .cells_in(lo.sub(pad), hi.add(pad))
            .into_iter()
            .flat_map(|k| index.buckets[k].iter().map(|i| *i as usize))
            .collect();
        ids.sort_unstable();
        ids.dedup();
        ids
    };

    // Direction 1: each boundary face inside the input's facets.
    let face_uncovered: Vec<f64> = boundary
        .par_iter()
        .map(|f| {
            let t = tri_of(f.nodes);
            let tol = frac * longest_edge(t);
            let facets: Vec<[Vec3; 3]> = near(&input_index, t, tol)
                .into_iter()
                .map(|i| inputs[i].2)
                .filter(|facet| coplanar(t, *facet, tol))
                .collect();
            let samples = tri_samples(t, 6);
            let missed = samples
                .iter()
                .filter(|p| {
                    !facets
                        .iter()
                        .any(|q| point_triangle_dist2(**p, q[0], q[1], q[2]) <= tol * tol)
                })
                .count();
            missed as f64 / samples.len() as f64
        })
        .collect();
    let total: f64 = boundary.iter().map(|f| f.area).sum();
    let mut contained = 0.0;
    let mut not_contained = Vec::new();
    for (i, u) in face_uncovered.iter().enumerate() {
        if *u == 0.0 {
            contained += boundary[i].area;
        } else {
            not_contained.push((i, *u));
        }
    }

    // Direction 2: each input facet no higher-precedence body hides, covered by the mesh.
    let domain = view.domain;
    // Err(1): hidden by a body of higher precedence; Err(2): buried in its own component's union
    // (a self-intersecting solid's interior faces, which bound no material); Err(0): outside the
    // domain or on its box.
    let diag = domain.map(|(lo, hi)| hi.sub(lo).dot(hi.sub(lo)).sqrt()).unwrap_or(1.0);
    let input_uncovered: Vec<Result<(f64, f64), u8>> = inputs
        .par_iter()
        .map(|(x, _, t)| {
            let centroid = t[0].add(t[1]).add(t[2]).scale(1.0 / 3.0);
            if let Some((lo, hi)) = domain {
                let outside = centroid.x < lo.x
                    || centroid.y < lo.y
                    || centroid.z < lo.z
                    || centroid.x > hi.x
                    || centroid.y > hi.y
                    || centroid.z > hi.z;
                if outside {
                    return Err(0);
                }
                // A facet on a domain plane is the box, not a material boundary to mesh (C10).
                let on_plane = |get: fn(&Vec3) -> f64| {
                    let tol = 1e-9 * hi.sub(lo).dot(hi.sub(lo)).sqrt();
                    t.iter().all(|p| (get(p) - get(&lo)).abs() <= tol)
                        || t.iter().all(|p| (get(p) - get(&hi)).abs() <= tol)
                };
                if on_plane(|v| v.x) || on_plane(|v| v.y) || on_plane(|v| v.z) {
                    return Err(0);
                }
            }
            // Hidden by a closed body of higher precedence (R-A4), judged per sample like the
            // burial below: a facet straddling that body's surface is expected only where it is
            // outside it (a3r's sphere facets crossing the cube's faces read 4-50 % "missing" when
            // this was decided at the centroid).
            let hidden_at = |p: Vec3| {
                surfaces.iter().enumerate().any(|(y, c)| {
                    y != *x && c.closed && c.priority < surfaces[*x].priority && per_component[y].contains(p)
                })
            };
            // Likewise the domain box: a facet straddling a box plane is clipped there, and only its
            // part inside the box is expected (a12's sphere crosses z = 0.6 and its facets there
            // read up to a third "missing" when the box was judged at the centroid).
            let inside_box = |p: &Vec3| match domain {
                Some((lo, hi)) => {
                    let tol = 1e-9 * hi.sub(lo).dot(hi.sub(lo)).sqrt();
                    p.x >= lo.x - tol
                        && p.y >= lo.y - tol
                        && p.z >= lo.z - tol
                        && p.x <= hi.x + tol
                        && p.y <= hi.y + tol
                        && p.z <= hi.z + tol
                }
                None => true,
            };
            // **A sample is taken a millionth of the facet's size inside it** (plan M-2.5). The
            // lattice includes the facet's own edges and corners, and there an adjacent body's face
            // can run through the point in the plane of the step below: the winding number of a
            // point in a triangle's plane is a sign-of-zero coin toss (a8: 59 of 65 "uncovered"
            // samples read no material on either side for exactly that reason).
            let centroid_t = t[0].add(t[1]).add(t[2]).scale(1.0 / 3.0);
            let all_samples: Vec<Vec3> = tri_samples(*t, 6)
                .into_iter()
                .map(|p| p.add(centroid_t.sub(p).scale(1.0e-6)))
                .filter(inside_box)
                .collect();
            if all_samples.is_empty() {
                return Err(0);
            }
            let unhidden: Vec<Vec3> = all_samples.iter().copied().filter(|p| !hidden_at(*p)).collect();
            if unhidden.is_empty() {
                return Err(1);
            }
            // Material on both sides, by the component's own winding number, means the point is
            // inside its own union and no mesh boundary should cover it (A-8's struts pass through
            // each other, so most of their facets are partly buried). Judged per sample, so a
            // facet counts only its visible part; a facet buried everywhere is reported as such.
            let normal = t[1].sub(t[0]).cross(t[2].sub(t[0]));
            let length = normal.dot(normal).sqrt();
            let step = if length > 0.0 { normal.scale(1.0e-6 * diag / length) } else { Vec3::new(0.0, 0.0, 0.0) };
            let samples: Vec<Vec3> = unhidden
                .into_iter()
                .filter(|p| {
                    length <= 0.0
                        || !(per_component[*x].contains(p.add(step)) && per_component[*x].contains(p.sub(step)))
                })
                .collect();
            if samples.is_empty() {
                return Err(2);
            }
            let visible = samples.len() as f64 / 28.0;
            let candidates: Vec<[Vec3; 3]> = near(&mesh_index, *t, frac * longest_edge(*t))
                .into_iter()
                .map(|i| mesh_faces[i])
                .filter(|f| coplanar(*f, *t, frac * longest_edge(*f)))
                .collect();
            let missed = samples
                .iter()
                .filter(|p| {
                    !candidates.iter().any(|f| {
                        let tol = frac * longest_edge(*f);
                        point_triangle_dist2(**p, f[0], f[1], f[2]) <= tol * tol
                    })
                })
                .count();
            // Print-only: every sample no mesh boundary face covers, with the material the
            // component's own winding number puts on either side of it (`RUSTMSPT_V13_DIAG`).
            if missed > 0 && std::env::var_os("RUSTMSPT_V13_DIAG").is_some() {
                for p in &samples {
                    let hit = candidates.iter().any(|f| {
                        let tol = frac * longest_edge(*f);
                        point_triangle_dist2(*p, f[0], f[1], f[2]) <= tol * tol
                    });
                    if !hit {
                        eprintln!(
                            "[V13-MISS] component {x} at {:.17e} {:.17e} {:.17e} material +n {} -n {} coplanar candidates {}",
                            p.x,
                            p.y,
                            p.z,
                            per_component[*x].contains(p.add(step)),
                            per_component[*x].contains(p.sub(step)),
                            candidates.len()
                        );
                    }
                }
            }
            Ok((missed as f64 / samples.len() as f64, visible))
        })
        .collect();
    let mut hidden = 0;
    let mut buried = 0;
    let mut active_area = 0.0;
    let mut covered_area = 0.0;
    let mut uncovered_inputs = Vec::new();
    for ((x, i, t), u) in inputs.iter().zip(input_uncovered.iter()) {
        let (u, visible) = match u {
            Ok((u, visible)) => (u, *visible),
            Err(why) => {
                hidden += usize::from(*why == 1);
                buried += usize::from(*why == 2);
                continue;
            }
        };
        let a = visible * t[1].sub(t[0]).cross(t[2].sub(t[0])).dot(t[1].sub(t[0]).cross(t[2].sub(t[0]))).sqrt() / 2.0;
        active_area += a;
        covered_area += a * (1.0 - u);
        if *u > 0.0 {
            uncovered_inputs.push((*x, *i, *u, t[0].add(t[1]).add(t[2]).scale(1.0 / 3.0)));
        }
    }
    Containment {
        not_contained,
        contained_area_frac: if total > 0.0 { contained / total } else { 1.0 },
        uncovered_inputs,
        input_covered_area_frac: if active_area > 0.0 { covered_area / active_area } else { 1.0 },
        hidden,
        buried,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::vtu::{ArrayData, DataArray};

    /// Decision D-7: a 5° wedge tet whose low edge is a declared curve between two interface
    /// faces is input-forced; the same tet without the curve, or with one face untagged, is not.
    #[test]
    fn a_wedge_the_input_forces_is_reported_not_gated() {
        let t = 5.0f64.to_radians();
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, t.cos(), t.sin()),
        ];
        let build = |curve: bool, both_faces: bool| {
            let mut connectivity = vec![0, 1, 2, 3, 0, 1, 2];
            let mut offsets = vec![4, 7];
            let mut types = vec![VTK_TETRA, 5];
            if both_faces {
                connectivity.extend([0, 1, 3]);
                offsets.push(10);
                types.push(5);
            }
            if curve {
                connectivity.extend([0, 1]);
                offsets.push(*offsets.last().unwrap() + 2);
                types.push(4);
            }
            VtuDoc { points: points.clone(), connectivity, offsets, types, ..Default::default() }
        };
        let forced = |doc: &VtuDoc| {
            let view = MeshView {
                doc,
                tets: vec![0],
                faces: (1..doc.types.len()).filter(|c| doc.types[*c] == 5).collect(),
                curves: (1..doc.types.len()).filter(|c| doc.types[*c] == 4).collect(),
                diag: 1.0,
                domain: None,
            };
            input_forced_tets(&view, &[0], 10.0)
        };
        let yes = forced(&build(true, true));
        assert_eq!(yes.len(), 1);
        assert!((yes[0].1 - 5.0).abs() < 1e-9, "forcing angle {}", yes[0].1);
        assert!(forced(&build(false, true)).is_empty(), "no declared curve, not forced");
        assert!(forced(&build(true, false)).is_empty(), "one face not an interface, not forced");
    }

    fn item(severity: Severity, code: &str, point: i64) -> VerifyItem {
        let mut i = VerifyItem::bare(severity, code, format!("{code} at {point}"));
        i.point_ids.push(point);
        i
    }

    /// MG-01's second shape: a section whose INFO items fill the cap before a FAIL arrives.
    /// The status, the count and the stored list must all carry the FAIL - retention is by
    /// severity first, so the cap never hides the finding that decides the exit status.
    #[test]
    fn an_info_filled_cap_does_not_hide_a_later_fail() {
        let mut s = VerifySection::new("VX", "test");
        for p in 0..5 {
            s.push(item(Severity::Info, "VX.note", p), 5);
        }
        s.push(item(Severity::Fail, "VX.defect", 99), 5);
        s.finish();
        assert_eq!(s.status, CheckStatus::Fail);
        assert_eq!((s.fail_count, s.warn_count, s.info_count), (1, 0, 5));
        assert_eq!(s.items.len(), 5);
        assert!(s.items_truncated);
        assert!(s.items.iter().any(|i| i.code == "VX.defect"));
        assert!(s.fired.contains("VX.defect"));
    }

    /// Contracts §4.1 / numerics D-17: which items survive the cap, and their order, is a
    /// function of the findings alone - never of the order they were pushed in. At `891badc`
    /// `[V6]` pushed in HashMap order and truncated, so two runs listed different items.
    #[test]
    fn stored_items_do_not_depend_on_push_order_when_the_cap_is_exceeded() {
        let findings: Vec<VerifyItem> = (0..40)
            .map(|p| item(if p % 7 == 0 { Severity::Fail } else { Severity::Warn }, "VX.defect", (p * 13) % 40))
            .collect();
        let stored = |order: &mut dyn Iterator<Item = &VerifyItem>| {
            let mut s = VerifySection::new("VX", "test");
            for f in order {
                s.push(f.clone(), 10);
            }
            s.finish();
            s.items
                .iter()
                .map(|i| (i.severity, i.point_ids[0]))
                .collect::<Vec<_>>()
        };
        let forward = stored(&mut findings.iter());
        let backward = stored(&mut findings.iter().rev());
        assert_eq!(forward, backward);
        assert_eq!(forward.len(), 10);
        assert_eq!(forward.iter().filter(|(s, _)| *s == Severity::Fail).count(), 6);
    }

    // ---------------------------------------------------------------- [V13] fixtures
    //
    // P-1.1's acceptance is a discrimination, not a number: the check must report the
    // displacement of a boundary that is *smooth but in the wrong place*, and must not
    // report one for a boundary that is *rough but centred on the right place*. Both
    // fixtures below are the same 24-node block with the same amount of error - only the
    // region labels differ - so nothing but that discrimination can explain a difference
    // in the verdict.
    //
    // The block: x in {0.4, 0.6, 0.8}, y in {0.4, 0.6}, z in {0, 0.10, 0.14, 0.30}, six
    // hexes each Kuhn-split into six tets (a split that is conforming on a structured grid,
    // so every shared quad is triangulated identically from both sides). The domain box is
    // the block itself, so every outer face is excused and the only material boundary is
    // the one the labels create. The input surface is the closed slab z in [0, 0.12], so
    // the true interface is the plane z = 0.12.

    const XS: [f64; 3] = [0.4, 0.6, 0.8];
    const YS: [f64; 2] = [0.4, 0.6];
    const ZS: [f64; 4] = [0.0, 0.10, 0.14, 0.30];

    // Kuhn's six tets of a unit hex, as (x, y, z) corner offsets: every monotone path from
    // v000 to v111. All six share the main diagonal, which is what makes the face diagonals
    // agree between neighbouring hexes.
    const KUHN: [[usize; 4]; 6] = [
        [0b000, 0b100, 0b110, 0b111],
        [0b000, 0b100, 0b101, 0b111],
        [0b000, 0b010, 0b110, 0b111],
        [0b000, 0b010, 0b011, 0b111],
        [0b000, 0b001, 0b101, 0b111],
        [0b000, 0b001, 0b011, 0b111],
    ];

    /// Build the block. `material(column, layer)` says whether that hex is inside component 1.
    fn fidelity_block(material: impl Fn(usize, usize) -> bool) -> VtuDoc {
        let node = |i: usize, j: usize, k: usize| ((k * YS.len() + j) * XS.len() + i) as i64;
        let mut points = Vec::new();
        for z in ZS {
            for y in YS {
                for x in XS {
                    points.push(Vec3::new(x, y, z));
                }
            }
        }
        let mut connectivity = Vec::new();
        let mut offsets = Vec::new();
        let mut types = Vec::new();
        let mut region_key: Vec<i32> = Vec::new();
        for layer in 0..ZS.len() - 1 {
            for column in 0..XS.len() - 1 {
                let corner = |bits: usize| {
                    node(
                        column + (bits >> 2 & 1),
                        bits >> 1 & 1,
                        layer + (bits & 1),
                    )
                };
                for tet in KUHN {
                    for bits in tet {
                        connectivity.push(corner(bits));
                    }
                    offsets.push(connectivity.len() as i64);
                    types.push(VTK_TETRA);
                    region_key.push(if material(column, layer) { 1 } else { 0 });
                }
            }
        }
        VtuDoc {
            points,
            connectivity,
            offsets,
            types,
            cell_data: vec![DataArray::scalar("region_key", ArrayData::I32(region_key))],
            field_data: vec![
                // key 0 is the background sentinel {0}; key 1 is {1}, inside component 1.
                DataArray::scalar("RegionSetOffsets", ArrayData::I64(vec![1, 2])),
                DataArray::scalar("RegionSetComponents", ArrayData::I64(vec![0, 1])),
                DataArray::scalar("DomainMin", ArrayData::F64(vec![0.4, 0.4, 0.0])),
                DataArray::scalar("DomainMax", ArrayData::F64(vec![0.8, 0.6, 0.30])),
            ],
            ..Default::default()
        }
    }

    /// The closed slab `[0,1] x [0,1] x [0, top]`, wound outward.
    fn slab(top: f64) -> SurfaceComponent {
        let c = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
        let quad = |a: Vec3, b: Vec3, d: Vec3, e: Vec3| vec![[a, b, d], [a, d, e]];
        let mut tris = Vec::new();
        // bottom (-z), top (+z), then the four sides.
        tris.extend(quad(c(0.0, 0.0, 0.0), c(0.0, 1.0, 0.0), c(1.0, 1.0, 0.0), c(1.0, 0.0, 0.0)));
        tris.extend(quad(c(0.0, 0.0, top), c(1.0, 0.0, top), c(1.0, 1.0, top), c(0.0, 1.0, top)));
        tris.extend(quad(c(0.0, 0.0, 0.0), c(1.0, 0.0, 0.0), c(1.0, 0.0, top), c(0.0, 0.0, top)));
        tris.extend(quad(c(1.0, 0.0, 0.0), c(1.0, 1.0, 0.0), c(1.0, 1.0, top), c(1.0, 0.0, top)));
        tris.extend(quad(c(1.0, 1.0, 0.0), c(0.0, 1.0, 0.0), c(0.0, 1.0, top), c(1.0, 1.0, top)));
        tris.extend(quad(c(0.0, 1.0, 0.0), c(0.0, 0.0, 0.0), c(0.0, 0.0, top), c(0.0, 1.0, top)));
        SurfaceComponent { priority: 0, closed: true, tris }
    }

    fn fidelity(doc: &VtuDoc) -> VerifySection {
        let options = VerifyOptions {
            expected_stage: None,
            delivered: false, inp: None,
            surfaces: vec![slab(0.12)],
        };
        verify_with_options(doc, &VerifyGates::default(), options)
            .section("V13")
            .cloned()
            .expect("the catalog must always carry [V13]")
    }

    fn metric(s: &VerifySection, name: &str) -> f64 {
        s.metrics
            .iter()
            .find(|(k, _)| k == name)
            .unwrap_or_else(|| panic!("[V13] must report `{name}`; it reported {:?}", s.metrics))
            .1
    }

    /// The half of P-1.1's acceptance that says the check must **report** a displacement:
    /// a boundary that is a perfect plane 0.02 inside the body, with no roughness at all.
    #[test]
    fn v13_reports_a_smooth_boundary_that_is_in_the_wrong_place() {
        // Material fills the bottom layer of both columns: the boundary is the flat plane
        // z = 0.10 while the input surface is at z = 0.12.
        let doc = fidelity_block(|_, layer| layer == 0);
        let s = fidelity(&doc);

        assert!(
            (metric(&s, "material_boundary_area") - 0.08).abs() < 1.0e-12,
            "the boundary is the 0.4 x 0.2 plane at z = 0.10"
        );
        assert!(
            (metric(&s, "deviation_mean") - 0.02).abs() < 1.0e-12,
            "every sample is exactly 0.02 from the surface, so the mean is 0.02, got {}",
            metric(&s, "deviation_mean")
        );
        // The finding: signed, and negative because the material stops short of its surface.
        assert!(
            (metric(&s, "offset_mean") + 0.02).abs() < 1.0e-12,
            "a boundary displaced into the body must report -0.02, got {}",
            metric(&s, "offset_mean")
        );
        assert!(
            (metric(&s, "displacement_share") - 1.0).abs() < 1.0e-9,
            "with no roughness at all, the whole deviation is displacement"
        );
        assert_eq!(metric(&s, "on_surface_area_frac"), 0.0);
        let codes: Vec<&str> = s.items.iter().map(|i| i.code.as_str()).collect();
        assert!(codes.contains(&"V13.displaced"), "fired {codes:?}");
        assert!(codes.contains(&"V13.off_surface"), "fired {codes:?}");
    }

    /// The other half, and the one the record says matters: a boundary with the *same* error
    /// magnitude that straddles the surface instead of sitting off it must **not** be
    /// reported as displaced. A metric that cannot tell these apart scores a change that
    /// trades roughness for displacement as an improvement - which is what happened.
    #[test]
    fn v13_does_not_report_a_rough_boundary_that_is_centred() {
        // Column 0 stops at z = 0.10, column 1 runs on to z = 0.14: the boundary straddles
        // the true surface at 0.12, half of it short and half of it over, joined by the
        // vertical step between the columns.
        let doc = fidelity_block(|column, layer| layer == 0 || (column == 1 && layer == 1));
        let s = fidelity(&doc);

        // Two horizontal patches of 0.04 plus the 0.2 x 0.04 step between the columns.
        assert!((metric(&s, "material_boundary_area") - 0.088).abs() < 1.0e-12);
        // Exactly the same error magnitude as the displaced fixture: every corner is 0.02
        // from the surface there too.
        let deviation = metric(&s, "deviation_mean");
        assert!(
            (deviation - 0.02).abs() < 1.0e-12,
            "the boundary is exactly as far from the surface as the displaced one, got {deviation}"
        );
        // ...and none of it is displacement: over and short cancel exactly.
        assert!(
            metric(&s, "offset_mean").abs() < 1.0e-12,
            "a boundary centred on the surface must report no offset, got {}",
            metric(&s, "offset_mean")
        );
        assert!(metric(&s, "displacement_share") < 1.0e-9);
        let codes: Vec<&str> = s.items.iter().map(|i| i.code.as_str()).collect();
        assert!(
            !codes.contains(&"V13.displaced"),
            "a centred boundary must not be reported as displaced; fired {codes:?}"
        );
        // It is still a P3 violation, and still says so.
        assert!(codes.contains(&"V13.off_surface"), "fired {codes:?}");
    }

    /// The control: a boundary that lies *on* the surface reports nothing. Without this the
    /// two tests above are satisfied by a check that always fires.
    #[test]
    fn v13_passes_a_boundary_that_lies_on_the_surface() {
        // Same block, but the input surface's top is moved onto the mesh's own boundary
        // plane z = 0.10 - the mesh is then exactly conforming to it.
        let doc = fidelity_block(|_, layer| layer == 0);
        let options = VerifyOptions {
            expected_stage: None,
            delivered: false, inp: None,
            surfaces: vec![slab(0.10)],
        };
        let s = verify_with_options(&doc, &VerifyGates::default(), options)
            .section("V13")
            .cloned()
            .unwrap();
        assert_eq!(s.status, CheckStatus::Pass, "items: {:?}", s.items);
        assert_eq!(metric(&s, "on_surface_area_frac"), 1.0);
        assert!(metric(&s, "deviation_max") < 1.0e-15);
        assert!(s.items.is_empty());
    }

    /// A closed box over the same footprint as the mesh block, `[0.4,0.8] x [0.4,0.6] x
    /// [0, top]`, whose top is **tented**: it passes exactly through the block's grid nodes
    /// and rises by `bump` at each cell centre. A mesh boundary face at `z = top` therefore
    /// has all three corners exactly on the surface and an interior that does not touch it.
    fn tented_box(top: f64, bump: f64) -> SurfaceComponent {
        let c = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
        // Each quad is given in CCW order as seen from outside, then fanned from its first
        // corner - so the whole soup is consistently outward-wound.
        let quad = |a: Vec3, b: Vec3, d: Vec3, e: Vec3| vec![[a, b, d], [a, d, e]];
        let (x0, x1, x2) = (XS[0], XS[1], XS[2]);
        let (y0, y1) = (YS[0], YS[1]);
        let zb = 0.0;
        let mut tris = Vec::new();
        tris.extend(quad(c(x0, y0, zb), c(x0, y1, zb), c(x2, y1, zb), c(x2, y0, zb)));
        tris.extend(quad(c(x0, y0, zb), c(x2, y0, zb), c(x2, y0, top), c(x0, y0, top)));
        tris.extend(quad(c(x0, y1, zb), c(x0, y1, top), c(x2, y1, top), c(x2, y1, zb)));
        tris.extend(quad(c(x0, y0, zb), c(x0, y0, top), c(x0, y1, top), c(x0, y1, zb)));
        tris.extend(quad(c(x2, y0, zb), c(x2, y1, zb), c(x2, y1, top), c(x2, y0, top)));
        for (a, b) in [(x0, x1), (x1, x2)] {
            let apex = c((a + b) * 0.5, (y0 + y1) * 0.5, top + bump);
            let corners = [c(a, y0, top), c(b, y0, top), c(b, y1, top), c(a, y1, top)];
            for k in 0..4 {
                tris.push([apex, corners[k], corners[(k + 1) % 4]]);
            }
        }
        SurfaceComponent { priority: 0, closed: true, tris }
    }

    /// A flat face whose three corners are vertices of the input still does not lie on it when
    /// the input folds between them. The corner test reads this boundary as 100 % anchored and
    /// measures the sag as `chord_*`; P3 as containment (plan M-1.5) fails it, because an STL
    /// is piecewise planar and carrying the crease as an element edge is what makes the face
    /// exact. This is the plan's "chord across an input crease" fixture.
    #[test]
    fn a_chord_across_an_input_crease_is_not_contained() {
        let doc = fidelity_block(|_, layer| layer == 0);
        let options = VerifyOptions {
            expected_stage: None,
            delivered: false, inp: None,
            surfaces: vec![tented_box(0.10, 0.01)],
        };
        let s = verify_with_options(&doc, &VerifyGates::default(), options)
            .section("V13")
            .cloned()
            .unwrap();

        assert_eq!(metric(&s, "on_surface_area_frac"), 1.0);
        assert!(metric(&s, "deviation_max") < 1.0e-15);
        assert!(metric(&s, "chord_mean") > 1.0e-3, "the sag is still reported");
        assert_eq!(s.status, CheckStatus::Fail, "items: {:?}", s.items);
        assert!(s.fired.contains("V13.not_contained"));
        assert!(metric(&s, "contained_area_frac") < 1.0);
    }

    /// Contracts §5.1: the same creased fixture under the feature-envelope profile. Within a bound
    /// above the tent's 0.01 it passes on the two-sided certificate; below it, it fails; and a
    /// document claiming the profile without a bound fails outright. Negative cases first: a
    /// gate that cannot fail measures nothing.
    #[test]
    fn the_envelope_profile_gates_on_the_certificate() {
        let run = |delta: Option<f64>| {
            let mut doc = fidelity_block(|_, layer| layer == 0);
            doc.field_data.push(DataArray::scalar("FidelityProfile", ArrayData::I32(vec![1])));
            if let Some(d) = delta {
                doc.field_data.push(DataArray::scalar("FidelityDelta", ArrayData::F64(vec![d])));
            }
            let options = VerifyOptions { expected_stage: None, delivered: false, inp: None, surfaces: vec![tented_box(0.10, 0.01)] };
            verify_with_options(&doc, &VerifyGates::default(), options).section("V13").cloned().unwrap()
        };
        let tight = run(Some(0.001));
        assert_eq!(tight.status, CheckStatus::Fail, "items: {:?}", tight.items);
        assert!(tight.fired.contains("V13.envelope_face") || tight.fired.contains("V13.envelope_input"));
        assert!(!tight.fired.contains("V13.not_contained"), "the exact rows are reported, not gated");
        let unstated = run(None);
        assert!(unstated.fired.contains("V13.envelope_unstated"));
        assert_eq!(unstated.status, CheckStatus::Fail);
        let loose = run(Some(0.02));
        assert_eq!(loose.status, CheckStatus::Pass, "items: {:?}", loose.items);
        assert_eq!(metric(&loose, "envelope_faces_rejected"), 0.0);
        assert_eq!(metric(&loose, "envelope_faces_unknown"), 0.0);
        assert!(metric(&loose, "envelope_faces_certified") > 0.0);
    }

    #[test]
    fn a_triangle_crossing_the_box_is_clipped_to_its_inside_part() {
        let t = [Vec3::new(0.0, 0.0, 0.5), Vec3::new(2.0, 0.0, 0.5), Vec3::new(0.0, 2.0, 0.5)];
        let area = |p: &[[Vec3; 3]]| p.iter().map(|t| { let n = t[1].sub(t[0]).cross(t[2].sub(t[0])); 0.5 * n.dot(n).sqrt() }).sum::<f64>();
        let pieces = clip_to_box(&t, Some((Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0))));
        // The part inside the unit square: the whole unit square below x + y = 2, area 1.
        assert!((area(&pieces) - 1.0).abs() < 1e-12, "{}", area(&pieces));
        assert!(clip_to_box(&t, Some((Vec3::new(5.0, 5.0, 5.0), Vec3::new(6.0, 6.0, 6.0)))).is_empty());
        assert_eq!(clip_to_box(&t, None), vec![t]);
    }

    /// Contracts §5.1: a mesh naming a frozen effective surface is checked against that surface and
    /// no other - missing or hashed differently fails, the right one finds every face on it.
    #[test]
    fn a_named_effective_surface_must_be_supplied_and_match() {
        let surface = slab(0.10);
        let mut doc = fidelity_block(|_, layer| layer == 0);
        doc.field_data.push(DataArray::scalar("FidelityProfile", ArrayData::I32(vec![1])));
        doc.field_data.push(DataArray::scalar("FidelityDelta", ArrayData::F64(vec![0.02])));
        doc.field_data.push(DataArray::scalar("EffectiveSurfaceSha256", ArrayData::U8(b"abc".to_vec())));
        let run = |effective: Option<&EffectiveInput>| {
            let options = VerifyOptions { expected_stage: None, delivered: false, inp: None, surfaces: vec![surface.clone()] };
            verify_with_effective(&doc, &VerifyGates::default(), options, effective).section("V13").cloned().unwrap()
        };
        assert!(run(None).fired.contains("V13.effective_missing"));
        let wrong = EffectiveInput { sha256: "xyz".to_string(), tris: surface.tris.clone(), reference: None };
        assert!(run(Some(&wrong)).fired.contains("V13.effective_mismatch"));
        let right = EffectiveInput { sha256: "abc".to_string(), tris: surface.tris.clone(), reference: None };
        let ok = run(Some(&right));
        assert!(!ok.fired.contains("V13.effective_off"), "items: {:?}", ok.items);
        assert_eq!(metric(&ok, "effective_faces_off"), 0.0);
        assert!(metric(&ok, "effective_faces_on") > 0.0);
        // The reference it was simplified from: named, it must be supplied; supplied, the effective
        // surface must be proved within the bound of it.
        doc.field_data.push(DataArray::scalar("ReferenceSurfaceSha256", ArrayData::U8(b"ref".to_vec())));
        let run = |effective: &EffectiveInput| {
            let options = VerifyOptions { expected_stage: None, delivered: false, inp: None, surfaces: vec![surface.clone()] };
            verify_with_effective(&doc, &VerifyGates::default(), options, Some(effective)).section("V13").cloned().unwrap()
        };
        assert!(run(&right).fired.contains("V13.reference_missing"));
        let same = EffectiveInput { reference: Some(("ref".to_string(), surface.tris.clone())), ..right.clone() };
        assert!(!run(&same).fired.contains("V13.reference_bound"));
        let shifted: Vec<[Vec3; 3]> = surface.tris.iter().map(|t| t.map(|p| p.add(Vec3::new(0.0, 0.0, 0.05)))).collect();
        let far = EffectiveInput { reference: Some(("ref".to_string(), shifted)), ..right.clone() };
        assert!(run(&far).fired.contains("V13.reference_bound"));
    }

    /// MG-02: `good_cube.vtu`'s two interface triangles run through a unit cube with every corner
    /// on its surface. The corner test passed it; containment must not.
    #[test]
    fn mg02_an_interface_through_the_body_is_not_contained() {
        let doc = crate::io::vtu::load_vtu(std::path::Path::new(
            "data/fixtures/vtu/good_cube.vtu",
        ))
        .unwrap();
        let unit = slab(1.0);
        let s = verify_with_options(
            &doc,
            &VerifyGates::default(),
            VerifyOptions { expected_stage: None, delivered: false, inp: None, surfaces: vec![unit] },
        )
        .section("V13")
        .cloned()
        .unwrap();
        assert_eq!(metric(&s, "on_surface_area_frac"), 1.0, "the corner test is fooled");
        assert_eq!(s.status, CheckStatus::Fail);
        assert!(s.fired.contains("V13.not_contained"), "items: {:?}", s.items);
        assert_eq!(metric(&s, "contained_area_frac"), 0.0);
        // every facet of the unit cube lies on the domain box, so none is expected in the mesh
        assert_eq!(metric(&s, "input_triangles_uncovered"), 0.0);
    }

    /// The same plane, triangulated differently from the input, is contained: containment asks
    /// whether the face is inside the facets' union, not whether it is one of them.
    #[test]
    fn a_retriangulated_coplanar_boundary_is_contained() {
        let doc = fidelity_block(|_, layer| layer == 0);
        let s = verify_with_options(
            &doc,
            &VerifyGates::default(),
            VerifyOptions { expected_stage: None, delivered: false, inp: None, surfaces: vec![slab(ZS[1])] },
        )
        .section("V13")
        .cloned()
        .unwrap();
        assert_eq!(metric(&s, "contained_area_frac"), 1.0, "items: {:?}", s.items);
        assert_eq!(metric(&s, "faces_not_contained"), 0.0);
    }

    /// A body in the input with no boundary in the mesh is a FAIL of its own, not an absence of
    /// measurements.
    #[test]
    fn a_missing_body_is_reported_as_missing_boundary() {
        let doc = fidelity_block(|_, layer| layer == 0);
        let c = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
        let quad = |a: Vec3, b: Vec3, d: Vec3, e: Vec3| vec![[a, b, d], [a, d, e]];
        // wholly inside the fixture's domain box ([0.4,0.8] x [0.4,0.6] x [0,0.3]), above the slab
        let (l, h, zl, zh) = (0.45, 0.55, 0.18, 0.26);
        let mut tris = Vec::new();
        tris.extend(quad(c(l, l, zl), c(l, h, zl), c(h, h, zl), c(h, l, zl)));
        tris.extend(quad(c(l, l, zh), c(h, l, zh), c(h, h, zh), c(l, h, zh)));
        tris.extend(quad(c(l, l, zl), c(h, l, zl), c(h, l, zh), c(l, l, zh)));
        tris.extend(quad(c(h, l, zl), c(h, h, zl), c(h, h, zh), c(h, l, zh)));
        tris.extend(quad(c(h, h, zl), c(l, h, zl), c(l, h, zh), c(h, h, zh)));
        tris.extend(quad(c(l, h, zl), c(l, l, zl), c(l, l, zh), c(l, h, zh)));
        let missing = SurfaceComponent { priority: 0, closed: true, tris };
        let s = verify_with_options(
            &doc,
            &VerifyGates::default(),
            VerifyOptions {
                expected_stage: None,
                delivered: false, inp: None,
                surfaces: vec![slab(ZS[1]), missing],
            },
        )
        .section("V13")
        .cloned()
        .unwrap();
        assert!(s.fired.contains("V13.boundary_missing"), "items: {:?}", s.items);
        assert!(metric(&s, "input_triangles_uncovered") >= 12.0);
    }

    /// An open sheet has no volume and so no region change, but it is still input surface the
    /// mesh must carry (as tagged faces); one the mesh drops is missing, not absent by design.
    #[test]
    fn a_missing_open_sheet_is_reported_as_missing_boundary() {
        let doc = fidelity_block(|_, layer| layer == 0);
        let c = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
        let sheet = SurfaceComponent {
            priority: 0,
            closed: false,
            tris: vec![
                [c(0.45, 0.45, 0.2), c(0.75, 0.45, 0.2), c(0.75, 0.55, 0.2)],
                [c(0.45, 0.45, 0.2), c(0.75, 0.55, 0.2), c(0.45, 0.55, 0.2)],
            ],
        };
        let s = verify_with_options(
            &doc,
            &VerifyGates::default(),
            VerifyOptions { expected_stage: None, delivered: false, inp: None, surfaces: vec![slab(ZS[1]), sheet] },
        )
        .section("V13")
        .cloned()
        .unwrap();
        assert!(s.fired.contains("V13.boundary_missing"), "items: {:?}", s.items);
        assert_eq!(metric(&s, "input_triangles_uncovered"), 2.0);
    }

    /// A facet hidden inside a body of higher precedence (R-A4) is a legitimate absence.
    #[test]
    fn a_priority_hidden_facet_is_not_missing() {
        let doc = fidelity_block(|_, layer| layer == 0);
        let c = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
        let quad = |a: Vec3, b: Vec3, d: Vec3, e: Vec3| vec![[a, b, d], [a, d, e]];
        // a small box wholly inside the slab, at a lower precedence than the slab
        let (l, h, t) = (0.45, 0.55, ZS[1] * 0.5);
        let mut tris = Vec::new();
        tris.extend(quad(c(l, l, 0.2 * t), c(l, h, 0.2 * t), c(h, h, 0.2 * t), c(h, l, 0.2 * t)));
        tris.extend(quad(c(l, l, t), c(h, l, t), c(h, h, t), c(l, h, t)));
        tris.extend(quad(c(l, l, 0.2 * t), c(h, l, 0.2 * t), c(h, l, t), c(l, l, t)));
        tris.extend(quad(c(h, l, 0.2 * t), c(h, h, 0.2 * t), c(h, h, t), c(h, l, t)));
        tris.extend(quad(c(h, h, 0.2 * t), c(l, h, 0.2 * t), c(l, h, t), c(h, h, t)));
        tris.extend(quad(c(l, h, 0.2 * t), c(l, l, 0.2 * t), c(l, l, t), c(l, h, t)));
        let hidden = SurfaceComponent { priority: 5, closed: true, tris };
        let s = verify_with_options(
            &doc,
            &VerifyGates::default(),
            VerifyOptions {
                expected_stage: None,
                delivered: false, inp: None,
                surfaces: vec![slab(ZS[1]), hidden],
            },
        )
        .section("V13")
        .cloned()
        .unwrap();
        assert_eq!(metric(&s, "input_triangles_uncovered"), 0.0, "items: {:?}", s.items);
        assert_eq!(metric(&s, "input_triangles_hidden_by_priority"), 12.0);
    }

    /// A lower-precedence facet that straddles a higher-precedence body is hidden only where it is
    /// inside that body: judged per sample, not at the centroid. The box below reaches from the
    /// middle of the slab to above it, so its bottom (2 triangles) is hidden and every side
    /// triangle is expected outside the slab - at the centroid, the four side triangles whose
    /// centroid falls inside the slab were hidden whole.
    #[test]
    fn a_facet_straddling_a_higher_precedence_body_is_hidden_only_inside_it() {
        let doc = fidelity_block(|_, layer| layer == 0);
        let c = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
        let quad = |a: Vec3, b: Vec3, d: Vec3, e: Vec3| vec![[a, b, d], [a, d, e]];
        let (l, h, b, t) = (0.45, 0.55, ZS[1] * 0.5, ZS[1] * 1.5);
        let mut tris = Vec::new();
        tris.extend(quad(c(l, l, b), c(l, h, b), c(h, h, b), c(h, l, b)));
        tris.extend(quad(c(l, l, t), c(h, l, t), c(h, h, t), c(l, h, t)));
        tris.extend(quad(c(l, l, b), c(h, l, b), c(h, l, t), c(l, l, t)));
        tris.extend(quad(c(h, l, b), c(h, h, b), c(h, h, t), c(h, l, t)));
        tris.extend(quad(c(h, h, b), c(l, h, b), c(l, h, t), c(h, h, t)));
        tris.extend(quad(c(l, h, b), c(l, l, b), c(l, l, t), c(l, h, t)));
        let straddling = SurfaceComponent { priority: 5, closed: true, tris };
        let s = verify_with_options(
            &doc,
            &VerifyGates::default(),
            VerifyOptions {
                expected_stage: None,
                delivered: false, inp: None,
                surfaces: vec![slab(ZS[1]), straddling],
            },
        )
        .section("V13")
        .cloned()
        .unwrap();
        assert_eq!(metric(&s, "input_triangles_hidden_by_priority"), 2.0, "items: {:?}", s.items);
    }

    /// [V5] measures the *declared* interface and this measures the material boundary the
    /// volume actually has. On a mesh that declares no interface at all they must disagree,
    /// and that disagreement is the whole reason [V13] exists.
    #[test]
    fn v13_sees_a_boundary_v5_cannot() {
        let doc = fidelity_block(|_, layer| layer == 0);
        let report = verify_with_options(
            &doc,
            &VerifyGates::default(),
            VerifyOptions { expected_stage: None, delivered: false, inp: None, surfaces: vec![slab(0.12)] },
        );
        assert_eq!(
            report.section("V5").unwrap().status,
            CheckStatus::Skipped,
            "with no tagged faces [V5] has nothing to measure - and still the mesh's material \
             boundary is 0.02 off the surface"
        );
        assert_eq!(report.section("V13").unwrap().status, CheckStatus::Fail);
    }

    // The predicate's semantics, stated case by case. It is per component, not per count:
    // that is the whole difference between it and `[V6]`'s region-adjacency rule.
    #[test]
    fn undeclared_components_is_per_component_not_per_count() {
        let tagged = |xs: &[i64]| -> BTreeSet<i64> { xs.iter().copied().collect() };

        // Nothing changes across the face - no boundary, declared or not.
        assert!(undeclared_components(&[1], &[1], None).is_empty());
        assert!(undeclared_components(&[], &[], None).is_empty());

        // A material boundary across a face carrying no tag at all. This is the case
        // `[V6]` passes and the metric exists for.
        assert_eq!(undeclared_components(&[1], &[], None), vec![1]);
        assert_eq!(undeclared_components(&[], &[2], None), vec![2]);

        // Declared for the component that changes - the ordinary, correct interface.
        assert!(undeclared_components(&[1], &[], Some(&tagged(&[1]))).is_empty());

        // Declared, but for the wrong component: still undeclared for the one that changes.
        assert_eq!(undeclared_components(&[1], &[], Some(&tagged(&[2]))), vec![1]);

        // A two-component step declared for only one of them reports just the other, so the
        // count is of components missing a declaration rather than of faces failing a size rule.
        assert_eq!(
            undeclared_components(&[1, 2], &[], Some(&tagged(&[1]))),
            vec![2]
        );
        assert!(undeclared_components(&[1, 2], &[], Some(&tagged(&[1, 2]))).is_empty());

        // Direction does not matter: entering and leaving are the same boundary.
        assert_eq!(
            undeclared_components(&[1, 3], &[3], None),
            undeclared_components(&[3], &[1, 3], None)
        );
    }

    #[test]
    fn face_area_matches_a_known_triangle() {
        let points = vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 3.0, 0.0),
        ];
        assert!((face_area(&points, &[0, 1, 2]) - 3.0).abs() < 1e-12);
        // An out-of-range node id yields 0.0 rather than panicking the verifier.
        assert_eq!(face_area(&points, &[0, 1, 99]), 0.0);
    }
}

/// `[V11]`'s two comparisons (contracts §4): `Strict` for `DeterminismMode` strict, `Topology` for fast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompareMode {
    Strict,
    Topology,
}

// AI-FUNC-SUMMARY:
// Purpose: [V11] Compare mode - two meshes of one run compared as the contract states (plan M-6.3).
// Inputs: the two documents, the mode (None takes it from the second document's `DeterminismMode`), the item cap.
// Returns: a VerifyReport holding the one `V11` section.
// Side effects: None.
// Notes: Strict: connectivity, offsets, types and every array byte-equal, coordinates bit-identical.
//   Topology: connectivity, types and every integer array equal; coordinates within 1e-6 of the
//   bounding-box diagonal; every other float array within 1 % relative. `ConfigHash` is the one
//   array never compared - it names the run's configuration file, including its output path.
pub fn compare_report(a: &VtuDoc, b: &VtuDoc, mode: Option<CompareMode>, cap: usize) -> VerifyReport {
    let mode = mode.unwrap_or(match field_i64(b, "DeterminismMode").first() {
        Some(1) => CompareMode::Topology,
        _ => CompareMode::Strict,
    });
    let mut s = VerifySection::new("V11", "Compare mode");
    s.metric("mode_strict", f64::from(u8::from(mode == CompareMode::Strict)));
    let fail = |s: &mut VerifySection, code: &str, message: String| {
        s.push(VerifyItem::bare(Severity::Fail, code, message), cap);
    };
    if a.connectivity != b.connectivity || a.offsets != b.offsets || a.types != b.types {
        fail(&mut s, "V11.connectivity", format!(
            "cells differ: {} / {} cells, {} / {} connectivity entries",
            a.types.len(), b.types.len(), a.connectivity.len(), b.connectivity.len()
        ));
    }
    let diag = {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in &a.points {
            for (k, v) in [p.x, p.y, p.z].into_iter().enumerate() {
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
        (0..3).map(|k| (hi[k] - lo[k]).max(0.0).powi(2)).sum::<f64>().sqrt()
    };
    let mut moved = 0usize;
    let mut worst = 0.0f64;
    if a.points.len() != b.points.len() {
        fail(&mut s, "V11.points", format!("{} / {} points", a.points.len(), b.points.len()));
    } else {
        for (p, q) in a.points.iter().zip(b.points.iter()) {
            let same = match mode {
                CompareMode::Strict => p.x.to_bits() == q.x.to_bits() && p.y.to_bits() == q.y.to_bits() && p.z.to_bits() == q.z.to_bits(),
                CompareMode::Topology => {
                    let d = p.sub(*q);
                    let d = d.dot(d).sqrt();
                    worst = worst.max(d);
                    d <= 1e-6 * diag
                }
            };
            moved += usize::from(!same);
        }
        if moved > 0 {
            fail(&mut s, "V11.points", format!("{moved} point(s) differ beyond the {mode:?} tolerance"));
        }
    }
    s.metric("points_differing", moved as f64);
    s.metric("max_point_displacement", worst);
    let mut arrays_differing = 0usize;
    let groups: [(&str, &Vec<crate::io::vtu::DataArray>, &Vec<crate::io::vtu::DataArray>); 3] = [
        ("cell", &a.cell_data, &b.cell_data),
        ("point", &a.point_data, &b.point_data),
        ("field", &a.field_data, &b.field_data),
    ];
    for (kind, xs, ys) in groups {
        let names: BTreeSet<&str> = xs.iter().chain(ys.iter()).map(|x| x.name.as_str()).collect();
        for name in names {
            if name == "ConfigHash" {
                continue;
            }
            let (x, y) = (xs.iter().find(|d| d.name == name), ys.iter().find(|d| d.name == name));
            let same = match (x, y) {
                (Some(x), Some(y)) if x.components == y.components && x.data.len() == y.data.len() => {
                    let float = matches!(x.data, ArrayData::F32(_) | ArrayData::F64(_));
                    (0..x.data.len()).all(|i| match (mode, float) {
                        (CompareMode::Topology, true) => {
                            let (u, v) = (x.data.get_f64(i), y.data.get_f64(i));
                            u == v || (u - v).abs() <= 0.01 * u.abs().max(v.abs())
                        }
                        (_, true) => x.data.get_f64(i).to_bits() == y.data.get_f64(i).to_bits(),
                        _ => x.data.get_i64(i) == y.data.get_i64(i),
                    })
                }
                _ => false,
            };
            if !same {
                arrays_differing += 1;
                fail(&mut s, "V11.array", format!("{kind} array `{name}` differs"));
            }
        }
    }
    s.metric("arrays_differing", arrays_differing as f64);
    s.finish();
    let (fail_n, warn_n, info_n) = (s.fail_count, s.warn_count, s.info_count);
    VerifyReport {
        input: String::new(),
        schema_version: field_i64(b, "SchemaVersion").first().copied(),
        stage_index: field_i64(b, "StageIndex").first().copied(),
        config_hash: field_i64(b, "ConfigHash").first().map(|&v| v as u64),
        determinism_mode: field_i64(b, "DeterminismMode").first().copied(),
        generator_version: None,
        sections: vec![s],
        fail: fail_n,
        warn: warn_n,
        info: info_n,
        checks_run: 1,
        checks_skipped: 0,
        warn_is_fatal: false,
        fidelity: Vec::new(),
    }
}
