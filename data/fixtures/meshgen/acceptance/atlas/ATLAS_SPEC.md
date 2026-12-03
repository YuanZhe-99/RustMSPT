# Mesh Atlas - format and rebuild specification

The Atlas is the owner's 3D browser of every acceptance case's current mesh, published as one
private claude.ai Artifact (title "网格 Atlas", Chinese UI). Its URL is kept in the agent's memory,
never in a tracked file. There is exactly one Atlas: always republish to it, never create a second.

## 1. What is committed

| File | Role |
|---|---|
| `atlas/index.html` | The page: three.js viewer, case list, check chips, progress cards. Case groups (`GROUPS`) and one-line descriptions (`DESC`) live here; add every new fixture to both. |
| `atlas/progress.json` | Plan progress shown above the cases: `headline` (one Chinese sentence: date, phase, the numbers that matter) and `phases[]` (`id`, `title`, `status`, `note`). Edit it whenever a phase moves. |
| `atlas_build.py` | Converts one case into binary parts plus its manifest entry (library + CLI). |
| `atlas_rebuild.py` | One-command rebuild of the whole Atlas from run directories (section 3). |

## 2. Data format

`manifest.json`:

```json
{"updated": "YYYY-MM-DD", "cases": [ENTRY, ...]}
```

Each `ENTRY` (written by `atlas_build.build_case`):

| Key | Meaning |
|---|---|
| `case` | Published name: `<case>` (exact mode), `<case>_approx` (approximate mode), `<case><suffix>` for other runs (`_env`, `_bgautoLauto`, `_bg12L0`, ...). The page's `GROUPS` select by these names. |
| `bin` | Ordered part files `data/<name>.<k>.wasm`, each at most 15 MiB; concatenated they are the case's binary. Two entries may list the same parts (byte-identical cases). The `.wasm` extension only makes the host accept them; the page fetches raw bytes. |
| `bytes`, `layout` | Total size, and `name -> [offset, length]` for each block, 4-byte aligned. |
| `box` | Bounding box of the mesh points, `[[min xyz], [max xyz]]`. |
| `tets`, `boundary_faces`, `sheet_faces` | Counts. |
| `regions` | `[{key, components}]`: region key -> component set. |
| `sections` | One per axis: `{axis, value, polygons}`, cut at 0.5137 of the box (off every lattice plane). |
| `inputs` | Input STL names and triangle counts, in block order `input0, input1, ...`. |
| `checks` | Per verifier section (`V1`..`V13`): `status` and its key numbers, from the case's `<case>.json` report. |
| `perf` | Stage timing and peak memory read from the VTU's field data, when present. |
| `source` | The run directory the entry was built from. |

Blocks: `verts` (float32 xyz) and `faces` (uint32 triples) of the material boundary (every tet face
between different region keys, plus sheet faces), `face_keys` (uint16 pairs, 65535 = none);
`slice{0,1,2}_tris` / `_keys` / `_lines` (the cross-section polygons fanned to triangles, their
region keys, and their outlines); `input<k>` (float32 triangles of each input STL, for the overlay).

## 3. Rebuild

Inputs: an exact-mode and an approximate-mode run of the full matrix, each with its VTUs still on
disk (`run_acceptance.py [--approx 0.0025] --json ...`; the VTUs are needed only until the Atlas is
built, then deleted).

```bash
python3 data/fixtures/meshgen/acceptance/atlas_rebuild.py data/output/atlas_next \
    --exact data/output/<exact run>/gated \
    --approx data/output/<approximate run>/gated \
    --carry data/output/atlas --keep-remote
```

`--carry` keeps every case this rebuild does not produce (the reference datasets, the resolution
ladder, the envelope runs) with its old parts; drop it to publish only the two matrices. `--keep-remote` also keeps a carried case whose parts are
no longer on disk (its parts stay on the server, are counted toward the limit and are listed in
`publish.json["files"]`, so they are not nulled; `publish.json["kept_on_server"]` names them). `--extra
SUFFIX=WORK` adds any further run under a suffix. The script writes `publish.json`, refuses to
finish over the 256 MiB per-version limit, and points byte-identical cases at one set of parts.

Then publish with the Artifact tool, to the existing URL:

1. `list` with `scope: files` on the URL (a publish that replaces files this session has not seen is
   refused).
2. For each batch in `publish.json["batches"]`, in order: publish `file_path` =
   `publish.json["file_path"]` with `files` = that batch. Data batches come first, the
   manifest/progress batch last, so the page never references a part not yet uploaded.
3. In the last publish, also map to `null` every server file the new manifest no longer references
   (compare the `list` output with `publish.json["files"]`), so the version stays under the limit.

Afterwards `mv data/output/atlas_next data/output/atlas` (the next `--carry` source) and delete the
run directories' VTU/INP/.debug files.

## 4. Invariants

- One version holds at most 256 MiB in all; one file at most 16 MB (parts are 15 MiB).
- Case names are stable: the page, the owner's bookmarks and `--carry` all key on them.
- Every published number comes from the verifier report or the VTU; nothing is typed by hand except
  `progress.json` and `DESC`.
- A new fixture is added to `GROUPS` and `DESC` in the same change that adds it to the matrix.
