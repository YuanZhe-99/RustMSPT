# Getting Started

## Prerequisites

- **Rust toolchain**: pinned via [rust-toolchain.toml](../../rust-toolchain.toml) (`1.98.1` with `clippy` and `rustfmt`).
- **Optional GPU acceleration**: a Vulkan, Metal, or DX12 adapter supported by `wgpu`. On Linux, add your user to the `render` group (`sudo usermod -aG render $USER` and re-login) to avoid falling back to a software rasterizer.

## Building

```sh
# Release CPU binary -> target/release/rustmspt
cargo build --locked --workspace --release

# Release binary with portable wgpu GPU acceleration
cargo build --locked --workspace --release --features mspt-cli/gpu
```

Verify the compiled binary and its build identity:

```sh
./target/release/rustmspt --version
./target/release/rustmspt version --json
```

## Running Your First Pipelines

Default sample configurations live under `data/input/`. All existing IO paths and YAML formats are preserved:

```sh
# Measure exact + Monte Carlo S2 on sample particles
./target/release/rustmspt measure --config data/input/measure_config.yaml

# Run deterministic void-aware packing (placement engine)
./target/release/rustmspt pack --config data/input/placement_config.yaml
./target/release/rustmspt pack --config data/input/placement_void_config.yaml

# Run legacy target-diameter-distribution packing
./target/release/rustmspt pack --config data/input/pack_config.yaml

# Generate a tetrahedral mesh and verify it
./target/release/rustmspt mesh --config data/input/meshgen_config.yaml
./target/release/rustmspt mesh-verify --config data/input/mesh_verify_config.yaml

# Render STL or VTU meshes to PNG
./target/release/rustmspt render --config data/input/render_config.yaml
./target/release/rustmspt mesh-render --config data/input/mesh_render_config.yaml
```

You can also invoke the CLI directly via Cargo from the repository root:

```sh
cargo run --release -- measure --config data/input/measure_config.yaml
```

## Next Steps

- Browse every subcommand and environment variable in the [CLI Reference](cli-reference.md).
- Explore end-to-end recipes in [Workflows](workflows.md).
- Read captured-output walkthroughs for each subcommand under [docs/en-us/examples/](../en-us/README.md#examples-per-pipeline-walkthroughs) (or [中文示例](../zh-cn/README.md)).
