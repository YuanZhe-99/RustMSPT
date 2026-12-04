# 工作区架构与工程不变量（中文）

RustMSPT 参照分层多 Crate Cargo 工作区模式组织代码，将基础类型、I/O、配置模型、纯 CPU 几何内核、四面体网格生成、计算策略与便携式 `wgpu` GPU 后端、各业务管线及 CLI 入口解耦为无环依赖图。

## Crate 依赖关系

```text
                        mspt-cli（rustmspt 可执行文件 + rustmspt 门面库）
                       /       |             |            \
            mspt-pipeline  mspt-accel   mspt-meshgen       \
             /    |    \      / | \        /   |            |
       mspt-config | mspt-geom  | mspt-transfer |           |
              \    |    /    \  |   /          /            |
               \  mspt-io     \ |  /          /             |
                \   |          \| /          /              |
                 +--+------- mspt-core -----+---------------+
```

## 各 Crate 职责

| Crate | 目录 | 职责说明 |
| --- | --- | --- |
| `mspt-core` | `crates/mspt-core` | 核心数据结构（`Vec3`/`Mesh`/`BoundingBox`/`Volume3D`）、错误类型、确定性 RNG（`ChaCha12` + `u01`）、计算内存规划器与构建身份 |
| `mspt-io` | `crates/mspt-io` | 流式 STL、TIFF/RAW 体数据、契约 VTU、PNG 与 SHA-256 读写 |
| `mspt-config` | `crates/mspt-config` | 全部 15 条管线的 YAML 配置结构、校验与反序列化（IO 契约保持不变） |
| `mspt-transfer` | `crates/mspt-transfer` | `.npy` 读写与四面体 BVH 点定位（`state-map`） |
| `mspt-geom` | `crates/mspt-geom` | 纯 CPU 几何、碰撞/距离、S2 相关性、渲染、`tet-repair` 与 `local-cisamr` 内核 |
| `mspt-meshgen` | `crates/mspt-meshgen` | 共形四面体网格生成（S0–S11）、有效曲面与 `[V1]`–`[V13]` 验证器内核 |
| `mspt-accel` | `crates/mspt-accel` | 后端调度策略与可选 `wgpu`/WGSL 便携式 GPU 计算/光栅化管线 |
| `mspt-pipeline` | `crates/mspt-pipeline` | 全部 15 条端到端 `Pipeline` 实现、计时统计与取消/断点机制 |
| `mspt-cli` | `crates/mspt-cli` | `rustmspt` 二进制入口、向后兼容门面库 `rustmspt`、示例与集成测试 |
| `xtask` | `xtask` | 仓库维护任务（`cargo xtask docs-check` 校验中英文全部相对链接） |

## 核心工程不变量

1. **IO 与对外契约不变**：`target/release/rustmspt` 路径、全部 16 个子命令、默认 `data/input/*.yaml` 配置结构、VTU v1 契约及 `version --json` 输出格式保持兼容。
2. **内存安全**：除 `mspt-pipeline::placement_control` 中用于注册 Unix `SIGINT`/`SIGTERM` 信号处理器的极小范围 `unsafe` 块外，其余全部 9 个 Crate 均启用 `#![forbid(unsafe_code)]`。
3. **确定性与线程数无关**：`placement:` 放置引擎、`tet-repair mode: local`、`mesh`、`state-map` 与 `closest` 必须保持 1 线程与 N 线程结果一致；禁止将哈希表遍历顺序泄漏到任何输出。
4. **便携式 GPU 与严格认证**：使用特征门控 `wgpu`/WGSL 而非绑定 CUDA；`f32` GPU 筛选必须经过保守包围盒或误差带认证，不确定样本回退至 CPU `f64` 精确求解；严格 `gpu` 模式下失败报错而不静默回退。
5. **开源许可证（MIT）**：本项目采用 [MIT 许可证](../../LICENSE)，所有依赖通过 `cargo deny --all-features check licenses` 校验。

详细英文开发者文档见 [docs/dev/architecture.md](../dev/architecture.md) 与 [docs/dev/invariants.md](../dev/invariants.md)。
