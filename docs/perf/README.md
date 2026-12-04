# Performance Records

This directory tracks reproducible CPU multi-core and portable `wgpu` GPU performance baselines for RustMSPT.

## Measurement Rules

1. **Always measure `--release` builds** on an idle host (never overlap background compiles with timings).
2. **Use deterministic seeds** (`placement.seed`, `packing.seed`, `optimization.seed`) and fixed shared inputs (`scripts/perf_matrix.py --large --chain <dir>`) for A/B comparisons.
3. **Separate hardware GPUs from software rasterizers**: `mspt_accel::gpu::classify_adapter` tags adapters; never cite `llvmpipe` or Microsoft Basic Render Driver timings as GPU performance.
4. **Verify exact/certified equivalence**: every optimization must preserve contract outputs (byte-identical for deterministic engines; certified `f32`/`f64` equivalence for GPU passes) and log `[Timing]` stage wall times plus `peak_rss_bytes` (`VmHWM`).

## Available Benchmark Harnesses

| Harness | Command | Measures |
| --- | --- | --- |
| Pipeline scaling matrix | `python3 scripts/perf_matrix.py --large` | 1 / 2 / 4 / 8-worker cold & warm timings + peak RSS across non-mesh pipelines |
| Hardware GPU acceptance | `cargo test -p mspt-cli --release --features gpu -- --ignored hardware_gpu_acceptance --nocapture` | Real GPU vs CPU S2, voxelization, crop transform, and rendering speedups |
| Meshgen acceptance & memory envelope | `python3 data/fixtures/meshgen/acceptance/run_acceptance.py` & `perf_envelope.py` | Per-stage S0–S11 wall times, tet counts, quality gates, and peak RSS (`B/tet`) |

## Historical Baselines

- **Non-mesh pipelines (2026-09-25 baseline)**: archived at `git show 1349c46:PLAN.Performance.md` (summarized in [Archived Engineering Lessons](../dev/lessons/legacy-agents-archive.md)).
- **Meshgen M-5 pause baselines (2026-11-08)**: 26-case matrix totals — `1,064 s` wall (`exact`) / `1,471 s` (`approximate`), peak RSS `0.9–1.1 kB/tet` on >500k-tet cases (`a9`: `174 s` exact / `609 s` approx, `p1`: `282 s` exact). See [plan/PLAN_mesh_generation.md](../../plan/PLAN_mesh_generation.md) Part 0.

Future optimization waves (Roadmap Items 3 and 4 in [ROADMAP.md](../../ROADMAP.md)) will add dated benchmark records directly in this directory (`YYYY-MM-DD-<topic>.md`).
