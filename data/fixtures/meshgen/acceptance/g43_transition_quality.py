#!/usr/bin/env python3
"""G4-3 (plan M-5.1): lattice tet quality before and after S7's snap.

Reads a case's `<stem>_s05_lattice.vtu` and `<stem>_s07_snapped.vtu` (written under
`snapshots: all`; both carry the lattice tets in the same order) and reports, per pre-snap shape
class, the minimum dihedral and maximum aspect ratio before and after the snap. A shape class is
the pre-snap minimum dihedral rounded to 0.001 deg: plain lattice tets and each transition
template land in their own class (SPEC geometry §3.7: 35.264 deg for case Q, 45.000 deg for the
checkerboard, 54.736 deg for its plain leaves).

The verdict G4-3 asks for: do the transition cells, not the cut, break [V4]? It is answered by
the post-snap counts below 10 deg / above AR 10 per class.

    python3 g43_transition_quality.py WORK/case.debug/case_s05_lattice.vtu WORK/case.debug/case_s07_snapped.vtu
"""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from atlas_build import read_vtu  # noqa: E402


def quality(points, tets):
    p = points[tets]
    # Dihedral angles from face normals.
    faces = [(1, 2, 3), (0, 3, 2), (0, 1, 3), (0, 2, 1)]
    normals = []
    for a, b, c in faces:
        n = np.cross(p[:, b] - p[:, a], p[:, c] - p[:, a])
        normals.append(n / np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-300))
    dihedral = np.full(len(tets), 180.0)
    for i in range(4):
        for j in range(i + 1, 4):
            cosang = -np.einsum("ij,ij->i", normals[i], normals[j])
            ang = np.degrees(np.arccos(np.clip(cosang, -1.0, 1.0)))
            dihedral = np.minimum(dihedral, ang)
    # Aspect ratio: longest edge over shortest altitude, normalised so the regular tet is 1.
    edges = [(0, 1), (0, 2), (0, 3), (1, 2), (1, 3), (2, 3)]
    longest = np.max([np.linalg.norm(p[:, a] - p[:, b], axis=1) for a, b in edges], axis=0)
    vol = np.abs(np.einsum("ij,ij->i", p[:, 1] - p[:, 0], np.cross(p[:, 2] - p[:, 0], p[:, 3] - p[:, 0]))) / 6.0
    area = np.max([np.linalg.norm(np.cross(p[:, b] - p[:, a], p[:, c] - p[:, a]), axis=1) / 2.0 for a, b, c in faces], axis=0)
    altitude = 3.0 * vol / np.maximum(area, 1e-300)
    ar = longest / np.maximum(altitude, 1e-300) / np.sqrt(1.5)
    return dihedral, ar


def tets_of(arrays):
    types = arrays["types"]
    if not np.all(types == 10):
        sys.exit("expected a tets-only lattice snapshot")
    return arrays["connectivity"].astype(np.int64).reshape(-1, 4)


def main():
    (pb, before), (pa, after) = read_vtu(sys.argv[1]), read_vtu(sys.argv[2])
    tb, ta = tets_of(before), tets_of(after)
    if not np.array_equal(tb, ta):
        sys.exit("s05 and s07 do not carry the same tets")
    d0, a0 = quality(pb, tb)
    d1, a1 = quality(pa, ta)
    cls = np.round(d0, 3)
    print(f"{'class(deg)':>10} {'tets':>9} {'pre min':>8} {'pre AR':>7} {'post min':>9} {'post AR':>9} {'<10deg':>7} {'AR>10':>7}")
    for c in np.unique(cls):
        m = cls == c
        print(
            f"{c:10.3f} {m.sum():9d} {d0[m].min():8.3f} {a0[m].max():7.3f} {d1[m].min():9.3f} {a1[m].max():9.3f}"
            f" {(d1[m] < 10).sum():7d} {(a1[m] > 10).sum():7d}"
        )
    print(f"{'all':>10} {len(tb):9d} {d0.min():8.3f} {a0.max():7.3f} {d1.min():9.3f} {a1.max():9.3f} {(d1 < 10).sum():7d} {(a1 > 10).sum():7d}")


if __name__ == "__main__":
    main()
