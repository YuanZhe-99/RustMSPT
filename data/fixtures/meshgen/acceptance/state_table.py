#!/usr/bin/env python3
"""Per-case state table (markdown) from one or more run_acceptance.py output directories.

    python3 state_table.py "exact=data/output/m5_ex40" "approximate=data/output/m5_ap40"

Each directory holds `matrix.json` (run_acceptance.py --json) and `gated/<case>.json`
(mesh-verify reports). Reads reports only; no mesh is needed. Prints, per case: tets, [V13]
status with cont/cover/on, the owner's quality gate ([V4]: Abaqus AR > 10 count, worst AR,
tets below 10 deg, min dihedral), other FAIL checks, wall seconds; then the totals and the
number of cases meeting each half of the gate and both.
"""
import json
import os
import sys

CHECKS = ("V1", "V3", "V5", "V6", "V9", "V10")


def load(directory):
    cases = json.load(open(os.path.join(directory, "matrix.json")))
    for entry in cases:
        entry["q"] = {}
        report = os.path.join(directory, "gated", entry["case"] + ".json")
        if os.path.exists(report):
            for section in json.load(open(report))["sections"]:
                metrics = section.get("metrics", {})
                if "worst_abaqus_aspect_ratio" in metrics:
                    entry["q"] = metrics
    return cases


def pct(x):
    return "—" if x != x else "%.3f" % (100 * x)


def table(label, directory):
    cases = load(directory)
    print("**%s** (`%s`)\n" % (label, directory))
    print("| case | tets | `[V13]` | cont % | cover % | on % | AR > 10 | worst AR | < 10° | min dihedral | other FAIL | wall s |")
    print("|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---|---:|")
    meshed = []
    for e in cases:
        if e.get("error"):
            print("| %s | — | refused | | | | | | | | | |" % e["case"])
            continue
        meshed.append(e)
        q = e["q"]
        fails = " ".join("`[%s]`" % k for k in CHECKS if e.get(k) == "FAIL") or "—"
        print("| %s | %s | %s | %s | %s | %s | %s | %.3g | %s | %.2f° | %s | %.0f |" % (
            e["case"], format(e["tets"], ","), e["V13"], pct(e["contained"]), pct(e["covered"]),
            pct(e["on_surface"]), format(q.get("aspect_ratio_over_10", 0), ","),
            q.get("worst_abaqus_aspect_ratio", float("nan")),
            format(q.get("dihedral_below_10_deg", 0), ","), q.get("min_dihedral_deg", float("nan")),
            fails, e["wall_s"]))
    ar = [e["q"].get("aspect_ratio_over_10", 0) for e in meshed]
    dih = [e["q"].get("dihedral_below_10_deg", 0) for e in meshed]
    v13 = [e["V13"] for e in meshed]
    print()
    print("%d meshed; %s tets; wall %.0f s; `[V13]` PASS %d / WARN %d / FAIL %d / skipped %d; "
          "AR > 10: %s tets, %d cases at 0; below 10°: %s tets, %d cases at 0; both at 0: %d cases.\n" % (
              len(meshed), format(sum(e["tets"] for e in meshed), ","), sum(e["wall_s"] for e in meshed),
              v13.count("PASS"), v13.count("WARN"), v13.count("FAIL"), v13.count("SKIPPED"),
              format(sum(ar), ","), ar.count(0), format(sum(dih), ","), dih.count(0),
              sum(1 for a, d in zip(ar, dih) if a == 0 and d == 0)))


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    for arg in sys.argv[1:]:
        label, _, directory = arg.rpartition("=")
        if not label:
            label, directory = os.path.basename(arg.rstrip("/")), arg
        table(label, directory)
