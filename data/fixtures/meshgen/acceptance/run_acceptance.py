#!/usr/bin/env python3
"""Run the nine acceptance cases end to end and print the goal's metric tables.

Why this exists: the cases' configs lived only in shell history. Every session that
measured them rebuilt the configs by hand, so a number quoted in one session could not
be reproduced in the next - and twice a conclusion was argued from a measurement that
no longer existed anywhere. The configs are the experiment; they belong in the repo.

Three tables, one per goal property that has a number (PLAN Part I §1):

  P3  exact surfaces  - [V13], the material boundary measured against the input surface.
                        `on%` is the share of boundary area that lies *on* it; P3 is met
                        only at 100. `disp` separates a boundary that is displaced from
                        one that is merely rough - see [V13]'s note.
  P2  minimum elements - [V12]/[V13], the element count and where the elements came from,
                        normalised by input surface area so two meshers on the same STL
                        are comparable.
  P-2.1 the deliverable - is the file we hand over a tets-only mesh whose only feature
                        edges are the domain box? Read off the delivered file alone.
  P1/P4               - the check statuses, unchanged.

Usage:
    python3 data/fixtures/meshgen/acceptance/run_acceptance.py [case ...]
    python3 data/fixtures/meshgen/acceptance/run_acceptance.py --json baseline.json
    python3 data/fixtures/meshgen/acceptance/run_acceptance.py --path gated --focus a3 a8

`--path gated` names the output directory. Since plan M-3.2 there is one S8 path (the local PLC
pass that `RUSTMSPT_PLC_PASS=1` used to gate); the name is kept so earlier work directories still
read the same way. Each path writes to `data/output/acceptance/<path>/`, keeping the
mesher's and the verifier's logs per case, so the two paths no longer overwrite each other.
Stage wall times (`RUSTMSPT_TIME_STAGES`) are parsed from the mesher log into a timing table.
`--focus` renders the input-versus-output comparison (render_focus.py, plan R9) after each case.
`--curve-cells X` overrides `sizing.curve_cells` (default 1.0 since decision D-14; plan M-4.6's re-measurement).
`--envelope TOL` runs the experimental feature-envelope profile at TOL of the diagonal (contracts §5.1)
and verifies against the frozen `<case>_effective.stl` / `<case>_reference.stl` it writes.
`--diag` sets RUSTMSPT_PLC_DIAG (the S8 census lines; a quarter of S8's time on a8, off by
default since plan LS-7). `--jobs N` (default 3) is how many cases may be verified and rendered at once while the next
case meshes; meshing itself stays serial. `--jobs 1` runs everything strictly in sequence.

With no arguments it runs all nine. `RUSTMSPT_CUT_DIAG` is set for every run so the
`parent_cell` array is present - it is what turns element counts into per-lattice-cell
emission rates, and it lets the undeclared-boundary metric separate a defect *inside*
one escalated cell from a disagreement between two.
"""

import json
import os
import re
import time
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", ".."))
HERE = os.path.dirname(os.path.abspath(__file__))
WORK = os.environ.get("RUSTMSPT_ACCEPTANCE_WORK", os.path.join(ROOT, "data", "output", "acceptance"))
PATH = "gated"
DIAG = False
CURVE_CELLS = 1.0
# `--envelope TOL`: run the experimental feature-envelope profile (contracts §5.1) at TOL of the
# diagonal, and verify with the frozen effective and reference surfaces it writes.
ENVELOPE = None
# `--approx TOL`: run approximate mode (contracts §5.1, owner 2026-11-07: the main path for
# quality) at TOL of the diagonal; [V13] grades deviations within TOL as WARN.
APPROX = None
BIN = os.environ.get("RUSTMSPT_BIN", os.path.join(ROOT, "target", "release", "rustmspt"))

# (case, input STLs, sizing overrides). A-6's h_max_frac 0.04 is not a taste: the limb
# thicknesses are sized against the *converged* h, and 0.04 converges to h = 0.034641,
# which is what puts 0.0060 in the sheet regime and 0.0200 in the band regime. See the
# note in generate_acceptance_cases.py.
# The matrix runs h_max_frac 0.05 / h_min_frac 0.012 (PLAN_mesh_generation.md §17.4,
# "S0-S8 and mesh-verify at h_max_frac = 0.05, h_min_frac = 0.012"), with two recorded
# per-case exceptions:
#   A-4  h_max_frac 0.0125 - at the matrix-wide 0.05 the cube is 2.7 cells across and
#        reads 25.5 % short; the sweep 0.05 -> 0.025 -> 0.0125 gives 25.50 -> 5.79 ->
#        0.82 %, so this is resolution and the fixture owns its own cap (PLAN §17.4).
#   A-6  h_max_frac 0.04 - the limb thicknesses are sized against the *converged* h and
#        0.04 converges to h = 0.034641, which is what puts 0.0060 in the sheet regime
#        and 0.0200 in the band regime (generate_acceptance_cases.py) - plus the config
#        default floor 0.002, because the matrix floor 0.012 is twice the 0.0060 limb and
#        nothing refines toward it (measured: 701 undeclared faces against 2,216).
#   A-8  h_min_frac 0.006 - the same situation as A-6's floor, measured the same way. Its
#        struts ask the gap criterion for t/gap_cells and the matrix floor 0.012 (h_min =
#        0.020785) clamps every one of those sources, so the sizing field never refines
#        toward the geometry and a strut ends up threading through a cell without touching
#        an edge (PLAN §6.14). Dropping the floor lets the requirement bind: 82.411 % ->
#        92.011 % of material-boundary area on the surface. 0.003 was also measured and is
#        WORSE - 88.794 % and `[V1]`/`[V3]` both FAIL - so this is the floor the geometry
#        needs, not the smallest one available.
CASES = [
    ("a1", ["a1_sphere.stl"], {}),
    ("a2", ["a2_cube.stl"], {}),
    ("a3", ["a3_cube.stl", "a3_sphere.stl"], {}),
    ("a4", ["a4_cube.stl", "a4_sphere.stl"], {"h_max_frac": 0.0125}),
    ("a6a", ["a6a_cube.stl", "a6a_limb.stl"], {"h_max_frac": 0.04, "h_min_frac": 0.004}),
    ("a6b", ["a6b_cube.stl", "a6b_limb.stl"], {"h_max_frac": 0.04, "h_min_frac": 0.004}),
    ("a7a", ["a7a_lower.stl", "a7a_upper.stl"], {}),
    ("a7b", ["a7b_lower.stl", "a7b_upper.stl"], {}),
    ("a8", ["a8_lattice.stl"], {"h_min_frac": 0.006}),
    # Rotated copies (generate_rotated_cases.py): the same scenes turned 23 degrees about
    # (1, 2, 3), so no face, edge or contact plane lies along a lattice direction. Same
    # sizing as the originals - nothing is scaled.
    ("a6a_r", ["a6a_cube_r.stl", "a6a_limb_r.stl"], {"h_max_frac": 0.04, "h_min_frac": 0.004}),
    ("a6b_r", ["a6b_cube_r.stl", "a6b_limb_r.stl"], {"h_max_frac": 0.04, "h_min_frac": 0.004}),
    ("a7a_r", ["a7a_lower_r.stl", "a7a_upper_r.stl"], {}),
    ("a7b_r", ["a7b_lower_r.stl", "a7b_upper_r.stl"], {}),
    ("a8_r", ["a8_lattice_r.stl"], {"h_min_frac": 0.006}),
    # A compressed metal body (millimetres) and the ten gas cavities inside it, the largest
    # with a 0.35 um waist (p1/README). The cavities take precedence over the body (priority
    # 0 against 1), so a cavity's inside is gas; the domain is the body's box plus 2 %.
    (
        "p1",
        [("p1/body.stl", 1)] + [("p1/pore_%04d.stl" % k, 0) for k in range(1, 11)],
        {
            "domain": ((-0.0014, -0.0047, -0.0087), (0.0714, 0.1302, 0.1304)),
            "h_max_frac": 0.05,
            "h_min_frac": 0.004,
        },
    ),
]

# The P1 campaign (plan M-4.4, B.9) - the cases the suite had never built. Fixtures from
# generate_p1_cases.py; an input is a path, (path, priority) or (path, priority, kind).
# Priorities: a lower number takes the overlap (R-A4).
P1_CASES = [
    # A-3 ranked: the cube outranks the sphere, so the lens is the cube's and no {1, 2} key exists.
    ("a3r", [("a3_cube.stl", 0), ("a3_sphere.stl", 1)], {}),
    # A-4b: the cube outranks the sphere it sits in - {cube} and {sphere}, no shared key.
    ("a4b", [("a4_cube.stl", 0), ("a4_sphere.stl", 1)], {"h_max_frac": 0.0125}),
    # A-5: a sphere inside a cube, equal priority.
    ("a5", ["a5_cube.stl", "a5_sphere.stl"], {}),
    # A-9: a strut lattice interpenetrating a sphere.
    ("a9", ["a9_lattice.stl", "a9_sphere.stl"], {"h_min_frac": 0.006}),
    # A-11: an open sheet crossing the box - two partitions, no volume inside the sheet.
    ("a11", ["a11_sheet.stl"], {}),
    # A-12: A-3 in a non-cubic box - the sphere and cube cross its top face.
    ("a12", ["a3_cube.stl", "a3_sphere.stl"], {"domain": ((0.0, 0.0, 0.0), (1.0, 1.0, 0.6))}),
    # A-13: a defective sphere. `conservative` (the default) refuses the orientation repair by
    # design and names it; `permissive` applies it - both runs are the fixture.
    ("a13", ["a13_sphere_defective.stl"], {}),
    ("a13p", ["a13_sphere_defective.stl"], {"repair": "permissive"}),
    # A-14a/b: two shells in one file.
    ("a14a", ["a14a_two_cubes.stl"], {}),
    ("a14b", ["a14b_cube_and_quad.stl"], {}),
    # A-15: a five-face cube declared solid, and a separate sheet over its missing face.
    ("a15", [("a15_open_cube.stl", None, "solid"), "a15_lid.stl"], {}),
    # A-16: the same cube twice at equal priority - one region {1, 2} over the whole cube (R-A3).
    ("a16", ["a2_cube.stl", "a2_cube.stl"], {}),
]
CASES = CASES + P1_CASES

FEW_DEFECT_RENDERS = {"p1"}

CONFIG = """meshgen:
  inputs:
{inputs}
  domain:
    min: [{dmin}]
    max: [{dmax}]
  sizing:
{resolution}    chord_error_frac: 0.2
    feature_angle_deg: 45.0
    grading: 2.0
    gap_cells: 4.0
    curve_cells: {curve_cells}
  gaps:
    t_layer_factor: 1.0
    t_sheet_factor: 0.2
    confidence_min: 0.9
  envelope:
    eps_frac: 1.0e-4
  repair:
    level: {repair}
  coincidence: merge
  fem_profile: implicit
  thin:
    enabled: true
  determinism: strict
  acceleration:
    mode: auto
  snapshots: key
  output:
    # Every snapshot writes the delivered tets-only volume under the plain name and the
    # mixed-cell contract document beside it as `_contract.vtu` (P-2.1). No setting.
    vtu: {out}
  verify:
    max_ar_warn: 20.0
    min_dihedral_deg: 5.0
{fidelity}"""


def stl_entry(entry):
    """(path, priority) for a CASES input given as a path, (path, priority) or (path, priority, kind)."""
    return entry[:2] if isinstance(entry, tuple) else (entry, None)


def kind_of(entry):
    """The input's declared `kind`, or None for auto."""
    return entry[2] if isinstance(entry, tuple) and len(entry) > 2 else None


def resolution_lines(overrides):
    """The sizing block's resolution: the two fractions, or - when the case carries a
    `ladder` override (`--ladder`, plan LS-0) - a fixed background and a maximum level.
    The two forms are mutually exclusive in the config, so the fractions are dropped."""
    if "ladder" in overrides:
        cells, level = overrides["ladder"]
        background = "auto" if cells == "auto" else f"{{cells: {cells}}}"
        return f"    background: {background}\n    max_level: {level}\n"
    return (
        f"    h_max_frac: {overrides.get('h_max_frac', 0.05)}\n"
        f"    h_min_frac: {overrides.get('h_min_frac', 0.012)}\n"
    )


def ladder_cases(cases, spec):
    """Expand `--ladder CELLS:L0,L1,...` into one case per level, named `<case>_bg<CELLS>L<L>`;
    either part may be `auto` (plan LS-5).
    CELLS counts cells along the longest axis; each level keeps that background and changes only
    the depth below it, so the sweep never moves refinement into a denser background."""
    cells, levels = spec.split(":")
    out = []
    for case, stls, overrides in cases:
        for level in levels.split(","):
            o = {k: v for k, v in overrides.items() if k not in ("h_max_frac", "h_min_frac")}
            o["ladder"] = (cells if cells == "auto" else int(cells), level if level == "auto" else int(level))
            out.append((f"{case}_bg{cells}L{level}", stls, o))
    return out


def write_config(case, stls, overrides):
    lines = []
    for entry in stls:
        stl, priority = stl_entry(entry)
        lines.append("    - stl: {}".format(os.path.join(HERE, stl)))
        if priority is not None:
            lines.append("      priority: {}".format(priority))
        if kind_of(entry) is not None:
            lines.append("      kind: {}".format(kind_of(entry)))
    inputs = "\n".join(lines)
    dmin, dmax = overrides.get("domain", ((0.0, 0.0, 0.0), (1.0, 1.0, 1.0)))
    text = CONFIG.format(
        inputs=inputs,
        dmin=", ".join(repr(float(x)) for x in dmin),
        dmax=", ".join(repr(float(x)) for x in dmax),
        resolution=resolution_lines(overrides),
        curve_cells=CURVE_CELLS,
        repair=overrides.get("repair", "conservative"),
        out=os.path.join(WORK, case + ".vtu"),
        fidelity=(
            "  fidelity: {{ mode: approximate, tolerance_frac: {} }}\n".format(APPROX)
            if APPROX is not None
            else ""
            if ENVELOPE is None
            else "  fidelity: {{ mode: exact, tolerance_frac: {}, strategy: feature_envelope }}\n".format(ENVELOPE)
        ),
    )
    path = os.path.join(WORK, case + ".yaml")
    with open(path, "w") as f:
        f.write(text)
    return path


def metrics_of(report, section):
    for s in report["sections"]:
        if s["id"] == section:
            return dict(s["metrics"]), s["status"]
    return {}, "ABSENT"


def check_delivered(path, env):
    """P-2.1's acceptance, per case: is the file we hand over actually the mesh?

    Three claims, all read off the delivered file itself and none of them from the
    contract document beside it:

      tets_only   nothing in the file but VTK_TETRA (10), so no filter is needed to see it
      box_only    [V3] fires nothing - every single-owner face is on a domain plane, none
                  is shared by more than two tets, no edge is non-manifold. On a document
                  carrying no tags that IS "the only feature edges are the domain box"
      region      region identity rides on a cell array, not on separate triangle cells

    All three come from `mesh-verify` run on the delivered file, not from parsing it here.
    The first version scanned the XML for the `types` array and reported eight of nine cases
    as "not tets-only" - because it read the first 2 MB and the `types` block sits past that
    on every mesh bigger than a1. The tool already knows: [V12] counts cells and tets, and
    [V6] skips with a named reason when `region_key` is absent.
    """
    out = {"exists": os.path.exists(path), "tets_only": False, "box_only": False,
           "region": False, "cells": 0, "tets": 0, "codes": []}
    if not out["exists"]:
        return out
    js = os.path.splitext(path)[0] + "_delivered.json"
    cfg = os.path.splitext(path)[0] + "_delivered.yaml"
    with open(cfg, "w") as f:
        # `delivered: true` holds the file to the domain box whatever its StageIndex says
        # (contracts §4.4, plan M-1.0/MG-03): without it [V3] would accept a mesh past its box.
        f.write(f"mesh_verify:\n  input: {path}\n  json: {js}\n  delivered: true\n")
    subprocess.run([BIN, "mesh-verify", "--config", cfg], capture_output=True, text=True, env=env)
    if not os.path.exists(js):
        return out
    with open(js) as f:
        report = json.load(f)
    v12, _ = metrics_of(report, "V12")
    out["cells"] = int(v12.get("cells", 0))
    out["tets"] = int(v12.get("tets", 0))
    out["tets_only"] = out["tets"] > 0 and out["cells"] == out["tets"]
    # [V6] needs `region_key`; it reports SKIPPED naming the missing array when it is not
    # there, so a section that ran is proof the identity is carried on the cells.
    _, v6_status = metrics_of(report, "V6")
    out["region"] = v6_status not in ("SKIPPED", "ABSENT")
    codes = [
        i["code"]
        for s in report["sections"]
        if s["id"] in ("V1", "V3")
        for i in s["items"]
        if i["severity"] in ("WARN", "FAIL")
    ]
    out["codes"] = sorted(set(codes))
    out["box_only"] = not out["codes"]
    return out


def status_of(report, section):
    return metrics_of(report, section)[1]


def run(case, stls, overrides):
    config = write_config(case, stls, overrides)
    # Plan M-6.2: `mesh` runs through S11 and writes the EXPORTED mesh at the configured path -
    # `<case>.vtu` the tets-only volume (R4), `<case>_contract.vtu` beside it carrying the tags,
    # `<case>.inp` the Abaqus view of it. The gate is read off those, never off a debug snapshot
    # (PLAN §1.2). The full catalog runs on the contract file - [V5]-[V9] need its tags, [V10] reads
    # the INP against it - with `delivered: true`; the volume gets its own structural pass below.
    delivered = os.path.join(WORK, case + ".vtu")
    contract = os.path.join(WORK, case + "_contract.vtu")
    inp = os.path.join(WORK, case + ".inp")
    # Clear last run's artefacts first. Without this a run that fails validation leaves
    # the previous mesh on disk, the existence check below passes, and the table reports
    # the *old* mesh under the new settings - two different configs silently produced
    # byte-identical rows before this was added.
    for stale in (
        delivered,
        contract,
        inp,
        os.path.join(WORK, case + ".json"),
        os.path.join(WORK, case + "_delivered.json"),
        # Left behind by runs from before P-2.1, when the tets-only file was an optional
        # `_volume` companion. Nothing writes it now, so an old one lying beside the current
        # artefacts is exactly the "reported the previous mesh under the new settings" trap
        # this list already exists to close.
        os.path.join(WORK, case + ".debug", case + "_s08_cut_volume.vtu"),
        os.path.join(WORK, case + ".debug", case + "_s05_lattice_volume.vtu"),
    ):
        if os.path.exists(stale):
            os.remove(stale)
    env = dict(os.environ, RUSTMSPT_CUT_DIAG="1", RUSTMSPT_TIME_STAGES="1")
    # The PLC census is print-only and costs a quarter of S8 on a8 (16.8 s against 12.4 s,
    # meshes byte-identical); `--diag` turns it on when its lines are wanted (plan LS-7).
    if DIAG:
        env["RUSTMSPT_PLC_DIAG"] = "1"
    started = time.monotonic()
    mesh = subprocess.run(
        [BIN, "mesh", "--config", config], capture_output=True, text=True, env=env
    )
    wall = time.monotonic() - started
    with open(os.path.join(WORK, case + ".mesh.log"), "w") as f:
        f.write(mesh.stdout)
        f.write(mesh.stderr)
    stages = stage_times(mesh.stdout + mesh.stderr)
    stages["peak_rss_mb"] = (peak_rss(mesh.stdout + mesh.stderr) or 0) / 1e6
    if mesh.returncode != 0 or not os.path.exists(contract):
        return {"case": case, "error": [(mesh.stderr or mesh.stdout).strip()[-200:]]}
    return lambda: verify_case(case, stls, env, wall, stages, contract, delivered)


def verify_case(case, stls, env, wall, stages, contract, delivered):
    js = os.path.join(WORK, case + ".json")
    vcfg = os.path.join(WORK, case + "_verify.yaml")
    with open(vcfg, "w") as f:
        f.write(
            "mesh_verify:\n  input: {}\n  json: {}\n  inp: {}\n  delivered: true\n  surfaces:\n".format(
                contract, js, os.path.join(WORK, case + ".inp")
            )
        )
        for entry in stls:
            stl, priority = stl_entry(entry)
            if priority is None:
                f.write("    - {}\n".format(os.path.join(HERE, stl)))
            else:
                f.write("    - {{stl: {}, priority: {}}}\n".format(os.path.join(HERE, stl), priority))
        f.write("  verify:\n    max_ar_warn: 20.0\n    min_dihedral_deg: 5.0\n")
        if ENVELOPE is not None:
            f.write("  effective_surface: {}\n".format(os.path.join(WORK, case + "_effective.stl")))
            f.write("  reference_surface: {}\n".format(os.path.join(WORK, case + "_reference.stl")))
    verify = subprocess.run(
        [BIN, "mesh-verify", "--config", vcfg],
        capture_output=True,
        text=True,
        env=env,
    )
    with open(os.path.join(WORK, case + ".verify.log"), "w") as f:
        f.write(verify.stdout)
        f.write(verify.stderr)
    if not os.path.exists(js):
        return {"case": case, "error": [verify.stderr.strip()[-200:]]}
    with open(js) as f:
        report = json.load(f)
    deliverable = check_delivered(delivered, env)
    v5, _ = metrics_of(report, "V5")
    v6, _ = metrics_of(report, "V6")
    v1, _ = metrics_of(report, "V1")
    v12, _ = metrics_of(report, "V12")
    v13, _ = metrics_of(report, "V13")
    errors = [v for k, v in v5.items() if k.endswith("_volume_error")]
    tets = int(v12.get("tets", v1.get("tets", 0)))
    area = v13.get("input_surface_area", 0.0)
    return {
        "case": case,
        "path": PATH,
        "wall_s": wall,
        "stages": stages,
        "tets": tets,
        "V1": status_of(report, "V1"),
        "V3": status_of(report, "V3"),
        "V4": status_of(report, "V4"),
        "V5": status_of(report, "V5"),
        "V6": status_of(report, "V6"),
        "V9": status_of(report, "V9"),
        "V10": status_of(report, "V10"),
        "V13": status_of(report, "V13"),
        "misattr": int(v5.get("misattributed_cells", -1)),
        "adjacency": int(v6.get("region_adjacency_violations", -1)),
        "undecl": int(v6.get("undeclared_boundary_faces", -1)),
        "same_cell": int(v6.get("undeclared_boundary_same_cell", -1)),
        "undecl_area": v6.get("undeclared_boundary_area", 0.0),
        "vol_err": max(errors) if errors else 0.0,
        # --- P3, from [V13] ---
        "on_surface": v13.get("on_surface_area_frac", float("nan")),
        "contained": v13.get("contained_area_frac", float("nan")),
        "covered": v13.get("input_covered_area_frac", float("nan")),
        "dev_mean_h": v13.get("deviation_mean_frac_h", float("nan")),
        "dev_max_h": v13.get("deviation_max_frac_h", float("nan")),
        "offset_h": v13.get("offset_mean_frac_h", float("nan")),
        "disp_share": v13.get("displacement_share", float("nan")),
        "chord_mean_h": v13.get("chord_mean_frac_h", float("nan")),
        # --- P-2.1, read off the DELIVERED file ---
        "delivered_ok": (
            deliverable["exists"]
            and deliverable["tets_only"]
            and deliverable["box_only"]
            and deliverable["region"]
        ),
        "delivered": deliverable,
        "bnd_faces": int(v13.get("material_boundary_faces", -1)),
        # --- P2, from [V12] + [V13] ---
        "input_area": area,
        "tets_per_area": tets / area if area > 0 else float("nan"),
        "cells": int(v12.get("lattice_cells", -1)),
        "tets_per_cell": v12.get("tets_per_lattice_cell", float("nan")),
        "fan_tets": int(v12.get("tets_provenance_junction", -1)),
        "fan_cells": int(v12.get("cells_provenance_junction", -1)),
        "fan_per_cell": v12.get("tets_per_cell_junction", float("nan")),
        "cut_tets": int(v12.get("tets_provenance_cut", -1)),
        "cut_per_cell": v12.get("tets_per_cell_cut", float("nan")),
        "lattice_tets": int(v12.get("tets_provenance_lattice", -1)),
        "lattice_per_cell": v12.get("tets_per_cell_lattice", float("nan")),
    }


def peak_rss(log):
    """The last `[STAGE-RSS]` value (bytes) - the run's peak resident set - or None."""
    values = [int(m.group(1)) for m in re.finditer(r"\[STAGE-RSS\] \S+ ([0-9]+)", log)]
    return max(values) if values else None


def stage_times(log):
    """`[STAGE-TIME] <name> <Duration debug>` lines into {name: seconds}; repeated names add."""
    unit = {"s": 1.0, "ms": 1e-3, "µs": 1e-6, "us": 1e-6, "ns": 1e-9}
    out = {}
    for m in re.finditer(r"\[STAGE-TIME\] (\S+) ([0-9.]+)(s|ms|µs|us|ns)\b", log):
        out[m.group(1)] = out.get(m.group(1), 0.0) + float(m.group(2)) * unit[m.group(3)]
    return out


def table(rows, title, note, columns):
    """Print one goal property's table. `columns` is (header, width, formatter)."""
    print()
    print(title)
    print(note)
    header = " ".join(f"{name:>{width}}" for name, width, _ in columns)
    print(header)
    print("-" * len(header))
    for r in rows:
        if "error" in r:
            print(f"{r['case']:5} ERROR: {r['error']}")
            continue
        print(" ".join(f"{fmt(r):>{width}}" for _, width, fmt in columns))


def num(value, spec, scale=1.0):
    """Format a metric, printing `-` for the sentinel the verifier uses for 'absent'."""
    if value is None or value != value or value < 0:
        return "-"
    value = value * scale
    return format(int(round(value)) if spec == "d" else value, spec)


def main():
    global WORK, PATH
    argv = list(sys.argv[1:])
    if "--path" in argv:
        at = argv.index("--path")
        PATH = argv[at + 1]
        del argv[at : at + 2]
        if PATH != "gated":
            sys.exit(f"--path must be gated (the one S8 path since plan M-3.2), not {PATH}")
    global DIAG, CURVE_CELLS, ENVELOPE, APPROX
    if "--approx" in argv:
        at = argv.index("--approx")
        APPROX = float(argv[at + 1])
        del argv[at : at + 2]
    if "--envelope" in argv:
        at = argv.index("--envelope")
        ENVELOPE = float(argv[at + 1])
        del argv[at : at + 2]
    if "--curve-cells" in argv:
        at = argv.index("--curve-cells")
        CURVE_CELLS = float(argv[at + 1])
        del argv[at : at + 2]
    DIAG = "--diag" in argv
    if DIAG:
        argv.remove("--diag")
    focus = "--focus" in argv
    if focus:
        argv.remove("--focus")
    WORK = os.path.join(WORK, PATH)
    os.makedirs(WORK, exist_ok=True)
    baseline = None
    if "--json" in argv:
        at = argv.index("--json")
        baseline = argv[at + 1]
        del argv[at : at + 2]
    cases = [c for c in CASES if not argv or c[0] in argv]

    # Meshing is serial - the mesher already uses every core - but `mesh-verify` and the focus
    # renders are single-threaded, and waiting for them left seven cores idle for most of a
    # matrix. So each case's verification is handed to a small pool as soon as its mesh is on
    # disk and overlaps the next case's meshing. Rows are collected in case order, so the tables
    # are unchanged; `wall_s` is the mesher's own time and can read a little high under the
    # overlap. `--jobs 1` restores the fully serial run.
    jobs = 3
    if "--jobs" in argv:
        at = argv.index("--jobs")
        jobs = max(1, int(argv[at + 1]))
        del argv[at : at + 2]
        cases = [c for c in CASES if not argv or c[0] in argv]

    if "--ladder" in argv:
        at = argv.index("--ladder")
        spec = argv[at + 1]
        del argv[at : at + 2]
        cases = ladder_cases([c for c in CASES if not argv or c[0] in argv], spec)

    def finish(case, pending):
        r = pending() if callable(pending) else pending
        if focus and "error" not in r:
            # A large mesh renders slowly (p1: ~5 min per panel), so it gets one defect close-up.
            extra = ["--defects", "1"] if case in FEW_DEFECT_RENDERS else []
            subprocess.run(
                ["uv", "run", os.path.join(HERE, "render_focus.py"), WORK, case] + extra,
                capture_output=True, text=True,
            )
        print(f"[{case}] done", file=sys.stderr)
        sys.stderr.flush()
        return r

    from concurrent.futures import ThreadPoolExecutor

    futures = []
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        for case, stls, overrides in cases:
            pending = run(case, stls, overrides)
            futures.append(pool.submit(finish, case, pending))
            if jobs == 1:
                futures[-1].result()
    rows = [f.result() for f in futures]

    table(
        rows,
        "P3 - exact surfaces: the material boundary against the input surface ([V13])",
        "P3 is containment (plan M-1.5): cont% is the share of boundary area inside the union of "
        "the input's facets, cover% the share of input facet area (not hidden by priority, not on "
        "the domain box) the boundary covers; P3 is met only when both read 100.000. The rest is "
        "read at the face CORNERS: on% is the share anchored to the surface - necessary, not "
        "sufficient. dev/h, off/h: area-weighted mean "
        "|distance| and SIGNED distance, per local edge. disp: |offset|/deviation - 0 rough "
        "about the right place, 1 a sheet in the wrong one. chord/h is the sag of an "
        "anchored flat facet across curvature - it falls as h^2, it is P2's business, and "
        "it is NOT a P3 violation.",
        [
            ("case", 5, lambda r: r["case"]),
            ("V13", 6, lambda r: r["V13"]),
            ("faces", 9, lambda r: num(r["bnd_faces"], "d")),
            ("cont%", 9, lambda r: num(r["contained"], ".3f", 100.0)),
            ("cover%", 9, lambda r: num(r["covered"], ".3f", 100.0)),
            ("on%", 9, lambda r: num(r["on_surface"], ".3f", 100.0)),
            ("dev/h%", 8, lambda r: num(r["dev_mean_h"], ".2f", 100.0)),
            ("max/h%", 8, lambda r: num(r["dev_max_h"], ".1f", 100.0)),
            ("off/h%", 8, lambda r: format(r["offset_h"] * 100.0, "+.2f")),
            # The share is |offset|/deviation, so on a mesh that is entirely on the surface
            # it is 0/0 and reads 1.000 from float noise. Blank it there: with nothing off
            # the surface there is no error to attribute.
            (
                "disp",
                6,
                lambda r: "-" if r["on_surface"] >= 1.0 else num(r["disp_share"], ".3f"),
            ),
            ("chord/h%", 9, lambda r: num(r["chord_mean_h"], ".2f", 100.0)),
        ],
    )

    table(
        rows,
        "P2 - minimum elements: the count, normalised and attributed ([V12] + [V13])",
        "tets/A: elements per unit INPUT surface area - the denominator both meshers see "
        "identically. cells: S5 lattice cells, which are TETS, so an untouched one emits "
        "exactly 1 and every t/cell below reads as what that path costs over leaving the "
        "cell alone. 'fan' is the escalated cells the conforming centroid fan owns.",
        [
            ("case", 5, lambda r: r["case"]),
            ("tets", 10, lambda r: num(r["tets"], "d")),
            ("tets/A", 10, lambda r: num(r["tets_per_area"], ".0f")),
            ("cells", 9, lambda r: num(r["cells"], "d")),
            ("t/cell", 7, lambda r: num(r["tets_per_cell"], ".2f")),
            ("fan tets", 9, lambda r: num(r["fan_tets"], "d")),
            ("fan%", 6, lambda r: num(r["fan_tets"] / r["tets"] if r.get("tets") else -1, ".1f", 100.0)),
            ("fan/cell", 8, lambda r: num(r["fan_per_cell"], ".2f")),
            ("cut/cell", 8, lambda r: num(r["cut_per_cell"], ".2f")),
            ("bg/cell", 7, lambda r: num(r["lattice_per_cell"], ".2f")),
        ],
    )

    table(
        rows,
        "P-2.1 - the delivered file IS the mesh (R4)",
        "Read off the exported `<case>.vtu` alone, never the `_contract.vtu` beside it. "
        "tets-only: nothing in the file but VTK_TETRA. box-only: [V1]/[V3] fire nothing, so "
        "every free face is on a domain plane, none is shared by more than two tets, and no "
        "edge is non-manifold - which on an untagged document is exactly 'the only feature "
        "edges are the domain box'. region: identity rides on a cell array.",
        [
            ("case", 5, lambda r: r["case"]),
            ("delivered", 10, lambda r: "yes" if r["delivered"]["exists"] else "MISSING"),
            ("cells", 10, lambda r: num(r["delivered"]["cells"], "d")),
            ("tets-only", 10, lambda r: "yes" if r["delivered"]["tets_only"] else "NO"),
            ("box-only", 9, lambda r: "yes" if r["delivered"]["box_only"] else "NO"),
            ("region", 7, lambda r: "yes" if r["delivered"]["region"] else "NO"),
            ("R4", 4, lambda r: "OK" if r["delivered_ok"] else "FAIL"),
            ("fired", 40, lambda r: ", ".join(r["delivered"]["codes"]) or "-"),
        ],
    )

    table(
        rows,
        "P1/P4 - the mesh is produced and is usable: check statuses and the old metrics",
        "unchanged from the previous table; kept so a regression in one property is visible "
        "beside a gain in another.",
        [
            ("case", 5, lambda r: r["case"]),
            ("V1", 5, lambda r: r["V1"]),
            ("V3", 5, lambda r: r["V3"]),
            ("V4", 5, lambda r: r["V4"]),
            ("V5", 5, lambda r: r["V5"]),
            ("V6", 5, lambda r: r["V6"]),
            ("V9", 5, lambda r: r["V9"]),
            ("V10", 5, lambda r: r["V10"]),
            ("misattr", 8, lambda r: num(r["misattr"], "d")),
            ("adjac", 6, lambda r: num(r["adjacency"], "d")),
            ("undecl", 7, lambda r: num(r["undecl"], "d")),
            ("vol%", 7, lambda r: num(r["vol_err"], ".3f", 100.0)),
        ],
    )

    stage_names = sorted({k for r in rows if "stages" in r for k in r["stages"] if k != "peak_rss_mb"})
    table(
        rows,
        f"Time - wall seconds per case on the {PATH} path (plan M-1.1, M-1.3)",
        "total is the mesher's wall time as the runner measured it; the stage columns are its "
        "own [STAGE-TIME] lines, summed over repeats (the K1 loop reruns S4-S7).",
        [("case", 5, lambda r: r["case"]), ("total", 8, lambda r: num(r.get("wall_s", -1), ".1f")),
         ("peakMB", 8, lambda r: num(r.get("stages", {}).get("peak_rss_mb", -1), ".0f"))]
        + [(n[:10], 10, (lambda n: lambda r: num(r.get("stages", {}).get(n, -1), ".2f"))(n))
           for n in stage_names],
    )

    if baseline:
        with open(baseline, "w") as f:
            json.dump(rows, f, indent=2, sort_keys=True)
        print(f"\nwrote {baseline}")


if __name__ == "__main__":
    main()
