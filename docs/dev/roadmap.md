# Development Roadmap

The authoritative top-level project roadmap lives in [ROADMAP.md](../../ROADMAP.md) (Chinese version: [docs/zh-cn/ROADMAP.md](../zh-cn/ROADMAP.md)).

## Active Engineering Tracks

1. **Track 1 — Non-Mesh Pipeline Performance (Packing, Multi-Core & Portable GPU)**:
   - See [ROADMAP.md § Track 1](../../ROADMAP.md#track-1-priority-comprehensive-non-mesh-pipeline-performance-packing-multi-core--gpu-utilization) for the full work breakdown covering `GeometryCache` contention removal, canonical-shell rigid-transform QBVH reuse, `FreeSpaceGuided` & legacy `pack` parallelization, certified `wgpu` GPU packing/contact kernels, multi-island `optimize` GPU batching, `measure` GPU FFT/shell calibration, `mesh-render` GPU transparency, and `tet-repair`/`local-cisamr` parallel submesh waves.
   - Benchmark records for every wave will be added under [docs/perf/](../perf/README.md).
2. **Track 2 — Tetrahedral Mesh Generation (`mesh` / `mesh-verify`)**:
   - See [ROADMAP.md § Track 2](../../ROADMAP.md#track-2-priority-resolve-all-mesh-generation-mesh--mesh-verify-issues) for the four problem pillars: element quality (`[V4]` AR ≤ 10 & min dihedral ≥ 10°), surface conformity & topology (`[V13]`/`[V6]`/`[V9]`), overly dense mesh / low-SAMR control (`LS-2`/`LS-5`), and runtime/memory/determinism (`300 B/tet` envelope, S8/S9 speedups, `R-P2`).
   - Detailed historical subtask tables, pause baselines, and low-SAMR execution plans are preserved in:
     - [plan/PLAN_mesh_generation.md](../../plan/PLAN_mesh_generation.md) (Part 0 state & §14 review)
     - [plan/PLAN_mesh_generation_low_samr.md](../../plan/PLAN_mesh_generation_low_samr.md) (LS-0..LS-8 & M-5 handover)
     - [docs/specs/SPEC_meshgen_geometry.md](../specs/SPEC_meshgen_geometry.md), [SPEC_meshgen_numerics.md](../specs/SPEC_meshgen_numerics.md), [SPEC_meshgen_contracts.md](../specs/SPEC_meshgen_contracts.md)
