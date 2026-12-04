# Testing & Verification

## Workspace Test Suite

Run the full CPU unit and integration test suite (recommended in `--release` for geometry-heavy packing, meshing, and tetrahedral repair tests):

```sh
cargo test --locked --workspace --release
```

Run a targeted crate or integration test binary:

```sh
cargo test --locked -p mspt-geom --release
cargo test --locked -p mspt-meshgen --release
cargo test --locked -p mspt-cli --test placement_pipeline_tests --release
cargo test --locked -p mspt-cli --test tet_local_tests --release
cargo test --locked -p mspt-cli --test version_tests
```

## GPU Feature Build & Tests

Compile and test with the optional `wgpu` backend enabled:

```sh
cargo check --locked --workspace --all-targets --features mspt-cli/gpu
cargo test --locked --workspace --release --features mspt-cli/gpu
```

On WSLg hosts, unset display variables so GL adapters do not drop through Xwayland:

```sh
env -u DISPLAY -u WAYLAND_DISPLAY cargo test --locked --workspace --release --features mspt-cli/gpu -- --no-fail-fast
```

Hardware-only GPU acceptance benchmarks are marked `#[ignore]` (`hardware_gpu_acceptance`) and must be run explicitly on real integrated or discrete hardware:

```sh
cargo test --locked -p mspt-cli --release --features gpu -- --ignored hardware_gpu_acceptance --nocapture
```

## Visual Regression Baselines (`mesh-render`)

GA-5 CPU render baselines live in `data/fixtures/vtu/render_baselines/cpu/` and are verified by `mesh_visual_regression_tests`. Never regenerate baselines unless intentionally changing rendering output:

```sh
RUSTMSPT_UPDATE_RENDER_BASELINES=1 cargo test -p mspt-cli --test mesh_visual_regression_tests
```

## Mesh Generation Acceptance Harness

The 26-case tetrahedral meshing acceptance suite lives under `data/fixtures/meshgen/acceptance/`:

```sh
# Build release binary first
cargo build --locked --workspace --release

# Run acceptance cases (exact or approximate profile)
python3 data/fixtures/meshgen/acceptance/run_acceptance.py a1 a2 a3
python3 data/fixtures/meshgen/acceptance/check_determinism.py
python3 data/fixtures/meshgen/acceptance/perf_envelope.py
```

## Repository Hygiene Checks

```sh
cargo xtask docs-check
cargo deny check licenses
cargo deny --all-features check licenses
```
