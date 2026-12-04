# RustMSPT

**RustMSPT** (Rust Microstructure Processing Toolbox) is an open-source, standalone Rust toolkit for STL- and CT-volume-based 3D microstructure processing, deterministic particle packing, two-point correlation (`S2`) analysis and optimization, tetrahedral volume meshing/repair/verification, state transfer, and offscreen rendering.

> **中文用户**：完整的中文快速开始、架构说明、路线图、算法详解与命令示例位于 **[中文文档中心](docs/zh-cn/README.md)**。

## Highlights

- **Microstructure preprocessing & CT workflows**: connected-component splitting & geometric filtering (`split-filter`), PCA-aligned CT RAW/TIFF volume cropping (`crop`), unit scaling (`scale`), and FFD axial-compression forging (`forge`).
- **Two packing engines (`pack`)**:
  - **Seeded, recorded, void-aware placement (`placement:` config)**: deterministic ChaCha12 runs invariant across thread counts, frozen-void exclusion, checkpoints/resumption, aggregate clusters (contact-growth & FCC), free-space-guided placement, gravity settling (`settle`), force-biased compression (`compress`), and voxel label exports.
  - **Legacy target-aware packing (`packing:` config)**: sequential packing with target diameter-distribution histogram steering and soft mean-sphericity control.
- **S2 correlation analysis & SA optimization**: exact FFT/direct-shell and Monte Carlo `S2(r)` (`measure`), plus multi-island simulated annealing microstructure optimization (`optimize`).
- **Tetrahedral meshing, repair, verification & transfer**: conforming tetrahedral mesh generation (`mesh`), contract VTU check catalog & comparator (`mesh-verify`), native flip/smooth/local tetrahedral repair (`tet-repair`), local CISAMR cavity carving & transition fill (`local-cisamr`), BVH point-in-tet state transfer (`state-map`), and exact nearest triangle/segment queries (`closest`).
- **Offscreen rendering**: CPU QBVH ray-casting and optional GPU rasterization for STL meshes (`render`) and VTU volume meshes with filters/transparency (`mesh-render`).
- **Portable GPU acceleration (`--features mspt-cli/gpu`)**: optional `wgpu`/WGSL compute and rasterization backend (Vulkan/Metal/DX12) with `f32`-certified host `f64` fallback and clean CPU fallback.

## Quick Start

```sh
# Build workspace (CPU)
cargo build --locked --workspace --release

# Build with portable wgpu GPU support
cargo build --locked --workspace --release --features mspt-cli/gpu

# Run a pipeline from the repository root (outputs go to configured paths)
./target/release/rustmspt version --json
./target/release/rustmspt measure --config data/input/measure_config.yaml
./target/release/rustmspt pack --config data/input/placement_config.yaml
./target/release/rustmspt mesh --config data/input/meshgen_config.yaml

# Or via cargo run directly
cargo run --release -- pack --config data/input/placement_void_config.yaml

# Run full workspace test suite and repository checks
cargo test --locked --workspace --release
cargo xtask docs-check
cargo deny --all-features check licenses
```

On Linux, ensure DRI render group access (`sudo usermod -aG render $USER`, then re-login) to use a hardware GPU adapter rather than a software rasterizer. Select an adapter or override acceleration mode via `RUSTMSPT_GPU_DEVICE=<name|index>` and `RUSTMSPT_ACCELERATION=cpu|gpu|auto`.

## Workspace Layout

RustMSPT is organized as a layered Cargo workspace (`crates/*` + `xtask`):

- `crates/mspt-core` — core geometry/volume types, error types, deterministic RNG, compute memory planners, build identity
- `crates/mspt-io` — STL (ASCII/binary streaming), TIFF/RAW volume, VTU, PNG, and SHA-256 I/O
- `crates/mspt-config` — YAML configuration schemas for every subcommand (IO-compatible)
- `crates/mspt-transfer` — `.npy` I/O and BVH tetrahedral point location (`state-map`)
- `crates/mspt-geom` — pure-CPU geometry, collision, `S2`, rendering, `tet-repair`, and `local-cisamr` kernels
- `crates/mspt-meshgen` — tetrahedral mesh generation and contract verification kernels
- `crates/mspt-accel` — compute dispatch policy and optional `wgpu`/WGSL GPU backend
- `crates/mspt-pipeline` — all 15 end-to-end `Pipeline` implementations
- `crates/mspt-cli` — `rustmspt` CLI binary, compatibility facade library (`rustmspt`), examples, and integration tests
- `xtask` — repository maintenance tasks (`cargo xtask docs-check`)

## Documentation

- **[Documentation Hub (EN / 中文)](docs/README.md)**
  - **User Guide**: [Getting Started](docs/user/getting-started.md) · [CLI Reference](docs/user/cli-reference.md) · [Workflows](docs/user/workflows.md)
  - **Developer Guide**: [Architecture](docs/dev/architecture.md) · [Crate & Module Map](docs/dev/crates.md) · [Engineering Invariants](docs/dev/invariants.md) · [Testing](docs/dev/testing.md) · [Development Roadmap](docs/dev/roadmap.md)
  - **Specifications & Performance**: [Meshgen Specs](docs/specs/SPEC_meshgen_contracts.md) · [Performance Records](docs/perf/README.md)
  - **Full Reference & Walkthroughs**: [English (`docs/en-us/`)](docs/en-us/README.md) · [中文 (`docs/zh-cn/`)](docs/zh-cn/README.md)
- **[Roadmap](ROADMAP.md)** · **[中文路线图](docs/zh-cn/ROADMAP.md)** · **[Development Rules](AGENTS.md)** · **[License (MIT)](LICENSE)**

## License

RustMSPT is open-source software licensed under the [MIT License](LICENSE).
