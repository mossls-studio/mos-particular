// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! 20 rich Multi-System & Sub-Particle System presets organized in 6 folders.

use crate::engine::{AuxEmitMode, BlendMode, ColorMode, DirectionMode, EmitterType, ParticleType, PhysicsModel};
use crate::systems::{ParticleSystemNode, ParticularStudioState, SystemRole};

pub const FOLDER_NAMES: [&str; 6] = [
    "火焰与烟花",
    "自然气候",
    "魔法与能量",
    "烟雾与云团",
    "几何与抽象",
    "极简氛围",
];

pub struct PresetEntry {
    pub folder: usize,
    pub id: &'static str,
    pub name: &'static str,
    pub build: fn() -> ParticularStudioState,
}

pub const PRESETS: &[PresetEntry] = &[
    // Folder 0: 火焰与烟花 (4)
    PresetEntry { folder: 0, id: "fireworks_burst", name: "烟花爆裂", build: fireworks_burst },
    PresetEntry { folder: 0, id: "campfire_embers", name: "篝火余烬", build: campfire_embers },
    PresetEntry { folder: 0, id: "meteor_shower", name: "流星雨拖尾", build: meteor_shower },
    PresetEntry { folder: 0, id: "lava_splash", name: "熔岩飞溅", build: lava_splash },
    // Folder 1: 自然气候 (4)
    PresetEntry { folder: 1, id: "winter_snow", name: "冬日飘雪", build: winter_snow },
    PresetEntry { folder: 1, id: "sakura_drift", name: "樱花飞舞", build: sakura_drift },
    PresetEntry { folder: 1, id: "firefly_mist", name: "萤火虫森雾", build: firefly_mist },
    PresetEntry { folder: 1, id: "dandelion_breeze", name: "蒲公英微风", build: dandelion_breeze },
    // Folder 2: 魔法与能量 (4)
    PresetEntry { folder: 2, id: "star_vortex", name: "星辰漩涡", build: star_vortex },
    PresetEntry { folder: 2, id: "magic_trail", name: "魔法粒子轨迹", build: magic_trail },
    PresetEntry { folder: 2, id: "cyber_neon_rain", name: "赛博霓虹雨", build: cyber_neon_rain },
    PresetEntry { folder: 2, id: "quantum_warp", name: "量子跃迁光束", build: quantum_warp },
    // Folder 3: 烟雾与云团 (3)
    PresetEntry { folder: 3, id: "cinematic_smoke", name: "电影体积烟雾", build: cinematic_smoke },
    PresetEntry { folder: 3, id: "morning_mist", name: "柔和晨雾光尘", build: morning_mist },
    PresetEntry { folder: 3, id: "magic_color_smoke", name: "魔法彩烟", build: magic_color_smoke },
    // Folder 4: 几何与抽象 (3)
    PresetEntry { folder: 4, id: "grid_matrix_3d", name: "3D 网格矩阵", build: grid_matrix_3d },
    PresetEntry { folder: 4, id: "sonic_ring_pulse", name: "音浪圆环脉冲", build: sonic_ring_pulse },
    PresetEntry { folder: 4, id: "bouncing_balls", name: "弹跳彩球", build: bouncing_balls },
    // Folder 5: 极简氛围 (2)
    PresetEntry { folder: 5, id: "air_dust", name: "电影空气尘埃", build: air_dust },
    PresetEntry { folder: 5, id: "soft_bokeh", name: "柔和散景光斑", build: soft_bokeh },
];

pub fn presets_in_folder(folder: usize) -> Vec<(usize, &'static PresetEntry)> {
    PRESETS
        .iter()
        .enumerate()
        .filter(|(_, p)| p.folder == folder)
        .collect()
}

fn base_state(name: &str) -> ParticularStudioState {
    let mut st = ParticularStudioState::default();
    st.use_studio_systems = true;
    st.preset_name = name.to_string();
    st.systems.clear();
    st.next_uid = 1;
    st.selected = Some(0);
    st.render_on_transparent = false;
    st.mix = 1.0;
    st
}

fn push_sys(st: &mut ParticularStudioState, mut node: ParticleSystemNode) -> u32 {
    let uid = st.next_uid;
    st.next_uid += 1;
    node.uid = uid;
    st.systems.push(node);
    uid
}

fn sub_role(parent_uid: u32, trigger: AuxEmitMode, iv: f32, ic: f32, isz: f32) -> SystemRole {
    SystemRole::SubSystem {
        parent_uid,
        trigger,
        inherit_velocity: iv,
        inherit_color: ic,
        inherit_size: isz,
    }
}

// ---------------------------------------------------------------------------
// Folder 0: 火焰与烟花
// ---------------------------------------------------------------------------

fn fireworks_burst() -> ParticularStudioState {
    let mut st = base_state("烟花爆裂");
    st.camera_distance = 1350.0;
    st.motion_blur_enable = true;
    st.shutter_angle = 160.0;

    let mut shell = ParticleSystemNode::default();
    shell.name = "礼花弹".to_string();
    shell.emitter_type = EmitterType::Point as i32;
    shell.emitter_pos = [0.0, 260.0, 0.0];
    shell.particles_per_sec = 2.5;
    shell.pre_run_sec = 2.4;
    shell.seed = 101;
    shell.direction_mode = DirectionMode::Directional as i32;
    shell.direction_x = -90.0;
    shell.spread_angle = 16.0;
    shell.velocity = 440.0;
    shell.velocity_random = 0.22;
    shell.life_sec = 1.15;
    shell.life_random = 0.2;
    shell.particle_type = ParticleType::SoftGlowSphere as i32;
    shell.size = 14.0;
    shell.gravity = 190.0;
    shell.air_resistance = 0.25;
    shell.color_ramp = vec![
        (0.0, [1.0, 0.98, 0.85, 1.0]),
        (0.5, [1.0, 0.65, 0.25, 1.0]),
        (1.0, [1.0, 0.35, 0.15, 1.0]),
    ];
    let p_uid = push_sys(&mut st, shell);

    let mut trail = ParticleSystemNode::default();
    trail.name = "升空尾焰".to_string();
    trail.role = sub_role(p_uid, AuxEmitMode::Continuously, 0.12, 0.7, 0.35);
    trail.particles_per_sec = 26.0;
    trail.life_sec = 0.45;
    trail.size = 6.5;
    trail.velocity = 28.0;
    trail.gravity = 60.0;
    trail.opacity = 0.72;
    trail.particle_type = ParticleType::SoftGlowSphere as i32;
    trail.color_ramp = vec![
        (0.0, [1.0, 0.9, 0.65, 1.0]),
        (0.6, [1.0, 0.45, 0.12, 0.8]),
        (1.0, [0.35, 0.1, 0.05, 0.0]),
    ];
    push_sys(&mut st, trail);

    let mut burst = ParticleSystemNode::default();
    burst.name = "绽放星火".to_string();
    burst.role = sub_role(p_uid, AuxEmitMode::AtDeath, 0.2, 0.15, 0.35);
    burst.particles_per_sec = 42.0;
    burst.life_sec = 1.35;
    burst.life_random = 0.3;
    burst.size = 10.5;
    burst.velocity = 250.0;
    burst.velocity_random = 0.32;
    burst.spread_angle = 180.0;
    burst.gravity = 135.0;
    burst.air_resistance = 1.15;
    burst.particle_type = ParticleType::Starburst as i32;
    burst.color_mode = ColorMode::OverLife as i32;
    burst.color_ramp = vec![
        (0.0, [1.0, 0.98, 0.92, 1.0]),
        (0.3, [1.0, 0.78, 0.28, 1.0]),
        (0.7, [1.0, 0.28, 0.55, 0.95]),
        (1.0, [0.45, 0.15, 0.95, 0.0]),
    ];
    burst.blend_mode = BlendMode::Add as i32;
    push_sys(&mut st, burst);
    st
}

fn campfire_embers() -> ParticularStudioState {
    let mut st = base_state("篝火余烬");
    let mut flame = ParticleSystemNode::default();
    flame.name = "跃动火芯".to_string();
    flame.emitter_type = EmitterType::Box as i32;
    flame.emitter_pos = [0.0, 180.0, 0.0];
    flame.emitter_size_x = 180.0;
    flame.emitter_size_y = 20.0;
    flame.emitter_size_z = 90.0;
    flame.particles_per_sec = 68.0;
    flame.pre_run_sec = 2.0;
    flame.seed = 202;
    flame.direction_mode = DirectionMode::Directional as i32;
    flame.direction_x = -90.0;
    flame.spread_angle = 26.0;
    flame.velocity = 130.0;
    flame.life_sec = 1.25;
    flame.size = 46.0;
    flame.size_random = 0.45;
    flame.sphere_feather = 0.85;
    flame.opacity = 0.65;
    flame.gravity = -110.0;
    flame.turbulence_affect = 95.0;
    flame.turbulence_freq = 1.8;
    flame.turbulence_speed = 1.4;
    flame.particle_type = ParticleType::Cloudlet as i32;
    flame.color_ramp = vec![
        (0.0, [1.0, 0.98, 0.72, 0.95]),
        (0.35, [1.0, 0.52, 0.08, 0.85]),
        (0.75, [0.75, 0.14, 0.02, 0.45]),
        (1.0, [0.18, 0.06, 0.05, 0.0]),
    ];
    let f_uid = push_sys(&mut st, flame);

    let mut sparks = ParticleSystemNode::default();
    sparks.name = "飞溅火星".to_string();
    sparks.role = sub_role(f_uid, AuxEmitMode::Continuously, 0.6, 0.25, 0.2);
    sparks.particles_per_sec = 3.5;
    sparks.life_sec = 1.6;
    sparks.size = 7.0;
    sparks.velocity = 95.0;
    sparks.gravity = -85.0;
    sparks.turbulence_affect = 140.0;
    sparks.turbulence_freq = 2.4;
    sparks.particle_type = ParticleType::SoftGlowSphere as i32;
    sparks.color_ramp = vec![
        (0.0, [1.0, 0.95, 0.6, 1.0]),
        (0.6, [1.0, 0.45, 0.1, 0.9]),
        (1.0, [0.8, 0.15, 0.05, 0.0]),
    ];
    push_sys(&mut st, sparks);
    st
}

fn meteor_shower() -> ParticularStudioState {
    let mut st = base_state("流星雨拖尾");
    st.motion_blur_enable = true;
    st.shutter_angle = 220.0;

    let mut head = ParticleSystemNode::default();
    head.name = "流星核心".to_string();
    head.emitter_type = EmitterType::Box as i32;
    head.emitter_pos = [-220.0, -220.0, 0.0];
    head.emitter_size_x = 900.0;
    head.emitter_size_y = 260.0;
    head.emitter_size_z = 350.0;
    head.particles_per_sec = 6.5;
    head.pre_run_sec = 2.0;
    head.seed = 303;
    head.direction_mode = DirectionMode::Directional as i32;
    head.direction_x = 28.0;
    head.direction_y = 0.0;
    head.spread_angle = 5.0;
    head.velocity = 580.0;
    head.velocity_random = 0.25;
    head.life_sec = 1.45;
    head.size = 16.0;
    head.particle_type = ParticleType::MotionStreak as i32;
    head.color_ramp = vec![
        (0.0, [0.88, 0.96, 1.0, 1.0]),
        (0.45, [0.45, 0.82, 1.0, 0.95]),
        (1.0, [0.25, 0.45, 1.0, 0.0]),
    ];
    let h_uid = push_sys(&mut st, head);

    let mut tail = ParticleSystemNode::default();
    tail.name = "电离尾迹".to_string();
    tail.role = sub_role(h_uid, AuxEmitMode::Continuously, 0.08, 0.85, 0.4);
    tail.particles_per_sec = 32.0;
    tail.life_sec = 0.65;
    tail.size = 8.0;
    tail.velocity = 22.0;
    tail.opacity = 0.78;
    tail.turbulence_affect = 45.0;
    tail.particle_type = ParticleType::SoftGlowSphere as i32;
    tail.color_ramp = vec![
        (0.0, [0.95, 0.98, 1.0, 0.95]),
        (0.5, [0.32, 0.76, 1.0, 0.7]),
        (1.0, [0.18, 0.28, 0.9, 0.0]),
    ];
    push_sys(&mut st, tail);
    st
}

fn lava_splash() -> ParticularStudioState {
    let mut st = base_state("熔岩飞溅");
    let mut magma = ParticleSystemNode::default();
    magma.name = "熔岩抛射".to_string();
    magma.emitter_type = EmitterType::Point as i32;
    magma.emitter_pos = [0.0, 140.0, 0.0];
    magma.particles_per_sec = 22.0;
    magma.pre_run_sec = 2.0;
    magma.seed = 404;
    magma.direction_mode = DirectionMode::Directional as i32;
    magma.direction_x = -90.0;
    magma.spread_angle = 36.0;
    magma.velocity = 390.0;
    magma.velocity_random = 0.35;
    magma.life_sec = 2.8;
    magma.size = 18.0;
    magma.size_random = 0.4;
    magma.physics_model = PhysicsModel::Bounce as i32;
    magma.gravity = 420.0;
    magma.floor_y = 220.0;
    magma.bounce_restitution = 0.55;
    magma.bounce_random = 0.25;
    magma.particle_type = ParticleType::SoftGlowSphere as i32;
    magma.color_ramp = vec![
        (0.0, [1.0, 0.95, 0.65, 1.0]),
        (0.4, [1.0, 0.36, 0.05, 1.0]),
        (1.0, [0.45, 0.05, 0.02, 0.8]),
    ];
    let m_uid = push_sys(&mut st, magma);

    let mut bounce_sparks = ParticleSystemNode::default();
    bounce_sparks.name = "落地溅射".to_string();
    bounce_sparks.role = sub_role(m_uid, AuxEmitMode::AtBounce, 0.35, 0.6, 0.35);
    bounce_sparks.particles_per_sec = 12.0;
    bounce_sparks.life_sec = 0.85;
    bounce_sparks.size = 7.5;
    bounce_sparks.velocity = 170.0;
    bounce_sparks.gravity = 320.0;
    bounce_sparks.particle_type = ParticleType::HardCircle as i32;
    bounce_sparks.color_ramp = vec![
        (0.0, [1.0, 0.92, 0.55, 1.0]),
        (0.6, [1.0, 0.3, 0.05, 0.9]),
        (1.0, [0.35, 0.05, 0.02, 0.0]),
    ];
    push_sys(&mut st, bounce_sparks);
    st
}

// ---------------------------------------------------------------------------
// Folder 1: 自然气候
// ---------------------------------------------------------------------------

fn winter_snow() -> ParticularStudioState {
    let mut st = base_state("冬日飘雪");
    st.dof_enable = true;
    st.dof_focus_z = 0.0;
    st.dof_aperture = 16.0;

    let mut main_snow = ParticleSystemNode::default();
    main_snow.name = "主雪花层".to_string();
    main_snow.emitter_type = EmitterType::Box as i32;
    main_snow.emitter_pos = [0.0, -340.0, 0.0];
    main_snow.emitter_size_x = 1900.0;
    main_snow.emitter_size_y = 120.0;
    main_snow.emitter_size_z = 900.0;
    main_snow.particles_per_sec = 95.0;
    main_snow.pre_run_sec = 4.5;
    main_snow.seed = 505;
    main_snow.velocity = 45.0;
    main_snow.gravity = 58.0;
    main_snow.wind_x = 32.0;
    main_snow.turbulence_affect = 65.0;
    main_snow.turbulence_freq = 0.7;
    main_snow.turbulence_speed = 0.5;
    main_snow.life_sec = 7.5;
    main_snow.size = 11.0;
    main_snow.size_random = 0.55;
    main_snow.opacity = 0.85;
    main_snow.particle_type = ParticleType::SoftGlowSphere as i32;
    main_snow.blend_mode = BlendMode::Screen as i32;
    main_snow.color_ramp = vec![
        (0.0, [0.95, 0.98, 1.0, 0.95]),
        (1.0, [0.76, 0.88, 1.0, 0.65]),
    ];
    push_sys(&mut st, main_snow);

    let mut far_mist = ParticleSystemNode::default();
    far_mist.name = "细碎雪雾".to_string();
    far_mist.emitter_type = EmitterType::Box as i32;
    far_mist.emitter_pos = [0.0, -320.0, 260.0];
    far_mist.emitter_size_x = 2200.0;
    far_mist.emitter_size_y = 160.0;
    far_mist.emitter_size_z = 500.0;
    far_mist.particles_per_sec = 140.0;
    far_mist.pre_run_sec = 5.0;
    far_mist.seed = 506;
    far_mist.velocity = 25.0;
    far_mist.gravity = 38.0;
    far_mist.wind_x = 20.0;
    far_mist.life_sec = 9.0;
    far_mist.size = 5.0;
    far_mist.opacity = 0.45;
    far_mist.blend_mode = BlendMode::Screen as i32;
    far_mist.color_ramp = vec![
        (0.0, [0.85, 0.92, 1.0, 0.6]),
        (1.0, [0.7, 0.82, 0.98, 0.3]),
    ];
    push_sys(&mut st, far_mist);
    st
}

fn sakura_drift() -> ParticularStudioState {
    let mut st = base_state("樱花飞舞");
    let mut petals = ParticleSystemNode::default();
    petals.name = "樱花花瓣".to_string();
    petals.emitter_type = EmitterType::Box as i32;
    petals.emitter_pos = [-320.0, -260.0, 0.0];
    petals.emitter_size_x = 1200.0;
    petals.emitter_size_y = 260.0;
    petals.emitter_size_z = 600.0;
    petals.particles_per_sec = 38.0;
    petals.pre_run_sec = 4.0;
    petals.seed = 606;
    petals.velocity = 75.0;
    petals.gravity = 34.0;
    petals.wind_x = 85.0;
    petals.spin_amplitude = 38.0;
    petals.spin_freq = 1.6;
    petals.turbulence_affect = 55.0;
    petals.life_sec = 6.0;
    petals.size = 18.0;
    petals.size_random = 0.45;
    petals.rotation_random = 1.0;
    petals.rotation_speed = 95.0;
    petals.particle_type = ParticleType::Polygon as i32;
    petals.blend_mode = BlendMode::Normal as i32;
    petals.color_mode = ColorMode::RandomFromGradient as i32;
    petals.color_ramp = vec![
        (0.0, [1.0, 0.88, 0.93, 0.95]),
        (0.5, [1.0, 0.68, 0.80, 0.9]),
        (1.0, [0.95, 0.50, 0.68, 0.85]),
    ];
    push_sys(&mut st, petals);

    let mut glow = ParticleSystemNode::default();
    glow.name = "粉白花尘".to_string();
    glow.emitter_type = EmitterType::Box as i32;
    glow.emitter_size_x = 1500.0;
    glow.emitter_size_y = 700.0;
    glow.emitter_size_z = 500.0;
    glow.particles_per_sec = 22.0;
    glow.pre_run_sec = 3.0;
    glow.seed = 607;
    glow.velocity = 24.0;
    glow.wind_x = 40.0;
    glow.life_sec = 4.5;
    glow.size = 14.0;
    glow.opacity = 0.35;
    glow.particle_type = ParticleType::SoftGlowSphere as i32;
    glow.color_ramp = vec![
        (0.0, [1.0, 0.92, 0.95, 0.6]),
        (1.0, [1.0, 0.72, 0.85, 0.0]),
    ];
    push_sys(&mut st, glow);
    st
}

fn firefly_mist() -> ParticularStudioState {
    let mut st = base_state("萤火虫森雾");
    let mut bugs = ParticleSystemNode::default();
    bugs.name = "萤火虫".to_string();
    bugs.emitter_type = EmitterType::Box as i32;
    bugs.emitter_size_x = 1200.0;
    bugs.emitter_size_y = 580.0;
    bugs.emitter_size_z = 500.0;
    bugs.particles_per_sec = 18.0;
    bugs.pre_run_sec = 3.5;
    bugs.seed = 707;
    bugs.velocity = 32.0;
    bugs.life_sec = 5.0;
    bugs.size = 18.0;
    bugs.size_random = 0.4;
    bugs.turbulence_affect = 90.0;
    bugs.turbulence_freq = 1.1;
    bugs.turbulence_speed = 0.7;
    bugs.particle_type = ParticleType::SoftGlowSphere as i32;
    bugs.color_ramp = vec![
        (0.0, [0.95, 1.0, 0.62, 0.0]),
        (0.3, [0.85, 1.0, 0.35, 1.0]),
        (0.7, [0.55, 0.95, 0.25, 0.9]),
        (1.0, [0.25, 0.65, 0.15, 0.0]),
    ];
    let b_uid = push_sys(&mut st, bugs);

    let mut trail = ParticleSystemNode::default();
    trail.name = "微光尾尘".to_string();
    trail.role = sub_role(b_uid, AuxEmitMode::Continuously, 0.05, 0.9, 0.25);
    trail.particles_per_sec = 8.0;
    trail.life_sec = 0.9;
    trail.size = 5.0;
    trail.opacity = 0.5;
    trail.velocity = 8.0;
    trail.particle_type = ParticleType::SoftGlowSphere as i32;
    push_sys(&mut st, trail);
    st
}

fn dandelion_breeze() -> ParticularStudioState {
    let mut st = base_state("蒲公英微风");
    let mut seeds = ParticleSystemNode::default();
    seeds.name = "绒毛种子".to_string();
    seeds.emitter_type = EmitterType::Sphere as i32;
    seeds.emitter_pos = [-360.0, 60.0, 0.0];
    seeds.emitter_size_x = 120.0;
    seeds.emitter_size_y = 120.0;
    seeds.emitter_size_z = 120.0;
    seeds.particles_per_sec = 22.0;
    seeds.pre_run_sec = 3.5;
    seeds.seed = 808;
    seeds.direction_mode = DirectionMode::Directional as i32;
    seeds.direction_x = -12.0;
    seeds.spread_angle = 28.0;
    seeds.velocity = 110.0;
    seeds.air_resistance = 0.45;
    seeds.wind_x = 62.0;
    seeds.wind_y = -24.0;
    seeds.turbulence_affect = 80.0;
    seeds.turbulence_freq = 0.9;
    seeds.life_sec = 5.5;
    seeds.size = 15.0;
    seeds.size_random = 0.35;
    seeds.particle_type = ParticleType::Starburst as i32;
    seeds.opacity = 0.88;
    seeds.blend_mode = BlendMode::Screen as i32;
    seeds.color_ramp = vec![
        (0.0, [1.0, 0.98, 0.92, 0.95]),
        (0.7, [0.95, 0.96, 0.88, 0.7]),
        (1.0, [0.88, 0.92, 0.85, 0.0]),
    ];
    push_sys(&mut st, seeds);
    st
}

// ---------------------------------------------------------------------------
// Folder 2: 魔法与能量
// ---------------------------------------------------------------------------

fn star_vortex() -> ParticularStudioState {
    let mut st = base_state("星辰漩涡");
    st.camera_orbit_x = -18.0;
    st.camera_orbit_y = 22.0;

    let mut ring = ParticleSystemNode::default();
    ring.name = "星环主旋".to_string();
    ring.emitter_type = EmitterType::Ring as i32;
    ring.emitter_size_x = 280.0;
    ring.emitter_size_y = 280.0;
    ring.emitter_size_z = 30.0;
    ring.particles_per_sec = 92.0;
    ring.pre_run_sec = 3.0;
    ring.seed = 909;
    ring.direction_mode = DirectionMode::Disc as i32;
    ring.velocity = 85.0;
    ring.spin_amplitude = 140.0;
    ring.spin_freq = 1.9;
    ring.turbulence_affect = 42.0;
    ring.life_sec = 3.2;
    ring.size = 14.0;
    ring.size_random = 0.45;
    ring.particle_type = ParticleType::Starburst as i32;
    ring.color_ramp = vec![
        (0.0, [0.92, 0.96, 1.0, 1.0]),
        (0.35, [0.45, 0.78, 1.0, 0.95]),
        (0.75, [0.68, 0.35, 1.0, 0.8]),
        (1.0, [0.18, 0.1, 0.65, 0.0]),
    ];
    push_sys(&mut st, ring);

    let mut core = ParticleSystemNode::default();
    core.name = "星核辉光".to_string();
    core.emitter_type = EmitterType::Sphere as i32;
    core.emitter_size_x = 90.0;
    core.emitter_size_y = 90.0;
    core.emitter_size_z = 90.0;
    core.particles_per_sec = 35.0;
    core.pre_run_sec = 2.0;
    core.seed = 910;
    core.velocity = 35.0;
    core.life_sec = 2.4;
    core.size = 38.0;
    core.opacity = 0.55;
    core.particle_type = ParticleType::SoftGlowSphere as i32;
    core.color_ramp = vec![
        (0.0, [1.0, 0.98, 1.0, 0.9]),
        (0.5, [0.38, 0.72, 1.0, 0.55]),
        (1.0, [0.22, 0.18, 0.85, 0.0]),
    ];
    push_sys(&mut st, core);
    st
}

fn magic_trail() -> ParticularStudioState {
    let mut st = base_state("魔法粒子轨迹");
    let mut orb = ParticleSystemNode::default();
    orb.name = "魔力光球".to_string();
    orb.emitter_type = EmitterType::Ring as i32;
    orb.emitter_size_x = 210.0;
    orb.emitter_size_y = 140.0;
    orb.emitter_size_z = 120.0;
    orb.particles_per_sec = 14.0;
    orb.pre_run_sec = 2.5;
    orb.seed = 1001;
    orb.velocity = 160.0;
    orb.spin_amplitude = 95.0;
    orb.spin_freq = 2.2;
    orb.life_sec = 1.9;
    orb.size = 16.0;
    orb.particle_type = ParticleType::SoftGlowSphere as i32;
    orb.color_ramp = vec![
        (0.0, [0.88, 1.0, 1.0, 1.0]),
        (0.5, [0.35, 0.88, 1.0, 0.95]),
        (1.0, [0.68, 0.35, 1.0, 0.0]),
    ];
    let o_uid = push_sys(&mut st, orb);

    let mut dust = ParticleSystemNode::default();
    dust.name = "星尘拖尾".to_string();
    dust.role = sub_role(o_uid, AuxEmitMode::Continuously, 0.12, 0.7, 0.35);
    dust.particles_per_sec = 24.0;
    dust.life_sec = 0.85;
    dust.size = 8.0;
    dust.velocity = 28.0;
    dust.turbulence_affect = 65.0;
    dust.particle_type = ParticleType::Starburst as i32;
    dust.color_ramp = vec![
        (0.0, [1.0, 0.95, 1.0, 1.0]),
        (0.5, [0.65, 0.45, 1.0, 0.85]),
        (1.0, [0.22, 0.85, 1.0, 0.0]),
    ];
    push_sys(&mut st, dust);
    st
}

fn cyber_neon_rain() -> ParticularStudioState {
    let mut st = base_state("赛博霓虹雨");
    st.motion_blur_enable = true;
    st.shutter_angle = 200.0;

    let mut rain = ParticleSystemNode::default();
    rain.name = "霓虹雨线".to_string();
    rain.emitter_type = EmitterType::Box as i32;
    rain.emitter_pos = [0.0, -340.0, 0.0];
    rain.emitter_size_x = 1800.0;
    rain.emitter_size_y = 80.0;
    rain.emitter_size_z = 650.0;
    rain.particles_per_sec = 90.0;
    rain.pre_run_sec = 2.0;
    rain.seed = 1101;
    rain.direction_mode = DirectionMode::Directional as i32;
    rain.direction_x = 90.0;
    rain.spread_angle = 3.0;
    rain.velocity = 760.0;
    rain.life_sec = 1.4;
    rain.size = 7.0;
    rain.physics_model = PhysicsModel::Bounce as i32;
    rain.floor_y = 260.0;
    rain.bounce_restitution = 0.25;
    rain.particle_type = ParticleType::MotionStreak as i32;
    rain.color_mode = ColorMode::RandomFromGradient as i32;
    rain.color_ramp = vec![
        (0.0, [0.15, 0.95, 1.0, 0.95]),
        (0.5, [0.45, 0.55, 1.0, 0.95]),
        (1.0, [1.0, 0.22, 0.78, 0.95]),
    ];
    let r_uid = push_sys(&mut st, rain);

    let mut splash = ParticleSystemNode::default();
    splash.name = "地面水花".to_string();
    splash.role = sub_role(r_uid, AuxEmitMode::AtBounce, 0.1, 0.9, 0.4);
    splash.particles_per_sec = 6.0;
    splash.life_sec = 0.45;
    splash.size = 6.0;
    splash.velocity = 110.0;
    splash.gravity = 320.0;
    splash.particle_type = ParticleType::SoftGlowSphere as i32;
    push_sys(&mut st, splash);
    st
}

fn quantum_warp() -> ParticularStudioState {
    let mut st = base_state("量子跃迁光束");
    st.motion_blur_enable = true;
    st.shutter_angle = 260.0;

    let mut warp = ParticleSystemNode::default();
    warp.name = "跃迁流光".to_string();
    warp.emitter_type = EmitterType::Ring as i32;
    warp.emitter_pos = [0.0, 0.0, 620.0];
    warp.emitter_size_x = 420.0;
    warp.emitter_size_y = 420.0;
    warp.emitter_size_z = 80.0;
    warp.particles_per_sec = 110.0;
    warp.pre_run_sec = 2.0;
    warp.seed = 1201;
    warp.direction_mode = DirectionMode::Outwards as i32;
    warp.velocity = 540.0;
    warp.wind_z = -720.0;
    warp.life_sec = 1.65;
    warp.size = 9.0;
    warp.particle_type = ParticleType::MotionStreak as i32;
    warp.color_ramp = vec![
        (0.0, [0.22, 0.55, 1.0, 0.0]),
        (0.25, [0.42, 0.88, 1.0, 1.0]),
        (1.0, [1.0, 0.98, 1.0, 0.9]),
    ];
    push_sys(&mut st, warp);
    st
}

// ---------------------------------------------------------------------------
// Folder 3: 烟雾与云团
// ---------------------------------------------------------------------------

fn cinematic_smoke() -> ParticularStudioState {
    let mut st = base_state("电影体积烟雾");
    st.shading_enable = true;
    st.light_angle = -38.0;
    st.light_elevation = 35.0;
    st.ambient = 0.32;
    st.diffuse = 0.92;

    let mut smoke = ParticleSystemNode::default();
    smoke.name = "主烟雾团".to_string();
    smoke.emitter_type = EmitterType::Box as i32;
    smoke.emitter_pos = [0.0, 140.0, 0.0];
    smoke.emitter_size_x = 540.0;
    smoke.emitter_size_y = 120.0;
    smoke.emitter_size_z = 240.0;
    smoke.particles_per_sec = 32.0;
    smoke.pre_run_sec = 3.5;
    smoke.seed = 1301;
    smoke.direction_mode = DirectionMode::Directional as i32;
    smoke.direction_x = -90.0;
    smoke.spread_angle = 32.0;
    smoke.velocity = 78.0;
    smoke.gravity = -42.0;
    smoke.wind_x = 24.0;
    smoke.turbulence_affect = 85.0;
    smoke.turbulence_freq = 0.9;
    smoke.life_sec = 4.2;
    smoke.size = 135.0;
    smoke.size_random = 0.35;
    smoke.sphere_feather = 0.9;
    smoke.opacity = 0.36;
    smoke.particle_type = ParticleType::Cloudlet as i32;
    smoke.blend_mode = BlendMode::Normal as i32;
    smoke.color_ramp = vec![
        (0.0, [0.72, 0.76, 0.84, 0.0]),
        (0.25, [0.62, 0.68, 0.78, 0.85]),
        (1.0, [0.35, 0.40, 0.50, 0.0]),
    ];
    push_sys(&mut st, smoke);
    st
}

fn morning_mist() -> ParticularStudioState {
    let mut st = base_state("柔和晨雾光尘");
    let mut mist = ParticleSystemNode::default();
    mist.name = "晨雾云层".to_string();
    mist.emitter_type = EmitterType::Box as i32;
    mist.emitter_size_x = 1400.0;
    mist.emitter_size_y = 320.0;
    mist.emitter_size_z = 500.0;
    mist.particles_per_sec = 18.0;
    mist.pre_run_sec = 4.0;
    mist.seed = 1401;
    mist.velocity = 22.0;
    mist.wind_x = 28.0;
    mist.life_sec = 5.5;
    mist.size = 175.0;
    mist.opacity = 0.22;
    mist.particle_type = ParticleType::Cloudlet as i32;
    mist.blend_mode = BlendMode::Screen as i32;
    mist.color_ramp = vec![
        (0.0, [0.95, 0.92, 0.86, 0.0]),
        (0.4, [0.98, 0.90, 0.78, 0.7]),
        (1.0, [0.78, 0.82, 0.92, 0.0]),
    ];
    push_sys(&mut st, mist);

    let mut dust = ParticleSystemNode::default();
    dust.name = "金光浮尘".to_string();
    dust.emitter_type = EmitterType::Box as i32;
    dust.emitter_size_x = 1400.0;
    dust.emitter_size_y = 640.0;
    dust.emitter_size_z = 500.0;
    dust.particles_per_sec = 32.0;
    dust.pre_run_sec = 3.0;
    dust.seed = 1402;
    dust.velocity = 16.0;
    dust.turbulence_affect = 30.0;
    dust.life_sec = 5.0;
    dust.size = 8.0;
    dust.opacity = 0.58;
    dust.particle_type = ParticleType::SoftGlowSphere as i32;
    dust.color_ramp = vec![
        (0.0, [1.0, 0.95, 0.78, 0.0]),
        (0.5, [1.0, 0.88, 0.62, 0.9]),
        (1.0, [1.0, 0.80, 0.52, 0.0]),
    ];
    push_sys(&mut st, dust);
    st
}

fn magic_color_smoke() -> ParticularStudioState {
    let mut st = base_state("魔法彩烟");
    let mut csmoke = ParticleSystemNode::default();
    csmoke.name = "幻彩烟流".to_string();
    csmoke.emitter_type = EmitterType::Ring as i32;
    csmoke.emitter_size_x = 220.0;
    csmoke.emitter_size_y = 120.0;
    csmoke.emitter_size_z = 120.0;
    csmoke.particles_per_sec = 42.0;
    csmoke.pre_run_sec = 3.0;
    csmoke.seed = 1501;
    csmoke.velocity = 65.0;
    csmoke.turbulence_affect = 125.0;
    csmoke.turbulence_freq = 1.4;
    csmoke.life_sec = 3.2;
    csmoke.size = 88.0;
    csmoke.opacity = 0.42;
    csmoke.particle_type = ParticleType::Cloudlet as i32;
    csmoke.color_ramp = vec![
        (0.0, [0.22, 0.92, 1.0, 0.9]),
        (0.4, [0.68, 0.32, 1.0, 0.85]),
        (0.8, [1.0, 0.25, 0.62, 0.7]),
        (1.0, [0.15, 0.08, 0.35, 0.0]),
    ];
    push_sys(&mut st, csmoke);
    st
}

// ---------------------------------------------------------------------------
// Folder 4: 几何与抽象
// ---------------------------------------------------------------------------

fn grid_matrix_3d() -> ParticularStudioState {
    let mut st = base_state("3D 网格矩阵");
    st.camera_orbit_x = -24.0;
    st.camera_orbit_y = 32.0;
    st.shading_enable = true;

    let mut grid = ParticleSystemNode::default();
    grid.name = "立方点阵".to_string();
    grid.emitter_type = EmitterType::Grid as i32;
    grid.emitter_size_x = 680.0;
    grid.emitter_size_y = 420.0;
    grid.emitter_size_z = 420.0;
    grid.particles_per_sec = 120.0;
    grid.pre_run_sec = 2.0;
    grid.seed = 1601;
    grid.velocity = 0.0;
    grid.life_sec = 3.0;
    grid.size = 16.0;
    grid.size_random = 0.1;
    grid.particle_type = ParticleType::Polygon as i32;
    grid.blend_mode = BlendMode::Add as i32;
    grid.color_ramp = vec![
        (0.0, [0.25, 0.85, 1.0, 0.85]),
        (0.5, [0.55, 0.68, 1.0, 0.95]),
        (1.0, [0.85, 0.35, 1.0, 0.65]),
    ];
    push_sys(&mut st, grid);
    st
}

fn sonic_ring_pulse() -> ParticularStudioState {
    let mut st = base_state("音浪圆环脉冲");
    let mut pulse = ParticleSystemNode::default();
    pulse.name = "脉冲星环".to_string();
    pulse.emitter_type = EmitterType::Ring as i32;
    pulse.emitter_size_x = 260.0;
    pulse.emitter_size_y = 260.0;
    pulse.emitter_size_z = 12.0;
    pulse.particles_per_sec = 110.0;
    pulse.pre_run_sec = 2.0;
    pulse.seed = 1701;
    pulse.direction_mode = DirectionMode::Outwards as i32;
    pulse.velocity = 145.0;
    pulse.life_sec = 1.65;
    pulse.size = 12.0;
    pulse.particle_type = ParticleType::HardCircle as i32;
    pulse.color_ramp = vec![
        (0.0, [0.95, 1.0, 0.95, 1.0]),
        (0.45, [0.22, 0.95, 0.82, 0.95]),
        (1.0, [0.25, 0.42, 1.0, 0.0]),
    ];
    push_sys(&mut st, pulse);
    st
}

fn bouncing_balls() -> ParticularStudioState {
    let mut st = base_state("弹跳彩球");
    st.shading_enable = true;
    st.specular = 0.85;

    let mut balls = ParticleSystemNode::default();
    balls.name = "弹性彩球".to_string();
    balls.emitter_type = EmitterType::Box as i32;
    balls.emitter_pos = [0.0, -180.0, 0.0];
    balls.emitter_size_x = 560.0;
    balls.emitter_size_y = 60.0;
    balls.emitter_size_z = 220.0;
    balls.particles_per_sec = 18.0;
    balls.pre_run_sec = 2.6;
    balls.seed = 1801;
    balls.velocity = 110.0;
    balls.spread_angle = 65.0;
    balls.life_sec = 4.2;
    balls.size = 28.0;
    balls.size_random = 0.35;
    balls.sphere_feather = 0.12;
    balls.physics_model = PhysicsModel::Bounce as i32;
    balls.gravity = 480.0;
    balls.floor_y = 220.0;
    balls.bounce_restitution = 0.78;
    balls.particle_type = ParticleType::HardCircle as i32;
    balls.blend_mode = BlendMode::Normal as i32;
    balls.color_mode = ColorMode::RandomFromGradient as i32;
    balls.color_ramp = vec![
        (0.0, [1.0, 0.38, 0.45, 1.0]),
        (0.33, [1.0, 0.82, 0.28, 1.0]),
        (0.66, [0.28, 0.88, 0.65, 1.0]),
        (1.0, [0.38, 0.65, 1.0, 1.0]),
    ];
    let b_uid = push_sys(&mut st, balls);

    let mut pops = ParticleSystemNode::default();
    pops.name = "触地光圈".to_string();
    pops.role = sub_role(b_uid, AuxEmitMode::AtBounce, 0.0, 0.9, 0.5);
    pops.particles_per_sec = 8.0;
    pops.life_sec = 0.5;
    pops.size = 8.0;
    pops.velocity = 95.0;
    pops.particle_type = ParticleType::SoftGlowSphere as i32;
    push_sys(&mut st, pops);
    st
}

// ---------------------------------------------------------------------------
// Folder 5: 极简氛围
// ---------------------------------------------------------------------------

fn air_dust() -> ParticularStudioState {
    let mut st = base_state("电影空气尘埃");
    st.dof_enable = true;
    st.dof_aperture = 14.0;

    let mut dust = ParticleSystemNode::default();
    dust.name = "微尘悬浮".to_string();
    dust.emitter_type = EmitterType::Box as i32;
    dust.emitter_size_x = 1600.0;
    dust.emitter_size_y = 900.0;
    dust.emitter_size_z = 800.0;
    dust.particles_per_sec = 52.0;
    dust.pre_run_sec = 4.0;
    dust.seed = 1901;
    dust.velocity = 18.0;
    dust.turbulence_affect = 28.0;
    dust.turbulence_freq = 0.6;
    dust.life_sec = 7.0;
    dust.size = 7.5;
    dust.size_random = 0.6;
    dust.opacity = 0.52;
    dust.particle_type = ParticleType::SoftGlowSphere as i32;
    dust.blend_mode = BlendMode::Screen as i32;
    dust.color_ramp = vec![
        (0.0, [0.95, 0.96, 1.0, 0.0]),
        (0.35, [0.98, 0.95, 0.88, 0.8]),
        (1.0, [0.88, 0.92, 1.0, 0.0]),
    ];
    push_sys(&mut st, dust);
    st
}

fn soft_bokeh() -> ParticularStudioState {
    let mut st = base_state("柔和散景光斑");
    st.dof_enable = true;
    st.dof_aperture = 26.0;

    let mut bokeh = ParticleSystemNode::default();
    bokeh.name = "散景光斑".to_string();
    bokeh.emitter_type = EmitterType::Box as i32;
    bokeh.emitter_size_x = 1450.0;
    bokeh.emitter_size_y = 820.0;
    bokeh.emitter_size_z = 750.0;
    bokeh.particles_per_sec = 14.0;
    bokeh.pre_run_sec = 4.0;
    bokeh.seed = 2001;
    bokeh.velocity = 20.0;
    bokeh.turbulence_affect = 20.0;
    bokeh.life_sec = 6.5;
    bokeh.size = 78.0;
    bokeh.size_random = 0.55;
    bokeh.sphere_feather = 0.38;
    bokeh.opacity = 0.28;
    bokeh.particle_type = ParticleType::HardCircle as i32;
    bokeh.blend_mode = BlendMode::Screen as i32;
    bokeh.color_mode = ColorMode::RandomFromGradient as i32;
    bokeh.color_ramp = vec![
        (0.0, [1.0, 0.88, 0.65, 0.8]),
        (0.5, [0.55, 0.82, 1.0, 0.75]),
        (1.0, [1.0, 0.68, 0.88, 0.7]),
    ];
    push_sys(&mut st, bokeh);
    st
}
