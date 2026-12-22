# mos_particular / mos_particular

EffectCraft 外部效果辅助程序（`mos.particular`，分类 `MOS 3D / MOS 3D`）。

- 对应 AE 原插件：Trapcode Particular
- 状态：**v1.0.0 已实现（纯 Rust 引擎 + API 2 Helper 二进制 + 全套协议/数学/E2E 验证通过）**
- 二进制名：`effectcraft-helper-mos-particular`（`padding: false`，单输入无回调）
- 许可：Apache-2.0，见 `LICENSE`

## 核心特性

- **确定性无状态时间模拟**：任意帧 `t` 均由 `(t, params)` 纯函数独立计算，向后/向前拖动时间轴逐位完全一致；活跃粒子上限 `5000`（使用与时间无关的确定性步长抽样，杜绝拖动闪烁）。
- **发射器 (`Emitter`)**：`Point` / `Box` / `Sphere` / `Ring` 四种形态、`point3` 发射位置与三维尺寸、发射速率、初速度与随机度、发射方向 X/Y 与圆锥扩散角（180° 为均匀球面）、预运行时间 `pre_run_sec`、确定性 SplitMix64 随机种子 `seed`。
- **粒子 (`Particle`)**：生命周期与随机度、五种解析反走样粒子形态（`Soft Glow Sphere` / `Hard Circle` / `Starburst` / `Motion Streak` / `Polygon`）、大小/透明度生命周期曲线（`Constant` / `Fade In-Out` / `Shrink`/`Fade Out` / `Pulse`/`Fade In`）、三段颜色渐变（`color_start` → `color_mid` → `color_end`）。
- **物理 (`Physics`)**：解析闭式重力/风力/线性空气阻力运动学（带小参数 Taylor 展开防抵消）、4 步中点积分的无散度 3D 解析旋度噪声（Curl Noise）湍流场。
- **摄像机与渲染 (`Camera` / `Render`)**：3D 轨道摄像机（FOV、俯仰/偏航角、距离）、深度从远到近排序、能量守恒景深散景（DOF Bokeh）、`Add` / `Screen` / `Normal` 混合模式、`render_on_transparent`（确保 EffectCraft `over` 合成器下发光粒子拥有非零预乘 Alpha）、`mix = 0` 逐位恒等、多线程行带分箱并行光栅化（`std::thread::scope`）。

## 参数概览（42 个 API 2 参数 / 53 个 flat 槽位）

| 分组 | 参数 ID |
| --- | --- |
| Emitter / 发射器 | `emitter_type`, `emitter_pos`, `emitter_size_x`, `emitter_size_y`, `emitter_size_z`, `particles_per_sec`, `velocity`, `velocity_random`, `direction_x`, `direction_y`, `spread_angle`, `pre_run_sec`, `seed` |
| Particle / 粒子 | `life_sec`, `life_random`, `particle_type`, `size`, `size_random`, `size_over_life`, `opacity`, `opacity_over_life`, `color_start`, `color_mid`, `color_end` |
| Physics / 物理 | `gravity`, `air_resistance`, `wind_x`, `wind_y`, `wind_z`, `turbulence_affect`, `turbulence_freq`, `turbulence_speed` |
| Camera / 摄像机 | `camera_fov`, `camera_orbit_x`, `camera_orbit_y`, `camera_distance`, `dof_enable`, `dof_focus_z`, `dof_aperture` |
| Render / 渲染 | `blend_mode`, `render_on_transparent`, `mix` |

## 已知说明

- EffectCraft API 2 文档称 `point3` 的 `x, y` 以缓冲像素传入，但实测当前 `effectcraft-cli` 在默认状态下会直接发送归一化值 `[0.5, 0.5, 0.0]`。`manifest.rs` 会在 `layer_size > 16` 且 `(x, y)` 位于 `[-0.5, 1.5]` 时按归一化坐标换算到缓冲像素，同时兼容未来按缓冲像素传入的实现。

## 构建与测试

```bash
# 单元测试（含解析阻力 vs RK4 对照、逐位确定性、物理方向、透明 Alpha、NaN/Inf 过滤）
cargo test --manifest-path helper/Cargo.toml --offline

# Release 构建与产物复制
cargo build --release --manifest-path helper/Cargo.toml --offline
mkdir -p dist && cp helper/target/release/effectcraft-helper-mos-particular dist/effectcraft-helper-mos-particular

# 协议 + 数学 + 视觉联系表 + effectcraft-cli 端到端验证
python3 tools/test_helper.py dist/effectcraft-helper-mos-particular
```

## 目录结构

```text
mos_particular/
  helper/
    Cargo.toml        Rust crate 配置（无多余依赖）
    Cargo.lock        离线锁文件
    src/
      engine.rs       纯 Rust 3D 粒子引擎与单元测试（零 serde_json / std::io / lang 依赖）
      manifest.rs     API 2 manifest 与 flat 参数解析
      lang.rs         mos-suite.json 与环境变量双语本地化
      i18n.json       zh / en 参数与分组译表
      main.rs         EffectCraft Helper Protocol v1 协议壳
  tools/
    test_helper.py    完整自测与 effectcraft-cli E2E 验证脚本
  tests/              tests/out/ 不入库
```
