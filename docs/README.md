# RustMSPT Documentation

Welcome to the documentation hub for **RustMSPT** (Rust Microstructure Processing Toolbox) — available in both English and Chinese (中文).

- **中文文档入口**：[中文文档总览](zh-cn/README.md) · [中文快速开始](zh-cn/getting-started.md) · [中文工作区架构](zh-cn/architecture.md) · [中文路线图](zh-cn/ROADMAP.md) · [术语对照表](TRANSLATION_GUIDE.md)

## User Guide

Practical guides for building, configuring, and running `rustmspt`:

- [Getting Started](user/getting-started.md) — building CPU and `wgpu` GPU binaries and running your first pipelines.
- [CLI Reference](user/cli-reference.md) — all 16 subcommands, flags, default `data/input/*.yaml` configs, path resolution rules, and environment variables.
- [Workflows](user/workflows.md) — end-to-end recipes for microstructure preprocessing, void-aware/aggregate packing, S2 optimization, remeshing/repair, and volume meshing.

## Developer Guide

Architecture, invariants, crate layout, and verification for contributors:

- [Architecture](dev/architecture.md) — layered workspace crate dependency graph, CPU/GPU boundary, and pipeline overview.
- [Crate & Module Map](dev/crates.md) — directory of all 9 workspace crates plus `xtask` and their key modules.
- [Engineering Invariants](dev/invariants.md) — determinism, `#![forbid(unsafe_code)]`, IO compatibility, GPU certification, and repository hygiene.
- [Testing & Verification](dev/testing.md) — unit/integration suites, GPU test execution, visual baselines, and meshgen acceptance runners.
- [Development Roadmap](dev/roadmap.md) — technical roadmap index linking to [ROADMAP.md](../ROADMAP.md) and meshgen plans under `plan/`.
- [Archived Engineering Lessons](dev/lessons/legacy-agents-archive.md) — full verbatim archive of historical pipeline, performance, and meshgen lessons.

## Specifications & Performance

- **Mesh Generation Specifications (`docs/specs/`)**:
  - [Geometry & Topology Spec](specs/SPEC_meshgen_geometry.md)
  - [Numerics & Predicates Spec](specs/SPEC_meshgen_numerics.md)
  - [Data Contracts & Verifier Spec](specs/SPEC_meshgen_contracts.md)
- **Performance & Reports**:
  - [Performance Records](perf/README.md)
  - [Low-SAMR FEniCS Research Notes (中文)](reports/low_samr_fenics_research.md)

## Detailed Reference, Algorithms & Examples (EN / 中文)

- **English**: [docs/en-us/README.md](en-us/README.md) — complete per-module function reference (`reference/function-index.md`), conceptual algorithm docs (`algorithms/`), and captured-output CLI examples (`examples/`).
- **中文**: [docs/zh-cn/README.md](zh-cn/README.md) — structurally mirrored Chinese reference, algorithm explanations, and pipeline examples. See [TRANSLATION_GUIDE.md](TRANSLATION_GUIDE.md) for translation conventions.
