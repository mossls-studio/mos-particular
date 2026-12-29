// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! EffectCraft API 2 manifest and flat-parameter decoder for `mos_particular` v3.0.0.

use crate::curve_ui;
use crate::engine::{
    self, AuxEmitMode, BlendMode, ColorMode, DirectionMode, EmitterType, OpacityOverLife, Params,
    ParticleType, PhysicsModel, SizeOverLife,
};
use serde_json::{json, Value};

pub const EFFECT_ID: &str = "mos.particular";

// Flat parameter slot offsets (92 f64 slots across 91 API 2 parameters).
// Group: 发射器
pub const IDX_EMITTER_TYPE: usize = 0;
pub const IDX_EMITTER_POS: usize = 1; // point: 1, 2
pub const IDX_EMITTER_Z: usize = 3;
pub const IDX_EMITTER_SIZE_X: usize = 4;
pub const IDX_EMITTER_SIZE_Y: usize = 5;
pub const IDX_EMITTER_SIZE_Z: usize = 6;
pub const IDX_PARTICLES_PER_SEC: usize = 7;
pub const IDX_PRE_RUN_SEC: usize = 8;
pub const IDX_SEED: usize = 9;

// Group: 发射器/方向与速度
pub const IDX_DIRECTION_MODE: usize = 10;
pub const IDX_VELOCITY: usize = 11;
pub const IDX_VELOCITY_RANDOM: usize = 12;
pub const IDX_DIRECTION_X: usize = 13;
pub const IDX_DIRECTION_Y: usize = 14;
pub const IDX_SPREAD_ANGLE: usize = 15;
pub const IDX_EMITTER_ROT_X: usize = 16;
pub const IDX_EMITTER_ROT_Y: usize = 17;
pub const IDX_EMITTER_ROT_Z: usize = 18;

// Group: 粒子 (size_curve_ui / opacity_curve_ui / color_ramp_ui take no flat slots)
pub const IDX_LIFE_SEC: usize = 19;
pub const IDX_LIFE_RANDOM: usize = 20;
pub const IDX_PARTICLE_TYPE: usize = 21;
pub const IDX_SPHERE_FEATHER: usize = 22;
pub const IDX_SIZE: usize = 23;
pub const IDX_SIZE_RANDOM: usize = 24;
pub const IDX_OPACITY: usize = 25;
pub const IDX_OPACITY_RANDOM: usize = 26;
pub const IDX_COLOR_MODE: usize = 27;

// Group: 粒子/旋转
pub const IDX_ROTATION: usize = 28;
pub const IDX_ROTATION_RANDOM: usize = 29;
pub const IDX_ROTATION_SPEED: usize = 30;
pub const IDX_ORIENT_TO_MOTION: usize = 31;

// Group: 物理
pub const IDX_PHYSICS_MODEL: usize = 32;
pub const IDX_GRAVITY: usize = 33;
pub const IDX_PHYSICS_TIME_FACTOR: usize = 34;

// Group: 物理/空气
pub const IDX_AIR_RESISTANCE: usize = 35;
pub const IDX_WIND_X: usize = 36;
pub const IDX_WIND_Y: usize = 37;
pub const IDX_WIND_Z: usize = 38;
pub const IDX_SPIN_AMPLITUDE: usize = 39;
pub const IDX_SPIN_FREQ: usize = 40;

// Group: 物理/湍流场
pub const IDX_TURBULENCE_AFFECT: usize = 41;
pub const IDX_TURBULENCE_AFFECT_SIZE: usize = 42;
pub const IDX_TURBULENCE_FREQ: usize = 43;
pub const IDX_TURBULENCE_SPEED: usize = 44;
pub const IDX_TURBULENCE_OCTAVES: usize = 45;
pub const IDX_TURBULENCE_FADE_IN: usize = 46;

// Group: 物理/反弹平面
pub const IDX_FLOOR_Y: usize = 47;
pub const IDX_BOUNCE_RESTITUTION: usize = 48;
pub const IDX_BOUNCE_RANDOM: usize = 49;
pub const IDX_BOUNCE_SLIDE: usize = 50;

// Group: 辅助系统
pub const IDX_AUX_EMIT: usize = 51;
pub const IDX_AUX_PARTICLES_PER_SEC: usize = 52;
pub const IDX_AUX_LIFE_SEC: usize = 53;
pub const IDX_AUX_SIZE: usize = 54;
pub const IDX_AUX_OPACITY: usize = 55;
pub const IDX_AUX_VELOCITY: usize = 56;
pub const IDX_AUX_COLOR_FROM_MAIN: usize = 57;
pub const IDX_AUX_COLOR: usize = 58; // color: 58, 59, 60, 61
pub const IDX_AUX_GRAVITY: usize = 62;

// Group: 着色
pub const IDX_SHADING_ENABLE: usize = 63;
pub const IDX_LIGHT_ANGLE: usize = 64;
pub const IDX_LIGHT_ELEVATION: usize = 65;
pub const IDX_AMBIENT: usize = 66;
pub const IDX_DIFFUSE: usize = 67;
pub const IDX_SPECULAR: usize = 68;

// Group: 世界变换
pub const IDX_WORLD_OFFSET_X: usize = 69;
pub const IDX_WORLD_OFFSET_Y: usize = 70;
pub const IDX_WORLD_OFFSET_Z: usize = 71;
pub const IDX_WORLD_ROT_X: usize = 72;
pub const IDX_WORLD_ROT_Y: usize = 73;
pub const IDX_WORLD_ROT_Z: usize = 74;

// Group: 可见性
pub const IDX_NEAR_VANISH: usize = 75;
pub const IDX_NEAR_START_FADE: usize = 76;
pub const IDX_FAR_START_FADE: usize = 77;
pub const IDX_FAR_VANISH: usize = 78;

// Group: 摄像机与渲染/摄像机与景深
pub const IDX_CAMERA_FOV: usize = 79;
pub const IDX_CAMERA_ORBIT_X: usize = 80;
pub const IDX_CAMERA_ORBIT_Y: usize = 81;
pub const IDX_CAMERA_DISTANCE: usize = 82;
pub const IDX_DOF_ENABLE: usize = 83;
pub const IDX_DOF_FOCUS_Z: usize = 84;
pub const IDX_DOF_APERTURE: usize = 85;

// Group: 摄像机与渲染/运动模糊
pub const IDX_MOTION_BLUR_ENABLE: usize = 86;
pub const IDX_SHUTTER_ANGLE: usize = 87;
pub const IDX_MOTION_BLUR_SAMPLES: usize = 88;

// Group: 摄像机与渲染
pub const IDX_BLEND_MODE: usize = 89;
pub const IDX_RENDER_ON_TRANSPARENT: usize = 90;
pub const IDX_MIX: usize = 91;

#[cfg(test)]
pub const FLAT_LEN: usize = 92;

#[inline]
fn f_at(flat: &[f64], idx: usize, default: f64) -> f64 {
    flat.get(idx)
        .copied()
        .filter(|v| v.is_finite())
        .unwrap_or(default)
}

#[inline]
fn c_at(flat: &[f64], idx: usize, default: [f32; 4]) -> [f32; 4] {
    [
        f_at(flat, idx, default[0] as f64) as f32,
        f_at(flat, idx + 1, default[1] as f64) as f32,
        f_at(flat, idx + 2, default[2] as f64) as f32,
        f_at(flat, idx + 3, default[3] as f64) as f32,
    ]
}

pub fn manifest() -> Value {
    json!({
        "api": 2,
        "id": EFFECT_ID,
        "name": "mos_particular",
        "category": "MOS 3D",
        "version": "4.0.0",
        "author": "MOSSLS",
        "description": "Deterministic 3D multi-system particle studio (Trapcode Particular v4 style) with Primary + Sub-Particle systems, standalone GPU Studio window with 20 presets in 6 folders, Point/Box/Sphere/Ring/Grid emitters, 5 direction modes, 6 particle shapes incl. Cloudlet, Air/Bounce physics, 3D shading, world transform, visibility fade, DOF bokeh, and motion blur.",
        "params": [
            // 工作室
            {
                "id": "particular_studio_ui",
                "name": "粒子工作室",
                "group": "工作室",
                "type": "customui",
                "height": 128.0,
                "default": crate::systems::serialize_state(&crate::systems::ParticularStudioState::default()),
                "expanded": true,
                "popout": false,
                "popoutSize": [1120.0, 680.0],
                "externalEditor": true
            },
            // 发射器
            { "id": "emitter_type", "name": "发射器类型", "group": "发射器", "type": "popup", "options": ["点 (Point)", "立方体 (Box)", "球体 (Sphere)", "圆环 (Ring)", "网格 (Grid)"], "default": 0 },
            { "id": "emitter_pos", "name": "发射器位置", "group": "发射器", "type": "point", "default": [0.5, 0.5] },
            { "id": "emitter_z", "name": "发射器 Z 深度 px", "group": "发射器", "type": "slider", "default": 0.0, "min": -2000.0, "max": 2000.0, "sliderMin": -500.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "emitter_size_x", "name": "发射器尺寸 X px", "group": "发射器", "type": "slider", "default": 120.0, "min": 0.0, "max": 4000.0, "sliderMin": 0.0, "sliderMax": 800.0, "decimals": 1 },
            { "id": "emitter_size_y", "name": "发射器尺寸 Y px", "group": "发射器", "type": "slider", "default": 120.0, "min": 0.0, "max": 4000.0, "sliderMin": 0.0, "sliderMax": 800.0, "decimals": 1 },
            { "id": "emitter_size_z", "name": "发射器尺寸 Z px", "group": "发射器", "type": "slider", "default": 120.0, "min": 0.0, "max": 4000.0, "sliderMin": 0.0, "sliderMax": 800.0, "decimals": 1 },
            { "id": "particles_per_sec", "name": "每秒粒子数", "group": "发射器", "type": "slider", "default": 150.0, "min": 0.0, "max": 5000.0, "sliderMin": 0.0, "sliderMax": 1000.0, "decimals": 1 },
            { "id": "pre_run_sec", "name": "预运行时间 s", "group": "发射器", "type": "slider", "default": 1.5, "min": 0.0, "max": 30.0, "sliderMin": 0.0, "sliderMax": 10.0, "decimals": 2 },
            { "id": "seed", "name": "随机种子", "group": "发射器", "type": "slider", "default": 42, "min": 0, "max": 99999, "sliderMin": 0, "sliderMax": 1000, "integer": true, "decimals": 0 },

            // 发射器/方向与速度
            { "id": "direction_mode", "name": "发射方向模式", "group": "发射器/方向与速度", "type": "popup", "options": ["全向 (Uniform)", "定向 (Directional)", "双向 (Bi-Directional)", "圆盘 (Disc)", "向外 (Outwards)"], "default": 0 },
            { "id": "velocity", "name": "初速度 px/s", "group": "发射器/方向与速度", "type": "slider", "default": 180.0, "min": 0.0, "max": 5000.0, "sliderMin": 0.0, "sliderMax": 1000.0, "decimals": 1 },
            { "id": "velocity_random", "name": "速度随机 %", "group": "发射器/方向与速度", "type": "slider", "default": 35.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "direction_x", "name": "发射方向 X", "group": "发射器/方向与速度", "type": "angle", "default": 0.0 },
            { "id": "direction_y", "name": "发射方向 Y", "group": "发射器/方向与速度", "type": "angle", "default": 0.0 },
            { "id": "spread_angle", "name": "扩散角度 °", "group": "发射器/方向与速度", "type": "slider", "default": 180.0, "min": 0.0, "max": 180.0, "sliderMin": 0.0, "sliderMax": 180.0, "decimals": 1 },
            { "id": "emitter_rot_x", "name": "发射器旋转 X", "group": "发射器/方向与速度", "type": "angle", "default": 0.0 },
            { "id": "emitter_rot_y", "name": "发射器旋转 Y", "group": "发射器/方向与速度", "type": "angle", "default": 0.0 },
            { "id": "emitter_rot_z", "name": "发射器旋转 Z", "group": "发射器/方向与速度", "type": "angle", "default": 0.0 },

            // 粒子
            { "id": "life_sec", "name": "生命周期 s", "group": "粒子", "type": "slider", "default": 2.5, "min": 0.05, "max": 30.0, "sliderMin": 0.1, "sliderMax": 10.0, "decimals": 2 },
            { "id": "life_random", "name": "生命随机 %", "group": "粒子", "type": "slider", "default": 30.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "particle_type", "name": "粒子类型", "group": "粒子", "type": "popup", "options": ["柔光球体", "硬边圆", "星芒", "运动拖尾", "多边形", "羽化云团"], "default": 0 },
            { "id": "sphere_feather", "name": "球体羽化 %", "group": "粒子", "type": "slider", "default": 50.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "size", "name": "粒子大小 px", "group": "粒子", "type": "slider", "default": 14.0, "min": 0.5, "max": 400.0, "sliderMin": 1.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "size_random", "name": "大小随机 %", "group": "粒子", "type": "slider", "default": 40.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "size_curve_ui", "name": "大小随生命曲线", "group": "粒子", "type": "customui", "height": 184.0, "default": curve_ui::default_size_curve_json(), "expanded": true, "popout": false },
            { "id": "opacity", "name": "不透明度 %", "group": "粒子", "type": "slider", "default": 90.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "opacity_random", "name": "透明随机 %", "group": "粒子", "type": "slider", "default": 0.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "opacity_curve_ui", "name": "透明随生命曲线", "group": "粒子", "type": "customui", "height": 184.0, "default": curve_ui::default_opacity_curve_json(), "expanded": true, "popout": false },
            { "id": "color_mode", "name": "着色模式", "group": "粒子", "type": "popup", "options": ["随生命渐变", "从渐变随机", "出生固定"], "default": 0 },
            { "id": "color_ramp_ui", "name": "生命色彩渐变", "group": "粒子", "type": "customui", "height": 162.0, "default": curve_ui::default_ramp_json(), "expanded": true, "popout": false },

            // 粒子/旋转
            { "id": "rotation", "name": "初始旋转", "group": "粒子/旋转", "type": "angle", "default": 0.0 },
            { "id": "rotation_random", "name": "旋转随机 %", "group": "粒子/旋转", "type": "slider", "default": 100.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "rotation_speed", "name": "旋转速度 °/s", "group": "粒子/旋转", "type": "slider", "default": 0.0, "min": -720.0, "max": 720.0, "sliderMin": -360.0, "sliderMax": 360.0, "decimals": 1 },
            { "id": "orient_to_motion", "name": "朝向运动方向", "group": "粒子/旋转", "type": "checkbox", "default": false },

            // 物理
            { "id": "physics_model", "name": "物理模型", "group": "物理", "type": "popup", "options": ["空气 (Air)", "反弹 (Bounce)"], "default": 0 },
            { "id": "gravity", "name": "重力 px/s²", "group": "物理", "type": "slider", "default": 120.0, "min": -2000.0, "max": 2000.0, "sliderMin": -600.0, "sliderMax": 600.0, "decimals": 1 },
            { "id": "physics_time_factor", "name": "物理时间倍率", "group": "物理", "type": "slider", "default": 1.0, "min": 0.0, "max": 4.0, "sliderMin": 0.0, "sliderMax": 2.0, "decimals": 2 },

            // 物理/空气
            { "id": "air_resistance", "name": "空气阻力", "group": "物理/空气", "type": "slider", "default": 0.4, "min": 0.0, "max": 10.0, "sliderMin": 0.0, "sliderMax": 4.0, "decimals": 2 },
            { "id": "wind_x", "name": "风力 X", "group": "物理/空气", "type": "slider", "default": 0.0, "min": -2000.0, "max": 2000.0, "sliderMin": -500.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "wind_y", "name": "风力 Y", "group": "物理/空气", "type": "slider", "default": 0.0, "min": -2000.0, "max": 2000.0, "sliderMin": -500.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "wind_z", "name": "风力 Z", "group": "物理/空气", "type": "slider", "default": 0.0, "min": -2000.0, "max": 2000.0, "sliderMin": -500.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "spin_amplitude", "name": "螺旋扰动幅度", "group": "物理/空气", "type": "slider", "default": 0.0, "min": 0.0, "max": 500.0, "sliderMin": 0.0, "sliderMax": 200.0, "decimals": 1 },
            { "id": "spin_freq", "name": "螺旋扰动频率", "group": "物理/空气", "type": "slider", "default": 1.5, "min": 0.05, "max": 20.0, "sliderMin": 0.1, "sliderMax": 6.0, "decimals": 2 },

            // 物理/湍流场
            { "id": "turbulence_affect", "name": "湍流影响", "group": "物理/湍流场", "type": "slider", "default": 60.0, "min": 0.0, "max": 2000.0, "sliderMin": 0.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "turbulence_affect_size", "name": "湍流影响大小 %", "group": "物理/湍流场", "type": "slider", "default": 0.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "turbulence_freq", "name": "湍流频率", "group": "物理/湍流场", "type": "slider", "default": 1.2, "min": 0.05, "max": 20.0, "sliderMin": 0.1, "sliderMax": 6.0, "decimals": 2 },
            { "id": "turbulence_speed", "name": "湍流速度", "group": "物理/湍流场", "type": "slider", "default": 0.8, "min": 0.0, "max": 10.0, "sliderMin": 0.0, "sliderMax": 4.0, "decimals": 2 },
            { "id": "turbulence_octaves", "name": "湍流倍频", "group": "物理/湍流场", "type": "slider", "default": 2, "min": 1, "max": 3, "sliderMin": 1, "sliderMax": 3, "integer": true, "decimals": 0 },
            { "id": "turbulence_fade_in", "name": "湍流淡入 s", "group": "物理/湍流场", "type": "slider", "default": 0.2, "min": 0.0, "max": 10.0, "sliderMin": 0.0, "sliderMax": 3.0, "decimals": 2 },

            // 物理/反弹平面
            { "id": "floor_y", "name": "地面高度 Y px", "group": "物理/反弹平面", "type": "slider", "default": 320.0, "min": -4000.0, "max": 4000.0, "sliderMin": -800.0, "sliderMax": 800.0, "decimals": 1 },
            { "id": "bounce_restitution", "name": "反弹弹性", "group": "物理/反弹平面", "type": "slider", "default": 0.65, "min": 0.0, "max": 1.5, "sliderMin": 0.0, "sliderMax": 1.0, "decimals": 2 },
            { "id": "bounce_random", "name": "反弹随机 %", "group": "物理/反弹平面", "type": "slider", "default": 15.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "bounce_slide", "name": "地面摩擦阻尼", "group": "物理/反弹平面", "type": "slider", "default": 0.15, "min": 0.0, "max": 1.0, "sliderMin": 0.0, "sliderMax": 1.0, "decimals": 2 },

            // 辅助系统
            { "id": "aux_emit", "name": "辅助发射模式", "group": "辅助系统", "type": "popup", "options": ["关闭", "持续发射", "反弹时发射", "消亡时发射"], "default": 0 },
            { "id": "aux_particles_per_sec", "name": "辅助发射数/速率", "group": "辅助系统", "type": "slider", "default": 12.0, "min": 0.0, "max": 200.0, "sliderMin": 0.0, "sliderMax": 60.0, "decimals": 1 },
            { "id": "aux_life_sec", "name": "辅助生命周期 s", "group": "辅助系统", "type": "slider", "default": 0.6, "min": 0.05, "max": 10.0, "sliderMin": 0.1, "sliderMax": 3.0, "decimals": 2 },
            { "id": "aux_size", "name": "辅助粒子大小 px", "group": "辅助系统", "type": "slider", "default": 6.0, "min": 0.5, "max": 200.0, "sliderMin": 1.0, "sliderMax": 40.0, "decimals": 1 },
            { "id": "aux_opacity", "name": "辅助不透明度 %", "group": "辅助系统", "type": "slider", "default": 75.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "aux_velocity", "name": "辅助初速度 px/s", "group": "辅助系统", "type": "slider", "default": 40.0, "min": 0.0, "max": 2000.0, "sliderMin": 0.0, "sliderMax": 400.0, "decimals": 1 },
            { "id": "aux_color_from_main", "name": "继承主粒子色 %", "group": "辅助系统", "type": "slider", "default": 60.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "aux_color", "name": "辅助粒子颜色", "group": "辅助系统", "type": "color", "default": [0.27, 0.83, 0.86, 1.0] },
            { "id": "aux_gravity", "name": "辅助重力 px/s²", "group": "辅助系统", "type": "slider", "default": 80.0, "min": -2000.0, "max": 2000.0, "sliderMin": -600.0, "sliderMax": 600.0, "decimals": 1 },

            // 着色
            { "id": "shading_enable", "name": "启用 3D 着色", "group": "着色", "type": "checkbox", "default": false },
            { "id": "light_angle", "name": "光源方位角", "group": "着色", "type": "angle", "default": -45.0 },
            { "id": "light_elevation", "name": "光源仰角 °", "group": "着色", "type": "slider", "default": 45.0, "min": -90.0, "max": 90.0, "sliderMin": -90.0, "sliderMax": 90.0, "decimals": 1 },
            { "id": "ambient", "name": "环境光 %", "group": "着色", "type": "slider", "default": 30.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "diffuse", "name": "漫反射 %", "group": "着色", "type": "slider", "default": 75.0, "min": 0.0, "max": 200.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "specular", "name": "镜面高光 %", "group": "着色", "type": "slider", "default": 45.0, "min": 0.0, "max": 200.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },

            // 世界变换
            { "id": "world_offset_x", "name": "世界偏移 X px", "group": "世界变换", "type": "slider", "default": 0.0, "min": -4000.0, "max": 4000.0, "sliderMin": -1000.0, "sliderMax": 1000.0, "decimals": 1 },
            { "id": "world_offset_y", "name": "世界偏移 Y px", "group": "世界变换", "type": "slider", "default": 0.0, "min": -4000.0, "max": 4000.0, "sliderMin": -1000.0, "sliderMax": 1000.0, "decimals": 1 },
            { "id": "world_offset_z", "name": "世界偏移 Z px", "group": "世界变换", "type": "slider", "default": 0.0, "min": -4000.0, "max": 4000.0, "sliderMin": -1000.0, "sliderMax": 1000.0, "decimals": 1 },
            { "id": "world_rot_x", "name": "世界旋转 X", "group": "世界变换", "type": "angle", "default": 0.0 },
            { "id": "world_rot_y", "name": "世界旋转 Y", "group": "世界变换", "type": "angle", "default": 0.0 },
            { "id": "world_rot_z", "name": "世界旋转 Z", "group": "世界变换", "type": "angle", "default": 0.0 },

            // 可见性
            { "id": "near_vanish", "name": "近端消失距离 px", "group": "可见性", "type": "slider", "default": 0.0, "min": 0.0, "max": 10000.0, "sliderMin": 0.0, "sliderMax": 2000.0, "decimals": 1 },
            { "id": "near_start_fade", "name": "近端开始淡出 px", "group": "可见性", "type": "slider", "default": 0.0, "min": 0.0, "max": 10000.0, "sliderMin": 0.0, "sliderMax": 2000.0, "decimals": 1 },
            { "id": "far_start_fade", "name": "远端开始淡出 px", "group": "可见性", "type": "slider", "default": 8000.0, "min": 0.0, "max": 20000.0, "sliderMin": 0.0, "sliderMax": 10000.0, "decimals": 1 },
            { "id": "far_vanish", "name": "远端消失距离 px", "group": "可见性", "type": "slider", "default": 10000.0, "min": 0.0, "max": 20000.0, "sliderMin": 0.0, "sliderMax": 10000.0, "decimals": 1 },

            // 摄像机与渲染/摄像机与景深
            { "id": "camera_fov", "name": "摄像机视场角 °", "group": "摄像机与渲染/摄像机与景深", "type": "slider", "default": 45.0, "min": 10.0, "max": 140.0, "sliderMin": 20.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "camera_orbit_x", "name": "摄像机俯仰", "group": "摄像机与渲染/摄像机与景深", "type": "angle", "default": 0.0 },
            { "id": "camera_orbit_y", "name": "摄像机偏航", "group": "摄像机与渲染/摄像机与景深", "type": "angle", "default": 0.0 },
            { "id": "camera_distance", "name": "摄像机距离 px", "group": "摄像机与渲染/摄像机与景深", "type": "slider", "default": 1000.0, "min": 100.0, "max": 10000.0, "sliderMin": 250.0, "sliderMax": 3000.0, "decimals": 1 },
            { "id": "dof_enable", "name": "启用景深", "group": "摄像机与渲染/摄像机与景深", "type": "checkbox", "default": false },
            { "id": "dof_focus_z", "name": "对焦 Z 偏移 px", "group": "摄像机与渲染/摄像机与景深", "type": "slider", "default": 0.0, "min": -5000.0, "max": 5000.0, "sliderMin": -1000.0, "sliderMax": 1000.0, "decimals": 1 },
            { "id": "dof_aperture", "name": "光圈大小 px", "group": "摄像机与渲染/摄像机与景深", "type": "slider", "default": 12.0, "min": 0.0, "max": 200.0, "sliderMin": 0.0, "sliderMax": 60.0, "decimals": 1 },

            // 摄像机与渲染/运动模糊
            { "id": "motion_blur_enable", "name": "启用运动模糊", "group": "摄像机与渲染/运动模糊", "type": "checkbox", "default": false },
            { "id": "shutter_angle", "name": "快门角度 °", "group": "摄像机与渲染/运动模糊", "type": "slider", "default": 180.0, "min": 0.0, "max": 720.0, "sliderMin": 0.0, "sliderMax": 360.0, "decimals": 1 },
            { "id": "motion_blur_samples", "name": "运动模糊采样", "group": "摄像机与渲染/运动模糊", "type": "slider", "default": 6, "min": 2, "max": 16, "sliderMin": 2, "sliderMax": 12, "integer": true, "decimals": 0 },

            // 摄像机与渲染 (mix strictly last!)
            { "id": "blend_mode", "name": "混合模式", "group": "摄像机与渲染", "type": "popup", "options": ["相加 (Add)", "滤色 (Screen)", "正常 (Normal)"], "default": 0 },
            { "id": "render_on_transparent", "name": "仅输出透明粒子", "group": "摄像机与渲染", "type": "checkbox", "default": false },
            { "id": "mix", "name": "混合 %", "group": "摄像机与渲染", "type": "slider", "default": 100.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 }
        ]
    })
}

pub fn parse_params(
    flat: &[f64],
    texts: &[String],
    origin: [f64; 2],
    layer_size: [f64; 2],
    scale: f64,
) -> Params {
    let d = Params::default();
    let safe_scale = if scale.is_finite() && scale > 1e-4 {
        scale
    } else {
        1.0
    };
    let lw = if layer_size[0].is_finite() && layer_size[0] > 0.0 {
        layer_size[0]
    } else {
        1920.0
    };
    let lh = if layer_size[1].is_finite() && layer_size[1] > 0.0 {
        layer_size[1]
    } else {
        1080.0
    };
    let ox = if origin[0].is_finite() { origin[0] } else { 0.0 };
    let oy = if origin[1].is_finite() { origin[1] } else { 0.0 };

    let def_ex = ox + lw * 0.5 * safe_scale;
    let def_ey = oy + lh * 0.5 * safe_scale;
    let ex_buf = f_at(flat, IDX_EMITTER_POS, def_ex);
    let ey_buf = f_at(flat, IDX_EMITTER_POS + 1, def_ey);
    let ez_world = f_at(flat, IDX_EMITTER_Z, 0.0);

    let emitter_pos = [
        (ex_buf - ox) / safe_scale - lw * 0.5,
        (ey_buf - oy) / safe_scale - lh * 0.5,
        ez_world,
    ];

    let seed_f = f_at(flat, IDX_SEED, d.seed as f64).round().clamp(0.0, 99999.0);
    let oct_f = f_at(flat, IDX_TURBULENCE_OCTAVES, d.turbulence_octaves as f64)
        .round()
        .clamp(1.0, 3.0);
    let mb_f = f_at(flat, IDX_MOTION_BLUR_SAMPLES, d.motion_blur_samples as f64)
        .round()
        .clamp(2.0, 16.0);

    Params {
        emitter_type: EmitterType::from_index(f_at(flat, IDX_EMITTER_TYPE, 0.0).round() as i32),
        emitter_pos,
        emitter_size_x: f_at(flat, IDX_EMITTER_SIZE_X, d.emitter_size_x),
        emitter_size_y: f_at(flat, IDX_EMITTER_SIZE_Y, d.emitter_size_y),
        emitter_size_z: f_at(flat, IDX_EMITTER_SIZE_Z, d.emitter_size_z),
        particles_per_sec: f_at(flat, IDX_PARTICLES_PER_SEC, d.particles_per_sec),
        pre_run_sec: f_at(flat, IDX_PRE_RUN_SEC, d.pre_run_sec),
        seed: seed_f as u64,

        direction_mode: DirectionMode::from_index(f_at(flat, IDX_DIRECTION_MODE, 0.0).round() as i32),
        velocity: f_at(flat, IDX_VELOCITY, d.velocity),
        velocity_random: (f_at(flat, IDX_VELOCITY_RANDOM, d.velocity_random * 100.0) * 0.01)
            .clamp(0.0, 1.0),
        direction_x: f_at(flat, IDX_DIRECTION_X, d.direction_x),
        direction_y: f_at(flat, IDX_DIRECTION_Y, d.direction_y),
        spread_angle: f_at(flat, IDX_SPREAD_ANGLE, d.spread_angle),
        emitter_rot_x: f_at(flat, IDX_EMITTER_ROT_X, d.emitter_rot_x),
        emitter_rot_y: f_at(flat, IDX_EMITTER_ROT_Y, d.emitter_rot_y),
        emitter_rot_z: f_at(flat, IDX_EMITTER_ROT_Z, d.emitter_rot_z),

        life_sec: f_at(flat, IDX_LIFE_SEC, d.life_sec),
        life_random: (f_at(flat, IDX_LIFE_RANDOM, d.life_random * 100.0) * 0.01).clamp(0.0, 1.0),
        particle_type: ParticleType::from_index(f_at(flat, IDX_PARTICLE_TYPE, 0.0).round() as i32),
        sphere_feather: (f_at(flat, IDX_SPHERE_FEATHER, d.sphere_feather * 100.0) * 0.01)
            .clamp(0.0, 1.0),
        size: f_at(flat, IDX_SIZE, d.size),
        size_random: (f_at(flat, IDX_SIZE_RANDOM, d.size_random * 100.0) * 0.01).clamp(0.0, 1.0),
        size_over_life: SizeOverLife::FadeInOut,
        size_curve_lut: curve_ui::bake_curve_lut(texts.get(1).map(String::as_str).unwrap_or(""), true),
        opacity: (f_at(flat, IDX_OPACITY, d.opacity * 100.0) * 0.01).clamp(0.0, 1.0),
        opacity_random: (f_at(flat, IDX_OPACITY_RANDOM, d.opacity_random * 100.0) * 0.01)
            .clamp(0.0, 1.0),
        opacity_over_life: OpacityOverLife::FadeInOut,
        opacity_curve_lut: curve_ui::bake_curve_lut(texts.get(2).map(String::as_str).unwrap_or(""), false),
        color_mode: ColorMode::from_index(f_at(flat, IDX_COLOR_MODE, 0.0).round() as i32),
        color_start: d.color_start,
        color_mid: d.color_mid,
        color_end: d.color_end,
        color_ramp: curve_ui::bake_ramp(texts.get(3).map(String::as_str).unwrap_or("")),

        rotation: f_at(flat, IDX_ROTATION, d.rotation),
        rotation_random: (f_at(flat, IDX_ROTATION_RANDOM, d.rotation_random * 100.0) * 0.01)
            .clamp(0.0, 1.0),
        rotation_speed: f_at(flat, IDX_ROTATION_SPEED, d.rotation_speed),
        orient_to_motion: f_at(flat, IDX_ORIENT_TO_MOTION, 0.0) >= 0.5,

        physics_model: PhysicsModel::from_index(f_at(flat, IDX_PHYSICS_MODEL, 0.0).round() as i32),
        gravity: f_at(flat, IDX_GRAVITY, d.gravity),
        physics_time_factor: f_at(flat, IDX_PHYSICS_TIME_FACTOR, d.physics_time_factor).clamp(0.0, 4.0),

        air_resistance: f_at(flat, IDX_AIR_RESISTANCE, d.air_resistance),
        wind_x: f_at(flat, IDX_WIND_X, d.wind_x),
        wind_y: f_at(flat, IDX_WIND_Y, d.wind_y),
        wind_z: f_at(flat, IDX_WIND_Z, d.wind_z),
        spin_amplitude: f_at(flat, IDX_SPIN_AMPLITUDE, d.spin_amplitude),
        spin_freq: f_at(flat, IDX_SPIN_FREQ, d.spin_freq),

        turbulence_affect: f_at(flat, IDX_TURBULENCE_AFFECT, d.turbulence_affect),
        turbulence_affect_size: (f_at(
            flat,
            IDX_TURBULENCE_AFFECT_SIZE,
            d.turbulence_affect_size * 100.0,
        ) * 0.01)
            .clamp(0.0, 1.0),
        turbulence_freq: f_at(flat, IDX_TURBULENCE_FREQ, d.turbulence_freq),
        turbulence_speed: f_at(flat, IDX_TURBULENCE_SPEED, d.turbulence_speed),
        turbulence_octaves: oct_f as u32,
        turbulence_fade_in: f_at(flat, IDX_TURBULENCE_FADE_IN, d.turbulence_fade_in).max(0.0),

        floor_y: f_at(flat, IDX_FLOOR_Y, d.floor_y),
        bounce_restitution: f_at(flat, IDX_BOUNCE_RESTITUTION, d.bounce_restitution).clamp(0.0, 1.5),
        bounce_random: (f_at(flat, IDX_BOUNCE_RANDOM, d.bounce_random * 100.0) * 0.01)
            .clamp(0.0, 1.0),
        bounce_slide: f_at(flat, IDX_BOUNCE_SLIDE, d.bounce_slide).clamp(0.0, 1.0),

        aux_emit: AuxEmitMode::from_index(f_at(flat, IDX_AUX_EMIT, 0.0).round() as i32),
        aux_particles_per_sec: f_at(flat, IDX_AUX_PARTICLES_PER_SEC, d.aux_particles_per_sec),
        aux_life_sec: f_at(flat, IDX_AUX_LIFE_SEC, d.aux_life_sec),
        aux_size: f_at(flat, IDX_AUX_SIZE, d.aux_size),
        aux_opacity: (f_at(flat, IDX_AUX_OPACITY, d.aux_opacity * 100.0) * 0.01).clamp(0.0, 1.0),
        aux_velocity: f_at(flat, IDX_AUX_VELOCITY, d.aux_velocity),
        aux_color_from_main: (f_at(flat, IDX_AUX_COLOR_FROM_MAIN, d.aux_color_from_main * 100.0)
            * 0.01)
            .clamp(0.0, 1.0),
        aux_color: c_at(flat, IDX_AUX_COLOR, d.aux_color),
        aux_gravity: f_at(flat, IDX_AUX_GRAVITY, d.aux_gravity),

        shading_enable: f_at(flat, IDX_SHADING_ENABLE, 0.0) >= 0.5,
        light_angle: f_at(flat, IDX_LIGHT_ANGLE, d.light_angle),
        light_elevation: f_at(flat, IDX_LIGHT_ELEVATION, d.light_elevation),
        ambient: (f_at(flat, IDX_AMBIENT, d.ambient * 100.0) * 0.01).clamp(0.0, 1.0),
        diffuse: (f_at(flat, IDX_DIFFUSE, d.diffuse * 100.0) * 0.01).clamp(0.0, 2.0),
        specular: (f_at(flat, IDX_SPECULAR, d.specular * 100.0) * 0.01).clamp(0.0, 2.0),

        world_offset_x: f_at(flat, IDX_WORLD_OFFSET_X, d.world_offset_x),
        world_offset_y: f_at(flat, IDX_WORLD_OFFSET_Y, d.world_offset_y),
        world_offset_z: f_at(flat, IDX_WORLD_OFFSET_Z, d.world_offset_z),
        world_rot_x: f_at(flat, IDX_WORLD_ROT_X, d.world_rot_x),
        world_rot_y: f_at(flat, IDX_WORLD_ROT_Y, d.world_rot_y),
        world_rot_z: f_at(flat, IDX_WORLD_ROT_Z, d.world_rot_z),

        near_vanish: f_at(flat, IDX_NEAR_VANISH, d.near_vanish).max(0.0),
        near_start_fade: f_at(flat, IDX_NEAR_START_FADE, d.near_start_fade).max(0.0),
        far_start_fade: f_at(flat, IDX_FAR_START_FADE, d.far_start_fade).max(0.0),
        far_vanish: f_at(flat, IDX_FAR_VANISH, d.far_vanish).max(0.0),

        camera_fov: f_at(flat, IDX_CAMERA_FOV, d.camera_fov),
        camera_orbit_x: f_at(flat, IDX_CAMERA_ORBIT_X, d.camera_orbit_x),
        camera_orbit_y: f_at(flat, IDX_CAMERA_ORBIT_Y, d.camera_orbit_y),
        camera_distance: f_at(flat, IDX_CAMERA_DISTANCE, d.camera_distance),
        dof_enable: f_at(flat, IDX_DOF_ENABLE, 0.0) >= 0.5,
        dof_focus_z: f_at(flat, IDX_DOF_FOCUS_Z, d.dof_focus_z),
        dof_aperture: f_at(flat, IDX_DOF_APERTURE, d.dof_aperture),

        motion_blur_enable: f_at(flat, IDX_MOTION_BLUR_ENABLE, 0.0) >= 0.5,
        shutter_angle: f_at(flat, IDX_SHUTTER_ANGLE, d.shutter_angle),
        motion_blur_samples: mb_f as u32,

        blend_mode: BlendMode::from_index(f_at(flat, IDX_BLEND_MODE, 0.0).round() as i32),
        render_on_transparent: f_at(flat, IDX_RENDER_ON_TRANSPARENT, 0.0) >= 0.5,
        mix: (f_at(flat, IDX_MIX, d.mix * 100.0) * 0.01).clamp(0.0, 1.0),
    }
}

pub fn padding_from_flat(flat: &[f64], scale: f64) -> u32 {
    let p = parse_params(flat, &[], [0.0, 0.0], [1920.0, 1080.0], scale);
    engine::padding(&p, scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, HashSet};

    const LEGACY_41_IDS: &[&str] = &[
        "emitter_type",
        "emitter_pos",
        "emitter_z",
        "emitter_size_x",
        "emitter_size_y",
        "emitter_size_z",
        "particles_per_sec",
        "velocity",
        "velocity_random",
        "direction_x",
        "direction_y",
        "spread_angle",
        "pre_run_sec",
        "seed",
        "life_sec",
        "life_random",
        "particle_type",
        "size",
        "size_random",
        "size_curve_ui",
        "opacity",
        "opacity_curve_ui",
        "color_ramp_ui",
        "gravity",
        "air_resistance",
        "wind_x",
        "wind_y",
        "wind_z",
        "turbulence_affect",
        "turbulence_freq",
        "turbulence_speed",
        "camera_fov",
        "camera_orbit_x",
        "camera_orbit_y",
        "camera_distance",
        "dof_enable",
        "dof_focus_z",
        "dof_aperture",
        "blend_mode",
        "render_on_transparent",
        "mix",
    ];

    #[test]
    fn manifest_sliders_groups_and_flat_count_valid() {
        let m = manifest();
        assert_eq!(m["api"], 2);
        assert_eq!(m["id"], EFFECT_ID);
        assert_eq!(m["version"], "4.0.0");

        let params = m["params"].as_array().unwrap();
        let mut flat_count = 0usize;
        let mut slot_of: HashMap<String, usize> = HashMap::new();
        let mut seen_ids = HashSet::new();
        let mut seen_groups = HashSet::new();
        let mut seen_parents = HashSet::new();
        let mut prev_group = "";
        let mut prev_parent = "";
        let mut custom_ui_ids = Vec::new();

        for p in params {
            let id = p["id"].as_str().unwrap();
            assert!(seen_ids.insert(id.to_owned()), "duplicate param id {id}");

            let group = p["group"].as_str().unwrap();
            if group != prev_group {
                assert!(
                    seen_groups.insert(group.to_owned()),
                    "non-contiguous group `{group}` at param `{id}`"
                );
                prev_group = group;
            }
            let parent = group.split('/').next().unwrap();
            if parent != prev_parent {
                assert!(
                    seen_parents.insert(parent.to_owned()),
                    "non-contiguous parent group `{parent}` at param `{id}`"
                );
                prev_parent = parent;
            }

            let ty = p["type"].as_str().unwrap();
            slot_of.insert(id.to_owned(), flat_count);
            match ty {
                "slider" => {
                    let min = p["min"].as_f64().unwrap();
                    let max = p["max"].as_f64().unwrap();
                    let def = p["default"].as_f64().unwrap();
                    assert!(min <= def && def <= max, "bad default for {id}");
                    if let (Some(smin), Some(smax)) = (p.get("sliderMin"), p.get("sliderMax")) {
                        assert!(
                            smin.as_f64().unwrap() <= smax.as_f64().unwrap(),
                            "bad slider range for {id}"
                        );
                    }
                    flat_count += 1;
                }
                "angle" | "checkbox" => flat_count += 1,
                "popup" => {
                    let opts = p["options"].as_array().unwrap();
                    let def = p["default"].as_i64().unwrap();
                    assert!(def >= 0 && (def as usize) < opts.len());
                    flat_count += 1;
                }
                "point" => {
                    assert_eq!(p["default"].as_array().unwrap().len(), 2);
                    flat_count += 2;
                }
                "point3" => {
                    assert_eq!(p["default"].as_array().unwrap().len(), 3);
                    flat_count += 3;
                }
                "color" => {
                    assert_eq!(p["default"].as_array().unwrap().len(), 4);
                    flat_count += 4;
                }
                "layer" => flat_count += 1,
                "customui" => custom_ui_ids.push(id.to_owned()),
                "text" | "hidden" => {}
                other => panic!("unexpected type {other}"),
            }
        }

        // All 41 legacy IDs must remain present.
        for &legacy_id in LEGACY_41_IDS {
            assert!(seen_ids.contains(legacy_id), "missing legacy id `{legacy_id}`");
        }
        assert_eq!(
            custom_ui_ids,
            vec!["particular_studio_ui", "size_curve_ui", "opacity_curve_ui", "color_ramp_ui"]
        );
        assert_eq!(params.last().unwrap()["id"], "mix");
        assert_eq!(params.len(), 92);
        assert_eq!(flat_count, FLAT_LEN);

        // Lock every IDX_* constant strictly to manifest order.
        let checks = [
            ("emitter_type", IDX_EMITTER_TYPE),
            ("emitter_pos", IDX_EMITTER_POS),
            ("emitter_z", IDX_EMITTER_Z),
            ("emitter_size_x", IDX_EMITTER_SIZE_X),
            ("emitter_size_y", IDX_EMITTER_SIZE_Y),
            ("emitter_size_z", IDX_EMITTER_SIZE_Z),
            ("particles_per_sec", IDX_PARTICLES_PER_SEC),
            ("pre_run_sec", IDX_PRE_RUN_SEC),
            ("seed", IDX_SEED),
            ("direction_mode", IDX_DIRECTION_MODE),
            ("velocity", IDX_VELOCITY),
            ("velocity_random", IDX_VELOCITY_RANDOM),
            ("direction_x", IDX_DIRECTION_X),
            ("direction_y", IDX_DIRECTION_Y),
            ("spread_angle", IDX_SPREAD_ANGLE),
            ("emitter_rot_x", IDX_EMITTER_ROT_X),
            ("emitter_rot_y", IDX_EMITTER_ROT_Y),
            ("emitter_rot_z", IDX_EMITTER_ROT_Z),
            ("life_sec", IDX_LIFE_SEC),
            ("life_random", IDX_LIFE_RANDOM),
            ("particle_type", IDX_PARTICLE_TYPE),
            ("sphere_feather", IDX_SPHERE_FEATHER),
            ("size", IDX_SIZE),
            ("size_random", IDX_SIZE_RANDOM),
            ("opacity", IDX_OPACITY),
            ("opacity_random", IDX_OPACITY_RANDOM),
            ("color_mode", IDX_COLOR_MODE),
            ("rotation", IDX_ROTATION),
            ("rotation_random", IDX_ROTATION_RANDOM),
            ("rotation_speed", IDX_ROTATION_SPEED),
            ("orient_to_motion", IDX_ORIENT_TO_MOTION),
            ("physics_model", IDX_PHYSICS_MODEL),
            ("gravity", IDX_GRAVITY),
            ("physics_time_factor", IDX_PHYSICS_TIME_FACTOR),
            ("air_resistance", IDX_AIR_RESISTANCE),
            ("wind_x", IDX_WIND_X),
            ("wind_y", IDX_WIND_Y),
            ("wind_z", IDX_WIND_Z),
            ("spin_amplitude", IDX_SPIN_AMPLITUDE),
            ("spin_freq", IDX_SPIN_FREQ),
            ("turbulence_affect", IDX_TURBULENCE_AFFECT),
            ("turbulence_affect_size", IDX_TURBULENCE_AFFECT_SIZE),
            ("turbulence_freq", IDX_TURBULENCE_FREQ),
            ("turbulence_speed", IDX_TURBULENCE_SPEED),
            ("turbulence_octaves", IDX_TURBULENCE_OCTAVES),
            ("turbulence_fade_in", IDX_TURBULENCE_FADE_IN),
            ("floor_y", IDX_FLOOR_Y),
            ("bounce_restitution", IDX_BOUNCE_RESTITUTION),
            ("bounce_random", IDX_BOUNCE_RANDOM),
            ("bounce_slide", IDX_BOUNCE_SLIDE),
            ("aux_emit", IDX_AUX_EMIT),
            ("aux_particles_per_sec", IDX_AUX_PARTICLES_PER_SEC),
            ("aux_life_sec", IDX_AUX_LIFE_SEC),
            ("aux_size", IDX_AUX_SIZE),
            ("aux_opacity", IDX_AUX_OPACITY),
            ("aux_velocity", IDX_AUX_VELOCITY),
            ("aux_color_from_main", IDX_AUX_COLOR_FROM_MAIN),
            ("aux_color", IDX_AUX_COLOR),
            ("aux_gravity", IDX_AUX_GRAVITY),
            ("shading_enable", IDX_SHADING_ENABLE),
            ("light_angle", IDX_LIGHT_ANGLE),
            ("light_elevation", IDX_LIGHT_ELEVATION),
            ("ambient", IDX_AMBIENT),
            ("diffuse", IDX_DIFFUSE),
            ("specular", IDX_SPECULAR),
            ("world_offset_x", IDX_WORLD_OFFSET_X),
            ("world_offset_y", IDX_WORLD_OFFSET_Y),
            ("world_offset_z", IDX_WORLD_OFFSET_Z),
            ("world_rot_x", IDX_WORLD_ROT_X),
            ("world_rot_y", IDX_WORLD_ROT_Y),
            ("world_rot_z", IDX_WORLD_ROT_Z),
            ("near_vanish", IDX_NEAR_VANISH),
            ("near_start_fade", IDX_NEAR_START_FADE),
            ("far_start_fade", IDX_FAR_START_FADE),
            ("far_vanish", IDX_FAR_VANISH),
            ("camera_fov", IDX_CAMERA_FOV),
            ("camera_orbit_x", IDX_CAMERA_ORBIT_X),
            ("camera_orbit_y", IDX_CAMERA_ORBIT_Y),
            ("camera_distance", IDX_CAMERA_DISTANCE),
            ("dof_enable", IDX_DOF_ENABLE),
            ("dof_focus_z", IDX_DOF_FOCUS_Z),
            ("dof_aperture", IDX_DOF_APERTURE),
            ("motion_blur_enable", IDX_MOTION_BLUR_ENABLE),
            ("shutter_angle", IDX_SHUTTER_ANGLE),
            ("motion_blur_samples", IDX_MOTION_BLUR_SAMPLES),
            ("blend_mode", IDX_BLEND_MODE),
            ("render_on_transparent", IDX_RENDER_ON_TRANSPARENT),
            ("mix", IDX_MIX),
        ];
        for (id, idx) in checks {
            assert_eq!(slot_of.get(id).copied(), Some(idx), "slot mismatch for {id}");
        }
    }

    #[test]
    fn i18n_covers_all_params_and_groups() {
        let m = manifest();
        let table: Value = serde_json::from_str(include_str!("i18n.json")).unwrap();
        let groups = table["groups"].as_object().unwrap();
        let params_i18n = table["params"].as_object().unwrap();
        for p in m["params"].as_array().unwrap() {
            let g = p["group"].as_str().unwrap();
            assert!(groups.contains_key(g), "missing i18n group `{g}`");
            let id = p["id"].as_str().unwrap();
            let entry = params_i18n.get(id).unwrap_or_else(|| panic!("missing i18n param `{id}`"));
            assert!(entry["name"]["zh"].is_string());
            assert!(entry["name"]["en"].is_string());
            if let Some(opts) = p.get("options").and_then(|v| v.as_array()) {
                assert_eq!(entry["options"]["zh"].as_array().unwrap().len(), opts.len(), "zh opts mismatch for {id}");
                assert_eq!(entry["options"]["en"].as_array().unwrap().len(), opts.len(), "en opts mismatch for {id}");
            }
        }
    }

    #[test]
    fn emitter_point_and_z_decode_as_buffer_pixels() {
        let mut flat = vec![0.0; FLAT_LEN];
        flat[IDX_EMITTER_POS] = 960.0;
        flat[IDX_EMITTER_POS + 1] = 540.0;
        flat[IDX_EMITTER_Z] = -125.0;
        let p = parse_params(&flat, &[], [0.0, 0.0], [1920.0, 1080.0], 1.0);
        assert!((p.emitter_pos[0] - 0.0).abs() < 1e-9);
        assert!((p.emitter_pos[1] - 0.0).abs() < 1e-9);
        assert!((p.emitter_pos[2] - (-125.0)).abs() < 1e-9);

        flat[IDX_EMITTER_POS] = 0.5;
        flat[IDX_EMITTER_POS + 1] = 0.5;
        let corner = parse_params(&flat, &[], [0.0, 0.0], [1920.0, 1080.0], 1.0);
        assert!((corner.emitter_pos[0] - (-959.5)).abs() < 1e-9);
        assert!((corner.emitter_pos[1] - (-539.5)).abs() < 1e-9);
    }
}
