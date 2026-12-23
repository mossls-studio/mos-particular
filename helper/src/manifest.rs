// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! EffectCraft API 2 manifest and flat-parameter decoder for `mos_particular`.

use crate::curve_ui;
use crate::engine::{self, BlendMode, EmitterType, OpacityOverLife, Params, ParticleType, SizeOverLife};
use serde_json::{json, Value};

pub const EFFECT_ID: &str = "mos.particular";

// Flat parameter slot offsets (53 f64 slots across 43 API 2 parameters).
pub const IDX_EMITTER_TYPE: usize = 0;
pub const IDX_EMITTER_POS: usize = 1; // point: 1, 2
pub const IDX_EMITTER_Z: usize = 3;
pub const IDX_EMITTER_SIZE_X: usize = 4;
pub const IDX_EMITTER_SIZE_Y: usize = 5;
pub const IDX_EMITTER_SIZE_Z: usize = 6;
pub const IDX_PARTICLES_PER_SEC: usize = 7;
pub const IDX_VELOCITY: usize = 8;
pub const IDX_VELOCITY_RANDOM: usize = 9;
pub const IDX_DIRECTION_X: usize = 10;
pub const IDX_DIRECTION_Y: usize = 11;
pub const IDX_SPREAD_ANGLE: usize = 12;
pub const IDX_PRE_RUN_SEC: usize = 13;
pub const IDX_SEED: usize = 14;

pub const IDX_LIFE_SEC: usize = 15;
pub const IDX_LIFE_RANDOM: usize = 16;
pub const IDX_PARTICLE_TYPE: usize = 17;
pub const IDX_SIZE: usize = 18;
pub const IDX_SIZE_RANDOM: usize = 19;
pub const IDX_SIZE_OVER_LIFE: usize = 20;
pub const IDX_OPACITY: usize = 21;
pub const IDX_OPACITY_OVER_LIFE: usize = 22;
pub const IDX_COLOR_START: usize = 23; // color: 23..27
pub const IDX_COLOR_MID: usize = 27; // color: 27..31
pub const IDX_COLOR_END: usize = 31; // color: 31..35

pub const IDX_GRAVITY: usize = 35;
pub const IDX_AIR_RESISTANCE: usize = 36;
pub const IDX_WIND_X: usize = 37;
pub const IDX_WIND_Y: usize = 38;
pub const IDX_WIND_Z: usize = 39;
pub const IDX_TURBULENCE_AFFECT: usize = 40;
pub const IDX_TURBULENCE_FREQ: usize = 41;
pub const IDX_TURBULENCE_SPEED: usize = 42;

pub const IDX_CAMERA_FOV: usize = 43;
pub const IDX_CAMERA_ORBIT_X: usize = 44;
pub const IDX_CAMERA_ORBIT_Y: usize = 45;
pub const IDX_CAMERA_DISTANCE: usize = 46;
pub const IDX_DOF_ENABLE: usize = 47;
pub const IDX_DOF_FOCUS_Z: usize = 48;
pub const IDX_DOF_APERTURE: usize = 49;

pub const IDX_BLEND_MODE: usize = 50;
pub const IDX_RENDER_ON_TRANSPARENT: usize = 51;
pub const IDX_MIX: usize = 52;

#[cfg(test)]
pub const FLAT_LEN: usize = 53;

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
        "version": "1.0.0",
        "author": "MOSSLS",
        "description": "Deterministic 3D particle system (Trapcode Particular style) with analytical physics, swirl curl turbulence, 5 particle shapes, 3D orbit camera, and DOF bokeh.",
        "params": [
            // Emitter
            { "id": "emitter_type", "name": "发射器类型", "group": "发射器", "type": "popup", "options": ["点 (Point)", "立方体 (Box)", "球体 (Sphere)", "圆环 (Ring)"], "default": 0 },
            { "id": "emitter_pos", "name": "发射器位置", "group": "发射器", "type": "point", "default": [0.5, 0.5] },
            { "id": "emitter_z", "name": "发射器 Z 深度 px", "group": "发射器", "type": "slider", "default": 0.0, "min": -2000.0, "max": 2000.0, "sliderMin": -500.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "emitter_size_x", "name": "发射器尺寸 X px", "group": "发射器", "type": "slider", "default": 120.0, "min": 0.0, "max": 4000.0, "sliderMin": 0.0, "sliderMax": 800.0, "decimals": 1 },
            { "id": "emitter_size_y", "name": "发射器尺寸 Y px", "group": "发射器", "type": "slider", "default": 120.0, "min": 0.0, "max": 4000.0, "sliderMin": 0.0, "sliderMax": 800.0, "decimals": 1 },
            { "id": "emitter_size_z", "name": "发射器尺寸 Z px", "group": "发射器", "type": "slider", "default": 120.0, "min": 0.0, "max": 4000.0, "sliderMin": 0.0, "sliderMax": 800.0, "decimals": 1 },
            { "id": "particles_per_sec", "name": "每秒粒子数", "group": "发射器", "type": "slider", "default": 150.0, "min": 0.0, "max": 5000.0, "sliderMin": 0.0, "sliderMax": 1000.0, "decimals": 1 },
            { "id": "velocity", "name": "初速度 px/s", "group": "发射器", "type": "slider", "default": 180.0, "min": 0.0, "max": 5000.0, "sliderMin": 0.0, "sliderMax": 1000.0, "decimals": 1 },
            { "id": "velocity_random", "name": "速度随机 %", "group": "发射器", "type": "slider", "default": 35.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "direction_x", "name": "发射方向 X", "group": "发射器", "type": "angle", "default": 0.0 },
            { "id": "direction_y", "name": "发射方向 Y", "group": "发射器", "type": "angle", "default": 0.0 },
            { "id": "spread_angle", "name": "扩散角度 °", "group": "发射器", "type": "slider", "default": 180.0, "min": 0.0, "max": 180.0, "sliderMin": 0.0, "sliderMax": 180.0, "decimals": 1 },
            { "id": "pre_run_sec", "name": "预运行时间 s", "group": "发射器", "type": "slider", "default": 1.5, "min": 0.0, "max": 30.0, "sliderMin": 0.0, "sliderMax": 10.0, "decimals": 2 },
            { "id": "seed", "name": "随机种子", "group": "发射器", "type": "slider", "default": 42, "min": 0, "max": 99999, "sliderMin": 0, "sliderMax": 1000, "integer": true, "decimals": 0 },

            // Particle
            { "id": "life_sec", "name": "生命周期 s", "group": "粒子", "type": "slider", "default": 2.5, "min": 0.05, "max": 30.0, "sliderMin": 0.1, "sliderMax": 10.0, "decimals": 2 },
            { "id": "life_random", "name": "生命随机 %", "group": "粒子", "type": "slider", "default": 30.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "particle_type", "name": "粒子类型", "group": "粒子", "type": "popup", "options": ["柔光球体", "硬边圆", "星芒", "运动拖尾", "多边形"], "default": 0 },
            { "id": "size", "name": "粒子大小 px", "group": "粒子", "type": "slider", "default": 14.0, "min": 0.5, "max": 400.0, "sliderMin": 1.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "size_random", "name": "大小随机 %", "group": "粒子", "type": "slider", "default": 40.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "size_over_life", "name": "大小随生命", "group": "粒子", "type": "popup", "options": ["恒定", "淡入淡出", "逐渐缩小", "脉冲"], "default": 1 },
            { "id": "size_curve_ui", "name": "大小曲线编辑器", "group": "粒子", "type": "custom_ui", "height": 152.0, "default": curve_ui::default_size_curve_json(), "expanded": true },
            { "id": "opacity", "name": "不透明度 %", "group": "粒子", "type": "slider", "default": 90.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "opacity_over_life", "name": "透明随生命", "group": "粒子", "type": "popup", "options": ["恒定", "淡入淡出", "淡出", "淡入"], "default": 1 },
            { "id": "opacity_curve_ui", "name": "透明曲线编辑器", "group": "粒子", "type": "custom_ui", "height": 152.0, "default": curve_ui::default_opacity_curve_json(), "expanded": true },
            { "id": "color_start", "name": "起始颜色", "group": "粒子", "type": "color", "default": [1.0, 0.92, 0.72, 1.0] },
            { "id": "color_mid", "name": "中间颜色", "group": "粒子", "type": "color", "default": [1.0, 0.52, 0.18, 1.0] },
            { "id": "color_end", "name": "结束颜色", "group": "粒子", "type": "color", "default": [0.45, 0.16, 0.65, 1.0] },
            { "id": "color_ramp_ui", "name": "生命色彩渐变", "group": "粒子", "type": "custom_ui", "height": 112.0, "default": curve_ui::default_ramp_json(), "expanded": true },

            // Physics
            { "id": "gravity", "name": "重力 px/s²", "group": "物理", "type": "slider", "default": 120.0, "min": -2000.0, "max": 2000.0, "sliderMin": -600.0, "sliderMax": 600.0, "decimals": 1 },
            { "id": "air_resistance", "name": "空气阻力", "group": "物理", "type": "slider", "default": 0.4, "min": 0.0, "max": 10.0, "sliderMin": 0.0, "sliderMax": 4.0, "decimals": 2 },
            { "id": "wind_x", "name": "风力 X", "group": "物理", "type": "slider", "default": 0.0, "min": -2000.0, "max": 2000.0, "sliderMin": -500.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "wind_y", "name": "风力 Y", "group": "物理", "type": "slider", "default": 0.0, "min": -2000.0, "max": 2000.0, "sliderMin": -500.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "wind_z", "name": "风力 Z", "group": "物理", "type": "slider", "default": 0.0, "min": -2000.0, "max": 2000.0, "sliderMin": -500.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "turbulence_affect", "name": "湍流影响", "group": "物理", "type": "slider", "default": 60.0, "min": 0.0, "max": 2000.0, "sliderMin": 0.0, "sliderMax": 500.0, "decimals": 1 },
            { "id": "turbulence_freq", "name": "湍流频率", "group": "物理", "type": "slider", "default": 1.2, "min": 0.05, "max": 20.0, "sliderMin": 0.1, "sliderMax": 6.0, "decimals": 2 },
            { "id": "turbulence_speed", "name": "湍流速度", "group": "物理", "type": "slider", "default": 0.8, "min": 0.0, "max": 10.0, "sliderMin": 0.0, "sliderMax": 4.0, "decimals": 2 },

            // Camera
            { "id": "camera_fov", "name": "摄像机视场角 °", "group": "摄像机", "type": "slider", "default": 45.0, "min": 10.0, "max": 140.0, "sliderMin": 20.0, "sliderMax": 100.0, "decimals": 1 },
            { "id": "camera_orbit_x", "name": "摄像机俯仰", "group": "摄像机", "type": "angle", "default": 0.0 },
            { "id": "camera_orbit_y", "name": "摄像机偏航", "group": "摄像机", "type": "angle", "default": 0.0 },
            { "id": "camera_distance", "name": "摄像机距离 px", "group": "摄像机", "type": "slider", "default": 1000.0, "min": 100.0, "max": 10000.0, "sliderMin": 250.0, "sliderMax": 3000.0, "decimals": 1 },
            { "id": "dof_enable", "name": "启用景深", "group": "摄像机", "type": "checkbox", "default": false },
            { "id": "dof_focus_z", "name": "对焦 Z 偏移 px", "group": "摄像机", "type": "slider", "default": 0.0, "min": -5000.0, "max": 5000.0, "sliderMin": -1000.0, "sliderMax": 1000.0, "decimals": 1 },
            { "id": "dof_aperture", "name": "光圈大小 px", "group": "摄像机", "type": "slider", "default": 12.0, "min": 0.0, "max": 200.0, "sliderMin": 0.0, "sliderMax": 60.0, "decimals": 1 },

            // Render
            { "id": "blend_mode", "name": "混合模式", "group": "渲染", "type": "popup", "options": ["相加 (Add)", "滤色 (Screen)", "正常 (Normal)"], "default": 0 },
            { "id": "render_on_transparent", "name": "仅输出透明粒子", "group": "渲染", "type": "checkbox", "default": false },
            { "id": "mix", "name": "混合 %", "group": "渲染", "type": "slider", "default": 100.0, "min": 0.0, "max": 100.0, "sliderMin": 0.0, "sliderMax": 100.0, "decimals": 1 }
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

    // `point` x, y arrive in buffer pixels relative to buffer origin; `emitter_z` is layer px.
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

    Params {
        emitter_type: EmitterType::from_index(f_at(flat, IDX_EMITTER_TYPE, 0.0).round() as i32),
        emitter_pos,
        emitter_size_x: f_at(flat, IDX_EMITTER_SIZE_X, d.emitter_size_x),
        emitter_size_y: f_at(flat, IDX_EMITTER_SIZE_Y, d.emitter_size_y),
        emitter_size_z: f_at(flat, IDX_EMITTER_SIZE_Z, d.emitter_size_z),
        particles_per_sec: f_at(flat, IDX_PARTICLES_PER_SEC, d.particles_per_sec),
        velocity: f_at(flat, IDX_VELOCITY, d.velocity),
        velocity_random: (f_at(flat, IDX_VELOCITY_RANDOM, d.velocity_random * 100.0) * 0.01)
            .clamp(0.0, 1.0),
        direction_x: f_at(flat, IDX_DIRECTION_X, d.direction_x),
        direction_y: f_at(flat, IDX_DIRECTION_Y, d.direction_y),
        spread_angle: f_at(flat, IDX_SPREAD_ANGLE, d.spread_angle),
        pre_run_sec: f_at(flat, IDX_PRE_RUN_SEC, d.pre_run_sec),
        seed: seed_f as u64,

        life_sec: f_at(flat, IDX_LIFE_SEC, d.life_sec),
        life_random: (f_at(flat, IDX_LIFE_RANDOM, d.life_random * 100.0) * 0.01).clamp(0.0, 1.0),
        particle_type: ParticleType::from_index(f_at(flat, IDX_PARTICLE_TYPE, 0.0).round() as i32),
        size: f_at(flat, IDX_SIZE, d.size),
        size_random: (f_at(flat, IDX_SIZE_RANDOM, d.size_random * 100.0) * 0.01).clamp(0.0, 1.0),
        size_over_life: SizeOverLife::from_index(f_at(flat, IDX_SIZE_OVER_LIFE, 1.0).round() as i32),
        size_curve_lut: texts.first().and_then(|s| curve_ui::bake_curve_lut(s, true)),
        opacity: (f_at(flat, IDX_OPACITY, d.opacity * 100.0) * 0.01).clamp(0.0, 1.0),
        opacity_over_life: OpacityOverLife::from_index(
            f_at(flat, IDX_OPACITY_OVER_LIFE, 1.0).round() as i32,
        ),
        opacity_curve_lut: texts.get(1).and_then(|s| curve_ui::bake_curve_lut(s, false)),
        color_start: c_at(flat, IDX_COLOR_START, d.color_start),
        color_mid: c_at(flat, IDX_COLOR_MID, d.color_mid),
        color_end: c_at(flat, IDX_COLOR_END, d.color_end),
        color_ramp: texts.get(2).and_then(|s| curve_ui::bake_ramp(s)),

        gravity: f_at(flat, IDX_GRAVITY, d.gravity),
        air_resistance: f_at(flat, IDX_AIR_RESISTANCE, d.air_resistance),
        wind_x: f_at(flat, IDX_WIND_X, d.wind_x),
        wind_y: f_at(flat, IDX_WIND_Y, d.wind_y),
        wind_z: f_at(flat, IDX_WIND_Z, d.wind_z),
        turbulence_affect: f_at(flat, IDX_TURBULENCE_AFFECT, d.turbulence_affect),
        turbulence_freq: f_at(flat, IDX_TURBULENCE_FREQ, d.turbulence_freq),
        turbulence_speed: f_at(flat, IDX_TURBULENCE_SPEED, d.turbulence_speed),

        camera_fov: f_at(flat, IDX_CAMERA_FOV, d.camera_fov),
        camera_orbit_x: f_at(flat, IDX_CAMERA_ORBIT_X, d.camera_orbit_x),
        camera_orbit_y: f_at(flat, IDX_CAMERA_ORBIT_Y, d.camera_orbit_y),
        camera_distance: f_at(flat, IDX_CAMERA_DISTANCE, d.camera_distance),
        dof_enable: f_at(flat, IDX_DOF_ENABLE, 0.0) >= 0.5,
        dof_focus_z: f_at(flat, IDX_DOF_FOCUS_Z, d.dof_focus_z),
        dof_aperture: f_at(flat, IDX_DOF_APERTURE, d.dof_aperture),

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

    #[test]
    fn manifest_sliders_and_flat_count_valid() {
        let m = manifest();
        assert_eq!(m["api"], 2);
        assert_eq!(m["id"], EFFECT_ID);
        let params = m["params"].as_array().unwrap();
        let mut flat_count = 0usize;
        for p in params {
            let ty = p["type"].as_str().unwrap();
            match ty {
                "slider" => {
                    let min = p["min"].as_f64().unwrap();
                    let max = p["max"].as_f64().unwrap();
                    let def = p["default"].as_f64().unwrap();
                    assert!(min <= def && def <= max, "bad default for {}", p["id"]);
                    if let (Some(smin), Some(smax)) = (p.get("sliderMin"), p.get("sliderMax")) {
                        assert!(
                            smin.as_f64().unwrap() <= smax.as_f64().unwrap(),
                            "bad slider range for {}",
                            p["id"]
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
                "text" | "hidden" | "custom_ui" => {}
                other => panic!("unexpected type {other}"),
            }
        }
        assert_eq!(params.len(), 46);
        assert_eq!(flat_count, FLAT_LEN);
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

        // Raw corner pixel coordinate (0.5, 0.5) must stay near the top-left corner, not remap to center.
        flat[IDX_EMITTER_POS] = 0.5;
        flat[IDX_EMITTER_POS + 1] = 0.5;
        let corner = parse_params(&flat, &[], [0.0, 0.0], [1920.0, 1080.0], 1.0);
        assert!((corner.emitter_pos[0] - (-959.5)).abs() < 1e-9);
        assert!((corner.emitter_pos[1] - (-539.5)).abs() < 1e-9);
    }
}
