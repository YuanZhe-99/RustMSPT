# 快速开始（中文）

## 环境准备

- **Rust 工具链**：仓库根目录的 [rust-toolchain.toml](../../rust-toolchain.toml) 固定为 `1.98.1`（包含 `clippy` 与 `rustfmt`）。
- **可选 GPU 加速**：支持任意 `wgpu` 后端（Vulkan / Metal / DX12）。Linux 下如需使用真实硬件 GPU（而非软件光栅化器），请确保当前用户已加入 `render` 组（`sudo usermod -aG render $USER` 后重新登录）。

## 编译

```sh
# 编译 CPU 发布版 -> target/release/rustmspt
cargo build --locked --workspace --release

# 编译启用便携式 wgpu GPU 加速的发布版
cargo build --locked --workspace --release --features mspt-cli/gpu
```

验证构建身份信息（与下游工具如 `simHelper` 对接的 JSON 契约保持不变）：

```sh
./target/release/rustmspt --version
./target/release/rustmspt version --json
```

## 运行管线

默认示例配置位于 `data/input/`，所有历史 CLI 子命令、参数与 YAML/STL/VTU/JSON/CSV 输入输出契约均保持不变：

```sh
# 测量粒子集合的精确与蒙特卡洛 S2 两点相关函数
./target/release/rustmspt measure --config data/input/measure_config.yaml

# 可复现、带孔隙排除与记录的放置引擎（placement: 配置）
./target/release/rustmspt pack --config data/input/placement_config.yaml
./target/release/rustmspt pack --config data/input/placement_void_config.yaml

# 传统目标粒径分布填充引擎（packing: 配置）
./target/release/rustmspt pack --config data/input/pack_config.yaml

# 生成共形四面体网格并执行契约验证
./target/release/rustmspt mesh --config data/input/meshgen_config.yaml
./target/release/rustmspt mesh-verify --config data/input/mesh_verify_config.yaml

# 离屏渲染 STL 表面或 VTU 体网格
./target/release/rustmspt render --config data/input/render_config.yaml
./target/release/rustmspt mesh-render --config data/input/mesh_render_config.yaml
```

## 常用环境变量

- `RUSTMSPT_ACCELERATION=auto|cpu|gpu`：运行时覆盖 YAML 中的加速模式。
- `RUSTMSPT_GPU_DEVICE=<名称子串|索引>`：显式选择 `wgpu` 显卡设备。

## 测试与仓库检查

```sh
cargo test --locked --workspace --release
cargo test --locked --workspace --release --features mspt-cli/gpu
cargo xtask docs-check
cargo deny --all-features check licenses
```

更多子命令与配置详解请参见 [英文 CLI 参考](../user/cli-reference.md) 与 [中文示例目录](README.md)。
