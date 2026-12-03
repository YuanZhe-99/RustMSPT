#!/usr/bin/env python3
"""R-P2 on the acceptance matrix (plan M-1.2): the same case meshed at one worker and at the
default worker count must produce byte-identical files.

Reuses the per-case configs `run_acceptance.py` wrote under `<work>/<path>/`, re-runs each at
`RAYON_NUM_THREADS=1` into `<work>/<path>.t1/`, and compares the delivered volume and the contract
document of the two runs. The only lines excluded are the ones that name the run rather than the
mesh - the config hash and the output paths, which differ because the output directory does.

    python3 data/fixtures/meshgen/acceptance/check_determinism.py <work> [--path gated]
        [--out table.txt] [cases...]

Prints one row per case and exits non-zero on any mismatch.

Plan GK-3 (cross-device determinism): `--threads N` re-runs at N workers instead of 1, and
`--accel cpu|gpu|auto` re-runs under `RUSTMSPT_ACCELERATION` - with a binary built with
`--features gpu` (`RUSTMSPT_BIN`), `--accel cpu` against a GPU-default reference checks that
the GPU proposals never change the mesh. The re-run directory is `<path>.t<N>[.<accel>]`.
"""
import argparse
import hashlib
import os
import re
import subprocess
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", "..", "..", ".."))
BIN = os.environ.get("RUSTMSPT_BIN", os.path.join(ROOT, "target", "release", "rustmspt"))
NAMING = re.compile(rb"ConfigHash|<DataArray[^>]*Name=\"(OutputPath|ConfigPath|SourcePath)")


def digest(path):
    """SHA-256 of the file with the run-naming lines removed."""
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for line in f:
            if NAMING.search(line):
                continue
            h.update(line)
    return h.hexdigest()


def outputs(config_text):
    """The exported files a config names: the delivered VTU, its contract companion, the INP."""
    m = re.search(r"(?m)^\s*vtu:\s*(\S+)", config_text)
    if not m:
        return []
    vtu = m.group(1)
    stem = vtu[:-4] if vtu.endswith(".vtu") else vtu
    return [vtu, stem + "_contract.vtu", stem + ".inp"]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("work")
    ap.add_argument("--path", default="gated", choices=["gated"])
    ap.add_argument("--out")
    ap.add_argument("--threads", type=int, default=1)
    ap.add_argument("--accel", choices=["cpu", "gpu", "auto"])
    ap.add_argument("cases", nargs="*")
    args = ap.parse_args()

    src = os.path.join(os.path.abspath(args.work), args.path)
    dst = src + ".t{}".format(args.threads) + ("." + args.accel if args.accel else "")
    os.makedirs(dst, exist_ok=True)
    cases = args.cases or sorted(
        f[:-5] for f in os.listdir(src) if f.endswith(".yaml") and not f.endswith("_verify.yaml")
    )
    # The same environment `run_acceptance.py` meshes under: its diagnostic arrays are in the
    # files being compared, so leaving them out would compare two different documents.
    env = dict(os.environ, RUSTMSPT_CUT_DIAG="1", RUSTMSPT_TIME_STAGES="1")
    rows = []
    failed = False
    for case in cases:
        text = open(os.path.join(src, case + ".yaml")).read()
        one = text.replace(src + "/", dst + "/")
        cfg = os.path.join(dst, case + ".yaml")
        with open(cfg, "w") as f:
            f.write(one)
        rerun = {**env, "RAYON_NUM_THREADS": str(args.threads)}
        if args.accel:
            rerun["RUSTMSPT_ACCELERATION"] = args.accel
        run = subprocess.run([BIN, "mesh", "--config", cfg], env=rerun, capture_output=True, text=True)
        verdicts = []
        for many, single in zip(outputs(text), outputs(one)):
            if not (os.path.exists(many) and os.path.exists(single)):
                verdicts.append(("missing", "", ""))
                continue
            a, b = digest(many), digest(single)
            verdicts.append(("same" if a == b else "DIFF", a[:16], b[:16]))
        ok = verdicts and all(v[0] == "same" for v in verdicts)
        failed |= not ok
        rows.append((case, verdicts, run.returncode))
        print(f"{case:5s} " + "  ".join(f"{v[0]:4s} {v[1]}" for v in verdicts), flush=True)
    if args.out:
        with open(args.out, "w") as f:
            f.write(f"# R-P2, {args.path} path: default run against RAYON_NUM_THREADS={args.threads}" + (f", RUSTMSPT_ACCELERATION={args.accel}" if args.accel else "") + "\n")
            f.write("# case  delivered-volume  contract-document  inp  (sha256 prefix, run-naming lines excluded)\n")
            for case, verdicts, _ in rows:
                f.write(f"{case:5s} " + "  ".join(f"{v[0]} {v[1]}" for v in verdicts) + "\n")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
