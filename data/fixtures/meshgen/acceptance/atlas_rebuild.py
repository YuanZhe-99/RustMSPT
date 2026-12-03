#!/usr/bin/env python3
"""Rebuild the whole mesh Atlas in one command, ready to publish (spec: atlas/ATLAS_SPEC.md).

    python3 data/fixtures/meshgen/acceptance/atlas_rebuild.py OUT \
        --exact data/output/<exact run>/gated \
        --approx data/output/<approximate run>/gated \
        [--extra SUFFIX=WORK ...] [--carry OLD_OUT] [--updated YYYY-MM-DD]

  --exact WORK      a `run_acceptance.py` gated directory meshed in exact mode; cases keep their names.
  --approx WORK     the same, meshed with `--approx`; cases are published as `<case>_approx`.
  --extra S=WORK    any further run (a resolution ladder, a `run_reference.py` `ref` directory, ...);
                    cases are published as `<case>S` (use `S=` for no suffix, e.g. `=data/output/x/ref`).
  --carry OLD_OUT   a previous OUT: every case not rebuilt here keeps its old manifest entry and
                    parts (the reference datasets are not re-run with every step).
  --keep-remote     with --carry: a carried case whose parts are missing locally keeps its entry
                    anyway (its parts are already on the server); without it such a case is dropped.
  --updated DATE    written into the manifest; defaults to today.

`publish.json["files"]` lists every file the new manifest references, including parts kept on the
server; anything else on the server is to be nulled. Writes OUT/index.html, OUT/progress.json (both from atlas/), OUT/manifest.json, OUT/data/*.wasm and
OUT/publish.json - the publish batches in order (data first, manifest and progress last), each at
most 55 MB. Byte-identical cases share one set of parts (a4b -> a4). Refuses to finish when the
whole version would exceed the artifact host's 256 MiB per-version limit. Needs numpy.
"""

import argparse
import datetime
import hashlib
import json
import os
import shutil
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from atlas_build import build_case, find_cases  # noqa: E402

VERSION_LIMIT = 256 * 1024 * 1024
BATCH_LIMIT = 55 * 1000 * 1000


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("out")
    ap.add_argument("--exact")
    ap.add_argument("--approx")
    ap.add_argument("--extra", action="append", default=[])
    ap.add_argument("--carry")
    ap.add_argument("--keep-remote", action="store_true")
    ap.add_argument("--updated", default=datetime.date.today().isoformat())
    args = ap.parse_args()

    runs = []
    if args.exact:
        runs.append(("", args.exact))
    if args.approx:
        runs.append(("_approx", args.approx))
    for spec in args.extra:
        suffix, _, work = spec.partition("=")
        runs.append((suffix, work))
    if not runs:
        sys.exit("nothing to build: give --exact, --approx or --extra")

    out = os.path.abspath(args.out)
    if os.path.exists(out):
        shutil.rmtree(out)
    os.makedirs(os.path.join(out, "data"))

    chosen = {}
    for suffix, work in runs:
        for case, vtu, rep, vy in find_cases(work):
            chosen[case + suffix] = (vtu, rep, vy, work)
    entries = {}
    for name in sorted(chosen):
        vtu, rep, vy, work = chosen[name]
        entry = build_case(name, vtu, rep, vy, out)
        entry["source"] = work
        entries[name] = entry
        print(f"{name}: {entry['tets']} tets, {entry['bytes'] / 1e6:.1f} MB", flush=True)

    remote = set()
    if args.carry:
        old = json.load(open(os.path.join(args.carry, "manifest.json")))
        for entry in old["cases"]:
            if entry["case"] in entries:
                continue
            if not all(os.path.exists(os.path.join(args.carry, b)) for b in entry["bin"]):
                if args.keep_remote:
                    remote.update(entry["bin"])
                    entries[entry["case"]] = entry
                    print(f"{entry['case']}: carried, parts kept on the server", flush=True)
                else:
                    print(f"{entry['case']}: carried parts missing in {args.carry}, dropped", flush=True)
                continue
            for b in entry["bin"]:
                shutil.copy(os.path.join(args.carry, b), os.path.join(out, b))
            entries[entry["case"]] = entry
            print(f"{entry['case']}: carried", flush=True)

    # Byte-identical cases share the first one's parts.
    seen = {}
    for name in sorted(entries):
        e = entries[name]
        if any(b in remote for b in e["bin"]):
            continue
        digest = hashlib.sha256(b"".join(open(os.path.join(out, b), "rb").read() for b in e["bin"])).hexdigest()
        if digest in seen and seen[digest] != name:
            for b in e["bin"]:
                if b not in entries[seen[digest]]["bin"]:
                    os.remove(os.path.join(out, b))
            e["bin"] = list(entries[seen[digest]]["bin"])
            print(f"{name}: identical to {seen[digest]}, shares its parts", flush=True)
        else:
            seen[digest] = name

    manifest = {"cases": [entries[n] for n in sorted(entries)], "updated": args.updated}
    json.dump(manifest, open(os.path.join(out, "manifest.json"), "w"))
    shutil.copy(os.path.join(HERE, "atlas", "index.html"), os.path.join(out, "index.html"))
    shutil.copy(os.path.join(HERE, "atlas", "progress.json"), os.path.join(out, "progress.json"))

    every = sorted({b for e in manifest["cases"] for b in e["bin"]})
    parts = [b for b in every if b not in remote]
    sizes = {b: os.path.getsize(os.path.join(out, b)) for b in parts}
    remote_bytes = sum(e["bytes"] for e in manifest["cases"] if any(b in remote for b in e["bin"]))
    page = sum(os.path.getsize(os.path.join(out, f)) for f in ("index.html", "manifest.json", "progress.json"))
    total = sum(sizes.values()) + page + remote_bytes
    batches, current, used = [], [], 0
    for b in sorted(parts, key=lambda b: -sizes[b]):
        if current and used + sizes[b] > BATCH_LIMIT:
            batches.append(current)
            current, used = [], 0
        current.append(b)
        used += sizes[b]
    if current:
        batches.append(current)
    batches.append(["manifest.json", "progress.json"])
    publish = {
        "file_path": os.path.join(out, "index.html"),
        "batches": [{p: os.path.join(out, p) for p in batch} for batch in batches],
        "files": every + ["manifest.json", "progress.json"],
        "kept_on_server": sorted(remote),
        "total_bytes": total,
    }
    json.dump(publish, open(os.path.join(out, "publish.json"), "w"), indent=1)
    print(f"{len(manifest['cases'])} cases, {len(parts)} parts, {total / 2**20:.1f} MiB in {len(batches)} publish batch(es)")
    if total > VERSION_LIMIT:
        sys.exit(f"over the {VERSION_LIMIT // 2**20} MiB per-version limit: drop a group or carry fewer cases")


if __name__ == "__main__":
    main()
