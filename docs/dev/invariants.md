# Engineering Invariants

Every change in RustMSPT must uphold the following invariants.

## 1. Stable IO, CLI, and Library Contracts

- **Binary & subcommands**: `target/release/rustmspt` and all 16 subcommands (`split-filter`, `pack`, `optimize`, `measure`, `forge`, `scale`, `crop`, `render`, `mesh-render`, `mesh`, `mesh-verify`, `state-map`, `closest`, `tet-repair`, `local-cisamr`, `version`) must retain backward-compatible CLI flags and exit codes.
- **Path resolution**:
  - In the `placement:` engine, relative paths inside YAML resolve against the **config file's directory**, while CLI `--input`/`--output` paths resolve against the **working directory**. A placement config reached via the legacy CWD-relative default (`data/input/pack_config.yaml`) without `--config` is refused.
  - Default configs live under `data/input/*.yaml` and remain unchanged in schema.
- **Output schemas**:
  - `rustmspt version --json` and the embedded `"tool"` block in reports always emit `"name": "rustmspt"` and `null` (never fabricated placeholders) for undetermined git/build metadata.
  - VTU files follow [SPEC_meshgen_contracts.md](../specs/SPEC_meshgen_contracts.md) schema v1; `io::vtu` appended-raw arrays must be collected strictly in emission order (`FieldData`, `Points`, `Cells`, `PointData`, `CellData`).
  - Downstream parity contracts with `simHelper` (`state-map` tie band `DISTANCE_TIE = 1e-12`, `closest` tie band, `tet-repair` `flip_repair` semantics) must only change together with `simHelper` and a `METHOD_VERSION` bump.

## 2. Determinism & Reproducibility

- **Single-stream seeded RNG (`mspt-core::rng`)**: seeded runs draw from one `ChaCha12Rng` expanded with SHA-256 and built solely on `u01` (never `rand`'s minor-version-dependent `Uniform`/`gen_range` in seeded contracts).
- **Speculative batching rewinds, never skips**: parallel speculative batches in `placement` evaluate proposals against an immutable committed state and rewind `ChaCha12Rng::set_word_pos` to the first accepted proposal so 1-thread and N-thread runs are byte-identical.
- **No hash-iteration order in outputs**: never iterate `HashMap`/`HashSet` (including `WeldMap`) to emit geometry, IDs, or reports; use sorted `Vec` or `BTreeMap`/`BTreeSet`.
- **Deterministic reductions**: parallel `f64` sums are forbidden where exact thread-count invariance is required; accumulate sequentially in index/acceptance order.
- **Exact solid collision semantics**: "two closed solids collide" means surfaces intersect **or** one solid is nested inside the other (`mesh_collision_exact_prepared`, `VoidIndex` 3-part predicate). Never rely on surface-only intersection or distance alone.

## 3. Portable GPU Acceleration & Exact Certification

- **No CUDA lock-in**: GPU acceleration is implemented exclusively through feature-gated `wgpu`/WGSL in `mspt-accel`, with CPU reference paths and fallback intact.
- **Certified `f32` filters**: GPU `f32` ray tests (`gpu::certify`), `state-map` candidate BVH (`round_down`/`round_up`), `closest` seed BVH, and `mesh` S6 parity must be conservative supersets/certified predicates; uncertain queries are recomputed in `f64` on CPU so GPU and CPU answers agree within contract.
- **Explicit strict mode**: when effective mode is `gpu` (via config or `RUSTMSPT_ACCELERATION=gpu`), initialization or budget failures propagate as errors and never silently fall back to CPU.
- **Honest hardware accounting**: `classify_adapter` distinguishes hardware GPUs from software rasterizers (`llvmpipe`/WARP); never report software-adapter timings as GPU speedup.

## 4. Memory Safety

- `#![forbid(unsafe_code)]` is enabled on `mspt-core`, `mspt-io`, `mspt-config`, `mspt-transfer`, `mspt-geom`, `mspt-meshgen`, `mspt-accel`, `mspt-cli`, and `xtask`.
- The sole `unsafe` usage in the repository is Unix signal installation/restoration (`libc::sigaction`) inside `crates/mspt-pipeline/src/placement_control.rs`, restricted to async-signal-safe atomic flag writes.

## 5. Repository & Licensing Hygiene

- **Open-source MIT license**: RustMSPT is licensed under the [MIT License](../../LICENSE). Verify dependency license compatibility with `cargo deny --all-features check licenses`.
- **Documentation & link integrity**: keep `docs/en-us/`, `docs/zh-cn/`, `ROADMAP.md`, and `AGENTS.md` updated alongside behavioral changes, and pass `cargo xtask docs-check`.
