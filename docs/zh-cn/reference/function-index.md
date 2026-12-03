# 函数索引

`src/` 中每个已记录的函数、结构体、枚举和常量的主索引，编译自每份[参考文档](.)顶部的 `## Index` 表格。每一行都链接到该条目的完整说明。

| 条目 | 模块 | 源码位置 | 概述 |
|---|---|---|---|
| `GpuVoxelPipeline::resize_grid_buffers` | GPU | `src/gpu/voxel.rs:634` | Manage retained output/readback capacity without rebuilding the pipeline. |
| `GpuVoxelPipeline::release_grid_capacity` | GPU | `src/gpu/voxel.rs:650` | Manage retained output/readback capacity without rebuilding the pipeline. |
| `GpuVolumeTransformPipeline::resize_output_buffers` | GPU | `src/gpu/volume_transform.rs:399` | Manage retained output/readback capacity without rebuilding the pipeline. |
| `GpuVolumeTransformPipeline::release_output_capacity` | GPU | `src/gpu/volume_transform.rs:416` | Manage retained output/readback capacity without rebuilding the pipeline. |
| `read_u32_prefix` | GPU | `src/gpu/runtime.rs:142` | Validate and read only the live staging-buffer prefix. |
| `GpuS2Pipeline::resize_output_buffers` | GPU | `src/gpu/s2.rs:582` | Replace MC output and staging capacity together. |
| `GpuS2Pipeline::release_output_capacity` | GPU | `src/gpu/s2.rs:611` | Release retained MC output/readback peak capacity. |
| `shared_instance` | GPU | `src/gpu/context.rs:270` | Retain one backend instance for non-GL selection. |
| `select_adapter` | GPU | `src/gpu/context.rs:279` | Serialize selection and isolate selected GL adapters. |
| `select_from_instance` | GPU | `src/gpu/context.rs:298` | Apply name/index/default selection within an instance. |
| `request_device` | GPU | `src/gpu/context.rs:255` | Request a fresh logical device without memoizing failure. |
| `SharedGpuDevice` | GPU | `src/gpu/context.rs:89` | 按选择器共享的进程级设备/队列/适配器信息与已编译管线缓存。 |
| `SharedGpuDevice::device` / `queue` / `info` / `is_lost` | GPU | `src/gpu/context.rs` | 共享设备、队列、适配器信息及设备丢失标志的访问器。 |
| `SharedGpuDevice::cached_pipeline` | GPU | `src/gpu/context.rs:125` | 每个 (kind, WGSL 源) 在设备上只编译一次；失败不缓存。 |
| `shared_gpu_device` | GPU | `src/gpu/context.rs:165` | 返回（惰性创建）`RUSTMSPT_GPU_DEVICE` 对应的共享设备；已丢失的设备会被逐出。 |
| `shared_device` | GPU | `src/gpu/context.rs:250` | `shared_gpu_device` 的字符串错误包装，供流水线构造函数使用。 |
| `shared_device_for` | GPU | `src/gpu/context.rs:191` | 在缓存锁下为单个选择器查找/创建缓存项；从不缓存失败结果。 |
| `device_cache` | GPU | `src/gpu/context.rs:171` | 进程级的选择器到设备的映射。 |
| `release_shared_gpu_devices` | GPU | `src/gpu/context.rs:182` | 释放缓存设备；CLI 入口结束时调用。 |
| `gpu_device_creation_count` | GPU | `src/gpu/context.rs:149` | 统计共享缓存所创建的逻辑设备数量。 |
| `gpu_pipeline_build_count` | GPU | `src/gpu/context.rs:154` | 统计共享缓存所编译的流水线包数量。 |
| `foreground_blocks` | Pipeline | `src/pipeline/crop.rs:620` | Fixed-block foreground scan with ordered partial results. |
| `ParticleMetrics` | Pipeline | `src/pipeline/split_filter.rs:309` | Cached component volume/aspect/area. |
| `prepare_particle_metrics` | Pipeline | `src/pipeline/split_filter.rs:316` | Prepare requested metrics in stable component order. |
| `SplitFilterPipeline::run_in_pool` | Pipeline | `src/pipeline/split_filter.rs:353` | Execute split-filter inside the configured pool. |
| `GpuScenePipeline::render_views_to` | GPU | `src/gpu/scene_render.rs:410` | Stream owned views in order while reusing scene and target resources. |
| `PreparedScene` | Geometry | `src/geometry/scene_render.rs:135` | Immutable CPU scene accelerator shared across cameras. |
| `PreparedScene::new` | Geometry | `src/geometry/scene_render.rs:142` | Prepare QBVH and materials once. |
| `PreparedScene::render` | Geometry | `src/geometry/scene_render.rs:147` | Render a view with retained preparation and per-task hit scratch. |
| `scene_qbvh_build_count` | Geometry | `src/geometry/scene_render.rs:130` | 进程级场景 QBVH 构建计数（每个含几何的 PreparedScene 一次）。 |
| `RenderPipeline::run_in_pool` | Pipeline | `src/pipeline/render.rs:59` | Execute render stages and fallback within the configured pool. |
| `gpu_crop_values_supported` | Pipeline | `src/pipeline/crop.rs:25` | Check exact integer representation for GPU interpolation. |
| `CropPipeline::run_in_pool` | Pipeline | `src/pipeline/crop.rs:1367` | Execute crop stages within the configured pool and report completed-stage wall times. |
| `PlacementParams` | Config | `src/config/placement.rs:22` | YAML 中书写的 `placement:` 块，尚未校验。 |
| `PlacementParams::validate` | Config | `src/config/placement.rs:584` | 施加所有跨字段规则并解析所有路径，得到 `ResolvedPlacement`。 |
| `ResolvedPlacement` | Config | `src/config/placement.rs:386` | 已校验的放置块：路径已解析，且不再留有可选项。 |
| `PackDocument` | Config | `src/config/placement.rs:469` | `pack` 配置选中的引擎：`Placement` 或 `Legacy`。 |
| `load_pack_document` | Config | `src/config/placement.rs:498` | 两遍解析的探针，判定配置选中的打包引擎。 |
| `resolve_against` | Config | `src/config/placement.rs:531` | 把配置中书写的路径按词法拼接到配置所在目录上。 |
| `config_dir` | Config | `src/config/placement.rs:547` | 配置中相对路径所依据的目录；没有父目录时为 `.`。 |
| `require_positive` | Config | `src/config/placement.rs:555` | 按字段名拒绝非有限或非正的数值。 |
| `require_non_negative` | Config | `src/config/placement.rs:565` | 按字段名拒绝非有限或为负的数值。 |
| `missing` (placement.rs) | Config | `src/config/placement.rs:902` | 为某个 kind 必需却缺失的分布参数构造错误。 |
| `default_threads` | Config | `src/config/placement.rs:47` | 线程设置的默认值 `-1`，表示使用全部可用核心。 |
| `default_vf_tolerance` | Config | `src/config/placement.rs:279` | 目标体积分数的默认相对容差。 |
| `load_yaml` | Config | `src/config/mod.rs:52` | 读取一个文件并将其作为 YAML 反序列化为类型化的配置结构体。 |
| `parse_box_dimensions` | Config | `src/config/mod.rs:63` | 将一个 3 或 6 元素的尺寸切片转换为 `BoundingBox`。 |
| `parse_usize_like` | Config | `src/config/deserialize.rs:4` | 从字符串解析 `usize`，去除下划线分隔符。 |
| `deserialize_usize_flexible` | Config | `src/config/deserialize.rs:17` | Serde `deserialize_with` 辅助函数：接受 YAML 数字或数字字符串作为 `usize`。 |
| `deserialize_option_usize_flexible` | Config | `src/config/deserialize.rs:39` | Serde `deserialize_with` 辅助函数：接受 YAML 数字/字符串/null 作为 `Option<usize>`。 |
| `parse_i32_like` | Config | `src/config/deserialize.rs:61` | 从字符串解析 `i32`，去除下划线分隔符。 |
| `deserialize_option_i32_flexible` | Config | `src/config/deserialize.rs:73` | Serde `deserialize_with` 辅助函数：接受 YAML 数字/字符串/null 作为 `Option<i32>`。 |
| `default_backend` | Config | `src/config/acceleration.rs:23` | `backend` 的 serde 默认值：`"wgpu"`。 |
| `default_true` | Config | `src/config/acceleration.rs:27` | `cpu_fallback` 的 serde 默认值：`true`。 |
| `default_gpu_min_voxels` | Config | `src/config/acceleration.rs:31` | `gpu_min_voxels` 的 serde 默认值：`250_000`。 |
| `default_gpu_precision` | Config | `src/config/acceleration.rs:40` | `gpu_precision` 的 serde 默认值：`"f32"`。 |
| `AccelerationConfig::default` | Config | `src/config/acceleration.rs:45` | 与 serde 默认值相匹配的 Rust 层 `Default` 实现。 |
| `RustMsptError` | Core & Compute | `src/error.rs:4` | 覆盖 I/O、YAML、TIFF、配置、网格和 GPU 失败情形的全局错误枚举。 |
| `Result` | Core & Compute | `src/error.rs:30` | 在整个 crate 中使用的类型别名 `Result<T> = std::result::Result<T, RustMsptError>`。 |
| `cli_path_as_config_relative` | Core & Compute | `src/main.rs:157` | 改写命令行路径，使配置相对解析仍保持其原意。 |
| `BoundingBox::intersects_domain` | Core & Compute | `src/types.rs:98` | 两个包围盒是否相接；相切也算。 |
| `BuildIdentity` | Core & Compute | `src/version.rs:18` | 该二进制的身份：版本、git 提交、工作树是否有改动、启用的特性、构建平台。 |
| `build_identity` | Core & Compute | `src/version.rs:36` | 返回编译期写入的构建身份；工具身份的唯一来源。 |
| `BuildIdentity::version_detail` | Core & Compute | `src/version.rs:64` | 不含程序名的单行身份，供 clap 的 `--version` 使用。 |
| `BuildIdentity::version_line` | Core & Compute | `src/version.rs:92` | 含程序名的单行身份。 |
| `identity_json` | Core & Compute | `src/version.rs:103` | 将身份序列化为格式化 JSON，未确定的值写为 `null`。 |
| `non_empty` (version.rs) | Core & Compute | `src/version.rs:4` | 将构建脚本传入的空字符串映射为 `None`。 |
| `build_identity_version_line` | Core & Compute | `src/main.rs:174` | 泄漏版本详情为 `&'static str` 供 clap 使用。 |
| `git_output` | Core & Compute | `build.rs:11` | 构建期运行 git 命令，任何失败均返回 `None`。 |
| `rerun_if_exists` | Core & Compute | `build.rs:25` | 仅对存在的路径输出 `rerun-if-changed`。 |
| `emit_rerun_triggers` | Core & Compute | `build.rs:37` | 输出所有会改变所记录身份的重跑触发条件。 |
| `enabled_features` | Core & Compute | `build.rs:62` | 从 `CARGO_FEATURE_*` 读取已启用的 cargo 特性并排序。 |
| `main` (build.rs) | Core & Compute | `build.rs:80` | 将构建身份写入编译期环境变量。 |
| `Cli` | Core & Compute | `src/main.rs:27` | 顶层 clap CLI 结构体，包装一个 `Commands` 子命令。 |
| `Commands` | Core & Compute | `src/main.rs:33` | 7 个 CLI 子命令的枚举（Forge/Measure/Optimize/Pack/Scale/Crop/SplitFilter）。 |
| `default_config_path` | Core & Compute | `src/main.rs:179` | 构建 `data/input/` 下的默认配置路径。 |
| `pick_config_path` | Core & Compute | `src/main.rs:184` | 选择用户提供的配置路径，或回退到默认路径。 |
| `main`（main.rs） | Core & Compute | `src/main.rs:194` | CLI 入口点：解析参数、加载配置、应用覆盖项、运行所选流水线。 |
| `main`（precision_test.rs） | Core & Compute | `src/bin/precision_test.rs:6` | 独立的诊断二进制程序，比较 CPU 精确法、CPU 蒙特卡洛法与 GPU 蒙特卡洛法三种方法计算 S2 的精度/性能。 |
| `BoundingBox::expanded` | Core & Compute | `src/types.rs:107` | 按同一裕量在六个面上放大或收缩包围盒。 |
| `Vec3` | Core & Compute | `src/types.rs:2` | 具有 `f64` 分量和基本向量代数方法的三维向量。 |
| `Vec3::new` | Core & Compute | `src/types.rs:10` | 用 x/y/z 分量构造一个向量。 |
| `Vec3::add` | Core & Compute | `src/types.rs:16` | 向量加法。 |
| `Vec3::sub` | Core & Compute | `src/types.rs:22` | 向量减法。 |
| `Vec3::scale` | Core & Compute | `src/types.rs:27` | 标量乘法。 |
| `Vec3::dot` | Core & Compute | `src/types.rs:32` | 点积。 |
| `Vec3::cross` | Core & Compute | `src/types.rs:37` | 叉积。 |
| `BoundingBox` | Core & Compute | `src/types.rs:47` | 由 `min`/`max` 角点定义的轴对齐包围盒。 |
| `BoundingBox::from_size` | Core & Compute | `src/types.rs:54` | 从原点到给定尺寸构建一个包围盒。 |
| `BoundingBox::size` | Core & Compute | `src/types.rs:62` | 返回包围盒的边长。 |
| `BoundingBox::volume` | Core & Compute | `src/types.rs:67` | 返回包围盒的（非负）体积。 |
| `BoundingBox::contains_point` | Core & Compute | `src/types.rs:73` | 测试一个点是否位于包围盒内部或边界上。 |
| `Triangle` | Core & Compute | `src/types.rs:116` | 引用网格顶点数组的索引三元组 `(a, b, c)`。 |
| `Mesh` | Core & Compute | `src/types.rs:123` | 顶点/面容器：`vertices: Vec<Vec3>`、`faces: Vec<Triangle>`。 |
| `Mesh::empty` | Core & Compute | `src/types.rs:130` | 构造一个空网格。 |
| `Mesh::is_empty` | Core & Compute | `src/types.rs:138` | 若网格没有顶点或没有面，则为 true。 |
| `AccelerationMode` | Core & Compute | `src/compute/backend.rs:5` | 请求的计算模式枚举：`Auto`（默认）、`Cpu`、`Gpu`。 |
| `AccelerationMode::fmt`（Display） | Core & Compute | `src/compute/backend.rs:12` | 将模式格式化为 `"auto"`/`"cpu"`/`"gpu"`。 |
| `BackendCaps` | Core & Compute | `src/compute/backend.rs:23` | 所选后端上报的能力（名称、GPU 支持情况、缓冲区大小限制）。 |
| `ComputeBackend` | Core & Compute | `src/compute/backend.rs:31` | 实际选定的具体后端枚举：`Cpu`，或 `Gpu { .. }`（特性门控）。 |
| `ComputeBackend::name` | Core & Compute | `src/compute/backend.rs:43` | 人类可读的后端名称。 |
| `ComputeBackend::is_gpu` | Core & Compute | `src/compute/backend.rs:52` | 该后端是否为 GPU 后端。 |
| `ComputeBackend::caps` | Core & Compute | `src/compute/backend.rs:64` | 返回该后端的 `BackendCaps` 摘要。 |
| `ComputeBackend::fmt`（Display） | Core & Compute | `src/compute/backend.rs:87` | 格式化为 `"cpu"` 或 `"gpu/wgpu/{adapter_name}"`。 |
| `FallbackReason` | Core & Compute | `src/compute/policy.rs:4` | 记录为何无法满足所请求的后端，以及实际改用了什么。 |
| `BackendSelection` | Core & Compute | `src/compute/policy.rs:10` | 后端选择的结果：选定的 `ComputeBackend` 加上可选的 `FallbackReason`。 |
| `select_backend` | Core & Compute | `src/compute/policy.rs:22` | 计算密集型流水线使用的中央 CPU/GPU/Auto 调度策略。 |
| `mesh_closedness` | Geometry — Analysis | `src/geometry/metrics.rs:37` | 判定网格是否为朝向一致的闭合流形；若否，说明原因。 |
| `mesh_is_closed` | Geometry — Analysis | `src/geometry/metrics.rs:23` | `mesh_closedness` 的布尔包装。 |
| `MeshMetrics` | Geometry — Analysis | `src/geometry/metrics.rs:8` | 保存体积、表面积、等体积直径和球形度的结构体。 |
| `mesh_is_closed` | Geometry — Analysis | `src/geometry/metrics.rs:23` | 验证网格是否为流形、朝向一致、体积非零的壳体（或壳体集合）。 |
| `mesh_metrics` | Geometry — Analysis | `src/geometry/metrics.rs:149` | 为一个封闭网格计算体积、表面积、等体积直径和球形度。 |
| `scale_mesh_to_equivalent_diameter` | Geometry — Analysis | `src/geometry/metrics.rs:182` | 就地缩放网格，使其等体积直径匹配目标值。 |
| `RAY_DIR_GPU` | Geometry — Analysis | `src/geometry/s2.rs:14` | 固定的非轴对齐单位射线方向常量，与 GPU 光线投射内核共享。 |
| `index_3d_to_flat` | Geometry — Analysis | `src/geometry/s2.rs:17` | 将三维体素索引转换为扁平数组索引（y/z 主序跨步）。 |
| `ray_intersects_triangle` | Geometry — Analysis | `src/geometry/s2.rs:27` | Möller–Trumbore 光线-三角形相交测试。 |
| `point_inside_mesh` | Geometry — Analysis | `src/geometry/s2.rs:64` | 光线投射的点-网格包含测试（奇数命中规则）。 |
| `build_bbox_occupancy` | Geometry — Analysis | `src/geometry/s2.rs:160` | 将网格并行体素化为一个布尔占用网格。 |
| `occupancy_dims` | Geometry — Analysis | `src/geometry/s2.rs:110` | 给定域和体素尺寸的占据网格维度。 |
| `part_voxel_ranges` | Geometry — Analysis | `src/geometry/s2.rs:126` | 每个连通分量的预备查询及截断后的体素范围；全量与增量体素化共用。 |
| `particle_voxel_coverage` | Geometry — Analysis | `src/geometry/s2.rs:212` | 体素中心位于某颗粒内部的扁平索引，每个包含它的连通分量各记一次。 |
| `voxel_mc_rng` | Geometry — Analysis | `src/geometry/s2.rs:1468` | 为单个体素 MC 半径新建的无种子 Xoshiro256++（`SmallRng`），种子取自 `thread_rng`；不得用于带种子的路径。 |
| `cached_mc_shells` | Geometry — Analysis | `src/geometry/s2.rs:1389` | 半径 1..=r_max 的壳层偏移，相同 `(r_max, pitch)` 键时复用。 |
| `voxel_mc_radii` | Geometry — Analysis | `src/geometry/s2.rs:1412` | 逐半径的体素 MC 命中比例；仅在要求时按半径并行，两种方式估计量相同。 |
| `VOXEL_MC_PARALLEL_MIN_SAMPLES` | Geometry — Analysis | `src/geometry/s2.rs:1381` | MC 总样本数低于 65,536 时各半径串行（实测确定）。 |
| `particle_voxel_coverage_in` | Geometry — Analysis | `src/geometry/s2.rs:231` | 对预处理分量范围做包含查询；按 x 列并行或串行，输出顺序相同。 |
| `COVERAGE_PARALLEL_MIN_VOXELS` | Geometry — Analysis | `src/geometry/s2.rs:228` | 单颗粒候选体素少于 1,024 时覆盖查询串行（实测确定）。 |
| `VoxelCoverage` | Geometry — Analysis | `src/geometry/s2.rs:266` | SA 用的逐体素覆盖计数及对应占据场；计数 > 0 即占据。 |
| `VoxelCoverage::new` | Geometry — Analysis | `src/geometry/s2.rs:276` | 为整个粒子群建立计数；网格等于对合并网格调用 VoxelS2::new。 |
| `VoxelCoverage::replace` | Geometry — Analysis | `src/geometry/s2.rs:314` | 只重新查询被移动的颗粒，替换其列表并返回旧列表用于回滚。 |
| `VoxelCoverage::restore` | Geometry — Analysis | `src/geometry/s2.rs:320` | 拒绝后恢复旧列表，不做包含查询。 |
| `VoxelCoverage::grid` | Geometry — Analysis | `src/geometry/s2.rs:325` | 以可求值的 VoxelS2 借出维护中的占据场。 |
| `shell_offsets_for_distance` | Geometry — Analysis | `src/geometry/s2.rs:336` | 枚举位于一个球壳环带内的整数体素偏移量。 |
| `fill_missing_s2_with_smooth_interpolation` | Geometry — Analysis | `src/geometry/s2.rs:393` | 通过线性或三次样条插值填补不受支持的 S2 半径值。 |
| `fft_index_3d` | Geometry — Analysis | `src/geometry/s2.rs:504` | 将三维 FFT 网格索引转换为扁平索引（与 `index_3d_to_flat` 逻辑相同）。 |
| `FftWorkspace::transform` | Geometry — Analysis | `src/geometry/s2.rs:825` | 对复数缓冲区就地执行可分离的三维 FFT/IFFT。 |
| `autocorrelation_counts_fft` | Geometry — Analysis | `src/geometry/s2.rs:1021` | 通过 FFT 卷积计算占用自相关计数。 |
| `calculate_s2_exact_direct` | Geometry — Analysis | `src/geometry/s2.rs:1175` | 按球壳偏移逐对直接枚举计算精确 S2（不使用 FFT）。 |
| `calculate_s2_exact_fft` | Geometry — Analysis | `src/geometry/s2.rs:1219` | 使用基于 FFT 的自相关计算精确 S2。 |
| `calculate_s2_monte_carlo_mesh` | Geometry — Analysis | `src/geometry/s2.rs:1269` | 直接在网格上采样进行蒙特卡洛 S2 估计（不体素化）。 |
| `calculate_s2` | Geometry — Analysis | `src/geometry/s2.rs:1328` | 顶层 S2 调度器；路由到精确法（FFT 或直接法）或体素化蒙特卡洛法。 |
| `calculate_s2_seeded` | Geometry — Analysis | `src/geometry/s2.rs:1342` | 带可选种子的 `calculate_s2`：网格 MC 走 `calculate_s2_mesh_mc_seeded`，体素 MC 每个半径一条固定随机流；`None` 与 `calculate_s2` 完全相同。 |
| `VoxelS2::calculate_seeded` | Geometry — Analysis | `src/geometry/s2.rs:1503` | 带可选蒙特卡洛种子的 `VoxelS2::calculate`。 |
| `approximate_s2` | Geometry — Analysis | `src/geometry/s2.rs:1544` | 采用默认体素间距进行蒙特卡洛 S2 估计的便捷封装。 |
| `l2_norm` | Geometry — Analysis | `src/geometry/s2.rs:1549` | 两个 S2 向量在其共同长度前缀上的欧几里得距离。 |
| `calculate_s2_with_gpu` | Geometry — Analysis | `src/geometry/s2.rs:1568` | 针对蒙特卡洛/"both" 方法的 GPU 加速 S2，带 CPU 回退。*（特性 `gpu`）* |
| `calculate_s2_gpu_exact` | Geometry — Analysis | `src/geometry/s2.rs:1604` | GPU 加速的精确 S2（GPU 体素化 + GPU 球壳配对计数）。*（特性 `gpu`）* |
| `UnitQuat` | Geometry — Core | `src/geometry/quaternion.rs:17` | 标量在前的单位四元数 `[w, x, y, z]`，规范化为 `w >= 0`。 |
| `UnitQuat::identity` | Geometry — Core | `src/geometry/quaternion.rs:26` | 单位旋转。 |
| `UnitQuat::new` | Geometry — Core | `src/geometry/quaternion.rs:42` | 对原始分量做归一化与符号规范化。 |
| `UnitQuat::to_wxyz` | Geometry — Core | `src/geometry/quaternion.rs:58` | 按记录发布的顺序返回四个分量。 |
| `UnitQuat::norm` | Geometry — Core | `src/geometry/quaternion.rs:63` | 分量的欧氏范数，用于校验是否为单位四元数。 |
| `UnitQuat::rotate_point` | Geometry — Core | `src/geometry/quaternion.rs:75` | 绕原点旋转一个点。 |
| `UnitQuat::to_matrix` | Geometry — Core | `src/geometry/quaternion.rs:89` | 由四元数导出的行主序 3x3 旋转矩阵。 |
| `sample_uniform_quaternion` | Geometry — Core | `src/geometry/quaternion.rs:123` | Shoemake 方法：恰好三个均匀数给出 Haar 均匀旋转。 |
| `transform_shell` | Geometry — Core | `src/geometry/quaternion.rs:148` | 缩放、绕质心旋转、再平移这一变换的唯一定义。 |
| `icosphere_mesh` | Geometry — Core | `src/geometry/mesh_ops.rs:374` | 细分二十面体得到的闭合、外向球面网格。 |
| `mesh_bbox` | Geometry — Core | `src/geometry/bbox.rs:8` | 网格的轴对齐包围盒。 |
| `bbox_overlaps` | Geometry — Core | `src/geometry/bbox.rs:28` | 两个包围盒之间的严格重叠测试。 |
| `bbox_distance` | Geometry — Core | `src/geometry/bbox.rs:38` | 两个包围盒之间的最小欧几里得距离。 |
| `check_boundary_constraints_mode` | Geometry — Core | `src/geometry/bbox.rs:72` | 根据堆积边界模式规则校验网格的放置位置。 |
| `mesh_centroid` | Geometry — Core | `src/geometry/mesh_ops.rs:6` | 网格顶点的算术质心。 |
| `vec_norm` | Geometry — Core | `src/geometry/mesh_ops.rs:20` | 向量的欧几里得长度。 |
| `merge_meshes` | Geometry — Core | `src/geometry/mesh_ops.rs:25` | 将多个网格合并为一个，并重新映射面索引。 |
| `split_mesh_into_granules` | Geometry — Core | `src/geometry/mesh_ops.rs:48` | 将网格拆分为连通分量（在共享顶点上做 BFS）。 |
| `translate_mesh` | Geometry — Core | `src/geometry/mesh_ops.rs:209` | 就地按增量向量平移所有网格顶点。 |
| `move_mesh_to_target_center` | Geometry — Core | `src/geometry/mesh_ops.rs:214` | 移动网格使其质心与目标位置一致。 |
| `wrap_mesh_centroid_to_box` | Geometry — Core | `src/geometry/mesh_ops.rs:225` | 在周期边界条件下，将网格质心环绕映射到包围盒内。 |
| `scale_mesh` | Geometry — Core | `src/geometry/mesh_ops.rs:246` | 就地围绕原点均匀缩放网格顶点。 |
| `mesh_surface_area` | Geometry — Core | `src/geometry/mesh_ops.rs:289` | 网格总表面积（各三角形面积之和）。 |
| `rotate_mesh_around_center` | Geometry — Core | `src/geometry/mesh_ops.rs:308` | 使用罗德里格斯旋转公式绕网格质心旋转网格。 |
| `box_mesh` | Geometry — Core | `src/geometry/mesh_ops.rs:329` | 从 `BoundingBox` 构建一个三角化的立方体网格。 |
| `SpatialGrid::new` | Geometry — Core | `src/geometry/spatial.rs:47` | 用给定单元大小在一个包围盒上构造一个空的均匀网格。 |
| `SpatialGrid::insert` | Geometry — Core | `src/geometry/spatial.rs:65` | 将某项的索引插入其包围盒重叠的每个单元格中。 |
| `SpatialGrid::build` | Geometry — Core | `src/geometry/spatial.rs:105` | 从一批 (index, bbox) 对构造并填充一个网格。 |
| `SpatialGrid::query_neighbors` | Geometry — Core | `src/geometry/spatial.rs:114` | 查找与查询包围盒重叠的候选邻居索引。 |
| `SpatialGrid::query_neighbors_with_margin` | Geometry — Core | `src/geometry/spatial.rs:124` | 按余量扩展查询，保留首次遇见顺序，自适应使用线性/哈希去重。 |
| `SpatialGrid::point_to_cell_clamped` | Geometry — Core | `src/geometry/spatial.rs:203` | 将一个点映射到网格单元坐标，并夹紧到网格边界内。 |
| `SpatialGrid::point_to_cell` | Geometry — Core | `src/geometry/spatial.rs:213` | 将一个点映射到网格单元坐标，不做夹紧处理。 |
| `estimate_cell_size` | Geometry — Core | `src/geometry/spatial.rs:222` | 根据一组包围盒启发式地选取 `SpatialGrid` 的单元大小。 |
| `VoidVolumeMethod` | Geometry — Volume & Collision | `src/geometry/void_index.rs:18` | 给出孔隙域内体积的计算方法。 |
| `VoidIndex` | Geometry — Volume & Collision | `src/geometry/void_index.rs:32` | 冻结孔隙，为放置运行的各类查询建立索引。 |
| `VoidIndex::build` | Geometry — Volume & Collision | `src/geometry/void_index.rs:56` | 校验孔隙网格并建立索引；朝向不一致时拒绝。 |
| `VoidIndex::bbox` | Geometry — Volume & Collision | `src/geometry/void_index.rs:118` | 孔隙的包围盒。 |
| `VoidIndex::shells` | Geometry — Volume & Collision | `src/geometry/void_index.rs:123` | 孔隙包含多少个闭合壳。 |
| `VoidIndex::is_outward` | Geometry — Volume & Collision | `src/geometry/void_index.rs:128` | 孔隙各壳是否朝外缠绕。 |
| `VoidIndex::total_volume` | Geometry — Volume & Collision | `src/geometry/void_index.rs:133` | 符号一致的各壳求和得到的孔隙总体积。 |
| `VoidIndex::contains_point` | Geometry — Volume & Collision | `src/geometry/void_index.rs:150` | 在层次结构上做射线奇偶判定；对嵌套壳同样正确。 |
| `VoidIndex::near_box` | Geometry — Volume & Collision | `src/geometry/void_index.rs:166` | 包围盒预筛：为假即远离孔隙且未被其嵌套。 |
| `VoidIndex::intersects` | Geometry — Volume & Collision | `src/geometry/void_index.rs:186` | 颗粒表面是否与孔面相交。 |
| `VoidIndex::min_distance_to` | Geometry — Volume & Collision | `src/geometry/void_index.rs:202` | 颗粒到孔隙的最小面到面距离。 |
| `VoidIndex::surface_distance` | Geometry — Volume & Collision | `src/geometry/void_index.rs:219` | 点到孔面的无符号距离。 |
| `VoidIndex::any_vertex_inside` | Geometry — Volume & Collision | `src/geometry/void_index.rs:233` | 网格是否有顶点落在孔隙内部。 |
| `VoidIndex::any_void_vertex_inside` | Geometry — Volume & Collision | `src/geometry/void_index.rs:245` | 孔隙是否有顶点落在颗粒内部。 |
| `VoidIndex::volume_in_domain` | Geometry — Volume & Collision | `src/geometry/void_index.rs:264` | 孔隙在域内的体积，以及所用的计算方法。 |
| `VoidIndex::sample_surface_point` | Geometry — Volume & Collision | `src/geometry/void_index.rs:288` | 按面积加权在孔面上取点，并给出外法向。 |
| `VoidIndex::overlap_volume` | Geometry — Volume & Collision | `src/geometry/void_index.rs:330` | 以域锚定的体素计数给出颗粒落在孔隙内的体积。 |
| `point_inside_mesh_local` | Geometry — Volume & Collision | `src/geometry/void_index.rs:375` | 对无层次结构的小网格做射线奇偶判定。 |
| `DOMAIN_FACE_NAMES` | Geometry — Volume & Collision | `src/geometry/volume.rs:480` | 六个域面名称，按裁剪平面顺序排列。 |
| `mesh_volume_centroid` | Geometry — Volume & Collision | `src/geometry/volume.rs:493` | 闭合网格的体积质心（不是顶点均值）。 |
| `shell_signed_volumes` | Geometry — Volume & Collision | `src/geometry/volume.rs:524` | 逐壳有符号体积，用于暴露各壳的朝向。 |
| `plane_signed_distance` | Geometry — Volume & Collision | `src/geometry/volume.rs:532` | 点到平面的有符号距离。 |
| `clip_tagged_polygon` | Geometry — Volume & Collision | `src/geometry/volume.rs:546` | 带标记的 Sutherland-Hodgman 裁剪，标出裁剪新建的边。 |
| `mesh_volume_in_bbox_exact` | Geometry — Volume & Collision | `src/geometry/volume.rs:600` | 逐平面封盖，给出精确的域内体积与被切的面。 |
| `cut_face_names` | Geometry — Volume & Collision | `src/geometry/volume.rs:715` | 给出真正被裁剪切到的域面名称。 |
| `mesh_volume` | Geometry — Volume & Collision | `src/geometry/volume.rs:6` | 通过散度定理计算封闭网格的绝对体积。 |
| `mesh_signed_volume` | Geometry — Volume & Collision | `src/geometry/volume.rs:18` | 封闭网格的带符号体积（符号反映面片缠绕方向）。 |
| `orient_components_to_positive_volume` | Geometry — Volume & Collision | `src/geometry/volume.rs:35` | 翻转任何带符号体积为负的连通分量的缠绕方向。 |
| `clip_plane_signed_distance` | Geometry — Volume & Collision | `src/geometry/volume.rs:55` | 一个点到平面的带符号距离。 |
| `clip_segment_plane_intersection` | Geometry — Volume & Collision | `src/geometry/volume.rs:60` | 一条线段与平面相交处的插值交点。 |
| `clip_polygon_with_plane` | Geometry — Volume & Collision | `src/geometry/volume.rs:75` | 用 Sutherland-Hodgman 算法将一个凸多边形按半平面裁剪。 |
| `quantize_point_key` | Geometry — Volume & Collision | `src/geometry/volume.rs:125` | 将一个点四舍五入为固定精度的整数键，用于去重/哈希。 |
| `collect_triangle_plane_segment` | Geometry — Volume & Collision | `src/geometry/volume.rs:139` | 提取一个三角形穿越裁剪平面处的线段。 |
| `plane_basis` | Geometry — Volume & Collision | `src/geometry/volume.rs:175` | 在垂直于某法向量的平面内构建一个正交归一的 (u, v) 基。 |
| `triangulate_cap_from_segments` | Geometry — Volume & Collision | `src/geometry/volume.rs:211` | 从穿越平面的边线段三角化出一个平面封顶（环查找 + 扇形三角化）。 |
| `clip_mesh_by_plane_with_cap` | Geometry — Volume & Collision | `src/geometry/volume.rs:352` | 用一个平面裁剪网格，并对产生的开口进行封顶。 |
| `clip_mesh_by_bbox` | Geometry — Volume & Collision | `src/geometry/volume.rs:403` | 通过六次连续的平面裁剪，将网格裁剪到一个轴对齐包围盒内。 |
| `particle_volume_in_bbox` | Geometry — Volume & Collision | `src/geometry/volume.rs:424` | 网格裁剪到一个包围盒后的体积。 |
| `volume_fraction_in_bbox` | Geometry — Volume & Collision | `src/geometry/volume.rs:437` | 单个网格在一个包围盒内的体积分数。 |
| `volume_fraction_of_meshes_in_bbox` | Geometry — Volume & Collision | `src/geometry/volume.rs:450` | 多个网格在一个包围盒内的总体积分数（并行计算）。 |
| `to_parry_trimesh` | Geometry — Volume & Collision | `src/geometry/collision.rs:29` | 将一个 `Mesh` 转换为 parry3d 的 `TriMesh`。 |
| `trimesh_contains_point` | Geometry — Volume & Collision | `src/geometry/collision.rs:61` | 借助形状的层次包围体，以射线奇偶判定点是否位于实体内部。 |
| `mesh_surfaces_intersect_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:99` | 给定预先构建的包围盒/形状，精确判定两个网格表面是否相交。 |
| `mesh_solids_nested_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:150` | 判定两个闭合实体中是否有一个整体位于另一个内部。 |
| `mesh_collision_exact_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:196` | 判定两个网格实体是否重叠：表面相交，或一个包含另一个。 |
| `mesh_distance_exact_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:214` | 在给定预先构建的包围盒/形状的情况下，进行经包围盒过滤的精确距离查询。 |
| `mesh_closer_than_prepared` | Geometry — Volume & Collision | `src/geometry/collision.rs:267` | 带筛查的 `距离 < 间隙` 判定（双 BVH 余量筛查后再算精确距离）。 |
| `mesh_collision_exact` | Geometry — Volume & Collision | `src/geometry/collision.rs:402` | 便捷封装：构建包围盒/形状后测试碰撞。 |
| `mesh_distance_exact` | Geometry — Volume & Collision | `src/geometry/collision.rs:411` | 便捷封装：构建包围盒/形状后计算距离。 |
| `generate_periodic_ghosts` | Geometry — Volume & Collision | `src/geometry/collision.rs:425` | 为周期边界碰撞生成一个网格经平移的镜像副本。 |
| `simulate_forging_ffd` | Geometry — Volume & Collision | `src/geometry/forging.rs:10` | 带侧向鼓凸的简单 Z 轴自由变形压缩。 |
| `simulate_forging_ffd_with_tracking` | Geometry — Volume & Collision | `src/geometry/forging.rs:44` | 带孔隙致密化和感兴趣区域包围盒跟踪、轴向可配置的自由变形锻造。 |
| `GpuContext` | GPU | `src/gpu/context.rs:42` | GPU 初始化成功后持有适配器名称与缓冲区大小能力信息。 |
| `GpuContext::caps` | GPU | `src/gpu/context.rs:62` | 返回描述该 GPU 上下文的 `BackendCaps`。 |
| `GpuInitError` | GPU | `src/gpu/context.rs:73` | 包装 GPU 初始化失败信息的错误类型。 |
| `GpuInitError`（`Display` 实现） | GPU | `src/gpu/context.rs:22` | 格式化错误信息。 |
| `try_init_gpu` | GPU | `src/gpu/context.rs:238` | 探测一个 wgpu 适配器/设备并返回一个 `GpuContext`；供 `compute::policy::select_backend` 使用。 |
| `GpuS2Pipeline` | GPU | `src/gpu/s2.rs:25` | 用于蒙特卡洛 S2 两点相关函数的 GPU 流水线状态。 |
| `build_triangle_buffer`（s2.rs） | GPU | `src/gpu/s2.rs:29` | 为 S2 蒙特卡洛流水线构建归一化的 `f32` 三角形位置缓冲区。 |
| `pack_params` | GPU | `src/gpu/s2.rs:94` | 将蒙特卡洛 S2 着色器参数打包为与 WGSL `Params` 布局匹配的字节缓冲区。 |
| `dispatch_plan` | GPU | `src/gpu/s2.rs:144` | Validate logical MC ids, partial buffers and two-dimensional dispatch. |
| `check_buffer_size` | GPU | `src/gpu/s2.rs:168` | Check single-buffer and storage limits. |
| `check_mesh_capacity` | GPU | `src/gpu/s2.rs:178` | Check triangle count and upload capacity. |
| `scoped` | GPU | `src/gpu/runtime.rs:102` | Capture scoped GPU errors and balance all scopes. |
| `ScopeDepth` (`Drop` impl) | GPU | `src/gpu/runtime.rs` | 递减线程局部错误作用域嵌套深度（含 unwind）。 |
| `read_u32` | GPU | `src/gpu/runtime.rs:137` | Check mapping completion before copying and unmapping u32 readback. |
| `GpuS2Pipeline::new` | GPU | `src/gpu/s2.rs:236` | 初始化 wgpu 设备和蒙特卡洛 S2 计算流水线。 |
| `GpuS2Pipeline::update_mesh` | GPU | `src/gpu/s2.rs:480` | 为新网格重新上传三角形数据，而无需重建流水线。 |
| `GpuS2Pipeline::upload_stats` | GPU | `src/gpu/s2.rs:561` | 返回完整/部分/未变更的上传次数与字节数。 |
| `GpuUploadStats` | GPU | `src/gpu/s2.rs:13` | 单个 MC 流水线的三角形缓冲区上传流量计数器。 |
| `changed_face_runs` | GPU | `src/gpu/s2.rs:200` | 将驻留的三角形位与新位做差，合并为连续的面片段，或返回 `None` 表示整体写入。 |
| `triangle_usage` | GPU | `src/gpu/s2.rs:189` | 三角形存储用途标志（storage、copy dst/src）。 |
| `GpuS2Pipeline::ensure_output_capacity` | GPU | `src/gpu/s2.rs:575` | 若调用次数超过当前容量，则扩容输出缓冲区。 |
| `GpuS2Pipeline::calculate_s2_gpu` | GPU | `src/gpu/s2.rs:630` | 为所有半径分派蒙特卡洛 S2 内核并回读结果。 |
| `GpuS2Pipeline::calculate_s2_gpu_seeded` | GPU | `src/gpu/s2.rs:640` | 带可选种子（折叠为内核 32 位种子）的 `calculate_s2_gpu`。 |
| `OffsetEntry` | GPU | `src/gpu/s2_shell.rs:8` | 与 WGSL 布局相匹配的打包 `(radius_idx, dx, dy, dz)` 球壳偏移记录。 |
| `point_inside` (s2_monte_carlo.wgsl) | GPU | `src/gpu/shaders/s2_monte_carlo.wgsl` | 认证奇偶性，返回 0/1/不确定（精确 bbox 排除、证明互异命中）。 |
| `point_inside_overflow` (s2_monte_carlo.wgsl) | GPU | `src/gpu/shaders/s2_monte_carlo.wgsl` | 认证的超 64 命中恢复，证明每个间隔超过 CPU 去重带。 |
| `point_inside` (voxelize.wgsl) | GPU | `src/gpu/shaders/voxelize.wgsl` | 认证奇偶性，返回 0/1/不确定（精确 bbox 排除、证明互异命中）。 |
| `point_inside_overflow` (voxelize.wgsl) | GPU | `src/gpu/shaders/voxelize.wgsl` | 认证的超 64 命中恢复，证明每个间隔超过 CPU 去重带。 |
| `cert_ray_triangle` / `cert_triangle` / `cert_ge` / `cert_ratio_err` / `max3`（MC 与体素着色器） | GPU | `src/gpu/shaders/*.wgsl` | 带前向误差界的 Moller-Trumbore，将每个 CPU 阈值判为真/假/未知。 |
| `record_uncertain` (s2_monte_carlo.wgsl) | GPU | `src/gpu/shaders/s2_monte_carlo.wgsl` | 将（逻辑 id、精确 p、精确 q）追加到不确定列表。 |
| `AdapterClass` / `classify_adapter` | GPU | `src/gpu/context.rs` | 区分软件适配器（CPU 设备类型或已知软件光栅化器名：llvmpipe、lavapipe、SwiftShader、softpipe、Microsoft Basic Render）与硬件适配器。 |
| `GpuContext::adapter_class` / `GpuContext::describe` | GPU | `src/gpu/context.rs` | 探测到的适配器类别与一行 `name= backend= class=` 描述。 |
| `GpuTransferStats` / `gpu_transfer_stats` | GPU | `src/gpu/runtime.rs` | 进程级上传字节/次数、回读字节/次数、阻塞等待回读的时间（执行加传输，不是内核时间）与设备初始化时间；`describe()` 即 `main` 在任何 GPU 运行后打印的 `[Timing] gpu ...` 行。 |
| `CountedWrite::write_counted` | GPU | `src/gpu/runtime.rs:72` | 会计数的 `queue.write_buffer`；crate 内所有 GPU 上传都经过它。 |
| `GpuCertificationStats`（含 `recompute_ratio`、`describe`、`accumulate`） | GPU | `src/gpu/certify.rs` | 累计认证计数与 CPU 重算比例。 |
| `CertReference`（含 `new`、`params_tail`、`classify`） | GPU | `src/gpu/certify.rs` | 原点平移的 f64 CPU 参考与精确 f32 提前排除界。 |
| `f32_at_least` / `f32_at_most` | GPU | `src/gpu/certify.rs` | 定向 f64→f32 舍入。 |
| `triangle_constants` / `TRI_CONST_FLOATS` | GPU | `src/gpu/certify.rs` | 主机预计算的、与查询无关的认证测试项，每个三角形 16 个 f32（`a, m, e1, es, e2, eps_det, h, det`），对应固定射线方向。 |
| `GpuS2Pipeline::certification_stats` | GPU | `src/gpu/s2.rs:566` | MC 累计认证计数。 |
| `GpuS2Pipeline::dispatch_batch` | GPU | `src/gpu/s2.rs:852` | dispatch 一个半径批次并读取不确定计数器。 |
| `GpuS2Pipeline::resolve_uncertain` | GPU | `src/gpu/s2.rs:923` | 在精确 GPU 点上 CPU 重算不确定样本。 |
| `uncertain_buffers` (s2.rs) | GPU | `src/gpu/s2.rs` | 分配 MC 不确定列表及 staging。 |
| `GpuVoxelPipeline::certification_stats` | GPU | `src/gpu/voxel.rs:629` | 体素累计认证计数。 |
| `GpuVoxelPipeline::dispatch_voxels` | GPU | `src/gpu/voxel.rs:521` | dispatch 体素化（及归约）并读取不确定计数器。 |
| `GpuVoxelPipeline::new_with_shader` | GPU | `src/gpu/voxel.rs:117` | 由给定 WGSL 构造。 |
| `voxel_center` / `voxel_uncertain_buffers` / `occupancy_usage` | GPU | `src/gpu/voxel.rs` | 精确 f32 单元中心、体素列表分配、可修补占据场用途。 |
| `mc_uncertain_bytes` | Compute | `src/compute/mc_memory.rs:13` | MC 不确定列表字节数。 |
| `voxel_uncertain_entries` / `exact_cert_bytes` | Compute | `src/compute/exact_memory.rs` | 规划体素不确定列表容量及逻辑字节。 |
| `OptimizeS2::gpu_certification_summary` | Pipeline | `src/pipeline/optimize_execution.rs:236` | 描述共享 GPU MC 认证计数。 |
| `GpuShellS2Pipeline` | GPU | `src/gpu/s2_shell.rs:22` | 用于精确球壳配对 S2 计算的 GPU 流水线状态。 |
| `build_offset_buffer` | GPU | `src/gpu/s2_shell.rs:48` | 将 `(radius_idx, [dx,dy,dz])` 元组转换为 `OffsetEntry` 记录。 |
| `GpuShellS2Pipeline::new` | GPU | `src/gpu/s2_shell.rs:74` | 初始化 wgpu 设备和球壳 S2 计算流水线。 |
| `GpuShellS2Pipeline::compute_s2_shell` | GPU | `src/gpu/s2_shell.rs:383` | 在一个占用网格上分派精确的球壳配对计数并回读 S2(r)。 |
| `GpuVoxelPipeline` | GPU | `src/gpu/voxel.rs:7` | 用于网格体素化的 GPU 流水线状态。 |
| `build_triangle_buffer`（voxel.rs） | GPU | `src/gpu/voxel.rs:17` | 为体素化流水线构建归一化的 `f32` 三角形位置缓冲区（与 `s2.rs` 中的是独立副本）。 |
| `pack_params`（voxel.rs） | GPU | `src/gpu/voxel.rs` | 序列化 80 字节 voxel 参数：射线从字节 32 开始，认证尾部从字节 48 开始。 |
| `GpuVoxelPipeline::new` | GPU | `src/gpu/voxel.rs:112` | 初始化 wgpu 设备和体素化计算流水线。 |
| `GpuVoxelPipeline::voxelize` | GPU | `src/gpu/voxel.rs:285` | 分派光线投射体素化并回读占用网格。 |
| `GpuVolumeTransformPipeline` | GPU | `src/gpu/volume_transform.rs:20` | 用于体数据旋转裁剪的 GPU 流水线状态。 |
| `GpuVolumeTransformPipeline::new` | GPU | `src/gpu/volume_transform.rs:40` | 初始化 wgpu 设备和体数据变换计算流水线。 |
| `GpuVolumeTransformPipeline::rotate_and_crop` | GPU | `src/gpu/volume_transform.rs:170` | 分派旋转/裁剪/重采样内核并回读变换后的体数据。 |
| `parse_ascii_vertex` | I/O | `src/io/stl.rs:43` | 将一行 ASCII STL 的 `vertex x y z` 解析为一个 `Vec3`。 |
| `quantize_key` | I/O | `src/io/stl.rs:55` | 将一个顶点量化为固定精度的整数键，用于容差去重。 |
| `WeldMap` | I/O | `src/io/stl.rs:10` | 顶点焊接表类型（量化键到首个索引），使用非 SipHash 的快速哈希；从不迭代。 |
| `WeldHasher` | I/O | `src/io/stl.rs:15` | 用于量化顶点键的乘法-异或哈希，带 64 位终结混合。 |
| `dedup_vertex` | I/O | `src/io/stl.rs:65` | 通过量化键查找，对某个顶点与已有列表进行去重比对。 |
| `parse_f32_le` | I/O | `src/io/stl.rs:141` | 解析小端序的 `f32` 字节并向上转换为 `f64`。 |
| `parse_binary_stl` | I/O | `src/io/stl.rs:152` | 将二进制 STL 字节解析为一个顶点已去重的 `Mesh`。 |
| `looks_ascii_stl` | I/O | `src/io/stl.rs:202` | 启发式地检测字节内容是否为 ASCII STL。 |
| `load_stl` | I/O | `src/io/stl.rs:221` | 加载一个 STL 文件，自动检测 ASCII/二进制格式。 |
| `load_folder_stls` | I/O | `src/io/stl.rs:255` | 加载一个文件夹中的所有 STL 文件。 |
| `load_stl_or_merge_folder` | I/O | `src/io/stl.rs:282` | 加载单个 STL 文件，或将目录中所有 STL 合并为一个网格。 |
| `save_stl` | I/O | `src/io/stl.rs:311` | 将一个网格保存为二进制 STL 文件。 |
| `collect_sorted_files` | I/O | `src/io/volume.rs:230` | 收集文件夹中的常规文件，按名称排序，可选按扩展名过滤。 |
| `resolve_slice_range` | I/O | `src/io/volume.rs:258` | 从起止索引解析出一个闭区间切片范围，将 `-1` 视为“从起始处”/“到结尾处”。 |
| `decode_raw_slice` | I/O | `src/io/volume.rs:287` | 根据位深度、符号和字节序，将一个原始图像切片解码为 `i64` 值。 |
| `load_raw_folder` | I/O | `src/io/volume.rs:334` | 按序加载 RAW 切片，检查尺寸、有界解码并一次预留最终输出容量。 |
| `Voxel` | I/O | `src/io/volume.rs:27` | 带类型体数据的样本 trait。 |
| `AnyVolume` | I/O | `src/io/volume.rs:70` | 以文件自身样本类型加载的体数据。 |
| `load_raw_folder_typed` | I/O | `src/io/volume.rs:344` | 保持样本类型的 RAW 文件夹加载。 |
| `load_tiff_or_folder_typed_with_range` | I/O | `src/io/volume.rs:521` | 保持样本类型的 TIFF 加载。 |
| `CropPipeline::crop_typed` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:1390` | 加载后的裁剪各阶段，按样本类型单态化。 |
| `narrow_sample` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:733` | 把重采样值写回输入类型（必定可容纳）。 |
| `tiff_decoding_to_i64` | I/O | `src/io/volume.rs:299` | 将一个 TIFF `DecodingResult` 转换为 `Vec<i64>` 缓冲区及其数值类型。 |
| `load_tiff_file_with_range` | I/O | `src/io/volume.rs:425` | 在一个闭区间页范围内，将多页 TIFF 文件加载为 `Volume3D`。 |
| `load_tiff_file` | I/O | `src/io/volume.rs:486` | 将一个 TIFF 文件（所有页）加载为 `Volume3D`。 |
| `is_tiff_path` | I/O | `src/io/volume.rs:491` | 检查一个路径是否具有 `.tif`/`.tiff` 扩展名。 |
| `load_tiff_or_folder` | I/O | `src/io/volume.rs:501` | 从一个文件或文件夹（所有页/切片）加载 TIFF 体数据。 |
| `load_tiff_or_folder_with_range` | I/O | `src/io/volume.rs:511` | 在一个闭区间切片范围内，从文件或文件夹加载 TIFF 体数据。 |
| `write_tiff_slice` | I/O | `src/io/volume.rs:583` | 将体数据的一个 z 切片写入 TIFF 编码器的一页中。 |
| `save_tiff_or_folder_with_ext` | I/O | `src/io/volume.rs:734` | 将 `Volume3D` 保存为一个多页 TIFF 文件或一个逐切片 TIFF 文件夹，并可配置扩展名。 |
| `save_tiff_or_folder` | I/O | `src/io/volume.rs:799` | 使用默认的 `.tiff` 扩展名，将 `Volume3D` 保存为 TIFF 文件或切片序列文件夹。 |
| `Pipeline::run`（trait） | Pipeline — Core | `src/pipeline/mod.rs:17` | 每个流水线结构体实现的 trait 方法，用于端到端执行。 |
| `PlacementPipeline` | Pipeline — Core | `src/pipeline/placement.rs:39` | 持有已校验 `ResolvedPlacement` 的流水线结构体。 |
| `seeded_rng` | Pipeline — Core | `src/pipeline/rng.rs:13` | 构建带种子运行所使用的 ChaCha12 随机流。 |
| `u01` | Pipeline — Core | `src/pipeline/rng.rs:32` | 唯一的均匀分布原语：一次抽取，落在 `[0, 1)`。 |
| `uniform_range` | Pipeline — Core | `src/pipeline/rng.rs:45` | 在 `[lo, hi)` 上抽取一个均匀值；退化区间返回 `lo`。 |
| `uniform_index` | Pipeline — Core | `src/pipeline/rng.rs:62` | 从 `0..n` 中均匀抽取一个下标。 |
| `create_progress_bar` | Pipeline — Core | `src/pipeline/mod.rs:53` | 用给定的模板和填充字符构建一个感知 tty 的 indicatif 进度条。 |
| `run_in_cpu_pool` | Pipeline — Core | `src/pipeline/mod.rs:37` | 在按 `cpu_max`（缺省/-1：全部 worker）确定大小的专用 Rayon 池中运行；forge 与 scale 使用，使所有并行段共享一个预算。 |
| `RotationMode`（枚举） | Pipeline — Core | `src/pipeline/rotation.rs:6` | 表示不旋转、固定轴或随机轴。 |
| `parse_rotation_mode` | Pipeline — Core | `src/pipeline/rotation.rs:17` | 将 `none/x/y/z/vector/any` 配置字符串解析为一个 `RotationMode`。 |
| `sample_rotation_axis` | Pipeline — Core | `src/pipeline/rotation.rs:56` | 为给定的 `RotationMode` 抽取一个具体的旋转轴向量。 |
| `ScalePipeline`（结构体） | Pipeline — Core | `src/pipeline/scale.rs:8` | 持有缩放流水线所需的 `ScaleConfig`。 |
| `ScalePipeline::run` | Pipeline — Core | `src/pipeline/scale.rs:116` | 加载一个 STL，应用单位换算/系数缩放，可选修正朝向，保存输出。 |
| `ForgePipeline`（结构体） | Pipeline — Core | `src/pipeline/forge.rs:12` | 持有自由变形锻造流水线所需的 `ForgingConfig`。 |
| `ForgePipeline::parse_roi_bbox` | Pipeline — Core | `src/pipeline/forge.rs:18` | 从配置中解析一个可选的 6 元素感兴趣区域包围盒。 |
| `ForgePipeline::parse_compression_axis` | Pipeline — Core | `src/pipeline/forge.rs:37` | 将压缩轴字符串（`x`/`y`/`z`）解析为一个索引和标签。 |
| `ForgePipeline::run` | Pipeline — Core | `src/pipeline/forge.rs:259` | 运行基于自由变形的压缩/锻造，跟踪感兴趣区域，写出锻造后的 STL 和一份文本报告。 |
| `MeasurePipeline`（结构体） | Pipeline — Core | `src/pipeline/measure.rs:12` | 持有 S2/体积分数测量流水线所需的 `MeasurementConfig`。 |
| `MeasurePipeline::parse_optional_bbox` | Pipeline — Core | `src/pipeline/measure.rs:18` | 从配置中解析一个可选的包围盒（3 元素尺寸或 6 元素 min/max）。 |
| `MeasurePipeline::l2_error` | Pipeline — Core | `src/pipeline/measure.rs:27` | 计算两个 S2 值向量在其公共前缀长度上的 L2 距离。 |
| `MeasurePipeline::run` | Pipeline — Core | `src/pipeline/measure.rs:49` | 加载一个 STL，计算体积分数和 S2 相关函数（精确法/蒙特卡洛法/both，CPU 或 GPU），写出一份报告。 |
| `CropPipeline`（结构体） | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:14` | 持有裁剪流水线所需的 `CropConfig`。 |
| `InterpolationMode`（枚举） | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:19` | 旋转+裁剪过程中使用的最近邻 vs. 三线性重采样模式。 |
| `parse_byte_order` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:34` | 将 `little`/`big`（或 `le`/`be`）解析为一个 `ByteOrder`。 |
| `parse_interpolation_mode` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:50` | 将 `nearest`/`trilinear` 解析为一个 `InterpolationMode`，默认使用三线性插值。 |
| `load_input_volume` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:71` | 按配置从原始文件夹或 TIFF/TIFF 文件夹加载输入 CT 体数据。 |
| `voxel_index` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:105` | 计算 `(x, y, z)` 体素坐标对应的扁平数据索引。 |
| `sample_voxel_or_background` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:110` | 在整数坐标处读取一个体素，若越界则返回背景值。 |
| `sample_nearest` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:137` | 在分数源坐标处进行最近邻采样。 |
| `sample_trilinear` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:145` | 在分数源坐标处进行三线性插值采样。 |
| `stabilize_bound` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:178` | 将接近整数的浮点数在给定误差范围内锁定为其确切整数值。 |
| `float_bounds_to_inclusive_i64` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:188` | 将浮点数的 min/max 边界转换为一个闭区间整数 `[start, end]` 范围。 |
| `boundary_non_bg_ratio` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:201` | 给定厚度的边界壳层内非背景体素所占的比例。 |
| `infer_trim_pixels` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:242` | 根据边界伪影强度启发式地推断 0/1/2 像素的边缘裁剪量。 |
| `resolve_trim_pixels` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:260` | 从配置中解析出有效的边缘裁剪像素数，支持 `-1` 表示自动。 |
| `trim_volume_border` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:287` | 从体数据的 XY 面裁去固定数量的边界体素。 |
| `detect_background_mode` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:338` | 将体数据边界上的众数体素值检测为背景值。 |
| `estimate_pca_bbox` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:385` | 计算 PCA 旋转、质心以及旋转坐标系下的前景包围盒。 |
| `MomentState` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:423` | 运行中的计数、均值与中心化二阶矩。 |
| `MomentState::from_row` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:438` | 单个前景行段的精确矩。 |
| `MomentState::merge` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:448` | 矩状态的 Chan 并行合并。 |
| `pca_frame` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:477` | 排序、定号、右手系且近重根特征空间取规范基的 PCA 坐标系。 |
| `projected_bounds` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:549` | 固定分块求旋转坐标系前景边界。 |
| `foreground_row_blocks` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:590` | 按连续行段的固定分块扫描。 |
| `estimate_pca_bbox_three_pass` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:564` | 仅测试使用的原三遍 PCA oracle。 |
| `rotate_and_crop` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:743` | CPU 上基于 rayon 并行的体数据旋转裁剪，输出为轴对齐结果。 |
| `rotate_and_crop_gpu` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:1137` | 按预算规划、按输出分块的 GPU 旋转裁剪（`gpu` 特性）。 |
| `CropSourceBlock` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:824` | 单个输出块可读取的已裁剪源子块。 |
| `CropTilePlan` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:853` | 块形状、块数、保留最大值与 GPU 峰值字节。 |
| `CropTilePlanError` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:865` | 规划拒绝原因及所需字节的可选下界。 |
| `crop_tile_source_block` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:877` | 块角点的源 AABB，加插值 halo 与 f32 余量。 |
| `crop_gpu_peak_bytes` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:926` | 保留块/输出、上传、staging、参数和守卫的逻辑 GPU 峰值。 |
| `for_each_crop_tile` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:936` | 按 z、y、x 顺序遍历输出块。 |
| `evaluate_crop_tiling` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:963` | 检查某块形状是否满足预算与设备缓冲上限。 |
| `plan_crop_gpu_tiles` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:1029` | 满足预算与上限的最大 z 板/行/x 段分块。 |
| `TransformTile` | GPU | `src/gpu/volume_transform.rs:11` | 输出块及其上传源子块的描述。 |
| `GpuVolumeTransformPipeline::device_limits` | GPU | `src/gpu/volume_transform.rs:197` | 限制每块缓冲的设备上限。 |
| `GpuVolumeTransformPipeline::reserve_capacity` | GPU | `src/gpu/volume_transform.rs:207` | 把源和输出/staging 缓冲预留到计划最大值。 |
| `GpuVolumeTransformPipeline::transform_tile` | GPU | `src/gpu/volume_transform.rs:229` | 用 halo 源子块按单次 dispatch 算术变换一个输出块，并带 halo 守卫。 |
| `GpuVolumeTransformPipeline::resize_source_buffer` | GPU | `src/gpu/volume_transform.rs:388` | 替换保留的源子块缓冲。 |
| `CropPipeline::run` | Pipeline — Crop & Split-Filter | `src/pipeline/crop.rs:1347` | 编排加载 → 背景检测 → PCA 包围盒 → 旋转+裁剪（GPU 或 CPU） → 边缘裁剪 → 保存 TIFF 的整个流程。 |
| `SplitFilterPipeline`（结构体） | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:13` | 持有拆分过滤流水线所需的 `SplitFilterConfig`。 |
| `VolumeStats`（结构体） | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:18` | 保留颗粒体积的最小/最大/均值/中位数摘要。 |
| `volume_stats_for_kept` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:31` | 对 `keep` 标志为 true 的颗粒计算 `VolumeStats`。 |
| `count_kept` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:59` | 统计一个 `keep` 布尔切片中 `true` 项的数量。 |
| `report_step` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:64` | 为某个过滤步骤追加一行前/后/移除数量的摘要。 |
| `append_volume_histogram` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:76` | 追加一份体积值的单一文本直方图。 |
| `append_volume_histogram_comparison` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:124` | 追加一份体积值前/后并排对比的文本直方图。 |
| `normal_cdf` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:207` | 标准正态分布 CDF，通过 `erf_approx` 计算。 |
| `erf_approx` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:213` | Abramowitz & Stegun 7.1.26 误差函数近似公式。 |
| `apply_lognormal_rebalance` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:230` | 相对于拟合的对数正态分布，从过度代表的对数体积分箱中剔除多余颗粒。 |
| `SplitFilterPipeline::run` | Pipeline — Crop & Split-Filter | `src/pipeline/split_filter.rs:341` | 编排拆分 → 长宽比/锐度/体积过滤 → 保存 STL → 生成报告的整个流程。 |
| `OptimizePipeline` | Pipeline — Optimize | `src/pipeline/optimize.rs:29` | 管线配置与有界执行入口。 |
| `ParticlePrepared` | Pipeline — Optimize | `src/pipeline/optimize.rs:34` | 缓存网格、包围盒与碰撞形状。 |
| `IslandResult` | Pipeline — Optimize | `src/pipeline/optimize.rs:41` | 最佳几何/loss/S2 快照与候选阶段计时。 |
| `GlobalBest` | Pipeline — Optimize | `src/pipeline/optimize.rs:47` | 由互斥锁保护的完整几何/loss/S2 迁移快照。 |
| `prepare_particle` | Pipeline — Optimize | `src/pipeline/optimize.rs:70` | 为单个颗粒准备碰撞查询结构。 |
| `format_s2_series` | Pipeline — Optimize | `src/pipeline/optimize.rs:139` | 将曲线格式化为六位小数。 |
| `push_history_s2` | Pipeline — Optimize | `src/pipeline/optimize.rs:148` | 向历史记录追加带标签的曲线。 |
| `prune_progress_message` | Pipeline — Optimize | `src/pipeline/optimize.rs:153` | 格式化剪枝 loss、VF 与颗粒数。 |
| `selective_prune_to_target_vf` | Pipeline — Optimize | `src/pipeline/optimize.rs:165` | 在当前线程池内使用统一 S2 定义进行剪枝。 |
| `run_sa_island` | Pipeline — Optimize | `src/pipeline/optimize.rs:359` | 用固定求值器和完整迁移快照运行单岛 SA。 |
| `stage_rng` / `fixed_eval_seed` | Pipeline — Optimize | `src/pipeline/optimize.rs` | 由（`optimization.seed`，阶段）固定、或由 `thread_rng` 播种的逐阶段 ChaCha12 随机流；target/input/final 的一次性 S2 种子。 |
| `OptimizePipeline::run` | Pipeline — Optimize | `src/pipeline/optimize.rs:842` | 将全部 optimize 阶段安装到一个按配置创建的 Rayon 池。 |
| `OptimizePipeline::run_in_pool` | Pipeline — Optimize | `src/pipeline/optimize.rs:872` | 解析执行策略、加载准备、剪枝、分批运行岛并复核保存最佳结果。 |
| `S2Method` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:13` | 内部 voxel_exact、voxel_mc 与 mesh_mc 三种定义。 |
| `S2Method::resolve` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:21` | 保留现有 exact/非 exact 与 pitch 路由语义。 |
| `S2Method::name` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:32` | 返回诊断使用的实际方法名。 |
| `resolve_mode` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:42` | 环境变量覆盖 YAML，拒绝非法值。 |
| `select_s2_backend` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:58` | GPU 探测前检查方法、CPU/auto 与容量条件，并执行回退策略。 |
| `OptimizeS2` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:142` | 每次运行固定的方法、pitch 与可选共享 GPU 求值器。 |
| `OptimizeS2::new` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:158` | 一次解析执行策略，最多初始化一个持久 GPU MC 实例。 |
| `OptimizeS2::evaluate` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:248` | 一致地计算各阶段 S2；串行使用 GPU 缓冲，VF 计算前释放锁。 |
| `run_island_batches` | Pipeline — Optimize | `src/pipeline/optimize_execution.rs:346` | 按当前 Rayon worker 数限制分批执行，保留岛顺序。 |
| `PHASE_MATRIX` | Pipeline — Packing | `src/pipeline/placement_labels.rs:15` | 标签场中相编码 0。 |
| `VoxelLabelsHeader` | Pipeline — Packing | `src/pipeline/placement_labels.rs:24` | 标签体数据的说明：间距、原点、排布与相表。 |
| `PhaseLabel` | Pipeline — Packing | `src/pipeline/placement_labels.rs:41` | 一个相编码及其名称。 |
| `write_voxel_labels` | Pipeline — Packing | `src/pipeline/placement_labels.rs:60` | 写出三相标签场与逐体素颗粒标识场。 |
| `particle_at` | Pipeline — Packing | `src/pipeline/placement_labels.rs:306` | 查找包含某点的已放置颗粒。 |
| `point_in_particle` | Pipeline — Packing | `src/pipeline/placement_labels.rs:318` | 对单个颗粒网格做射线奇偶包含判定。 |
| `VoidReport` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:278` | 运行如何处理冻结孔隙，以及如何度量它。 |
| `build_void_report` | Pipeline — Packing | `src/pipeline/placement.rs:1327` | 为报告描述冻结孔隙，含其体积计算方法。 |
| `PlacementPipeline` | Pipeline — Packing | `src/pipeline/placement.rs:39` | 持有已校验 `ResolvedPlacement` 的流水线结构体。 |
| `PlacementOutcome` | Pipeline — Packing | `src/pipeline/placement.rs:62` | 一次完整运行的产出，供进程内调用方使用。 |
| `run_placement` | Pipeline — Packing | `src/pipeline/placement.rs:77` | 在按配置创建的专用 Rayon 线程池中运行引擎并写出全部输出。 |
| `with_placement_pool` | Pipeline — Packing | `src/pipeline/placement.rs:82` | 为一次操作创建并安装专用 Rayon 线程池，传播创建及执行错误。 |
| `run_placement_in_pool` | Pipeline — Packing | `src/pipeline/placement.rs:91` | 在当前线程池内执行所有 placement 阶段，并记录实际 worker 数。 |
| `resolve_threads` | Pipeline — Packing | `src/pipeline/placement.rs:282` | 把线程设置换算为至少为 1 的工作线程数。 |
| `EngineState` | Pipeline — Packing | `src/pipeline/placement.rs:294` | 放置循环累积的全部状态。 |
| `place_all` | Pipeline — Packing | `src/pipeline/placement.rs:382` | 按顺序尝试每个已规划尺寸，接受放得下的。 |
| `try_place_one` | Pipeline — Packing | `src/pipeline/placement.rs:625` | 在单颗粒尝试预算内尝试放置一个尺寸。 |
| `Proposal` | Pipeline — Packing | `src/pipeline/placement.rs:427` | 一次尝试的随机变量及其后的流位置。 |
| `Evaluation` | Pipeline — Packing | `src/pipeline/placement.rs:446` | 候选的检查结果：拒绝原因，或被接受的候选及其检查结果。 |
| `draw_proposal` | Pipeline — Packing | `src/pipeline/placement.rs:459` | 按固定消费顺序抽取一次尝试的随机变量，并记录流位置。 |
| `evaluate_proposal` | Pipeline — Packing | `src/pipeline/placement.rs:543` | 对未改变的已放置集合运行一个候选的全部检查；只读。 |
| `SPECULATIVE_BATCH_PER_WORKER` / `SERIAL_ATTEMPTS_BEFORE_BATCHING` | Pipeline — Packing | `src/pipeline/placement.rs:407` | 投机批次上限（每 worker 8 个）与开始批处理前的串行尝试数（4），均为实测确定。 |
| `accept` | Pipeline — Packing | `src/pipeline/placement.rs:715` | 把已接受的候选提交进几何与记录。 |
| `run_top_up` | Pipeline — Packing | `src/pipeline/placement.rs:776` | 仅因裁剪而未达标时补抽新批次。 |
| `decide_stop` | Pipeline — Packing | `src/pipeline/placement.rs:843` | 判定运行以四种停止原因中的哪一种结束。 |
| `write_outputs` | Pipeline — Packing | `src/pipeline/placement.rs:959` | 写出几何、逐颗粒记录与尺寸 CSV。 |
| `entity_id` | Pipeline — Packing | `src/pipeline/placement.rs:1104` | 已放置颗粒的稳定标识。 |
| `particle_record` | Pipeline — Packing | `src/pipeline/placement.rs:1109` | 把一个已放置颗粒转为其记录条目。 |
| `size_class_rows` | Pipeline — Packing | `src/pipeline/placement.rs:1157` | 构造逐分组的目标与实际对照行。 |
| `blank_report` | Pipeline — Packing | `src/pipeline/placement.rs:1183` | 放置开始之前的报告初始形态。 |
| `describe_input` | Pipeline — Packing | `src/pipeline/placement.rs:1362` | 为报告描述输入文件及其摘要。 |
| `finish_report` | Pipeline — Packing | `src/pipeline/placement.rs:1381` | 填入运行结束后已知的全部内容。 |
| `summary` (placement.rs) | Pipeline — Packing | `src/pipeline/placement.rs:1427` | 构造供人阅读的 stdout 摘要。 |
| `read_record` | Pipeline — Packing | `src/pipeline/placement.rs:1506` | 读回已写出的逐颗粒记录。 |
| `read_report` | Pipeline — Packing | `src/pipeline/placement.rs:1514` | 读回已写出的运行报告。 |
| `RejectReason` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:28` | 候选放置未被接受的原因；即报告中的键。 |
| `RejectReason::as_str` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:55` | 拒绝原因在报告中的稳定键名。 |
| `PlacedParticle` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:87` | 通过全部检查的颗粒，附带缓存的形状。 |
| `PlacedParticle::volume_in_domain_solid` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:117` | 计入固相的颗粒体积。 |
| `FeasibilityContext` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:123` | 可行性检查所读取的全部内容。 |
| `Candidate` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:147` | 候选放置，附带已预先算好的廉价量。 |
| `Accepted` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:161` | 通过检查过程中顺带算出的结果。 |
| `check_placement` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:192` | 按序运行全部可行性规则，返回拦下它的那一条。 |
| `PAIR_PARALLEL_MIN` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:20` | 需要精确距离的颗粒对达到该数量时，placement 并行计算这些距离；经端到端测量默认为 usize::MAX（串行）。 |
| `pair_needs_exact_test` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:368` | 中心球与包围盒测试，决定邻居是否需要精确颗粒对测试。 |
| `first_pair_rejection` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:396` | 串行相交/嵌套扫描，再对首个失败之前的颗粒对有序并行计算距离；返回值与串行完全一致。 |
| `solid_pair_rejection` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:435` | 单个候选-邻居对的相交检查，其后是嵌套检查。 |
| `retained_depth` | Pipeline — Packing | `src/pipeline/placement_feasibility.rs:470` | 跨界颗粒仍伸入域内的深度。 |
| `ToolRecord` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:15` | 记录与报告中出现的构建身份。 |
| `StopReason` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:53` | 运行可用的四词固定停止原因词表。 |
| `ParticleRecord` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:133` | 记录文件中单个已放置颗粒的条目。 |
| `RecordFile` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:152` | 逐颗粒记录文件的顶层结构。 |
| `conventions` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:173` | 写明读者复原颗粒所需的全部约定。 |
| `ReportFile` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:246` | 运行报告文件的顶层结构。 |
| `SizeClassRow` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:226` | 单个分组的目标、抽取、放置、缺口与补抽计数。 |
| `write_json` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:380` | 把 JSON 值写入磁盘并创建父目录。 |
| `describe_output` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:400` | 为报告清单描述已写出的输出文件。 |
| `write_size_distribution_csv` | Pipeline — Packing | `src/pipeline/placement_outputs.rs:424` | 写出逐尺寸分组的对照 CSV。 |
| `inverse_normal_cdf` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:21` | Wichura AS241 标准正态分位数，误差低于 1e-15。 |
| `poly` (placement_sizes.rs) | Pipeline — Packing | `src/pipeline/placement_sizes.rs:133` | 对最高次在前的系数做 Horner 求值。 |
| `normal_cdf` (placement_sizes.rs) | Pipeline — Packing | `src/pipeline/placement_sizes.rs:142` | 经由互补误差函数计算标准正态 CDF。 |
| `erfc` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:153` | 互补误差函数，用于把截断边界换算成概率。 |
| `SizeDraw` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:175` | 一次抽取的直径，附带其统计分组与抽取序号。 |
| `SizeClass` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:185` | 一个直径区间及其应占的颗粒份额。 |
| `SizeSource` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:192` | 已就绪的目标数量分布：截断对数正态或直方图。 |
| `SizeSource::prepare` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:218` | 准备分布源：读取直方图 CSV 并预先算好截断概率。 |
| `SizeSource::sample` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:272` | 抽取一个直径，恰好消耗一个 u64。 |
| `SizeSource::support` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:309` | 该分布源能产生的最小与最大直径。 |
| `SizeSource::mass_between` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:381` | 目标分布落在两个直径之间的份额。 |
| `build_classes` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:329` | 构造目标与实际对照所用的统计分组。 |
| `build_equal_width` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:355` | 把分布支撑集切成等宽分组并给出各自份额。 |
| `class_for_diameter` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:430` | 查找直径所属分组；最上端边界为闭区间。 |
| `SizePlan` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:449` | 运行打算放置的尺寸集合，在任何放置之前抽定。 |
| `plan_size_multiset` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:473` | 抽取整个尺寸集合，停在离目标更近的那个数量上。 |
| `order_for_placement` | Pipeline — Packing | `src/pipeline/placement_sizes.rs:534` | 把尺寸集合按从大到小排序，或还原为抽取顺序。 |
| `ShapeShell` | Pipeline — Packing | `src/pipeline/placement_library.rs:14` | 一个闭合壳：已度量、已居中、已计算摘要。 |
| `ShapeSource` | Pipeline — Packing | `src/pipeline/placement_library.rs:42` | 构成形状库的源文件，附带摘要与壳数统计。 |
| `RejectedShell` | Pipeline — Packing | `src/pipeline/placement_library.rs:54` | 读入但未保留的壳，以及未保留的原因。 |
| `ShapeLibrary` | Pipeline — Packing | `src/pipeline/placement_library.rs:62` | 运行可抽取的全部形状，以及读入但未保留的部分。 |
| `load_shape_library` | Pipeline — Packing | `src/pipeline/placement_library.rs:95` | 加载、拆分、度量并过滤形状文件。壳层数不少于 32（`LIBRARY_PARALLEL_MIN_SHELLS`）的文件并行准备各壳层，写入按序索引的缓冲后按壳层顺序遍历，因此顺序、拒绝与首个报告的缺陷都与串行扫描相同（§79）。 |
| `filter_reason` | Pipeline — Packing | `src/pipeline/placement_library.rs:259` | 指出某个壳未通过哪条形状库过滤规则。 |
| `shell_geometry_sha256` | Pipeline — Packing | `src/pipeline/placement_library.rs:299` | 对壳的几何计算摘要，使文件重排可被察觉。 |
| `TARGET_BIN_PROBES` | Pipeline — Packing | `src/pipeline/pack.rs:316` | 某个选定分箱在被排除出本轮重新选择之前，可容忍的最大连续放置失败次数。 |
| `PackPipeline` | Pipeline — Packing | `src/pipeline/pack.rs:318` | 包装一个 `PackingConfig` 的流水线结构体；实现了 `Pipeline`。 |
| `CandidateProposal` | Pipeline — Packing | `src/pipeline/pack.rs:323` | 一个抽取出的候选网格及其可选的预计算 `MeshMetrics`。 |
| `validate_sphericity_target` | Pipeline — Packing | `src/pipeline/pack.rs:333` | 在堆积开始前校验 `target_mean_sphericity`/`mean_sphericity_tolerance` 配置。 |
| `check_geometry_filters` | Pipeline — Packing | `src/pipeline/pack.rs:364` | 对候选网格应用已配置的 `min_volume`、`max_aspect_ratio`、`max_sharpness_ratio` 过滤条件。 |
| `PackPipeline::run` | Pipeline — Packing | `src/pipeline/pack.rs:413` | 核心的顺序随机堆积循环，可选带有目标粒径分布和平均球形度导向控制。 |
| `DiameterBin` | Pipeline — Packing | `src/pipeline/pack_targets.rs:8` | 带目标频次的半开（末端分箱为闭）粒径区间。 |
| `DiameterBin::midpoint` | Pipeline — Packing | `src/pipeline/pack_targets.rs:16` | 区间的算术中点。 |
| `TargetDistribution` | Pipeline — Packing | `src/pipeline/pack_targets.rs:22` | 已解析、归一化的目标粒径分布（有序、不重叠的分箱）。 |
| `DistributionState` | Pipeline — Packing | `src/pipeline/pack_targets.rs:27` | 针对某个 `TargetDistribution` 跟踪的可变的单次运行计数器。 |
| `BinChoiceKind` | Pipeline — Packing | `src/pipeline/pack_targets.rs:40` | 分箱选择的 `Natural`（自然）/ `Scaled`（缩放）/ `Fallback`（回退）分类。 |
| `BinChoice` | Pipeline — Packing | `src/pipeline/pack_targets.rs:47` | 所选的分箱索引及其 `BinChoiceKind`。 |
| `SphericityState` | Pipeline — Packing | `src/pipeline/pack_targets.rs:61` | 已接受球形度值的累计和/计数。 |
| `TargetDistribution::state` | Pipeline — Packing | `src/pipeline/pack_targets.rs:68` | 构建一个与分箱数量匹配的、清零的 `DistributionState`。 |
| `TargetDistribution::bin_for_diameter` | Pipeline — Packing | `src/pipeline/pack_targets.rs:81` | 将一个直径映射到其所属的分箱索引。 |
| `TargetDistribution::choose_bin` | Pipeline — Packing | `src/pipeline/pack_targets.rs:98` | 核心分配启发式算法：选取欠账最大的分箱，回退时选取最小全变差距离的分箱。 |
| `TargetDistribution::record_attempt` | Pipeline — Packing | `src/pipeline/pack_targets.rs:165` | 为某个分箱递增尝试计数器。 |
| `TargetDistribution::record_success` | Pipeline — Packing | `src/pipeline/pack_targets.rs:176` | 提交一次成功放置所对应的分箱、种类和缩放系数。 |
| `TargetDistribution::summarize` | Pipeline — Packing | `src/pipeline/pack_targets.rs:212` | 计算最大绝对误差、全变差距离，以及可达到的最佳舍入误差。 |
| `SphericityState::mean` | Pipeline — Packing | `src/pipeline/pack_targets.rs:259` | 已接受值的算术平均球形度。 |
| `SphericityState::projected_error` | Pipeline — Packing | `src/pipeline/pack_targets.rs:272` | 若接受该候选后，均值与目标区间之间的预计距离；用于对候选进行排序/导向。 |
| `SphericityState::record_success` | Pipeline — Packing | `src/pipeline/pack_targets.rs:298` | 将某个候选的球形度提交到运行中的均值统计中。 |
| `load_target_distribution_csv` | Pipeline — Packing | `src/pipeline/pack_targets.rs:309` | 解析并校验一个 `bin[,right],frequency` 格式的 CSV，得到一个 `TargetDistribution`。 |
| `write_distribution_comparison_csv` | Pipeline — Packing | `src/pipeline/pack_targets.rs:495` | 写出 `<output_stem>_diameter_distribution.csv` 目标-实际对比报告。 |
| `parse_csv_f64` | Pipeline — Packing | `src/pipeline/pack_targets.rs:564` | 解析一个必需的有限 CSV 浮点数单元格，附带行/列错误上下文。 |
| `parse_optional_csv_f64` | Pipeline — Packing | `src/pipeline/pack_targets.rs:587` | 解析一个可选的 CSV 浮点数单元格，空白表示“缺失”。 |
| `default_gpu_min_pixels` | Config | `src/config/acceleration.rs:36` | 渲染 GPU 像素阈值的 serde 默认值。 |
| `RenderParams` | Config | `src/config/render.rs:6` | 渲染路径、相机、分辨率、CPU 及加速设置。 |
| `RenderConfig` | Config | `src/config/render.rs:33` | 顶层渲染 YAML 包装。 |
| `default_output_path` (render) | Config | `src/config/render.rs` | 默认输出到 `data/output/rendered.png`。 |
| `default_projection` | Config | `src/config/render.rs:43` | 默认投影为正交投影。 |
| `default_fov_degrees` | Config | `src/config/render.rs:48` | 默认透视视场角为 45 度。 |
| `default_fit_padding` | Config | `src/config/render.rs:53` | 默认取景留白为 0.05。 |
| `default_resolution` | Config | `src/config/render.rs:58` | 默认单个图像维度为 1024。 |
| `RenderedImage` | Core & Compute | `src/types.rs:144` | 自顶行起的 RGBA8 图像容器。 |
| `RenderedImage::new` | Core & Compute | `src/types.rs:153` | 由 RGBA 字节构造图像。 |
| `RenderedImage::filled` | Core & Compute | `src/types.rs:163` | 分配纯色图像。 |
| `select_backend_for_workload` | Core & Compute | `src/compute/policy.rs:46` | 按单位感知的 CPU/GPU/Auto 选择器。 |
| `select_gpu_backend` | Core & Compute | `src/compute/policy.rs:84` | 共享的 GPU 探测/显存保护。 |
| `RenderProjection` | Geometry — Core | `src/geometry/render.rs:11` | 正交/透视投影枚举。 |
| `RenderCameraSpec` | Geometry — Core | `src/geometry/render.rs:17` | 未经验证的相机/取景输入。 |
| `RenderCamera` | Geometry — Core | `src/geometry/render.rs:30` | 已验证的相机基向量/投影数据。 |
| `RenderSettings` | Geometry — Core | `src/geometry/render.rs:45` | 共享的外观设置。 |
| `RenderSettings::default` | Geometry — Core | `src/geometry/render.rs:53` | 白色背景、钢蓝色表面、0.25 环境光。 |
| `parse_render_vec3` | Geometry — Core | `src/geometry/render.rs:68` | 校验有限的三元素向量。 |
| `parse_render_projection` | Geometry — Core | `src/geometry/render.rs:85` | 解析正交/透视的别名。 |
| `normalize_or_err` | Geometry — Core | `src/geometry/render.rs:97` | 归一化非零配置向量。 |
| `build_camera_basis` | Geometry — Core | `src/geometry/render.rs:109` | 构建正交归一的前/右/上轴。 |
| `build_render_camera` | Geometry — Core | `src/geometry/render.rs:133` | 校验并自动取景相机。 |
| `bbox_corners` (render) | Geometry — Core | `src/geometry/render.rs` | 返回包围盒的八个角点。 |
| `RenderCamera::ray_for_pixel` | Geometry — Core | `src/geometry/render.rs:273` | 生成像素中心的世界坐标射线。 |
| `RenderCamera::view_proj_matrix` | Geometry — Core | `src/geometry/render.rs:299` | 构建与 wgpu 兼容的相机矩阵。 |
| `mat4_mul` (render) | Geometry — Core | `src/geometry/render.rs` | 相乘行主序 4x4 矩阵。 |
| `shade_intensity` | Geometry — Core | `src/geometry/render.rs:346` | 计算环境光/漫反射头灯强度。 |
| `shade_channel` | Geometry — Core | `src/geometry/render.rs:358` | 将强度应用于单个 u8 通道。 |
| `render_mesh_cpu` | Geometry — Core | `src/geometry/render.rs:370` | 并行 QBVH 光线投射渲染器。 |
| `sha256_bytes` | I/O | `src/io/hash.rs:13` | 字节切片的 SHA-256，返回小写十六进制。 |
| `sha256_file` | I/O | `src/io/hash.rs:25` | 流式计算文件的 SHA-256，返回十六进制摘要与字节数。 |
| `hex_digest` | I/O | `src/io/hash.rs:42` | 将摘要渲染为小写十六进制。 |
| `save_image` | I/O | `src/io/image.rs:11` | 校验并写出 RGBA8 PNG。 |
| `RenderVertex` | GPU | `src/gpu/render.rs:10` | 打包的位置/平坦法向顶点。 |
| `RenderUniforms` | GPU | `src/gpu/render.rs:17` | 相机/外观 uniform 布局。 |
| `GpuRenderPipeline` | GPU | `src/gpu/render.rs:25` | 离屏渲染状态。 |
| `build_render_vertices` | GPU | `src/gpu/render.rs:39` | 为光栅化展开网格面片。 |
| `to_wgsl_mat4` | GPU | `src/gpu/render.rs:72` | 为 WGSL 转换矩阵布局/精度。 |
| `GpuRenderPipeline::new` | GPU | `src/gpu/render.rs:90` | 创建离屏渲染流水线。 |
| `GpuRenderPipeline::render` | GPU | `src/gpu/render.rs:199` | 光栅化并回读 RGBA8。 |
| `RenderPipeline` | Pipeline — Core | `src/pipeline/render.rs:14` | 持有 `RenderConfig`。 |
| `RenderPipeline::run` | Pipeline — Core | `src/pipeline/render.rs:28` | 执行 STL 到 PNG 的渲染，并带回退。 |
| `ArrayData` | 网格工具 | `src/io/vtu.rs:14` | 带类型的 VTU DataArray 存储（U8/I32/I64/U32/U64/F32/F64），提供拓宽访问器。 |
| `DataArray` | 网格工具 | `src/io/vtu.rs:118` | 带分量数的具名 VTU 数组；提供 `scalar` 便捷构造函数。 |
| `VtuDoc` | 网格工具 | `src/io/vtu.rs:138` | 内存中的契约 VTU（共享点、混合单元、点/单元/场数据）。 |
| `VtuDoc::validate` | 网格工具 | `src/io/vtu.rs:181` | 对偏移量、索引、各类型节点数和数组长度做结构校验。 |
| `VtuEncoding` | 网格工具 | `src/io/vtu.rs:255` | VTU 输出编码：Ascii 或 AppendedRaw（LittleEndian，UInt64 头）。 |
| `save_vtu` | 网格工具 | `src/io/vtu.rs:273` | 将 VtuDoc 写为 VTK XML UnstructuredGrid（ascii 或 appended raw）。 |
| `load_vtu` | 网格工具 | `src/io/vtu.rs:479` | 读取契约 VTU 子集；明确拒绝压缩/base64 文件。 |
| `SetKind` | 网格工具 | `src/geometry/render_scene.rs:8` | 渲染集合成员关系；在重合命中去重中 Face 优先于 Volume。 |
| `RenderScene` | 网格工具 | `src/geometry/render_scene.rs:46` | 提取结果：三角形、线段、标记、取景包围盒。 |
| `SceneFilter` | 网格工具 | `src/geometry/render_scene.rs:57` | 以 AND 组合的单元过滤器（kind/component/region/partition/regime/background/range/bbox/clip）。 |
| `ColorMode` | 网格工具 | `src/geometry/render_scene.rs:72` | 统一色、分类（整数数组）或标量 viridis（浮点数组）着色。 |
| `point_array_cell_value` | 网格工具 | `src/geometry/render_scene.rs:281` | 将点数组归约为每单元一个值（非哨兵点值的均值）以供着色。 |
| `SceneSpec` | 网格工具 | `src/geometry/render_scene.rs:88` | 完整的提取规格（过滤器、颜色、不透明度、叠加、高亮）。 |
| `categorical_color` | 网格工具 | `src/geometry/render_scene.rs:148` | 12 色分类调色板查找；哨兵值映射为灰色。 |
| `scalar_color` | 网格工具 | `src/geometry/render_scene.rs:157` | 在截断的标量范围上的紧凑 viridis 色带。 |
| `build_scene` | 网格工具 | `src/geometry/render_scene.rs:437` | VtuDoc + SceneSpec -> RenderScene（边界面提取、带标签面、曲线、线框）。 |
| `SceneRenderSettings` | 网格工具 | `src/geometry/scene_render.rs:12` | 场景渲染外观；带真实 alpha 支持的 RGBA 背景。 |
| `render_scene_cpu` | 网格工具 | `src/geometry/scene_render.rs:116` | CPU 全命中渲染器，含由前向后透明合成、线叠加与标记。 |
| `named_view` | 网格工具 | `src/geometry/scene_render.rs:343` | 将具名视图预设解析为 (view_direction, up_vector)。 |
| `ViewSpec` | 网格工具 | `src/config/mesh_render.rs:7` | YAML 视图：具名预设或自定义相机块（无标签枚举）。 |
| `FilterSpec` | 网格工具 | `src/config/mesh_render.rs:22` | 映射到 SceneFilter 的 YAML 带 kind 标签过滤器。 |
| `MeshRenderParams` | 网格工具 | `src/config/mesh_render.rs:38` | mesh_render: YAML 块（输入、视图、图像、着色、过滤器、叠加）。 |
| `MeshRenderConfig` | 网格工具 | `src/config/mesh_render.rs:98` | mesh-render 子命令的顶层 YAML 文档。 |
| `MeshRenderPipeline::run` | 网格工具 | `src/pipeline/mesh_render.rs:194` | mesh-render 子命令：加载 VTU、提取场景、每个视图渲染一张 PNG。 |
| `orient2d_3d` | 网格工具 | `src/meshgen/predicates.rs:28` | 最佳条件 2D 投影下的符号精确三角形定向；用于 S0 退化检查。 |
| `ProjectionAxis` / `best_projection_axis` | 网格工具 | `src/meshgen/predicates.rs:54/61` | 最佳条件平面投影所丢弃的轴及其选择器。 |
| `project_to_2d` / `orient2d_axis` / 值与 DD 辅助函数 | 网格工具 | `src/meshgen/predicates.rs:74/83/92/178` | 按指定轴投影并计算精确、f64 permanent 与 DD `orient2d` 值。 |
| `two_sum` / `two_prod` | 网格工具 | `src/meshgen/predicates.rs:111/118` | DD 算术使用的冻结无误差 f64 和/积原语。 |
| `DoubleDouble` 及算术方法 | 网格工具 | `src/meshgen/predicates.rs:125-172` | 仅加/减/乘的 DD 值；精确提升、取负、折叠与零测试。 |
| `DeterminantRatio` 及排序方法 | 网格工具 | `src/meshgen/predicates.rs:192-224` | 用于源边排序的规范 DD 分子/分母比值。 |
| `PrecisionTier` / `EdgeTriPoint` / `CoplanarSegmentPoint` / `ConstructionOutcome` | 网格工具 | `src/meshgen/predicates.rs:229/236/244/254` | 构造精度溯源、C1/C3 结果与已解析/延迟结果枚举。 |
| `orient3d_value_permanent` | 网格工具 | `src/meshgen/predicates.rs:287` | Shewchuk 顺序 f64 行列式及匹配 permanent。 |
| `orient3d_filtered` | 网格工具 | `src/meshgen/predicates.rs:307` | 带精确 robust 回退的认证静态过滤符号。 |
| `orient3d_dd_value` | 网格工具 | `src/meshgen/predicates.rs:372` | 项目符号约定下的 DD orient3d 行列式。 |
| `construct_edge_triangle_intersection` | 网格工具 | `src/meshgen/predicates.rs:434` | 冻结 C1 行列式比值构造，含 f64/DD 升级与 DD 下限延迟。 |
| `construct_coplanar_segment_intersection` | 网格工具 | `src/meshgen/predicates.rs:507` | 冻结 C3 仿射构造；检查并保留两条定义边的 DD 排序比值。 |
| `construct_three_triangle_intersection` | 网格工具 | `src/meshgen/predicates.rs:631` | 冻结局部坐标 C2 Cramer 构造，升级时以 DD 完整重建。 |
| `orient3d` | 网格工具 | `src/meshgen/predicates.rs:843` | 符号精确四面体定向；全项目唯一对 robust 相反约定取负之处。 |
| `tet_signed_volume` / `orient3d_sign_test` | 网格工具 | `src/meshgen/predicates.rs:708/713` | 有符号四面体体积与单位四面体约定夹具。 |
| `verify_with_effective` / `EffectiveInput` / `check_effective` | 网格工具 | `src/meshgen/verify.rs`、`src/pipeline/mesh_verify.rs` | contracts §5.1、计划 LS-3：特征包络档的运行把 `G_eff` 以 `<stem>_effective.stl`（模型单位，`snapshot::sibling_path`）冻结在交付网格旁，并在第 11 阶段文档上写入其 SHA-256（`EffectiveSurfaceSha256`，64 个十六进制字节）与不变量 M1 的焊接量子（`EffectiveWeld`）。由 `mesh_verify.effective_surface:` 提供；`verify_file` 计算其哈希后调用 `verify_with_effective`（`verify_with_options` 即传 None 的版本）。[V13] 在缺失（`V13.effective_missing`）或哈希不符（`V13.effective_mismatch`）时 FAIL，否则逐个材料边界面证明其在 max(2q, `interface_on_surface_frac`×该面最长边) 内贴着它——q 为写入的焊接量子（S8 共面合并允许 2q：合并后面片的顶点与成员三角形各自离种子平面不超过 q），边长比例即精确档包含检查自己的宽度，所以本检查不会比精确 P3 更严（a7a 一面未简化，仅用 2q 时有 37 面不过）（预算 2^20；`effective_faces_on/off`、`effective_off_corner_max`、`effective_off_sag_max`、`effective_off_plc_path_<k>`、`V13.effective_off`、`V13.effective_off_face`）。a1（2.5e-3）：以 q 为界时 4,276 个面中 19 个不过（17 个来自 §7.4 剖分的格胞、2 个来自面片切分扇，顶点都在 3e-9 内）；按推导的 2q 全部 4,276 个在其上，`[V13]` PASS。 |
| `check_reference` | 网格工具 | `src/meshgen/verify.rs` | 独立复核 numerics §6A：特征包络档运行还把 `G_ref`（S2b 之后的状态，模型单位）冻结为 `<stem>_reference.stl` 并写入 `ReferenceSurfaceSha256`；由 `mesh_verify.reference_surface:` 提供。未提供或哈希不符即 FAIL（`V13.reference_missing`、`V13.reference_mismatch`）；提供时逐个有效三角形证明其在 `FidelityDelta` 内贴着参考面，逐个参考三角形证明其在该界内贴着有效面（预算 2^16），全部从文件重新计算，所以简化器的逐面来源记账即使有错也过不了（`V13.reference_bound`、`reference_*_rejected/unknown`）。a1（2.5e-3）：双向全部证明，`[V13]` PASS。 |
| `check_envelope` / `TriIndex::within` | 网格工具 | `src/meshgen/verify.rs` | contracts §5.1 / 计划 LS-3：在特征包络档下（流水线在第 11 阶段文档上写入 `FidelityProfile` = 1 与模型单位的 `FidelityDelta`），[V13] 的精确条目改为 INFO 报告，门槛换成双向证书（`certify_triangle`，预算 4,096）：每个材料边界面对其组件附近的输入，每个整片可见的输入面（在域盒内或盒上、不在盒面平面内、不在任何优先级更高的闭合体内）对其组件附近的边界面。被拒或 UNKNOWN 即 FAIL（`V13.envelope_face`、`V13.envelope_input`）；部分可见的输入面计入 `envelope_inputs_unchecked` 并使本节停在 WARN；声称该档却没有正的界限则 FAIL（`V13.envelope_unstated`）。a1、a4 在 2.5e-3 下所有面与输入面都通过证书，`[V13]` PASS。`[V5]` 仍按输入衡量。 `[V5]` 同样按 profile 判定：特征包络档下界面距离门槛改为 `abs_distance_max <= FidelityDelta`（`V5.interface_off_envelope`），不再是局部边长的 2 %；质心在输入面 δ 带内、与其标签分处两侧的单元不算错标/多标，计入 `side_ambiguous_within_envelope`（a1：105 个）。a1 在 2.5e-3 下只余 `[V4]` WARN。 跨越域盒的输入面先裁到盒内（`clip_to_box`，对六个平面做 Sutherland-Hodgman 并扇形剖分），再对盒内部分做证书（输入面的验证预算为 2^20：a7a 宽 0.56 的板面对 0.01 的网格面在 4,096 下判不出）；只有部分在更高优先级实体内的输入面仍计入 `envelope_inputs_unchecked`（a12：0 个）。 反向检查把带标记的界面面也算作覆盖（a16 重合立方体、a14b 片体：FAIL → PASS），并像精确检查那样排除埋在自身组件并集内的输入面（整片埋入：不期望；部分埋入：未检查）。 |
| `input_forced_tets` | 网格工具 | `src/meshgen/verify.rs` | 决定 D-7：只在“声明曲线边且两侧为界面面”处低于二面角下限的四面体及其强迫角；`[V4]` 报告而不计入门限。 |
| `TetQuality` / `tet_quality` | 网格工具 | `src/meshgen/predicates.rs:729/748` | [V4] 体积、纵横比/半径比、二面角、缩放雅可比与高度指标。 |
| `node_key` | 网格工具 | `src/meshgen/predicates.rs:1012` | 量化整数节点键；键相同代表一个网格尺度节点。 |
| `RepairActionType` | 网格工具 | `src/meshgen/surface.rs:18` | S0 修复动作类型（焊接、退化丢弃、重复合并、针孔、定向、补洞）。 |
| `RepairAction` / `RepairLog` | 网格工具 | `src/meshgen/surface.rs:43/55` | 结构化修复记录与有序 [V12] 回显日志。 |
| `ConditionedSurface` / `ConditionStats` | 网格工具 | `src/meshgen/surface.rs:88/116` | 带持久源 ID、临时构件、修复日志与计数的 S0 几何。 |
| `SurfaceComponent` | 网格工具 | `src/meshgen/surface.rs:99` | 共享 schema-v1 构件元数据行（X、Y、类型、闭合）。 |
| `condition_surface` | 网格工具 | `src/meshgen/surface.rs:135` | S0 焊接/去重/修复；保留跨输入重合身份及修复归属。 |
| `condition_surface_to_doc` / `condition_surface_to_doc_with_components` | 网格工具 | `src/meshgen/surface.rs:301/307` | 以推断或给定构件元数据构建完整 schema-v1 s00 文档。 |
| `default_surface_components` / `source_component_is_closed` | 网格工具 | `src/meshgen/surface.rs:315/332` | 推断确定性元数据并测试精确组合闭合性。 |
| `surface_stage_to_doc` | 网格工具 | `src/meshgen/surface.rs:351` | s00-s03 面/曲线文档的共享全必备数组 schema-v1 构建器。 |
| `FeatureEdgeKind` / `FeatureCurve` / `FeatureSet` | 网格工具 | `src/meshgen/features.rs:19/27/40` | 按构件隔离的 S1 边类型、链接特征折线、交汇点与角点。 |
| `detect_features` | 网格工具 | `src/meshgen/features.rs:54` | 确定性按构件检测并链接锐边/边缘/非流形边。 |
| `features_to_doc` / `features_to_doc_with_components` | 网格工具 | `src/meshgen/features.rs:290/296` | 以推断或给定构件元数据构建完整 schema-v1 s01 文档。 |
| `TriId` / `EdgeId::new` / `IsectProv` / `SegKey::new` | 网格工具 | `src/meshgen/arrange.rs:25/29-33/44/52-61` | 稳定三角形 ID 与规范 EdgeTri/EdgeEdge/TriTriTri/线段溯源键。 |
| `CoincidenceCase` 及策略方法 / `CoincidenceEntity` / `CoincidenceEvent` | 网格工具 | `src/meshgen/arrange.rs:73/88/97/105/112` | 冻结 C1-C10 分类、精确拒绝/警告语义与排序参与者。 |
| `near_coplanar` | 网格工具 | `src/meshgen/arrange.rs:3221` | 在三角形对测试处执行不变式 M1：平面夹角 0.8° 内且顶点距对方平面不超过焊接量子 `q` 的两个三角形按共面叠加处理（计划 M-2.6）。 |
| `DegradedReason` / `DegradedNeighborhood` / `ArrangedPointFeature` | 网格工具 | `src/meshgen/arrange.rs:120/130/140` | 类型化持久回退记录与焊接 C5/C6 点特征。 |
| `ArrangeComponent` / `ArrangeOptions` 及构造方法 | 网格工具 | `src/meshgen/arrange.rs:69/149/159/175` | 共享构件元数据及 G2-1..G2-3 区域、epsilon、重合策略选项。 |
| `RegistryVertex` / `RegistrySegment` / `IntersectionRegistry` | 网格工具 | `src/meshgen/arrange.rs:183/195/204` | 符号优先注册实体；提交顶点保留全部兼容溯源别名。 |
| `ArrangedCurveKind` / `ArrangedCurve` | 网格工具 | `src/meshgen/arrange.rs:211/219` | 带构件关联和循环子面顺序的锐边/边缘/相交曲线。 |
| `ArrangedFace` / `ArrangementStats` / `ArrangedSurface` | 网格工具 | `src/meshgen/arrange.rs:228/240/256` | 原子多源/多标签面、接触、事件、警告、降级路由与诊断。 |
| `arrange_surface` | 网格工具 | `src/meshgen/arrange.rs:439` | 确定性 CPU G2-1..G2-3 注册/CDT/覆盖/策略/回退/校验路径。 |
| `arranged_surface_to_doc` | 网格工具 | `src/meshgen/arrange.rs:804` | 含集合标签与 FaceTagOrientation 的诊断 schema-v1 编码；尚非 live s02。 |
| `triangulate_parent` | 网格工具 | `src/meshgen/arrange.rs:3855` | 受限预注册 Spade CDT，传播插入/约束错误并校验铺满。 |
| `clip_arranged_to_box` | 网格工具 | `src/meshgen/arrange.rs:4789` | G2-5b 盒裁剪：对 6 个域平面进行 Sutherland-Hodgman；实体封顶（box 标签）、片体开放、曲线裁剪。 |
| `ComponentClassification` / `ClosureDefect` / `RebuiltTopology` | 网格工具 | `src/meshgen/topo.rs:13/21/31` | G2-4 裁剪后拓扑重建结果类型：构件分类、缺陷报告与完整重建输出。 |
| `rebuild_topology` | 网格工具 | `src/meshgen/topo.rs:43` | 从裁剪后排布面重新推导构件、闭合状态与 GWN 回退。 |
| `generalized_winding_number` / `gwn_margin_band` | 网格工具 | `src/meshgen/topo.rs:233/255` | 查询点处的 GWN（两两归约、S 累积）与 f32 边际带证书。 |
| `Severity` | 网格工具 | `src/meshgen/verify.rs:21` | 验证发现项严重级别（Info < Warn < Fail）。 |
| `CheckStatus` | 网格工具 | `src/meshgen/verify.rs:40` | 单节结论 PASS/WARN/FAIL/SKIPPED。 |
| `VerifyItem` | 网格工具 | `src/meshgen/verify.rs:63` | 单条发现：稳定代码、消息、点/单元编号与坐标。 |
| `VerifySection` | 网格工具 | `src/meshgen/verify.rs:88` | 单个目录条目：状态、指标、不受上限影响的严重级别计数与已触发代码、限长条目列表。 |
| `strict_domain_box` | 网格工具 | `src/meshgen/verify.rs:1343` | [V3]：每个被使用的节点都在区域盒内，且四面体填满区域盒（契约 §4.4）。 |
| `ContractStrength` / `contract_strength` | 网格工具 | `src/meshgen/contract.rs:13/74` | 仅由元数据选定的 §4.2 校验强度。 |
| `validate_contract` | 网格工具 | `src/meshgen/contract.rs:169` | 按强度校验文档；每条被违反的规则成为一条 `V12.contract` FAIL。 |
| `VerifyGates` | 网格工具 | `src/meshgen/verify.rs:200` | 目录的可配置、与尺度无关的门限。 |
| `VerifyReport` | 网格工具 | `src/meshgen/verify.rs:254` | 完整验证结果；passed、exit_code、fired_codes、section。 |
| `verify` | 网格工具 | `src/meshgen/verify.rs:798` | 对契约 VTU 或外部 VTU 运行检查目录。 |
| `report_to_json` | 网格工具 | `src/meshgen/verify.rs:2603` | 序列化冻结的 JSON 报告（手写，无 JSON 依赖）。 |
| `report_to_log` | 网格工具 | `src/meshgen/verify.rs:2712` | 分节人读报告，每项检查一行状态。 |
| `annotate` | 网格工具 | `src/meshgen/verify.rs:2774` | 附带质量数组与 verify_flags 位掩码的网格副本。 |
| `VerifyGateParams` | 网格工具 | `src/config/mesh_verify.rs:8` | 验证目录的 YAML 门限覆盖。 |
| `MeshVerifyParams` | 网格工具 | `src/config/mesh_verify.rs:78` | mesh_verify: YAML 块（输入、report/json/annotate、门限）。 |
| `MeshVerifySurface` | 网格工具 | `src/config/mesh_verify.rs:46` | 单个 [V5] 输入曲面：裸路径，或在网格以显式优先级生成时使用 `{stl, priority}`。 |
| `MeshVerifySurface::resolved_priority` | 网格工具 | `src/config/mesh_verify.rs:65` | [V5] 曲面的有效优先级：显式取值，否则为 0——必须与生成该网格时 `meshgen.inputs` 的优先级一致。 |
| `MeshVerifyConfig` | 网格工具 | `src/config/mesh_verify.rs:100` | mesh-verify 子命令的顶层 YAML 文档。 |
| `gates_from_config` | 网格工具 | `src/pipeline/mesh_verify.rs:21` | 将 YAML 覆盖项叠加到契约默认门限。 |
| `verify_file` | 网格工具 | `src/pipeline/mesh_verify.rs:53` | 加载、校验、验证并写出日志/JSON/带注解 VTU。 |
| `MeshVerifyPipeline::run` | 网格工具 | `src/pipeline/mesh_verify.rs:135` | mesh-verify 子命令；门限不通过时退出码非零。 |
| `InputKind` | 网格工具 | `src/config/meshgen.rs:10` | 单个输入的面角色覆盖：auto / solid / sheet。 |
| `RepairLevel` | 网格工具 | `src/config/meshgen.rs:20` | S0 修复激进度：strict / conservative / permissive。 |
| `CoincidencePolicy` | 网格工具 | `src/config/meshgen.rs:30` | G2-2 重合面策略：merge / reject / warn。 |
| `FemProfile` | 网格工具 | `src/config/meshgen.rs:40` | 控制薄层/薄片处理的目标求解器配置：implicit / explicit / none。 |
| `DeterminismMode` | 网格工具 | `src/config/meshgen.rs:50` | 运行可复现性契约：strict（按位）/ fast。 |
| `UnmappedPolicy` | 网格工具 | `src/config/meshgen.rs:59` | INP 导出对未映射区域的行为：error / elset-only。 |
| `SnapshotMode` | 网格工具 | `src/config/meshgen.rs:68` | 契约快照产出级别：none / key / all。 |
| `MeshGenInput` | 网格工具 | `src/config/meshgen.rs:84` | 单个 STL 输入：stl 路径、可选 priority、kind。 |
| `MeshGenDomain` | 网格工具 | `src/config/meshgen.rs:94` | 轴对齐生成区域（min/max，3 分量，min < max）。 |
| `MeshGenSizing` | 网格工具 | `src/config/meshgen.rs:107` | 作为包围盒对角线分数的尺寸场上下限。 |
| `MeshGenGaps` | 网格工具 | `src/config/meshgen.rs:128` | 间隙场厚度因子与置信度下限。 |
| `MeshGenEnvelope` | 网格工具 | `src/config/meshgen.rs:176` | 作为包围盒对角线分数的数值包络厚度。 |
| `MeshGenRepair` | 网格工具 | `src/config/meshgen.rs:183` | S0 修复配置（level）。 |
| `MeshGenMaterials` | 网格工具 | `src/config/meshgen.rs:194` | INP 导出的材料分配；by_component 保留重复键。 |
| `MeshGenOutput` | 网格工具 | `src/config/meshgen.rs:211` | 输出目的地：必填 vtu，可选 abaqus/report。 |
| `MeshGenParams` | 网格工具 | `src/config/meshgen.rs:225` | meshgen: YAML 块；加载后须调用 validate()。 |
| `MeshGenConfig` | 网格工具 | `src/config/meshgen.rs:257` | 顶层 YAML 包装（meshgen:）。 |
| `MeshGenInput::resolved_priority` | 网格工具 | `src/config/meshgen.rs:265` | 有效优先级（显式覆盖或文件索引）。 |
| `MeshGenParams::validate` | 网格工具 | `src/config/meshgen.rs:279` | 强制 PLAN §6.3 解析期拒绝；Ok 或 InvalidConfig。 |
| `deserialize_component_map` | 网格工具 | `src/config/meshgen.rs:509` | 将 by_component 反序列化为保留重复键的有序对列表。 |
| `MeshGenPipeline::run` | 网格工具 | `src/pipeline/meshgen.rs:198` | S0 前归一化，运行 S0/S1/G2-1..G2-3，扣留部分 s02，并对 G2-4/G2-5 及后续阶段返回 NotAvailable。 |
| `SampleKind` / `PairClass` | 网格生成 | `src/meshgen/gapfield.rs:48/57` | S3 采样来源与冻结的配对类别（intra / inter / solid-sheet / sheet-sheet / surface-box）。 |
| `GapPairing` / `GapSample` / `GapSample::passes_battery` | 网格生成 | `src/meshgen/gapfield.rs:68/81/100` | 单条 S3 对应关系、单个采样（侧、方向、t_raw/t/t_exact、校验位）与"全部适用检查通过"判据。 |
| `GapGroup` / `GapFieldStats` / `GapField` | 网格生成 | `src/meshgen/gapfield.rs:110/122/137` | 带置信度与 t_r 的临时（构件, 侧, 对侧面片）分组、S3 计数器与整体分离场。 |
| `GapFieldOptions` | 网格生成 | `src/meshgen/gapfield.rs:280` | S3 输入：区域、epsilon、引导 h、间隙因子、置信度下限、虚拟壁、加密、平滑。 |
| `FLAG_MUTUAL` / `FLAG_OPPOSITE_PATCH` / `FLAG_CONTINUITY` / `FLAG_NO_CROSSING` / `FLAG_ORIENTATION` / `FLAGS_ALL` | 网格生成 | `src/meshgen/gapfield.rs:28-38` | 五项配对校验位及其并集。 |
| `compute_gap_field` | 网格生成 | `src/meshgen/gapfield.rs:495` | 在裁剪且拓扑重建后的排布面上运行 S3（射线 + 最近点对扫掠 + 校验组 + 置信度）。 |
| `gapfield_to_doc` | 网格生成 | `src/meshgen/gapfield.rs:3080` | 构建 s03_gapfield 文档：排布面加 separation_t 点场（-1 表示无配对）。 |
| `Regime` / `SkipReason` / `MidSurfaceDefect` | 网格生成 | `src/meshgen/gapfield.rs:166/177/190` | 三种薄特征状态、[THIN-SKIP] 分类与中面校验缺陷。 |
| `MidSurface` / `MidSurface::is_valid` / `ThinRegion` | 网格生成 | `src/meshgen/gapfield.rs:204/216/227` | 带源节点与缺陷的中点面片，以及一个分割后的薄区域。 |
| `validate_mid_surface` | 网格生成 | `src/meshgen/gapfield.rs:2945` | 对候选中面执行 the reference thin-feature design §3.4 检查并记录全部缺陷。 |
| `CouplingOptions` / `LockReason` / `CouplingReport` / `CouplingReport::locked_for` | 网格生成 | `src/meshgen/sizing.rs:35/66/80/94` | S3<->S4 耦合输入、锁定原因、运行报告与按原因查询。 |
| `regime_for` | 网格生成 | `src/meshgen/sizing.rs:143` | 以 0.9/1.1 滞回死区分类单个区域。 |
| `couple_gap_and_sizing` | 网格生成 | `src/meshgen/sizing.rs:189` | 运行 S3<->S4 不动点；违反 G-8 排序断言时返回错误。 |
| `SizingCriterion` / `SizingSource` | 网格生成 | `src/meshgen/sizing.rs:335/351` | 产出该尺寸约束的 §10.6 准则，以及约束本身（位置 + 允许的最大单元）。 |
| `SizingOptions` / `SizingOptions::beta` / `SizingOptions::lfs_floor` | 网格生成 | `src/meshgen/sizing.rs:363/410/429` | 尺寸场输入；Lipschitz 常数 `grading - 1`；低于该分离量的间隙归薄特征机制而非尺寸场。 |
| `curvature_sources` | 网格生成 | `src/meshgen/sizing.rs:523` | 在条件化输入曲面的光滑内部边上产出弦差曲率源。 |
| `feature_sources` | 网格生成 | `src/meshgen/sizing.rs:632` | 特征曲线转折源，外加每个 S1 角点/交汇点一个（最短关联段）。 |
| `collect_geometry_sources` | 网格生成 | `src/meshgen/sizing.rs:777` | 曲率源与特征源合为一个规范有序列表。 |
| `gap_sources` | 网格生成 | `src/meshgen/sizing.rs:815` | 状态相关的局部特征尺寸源：对每个保持体网格的 S3 采样取 `t / gap_cells`。 自 2026-11-05 起流水线不再调用（owner 决定，修订 D-10(a)，计划 LS-0）。 |
| `SizingLookup` / `SizingLookup::build` / `eval` / `eval_box` | 网格生成 | `src/meshgen/sizing.rs:969/987/1067/1083` | 由构造即 Lipschitz 的梯度场 `min_s (h_s + beta*dist)`；点求值与盒上精确最小值。 |
| `SizingLeaf` / `SizingStats` / `SizingField` | 网格生成 | `src/meshgen/sizing.rs:1156/1164/1182` | 单个八叉树叶子、构建的预算/范围报告，以及背景八叉树本身。 |
| `SizingField::locate` / `SizingField::sample` | 网格生成 | `src/meshgen/sizing.rs:1220/1248` | 定位包含某点的叶子（每层一次二分查找）并读取其尺寸。 |
| `build_sizing_field` | 网格生成 | `src/meshgen/sizing.rs:1416` | 每层一趟并行细化背景八叉树，直至每个叶子都解析其内部的场。 |
| `SizingConstraint` / `SizingConstraint::new` / `evaluate` / `binding_region` | 网格生成 | `src/meshgen/sizing.rs:1407/1421/1468/1498` | 供耦合驱动使用的 `C(R)`，以及绑定它的区域与项。 |
| `sizing_to_doc` | 网格生成 | `src/meshgen/sizing.rs:1699` | 将尺寸场编码为携带 `sizing_h` 点数组的 `s04_sizing` 体素预览 VTU。 |
| `FREUDENTHAL` / `CellTemplate` | 网格生成 | `src/meshgen/lattice.rs:54/493` | 冻结的 6-tet Kuhn 表，以及叶子采用了哪类模板。 |
| `balance_octree` / `balance_violation` | 网格生成 | `src/meshgen/lattice.rs:156/286` | 将八叉树细化到强（面+边+顶点）2:1 平衡；并可直接检验该性质。 |
| `Lattice` / `LatticeStats` / `LatticeOptions` | 网格生成 | `src/meshgen/lattice.rs:520/502/531` | 四面体化的背景晶格、其构建报告与四面体预算。 |
| `build_lattice` / `build_lattice_with_splits` | 网格生成 | `src/meshgen/lattice.rs:611/616` | 以五四面体棋盘格（rev 1.7）与形心扇形模板对平衡八叉树作四面体化。 |
| `lattice_to_doc` | 网格生成 | `src/meshgen/lattice.rs:837` | 将晶格编码为 `s05_lattice` 快照 VTU（四面体而非体素——见修订说明）。 |
| `Side` / `Provenance` / `OwnershipRecord` | 网格生成 | `src/meshgen/classify.rs:60/68/82` | 四面体相对构件的内外侧（缺省即外部，`Ambiguous` 表示由切割裁定）、条目来源，以及稀疏记录本身。 |
| `resolve` | 网格生成 | `src/meshgen/classify.rs:180` | 冻结的标签规则：内部集合取优先级最小者；集合为空时为 `{0}`。 |
| `RAY_DIRECTIONS` | 网格生成 | `src/meshgen/classify.rs:46` | 射线恰好穿过边或顶点时的冻结重发射序列（ARB-9）。 |
| `Classification` / `ClassifyStats` / `ClassifyOptions` | 网格生成 | `src/meshgen/classify.rs:140/112/457` | 逐顶点归属、播种记录、区域键、活跃面片掩码，以及各判定的达成方式。 |
| `classify_lattice` | 网格生成 | `src/meshgen/classify.rs:704` | S6：按晶格顶点 x 实体构件的精确奇偶分类、记录播种与活跃面片过滤。 |
| `classified_to_doc` | 网格生成 | `src/meshgen/classify.rs:1044` | 将分类后的晶格编码为 `s06_classified` 快照 VTU。 |
| `SNAP_MOTION_CAP` / `SNAP_RECHECK_LOW` / `SNAP_RECHECK_HIGH` | 网格生成 | `src/meshgen/snap.rs:43/48/50` | 30% 位移上限（ARB-11），以及 97.5/2.5% 复核带——近端点交点改为提升端点而非切割。 |
| `WEIGHT_CORNER` / `WEIGHT_CURVE` / `WEIGHT_SURFACE` | 网格生成 | `src/meshgen/snap.rs:58/60/62` | `1e7`/`1e4`/`1e0`——冻结的吸附目标优先级的数值写法。 |
| `ALTERNATING_PROJECTION_PASSES` | 网格生成 | `src/meshgen/snap.rs:54` | 退化排布邻域曲线目标的固定交替投影趟数（ARB-2）。 |
| `TargetKind` | 网格生成 | `src/meshgen/snap.rs:68` | 节点被约束到何处，采用契约的 `constraint_kind` 编码：自由/曲面/折线/角点/盒面。 |
| `EdgeCrossing` | 网格生成 | `src/meshgen/snap.rs:90` | 一个精确的边—面片交点：边、面、构件、参数与构造点——S8 将在此切割。 |
| `Snapped` / `SnapStats` / `SnapOptions` | 网格生成 | `src/meshgen/snap.rs:138/105/161` | S7 移动后的节点、逐节点约束、交点与在切面上的节点集；其诊断；以及域盒与焊接容差。 |
| `snap_lattice` | 网格生成 | `src/meshgen/snap.rs:1485` | S7：捕获角点与特征曲线、提升近端点交点、复核，并给出最终交点表。 |
| `unique_edges` | 网格生成 | `src/meshgen/snap.rs:887` | 晶格的去重边集合，每条以升序节点对表示。 |
| `move_preserves_orientation` | 网格生成 | `src/meshgen/snap.rs:957` | ARB-10 的精确判据：移动某节点后其所有相邻四面体是否仍为正定向。 |
| `snap_slants_past_curve` | 网格生成 | `src/meshgen/snap.rs` | S7 对曲面吸附与复检提升的守卫：若移动使节点的某条格边离一段锁定曲线的距离落在 (1e-3 eps, eps) 之间、而移动前并不在 eps 以内，则拒绝。a7a：一次 1 % 的侧面吸附使竖直格边变斜，板底锐边从离它 0.9 eps 处穿过；S8 在那里没有锐边节点，用 eps 以下的倒角面填补，把锐边钉住，S9 无法处理。两档全矩阵无状态变化：精确 a8 AR>10 1,677 → 378（最差 1,924 → 130）、a7b 37 → 1、a7a 70 → 34；近似 a7b 最差 122 → 10.0。代价：p1 精确 AR>10 +200（共 26,410）、贴面率 −2.5e-5；a8_r +22。 |
| `snapped_to_doc` | 网格生成 | `src/meshgen/snap.rs:1841` | 将吸附后的晶格编码为 `s07_snapped` 快照 VTU。 |
| `cdt_piece` | 网格生成 | `src/meshgen/cut.rs:10290` | 用 `cdt::constrained_tets` 对从质心看不是星形的闭合 §7.6 片段做四面体化，只用片段自身的节点（不新增节点，J1 成立）；仅当每个四面体都能定向且体积与片段自身相差不超过 1e-9 时接受。`split_escalated_cell` 用它代替拒绝分割，调用方用它代替质心扇形。 |
| `pierces_shared_by_an_edge` | 网格生成 | `src/meshgen/cut.rs:9929` | 共享一条边的两个面在 `[V2]` 重复节点界限（`DUPLICATE_NODE_FRAC`，对角线的 1e-6）内都报告的穿透点条目；`curve_pierce_points`（现在接收该界限）对两个面都丢弃它们，因为这样的点位于边上，按面内化会产生重合的中心点——a3 的立方体角点离棋盘格面对角线 2.4e-8，造成 17 个重复节点（`[V2]`）和 `[V9]` 角点失败。只被一个面报告的真正近边穿透点保留。 |
| `face_on_facet_plane` | 网格生成 | `src/meshgen/cdt.rs:4462` | 网格面是否位于约束小面上：每个顶点要么是小面自身顶点且在小面带宽内，要么是其他节点且在 `tol` 内。带宽只覆盖小面自身被吸附的顶点；把它扩展到其他节点会让贴着弯折小面的薄片也算作覆盖（a8 单元 507267 覆盖率读成 1.416）。用于覆盖检查、`regions_by_constraint` 与界面归属。 |
| `PointClassifier::restrict_to_active` | 网格生成 | `src/meshgen/classify.rs:679` | S6 之后让 `triangles_of` 只返回界定材料的面（S6 的 `active_face`），内外判定仍使用全部面。S8 的面迹与碎片裁剪不再沿自相交组分内部被埋没的面切割：门控 a8 贴面比例 98.455 → 98.796 %，四面体数 −5.8 %，链接多边形拒绝 733 → 263。 |
| `merge_coplanar_convex` | 网格生成 | `src/meshgen/cdt.rs:6118` | 把每个组分中相邻的共面三角形（顶点在种子平面的焊接量子以内、法向相差 0.8° 以内）合并成凸多边形；不跨越其他组分共用的边、被三个以上三角形共用的边，也不在并集不再凸时合并。S8 的面迹与碎片裁剪使用这些多边形，因此 STL 矩形的对角线不再是网格约束（M-5.2）。 |
| `improve_doc` | 网格生成 | `src/meshgen/improve.rs:725` | S9（M-5.4）：在第 8 阶段契约文档上，对不达标四面体（AR ≥ 10 或二面角 < 10°）收缩短边、在同一材料内做 3-2/2-3 翻转、并在约束平面内光顺节点——只在几何不动的地方进行：节点只能在其标签面所在的至多两个平面内滑动（平面，或输入三角化的折痕）、在盒面内滑动、沿直的曲线边移动，否则固定。每一步都保持四面体为正、星形最差 AR 严格变好、每个面至多被两个四面体共享，且“材料不同”等价于“面带标签”。搜索按顺序串行进行；其移动在遍历前并行求方案（`Mesh::plan_*`，未被先前移动触及的候选直接取用），整网格扫描并行（`Mesh::bad_list`，按四面体缓存）；任何线程数下逐字节相同。会重写点、单元、点/单元数组以及面标签表（两侧单元重新计算）。 |
| `ImproveOptions` / `ImproveStats` | 网格生成 | `src/meshgen/improve.rs:26` | S9 的目标（默认为业主的 FEM 门槛：AR < 10、二面角 ≥ 10°，六轮；`weld` 为文档单位下的焊接量子——流水线传入 `0.1 eps`——限定 `try_unfold` 的共面判断）与计数（收缩、翻转、节点移动、前后的四面体数与不达标数、最差 AR）。 |
| `aspect_ratio` / `min_dihedral_deg` | 网格生成 | `src/meshgen/improve.rs:59` | 门槛使用的度量：最长边除以最短高并归一到正四面体为 1（Abaqus 约定），以及以度为单位的最小二面角。 |
| `Mesh::plan_*` / `apply_*` / `dirty` | 网格生成 | `src/meshgen/improve.rs` | S9 的并行评估（计划 LS-7，业主 2026-11-06“能并行就并行”）。每种移动拆成只读的 `plan_collapse` / `plan_flip32` / `plan_flip23` / `plan_smooth`（以及按候选的 `plan_collapse_tet` / `plan_flip_tet`）与 `apply_*`。每一轮先并行为所有候选求方案，再按串行顺序遍历：四个节点都未被本轮先前移动标为 `dirty` 的候选直接取用方案，其余当场重新评估。每次应用都标记其评估受影响的节点（被改写或删除的四面体、被移动的标记面、曲线邻点，节点移动时还有其邻点），因此结果与串行搜索逐字节相同，与线程数无关（a3/a8/a9/p1 已核对）。设置 `RUSTMSPT_S9_DIAG` 时各轮仍串行，使拒绝计数与串行搜索一致。 |
| `Mesh::bad_list` | 网格生成 | `src/meshgen/improve.rs` | 未达标的存活四面体及其 AR，按下标升序。每个四面体槽缓存其 AR 与门槛判定；对槽节点或节点位置的每次写入都会把受影响的四面体标为过期，只重算过期的槽（并行计算、按下标收集），所以列表与全量扫描相同。a8 的 S9 10.2 -> 6.5 s。`RUSTMSPT_TIME_STAGES` 还会打印 `[S9-TIME] move <kind>` 的耗时、尝试与成功次数。 |
| `PointClassifier::hidden_by_precedence` | 网格生成 | `src/meshgen/classify.rs` | 点是否位于另一个优先级严格更高（优先级数字更小，R-A4）的实体内部——那里给定实体的曲面不活动，其内外侧不起作用（同优先级互不遮挡，R-A3）。面片切分扇的侧判定在这些点上返回 None：a3r 的球穿过立方体，角点在立方体内的边界三角形曾被判为“跨越曲面但其上没有节点”——这正是 a3r 全部 74 个整胞扇的原因；现在为 0，曲面贴合 99.31 -> 99.9955 %，`[V5]` WARN -> PASS。 |
| `orient3d_f32_certified / UNIT_ROUNDOFF_F32` | 网格生成 | `src/meshgen/predicates.rs` | 数值规范 §6.1 的证书 G1：按 f32 GPU 内核的算法、在由 f64 转换而来的坐标上求值，并带 rev 1.4 的转换误差项（MG-09，D-13）：当 |det32| > c_flt32·perm32 + C 时返回原始 f64 点的符号 Some(sign)，否则 None（交给 CPU 精确路径）。M-7 内核将以它为参照测试；MG-09 在其下为不确定，20 万个近共面模糊测试没有证出错误符号。 |
| `FaceOwners`（`build` / `get` / `groups`） | 网格生成 | `src/meshgen/cut.rs` | 每个四面体面（节点升序）及承载它的四面体，由 `(面, 四面体)` 对并行排序得到——键与顺序、承载者升序都与它取代的串行 `BTreeMap` 相同（`derive_interface` 的两个声明步骤和 `refresh_split_interfaces`）。27 例输出相同；a9 界面推导 3.0 → 1.1 s，刷新 2.5 → 0.6 s。 |
| `signed_along` / `defective_inside` / `oriented_closed` | 网格生成 | `src/meshgen/classify.rs` | 不走奇偶判定的分量的内外判定。S2b 认证为闭合、自身相交、且所有有向边相互抵消（`oriented_closed`）的分量，用五条射线序列上的**带符号**穿越计数判定（从面的正面穿出 +1，穿入 −1）——在这种曲面上该计数恰好等于卷绕数；其余缺陷分量、或所有射线都退化的点，仍用广义卷绕数。a9（支杆格架）：约 100 万次、每次约 264 µs 的卷绕数求和被替换，27 例输出完全相同，墙钟 171 → 87 s。a8 的格架只在“每条边用两次”的意义上闭合，仍走卷绕数。 |
| `parity_f32_certified / orient3d_f32_certified_inputs` | 网格生成 | `src/meshgen/classify.rs / src/meshgen/predicates.rs` | GK-1 的 CPU 参照：S6 沿一个方向的奇偶判定，所有 orient3d 都按证书 G1 rev 1.4 在 f32 中求值，操作数各自的误差界显式给出（远端点在 f32 中计算，可以位于比 CPU 更短的射线上——区域盒以外的任何点给出相同的精确符号）。只有所有测试都被证实时才返回 Some(inside)，且此时等于 `parity_along` 的结果；None 则把该顶点交给 CPU。在多面体球上测试：没有不一致，远离曲面的点 >= 95 % 被证实。 |
| `plc_pass / assemble / plc_checks` | 网格生成 | `src/meshgen/cut/{plc_pass,assembly,plc_checks}.rs` | M-3.3：把 `cut_lattice` 最大的三块拆为 `cut` 子模块中的阶段函数（可见其私有项）：§7.1/§7.4 处理（迹点内化、增强面、排除不动点、逐单元 PLC 尝试）、按单元顺序的串行组装（返回 `Assembly`：计数、统计集合、面缓存），以及组装后的统计和 T 形节点修复。原样搬移——网格与 `[PLC]`/`[JCT]`/`[S8]` 日志逐字节不变；`cut_lattice` 4,897 -> 1,167 行。 |
| `trace_point_on_edge` | 网格生成 | `src/meshgen/cut/plc_pass.rs` | S8 对迹线端点的“在边上”规则：它所在的第一条面边（在该边长度的 1e-9 以内或在其直线的重合界以内，且在边的范围内）以及投影到该边上的点；是点与边的函数，所以共享该边的两个面判定一致。有单元测试（`a_rim_endpoint_is_placed_on_its_edge_the_same_from_both_faces`、`the_coincidence_bound_catches_near_rim_endpoints_and_nothing_else`）。 |
| `orient_soup_pinched` | 网格生成 | `src/meshgen/cdt.rs` | 用于“实体沿一条边与自身相接”（该边上有四个三角形）的封闭三角形集合的 `orient_soup`：四个三角形按绕边角度配对，保留能一致定向且每对都围住实体扇区的配对（向外定向后，每个配对三角形的远端顶点位于该三角形背面）。面片切分扇在普通定向失败时使用；最多六条这样的边。 |
| `rescue_keeps_bodies` | 网格生成 | `src/meshgen/cut.rs` | 守护 S8 最后手段的 §7.4 重试：当切割记录在某组分曲面上的每个节点、以及该单元内该组分每个面片的每个顶点，都保留一个其区域在最大四面体质心处采样为该组分内部的相邻四面体时返回 true（即 §7.5 采样的点）。在提交前先问 `[V9]` 的问题。 |
| `BAND_FLAT` | 网格生成 | `src/meshgen/cdt.rs` | 线程局部标志，只在 `plc_attempt` 的最后手段重试（面片切分扇已拒绝）时设置：此时 `constrained_tets_detailed` 还会在该面片的平面带宽（`facet_plane`）下删除四个顶点同属一个面片的四面体。 |
| `face_trace_census` | 网格生成 | `src/meshgen/cut.rs` | 只打印（`RUSTMSPT_FACE_TRACE`）：P-3.13 第 1–2 步的面迹线统计；返回 `FaceTraceCounts` 供 `cut_lattice` 的报告使用（未设置时全为零）。原样从 `cut_lattice` 拆出（M-3.3，1,167 -> 887 行）。 |
| `scan_faces` | 网格生成 | `src/meshgen/cut/plc_pass.rs` | 曲面穿过的每个格子面：其迹线弦、其上已有的交点节点、其所属单元、每条格子边上的节点（只是面的函数，J1）。 |
| `intern_trace_points` | 网格生成 | `src/meshgen/cut/plc_pass.rs` | 每个迹线弦端点只内化一次：在其所在的面边上（`trace_point_on_edge`）或面内部，并记录每个面的弦编号。 |
| `triangulate_faces` | 网格生成 | `src/meshgen/cut/plc_pass.rs` | 按点集和弦对迹线改变的每个面三角剖分；记录失败及原因。 |
| `commit_attempts` | 网格生成 | `src/meshgen/cut/plc_pass.rs` | `[PLC-PASS]` 统计，并提交每个单元的 §7.4 结果（计划、边界、面三角剖分、拒绝原因）。 |
| `curve_shadows` | 网格生成 | `src/meshgen/cut.rs` | 对每条锁定曲线给出覆盖其全部线段的低编号曲线，否则 -1（`CurveShadowedBy`，供 `[V9]` 读取）。 |
| `opposite_edge` | 网格生成 | `src/meshgen/cdt.rs` | 翻转某边会产生的新边（两三角形的对顶点，排序）。`constrained_face_triangulation` 恢复线段时，下一步绝不把这条边立即翻回：那样会恢复原状态，循环直到守卫次数耗尽（a12 在 `auto` 背景下：一个面因此作为种子排除了 5,113 个胞——贴面率 89.2 % -> 99.978 %，覆盖率 45 % -> 99.977 %，77 s -> 5 s）。凡是曾做过这一翻转的运行都不会终止，因此以前成功的面不会改变（矩阵 11 例结果相同）。 |
| `cell_holds_input_vertex` | 网格生成 | `src/meshgen/cut/plc_pass.rs` | 某组分 S8 曲面多边形的顶点是否严格位于格子单元内部（距每个面平面至少 `weld`）。这样的单元即使没有增强面也送进 §7.4：单元内的角点不会在面上留下 §5.2 无法表达的迹线，§6 的表会用一个平面把它切掉（计划 LS-4；背景 12、级数 1 的 a2 与 a4）。 |
| `assemble_escalated` | 网格生成 | `src/meshgen/cut/assembly.rs` | 组装一个升级单元：经面缓存处理各面，再走 §7.4 计划、面片切分扇或整胞扇，并按 §7.5 标记。 |
| `census_by_path` | 网格生成 | `src/meshgen/cut/plc_checks.rs` | 只打印（`RUSTMSPT_PLC_DIAG`）：承诺与实际承载的面、泄漏、T 形节点、重复、`[V6]` 跳变、离曲面面积和退化单元，按发出路径计。 |
| `census_bad` | 网格生成 | `src/meshgen/cut/plc_checks.rs` | 只打印：坏单元（`[V4]` 的度量）按发出路径计。 |
| `repair_round` | 网格生成 | `src/meshgen/cut/plc_checks.rs` | T 形节点修复的一轮；到达不动点（未吸收任何节点或状态重复）时返回 true。 |
| `ParityAccelerator / ParityGeometry / GpuParityPipeline` | 网格生成 | `src/meshgen/classify.rs / src/gpu/s6_parity.rs / src/gpu/shaders/s6_parity.wgsl` | GK-1（计划 M-7）：S6 第一条射线的奇偶判定在 GPU 上进行（`--features gpu`，加速模式 `auto`/`gpu`，晶格节点至少 10 万）。每个调用沿主机以 f64 算出的桶射出一条射线，所有 orient3d 都按 G1 rev 1.4 证实，写出 0/1，或写 2 交给 CPU；被证实的结果就是 CPU 的结果，所以网格逐字节不变（a4、a9）。不构造远端点（直线测试为 reach·det[p - y, dir, x - y]，远端平面侧为 det[dir, b - a, c - a]），所以操作数误差只有转换和减法。在 Iris Plus 655 上：a4 第一条射线 99.96 % 被证实，a9 99.6 %（S6 奇偶判定 13.4 -> 10.2 s，集成显卡）。 |
| `curve_pierce_points_grouped` | 网格生成 | `src/meshgen/cut.rs` | 对所有锁定曲线只遍历一次晶格的 `curve_pierce_points`；每个命中带曲线下标，排序、共边重复剔除和先到先得映射按曲线分别执行，所以每张表与单曲线调用相同。取代了逐曲线遍历晶格（a8：972 条曲线，S8 中 68 s -> 0.15 s）。 |
| `region_records` | 网格生成 | `src/meshgen/cut.rs` | §7.4 网格化单元的 §7.5：每个子区域一条归属记录，在其最大四面体处采样（并列取下标小者）。是单元的纯函数，所以 S8 在串行组装前并行计算所有网格化单元的记录（a8 组装 16 -> 5.8 s）。 |
| `AsmLap` | 网格生成 | `src/meshgen/cut.rs` | 析构守卫：把耗时累加到组装循环某一分支的总计，在 `RUSTMSPT_TIME_STAGES` 下打印为 `[S8-TIME] assembly by arm`。 |
| `TriIndex::nearest` | 网格生成 | `src/meshgen/verify.rs` | 按网格壳层向外扩展求离点最近的三角形，在首次命中后再多查一圈即停；改为 `pub(crate)`，供 S8 只打印的 P3 分路统计使用，取代逐角点扫描全部输入三角形（a9 66 s -> 约 2 s，数值不变）。 |
| `classify_lattice_memo / VertexMemo` | 网格生成 | `src/meshgen/classify.rs` | 复用此前 K1 轮次在同一分类器上的逐顶点结果（按精确坐标为键，含每个实体的内外位和该顶点自身的诊断计数）的 `classify_lattice_with`；结果和统计完全相同。流水线还把 S6 分类器在各轮间只建一次，切割用的（限定活动面、合并共面片的）分类器也只建一次（仅当 `active_face` 变化时重建）。a8 第 2-4 轮顶点奇偶判定：1.8 s -> 0.05 s。`RUSTMSPT_TIME_STAGES` 下打印 `[S6-TIME]`。 |
| `build_overlay_constraints / atomic_edge_nodes` | 网格生成 | `src/meshgen/arrange.rs` | G2-2 叠加：接触约束、接触曲线以及每条源边上已提交的节点。注册表只建一次索引——每个三角形拥有的顶点、以及指向每条源边的（节点, 别名）对，均按注册表顺序——取代按每段曲线、每个（关系, 边）扫描整个注册表；输出不变，a9 的叠加 17 s -> 0.07 s。`[S2-TIME]` 把原来的 `registry+overlay` 拆为 `split-segments`、`near-aliases`、`registry`、`overlay`。 |
| `Mesh::try_unfold` | 网格生成 | `src/meshgen/improve.rs` | S9 的平折移除：一个四面体的四点在 `tol` 内共面、其两个面在同一曲面上带标签且共享边 (a, c)，若该边的环恰为它加上另一材料的两个共顶点 q 的四面体，则让这两个四面体改用另一条对角线——(q, a, b, d)、(q, c, b, d)——并把两条标签面记录移到它的另两个面上。不移动任何节点；要求环的体积守恒（非凸四边形会失败）、两个新四面体为正且最差 AR 严格下降。a7a_r：最差 AR 5.3e7 → 2.6e6，`[V5]` WARN → PASS。共面指在 `ImproveOptions::weld` 以内（不变量 M1 的 `0.1 eps`，即 `merge_coplanar` 视为同一面片的尺度）：float32 旋转后的平面只平到约 1e-7，仅用算术 `tol` 时 a8_r 的最差 AR 仍为 1.1e7（现为 2.7e3）。焊接尺度的展开在各轮之后作为一次扫描执行：放在轮内时，移动后的标签面只在焊接量子内共面，会给节点多一个平面而把它们固定住（p1 那样多出 165 个不达标单元，作为扫描则少 43 个）。 |
| `Mesh::try_unfold_sheet` | 网格生成 | `src/meshgen/improve.rs` | S9 对**四个**面都在同一曲面上带标签的扁平四面体的折叠消除（片体：同一四边形被两条对角线各覆盖一次；a11，AR 1.35e7）。对每条边 (a, c)，沿除扁平四面体外的环从 b 走到 d，把多边形 (b, q1 .. qm, d) 按最好的顶点扇重新剖分，每个三角形与 a、c 各成一个四面体；(a, c) 一侧两条面记录作废，片体由 (b, d) 一侧已有的记录承载一次。只有真正的四边形对角线能保持体积（相对 1e-9）；环中其余经过 (a, c) 的面必须不带标签、四面体同一标签（扁平四面体本身的标签不计）；最差 AR 必须严格下降。不移动节点。a11 近似模式：AR>10 9 → 0，最差 AR 1.35e7 → 9.99，`[V4]` PASS。 |
| `Mesh::try_remove_edge` | 网格生成 | `src/meshgen/improve.rs` | S9 的边移除，在各轮与焊接尺度扫描之后对仍不达标的四面体跑一次：内部边周围的环（3–7 个四面体、闭合、经过该边的面不带标签、非曲线边、除 `tol` 内扁平者外同一标签）换成环多边形最好的顶点扇，每个三角形与两端点各成一个四面体。每个扇都含多边形的每条边，所以环的外表面（含带标签的面）全部保留。体积精确（1e-10）、最差 AR 严格下降、不产生四角都在带标签曲面上的四面体。a7a_r：最差 AR 2.3e6 → 29（只有一个带标签面的扁平四面体）；p1 精确模式最差 6.75e4 → 3.48e4。 |
| `Mesh::try_surface_flip` | 网格生成 | `src/meshgen/improve.rs` | S9 的曲面边翻转：一条带标签的边 (a, b) 恰有同一曲面的两条记录 (a, b, c)、(a, b, d)，四边形严格凸且在 `tol` 内共面，则改为 (c, d, a)、(c, d, b)；两侧各自把围绕 (a, b) 的四面体按该侧环多边形（c .. d，由新边闭合）最好的顶点扇重新剖分，每侧保持其标签，记录按原法向方向移动。近似模式下，若四个角处曲面都光滑且两个新三角形都在输入的容差内，也接受不共面的四边形（此时只守恒两侧总体积）。曲线边、域盒边、(c, d) 已是边，或环内最差 AR 未严格下降时拒绝。在 S9 的最终轮次中运行（对仍不达标的四面体至多三轮：收缩、边移除、曲面翻转）。大多数针状界面三角形位于单个升级胞内部（a3：92 个中约 70 个），J1 不约束它们。精确矩阵 AR>10 56,091 → 48,379（a1 745 → 324，a3 最差 AR 2,287 → 1,423），近似 10,092 → 9,173；无状态变化。 |
| `Mesh::smooth_at_without` | 网格生成 | `src/meshgen/improve.rs` | 只按 u 不含 v 的面判断 `smooth_at`。把 u 收缩到 v 会删除经过该边的面，它们的朝向不限制这次滑动；保留下来的面仍由 `face_within` 约束在输入附近。针状曲面三角形（a1：|n| 1.5e-5、长 0.026）的法向偏离邻面很远，把光滑球面判成特征，恰好钉住了收缩后能消除它的那个节点。用于 `allowed` 与 `plan_collapse` 的面检查。近似 AR>10 9,173 → 6,642（a1 17 → 0、a4 21 → 0、a5 4 → 0）；精确模式不变。 |
| `Mesh::try_split_edge` | 网格生成 | `src/meshgen/improve.rs` | S9 的边分割，最终轮次中的最后一步：对仍不达标的四面体，在其三条最长边之一（非曲线边）的中点分割——绕边的每个四面体和边上的每个带标签面都一分为二，新节点位于网格自身的面上，逐点数据取自一个端点（`point_source`）；分出的面继承其文档面的行（`face_origin`），`rebuild` 把它们写在文档原有单元之后。仅当环内最差 AR 严格下降且不达标数严格减少时保留。两档全矩阵无状态变化：精确 AR>10 45,028 → 43,499（p1 25,964 → 24,872），近似 3,645 → 3,530。代价：a12/a3/a5/a6a_r <10° 各多几个，a12 近似贴面率 −7e-5。 |
| `Mesh::try_midpoint_collapse` | 网格生成 | `src/meshgen/improve.rs` | 近似模式最终轮次：把仍不达标四面体的最短边 (u, v) 收缩到中点——v 先移到中点，u 再收缩到 v。要求 u 带有 v 的全部曲面与曲线（v 在曲线上时 (u, v) 须为曲线边）、v 周围所有四面体为正、v 不含 u 的四面体不差于两个星形原来的最差值、v 带动的每个面离输入面最多多出 eps，且收缩产生的新四面体都优于该最差值；否则恢复 v。近似 AR>10 1,896 → 1,807（a8_r 89 → 74、p1 692 → 656、a9 928 → 895）；代价 a3r +1，a8_r 最小二面角 0.99 → 0.62°。 |
| `Mesh::try_curve_slide` | 网格生成 | `src/meshgen/improve.rs` | 最终轮次：仍不达标四面体上位于直曲线的节点沿曲线在两个曲线邻点之间滑动，取使星形最差 AR 下降最多的位置；曲线形状不变。近似 AR>10 1,238 → 1,035，精确 36,631 → 36,532。 |
| `improve_doc_with` / `ApproximateInputs` | 网格生成 | `src/meshgen/improve.rs:945` | `fidelity.mode: approximate` 下的 S9（M-4.5b）：曲面光滑处的节点（所有面法向在 `sizing.feature_angle_deg` 以内）也可以收缩和滑动——向其曲面邻居光顺后再投影回输入曲面——它触及的每个面都保持在输入曲面的 `tolerance_frac` 倍对角线以内；锋利边、曲线和盒面仍然精确。 |
| `InputSurface` | 网格生成 | `src/meshgen/improve.rs:203` | 在均匀网格（格子尺寸 `max(平均边长, 容差)`）上分桶的输入曲面：`nearest(p, radius)` 给出半径内的最近点。 |
| `effective_arranged` | 网格生成 | `src/meshgen/effective_surface.rs` | 计划 LS-2 的交接：把 S2 排布中的面换成 `G_eff`（标签取自每个面的第一个参考来源，去掉不再使用的角点与点特征节点，曲线保留）。在 `fidelity.strategy: feature_envelope`（试验性，自本次起接受）下，流水线在 S2b 之后按对角线的 `tolerance_frac` 与 `volume_error_rel`（默认 1 %）构建 `G_eff`，S3–S9 对它剖分，并打印 `[LS-2]`。a1 在 2.5e-3 下：1,280 → 454 面，36,830 → 32,157 个四面体，最大偏差 4.28e-3（δ = 4.33e-3），体积 −0.66 %；a4：1,477,063 → 1,464,955 个四面体。两例 `[V1]`/`[V2]`/`[V3]`/`[V6]`/`[V9]`/`[V10]`/`[V12]` 全部 PASS；`[V13]` FAIL、`[V5]` WARN，因为它们仍按原始输入判定。 |
| `facet_split_fan`（扇心规则）/ `ResolutionLimited*` | 网格生成 | `src/meshgen/cdt.rs`、`src/pipeline/meshgen.rs` | (1) 面片切分扇各片的扇心还须使本格胞已生成的节点都不落在新扇面上（`[V3]` 的 1e-9；S8 坐标系对角线为 1）：各片独立选扇心，p1 在特征包络档下曾把一片的扇心落在兄弟片的扇面上（格胞 668078），形成 S8 修补拒绝的悬挂节点。业主 2026-11-06 决定（“悬挂节点必须修好”）：接受精确档 a6a_r 贴面率 −3.8e-6 的代价，矩阵其余算例逐项不变。(2) 计划 LS-5：K1 循环结束时仍未满足的细化请求——到达尺寸下限或用完轮数——写入第 11 阶段文档（`ResolutionLimitedCount`、`AdaptationRoundsExhaustedCount`、至多 16 个 `ResolutionLimitedPoints`），`[V12]` 以 `V12.resolution_limited` 报告（a8 1,496 / 88、a9 5,804 / 0、p1 2,140 / 17）。 |
| `simplify` / `certify_triangle` / `EffectiveSurface` / `EffectiveOptions` | 网格生成 | `src/meshgen/effective_surface.rs` | 计划 LS-2/LS-3 的第一部分；未接入流水线（contracts §5.1 拒绝 `feature_envelope`）。`simplify` 对带标签的参考三角汤（`G_ref`）按 QEM 代价收缩自由顶点的边——位于超过特征角的折边、标签边界、开口边、非流形边或扇不闭合处的顶点一律固定——只有在 link 条件成立、无翻面、不与其他面相交（精确 `orient3d`，接触也保守拒绝）、每个闭合标签的有符号体积在 `volume_error_rel` 内、且 `certify_triangle` 对不可变参考面双向证明（新面对足迹；足迹对新面加外圈）时才提交。队列按 `(cost, u, v)` 确定排序；每个面记录参考来源 `sources`。`certify_triangle`（numerics §6A）：若某个凸目标三角形到子三角形三个顶点都在 `delta` 内则接受（到凸集的距离是凸函数），若质心距离下界超过 `delta` 则拒绝，否则在最长边处剖分，受预算约束；UNKNOWN 永不接受。两端都自由时，保留端 `v` 先试 QEM 最优位置（`quadric_optimum`），再试原位。来源局部化：新面只保留包围盒在 `delta` 内的参考面，没被任何新面覆盖到的参考面挂到最近的新面，每个参考面始终有面跟踪。a1 球：`delta` 2e-3 时 1,280 → 798 面，1e-2 时 → 330 面（整片来源时为 936 / 640），事后逐面双向证书通过（只收缩到已有顶点时 2e-3 一次也收缩不了、1e-2 只到 874，因球被单向内削，1 % 体积预算先卡住）；立方体 12 个面全部保留。证书用包围盒剪枝，默认剖分预算 512；a1 在 1e-2 下约 5 秒，尚不适合大输入。 另一壁面——另一标签的面或法向相对的面——按精确三角形距离落在星形区域 `gap_factor`（10）×`delta` 内（排除两环邻面）时锁住该邻域（`refused_gap`，计划 §3.2 第 6 条）；新面法向还须与其所代表参考面的平均法向相差不超过特征角，因为细长面每步只转一点，既能通过逐步翻面检查也能通过距离证书（a1 在 1e-2 下这样造出 9 个朝内的面，是单球上触发间隙锁时发现的）。a1：1,280 → 798（2e-3）/ 318（1e-2）。 `simplify_locked` 另接收额外固定顶点（S2 曲线节点——绝不用 `corner_nodes`，它含所有点特征节点）。`RUSTMSPT_EFF_DIAG`（仅打印）在 S2b 后按 `fidelity.tolerance_frac` 对真实参考面运行：a1 在 1e-3 / 2.5e-3 / 5e-3 下 1,280 → 968 / 424 / 316 面，a4 → 1,082 / 482 / 302，p1 15,412 → 约 10,300（33–60 秒）；a2/a6a/a8 不变；a9 因 10δ 间隙锁随 δ 覆盖更多支杆，δ 越大简化越少。 第 6 条的实现：靠近另一壁面时以 `min(delta, 间隙 / gap_factor)` 认证（间隙按精确三角形距离测），只有接触才锁（`refused_gap`），其余计入 `tightened_by_gap`。a9 在 1e-3 / 2.5e-3 / 5e-3 下 7,748 → 7,268 / 7,144 / 7,164 面（硬锁 10δ 时为 7,326 / 7,604 / 7,748，δ 越大反而越少），相交拒绝 456 → 29。共面接触改用精确 2D 符号判定。a3 剩下的相交拒绝是真的：两交线节点间的新边落在立方体面内却偏离交线。 证书剖分预算为 128：p1 在 1e-3 下，512 时 5,344 面耗时 296 秒（证书 212 秒），128 时 8,048 面 40 秒，64 时 8,996 面 38 秒；先用质心初筛拒绝，两个方向并行认证（取最差结果，与线程数无关）。p1 的相交拒绝大多是真的：气孔约 7° 的刀刃让同一标签的对侧壁面紧挨收缩处。 相交检查放到最后，只对已通过证书的候选做（p1 约 6 万个候选中只拒 8 个，却最耗时），网格索引在改写星形区域前先删除其旧条目：p1 36 → 22 秒，面数不变。 certify_triangle 也按 Lipschitz 上界 d(c)+rho 接受，跨两目标公共边的面靠它证明。 收缩到被锁的 `v` 时只改 `u` 的面，来源与证书目标只取同标签的参考面：曾把星形区域扩到锁定曲线节点周围其他标签的面，覆盖了它们的来源，a12 的球面带上了立方体的标签（`[V9]` 46、`[V6]` 50、2,739 面偏离 G_eff；修复后 `[V9]` PASS、`[V6]` 9（精确档 2）、偏离 212（精确档 169））。 `body_frac`（流水线传入 `tolerance_frac`）还把每个标签的界限限制在其自身包围盒对角线的该比例内，使相对整个域很小的实体保持形状：p1 的十个气孔，误标单元 1,977 → 570，体积误差 0.99 % → 0.26 %（a1 1,280 → 752 面、34,336 个四面体）。 |
| `MeshGenResources` / `cpu_max` / `FidelityStrategy` / `check_memory` / `check_tets` | 网格生成 | `src/config/meshgen.rs`、`src/pipeline/meshgen.rs` | 计划 LS-1（contracts §5.1）。`meshgen.cpu_max` 让整个流水线在一个 Rayon 池中运行（`run_in_cpu_pool`；缺省或 -1 为全部线程），输出不变。`meshgen.resources`（未知键报错，`meshgen:` 本层现在同样报错）：`max_background_cells`（预检；阶梯格数，否则各轴 `ceil(E_i / (h_max_frac D))`）、`max_leaf_cells`（尺寸八叉树叶预算）、`max_adaptation_rounds`（K1 轮数）、`max_quality_passes`（S9）、`max_tets`（S8 与 S9 后）与 `memory_limit_mb`（S4/S5/S8/S9 处进程峰值）超限即以 `budget_exceeded` 结束且不交付网格；`max_steiner_per_cell`、`max_plc_attempts_per_cell`、`max_certificate_subtriangles` 在相应机制实现前（LS-3/LS-4）一律拒绝；`fidelity.strategy: feature_envelope` 自 LS-2 起以试验性方式接受（`effective_arranged`）。ConfigHash 现在也覆盖 `fidelity`、`cpu_max` 与 `resources`。 |
| `MeshGenFidelity` / `FidelityMode` | 网格生成 | `src/config/meshgen.rs:306` | `meshgen.fidelity: { mode: exact（默认）\| approximate, tolerance_frac: 1e-3 }`——网格要贴合哪个曲面（D-6，由用户选择）。`validate()` 拒绝 (0, 0.1) 以外的容差。 |
| `PointClassifier::merge_coplanar` / `polygons_of` | 网格生成 | `src/meshgen/classify.rs:655` | 按组分保存合并后的多边形（在 `restrict_to_active` 之后调用）；`polygons_of` 返回它们，未合并时返回三角形。内外判定仍读取三角形。 |
| `PointClassifier::polygons_near` / `cut::polygon_query_box` | 网格生成 | `src/meshgen/classify.rs` / `src/meshgen/cut.rs` | 由 `merge_coplanar` 建立的逐组分分桶网格，返回包围盒与查询盒相交的多边形（按下标升序）；`polygon_query_box` 为角点包围盒外扩最长边加面迹容差。S8 所有面迹与裁剪位置改用它而不是整张曲面：输出逐字节相同，a4 的 S8 从 122 s 降到 28 s。 |
| `refresh_split_interfaces` | 网格生成 | `src/meshgen/cut.rs:6975` | 悬挂节点修复之后，把不再被任何四面体承载的界面面替换为它在边上新节点处分出的两半，并重新计算两侧单元；修复会拆分一条边周围的所有四面体，包括该边上另一个带标签的面（a3：4 个 `[V12]` side_elems 失败）。 |
| `compact_unreferenced_nodes` | 网格生成 | `src/meshgen/cut.rs:5778` | S8 结尾：删除没有任何四面体引用的节点，并按原顺序重编号其余节点；a6a_r 曾带有一个被 S7 重复吸附、无单元使用的点阵节点（计划 M-2.6）。 |
| `write_inp` | 网格生成 | `src/meshgen/export.rs:83` | S11：把第 11 阶段契约文档写为 Abaqus INP——按 VTU 顺序的 C3D4、REGION/PARTITION 单元集、由 N_ID 生成的 COMPONENT 节点集、由几何 FaceTagSideElems 对与 X 的 FaceTagOrientation 生成的 IFACE_X_IN/OUT 面（X 的内侧与外侧），按 `materials:` 写截面（未映射键报错，除非 `elset-only`）。 |
| `split_interfaces` / `SplitNodes` | 网格生成 | `src/meshgen/export.rs:425` | `output.interface: split`：按节点星形扇区剪开选定的带标签界面，第一个扇区之外每个扇区一个副本，并映射回焊接编号。 |
| `parse_inp` | 网格生成 | `src/meshgen/export.rs:274` | 解析 S11 写出的 INP 子集（节点、单元、ELSET/NSET、单元面、实体截面），供 `[V10]` 使用。 |
| `c3d4_face_of` | 网格生成 | `src/meshgen/export.rs:64` | 给定三节点面在四面体中对应的 C3D4 面号（S1..S4）。 |
| `partition_tets` | 网格生成 | `src/meshgen/cut.rs:7694` | S10：跨越除片体面外的所有共享面对四面体做并查集泛洪，分区按最小四面体编号。 |
| `check_v10` | 网格生成 | `src/meshgen/verify.rs:1823` | [V10]：按身份将配套 INP 与契约文档交叉检查（节点、单元、集合、面、未映射审计），所有期望值均由文档重新计算。 |
| `compare_report` / `CompareMode` | 网格生成 | `src/meshgen/verify.rs:6535` | [V11]：两份文档按 strict（逐位一致）或 topology（坐标在 1e-6 diag 内、浮点在 1 % 内）比较，不含 ConfigHash；模式默认取第二个文件的 DeterminismMode。 |
| `compare_files` | 网格生成 | `src/pipeline/mesh_verify.rs:308` | `mesh-verify --compare A B [--mode]`：读入两者、运行 [V11]、打印/写出报告，FAIL 时返回 Err。 |
| `write_final` | 网格生成 | `src/pipeline/meshgen.rs:1530` | S11：写入第 11 阶段元数据，并在配置的输出路径写出交付的纯四面体体网格与 `_contract.vtu`。 |
| `SizingField::level_extent` | 网格生成 | `src/meshgen/sizing.rs:1406` | 某层单元的按轴边长：`root_size / 2^L * scale`——各轴拉伸使整数个单元铺满区域（计划 M-6.2）。 |
| `remove_flat_quad_tets` | 网格生成 | `src/meshgen/cdt.rs:3385` | 在小面检查之前从约束四面体化中去除平坦四面体：某顶点落在对边上时，拆分该边周围的所有四面体（Delaunay 保留完整的 Steiner 中点）；平坦四边形四面体通过把一侧金字塔 2-2 翻转到另一条对角线后删除；否则把平坦四面体及其面邻居组成的空腔保持边界不变、从其某个顶点重新锥化（星形检验、无平坦四面体、体积守恒）；三者都不适用时，移除平坦四面体中外壳与小面都不使用的那条边（`remove_edge`），仅当平坦四面体数量下降时保留。这类四面体会使小面读成被覆盖两次。参考算例 1 内部类 124 → 84，门控 a1 94.80 → 95.91 %，a3 +0.2 个百分点；去边一步：参考算例 1 被拒小面 406 → 226，门控贴面比例 94.956 → 95.346 %，a1 95.911 → 96.882 %。 |
| `delaunay_tets` | 网格生成 | `src/meshgen/cdt.rs:906` | 按升序键、严格球内判定对单元点做 Bowyer–Watson Delaunay；自计划 LS-7 起四面体带面邻接，点由定向行走定位（失败时退回扫描），空腔沿邻接扩展——空腔集合与整表扫描相同，规范化排序后的输出不变（`the_walking_delaunay_equals_the_scanning_one`）。 |
| `fill_by_front` | 网格生成 | `src/meshgen/cdt.rs:3137` | 用推进前沿加回溯，只用块自身的顶点（可另加一个内部点）对一个封闭块做四面体化：前沿三角形取其内侧的一个顶点，要求新四面体内不含其他顶点、新面不与前沿三角形相交，候选最少的面先处理；全部用精确符号判定，拒绝扁平四面体并校验体积；预算按工作量（顶点数 × 前沿面数）计。面片切分扇对没有任何扇心能看全的块使用它（计划 M-2.3）：a6a 背景12 L0 94.849 → 100.000 %，[V13] PASS；a8 背景12 L1 99.894 → 100.000 %，PASS；整矩阵与阶梯无退步。 |
| `loop_patch` | 网格生成 | `src/meshgen/cdt.rs:3753` | 两块面片切分块沿同一个简单环开口时，用环自身某个顶点作扇补洞（排除退化、重复、与冻结格面共面、与已有三角形相交的补片），补片同时给两块，然后才考虑按“鳍面切开的同一块”合并（计划 M-2.3）。矩阵：a12 cont 99.913 → 99.950 %，a9 [V6] 相邻违规 22 → 21，a9/a8_r/p1/a6b_r 小幅提升，矩阵与阶梯无退步。 环自身顶点作扇都不合格、且环偏离相邻切口面片平面不超过其尺寸的 `LOOP_PLANAR_FRAC`（5 %）时，改在环顶点平均位置投影到该平面处加一个点作扇（a3 背景8 L0 格胞 1122：[V6] 12 → 6）。 |
| `replace_tets` | 网格生成 | `src/meshgen/cdt.rs:1661` | 把升序下标 `removed` 处的四面体换成 `added` 之后的四面体表：保留者按原序，其后接新增者——即 `remove_edge` 与 `flip_two_three` 一贯的顺序。单独抽出，使搜索只为最终保留的那一步构造整表（计划 LS-7）。 |
| `remove_edge_local` | 网格生成 | `src/meshgen/cdt.rs:1679` | 不扫描、不复制的 `remove_edge`：给定该边的扇（升序四面体下标），返回替换四面体或相同的拒绝原因。`improve_dihedral` 与 `recover_facet_interior` 借索引评估多次删边，只为保留的那一次复制单元；输出逐字节不变（计划 LS-7）。 |
| `flip_two_three_local` | 网格生成 | `src/meshgen/cdt.rs:1921` | 不扫描、不复制的 `flip_two_three`：替换某面两个承载四面体的三个四面体，翻转被拒时返回 None（计划 LS-7）。 |
| `facet_plane` | 网格生成 | `src/meshgen/cdt.rs:4493` | §7.4 约束小面的单位法向、偏移量，以及"面位于小面上"的判定带宽：小面自身顶点到其平面的最大偏差（其边缘被吸附到面迹上，§6.43）加 `tol`。供小面覆盖检查、`regions_by_constraint` 与门控路径的界面归属使用；此前被吸附弯折的小面连自己的三角形都不被计入，A-3 上 90% 的"内部未被覆盖"拒绝都是这一假象。 |
| `constrained_tets_with_steiner` | 网格生成 | `src/meshgen/cdt.rs:3786` | 门控路径上的计划 M-2.1：先 `constrained_tets`，再最多三轮在约束上插入 Steiner 点——(a) 四面体化缺少的小面边的中点（两端同在一个单元面平面上时除外，J1），仅当 `intern` 真正新建节点时接受；(b) 网格边与小面平面在小面内部的交点；(c) 在薄四面体或小面内部未覆盖的拒绝时，为每个躺在单元面上的平坦四面体（单元面节点共圆）在单元内部插入一点，位于其中心向单元中心方向其最长边的四分之一处；(d) 在外壳恢复失败的拒绝时（"链接多边形没有有效三角化"、"边界与小面都不成立"），对每个不在冻结边界中的当前外壳面上方插入同样的点，使翻转变为金字塔翻转（负责人决定 D-11：门控 a8 99.12 → 99.78 %，a3 98.91 → 99.64 %，参考算例 1 95.73 → 97.70 %，代价为四面体 +1–8 %、a7a/a7b +28 %，薄片增多，留给 M-5）。拒绝时恢复小面与节点池，使小面分割扇形看到的与未经此步完全相同。边类拒绝 114 → 49（A-3）、25 → 2（A-6a）、1,835 → 1,454（A-8）。 |
| `facet_split_fan` | 网格生成 | `src/meshgen/cdt.rs:3038` | §7.4 的回退：用各组分的盖面把边界切成闭合碎块，每块用约束内核填充，或从其核内一点做扇形；没有盖面剩下的单元作为一个碎块（D-12）；躺在曲面里的边界三角形挪到能让碎块闭合的一侧（D-13）。 |
| `sorted_tri` | 网格生成 | `src/meshgen/cdt.rs:2819` | 三角形节点编号升序排列，作为与方向无关的键。 |
| `fan_facet_without_slivers` | 网格生成 | `src/meshgen/cdt.rs:2664` | 从使最薄三角形最不薄的顶点对小面做扇形三角化。 |
| `kernel_vertex_mean` | 网格生成 | `src/meshgen/cdt.rs:2704` | 闭合碎块核多面体顶点的平均，扇形顶点的最后候选。 |
| `manifold_components` | 网格生成 | `src/meshgen/cdt.rs:2779` | 只通过恰好被两个三角形共用的边连通，把三角形集合分开（拆开沿棱相接的两部分）。 |
| `fill_non_convex` | 网格生成 | `src/meshgen/cdt.rs:2712` | 把非星形碎块放进盒子用约束内核剖分再切出；失败时列出恢复不了的边。 |
| `coplanar_cap_outline` | 网格生成 | `src/meshgen/cdt.rs:5467` | 单一平面且无交汇的组分用其小面顶点的凸包作盖面（它们的并集就是截面）。 |
| `facet_within` | 网格生成 | `src/meshgen/cdt.rs:5570` | 点是否落在小面上或内部（按小面自身的平面带宽与轮廓）。 |
| `plc_attempt` | 网格生成 | `src/meshgen/cut.rs:8525` | 按 §7.2/§7.4 对给定冻结边界的门控单元剖分；落在单元棱上的轮廓顶点采用该棱上的表面节点（M-2.2），棱在小面平面内时可采用棱上任一节点；扇形回退的定侧函数读取同一份曲面记录；退化成线的小面被跳过并回滚其节点。 位于区域盒平面（晶格外包，以 `hull` 传入）上的面片不交给内核：该单元面没有相邻单元，其三角剖分已带有迹线——a12 被盒裁剪的立方体在那里留下 13/18 边形面片，外包无法恢复（网格化单元 12,847 -> 13,141，曲面贴合 0.99905 -> 0.99924）。把内部单元面上的面片也去掉会让 a3 丢一个覆盖采样点，未保留。 |
| `hull_diag` | 网格生成 | `src/meshgen/cut.rs:8360` | 仅打印（`RUSTMSPT_HULL_DIAG`）：统计被拒单元在自身面平面上新增的轮廓顶点。 |
| `split_diag_reason` | 网格生成 | `src/meshgen/cut.rs:8337` | 仅打印（`RUSTMSPT_SPLIT_DIAG`）：把 §7.4 拒绝与回退路径自身的拒绝合在一起。 |
| `constrained_face_triangulation` | 网格生成 | `src/meshgen/cdt.rs:1131` | 对单个点阵面做三角化，使每条迹线段都是边（§7.4 的面这一半）：以面本身为初始的 Delaunay，边上的点拆分面边，线段通过翻转恢复；返回前把零面积三角形（面内部与某条边共线的点，高度小于最长边的 1e-9）与其长边对面的邻居一起拆分。结果只取决于面本身（J1）。零面积拆分消除了参考算例 3 门控路径上的 `[V9]` 节点。 线段恢复从不翻转出三个角点都在面的同一条边上的三角形（边缘掩码）：a12 有一个面，其一条边位于立方体顶面内，沿该边有 40 个共线的迹点和约束线段；一次因舍入而被判为凸的翻转曾在该边上放下两个零面积三角形，留下两个悬挂节点和一个无法闭合的单元。 |
| `NodeArena::truncate` | 网格生成 | `src/meshgen/cdt.rs:126` | 丢弃前 `len` 个之后新建的所有节点（点、键与键索引）；Steiner 步骤的回滚。 |
| `CUT_VOLUME_TOLERANCE` / `CUT_MIN_DIHEDRAL_DEG` | 网格生成 | `src/meshgen/cut.rs:33/36` | 受保护试运行的 1% 体积容差，以及 §4.4 运行期 8 度二面角下限。 |
| `NodeSide` / `Escalation` | 网格生成 | `src/meshgen/cut.rs:43/54` | 母节点相对面片的位置，以及单元无法走 §6 路径的原因。 |
| `InterfaceFace` | 网格生成 | `src/meshgen/cut.rs:107` | 一个带标签的切割三角形及其 `(内侧, 外侧)` 单元对——预留的导出契约。 |
| `CutMesh` / `CutStats` / `CutOptions` | 网格生成 | `src/meshgen/cut.rs` | S8 的节点、四面体、记录、界面与升级清单；其诊断；其容差。 |
| `snk_split_quad` / `snk_diagonal_is_02` | 网格生成 | `src/meshgen/cut.rs` | SNK 规则（§4.1）：四边形的对角线取过其最小 `NodeKey` 顶点的那条。 |
| `prism_tets` / `prism_tets_with_diagonals` | 网格生成 | `src/meshgen/cut.rs` | 冻结的六模式棱柱表（§4.3）；仅对定理 T2 判为不可达的两组循环对角线返回 `None`。 |
| `FaceCutState` / `face_split` | 网格生成 | `src/meshgen/cut.rs` | §5.2 剪纸式面剖分表（含 `split_R`）；悬空切割状态返回 `None`。 |
| `CellCut` / `cut_tet` | 网格生成 | `src/meshgen/cut.rs` | §6 单面片四面体情形表——碎片、其侧别与界面三角形。 |
| `orient_positively` / `guarded_dry_run` | 网格生成 | `src/meshgen/cut.rs` | 规范定向修正，以及 §6 的受保护试运行（ARB-15）。 |
| `cut_lattice` / `cut_to_doc` | 网格生成 | `src/meshgen/cut.rs` | S8：切割所有被穿越单元、派生界面索引、升级其余单元；并编码 `s08_cut`。 |
| `FaceMesh` / `face_mesh` / `loop_fan` / `face_centroid` | 网格生成 | `src/meshgen/junction.rs` | 升级单元的面如何三角化——冻结表适用处用表，否则用面质心扇形。 |
| `FannedCell` / `fan_cell` / `cell_centroid` / `TET_FACES` | 网格生成 | `src/meshgen/junction.rs` | 重新划分升级单元的协调质心扇形（G6-0 采纳的回退方案）。 |
| `Stage` | 网格工具 | `src/meshgen/snapshot.rs:22` | 冻结的阶段枚举（0..=11）；亦为快照索引。 |
| `Stage::from_path` | 网格工具 | `src/meshgen/snapshot.rs:102` | 从快照文件名的 sNN 标记解析阶段。 |
| `should_emit` | 网格工具 | `src/meshgen/snapshot.rs:120` | 在 none/key/all 下是否产出某阶段。 |
| `snapshot_path` | 网格工具 | `src/meshgen/snapshot.rs:147` | <stem>.debug/<stem>_sNN_<name>.vtu 路径（Quality 带 _r<N>）。 |
| `SnapshotMeta` | 网格工具 | `src/meshgen/snapshot.rs:195` | stamp_metadata/emit_snapshot 的打标输入集合。 |
| `stamp_metadata` | 网格工具 | `src/meshgen/snapshot.rs:232` | 将完整 §2.4 元数据块打标到快照文档。 |
| `emit_snapshot` | 网格工具 | `src/meshgen/snapshot.rs:295` | 打标元数据，然后写出 R4 定义的一对文件：以普通名交付的仅四面体体网格，以及紧邻其旁的混合单元契约文档。返回交付文件的路径。 |
| `warn_if_large` | 网格工具 | `src/meshgen/snapshot.rs:348` | 尺寸 WARN：snapshots=all + 估计 >5 M 四面体。 |
| `VerifyOptions` | 网格工具 | `src/meshgen/verify.rs:769` | 文档之外的验证器输入：expected_stage、delivered（严格区域盒）、surfaces。 |
| `verify_with_options` | 网格工具 | `src/meshgen/verify.rs:809` | 带阶段上下文的验证；s00-s03 跳过仅体网格 [V7]/[V8]/[V13]。 |
| `BoundaryFace` | 网格工具 | `src/meshgen/verify.rs:4135` | [V13] 眼中的一个材料边界面：面积、局部边长、距离与带符号偏移。 |
| `FidelityAcc` | 网格工具 | `src/meshgen/verify.rs:4167` | [V13] 按面积加权的逐分量累加器。 |
| `absorb` | 网格工具 | `src/meshgen/verify.rs:4184` | 将一个边界面折叠进 [V13] 累加器。 |
| `check_v13` | 网格工具 | `src/meshgen/verify.rs:4238` | [V13] 界面保真度：从体网格读出材料边界并与输入曲面比对（计划中的 P3）。 |
| `GpuClipPlane` | 网格工具 | `src/gpu/scene_render.rs:53` | GPU 场景预览的可选半空间裁剪（平滑切割）。 |
| `GpuSceneOptions` | 网格工具 | `src/gpu/scene_render.rs:60` | GPU 专用开关：裁剪平面、叠加线段、标记。 |
| `GpuScenePipeline` | 网格工具 | `src/gpu/scene_render.rs:85` | 离屏 GPU 场景预览：带颜色的 TriangleList + LineList 叠加，均支持裁剪平面丢弃。 |
| `GpuScenePipeline::render` | 网格工具 | `src/gpu/scene_render.rs:355` | 以不透明预览方式渲染单相机单场景。 |
| `GpuScenePipeline::render_views` | 网格工具 | `src/gpu/scene_render.rs:383` | 批量视图：几何数据仅上传一次，供所有相机复用。 |

**总计：422 个已记录行**（函数、方法、结构体、枚举、常量以及紧密相关 API 组合行），覆盖整个参考文档树。

## 关于数量的说明

- 仅测试函数有意排除；本索引覆盖生产代码。
- 紧密耦合的 API（如 DD 算术与排布记录类型）合并在同一行。
- 不同模块中的同名辅助函数是独立定义，并非重复项。

## 参考文档

| 文档 | 覆盖范围 |
|---|---|
| [core-and-compute.md](core-and-compute.md) | 入口、核心类型、计算策略 |
| [config.md](config.md) | YAML 配置与反序列化辅助函数 |
| [geometry-core.md](geometry-core.md) | 核心几何、空间网格、STL 渲染 |
| [geometry-volume-collision.md](geometry-volume-collision.md) | 体积、碰撞、锻造 |
| [geometry-analysis.md](geometry-analysis.md) | 指标与 S2 |
| [gpu.md](gpu.md) | 特性门控 GPU 路径 |
| [io.md](io.md) | STL/TIFF/RAW I/O |
| [mesh-render-and-vtu.md](mesh-render-and-vtu.md) | 契约 VTU 与体网格渲染 |
| [mesh-verify.md](mesh-verify.md) | 验证目录与报告 |
| [meshgen.md](meshgen.md) | mesh 配置及 S0/S1/G2-1..G2-3 |
| 流水线参考页 | 按主题划分的流水线实现 |

## 另请参阅

- [算法文档](../algorithms/) —— 对 S2 相关、模拟退火、FFD 锻造、目标粒径分布、PCA 体数据对齐、空间网格碰撞以及网格裁剪/体积分数的概念性说明。
- [示例文档](../examples/) —— 各流水线的逐步走查，附真实捕获的输出。
- [AGENTS.md](../../../AGENTS.md) —— 这些文档所依据的 `AI-FUNC-SUMMARY` 注释约定，以及保持两者同步的要求。
| `BandPair` | 网格生成 | `src/meshgen/thin.rs:73` | 一对匹配的壁面顶点，塌缩后携带其边缘节点（SPEC §8.1 不变式 B1）。 |
| `BandTemplate` | 网格生成 | `src/meshgen/thin.rs:104` | 单元取用了冻结 §8.2 条带表的哪一行，以及其 `regime` 单元数组编码。 |
| `BandFailure` | 网格生成 | `src/meshgen/thin.rs:140` | 条带单元无法按其表行剖分的原因。 |
| `BandCellMesh` | 网格生成 | `src/meshgen/thin.rs:157` | 一个已剖分的条带单元：四面体、模板、阶梯级别、质量与体积误差。 |
| `snk_cell_diagonals` | 网格生成 | `src/meshgen/thin.rs:200` | Rule SNK 在条带单元三条对边四边形上的对角线选择。 |
| `band_cell_boundary` | 网格生成 | `src/meshgen/thin.rs:242` | 条带单元的闭合边界三角化——所有模板的推导来源。 |
| `enclosed_volume` | 网格生成 | `src/meshgen/thin.rs:274` | 一致定向闭合三角化所围的体积（条带试运行的比较目标）。 |
| `band_cell_table` | 网格生成 | `src/meshgen/thin.rs:304` | 冻结的 SPEC §8.2 条带表，以塌缩点对数为索引。 |
| `mesh_band_cell` | 网格生成 | `src/meshgen/thin.rs:424` | 在给定对角线下按表剖分一个条带单元，并做定向、二面角与体积校验。 |
| `steiner_band_cell` | 网格生成 | `src/meshgen/thin.rs:470` | §4.4 阶梯的末级：把单元自身边界锥化到 Steiner 顶点。 |
| `band_cell_centroid` | 网格生成 | `src/meshgen/thin.rs:809` | 条带回退所锥化的 Steiner 点——单元形心。 |
| `mesh_band_layer` | 网格生成 | `src/meshgen/thin.rs:968` | 剖分整个条带层：先查表，再成对协商翻转，再 Steiner，最后区域降级。 |
| `predict_band_quality` | 网格生成 | `src/meshgen/thin.rs:581` | 剖分之前，用 SPEC §8.2 标称单元预测条带的单元质量。 |
| `band_ladder` | 网格生成 | `src/meshgen/thin.rs:750` | 针对单个薄区域的 PLAN §10.11 五级 FEM 感知阶梯。 |
| `ThinOptions` | 网格生成 | `src/meshgen/thin.rs:659` | S8b 的可调项：二面角与长宽比门限、FEM 剖面、高度下限与降级占比。 |
| `MeshGenThin` | 网格工具 | `src/config/meshgen.rs:157` | `meshgen.thin` 配置块：条带门限、高度下限、降级占比与体元回退策略。 |
| `Slab` | 网格生成 | `src/meshgen/thin.rs:1154` | 条带单元的边界三角形属于哪一层：近侧、间隙、远侧。 |
| `BandDecline` | 网格生成 | `src/meshgen/thin.rs:1326` | 单元为何不属于双切规则覆盖的夹层情形；逐次运行计数并报告。 |
| `BandCellPlan` | 网格生成 | `src/meshgen/thin.rs:1318` | 已切分的夹层单元：三个闭合层，以及间隙层的三对匹配点对。 |
| `band_face_split` | 网格生成 | `src/meshgen/thin.rs:1189` | 双切面剖分规则：把每条被切边带两个切点的面剖分为角部／条带／剩余三部分。 |
| `close_open_surface` | 网格生成 | `src/meshgen/thin.rs:1253` | 用未配对有向边所构成的环把开放的定向三角化封闭。 |
| `split_band_cell` | 网格生成 | `src/meshgen/thin.rs:1357` | 把夹层单元切分为三个闭合层，并给出间隙层的匹配点对。 |
| `ThinContext` / `ThinRegime` | 网格生成 | `src/meshgen/thin.rs` | S3->S8b 的桥接：按排布面索引的薄区编号、生效薄区制式、配对类别编码、`t_sheet`，以及 `collapse_sheets` 是否开启。 |
| `thin_context` | 网格生成 | `src/meshgen/gapfield.rs:3128` | 把 S3 的薄区归约为按排布面查表的形式，并映射每个薄区的**两侧**壁面。 |
| `pair_class_code` | 网格生成 | `src/meshgen/gapfield.rs:3189` | 某个 `PairClass` 对应的 `ThinRegionPairClass` 编码（SPEC contracts §2.3）。 |
| `FACE_TAG_INTERFACE` / `FACE_TAG_SHEET` / `FACE_TAG_BOX_CAP` | 网格生成 | `src/meshgen/cut.rs` | S8 写出的 `FaceTagKind` 取值；此前切割阶段一直硬编码为 `0`。 |
| `face_is_single_patch` | 网格生成 | `src/meshgen/cut.rs:6747` | 切割某个面的各组件是否描述同一张曲面（逐边切割节点映射完全相同），从而可套用 §5.2 的表。 |
| `collapsed_sheet_rim` | 网格生成 | `src/meshgen/cut.rs:6765` | 塌缩薄片的边缘曲线——两端点均位于塌缩区域终止处的边界边。 |
| `CURVE_KIND_RIM` | 网格生成 | `src/meshgen/cut.rs:120` | 边缘对应的 `CurveKind` 取值（SPEC contracts §2.3）。 |
| `nodes_on_rim` | 网格生成 | `src/meshgen/cut.rs:6720` | 位于排布边缘曲线容差范围内的网格节点——开放薄片允许终止的位置。 |
| `expected_volume` | 网格生成 | `src/meshgen/verify.rs:3733` | 在更高优先级实体取走各自份额后，某组件应得的体积，采用分层采样估计。 |
| `TriIndex::contains` | 网格生成 | `src/meshgen/verify.rs:3690` | 用广义绕数判定点是否位于三角形集合内部——射线奇偶性在自相交曲面上无定义。 |
| `connected_shells` | 网格生成 | `src/meshgen/verify.rs:3844` | 按共享顶点位置把三角形集合划分为若干壳，使并集的每个组成部分可以各自定界。 |
| `sampled_volume` | 网格生成 | `src/meshgen/verify.rs:3800` | 并集正确的体积估计：在每个壳自身的包围盒内采样，并把每个采样点计入第一个包含它的壳。 |
| `ChildTets` | 网格生成 | `src/meshgen/cut.rs:1004` | 单个单元按 §6 表格行生成的子单元；最大的一行（情形 D）为 8 个。 |
| `volume_only` | 输入输出 | `src/io/vtu.rs:785` | 由混合单元文档派生出的**交付**用仅四面体文档：逐单元数组同步筛选，带回共享编号的 `GlobalPointId`，并重述 `Counts` 以免派生文件自我描述失真。 |
| `ArrayData::select_tuples` | 输入输出 | `src/io/vtu.rs:741` | 仅保留索引通过保留掩码的元组，生成新数组。 |
| `contract_path` | 网格生成 | `src/meshgen/snapshot.rs:333` | 交付体网格旁的辅助混合单元文档路径：`<stem>_contract.vtu`。 |
| `polygon_soup_centroid` | 网格生成 | `src/meshgen/cut.rs:960` | 闭合三角形集合的形心——各层扇形锥化所用的顶点。 |
| `KEY_ORDER_REFINEMENT` | 网格生成 | `src/meshgen/cut.rs:68` | S8 的排序键比焊接网格细多少（SPEC §1.2 Rule K-O）。 |
| `REGIME_NORMAL` | 网格生成 | `src/meshgen/cut.rs:65` | 普通单元的 `regime` 单元数组编码。 |

| `PointClassifier` | `src/meshgen/classify.rs:502` | S6 用于判定的逐实体分量几何，与 S8 共享，使得在晶格没有顶点的位置也能对碎片采样（SPEC §7.5）。 |
| `classify_lattice_with` | `src/meshgen/classify.rs:721` | 针对调用方已构建的 `PointClassifier` 运行 `classify_lattice`，投影网格只构建一次。 |
| `seed_record` | `src/meshgen/cut.rs:5613` | 以内部采样确定升级单元碎片的归属，而非继承父单元尚未裁决的记录。 |
| `curve_sources` | `src/meshgen/sizing.rs:724` | 沿每条锁定曲线加密，使单元至多跨越一条曲线；这是两条弦高准则无法表达的邻近性准则。 |
| `curve_coverage` | `src/meshgen/snap.rs:714` | 有多少锁定曲线线段真正被网格边链覆盖；`[SNAP-CURVE]` 背后的测量。 |
| `split_soup_by_surface` | `src/meshgen/junction.rs:347` | 按单张曲面划分升级单元的边界三角汤，并报告它留下的**每一个**封盖环（SPEC §7.6）；三个角点全部落在曲面上的三角形交由调用方的形心判别。 |
| `open_boundary_loops` | `src/meshgen/junction.rs:188` | 将三角汤中只被使用一次的边按孔洞串成环；对夹断或分叉的孔洞予以拒绝。按无向计数，因为三角汤没有一致的绕向。 |
| `split_soup_components` | `src/meshgen/junction.rs:280` | 将三角汤拆分为按边连通的各块，并以最小节点号排序——两道壁面会把外侧留成两块互不相连的实体。 |
| `curve_pierce_points` | `src/meshgen/cut.rs:9330` | 门 G6-0：按晶格面给出锁定曲线刺穿该面的位置，以该面自身角点为键。 |
| `curve_mesh_edges` | `src/meshgen/cut.rs:9408` | 按锁定曲线给出沿其分布的网格棱——两端点与中点都须落在曲线上；每条棱只发一个单元。 |
| `nodes_on_curve` | `src/meshgen/cut.rs:9482` | 门 G6-0：已经落在锁定曲线上的网格节点——严格取内部的刺穿判定对这种情形不会报告任何结果。 |
| `fan_from_walk_node` | `src/meshgen/cut.rs:9532` | 以边界走线自身的某个节点为扇心三角化该面；任一三角形退化时返回 None。 |
| `segment_pierces_triangle` | `src/meshgen/cut.rs:9568` | 线段严格穿过三角形内部的位置——排除仅触及边界与共面的情形。 |
| `curve_segments` | `src/pipeline/meshgen.rs:1444` | 门 G6-0 的输入：排布中全部锁定曲线的折线段。 |
| `locked_curves` | `src/pipeline/meshgen.rs:1468` | 同一批曲线的完整形式——种类、分量集合、径向面片数与折线——供 VTU 曲线表与 `[V9]` 使用。 |
| `soup_volume` | `src/meshgen/cut.rs:9675` | 闭合三角汤所围体积，对任意形状均精确：先以广度优先遍历定向，再作带符号求和。 |
| `fan_is_sound` | `src/meshgen/cut.rs:9647` | 三角汤的每个三角形与其自身形心是否构成非退化四面体——即 `orient_positively` 丢弃时所问的精确问题。 |
| `cell_fan_is_conforming` | `src/meshgen/cut.rs:9756` | §7.6 各碎片扇形化后得到的四面体彼此之间是否协调——即在单元提交之前先对它自己提出 `[V3]` 的两项检查。 |
| `fan_is_simple` | `src/meshgen/cut.rs:9611` | 多边形的扇形化是否恰好覆盖它一次：每个三角形非退化且绕向一致。 |
| `fan_cap` | `src/meshgen/cut.rs:9210` | 从盖多边形自身顶点中选一个能干净三角剖分的作扇形化；若无则返回 None。 |
| `fan_swallows_vertex` | `src/meshgen/cut.rs:9290` | 扇形化的任一条边是否穿过了不属于该三角形的多边形顶点。 |
| `split_escalated_cell` | `src/meshgen/cut.rs:8345` | 对每个穿越分量施加 §7.6，由孔洞拓扑与扇形体积检查守护；失败时回退到整体扇形。 |
| `crossed_face` | `src/meshgen/cut.rs:6505` | 描述被面片穿过的面：每两个切割节点给出一条弦，同一分量留下四个节点时给出两条嵌套弦，两条弦互相穿插时给出相遇点。 |
| `ACTIVE_FACE_PROBE` | `src/meshgen/classify.rs:60` | 判断某个面是否埋在其自身自相交分量内部时，向两侧偏移的探测距离。 |
| `crossed_face_mesh` | `src/meshgen/junction.rs:560` | 以两条弦为边三角化该面：相交时分四个扇区，不相交时分三块多边形。 |
| `chord_meeting_point` | `src/meshgen/junction.rs:479` | 一个面上两条弦的相遇点——S2 交线穿刺该面之处。 |
| `fan_polygon` | `src/meshgen/junction.rs:526` | 从最小键顶点扇形化面的一个凸子多边形。 |
| `fan_volume` | `src/meshgen/cut.rs:9857` | 闭合多边形三角汤所围的体积，以内部锥点上的无符号和计算。 |
| `declare_contact_components` | `src/meshgen/cut.rs:7110` | 为落在重合排布面片上的每个网格面声明该面片所属的全部分量。 |
| `point_on_triangle` | `src/meshgen/cut.rs:7073` | 判断一点是否落在三角形的 `eps` 之内（平面距离加重心坐标包含性）。 |
| `contact_patches` | `src/pipeline/meshgen.rs:1519` | S2 的多标记排布面，作为三角形与其分量集合的配对——排布阶段的重合信息进入 S8 的唯一通道。 |
| `DEFAULT_MAX_WIREFRAME_EDGES` | `src/geometry/render_scene.rs:121` | 输出线框线段数的默认上限；超出后按步长细化，绝不截断。 |

| `PreparedMeshQuery` | Geometry Analysis | `src/geometry/mesh_query.rs:20` | Immutable cached CPU parity query. |
| `PreparedMeshQuery::new` | Geometry Analysis | `src/geometry/mesh_query.rs:29` | Prepare bbox and triangle BVH. |
| `PreparedMeshQuery::bbox` | Geometry Analysis | `src/geometry/mesh_query.rs:68` | Return cached whole-mesh bbox. |
| `PreparedMeshQuery::contains_point` | Geometry Analysis | `src/geometry/mesh_query.rs:73` | Query parity with reusable hit scratch. |
| `MeshQueryScratch` | Geometry Analysis | `src/geometry/mesh_query.rs:7` | Reusable hits and triangle-test counter. |
| `build_nodes` | Geometry Analysis | `src/geometry/mesh_query.rs:144` | Build median BVH with preorder escape links. |
| `ray_reaches_box` | Geometry Analysis | `src/geometry/mesh_query.rs:195` | Conservative positive-ray slab test. |
| `VoxelS2` | Geometry Analysis | `src/geometry/s2.rs:1371` | Owned reusable occupancy grid. |
| `VoxelS2::new` | Geometry Analysis | `src/geometry/s2.rs:1475` | Prepare CPU occupancy once. |
| `VoxelS2::calculate` | Geometry Analysis | `src/geometry/s2.rs:1498` | Compute exact or voxel MC on shared grid. |
| `calculate_s2_mesh_mc_seeded` | Geometry Analysis | `src/geometry/s2.rs:1274` | Reproducible sample-block mesh MC. |
| `try_calculate_s2_gpu_exact` | Geometry Analysis | `src/geometry/s2.rs:1616` | Fallible GPU exact with checked dimensions. |

| `SpatialGrid::remove` | Geometry Core | `src/geometry/spatial.rs:84` | Remove all item cell references. |
| `SpatialGrid::update` | Geometry Core | `src/geometry/spatial.rs:97` | Replace one item membership. |
| `SpatialQueryScratch` | Geometry Core | `src/geometry/spatial.rs:5` | Retained neighbors and membership storage. |
| `SpatialGrid::query_into` | Geometry Core | `src/geometry/spatial.rs:136` | Fill reusable query scratch. |

| `PackCollider` | Pipeline Packing | `src/pipeline/pack.rs:59` | 缓存的碰撞体 bbox 与形状。 |
| `PackCollider::new` | Pipeline Packing | `src/pipeline/pack.rs:66` | 只准备一次碰撞形状。 |
| `PackCollider::blocks` | Pipeline Packing | `src/pipeline/pack.rs:74` | 缓存的重叠或间隙判定；更新 PackQueryStats 计数。 |
| `bbox_may_block` | Pipeline Packing | `src/pipeline/pack.rs:105` | 精确判定自身的 bbox 拒绝（可选 bbox）。 |
| `periodic_image_shifts` | Pipeline Packing | `src/pipeline/pack.rs:116` | 按 `generate_periodic_ghosts` 顺序给出周期平移及平移后 bbox。 |
| `PackImage` | Pipeline Packing | `src/pipeline/pack.rs:150` | 已接受颗粒或 `(particle_id, shift)` 镜像，碰撞体按需构建。 |
| `PackScene` | Pipeline Packing | `src/pipeline/pack.rs:157` | 镜像存储、增量网格、无 bbox 列表与 ghost 构建计数。 |
| `PackScene::new` | Pipeline Packing | `src/pipeline/pack.rs:166` | 创建使用 domain/8 网格的空存储。 |
| `PackScene::build_ghost` | Pipeline Packing | `src/pipeline/pack.rs:177` | 平移并准备一个镜像（计数）。 |
| `PackScene::collider` | Pipeline Packing | `src/pipeline/pack.rs:185` | 线程安全的惰性镜像碰撞体。 |
| `PackScene::reachable` | Pipeline Packing | `src/pipeline/pack.rs:194` | bbox 在 gap 下可能阻挡查询的镜像；在 PackQueryStats 中计数。 |
| `PackScene::blocks_any` | Pipeline Packing | `src/pipeline/pack.rs:221` | 对可达镜像串行/并行 any()。 |
| `PackScene::candidate_images` | Pipeline Packing | `src/pipeline/pack.rs:246` | 完整旧版可行性判定，候选及已接受镜像均惰性实例化。 |
| `PackScene::insert` | Pipeline Packing | `src/pipeline/pack.rs:278` | 记录已接受颗粒及其镜像描述。 |
| `PackScene::image_stats` | Pipeline Packing | `src/pipeline/pack.rs:302` | 存储镜像数、已实例化 ghost 数、ghost 构建数。 |
| `PackPipeline::run_in_pool` | Pipeline Packing | `src/pipeline/pack.rs:444` | Packing work under configured pool. |

| `MeasurePipeline::run_in_pool` | Pipeline Core | `src/pipeline/measure.rs:83` | Method-specific measurement in configured pool. |

| `configured_mode` | Core & Compute | `src/compute/policy.rs:138` | Resolve strict environment override. |
| `resolve_execution` | Core & Compute | `src/compute/policy.rs:158` | Resolve method support, workload budget and fallback. |

| `GridPlan` | GPU | `src/gpu/runtime.rs:170` | Checked two-dimensional grid dispatch. |
| `grid_plan` | GPU | `src/gpu/runtime.rs:177` | Validate product, buffer and dispatch limits. |
| `GpuVoxelPipeline::voxelize_limited` | GPU | `src/gpu/voxel.rs:357` | Fallible voxel execution with bounded dispatch. |

| `particle_at_prepared` | Pipeline Placement | `src/pipeline/placement_labels.rs:326` | First particle in ordered cached candidates. |
| `LABEL_SLAB_VOXELS` | Pipeline Placement | `src/pipeline/placement_labels.rs:46` | 每个标签切片块的目标体素数（4,194,304）。 |
| `label_dims` | Pipeline Placement | `src/pipeline/placement_labels.rs:111` | 标签网格尺寸，含溢出检查。 |
| `LabelQuery` | Pipeline Placement | `src/pipeline/placement_labels.rs:124` | 所有切片块共享的颗粒查询、bbox 网格与 void。 |
| `LabelQuery::new` | Pipeline Placement | `src/pipeline/placement_labels.rs:136` | 每次运行只准备一次查询上下文。 |
| `LabelQuery::centre` | Pipeline Placement | `src/pipeline/placement_labels.rs:170` | 体素中心世界坐标。 |
| `LabelQuery::fill_slab` | Pipeline Placement | `src/pipeline/placement_labels.rs:184` | 将一个 z 切片块分类写入 phase/id 缓冲。 |
| `write_label_stacks` | Pipeline Placement | `src/pipeline/placement_labels.rs:257` | 按切片块流式写出两个标签 TIFF。 |

| `map_vertices` | Geometry Core | `src/geometry/mesh_ops.rs:251` | Serial or parallel independent vertex mapping. |

| `forge_owned` | Geometry Volume/Collision | `src/geometry/forging.rs:68` | Ownership-consuming FFD and ROI transform. |

| `load_stl_from_reader` | I/O | `src/io/stl.rs:229` | Forward-reader STL: streamed ASCII lines and bounded binary records. |
| `AsciiStlBuilder` | I/O | `src/io/stl.rs:81` | ASCII STL 增量状态：顶点、面、待组面顶点、去重表。 |
| `AsciiStlBuilder::push_line` | I/O | `src/io/stl.rs:90` | 按原 lossy/trim/vertex 规则处理一行原始字节。 |
| `parse_ascii_stream_or_binary` | I/O | `src/io/stl.rs:112` | 逐行流式解析 ASCII STL，未得到三角形时对保留字节回退 binary。 |
| `TiffPageEncoder` | I/O | `src/io/volume.rs:656` | 基于借用可 seek writer 的增量多页 TIFF 编码器。 |
| `TiffPageEncoder::new` | I/O | `src/io/volume.rs:666` | 写入 TIFF 头并固定页尺寸与类型。 |
| `TiffPageEncoder::write_slices` | I/O | `src/io/volume.rs:694` | 以连续页追加完整 z 切片。 |
| `load_stl_hashed` | I/O | `src/io/stl.rs:242` | Single-pass STL parsing and raw digest. |
| `parse_binary_reader` | I/O | `src/io/stl.rs:157` | Read binary triangle records with incremental deduplication. |
| `read_stl_record` | I/O | `src/io/stl.rs:191` | Read complete record or report truncation. |
| `HashingReader` | I/O | `src/io/hash.rs:50` | Incremental digest over delivered bytes. |
| `HashingReader::new` | I/O | `src/io/hash.rs:58` | Wrap forward reader for hashing. |
| `HashingReader::finish` | I/O | `src/io/hash.rs:67` | Return digest and consumed byte count. |

| `stl_paths` | I/O | `src/io/stl.rs:267` | List STL paths in existing directory order. |

| `merge_prepared_particles` | Pipeline Optimize | `src/pipeline/optimize.rs:123` | Merge geometry and assign stable particle vertex ranges. |

| `FftWorkspace` | Geometry Analysis | `src/geometry/s2.rs:790` | Reusable FFT plans and complex arrays. |
| `FftWorkspace::new` | Geometry Analysis | `src/geometry/s2.rs:804` | Construct dimension-specific FFT workspace. |
| `FftWorkspace::array_bytes` | Geometry Analysis | `src/geometry/s2.rs:819` | Report retained complex-array capacities. |
| `with_fft_correlation` | Geometry Analysis | `src/geometry/s2.rs:965` | Evaluate occupancy FFT with bounded cache retention. |

| `FFT_RETAIN_BYTES` | Geometry Analysis | `src/geometry/s2.rs:508` | Maximum retained FFT array bytes per calling thread. |
| `smooth_fft_length` | Geometry Analysis | `src/geometry/s2.rs:519` | 不小于给定值的最小 2,3,5-平滑长度。 |
| `padded_fft_dims` | Geometry Analysis | `src/geometry/s2.rs:556` | 各轴 >= 2N-1 的平滑填充。 |
| `ExactCpuMethod` | Geometry Analysis | `src/geometry/s2.rs:566` | CPU exact 内核选择（Fft/Direct）。 |
| `ExactCpuPlan` | Geometry Analysis | `src/geometry/s2.rs:573` | 模型成本、工作集与所选 CPU exact 内核。 |
| `ExactCpuPlan::selected_bytes` | Geometry Analysis | `src/geometry/s2.rs:588` | 所选内核的工作集。 |
| `ExactCpuPlan::fits_budget` | Geometry Analysis | `src/geometry/s2.rs:596` | 所选内核是否满足预算。 |
| `ExactCpuPlan::describe` | Geometry Analysis | `src/geometry/s2.rs:601` | 单行可观测计划描述。 |
| `exact_shell_work` | Geometry Analysis | `src/geometry/s2.rs:623` | 域内偏移数、精确直接配对工作量、最大壳。 |
| `fft_working_set_bytes` | Geometry Analysis | `src/geometry/s2.rs:695` | checked FFT 峰值字节估计。 |
| `direct_working_set_bytes` | Geometry Analysis | `src/geometry/s2.rs:717` | checked 直接法峰值字节估计。 |
| `plan_exact_cpu` | Geometry Analysis | `src/geometry/s2.rs:733` | 按成本模型/预算在 FFT 与直接法间选择。 |
| `cached_exact_plan` | Geometry Analysis | `src/geometry/s2.rs:773` | 每个键复用并记录一次 exact 计划。 |
| `offset_in_domain` | Geometry Analysis | `src/geometry/s2.rs:1028` | 位移是否留下合法体素对。 |
| `direct_pair_counts` | Geometry Analysis | `src/geometry/s2.rs:1125` | 按 z 段统计单个位移的整数 (hits, valid)。 |
| `OccupancyBits` | Geometry Analysis | `src/geometry/s2.rs:1035` | 沿 z 每体素一位打包的占据场。 |
| `shifted_and_count` | Geometry Analysis | `src/geometry/s2.rs:1065` | 单个打包行上的移位 AND + popcount 配对计数。 |
| `direct_pair_counts_bits` | Geometry Analysis | `src/geometry/s2.rs:1092` | 在打包行上统计单个位移的整数 (hits, valid)。 |
| `finish_exact_curve` | Geometry Analysis | `src/geometry/s2.rs:1157` | 汇总、插值并固定 S2(0)。 |
| `VoxelS2::calculate_exact_with` | Geometry Analysis | `src/geometry/s2.rs:1482` | 指定 CPU 内核计算 exact S2。 |
| `DEFAULT_CPU_EXACT_BUDGET_BYTES` | Geometry Analysis | `src/geometry/s2.rs:512` | 默认 CPU exact 工作集预算（768 MiB）。 |
| `NS_PER_FFT_UNIT` | Geometry Analysis | `src/geometry/s2.rs:513` | 校准的每 P*log2(P) 单位 FFT 成本（ns）。 |
| `FFT_PARALLEL_EFFICIENCY` | Geometry Analysis | `src/geometry/s2.rs:514` | FFT 并行效率模型参数。 |
| `NS_PER_DIRECT_PAIR` | Geometry Analysis | `src/geometry/s2.rs:515` | 校准的每访问配对直接法成本（ns）。 |
| `DIRECT_PARALLEL_EFFICIENCY` | Geometry Analysis | `src/geometry/s2.rs:516` | 直接法并行效率模型参数。 |

| `GpuShellS2Pipeline::resize_batch_buffers` | `src/gpu/s2_shell.rs:320` | Shell batch buffer capacity management; occupancy retained. |

| `GpuShellS2Pipeline::release_batch_capacity` | `src/gpu/s2_shell.rs:357` | Shell batch buffer capacity management; occupancy retained. |

| `MeshRenderPipeline::with_worker_pool` | `src/pipeline/mesh_render.rs:201` | Execute scene preparation, rendering and fallback within the worker budget. |

| `MeshRenderPipeline::run_in_pool` | `src/pipeline/mesh_render.rs:226` | Execute scene preparation, rendering and fallback within the worker budget. |

| `SceneRenderMemory::plan` | `src/compute/render_memory.rs:20` | Checked scene preview workset, budget and buffer planning without allocation. |
| `scene_strip_rows` | `src/compute/render_memory.rs:114` | 选出场景预览工作集能放进可选 MiB 预算的最高水平条带（二分得到精确边界）；整图放得下时返回整图高度，一行都放不下时报错。 |

| `SceneRenderMemory::check_budget` | `src/compute/render_memory.rs:77` | Checked scene preview workset, budget and buffer planning without allocation. |

| `SceneRenderMemory::check_buffers` | `src/compute/render_memory.rs:93` | Checked scene preview workset, budget and buffer planning without allocation. |

| `mc_evaluation_peak` | `src/compute/mc_memory.rs:21` | Check logical MC peak including retained capacity and pending uploads. |
| `mc_evaluation_peak_batched` | `src/compute/mc_memory.rs:35` | `src/compute/mc_memory.rs` | 以半径批大小（每次派发的半径数）为参数的 `mc_evaluation_peak`。 |
| `mc_largest_batch` | `src/compute/mc_memory.rs:97` | `src/compute/mc_memory.rs` | MC 峰值在 MiB 上限内的最大半径批（1..=128）；只有每次派发一个半径仍放不下时才报错。 |

| `check_mc_budget` | `src/compute/mc_memory.rs:131` | Check logical MC peak including retained capacity and pending uploads. |

| `GpuS2Pipeline::check_evaluation_budget` | `src/gpu/s2.rs:451` | Check logical MC peak including retained capacity and pending uploads. |
| `GpuS2Pipeline::set_memory_limit_mb` | `src/gpu/s2.rs:446` | `src/gpu/s2.rs` | Store the logical budget that uncertain-list regrowth must respect. |
| `mc_regrowth_peak` | `src/gpu/s2.rs:275` | `src/compute/mc_memory.rs` | Retained peak plus a regrown uncertain list and its staging. |
| `GpuVoxelPipeline::set_regrowth_headroom` | `src/gpu/s2.rs:275` | `src/gpu/voxel.rs` | Bytes a voxel uncertain-list regrowth may add beyond the planned list. |

| `exchange_best_snapshot` | `src/pipeline/optimize.rs:54` | Exchange immutable best Arc snapshots; release retired payload outside the lock. |

| `cpu_render_tile_pixels` | `src/geometry/render.rs:381` | Bounded CPU pixel-task scheduling with an explicit row reference. |

| `render_mesh_cpu_with_tiles` | `src/geometry/render.rs:392` | Bounded CPU pixel-task scheduling with an explicit row reference. |

| `GpuS2Pipeline::new_with_shader` | `src/gpu/s2.rs:241` | GPU MC partial-count execution and fixed-seed reference validation. |

| `GpuS2Pipeline::calculate_s2_gpu_counts` | `src/gpu/s2.rs:672` | GPU MC partial-count execution and fixed-seed reference validation. |

| Function | Source | Contract |
|---|---|---|
| `GpuShellS2Pipeline::new_with_shader` | `src/gpu/s2_shell.rs:82` | Private constructor taking shader source; returns initialized resources or a GPU error. Production uses the analytic shader; tests can use the frozen enumerated-count fixture. |

| Function | Source | Contract |
|---|---|---|
| `GpuShellS2Pipeline::ensure_reduction` | `src/gpu/s2_shell.rs:263` | Lazily compile the device tile reducer and grow its final buffers under the caller error scope. |

| Function | Source | Contract |
|---|---|---|
| `offset_has_overlap` | `src/gpu/s2_shell.rs:61` | Check all unsigned displacement magnitudes against grid dimensions without signed overflow. |

| Function | Source | Contract |
|---|---|---|
| `GpuShellS2Pipeline::with_device` | `src/gpu/s2_shell.rs:87` | Build production shell resources on supplied device/queue; no new device. |
| `GpuShellS2Pipeline::build_on_device` | `src/gpu/s2_shell.rs:100` | Compile shell resources on supplied handles with balanced GPU error scopes. |
| `GpuShellS2Pipeline::compute_s2_shell_resident` | `src/gpu/s2_shell.rs:410` | Read a same-device occupancy buffer directly; caller serializes producer and consumer. |
| `GpuShellS2Pipeline::compute_shell_input` | `src/gpu/s2_shell.rs:459` | Shared execution for host-uploaded or resident occupancy with identical offset semantics. |
| `GpuVoxelPipeline::shared_device` | `src/gpu/voxel.rs:103` | 在相继阶段间共享进程设备句柄；不创建设备。 |
| `GpuVoxelPipeline::occupancy_buffer` | `src/gpu/voxel.rs:98` | Clone completed occupancy storage handle; producer must not overwrite while consumed. |

| Function | Source | Contract |
|---|---|---|
| `GpuVoxelPipeline::voxelize_count` | `src/gpu/voxel.rs:296` | Voxelize and return only the occupied-cell count; retain the device field. |
| `GpuVoxelPipeline::ensure_counter` | `src/gpu/voxel.rs:315` | Lazily construct the integer counter and four-byte output under caller error scope. |
| `GpuVoxelPipeline::voxelize_impl` | `src/gpu/voxel.rs:374` | Checked common voxel execution with full-grid or count-only readback. |

| Function | Source | Contract |
|---|---|---|
| `GpuShellS2Pipeline::compute_s2_shell_resident_stream` | `src/gpu/s2_shell.rs:435` | Consume ordered offsets lazily in bounded batches on a resident grid; preserve per-offset ratios. |

| Function | Source | Contract |
|---|---|---|
| `shell_offset_iter` | `src/geometry/s2.rs:364` | Lazy ordered shell enumeration with constant cursor storage; GPU exact streaming, both CPU exact kernels, and tests. |

| Symbol | Source | Contract |
|---|---|---|
| `ExactMemoryPlan` | `src/compute/exact_memory.rs:20` | Fresh resident exact logical GPU peak and budget-selected partial batch. |
| `ExactMemoryPlan::new` | `src/compute/exact_memory.rs:28` | Checked resource arithmetic and batch selection; may still require check_budget for infeasible minima. |
| `ExactMemoryPlan::check_budget` | `src/compute/exact_memory.rs:71` | Enforce configured MiB cap before initialization. |

| Function | Source | Contract |
|---|---|---|
| `IslandVolumes::new` | `src/pipeline/optimize_volume.rs:12` | Build ordered connected-component contributions for a population. |
| `IslandVolumes::contributions` | `src/pipeline/optimize_volume.rs:20` | Clip connected components using the existing geometric volume definition. |
| `IslandVolumes::replace` | `src/pipeline/optimize_volume.rs:33` | Update one particle and return prior entries for rollback. |
| `IslandVolumes::restore` | `src/pipeline/optimize_volume.rs:41` | Restore entries after rejection. |
| `IslandVolumes::fraction` | `src/pipeline/optimize_volume.rs:46` | Sum cached scalars in merged component order, then clamp. |
| `OptimizeS2::voxel_coverage` | `src/pipeline/optimize_execution.rs:319` | 为 voxel 方法按解析后的 pitch 建立岛内增量覆盖；mesh MC 返回 None。 |
| `OptimizeS2::evaluate_voxel_grid` | `src/pipeline/optimize_execution.rs:326` | 在维护的网格上计算固定的 voxel S2 定义；mesh MC 报错。 |
| `INCREMENTAL_VOXEL_OCCUPANCY` | `src/pipeline/optimize_execution.rs:140` | 启用 SA 增量体素占据（默认开启；按构造精确）。 |
| `island_s2` | `src/pipeline/optimize.rs:105` | SA 阶段求值：有覆盖时用覆盖，否则用合并网格及可选缓存 VF。 |
| `COVERAGE_REFRESH_INTERVAL` | `src/pipeline/optimize.rs:78` | 两次完整重建覆盖之间的候选求值次数（64）。 |
| `OptimizeS2::evaluate_with_vf` | `src/pipeline/optimize_execution.rs:262` | Evaluate mesh MC with optional validated VF; reject geometric cache for voxel methods. |
| `calculate_s2_mesh_mc_seeded_with_vf` | `src/geometry/s2.rs:1279` | Preserve fixed-seed mesh MC samples while using caller-provided VF. |

| 函数 | 位置 | 契约 |
|---|---|---|
| `consume_frames` | `src/pipeline/mesh_render.rs:25` | 有序有界 PNG writer；回退前等待结束，保留写出错误，单 worker/视图顺序执行。 |
| `render_and_write_overlapped` | `src/pipeline/mesh_render.rs:73` | 通过 rayon::join 有序重叠 CPU 渲染与 PNG 写出；最多一帧在写；写错后停止后续视图。 |
| `collect_opaque_hits` | `src/geometry/scene_render.rs:97` | 最近距离限定的命中组，保持 Face 优先及覆盖线深度。 |
| `consume_file_batches` | `src/io/volume.rs:205` | 当前池最多解码两文件，按源顺序消费/验证，失败后不启动后续批次。 |
| `write_tiff_pages` | `src/io/volume.rs:710` | 借用 writer 顺序编码 TIFF，显式最终刷新并传播错误。 |
| `for_each_boundary_value` | `src/pipeline/crop.rs:313` | 按 z 主序访问边界体素一次，供专用背景计数器使用。 |

| `StageTimer` | Pipeline Core | `src/pipeline/timing.rs:3` | 每条流水线的总时钟与阶段时钟。 |
| `StageTimer::start` | Pipeline Core | `src/pipeline/timing.rs:11` | 启动两个时钟。 |
| `StageTimer::restart` | Pipeline Core | `src/pipeline/timing.rs:17` | 静默重置阶段时钟。 |
| `StageTimer::stage` | Pipeline Core | `src/pipeline/timing.rs:22` | 打印阶段秒数并重启。 |
| `StageTimer::report` | Pipeline Core | `src/pipeline/timing.rs:30` | 打印累计的阶段时长。 |
| `StageTimer::total` | Pipeline Core | `src/pipeline/timing.rs:35` | 打印自启动以来的秒数。 |
| `StageTimer::report_resources` | Pipeline Core | `src/pipeline/timing.rs:42` | 打印 worker 数与峰值 RSS。 |
| `format_stage_line` | Pipeline Core | `src/pipeline/timing.rs:49` | 统一的 `[Timing]` 阶段行格式。 |
| `report_workers` | Pipeline Core | `src/pipeline/timing.rs:54` | 打印当前 Rayon worker 数。 |
| `report_peak_rss` | Pipeline Core | `src/pipeline/timing.rs:59` | 打印 VmHWM 字节数或 unavailable。 |
| `peak_rss_bytes` | Pipeline Core | `src/pipeline/timing.rs:67` | 读取 VmHWM，不可用时为 None。 |
| `parse_vm_hwm` | Pipeline Core | `src/pipeline/timing.rs:73` | 解析 VmHWM kB 行。 |
| `GridStats` | Geometry Core | `src/geometry/spatial.rs:11` | 桶占用摘要。 |
| `GridStats::summary_line` | Geometry Core | `src/geometry/spatial.rs:22` | 格式化 `[GridStats]` 行。 |
| `SpatialGrid::stats` | Geometry Core | `src/geometry/spatial.rs:181` | 一遍扫描的占用统计。 |
| `map_vertices_centroid` | Geometry Core | `src/geometry/mesh_ops.rs:265` | 顶点映射并返回逐位一致的映射后质心。 |
| `split_mesh_into_granules_reference` | Geometry Core | `src/geometry/mesh_ops.rs:136` | 仅测试用的原颗粒拆分 oracle。 |
| `PackQueryStats` | Pipeline Packing | `src/pipeline/pack.rs:32` | relaxed 原子碰撞计数。 |
| `PackQueryStats::summary_line` | Pipeline Packing | `src/pipeline/pack.rs:44` | 格式化 pack 查询计数。 |
| `run_cli` | CLI | `src/main.rs:207` | 解析 CLI 并运行所选管线；`main` 随后释放共享 GPU 设备。 |
| `sample_counts` (s2_monte_carlo.wgsl) | GPU | `src/gpu/shaders/s2_monte_carlo.wgsl` | 以批内半径槽评估一个全局逻辑样本编号。 |


### 放置中断补充

参见[控制契约](pipeline-placement.md#control-function-contracts)。

- `SignalGuard::install` — 协作式中断/进度；源码位于 `src/pipeline/placement_control.rs`（`placement.rs` 中为 EngineState 适配器）。
- `request_stop` — 协作式中断/进度；源码位于 `src/pipeline/placement_control.rs`（`placement.rs` 中为 EngineState 适配器）。
- `SignalGuard::drop` — 协作式中断/进度；源码位于 `src/pipeline/placement_control.rs`（`placement.rs` 中为 EngineState 适配器）。
- `PlacementControl::new` — 协作式中断/进度；源码位于 `src/pipeline/placement_control.rs`（`placement.rs` 中为 EngineState 适配器）。
- `PlacementControl::poll` — 协作式中断/进度；源码位于 `src/pipeline/placement_control.rs`（`placement.rs` 中为 EngineState 适配器）。
- `PlacementControl::publish` — 协作式中断/进度；源码位于 `src/pipeline/placement_control.rs`（`placement.rs` 中为 EngineState 适配器）。
- `EngineState::poll_control` — 协作式中断/进度；源码位于 `src/pipeline/placement_control.rs`（`placement.rs` 中为 EngineState 适配器）。

`run_placement`、`decide_stop`、`finish_report`、`place_resumable` 与 `try_place_one` 在中断时保留已接受的输出，详见 pipeline-placement.md。


### 聚集体放置

参见 [pipeline-aggregates.md](pipeline-aggregates.md)，其中包含 Member、
Template、Proxy、xyz、envelope、fcc_sites、settle_one、build_template、
world_proxy、proxy_check、export_template、plan_templates 与 run 的契约，均位于
`src/pipeline/placement_aggregates.rs`。`AggregateSpec::default` 与
`PlacementParams::validate` 位于 config/placement.rs；`SizeSource::quantile`
与 `sample` 位于 pipeline/placement_sizes.rs。空计划的 EngineState::new、
run_placement_in_pool 分派及 PlacementControl 阶段标签也在该处记录。

`pipeline/placement_aggregates.rs` 中的 `PreparedMember`、`prepare_member`、`members_clear` 与 `refine_meshes` 执行确定性的真实网格细化；参见 pipeline-aggregates.md。

聚集体目标搜索：`src/pipeline/placement_aggregates.rs` 中的 `SearchStats`、`compose_rotation`、`container_volume`、
`compression_cost`、`recenter`、`compact_to_target`；
`src/config/placement.rs` 中的 `deserialize_aggregate_variants`。
参见 [pipeline-aggregates.md](pipeline-aggregates.md)。

`tests/placement_aggregate_tests.rs` 中新增的聚集体测试：
`target_search_rotates_rearranges_and_preserves_real_geometry`,
`target_search_reports_success_budget_and_invalid_controls`,
`automatic_templates_and_mixed_fallback_place_smaller_blocks`,
`shipped_configuration_templates_expose_supported_modes`,
`stop_during_target_search_preserves_valid_best_template`。
契约：[pipeline-aggregates.md](pipeline-aggregates.md#additional-regression-contracts)。

## 放置可恢复性与有界几何

完整索引（`Store`、`Snapshot`、`IndividualCursor`、`AggregateCursor`、`GeometryCache`、`GeometryHandle`、`place_resumable`、`write_particles_stl` 与 `particle_at_tile`）参见 [pipeline-placement-state.md](pipeline-placement-state.md)。


| `placement_initial::load` | `src/pipeline/placement_initial.rs` | 校验并保留继承的装配体，用于真实几何填充。 |
| `exact_fallback_check` | `src/pipeline/placement_aggregates.rs` | 针对真实颗粒几何细化混合回退的候选方案。 |

## 可选的自由空间放置

`FreeSpaceSpec`、`free_space::Index::{new, score, propose, feedback, inserted, begin_draw, rebuild, summary}` 与 `checkpoint::import_remaining_plan` 已在 [pipeline-placement-state.md](pipeline-placement-state.md#free-space-guidance-contracts) 中索引。

## 接触生长构造

| 条目 | 源码位置 | 契约 |
|---|---|---|
| `Growth` | `src/pipeline/placement_aggregate_contact.rs` | 可序列化的待定计划、已提交/最佳成员及插入/松弛游标；已摆位物体缓存不序列化，恢复时重建。 |
| `Body` / `Bodies` | `src/pipeline/placement_aggregate_bodies.rs` | 每个成员在其自身缩放坐标系下的查询网格/层次结构，外加凸包顶点、主轴与体积，按壳和精确缩放键控；一次构建，绝不按位姿重建。 |
| `Bodies::ensure` / `pose` | `src/pipeline/placement_aggregate_bodies.rs` | 构建缺失的物体；以等距变换摆放成员，无需复制或变换几何。 |
| `Bodies::envelope` | `src/pipeline/placement_aggregate_bodies.rs` | 由凸包顶点得到的球/立方体包络；与全顶点包络相等（两种范数均为凸）。 |
| `principal_axes` | `src/pipeline/placement_aggregate_bodies.rs` | 顶点协方差特征向量，最长延伸方向优先。 |
| `distance_capped` | `src/pipeline/placement_aggregate_bodies.rs` | 通过相对等距变换同时对两个层次结构做分支限界遍历，求 min(精确三角形对表面距离, cap)；先做包围球剔除。不检测嵌套（运动从分离状态开始并保守移动）。 |
| `clearance_capped` | `src/pipeline/placement_aggregate_bodies.rs` | 到一组已摆位障碍物的最小截断距离，随进展收紧截断值。 |
| `directions` | `src/pipeline/placement_aggregate_contact.rs` | 返回不依赖 RNG 或线程的确定性球面方向。 |
| `orientation` | `src/pipeline/placement_aggregate_contact.rs` | 每次接近的起始朝向：旧版固定旋转，或（`contact_orientation: principal`）沿接近方向取次/主轴并带确定性自旋。 |
| `advance` | `src/pipeline/placement_aggregate_contact.rs` | 平移/旋转的保守推进：每一步移动量小于当前精确间隙余量，每步一次截断距离查询（cap <= 包围半径的一半可保持剪枝紧凑）；在接触、达到步数上限或取消时返回最后一个可行位姿。 |
| `settle` | `src/pipeline/placement_aggregate_contact.rs` | 可选的向中心滚动（抬升、切向滑动、下落）；仅接受严格更近的可行位姿。 |
| `insertion_search` | `src/pipeline/placement_aggregate_contact.rs` | 对方向 x 朝向的直线接近并行评估，稳定排序，可选对最优的 `contact_settle_candidates` 个做沉降；始终返回可行位姿。 |
| `parallel` | `src/pipeline/placement_aggregate_contact.rs` | 在 Rayon 线程池上运行相互独立的运动任务，工作线程仅有取消控制；结果保持任务顺序，因此输出与线程数无关。 |
| `centre_envelope` | `src/pipeline/placement_aggregate_contact.rs` | 先做包围盒居中，再对凸包顶点做确定性模式搜索；仅当包络缩小时才刚性平移所有成员。 |
| `score` | `src/pipeline/placement_aggregate_contact.rs` | 整个模板的包络及平方中心次级代价，不做修改。 |
| `better` | `src/pipeline/placement_aggregate_contact.rs` | 按字典序先比较包络、再比较中心代价的接受准则。 |
| `Growth::new` | `src/pipeline/placement_aggregate_contact.rs` | 固定分位数尺寸/来源分配并初始化可序列化的构造状态。 |
| `Growth::step` | `src/pipeline/placement_aggregate_contact.rs` | 提交一次插入或松弛事务（一个成员的六个松弛事务从同一排布并行运行）；预留未来插入预算；停止时回滚未完成单元；累计性能分析计数器。 |
| `Growth::target_reached` | `src/pipeline/placement_aggregate_contact.rs` | 将最佳成员的材料体积与真实包围代理体积比较。 |
| `Growth::snapshot` | `src/pipeline/placement_aggregate_contact.rs` | 用世界坐标系精确谓词独立校验每一对，并以真实的目标/停止状态导出已提交成员。 |
| `run_growth_batch` | `src/pipeline/placement_aggregates.rs` | 同时推进同一阶段至多 `threads` 个连续的接触生长模板；心跳线程保持进度刷新；停止会锁存进运行控制。 |
| `commit_template` | `src/pipeline/placement_aggregates.rs` | 追加一个已完成的模板、导出它并推进变体/阶段游标。 |
| `contact::tests::setup` | `src/pipeline/placement_aggregate_contact.rs` | 构建封闭网格的运动/序列化测试夹具。 |
| `contact_advance_stops_before_obstacle_even_when_endpoint_is_clear` | `src/pipeline/placement_aggregate_contact.rs` | 固定首次接触停止、表面间隙及分离运动逃逸。 |
| `posed_distance_matches_world_frame_distance` | `src/pipeline/placement_aggregate_contact.rs` | 摆位后的截断距离等于旋转/缩放成员的世界坐标精确距离，并遵守截断值；凸包包络等于全顶点包络。 |
| `contact_growth_serialized_member_boundary_resumes_exactly` | `src/pipeline/placement_aggregate_contact.rs` | 要求经过序列化中间状态后最终变换/计数器完全一致（不含墙钟时间）。 |
| `contact_growth_geometry_density_and_determinism` | `tests/placement_aggregate_tests.rs` | 检查导出的间隙/变换、密度改善及线程确定性。 |
| `contact_growth_controls_and_exhaustion` | `tests/placement_aggregate_tests.rs` | 拒绝无效控制，并在零搜索预算时保留所有成员。 |

其他回归测试：`contact_rotation_cannot_tunnel_with_clear_endpoints` 检查扫掠杆的旋转，`contact_growth_cli_stop_resume_matches_uninterrupted` 检查已保存的模板内状态以及恢复后二进制一致的几何。

## State map（状态映射点定位）

摘自 [pipeline-state-map.md](pipeline-state-map.md)；概述为英文，见该页说明（待翻译）。

| Item | Module | Source | Summary |
|---|---|---|---|
| `NpyArray` | State map | `src/transfer/npy.rs:42` | One `.npy` array: shape, stored dtype, raw little-endian payload. |
| `NpyArray::to_f64` | State map | `src/transfer/npy.rs:60` | Elements as f64 (f4 widened exactly); an integer array is refused. |
| `NpyArray::to_index` | State map | `src/transfer/npy.rs:83` | Elements as u32 indices; a float array, a negative value or one above `u32::MAX` is refused. |
| `read_npy` | State map | `src/transfer/npy.rs:128` | Read a version 1/2/3 `.npy` (C order; `<f8 <f4 <i8 <i4 <u4 <u8`). |
| `write_npy_f64` | State map | `src/transfer/npy.rs:213` | Write an f64 array as `.npy` v1.0. |
| `write_npy_i64` | State map | `src/transfer/npy.rs:227` | Write an i64 array as `.npy` v1.0. |
| `BARYCENTRIC_TOLERANCE` | State map | `src/transfer/locate.rs:5` | `1e-12`: how far outside a tet a barycentric coordinate may sit and still count (simHelper's value). |
| `BOX_RELATIVE_PAD` | State map | `src/transfer/locate.rs:6` | `1e-9`: each tet box's padding, as a fraction of its largest extent. |
| `LEAF_SIZE` | State map | `src/transfer/locate.rs:7` | `4`: most tets per hierarchy leaf. |
| `DISTANCE_TIE` | State map | `src/transfer/locate.rs:8` | `1e-12`: fallback distances within this fraction of the nearest tie; the lowest index wins (simHelper's value). |
| `TetMesh` | State map | `src/transfer/locate.rs:11` | Source tets with corners, centroid, inverse edge matrix and invertibility. |
| `TetMesh::new` | State map | `src/transfer/locate.rs:25` | Gather corners and precompute centroids and inverses; refuses ragged arrays and missing points. |
| `TetMesh::contains` | State map | `src/transfer/locate.rs:99` | Barycentric containment within the tolerance; a singular tet contains nothing. |
| `TetMesh::centroid_distance2` | State map | `src/transfer/locate.rs:118` | Squared distance to a tet's centroid (rule 1's tie-break). |
| `TetMesh::distance` | State map | `src/transfer/locate.rs:128` | Exact point-to-tet distance, simHelper's formula. |
| `TetBvh` | State map | `src/transfer/locate.rs:199` | Static hierarchy over padded tet boxes, laid out so the GPU walks the same arrays. |
| `TetBvh::build` | State map | `src/transfer/locate.rs:216` | Deterministic median-split build. |
| `TetBvh::containing` | State map | `src/transfer/locate.rs:288` | Rule 1: the containing tet with the nearest centroid. |
| `TetBvh::nearest` | State map | `src/transfer/locate.rs:317` | Rule 2: the lowest-index tet within the tie band of the nearest distance, inside the bound. |
| `LocateCounts` | State map | `src/transfer/locate.rs:407` | Points, contained, fallback, unlocated, GPU overflow. |
| `Located` | State map | `src/transfer/locate.rs:416` | Donors (`-1` none), distances (`NaN` none), counts. |
| `locate_cpu` | State map | `src/transfer/locate.rs:439` | Every point on the CPU, in parallel over the current pool. |
| `locate_from_candidates` | State map | `src/transfer/locate.rs:454` | Finish from GPU candidate slots; identical to `locate_cpu`. |
| `GpuTetCandidatePipeline` | State map | `src/gpu/tet_candidates.rs:38` | The compiled candidate kernel on the shared device. |
| `GpuTetCandidatePipeline::new` | State map | `src/gpu/tet_candidates.rs:52` | Compile or reuse the kernel. |
| `GpuTetCandidatePipeline::adapter` | State map | `src/gpu/tet_candidates.rs:120` | Adapter name and backend, for the report. |
| `GpuTetCandidatePipeline::candidates` | State map | `src/gpu/tet_candidates.rs:130` | Per-point leaf slots whose outward-rounded box holds the point, batched to device limits. |
| `StateMapParams` | State map | `src/config/state_map.rs:11` | The `state_map` YAML block. |
| `StateMapConfig` | State map | `src/config/state_map.rs:30` | The document: `state_map` plus optional `acceleration`. |
| `METHOD_VERSION` | State map | `src/pipeline/state_map.rs:10` | `state-map-locate-v2` (v2: the fallback tie band), written in every report. |
| `StateMapPipeline` | State map | `src/pipeline/state_map.rs:12` | The subcommand's pipeline. |
| `StateMapPipeline::run` | State map | `src/pipeline/state_map.rs:32` | Read, build, locate, write donors/distances/report. |

## Closest point

摘自 [pipeline-closest.md](pipeline-closest.md)；概述为英文，见该页说明（待翻译）。

| Item | Module | Source | Summary |
|---|---|---|---|
| `DISTANCE_TIE` | Closest point | `src/geometry/closest.rs:4` | `1e-12`: distances within this fraction of the least tie; the lowest primitive index wins. |
| `Kind` | Closest point | `src/geometry/closest.rs:10` | `Triangles` or `Segments`. |
| `Kind::corners` | Closest point | `src/geometry/closest.rs:17` | Corners per primitive: 3 or 2. |
| `Primitives` | Closest point | `src/geometry/closest.rs:26` | Vertices and corner indices; a segment stored as `[a, b, b]`. |
| `Primitives::new` | Closest point | `src/geometry/closest.rs:39` | Check and pack the arrays; refuses ragged arrays, non-finite vertices, indices out of range. |
| `Primitives::len` / `is_empty` | Closest point | `src/geometry/closest.rs:64` | Primitive count. |
| `Primitives::corner_points` | Closest point | `src/geometry/closest.rs:74` | A primitive's corner coordinates. |
| `Primitives::closest` | Closest point | `src/geometry/closest.rs:80` | Closest point of one primitive and its exact distance. |
| `closest_on_segment` | Closest point | `src/geometry/closest.rs:125` | Clamped projection onto a segment. |
| `closest_on_triangle` | Closest point | `src/geometry/closest.rs:141` | Voronoi-region closest point on a triangle; a triangle with no area gives its nearest edge. |
| `PrimBvh` | Closest point | `src/geometry/closest.rs:208` | Static hierarchy over exact primitive boxes, laid out so the GPU walks the same arrays. |
| `PrimBvh::build` | Closest point | `src/geometry/closest.rs:225` | Deterministic median-split build. |
| `PrimBvh::nearest` | Closest point | `src/geometry/closest.rs:335` | The rule for one point, from an optional seed. |
| `Nearest` | Closest point | `src/geometry/closest.rs:362` | Primitive (`-1` none), closest point, distance per query. |
| `nearest_all` | Closest point | `src/geometry/closest.rs:374` | Every query in parallel over the current pool, from optional seeds. |
| `GpuClosestSeedPipeline` | Closest point | `src/gpu/closest_candidates.rs:8` | The compiled seed kernel on the shared device. |
| `GpuClosestSeedPipeline::new` | Closest point | `src/gpu/closest_candidates.rs:22` | Compile or reuse the kernel. |
| `GpuClosestSeedPipeline::adapter` | Closest point | `src/gpu/closest_candidates.rs:90` | Adapter name and backend, for the report. |
| `GpuClosestSeedPipeline::seeds` | Closest point | `src/gpu/closest_candidates.rs:100` | Per-point nearest primitive in `f32`, batched to device limits. |
| `ClosestParams` | Closest point | `src/config/closest.rs:11` | The `closest` YAML block. |
| `ClosestConfig` | Closest point | `src/config/closest.rs:25` | The document: `closest` plus optional `acceleration`. |
| `METHOD_VERSION` | Closest point | `src/pipeline/closest.rs:10` | `closest-point-v1`, written in every report. |
| `ClosestPipeline` | Closest point | `src/pipeline/closest.rs:12` | The subcommand's pipeline. |
| `ClosestPipeline::run` | Closest point | `src/pipeline/closest.rs:32` | Read, build, seed, search, write primitive/closest/distance/report. |

## Tet repair

摘自 [pipeline-tet-repair.md](pipeline-tet-repair.md)；概述为英文，见该页说明（待翻译）。

| Item | Module | Source | Summary |
|---|---|---|---|
| `FLAT` | Tet repair | `src/geometry/tet_repair.rs:7` | `1e-30`: a cell with no more volume has an infinite ratio. |
| `RepairParams` | Tet repair | `src/geometry/tet_repair.rs:13` | limit, sweeps, wall_tol, padding, joint_tol, seed, min_dihedral, min_height, region, rings, no_worse, collapse, collapse_tol. |
| `Collapse` | Tet repair | `src/geometry/tet_repair.rs` | An edge collapsed: node removed, node kept, on a surface or not, where, worst score before and after. |
| `Split` | Tet repair | `src/geometry/tet_repair.rs` | An edge split: its two nodes, the node added, its length and the length wanted there. |
| `Flip` | Tet repair | `src/geometry/tet_repair.rs:24` | A flip taken: kind, where, worst ratio before and after. |
| `Moved` | Tet repair | `src/geometry/tet_repair.rs:32` | A node moved: node, along a wall or a layer, distance, excess before (`None`: inverted) and after, joint pass or not. |
| `ToPadding` | Tet repair | `src/geometry/tet_repair.rs:43` | A flat cell given to the padding. |
| `RepairReport` | Tet repair | `src/geometry/tet_repair.rs:51` | Bad before, to padding, flips, moves, inverted and over the limit after, worst ratio after. |
| `Repaired` | Tet repair | `src/geometry/tet_repair.rs:62` | Points, live cells, densities, report. |
| `aspect_ratio` | Tet repair | `src/geometry/tet_repair.rs:95` | YAFEQ's ratio and the signed volume of one cell. |
| `min_dihedral` | Tet repair | `src/geometry/tet_repair.rs` | The smallest dihedral angle of one cell, degrees. |
| `min_height` | Tet repair | `src/geometry/tet_repair.rs` | The smallest height of one cell (3 V over its largest face). |
| `cell_score` | Tet repair | `src/geometry/tet_repair.rs` | The score: aspect ratio, raised under a dihedral or height threshold. |
| `nelder_mead` | Tet repair | `src/geometry/tet_repair.rs:136` | scipy's non-adaptive Nelder-Mead. |
| `repair` | Tet repair | `src/geometry/tet_repair.rs:692` | The whole rule: padding, flips and moves, the joint pass. |
| `TetRepairParams` | Tet repair | `src/config/tet_repair.rs:33` | The `tet_repair` YAML block. |
| `TetRepairConfig` | Tet repair | `src/config/tet_repair.rs:210` | The document. |
| `METHOD_VERSION` | Tet repair | `src/pipeline/tet_repair.rs:9` | `tet-repair-v3`, written in every report. |
| `TetRepairPipeline` | Tet repair | `src/pipeline/tet_repair.rs:11` | The subcommand's pipeline. |
| `TetRepairPipeline::run` | Tet repair | `src/pipeline/tet_repair.rs:22` | Read, repair, write the mesh and the report. |

From [geometry-tet-smooth.md](geometry-tet-smooth.md).

| Item | Module | Source | Summary |
|---|---|---|---|
| `SmoothRepairParams` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:19` | Parameters of the smooth-first repair (remesh_lab RepairParams); carries no behaviour. |
| `SmoothRepairParams::new` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:43` | Default parameters for the given thresholds (rings 2, cycles 4, the prototype's defaults). |
| `SmoothRepaired` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:69` | Repaired mesh, kept / removed rows, node moves, patch of every new and removed cell, and the report; carries no behaviour. |
| `pts` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:84` | Corner positions of a cell. |
| `Uf` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:89` | Union-find over indices; carries the parent array. |
| `Uf::find` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:92` | Root of a, with path compression. |
| `Uf::union` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:106` | Join the sets of a and b (lower root wins). |
| `clusters` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:116` | Connected components (shared nodes) of the seed cells, largest first. |
| `node_cells` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:141` | CSR of the cells at every node. |
| `grow` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:163` | Cells within `rings` node rings of the given cells, sorted. |
| `merge_overlapping` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:195` | Grow every cluster by rings and merge clusters whose patches share a cell, largest first. |
| `lex_key` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:229` | The six worst scores, descending, rounded to 1e-9 (the lexicographic acceptance key). |
| `lex_lt` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:237` | Lexicographic a < b of two keys (shorter wins on a tie). |
| `eval_ids` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:250` | Cells in the stars of the nodes of the given cells, and those nodes, both sorted. |
| `maxf` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:261` | Largest value (-inf for none). |
| `fix_cell` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:271` | Try the operations touching a cell and apply the best (remesh_lab repair._fix_cell). |
| `size_field` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:338` | Target edge length per node: mean edge length outside the seed cells, the nearest outside node's value inside. |
| `coarsen` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:425` | Coarsening pass of the Merge cleanup (remesh_lab coarsen.coarsen). |
| `targeted` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:515` | Exact-surrogate smoothing of the cells round the still-bad cells (two node rings). |
| `feature_faces` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:531` | Feature faces at a node among its cells: other-node pairs and surface index per face (-1 when not a listed surface). |
| `bounded_lsq` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:560` | Bounded least squares min |M d + b|^2 with lo <= d <= hi by cyclic coordinate descent. |
| `volume_fix` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:593` | Restore every domain's volume with one normal offset per feature surface (remesh_lab repair._volume_fix). |
| `repair_smooth` | Tet smooth repair | `src/geometry/tet_smooth/mod.rs:696` | The smooth-first local repair of a tet mesh (port of the remesh_lab prototype). |
| `P4` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:3` | Four corner positions of a tet; carries no behaviour. |
| `sub` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:11` | a - b. |
| `add` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:16` | a + b. |
| `scale` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:21` | a times s. |
| `dot` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:26` | Dot product. |
| `cross` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:31` | Cross product. |
| `norm` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:36` | Euclidean length. |
| `volume` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:42` | Signed tet volume (positive for the FACES orientation). |
| `Exact` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:48` | YAFEQ aspect ratio, smallest dihedral angle (deg), smallest height and signed volume of one cell; carries no behaviour. |
| `Limits` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:57` | Bad-cell thresholds: aspect-ratio limit, smallest dihedral (deg), smallest height (length); carries no behaviour. |
| `face_normals` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:65` | Twice-area normals of the four faces in FACES order (outward for a positive tet). |
| `exact` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:78` | Exact criteria of one cell, as remesh_lab quality.exact. |
| `score` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:125` | Exact score max(ar/limit, min_dihedral/dmin, min_height/h), inf for a non-positive cell (<= 1 is good). |
| `cell_score` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:135` | Exact score of a cell from its corners. |
| `is_bad` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:141` | Whether a cell breaks a threshold or is not positive (remesh_lab bad_mask). |
| `smooth_score` | Tet smooth repair | `src/geometry/tet_smooth/quality.rs:151` | Smooth surrogate of the exact score (p-norms of the three ratios, C^1 where V > 0), as remesh_lab quality_fast. |
| `powi_sq` | Tet smooth repair | `src/geometry/tet_smooth/energy.rs:6` | x to an integer power. |
| `mr_energy` | Tet smooth repair | `src/geometry/tet_smooth/energy.rs:16` | Mean-ratio + smooth-height energy of one cell and its analytic gradient (remesh_lab energy.mr_energy). |
| `untangle_energy` | Tet smooth repair | `src/geometry/tet_smooth/energy.rs:96` | Untangling energy max(0, V_ref - V)^2 / V_ref^2 and its gradient. |
| `gradients_match_finite_differences` | Tet smooth repair | `src/geometry/tet_smooth/energy.rs:118` | Test: both energies' gradients match central differences. |
| `faces_of` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:13` | Every face once as a sorted node triple with its owner cells. |
| `DomainSurfaces` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:34` | Feature faces (interfaces first, then walls), their surface index, the sorted domain pairs, owners and the count of faces held by three or more cells; carries no behaviour. |
| `domain_surfaces` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:48` | Feature surfaces from cell domains (remesh_lab features.domain_surfaces). |
| `node_pairs_of` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:88` | Per node the sorted feature-surface indices it lies on. |
| `node_classes` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:110` | Node classes FREE / SLIDE / FIXED and the slide surface per node. |
| `FeatureLines` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:183` | Feature-line segments, their line ids, interior line node ids, neighbours and segment degree per node; carries no behaviour. |
| `feature_lines` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:197` | Feature lines: edges of feature faces shared by two or more surfaces (remesh_lab features.feature_lines). |
| `ProjSet` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:244` | Closest-point set over fixed triangles or segments (the original surfaces / lines) with area-weighted node normals; carries the BVH. |
| `ProjSet::triangles` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:252` | Build a closest-point set over triangles and their unit area-weighted node normals. |
| `ProjSet::segments` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:272` | Build a closest-point set over segments. |
| `ProjSet::project` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:281` | Exact closest point on the set and its distance. |
| `compact` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:291` | Compact vertex list and corner indices for the referenced nodes. |
| `oriented_pair_normals` | Tet smooth repair | `src/geometry/tet_smooth/surfaces.rs:306` | Area-weighted node normals of one feature surface, from the lower domain into the higher (walls: outward), not normalised. |
| `Plan` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:8` | A local operation: removed cells, new cells, their domains and the per-domain volume change (empty when exact); carries no behaviour. |
| `OpKind` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:17` | Kinds of local operation; carries no behaviour. |
| `OpKind::name` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:28` | Operation name as the prototype reports it. |
| `Jr` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:41` | Journal entry of a patch edit (cell added / removed with its nodes); carries no behaviour. |
| `Patch` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:47` | Mutable patch of cells with node stars, a journal for undo, frozen / movable / removable node masks and the surface tolerance; carries the topology state. |
| `pts` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:64` | Corner positions of a cell. |
| `sorted4` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:69` | Cell nodes sorted. |
| `Patch::new` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:82` | Patch over the given rows. |
| `Patch::add` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:113` | Add a cell (optionally journaled). |
| `Patch::unstar` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:128` | Remove a cell id from its nodes' stars. |
| `Patch::remove` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:138` | Remove a live cell (journaled). |
| `Patch::mark` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:146` | Current journal length (an undo mark). |
| `Patch::undo` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:151` | Undo journal entries back to a mark. |
| `Patch::commit` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:170` | Drop the journal after an accepted operation. |
| `Patch::alive` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:175` | Ids of live cells. |
| `Patch::cell` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:181` | Nodes of a live cell (panics on a dead one). |
| `Patch::cells_array` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:186` | Nodes of the given live cells. |
| `Patch::cells_of_edge` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:191` | Live cells holding an edge. |
| `Patch::cells_of_face` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:197` | Live cells holding a face. |
| `Patch::neighbours` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:203` | Sorted nodes sharing a cell with v. |
| `Patch::scores` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:218` | Exact scores of the given cells. |
| `Patch::valid_new` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:223` | Whether new cells are positive, not duplicated (among themselves or with surviving cells) and leave no face with three owners. |
| `Patch::conserves` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:255` | Whether the new cells keep the removed cells' signed volume to 1e-9 relative. |
| `Patch::node_pairs` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:262` | Feature surfaces round a non-frozen node with the faces containing it, in first-seen order. |
| `Patch::dv_of` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:299` | Per-domain volume change of replacing removed cells by new ones. |
| `Patch::plan_collapse` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:316` | Plan collapsing node r onto k (k stays), as remesh_lab Patch.plan_collapse. |
| `Patch::plan_flip23` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:407` | Plan a 2-3 flip through a face shared by two cells of one domain. |
| `Patch::ring` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:437` | Ordered ring of nodes round edge (r, k) when its cells form a closed ring of one domain. |
| `Patch::plan_flip32` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:489` | Plan a 3-2 flip round an edge of three cells. |
| `Patch::plan_flip44` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:514` | Plan a 4-4 flip round an edge of four cells (diagonal 0 or 1). |
| `Patch::fan_cells` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:544` | Two fans of tets (tri, a) and (tri, b) over the min-max-score triangulation of a polygon. |
| `Patch::plan_edge_remove` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:578` | Plan the removal of an interior edge with a closed ring of five or more cells of one domain. |
| `Patch::plan_surface_swap` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:597` | Plan swapping a feature-surface edge for the other diagonal of its two feature faces (remesh_lab plan_surface_swap). |
| `Patch::plan_cluster_collapse` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:728` | Plan collapsing a cluster of nodes onto keep placed at point (feature-line micro-loops). |
| `Patch::apply` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:767` | Apply a plan (journaled). |
| `Patch::unapply_dv` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:778` | Take a plan's volume change back off the tally. |
| `Patch::candidates` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:790` | Valid operation plans touching a cell, in the prototype's order. |
| `triangulate_polygon` | Tet smooth repair | `src/geometry/tet_smooth/patch.rs:842` | Klincsek dynamic programme: triangulation of polygon 0..m-1 minimising the worst triangle score (m <= m_max). |
| `SmoothParams` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:14` | Smoother and polish parameters (remesh_lab SmoothParams); carries no behaviour. |
| `SmoothParams::new` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:38` | Default smoother parameters for the given thresholds and surface tolerance. |
| `Phase` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:65` | Smoothing phase: untangle, analytic mean-ratio, or finite differences of the exact surrogate; carries no behaviour. |
| `Stats` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:73` | Smoother counters; carries no behaviour. |
| `Smoother` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:82` | Patch smoother state: positions, original positions, node constraints, original surfaces and lines, movable / frozen masks, crease surfaces, parameters, counters; carries the coordinates being repaired. |
| `pts` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:101` | Corner positions of a cell. |
| `Smoother::new` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:108` | Smoother over the given positions and constraints. |
| `Smoother::constrained` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:141` | Whether a node slides on a surface or a line. |
| `Smoother::surface` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:146` | Original surface of index k, if any. |
| `Smoother::cell_energy` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:155` | Per-cell energy of the untangle or exact-surrogate phase. |
| `Smoother::fg` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:178` | Energy and projected gradient over the movable nodes. |
| `Smoother::project` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:255` | Remove the normal component of sliding nodes' gradients and keep only the tangent component of line nodes'. |
| `Smoother::vol_all_positive` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:278` | Whether every cell is positive. |
| `Smoother::smooth` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:288` | Smooth the movable nodes of a cell set together (remesh_lab PatchSmoother.smooth). |
| `Smoother::safe_set` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:439` | Move nodes to targets unless a cell inverts, then bisect node by node checking each node's own cells. |
| `Smoother::lbfgs` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:478` | L-BFGS (memory 10) with Armijo backtracking and a step cap of step_cap times the shortest edge. |
| `Smoother::set` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:576` | Write flat positions into x. |
| `Smoother::polish` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:583` | Gauss-Seidel exact polish of every movable (or crease) node of the given bad cells, max_rounds rounds. |
| `Smoother::polish_node` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:614` | Polish one node by Nelder-Mead on the p-norm of its star's exact scores (remesh_lab PatchSmoother.polish). |
| `nelder_mead_simplex` | Tet smooth repair | `src/geometry/tet_smooth/smoother.rs:769` | scipy's non-adaptive Nelder-Mead from a given initial simplex (xatol, fatol, maxiter). |

From [geometry-tet-local.md](geometry-tet-local.md).

| Item | Module | Source | Summary |
|---|---|---|---|
| `LocalRepairParams` | Tet local repair | `src/geometry/tet_local/mod.rs:27` | Parameters of the local repair: thresholds, hard AR ceiling, patch radius, round / patch / time / growth caps, surface tolerance (interfaces), matrix density, feature angle, whether free-face nodes slide, largest bulge of the smooth patch, free-face tolerance, fold guard (angle, factor, tolerance), v3: active rings, rescue rounds, largest edge-removal ring, whether seam nodes are held, whether a patch that made progress may be seeded again. |
| `LocalRepairParams::new` | Tet local repair | `src/geometry/tet_local/mod.rs:47` | Defaults for the given thresholds (ceiling 2 x limit, radius 0.5, 12 rounds, 64 patches a round, 600 s a patch, 5400 s in all, growth 6, surface / free-face tolerance and largest patch bulge 0.0002, matrix density 1000, feature angle 30 deg, free-face nodes held, v3: active_rings 1, rescue_rounds 6, edge_ring 7, seams moved, retry on). |
| `LocalRepairParams::clean` | Tet local repair | `src/geometry/tet_local/mod.rs:91` | The clean-up parameters of one patch that follow from these. |
| `MeshSummary` | Tet local repair | `src/geometry/tet_local/mod.rs:111` | Whole-mesh numbers: cells, bad, inverted, cells over the hard ceiling (or inverted), and AR max / dihedral min / height min over the positive cells. |
| `PatchReport` | Tet local repair | `src/geometry/tet_local/mod.rs:129` | One patch as reported: name, centre, cells and bad cells in and out, the clean-up's info, or why it failed (the patch was then left as it was). |
| `RoundReport` | Tet local repair | `src/geometry/tet_local/mod.rs:142` | One round as reported: bad cells (not counting cells with four held nodes) before and after, how many could seed a patch, the patches, seconds since the start. |
| `LocalReport` | Tet local repair | `src/geometry/tet_local/mod.rs:154` | Report of the local repair: parameters, rounds, whole mesh before and after, the validity checks, volume per density, why it stopped. |
| `LocalRepaired` | Tet local repair | `src/geometry/tet_local/mod.rs:175` | Repaired mesh (input nodes keep their rows, new nodes follow; untouched cells first in input order, then each patch's cells), per-cell old flag, and the report. |
| `pts` | Tet local repair | `src/geometry/tet_local/mod.rs:185` | Corner positions of a cell. |
| `bad_cell` | Tet local repair | `src/geometry/tet_local/mod.rs:191` | Whether a cell is bad for the local repair: AR over the limit, not positive, AR not finite, or below a dihedral / height threshold that is set (> 0). |
| `bad_at` | Tet local repair | `src/geometry/tet_local/mod.rs:197` | bad_cell, for a matrix cell (`film`) with the height threshold lowered to HEIGHT_SHARE x the matrix thickness at the cell's nodes (a cell in a film thinner than min_height cannot reach it). |
| `all_exact` | Tet local repair | `src/geometry/tet_local/mod.rs:217` | Exact criteria of every cell, in cell order (parallel). |
| `summary` | Tet local repair | `src/geometry/tet_local/mod.rs:222` | Whole-mesh summary from the per-cell criteria. |
| `volumes` | Tet local repair | `src/geometry/tet_local/mod.rs:245` | Signed volume per density label, summed in cell order. |
| `sorted_faces` | Tet local repair | `src/geometry/tet_local/mod.rs:254` | The four faces of every cell as ascending node triples, sorted (parallel sort). |
| `face_counts` | Tet local repair | `src/geometry/tet_local/mod.rs:268` | From sorted faces: (faces in one cell only, faces in more than two cells, a flag per node on a one-cell face). |
| `Grid` | Tet local repair | `src/geometry/tet_local/mod.rs:291` | Points binned in a uniform grid of the given cell size, for ball queries. |
| `Grid::new` | Tet local repair | `src/geometry/tet_local/mod.rs:274` | Bin the points (indices ascending inside a bin). |
| `Grid::cell` | Tet local repair | `src/geometry/tet_local/mod.rs:308` | Grid cell of a point. |
| `Grid::ball` | Tet local repair | `src/geometry/tet_local/mod.rs:314` | Indices of the points within r (<=) of c, ascending. |
| `Job` | Tet local repair | `src/geometry/tet_local/mod.rs:339` | One patch cut out of the mesh: its cells and nodes (global numbers, ascending), the local arrays, the centre and the bad cells in it. |
| `choose_patches` | Tet local repair | `src/geometry/tet_local/mod.rs:359` | Choose the patches of one round: seeds are the eligible bad cells with the most eligible bad cells within the radius, taken greedily (ties by cell index) while their patches (cells with a node within the radius of the seed's centroid) share no cell. |
| `repair_local` | Tet local repair | `src/geometry/tet_local/mod.rs:466` | Local repair of a tet mesh (tet-repair mode: local): rounds of disjoint patches round the densest clusters of bad cells, each cleaned by local operations with its border fixed, in parallel; a later round is centred on what is left, so cells a border cut through become interior. |
| `CleanParams` | Tet local repair | `src/geometry/tet_local/cleanup.rs:14` | Parameters of one patch's clean-up (the prototype's defaults scaled to the AR limit). |
| `CleanParams::new` | Tet local repair | `src/geometry/tet_local/cleanup.rs:47` | The prototype's clean-up parameters for an AR limit, a hard AR ceiling and the two optional thresholds (qbad = qfloor = 1.05 / limit, qsmooth = 1.65 / limit, beta 0.3, hmax 0.6, 6 rescue rounds, 30 passes, surface and free-face tolerance 0.0002, rings = whole patch, max_ring 7, seams moved). |
| `PassInfo` | Tet local repair | `src/geometry/tet_local/cleanup.rs:78` | One clean-up pass as reported: cells, operations, worst values, whether it counted as an improvement. |
| `CleanInfo` | Tet local repair | `src/geometry/tet_local/cleanup.rs:93` | What one patch's clean-up did: passes, rescue rounds, operation counts, size reference, the per-pass trend, seconds, whether the time cap stopped it. |
| `Cleaned` | Tet local repair | `src/geometry/tet_local/cleanup.rs:120` | A cleaned patch: positions, cells, region per cell and the clean-up's info. |
| `dirs` | Tet local repair | `src/geometry/tet_local/cleanup.rs:123` | The 26 unit directions of the pattern search, in the prototype's order (x, y, z each over -1, 0, 1). |
| `tag_walls` | Tet local repair | `src/geometry/tet_local/cleanup.rs:146` | Find the surface nodes of a fresh patch: a node with a face between two regions or a free face is a wall node. A wall node is fixed when its surface triangles do not form a manifold fan; a node on more than one kind of surface (a triple line) is a line node (v3: never moved, collapsed only along the line; with hold_seams it is fixed, as in v2); a node inside a seam (faces between the same two non-matrix regions only) is a movable wall node (v3; fixed with hold_seams). |
| `fan_pts` | Tet local repair | `src/geometry/tet_local/cleanup.rs:177` | Surface triangles at the given nodes as positions, with their free flags and the manifold flag (see LocalPatch::fan). |
| `tri_normal` | Tet local repair | `src/geometry/tet_local/cleanup.rs:183` | Unit normal of a triangle (zero for a degenerate one). |
| `mean_normal` | Tet local repair | `src/geometry/tet_local/cleanup.rs:190` | Unit mean normal of triangles, area weighted (None when it vanishes). |
| `deviation` | Tet local repair | `src/geometry/tet_local/cleanup.rs:203` | Largest distance of the triangles' probes (centre, edge midpoints, three inner points) to the smooth reference surface (inf when a probe finds none). |
| `dist_tris` | Tet local repair | `src/geometry/tet_local/cleanup.rs:232` | Distance of a point to a set of triangles (inf for none). |
| `geom_ok` | Tet local repair | `src/geometry/tet_local/cleanup.rs:249` | Decide whether replacing the surface triangles `old` by `new` (same outline) keeps the geometry. |
| `size_reference` | Tet local repair | `src/geometry/tet_local/cleanup.rs:300` | Median edge length of the matrix cells of the patch (every cell's six edges; all cells when there is no matrix cell). |
| `check` | Tet local repair | `src/geometry/tet_local/cleanup.rs:334` | Decide a collapse u -> v from the cells it moved. |
| `try_collapse` | Tet local repair | `src/geometry/tet_local/cleanup.rs:398` | Try the collapse a -> b with the quality, topology and geometry checks of `check`. |
| `smooth` | Tet local repair | `src/geometry/tet_local/cleanup.rs:418` | Move the nodes of poor stars towards the mean of their neighbours when that raises the star's worst q; a wall node is put on the smooth reference surface and moves only when its surface triangles keep the geometry (geom_ok). |
| `FILM_SIZE` | Tet local repair | `src/geometry/tet_local/cleanup.rs:515` | Lateral size wanted in a thin film, as a multiple of the film's thickness. |
| `local_size` | Tet local repair | `src/geometry/tet_local/cleanup.rs:519` | Size reference of an edge: h0, lowered to FILM_SIZE x the matrix thickness at its ends in a thin film. |
| `region_quality` | Tet local repair | `src/geometry/tet_local/cleanup.rs:524` | Worst values over the live cells: cells over a threshold (an inverted cell is over any), AR max (inf with an inverted cell), dihedral min (deg), height min. |
| `active_nodes` | Tet local repair | `src/geometry/tet_local/cleanup.rs:544` | Per node whether it is within prm.rings rings of cells of a live cell with q < qbad (None for the whole patch, rings = usize::MAX); returns Option<Vec<bool>>; side effects: none. |
| `hard_count` | Tet local repair | `src/geometry/tet_local/cleanup.rs:570` | Number of live cells over the hard AR ceiling or not positive. |
| `worst_first` | Tet local repair | `src/geometry/tet_local/cleanup.rs:575` | Live cells as (q, id), worst first (ties by id). |
| `PatchSurface` | Tet local repair | `src/geometry/tet_local/cleanup.rs:583` | What a patch knows of the mesh's surfaces: the reference triangles near it, per node whether it lies on a free face of the whole mesh, and the faces that only look free inside the patch. |
| `PatchSurface::closed_patch` | Tet local repair | `src/geometry/tet_local/cleanup.rs:594` | A patch with no free face: the reference surface is built from the patch's own region interfaces. |
| `drop_unused` | Tet local repair | `src/geometry/tet_local/cleanup.rs:602` | Renumber a patch so that added nodes no live cell uses are gone (input nodes keep their rows). |
| `split_edge` | Tet local repair | `src/geometry/tet_local/cleanup.rs:637` | Bisect the edge a-b; on a surface (interface or free face) the new node is put on the smooth reference surface. |
| `clean_patch` | Tet local repair | `src/geometry/tet_local/cleanup.rs:686` | Repair one patch by local operations only: per pass, collapse every edge shorter than beta x h0 (shortest first, the freer node goes), collapse an edge of each cell with q < qbad when the star's worst cell gets better, flip (3-2, 2-3, 4-4, edge removal for rings up to max_ring) round those cells, then move nodes (with `rings` set, short edges and node moves only within that many rings of cells of the cells with q < qbad); when a pass removes no node and gains nothing measurable, bisect the longest edge (longer than hmax x h0) of the cells still below a threshold, up to `rescue` times (v3: `rescue_rounds`; 0 adds no node) (a node added that way is not collapsed again; on a surface it is put on the reference surface). |
| `LFACES` | Tet local repair | `src/geometry/tet_local/patch.rs:9` | Faces of a cell in the prototype's order (only the order of the flip attempts depends on it). |
| `Crit` | Tet local repair | `src/geometry/tet_local/patch.rs:13` | What q carries besides 1 / AR: smallest dihedral (deg) and height wanted, the 1 / AR limit they are scaled to, and 1 / (hard AR ceiling). |
| `HEIGHT_SHARE` | Tet local repair | `src/geometry/tet_local/patch.rs:22` | Share of the local matrix thickness a cell's height must reach where the film is thinner than min_height / HEIGHT_SHARE (a cell between two walls cannot be higher than their distance). |
| `Ops` | Tet local repair | `src/geometry/tet_local/patch.rs:26` | Counters of the operations done on a patch. |
| `quality_q` | Tet local repair | `src/geometry/tet_local/patch.rs:42` | Quality q of one cell: 1 / aspect ratio (YAFEQ: circumradius / (3 x inradius), regular tet 1), lowered to the dihedral and height ratios when `crit` is given. |
| `pair` | Tet local repair | `src/geometry/tet_local/patch.rs:92` | Unordered pair of region labels, smaller first. |
| `key` | Tet local repair | `src/geometry/tet_local/patch.rs:98` | The four nodes of a cell, ascending (its identity whatever the orientation). |
| `LocalPatch` | Tet local repair | `src/geometry/tet_local/patch.rs:106` | Cells of one patch (dead cells keep their slot, ids only grow), cells at every node, fixed and wall flags, and operation counters. |
| `LocalPatch::new` | Tet local repair | `src/geometry/tet_local/patch.rs:141` | Build a patch from local arrays. |
| `LocalPatch::add` | Tet local repair | `src/geometry/tet_local/patch.rs:169` | Append a live cell and register it at its nodes. |
| `LocalPatch::kill` | Tet local repair | `src/geometry/tet_local/patch.rs:182` | Remove a live cell from the node lists (its slot stays). |
| `LocalPatch::revive` | Tet local repair | `src/geometry/tet_local/patch.rs:195` | Bring a killed cell back under its old id. |
| `LocalPatch::rollback` | Tet local repair | `src/geometry/tet_local/patch.rs:204` | Drop every cell with id >= mark (the cells added since). |
| `LocalPatch::pts` | Tet local repair | `src/geometry/tet_local/patch.rs:217` | Corner positions of a cell. |
| `LocalPatch::vol` | Tet local repair | `src/geometry/tet_local/patch.rs:223` | Signed volume of a cell. |
| `LocalPatch::q` | Tet local repair | `src/geometry/tet_local/patch.rs:229` | Quality q of a cell of region r with the patch's criteria (see quality_q; the height term uses height_target). |
| `LocalPatch::height_target` | Tet local repair | `src/geometry/tet_local/patch.rs:251` | Height wanted of a cell of region r: min_height, for a matrix cell lowered to HEIGHT_SHARE x the smallest matrix thickness at its nodes in a thinner film. |
| `LocalPatch::q_ar` | Tet local repair | `src/geometry/tet_local/patch.rs:261` | 1 / aspect ratio of a cell alone (negative when inverted). |
| `LocalPatch::min_q` | Tet local repair | `src/geometry/tet_local/patch.rs:266` | Smallest q over the given cells (`default` for none). |
| `LocalPatch::length` | Tet local repair | `src/geometry/tet_local/patch.rs:276` | Length of the edge u-v. |
| `LocalPatch::edges` | Tet local repair | `src/geometry/tet_local/patch.rs:281` | Every edge of the live cells as (lower node, higher node), sorted. |
| `LocalPatch::around` | Tet local repair | `src/geometry/tet_local/patch.rs:298` | Ids of the cells round the edge u-v, ascending. |
| `LocalPatch::has_edge` | Tet local repair | `src/geometry/tet_local/patch.rs:305` | Whether a live cell has the edge u-v. |
| `LocalPatch::star` | Tet local repair | `src/geometry/tet_local/patch.rs:310` | Ids of the cells at a node, ascending. |
| `LocalPatch::across` | Tet local repair | `src/geometry/tet_local/patch.rs:317` | The cells other than `i` that have the three nodes of a face (one in a manifold mesh, none on the border). |
| `LocalPatch::neighbours` | Tet local repair | `src/geometry/tet_local/patch.rs:326` | Nodes sharing a cell with n, ascending, without n. |
| `LocalPatch::face_pairs` | Tet local repair | `src/geometry/tet_local/patch.rs:334` | Region pairs separated by the faces that contain the edge u-v, sorted. |
| `LocalPatch::node_pairs` | Tet local repair | `src/geometry/tet_local/patch.rs:364` | Region pairs separated by the faces at node u, sorted. |
| `LocalPatch::is_free` | Tet local repair | `src/geometry/tet_local/patch.rs:397` | Whether a face that has one cell in the patch is a free face of the whole mesh: its three nodes are free-face nodes and no cell outside the patch has it. |
| `LocalPatch::fan` | Tet local repair | `src/geometry/tet_local/patch.rs:413` | The surface triangles at the given nodes: faces between two regions and free faces, each once, oriented out of the non-matrix cell (into the matrix; a seam between two non-matrix regions: out of the one with the smaller label) or out of the mesh. |
| `LocalPatch::split` | Tet local repair | `src/geometry/tet_local/patch.rs:496` | Split the edge u-v at point p: every cell round the edge is bisected, so the mesh stays conforming. |
| `LocalPatch::collapse` | Tet local repair | `src/geometry/tet_local/patch.rs:526` | Try the collapse u -> v (u disappears, v stays where it is). |
| `LocalPatch::swap` | Tet local repair | `src/geometry/tet_local/patch.rs:596` | Replace old cells by new ones when the new ones fill the same volume and the worst cell gets better. |
| `LocalPatch::one_region` | Tet local repair | `src/geometry/tet_local/patch.rs:636` | Whether the cells all have one region. |
| `LocalPatch::flip32` | Tet local repair | `src/geometry/tet_local/patch.rs:641` | Flip 3-2: the three cells round the edge u-v (one region) become two on the ring's triangle. |
| `LocalPatch::flip44` | Tet local repair | `src/geometry/tet_local/patch.rs:658` | Flip 4-4: the four cells round the edge u-v (one region) become four round one of the two diagonals of their ring. |
| `LocalPatch::remove_edge` | Tet local repair | `src/geometry/tet_local/patch.rs:702` | Remove the edge u-v when 5 to max_ring cells of one region surround it: the cells are replaced by the cells on the best triangulation of their ring (v3). |
| `LocalPatch::flip23` | Tet local repair | `src/geometry/tet_local/patch.rs:789` | Flip 2-3: the two cells on the face a-b-c (one region) become three round the edge joining their apexes. |
| `LocalPatch::arrays` | Tet local repair | `src/geometry/tet_local/patch.rs:955` | Positions, live cells in id order and their regions. |
| `VOID` | Tet local repair | `src/geometry/tet_local/refsurf.rs:12` | Region label of "no cell" (the other side of a free face). |
| `RefTri` | Tet local repair | `src/geometry/tet_local/refsurf.rs:16` | One reference triangle: corners (input positions, oriented out of the non-matrix cell / out of the mesh), corner normals, whether each corner normal may bend the patch, its own unit normal, free-face flag and input node numbers. |
| `bary` | Tet local repair | `src/geometry/tet_local/refsurf.rs:30` | Barycentric coordinates of a point of the triangle's plane (clamped to the triangle and renormalised). |
| `RefTri::lift` | Tet local repair | `src/geometry/tet_local/refsurf.rs:54` | Point of the smooth patch over this triangle at barycentric coordinates b (cubic PN triangle). |
| `RefSurface` | Tet local repair | `src/geometry/tet_local/refsurf.rs:98` | Reference triangles with their boxes, for projections onto the smooth surface and distance queries. |
| `tri_box` | Tet local repair | `src/geometry/tet_local/refsurf.rs:107` | Box of three points. |
| `RefSurface::new` | Tet local repair | `src/geometry/tet_local/refsurf.rs:120` | Wrap triangles and compute their boxes. |
| `RefSurface::len` | Tet local repair | `src/geometry/tet_local/refsurf.rs:139` | Number of reference triangles. |
| `RefSurface::is_empty` | Tet local repair | `src/geometry/tet_local/refsurf.rs:144` | Whether there is no reference triangle. |
| `RefSurface::build` | Tet local repair | `src/geometry/tet_local/refsurf.rs:157` | Build the reference surface of a mesh: faces between a matrix cell and a cell of another region (oriented into the matrix), faces between two non-matrix regions (seams, v3: oriented out of the region with the smaller label, no into-matrix normal) and faces of one cell only (oriented out of the mesh), with area-weighted corner normals per kind (matrix interface, free face, seam). |
| `RefSurface::subset` | Tet local repair | `src/geometry/tet_local/refsurf.rs:252` | The triangles whose box meets the box [lo, hi]. |
| `RefSurface::project` | Tet local repair | `src/geometry/tet_local/refsurf.rs:268` | Put a point on the smooth reference surface: the nearest reference triangle of the wanted kind (free or interface) whose normal is not turned away from `hint`, then the smooth patch at the nearest point's barycentric coordinates. |
| `RefSurface::node_gaps` | Tet local repair | `src/geometry/tet_local/refsurf.rs:335` | Thickness of the matrix at every reference node: its distance to the nearest reference triangle that faces it across the matrix. |
| `RefSurface::nodes_in` | Tet local repair | `src/geometry/tet_local/refsurf.rs:380` | Input positions of the reference nodes of one kind inside the box [lo, hi], each once (by node number, ascending). |
| `run_local` | Tet repair | `src/pipeline/tet_repair.rs` | `mode: local`: the local repair (`geometry::tet_local`, see [geometry-tet-local.md](geometry-tet-local.md)) and its outputs. |
| `LOCAL_METHOD_VERSION` | Tet repair | `src/pipeline/tet_repair.rs` | `tet-repair-local-v3`. |
