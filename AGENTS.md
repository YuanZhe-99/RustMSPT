# RustMSPT Development

RustMSPT (Rust Microstructure Processing Toolbox) is an open-source (MIT) standalone Rust workspace for STL/CT-volume microstructure processing, particle placement, S2 correlation analysis/optimization, tetrahedral mesh generation/verification/repair, and offscreen rendering.

Documentation lives in `docs/` (English and Chinese) organized into:
- `docs/user/` — user-oriented guides (getting started, CLI reference, workflows)
- `docs/dev/` — developer-oriented guides (architecture, crate map, invariants, testing, roadmap, and archived lessons)
- `docs/perf/` — CPU multi-core and GPU benchmark records
- `docs/specs/` — normative mesh generation specifications (`SPEC_meshgen_{geometry,numerics,contracts}.md`)
- `docs/en-us/` & `docs/zh-cn/` — complete bilingual algorithm docs, per-module function references, and CLI walkthroughs (plus Chinese user/dev/roadmap guides in `docs/zh-cn/`)

Active/archived deep-dive meshgen plans live in `plan/`. Put machine-specific paths and runner details in the ignored `ENV.md` (see [ENV.example.md](ENV.example.md)).

## Mandatory Reading Order

Before modifying code, descend only as deep as needed:
1. **Conceptual / specs**: `docs/dev/architecture.md`, `docs/en-us/algorithms/*.md`, and (for `mspt-meshgen`) `docs/specs/SPEC_meshgen_*.md`.
2. **Function contracts**: `docs/en-us/reference/*.md` (indexed by `docs/en-us/reference/function-index.md`) and inline `// AI-FUNC-SUMMARY` comments.
3. **Implementation**: Rust source files under `crates/*/src/`.

For deep historical debugging notes and refuted meshgen/performance experiments, consult [docs/dev/lessons/legacy-agents-archive.md](docs/dev/lessons/legacy-agents-archive.md).

## Build and Check

With `rustup` installed, commands from the repository root use `rust-toolchain.toml`:

```sh
cargo build --locked --workspace
cargo build --locked --workspace --release
cargo test --locked --workspace --release
cargo xtask docs-check
cargo deny check licenses
```

For portable Vulkan/Metal/DX12 GPU acceleration (`wgpu`/WGSL):

```sh
cargo build --locked --workspace --release --features mspt-cli/gpu
cargo test --locked --workspace --release --features mspt-cli/gpu
cargo deny --all-features check licenses
```

Under WSLg, unset display variables when running GPU tests (`env -u DISPLAY -u WAYLAND_DISPLAY cargo test ... --features mspt-cli/gpu -- --no-fail-fast`) to avoid Xwayland GL disconnects.

## Engineering Invariants

See [docs/dev/invariants.md](docs/dev/invariants.md) for the complete specification. Key non-negotiables:

- **Stable IO & CLI compatibility**: never silently break CLI subcommands, default `data/input/*.yaml` paths, YAML config schemas, JSON report/record contracts, VTU schema v1, or `target/release/rustmspt` binary path.
- **Determinism**: seeded `pack` (`placement:` engine), `tet-repair` (`mode: local`), `mesh`, `state-map`, and `closest` must be byte/output-identical across worker counts (1 vs N threads). Keep hash containers lookup-only where order affects outputs; never let `HashMap`/`HashSet` iteration reach an output.
- **Memory safety**: `#![forbid(unsafe_code)]` on every crate except `mspt-pipeline::placement_control` (Unix `sigaction` cancellation handler).
- **Portable GPU acceleration**: CUDA must not be used as the primary acceleration path. All GPU compute kernels use feature-gated `wgpu`/WGSL behind `mspt-accel`, preserve CPU fallback (unless strict `gpu` mode is explicitly requested), and certify `f32` geometric filters with exact `f64` host verification.
- **Code & doc hygiene**:
  - Keep `// AI-FUNC-SUMMARY` comments accurate on every function (English).
  - Format changed Rust files only (`rustfmt`); avoid unrelated churn on legacy files.
  - Keep `docs/en-us/`, `docs/zh-cn/` (per [docs/TRANSLATION_GUIDE.md](docs/TRANSLATION_GUIDE.md)), `ROADMAP.md`, and `AGENTS.md` in sync with code/CLI/config changes, and pass `cargo xtask docs-check`.
- **Open-source license**: RustMSPT is MIT licensed ([LICENSE](LICENSE)). Do not introduce incompatible proprietary or copyleft dependencies; verify with `cargo deny --all-features check licenses`.

## Reporting to the Owner (Standing Rule)

Every substantial reply ends with a status block covering four things, in this order:

1. **What finished** — the step just completed, with the numbers/verification that back it up.
2. **What is next** — the specific next step, not a vague direction.
3. **Where things stand** — if stopping, state why (blocker, owner decision, measurement running, or work genuinely complete); if continuing, state what is committed/verified/in-flight.
4. **What I need from you, if anything** — named options with trade-offs, or explicitly *nothing, proceeding*.
