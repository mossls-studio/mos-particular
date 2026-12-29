// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! Multi-System & Sub-Particle System data model for `mos_particular` v4.0.0 Studio.
//!
//! Serialized cleanly into `texts[0]` (`particular_studio_ui`) as JSON so saved projects
//! retain full multi-system hierarchies, per-system curves/color ramps, and shared
//! 3D camera/world/shading settings without disturbing any of the 92 legacy flat slots.

use crate::curve_ui;
use crate::engine::{
    self, AuxEmitMode, BlendMode, ColorMode, DirectionMode, EmitterType, OpacityOverLife, Params,
    ParticleType, PhysicsModel, SizeOverLife,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const FOLDER_COUNT: usize = 6;
pub const MAX_SLOTS: usize = 10;

mod aux_emit_mode_serde {
    use super::*;

    pub fn serialize<S: Serializer>(v: &AuxEmitMode, s: S) -> Result<S::Ok, S::Error> {
        let idx = match v {
            AuxEmitMode::Off => 0i32,
            AuxEmitMode::Continuously => 1,
            AuxEmitMode::AtBounce => 2,
            AuxEmitMode::AtDeath => 3,
        };
        s.serialize_i32(idx)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<AuxEmitMode, D::Error> {
        let idx = i32::deserialize(d)?;
        Ok(AuxEmitMode::from_index(idx))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum SystemRole {
    Primary,
    SubSystem {
        parent_uid: u32,
        #[serde(with = "aux_emit_mode_serde")]
        trigger: AuxEmitMode,
        #[serde(default = "default_one_f32")]
        inherit_velocity: f32,
        #[serde(default = "default_one_f32")]
        inherit_color: f32,
        #[serde(default = "default_half_f32")]
        inherit_size: f32,
    },
}

fn default_one_f32() -> f32 {
    1.0
}

fn default_half_f32() -> f32 {
    0.5
}

fn default_true() -> bool {
    true
}

fn default_one_f64() -> f64 {
    1.0
}

fn default_size_curve() -> Vec<[f32; 2]> {
    vec![[0.0, 0.25], [0.2, 1.0], [0.7, 0.8], [1.0, 0.0]]
}

fn default_opacity_curve() -> Vec<[f32; 2]> {
    vec![[0.0, 0.0], [0.12, 1.0], [0.7, 0.85], [1.0, 0.0]]
}

fn default_color_ramp() -> Vec<(f32, [f32; 4])> {
    vec![
        (0.0, [1.0, 0.96, 0.85, 1.0]),
        (0.45, [0.45, 0.78, 1.0, 1.0]),
        (1.0, [0.18, 0.35, 0.95, 1.0]),
    ]
}

fn default_open_folders() -> [bool; FOLDER_COUNT] {
    [true, false, false, false, false, false]
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ParticleSystemNode {
    pub uid: u32,
    #[serde(default)]
    pub slot: u8,
    pub name: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub solo: bool,
    pub role: SystemRole,

    // Emitter
    pub emitter_type: i32,
    pub emitter_pos: [f64; 3],
    pub emitter_size_x: f64,
    pub emitter_size_y: f64,
    pub emitter_size_z: f64,
    pub particles_per_sec: f64,
    pub pre_run_sec: f64,
    pub seed: u64,

    // Emitter / Direction & Velocity
    pub direction_mode: i32,
    pub velocity: f64,
    pub velocity_random: f64, // 0..1
    pub direction_x: f64,
    pub direction_y: f64,
    pub spread_angle: f64,
    pub emitter_rot_x: f64,
    pub emitter_rot_y: f64,
    pub emitter_rot_z: f64,

    // Particle
    pub life_sec: f64,
    pub life_random: f64, // 0..1
    pub particle_type: i32,
    pub sphere_feather: f64, // 0..1
    pub size: f64,
    pub size_random: f64, // 0..1
    pub opacity: f64,     // 0..1
    pub opacity_random: f64, // 0..1
    pub color_mode: i32,
    pub rotation: f64,
    pub rotation_random: f64, // 0..1
    pub rotation_speed: f64,
    pub orient_to_motion: bool,

    // Curves & color ramp
    pub size_curve_pts: Vec<[f32; 2]>,
    pub opacity_curve_pts: Vec<[f32; 2]>,
    pub color_ramp: Vec<(f32, [f32; 4])>,

    // Physics
    pub physics_model: i32,
    pub gravity: f64,
    pub physics_time_factor: f64,
    pub air_resistance: f64,
    pub wind_x: f64,
    pub wind_y: f64,
    pub wind_z: f64,
    pub spin_amplitude: f64,
    pub spin_freq: f64,
    pub turbulence_affect: f64,
    pub turbulence_affect_size: f64, // 0..1
    pub turbulence_freq: f64,
    pub turbulence_speed: f64,
    pub turbulence_octaves: u32,
    pub turbulence_fade_in: f64,
    pub floor_y: f64,
    pub bounce_restitution: f64,
    pub bounce_random: f64, // 0..1
    pub bounce_slide: f64,  // 0..1

    // Blending
    pub blend_mode: i32,
}

impl Default for ParticleSystemNode {
    fn default() -> Self {
        let d = Params::default();
        Self {
            uid: 1,
            slot: 0,
            name: "主系统 1".to_string(),
            enabled: true,
            solo: false,
            role: SystemRole::Primary,

            emitter_type: d.emitter_type as i32,
            emitter_pos: [0.0, 0.0, 0.0],
            emitter_size_x: d.emitter_size_x,
            emitter_size_y: d.emitter_size_y,
            emitter_size_z: d.emitter_size_z,
            particles_per_sec: d.particles_per_sec,
            pre_run_sec: d.pre_run_sec.max(1.2),
            seed: d.seed,

            direction_mode: d.direction_mode as i32,
            velocity: d.velocity,
            velocity_random: d.velocity_random,
            direction_x: d.direction_x,
            direction_y: d.direction_y,
            spread_angle: d.spread_angle,
            emitter_rot_x: d.emitter_rot_x,
            emitter_rot_y: d.emitter_rot_y,
            emitter_rot_z: d.emitter_rot_z,

            life_sec: d.life_sec,
            life_random: d.life_random,
            particle_type: d.particle_type as i32,
            sphere_feather: d.sphere_feather,
            size: d.size,
            size_random: d.size_random,
            opacity: d.opacity,
            opacity_random: d.opacity_random,
            color_mode: d.color_mode as i32,
            rotation: d.rotation,
            rotation_random: d.rotation_random,
            rotation_speed: d.rotation_speed,
            orient_to_motion: d.orient_to_motion,

            size_curve_pts: default_size_curve(),
            opacity_curve_pts: default_opacity_curve(),
            color_ramp: default_color_ramp(),

            physics_model: d.physics_model as i32,
            gravity: d.gravity,
            physics_time_factor: d.physics_time_factor,
            air_resistance: d.air_resistance,
            wind_x: d.wind_x,
            wind_y: d.wind_y,
            wind_z: d.wind_z,
            spin_amplitude: d.spin_amplitude,
            spin_freq: d.spin_freq,
            turbulence_affect: d.turbulence_affect,
            turbulence_affect_size: d.turbulence_affect_size,
            turbulence_freq: d.turbulence_freq,
            turbulence_speed: d.turbulence_speed,
            turbulence_octaves: d.turbulence_octaves,
            turbulence_fade_in: d.turbulence_fade_in,
            floor_y: d.floor_y,
            bounce_restitution: d.bounce_restitution,
            bounce_random: d.bounce_random,
            bounce_slide: d.bounce_slide,

            blend_mode: d.blend_mode as i32,
        }
    }
}

impl ParticleSystemNode {
    pub fn is_subsystem(&self) -> bool {
        matches!(self.role, SystemRole::SubSystem { .. })
    }

    pub fn parent_uid(&self) -> Option<u32> {
        match self.role {
            SystemRole::Primary => None,
            SystemRole::SubSystem { parent_uid, .. } => Some(parent_uid),
        }
    }

    pub fn trigger_label(&self) -> &'static str {
        match self.role {
            SystemRole::Primary => "",
            SystemRole::SubSystem { trigger, .. } => match trigger {
                AuxEmitMode::Off => "关闭",
                AuxEmitMode::Continuously => "持续",
                AuxEmitMode::AtBounce => "反弹",
                AuxEmitMode::AtDeath => "消亡",
            },
        }
    }

    pub fn bake_size_lut(&self) -> Option<[f32; 65]> {
        if self.size_curve_pts.len() < 2 {
            return None;
        }
        let mut lut = [0.0f32; 65];
        for (i, slot) in lut.iter_mut().enumerate() {
            let x = i as f32 / 64.0;
            *slot = curve_ui::eval_curve_pts(&self.size_curve_pts, x).clamp(0.0, 2.0);
        }
        Some(lut)
    }

    pub fn bake_opacity_lut(&self) -> Option<[f32; 65]> {
        if self.opacity_curve_pts.len() < 2 {
            return None;
        }
        let mut lut = [0.0f32; 65];
        for (i, slot) in lut.iter_mut().enumerate() {
            let x = i as f32 / 64.0;
            *slot = curve_ui::eval_curve_pts(&self.opacity_curve_pts, x).clamp(0.0, 1.0);
        }
        Some(lut)
    }

    pub fn bake_color_ramp(&self) -> Option<([(f32, [f32; 4]); 12], usize)> {
        if self.color_ramp.is_empty() {
            return None;
        }
        let mut sorted = self.color_ramp.clone();
        sorted.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut arr = [(0.0f32, [1.0f32; 4]); 12];
        let count = sorted.len().min(12);
        for i in 0..count {
            arr[i] = (sorted[i].0.clamp(0.0, 1.0), sorted[i].1);
        }
        Some((arr, count))
    }

    pub fn to_params(&self, shared: &ParticularStudioState) -> Params {
        let mut p = shared.shared_params();
        p.emitter_type = EmitterType::from_index(self.emitter_type);
        p.emitter_pos = self.emitter_pos;
        p.emitter_size_x = self.emitter_size_x;
        p.emitter_size_y = self.emitter_size_y;
        p.emitter_size_z = self.emitter_size_z;
        p.particles_per_sec = self.particles_per_sec.clamp(0.0, 4000.0);
        p.pre_run_sec = self.pre_run_sec.clamp(0.0, 10.0);
        p.seed = self.seed;

        p.direction_mode = DirectionMode::from_index(self.direction_mode);
        p.velocity = self.velocity;
        p.velocity_random = self.velocity_random.clamp(0.0, 1.0);
        p.direction_x = self.direction_x;
        p.direction_y = self.direction_y;
        p.spread_angle = self.spread_angle.clamp(0.0, 180.0);
        p.emitter_rot_x = self.emitter_rot_x;
        p.emitter_rot_y = self.emitter_rot_y;
        p.emitter_rot_z = self.emitter_rot_z;

        p.life_sec = self.life_sec.clamp(0.05, 20.0);
        p.life_random = self.life_random.clamp(0.0, 1.0);
        p.particle_type = ParticleType::from_index(self.particle_type);
        p.sphere_feather = self.sphere_feather.clamp(0.0, 1.0);
        p.size = self.size.clamp(0.5, 400.0);
        p.size_random = self.size_random.clamp(0.0, 1.0);
        p.size_over_life = SizeOverLife::FadeInOut;
        p.size_curve_lut = self.bake_size_lut();
        p.opacity = self.opacity.clamp(0.0, 1.0);
        p.opacity_random = self.opacity_random.clamp(0.0, 1.0);
        p.opacity_over_life = OpacityOverLife::FadeInOut;
        p.opacity_curve_lut = self.bake_opacity_lut();
        p.color_mode = ColorMode::from_index(self.color_mode);
        let baked_ramp = self.bake_color_ramp();
        if let Some((arr, cnt)) = baked_ramp {
            if cnt > 0 {
                p.color_start = arr[0].1;
                p.color_mid = arr[cnt / 2].1;
                p.color_end = arr[cnt - 1].1;
            }
        }
        p.color_ramp = baked_ramp;

        p.rotation = self.rotation;
        p.rotation_random = self.rotation_random.clamp(0.0, 1.0);
        p.rotation_speed = self.rotation_speed;
        p.orient_to_motion = self.orient_to_motion;

        p.physics_model = PhysicsModel::from_index(self.physics_model);
        p.gravity = self.gravity;
        p.physics_time_factor = self.physics_time_factor.clamp(0.0, 4.0);
        p.air_resistance = self.air_resistance.max(0.0);
        p.wind_x = self.wind_x;
        p.wind_y = self.wind_y;
        p.wind_z = self.wind_z;
        p.spin_amplitude = self.spin_amplitude.max(0.0);
        p.spin_freq = self.spin_freq.max(0.0);
        p.turbulence_affect = self.turbulence_affect.max(0.0);
        p.turbulence_affect_size = self.turbulence_affect_size.clamp(0.0, 1.0);
        p.turbulence_freq = self.turbulence_freq.max(0.0001);
        p.turbulence_speed = self.turbulence_speed.max(0.0);
        p.turbulence_octaves = self.turbulence_octaves.clamp(1, 3);
        p.turbulence_fade_in = self.turbulence_fade_in.max(0.0);
        p.floor_y = self.floor_y;
        p.bounce_restitution = self.bounce_restitution.clamp(0.0, 1.5);
        p.bounce_random = self.bounce_random.clamp(0.0, 1.0);
        p.bounce_slide = self.bounce_slide.clamp(0.0, 1.0);

        // Disable legacy single-system aux inside multi-system nodes
        p.aux_emit = AuxEmitMode::Off;
        p.blend_mode = BlendMode::from_index(self.blend_mode);
        p
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct ParticularStudioState {
    pub use_studio_systems: bool,
    pub systems: Vec<ParticleSystemNode>,
    pub selected: Option<usize>,
    #[serde(default)]
    pub active_slot: u8,
    pub next_uid: u32,
    pub preset_name: String,

    // Shared shading
    pub shading_enable: bool,
    pub light_angle: f64,
    pub light_elevation: f64,
    pub ambient: f64,
    pub diffuse: f64,
    pub specular: f64,

    // Shared world transform
    pub world_offset_x: f64,
    pub world_offset_y: f64,
    pub world_offset_z: f64,
    pub world_rot_x: f64,
    pub world_rot_y: f64,
    pub world_rot_z: f64,

    // Shared visibility fade
    pub near_vanish: f64,
    pub near_start_fade: f64,
    pub far_start_fade: f64,
    pub far_vanish: f64,

    // Shared camera & DOF
    pub camera_fov: f64,
    pub camera_orbit_x: f64,
    pub camera_orbit_y: f64,
    pub camera_distance: f64,
    pub dof_enable: bool,
    pub dof_focus_z: f64,
    pub dof_aperture: f64,

    // Shared motion blur & output
    pub motion_blur_enable: bool,
    pub shutter_angle: f64,
    pub motion_blur_samples: u32,
    pub render_on_transparent: bool,
    #[serde(default = "default_one_f64")]
    pub mix: f64,

    #[serde(default = "default_open_folders")]
    pub open_folders: [bool; FOLDER_COUNT],
}

impl Default for ParticularStudioState {
    fn default() -> Self {
        let d = Params::default();
        Self {
            use_studio_systems: false,
            systems: vec![ParticleSystemNode::default()],
            selected: Some(0),
            active_slot: 0,
            next_uid: 2,
            preset_name: "默认粒子".to_string(),

            shading_enable: d.shading_enable,
            light_angle: d.light_angle,
            light_elevation: d.light_elevation,
            ambient: d.ambient,
            diffuse: d.diffuse,
            specular: d.specular,

            world_offset_x: d.world_offset_x,
            world_offset_y: d.world_offset_y,
            world_offset_z: d.world_offset_z,
            world_rot_x: d.world_rot_x,
            world_rot_y: d.world_rot_y,
            world_rot_z: d.world_rot_z,

            near_vanish: d.near_vanish,
            near_start_fade: d.near_start_fade,
            far_start_fade: d.far_start_fade,
            far_vanish: d.far_vanish,

            camera_fov: d.camera_fov,
            camera_orbit_x: d.camera_orbit_x,
            camera_orbit_y: d.camera_orbit_y,
            camera_distance: d.camera_distance,
            dof_enable: d.dof_enable,
            dof_focus_z: d.dof_focus_z,
            dof_aperture: d.dof_aperture,

            motion_blur_enable: d.motion_blur_enable,
            shutter_angle: d.shutter_angle,
            motion_blur_samples: d.motion_blur_samples,
            render_on_transparent: d.render_on_transparent,
            mix: d.mix,

            open_folders: default_open_folders(),
        }
    }
}

impl ParticularStudioState {
    pub fn shared_params(&self) -> Params {
        let mut p = Params::default();
        p.shading_enable = self.shading_enable;
        p.light_angle = self.light_angle;
        p.light_elevation = self.light_elevation;
        p.ambient = self.ambient.clamp(0.0, 1.0);
        p.diffuse = self.diffuse.clamp(0.0, 2.0);
        p.specular = self.specular.clamp(0.0, 2.0);

        p.world_offset_x = self.world_offset_x;
        p.world_offset_y = self.world_offset_y;
        p.world_offset_z = self.world_offset_z;
        p.world_rot_x = self.world_rot_x;
        p.world_rot_y = self.world_rot_y;
        p.world_rot_z = self.world_rot_z;

        p.near_vanish = self.near_vanish.max(0.0);
        p.near_start_fade = self.near_start_fade.max(0.0);
        p.far_start_fade = self.far_start_fade.max(0.0);
        p.far_vanish = self.far_vanish.max(0.0);

        p.camera_fov = self.camera_fov.clamp(5.0, 150.0);
        p.camera_orbit_x = self.camera_orbit_x;
        p.camera_orbit_y = self.camera_orbit_y;
        p.camera_distance = self.camera_distance.max(50.0);
        p.dof_enable = self.dof_enable;
        p.dof_focus_z = self.dof_focus_z;
        p.dof_aperture = self.dof_aperture.max(0.0);

        p.motion_blur_enable = self.motion_blur_enable;
        p.shutter_angle = self.shutter_angle.clamp(0.0, 720.0);
        p.motion_blur_samples = self.motion_blur_samples.clamp(2, 16);
        p.render_on_transparent = self.render_on_transparent;
        p.mix = self.mix.clamp(0.0, 1.0);
        p
    }

    pub fn from_legacy_params(p: &Params) -> Self {
        let mut st = Self::default();
        st.use_studio_systems = false;
        st.shading_enable = p.shading_enable;
        st.light_angle = p.light_angle;
        st.light_elevation = p.light_elevation;
        st.ambient = p.ambient;
        st.diffuse = p.diffuse;
        st.specular = p.specular;
        st.world_offset_x = p.world_offset_x;
        st.world_offset_y = p.world_offset_y;
        st.world_offset_z = p.world_offset_z;
        st.world_rot_x = p.world_rot_x;
        st.world_rot_y = p.world_rot_y;
        st.world_rot_z = p.world_rot_z;
        st.near_vanish = p.near_vanish;
        st.near_start_fade = p.near_start_fade;
        st.far_start_fade = p.far_start_fade;
        st.far_vanish = p.far_vanish;
        st.camera_fov = p.camera_fov;
        st.camera_orbit_x = p.camera_orbit_x;
        st.camera_orbit_y = p.camera_orbit_y;
        st.camera_distance = p.camera_distance;
        st.dof_enable = p.dof_enable;
        st.dof_focus_z = p.dof_focus_z;
        st.dof_aperture = p.dof_aperture;
        st.motion_blur_enable = p.motion_blur_enable;
        st.shutter_angle = p.shutter_angle;
        st.motion_blur_samples = p.motion_blur_samples;
        st.render_on_transparent = p.render_on_transparent;
        st.mix = p.mix;

        let mut node = ParticleSystemNode::default();
        node.emitter_type = p.emitter_type as i32;
        node.emitter_pos = p.emitter_pos;
        node.emitter_size_x = p.emitter_size_x;
        node.emitter_size_y = p.emitter_size_y;
        node.emitter_size_z = p.emitter_size_z;
        node.particles_per_sec = p.particles_per_sec;
        node.pre_run_sec = p.pre_run_sec;
        node.seed = p.seed;
        node.direction_mode = p.direction_mode as i32;
        node.velocity = p.velocity;
        node.velocity_random = p.velocity_random;
        node.direction_x = p.direction_x;
        node.direction_y = p.direction_y;
        node.spread_angle = p.spread_angle;
        node.emitter_rot_x = p.emitter_rot_x;
        node.emitter_rot_y = p.emitter_rot_y;
        node.emitter_rot_z = p.emitter_rot_z;
        node.life_sec = p.life_sec;
        node.life_random = p.life_random;
        node.particle_type = p.particle_type as i32;
        node.sphere_feather = p.sphere_feather;
        node.size = p.size;
        node.size_random = p.size_random;
        node.opacity = p.opacity;
        node.opacity_random = p.opacity_random;
        node.color_mode = p.color_mode as i32;
        node.rotation = p.rotation;
        node.rotation_random = p.rotation_random;
        node.rotation_speed = p.rotation_speed;
        node.orient_to_motion = p.orient_to_motion;
        node.physics_model = p.physics_model as i32;
        node.gravity = p.gravity;
        node.physics_time_factor = p.physics_time_factor;
        node.air_resistance = p.air_resistance;
        node.wind_x = p.wind_x;
        node.wind_y = p.wind_y;
        node.wind_z = p.wind_z;
        node.spin_amplitude = p.spin_amplitude;
        node.spin_freq = p.spin_freq;
        node.turbulence_affect = p.turbulence_affect;
        node.turbulence_affect_size = p.turbulence_affect_size;
        node.turbulence_freq = p.turbulence_freq;
        node.turbulence_speed = p.turbulence_speed;
        node.turbulence_octaves = p.turbulence_octaves;
        node.turbulence_fade_in = p.turbulence_fade_in;
        node.floor_y = p.floor_y;
        node.bounce_restitution = p.bounce_restitution;
        node.bounce_random = p.bounce_random;
        node.bounce_slide = p.bounce_slide;
        node.blend_mode = p.blend_mode as i32;
        if let Some((arr, cnt)) = p.color_ramp {
            node.color_ramp = arr[..cnt].to_vec();
        }
        st.systems = vec![node];
        st.selected = Some(0);
        st.next_uid = 2;
        st
    }

    pub fn normalize_slots(&mut self) {
        self.active_slot = self.active_slot.min((MAX_SLOTS - 1) as u8);
        if self.systems.len() > MAX_SLOTS {
            self.systems.truncate(MAX_SLOTS);
        }
        let mut used = [false; MAX_SLOTS];
        let mut need_assign = Vec::new();
        for (i, s) in self.systems.iter_mut().enumerate() {
            let sl = s.slot as usize;
            if sl < MAX_SLOTS && !used[sl] {
                used[sl] = true;
            } else {
                need_assign.push(i);
            }
        }
        for idx in need_assign {
            if let Some(free) = used.iter().position(|&u| !u) {
                self.systems[idx].slot = free as u8;
                used[free] = true;
            }
        }
        if self.selected.is_some_and(|i| i >= self.systems.len()) {
            self.selected = if self.systems.is_empty() { None } else { Some(0) };
        }
    }

    pub fn system_in_slot(&self, slot: u8) -> Option<(usize, &ParticleSystemNode)> {
        if slot as usize >= MAX_SLOTS {
            return None;
        }
        self.systems.iter().enumerate().find(|(_, s)| s.slot == slot)
    }

    pub fn first_free_slot(&self) -> Option<u8> {
        let mut used = [false; MAX_SLOTS];
        for s in &self.systems {
            if (s.slot as usize) < MAX_SLOTS {
                used[s.slot as usize] = true;
            }
        }
        used.iter().position(|&u| !u).map(|i| i as u8)
    }

    pub fn ensure_slot_draft(&mut self, slot: u8) -> usize {
        self.normalize_slots();
        let target = slot.min((MAX_SLOTS - 1) as u8);
        self.active_slot = target;
        if let Some((idx, _)) = self.system_in_slot(target) {
            self.selected = Some(idx);
            return idx;
        }
        let uid = self.next_uid.max(1);
        self.next_uid = uid.saturating_add(1);
        let mut node = ParticleSystemNode::default();
        node.uid = uid;
        node.slot = target;
        node.name = format!("粒子系统 {}", target + 1);
        node.seed = 100 + uid as u64 * 37;
        node.role = SystemRole::Primary;
        let insert_at = self
            .systems
            .iter()
            .position(|s| s.slot > target)
            .unwrap_or(self.systems.len());
        self.systems.insert(insert_at, node);
        self.selected = Some(insert_at);
        self.use_studio_systems = true;
        insert_at
    }

    pub fn apply_preset_to_slot(&mut self, mut preset: ParticularStudioState, target_slot: u8) {
        self.normalize_slots();
        let slot = target_slot.min((MAX_SLOTS - 1) as u8);
        if self.systems.len() <= 1 {
            self.shading_enable = preset.shading_enable;
            self.light_angle = preset.light_angle;
            self.light_elevation = preset.light_elevation;
            self.ambient = preset.ambient;
            self.diffuse = preset.diffuse;
            self.specular = preset.specular;
            self.world_offset_x = preset.world_offset_x;
            self.world_offset_y = preset.world_offset_y;
            self.world_offset_z = preset.world_offset_z;
            self.world_rot_x = preset.world_rot_x;
            self.world_rot_y = preset.world_rot_y;
            self.world_rot_z = preset.world_rot_z;
            self.camera_fov = preset.camera_fov;
            self.camera_orbit_x = preset.camera_orbit_x;
            self.camera_orbit_y = preset.camera_orbit_y;
            self.camera_distance = preset.camera_distance;
            self.dof_enable = preset.dof_enable;
            self.dof_focus_z = preset.dof_focus_z;
            self.dof_aperture = preset.dof_aperture;
            self.motion_blur_enable = preset.motion_blur_enable;
            self.shutter_angle = preset.shutter_angle;
            self.motion_blur_samples = preset.motion_blur_samples;
            self.render_on_transparent = preset.render_on_transparent;
            self.mix = preset.mix;
        }
        let open_folders = self.open_folders;
        let has_preset_sub = preset.systems.iter().any(|s| s.is_subsystem());
        if preset.systems.is_empty() {
            return;
        }
        let mut p_node = preset
            .systems
            .iter()
            .position(|s| !s.is_subsystem())
            .map(|i| preset.systems.remove(i))
            .unwrap_or_else(|| preset.systems.remove(0));

        let primary_uid = if let Some((existing_idx, existing)) = self.system_in_slot(slot) {
            let keep_uid = existing.uid;
            let keep_role = existing.role.clone();
            p_node.uid = keep_uid;
            p_node.slot = slot;
            p_node.role = if !has_preset_sub && matches!(keep_role, SystemRole::SubSystem { .. }) {
                keep_role
            } else {
                SystemRole::Primary
            };
            self.systems[existing_idx] = p_node;
            self.selected = Some(existing_idx);
            keep_uid
        } else {
            let uid = self.next_uid.max(1);
            self.next_uid = uid.saturating_add(1);
            p_node.uid = uid;
            p_node.slot = slot;
            p_node.role = SystemRole::Primary;
            let insert_at = self
                .systems
                .iter()
                .position(|s| s.slot > slot)
                .unwrap_or(self.systems.len());
            self.systems.insert(insert_at, p_node);
            self.selected = Some(insert_at);
            uid
        };

        // Attach any preset sub-systems into free slots linked to this primary
        for mut sub in preset.systems {
            if let Some(free_sl) = self.first_free_slot() {
                let uid = self.next_uid.max(1);
                self.next_uid = uid.saturating_add(1);
                sub.uid = uid;
                sub.slot = free_sl;
                if let SystemRole::SubSystem { ref mut parent_uid, .. } = sub.role {
                    *parent_uid = primary_uid;
                } else {
                    sub.role = SystemRole::SubSystem {
                        parent_uid: primary_uid,
                        trigger: AuxEmitMode::Continuously,
                        inherit_velocity: 0.35,
                        inherit_color: 0.85,
                        inherit_size: 0.5,
                    };
                }
                let insert_at = self
                    .systems
                    .iter()
                    .position(|s| s.slot > free_sl)
                    .unwrap_or(self.systems.len());
                self.systems.insert(insert_at, sub);
            } else {
                break;
            }
        }
        self.active_slot = slot;
        self.selected = self.system_in_slot(slot).map(|(i, _)| i);
        self.preset_name = preset.preset_name;
        self.open_folders = open_folders;
        self.use_studio_systems = true;
    }

    pub fn set_system_parent(&mut self, idx: usize, parent_uid: Option<u32>) {
        if idx >= self.systems.len() {
            return;
        }
        let my_uid = self.systems[idx].uid;
        match parent_uid {
            None => {
                self.systems[idx].role = SystemRole::Primary;
            }
            Some(puid) => {
                if puid == my_uid {
                    return;
                }
                let parent_is_primary = self
                    .systems
                    .iter()
                    .any(|s| s.uid == puid && !s.is_subsystem());
                if !parent_is_primary {
                    return;
                }
                // Detach any existing children of this node to Primary to avoid orphan 2-level chains
                for s in &mut self.systems {
                    if s.parent_uid() == Some(my_uid) {
                        s.role = SystemRole::Primary;
                    }
                }
                let next_role = match self.systems[idx].role {
                    SystemRole::SubSystem {
                        trigger,
                        inherit_velocity,
                        inherit_color,
                        inherit_size,
                        ..
                    } => SystemRole::SubSystem {
                        parent_uid: puid,
                        trigger,
                        inherit_velocity,
                        inherit_color,
                        inherit_size,
                    },
                    SystemRole::Primary => SystemRole::SubSystem {
                        parent_uid: puid,
                        trigger: AuxEmitMode::Continuously,
                        inherit_velocity: 0.35,
                        inherit_color: 0.85,
                        inherit_size: 0.5,
                    },
                };
                self.systems[idx].role = next_role;
            }
        }
        self.use_studio_systems = true;
    }

    pub fn add_primary(&mut self) -> Option<usize> {
        let slot = self.first_free_slot()?;
        let uid = self.next_uid.max(1);
        self.next_uid = uid.saturating_add(1);
        let count = self.systems.iter().filter(|s| !s.is_subsystem()).count() + 1;
        let mut node = ParticleSystemNode::default();
        node.uid = uid;
        node.slot = slot;
        node.name = format!("主系统 {count}");
        node.seed = 100 + uid as u64 * 37;
        node.role = SystemRole::Primary;
        self.systems.push(node);
        let idx = self.systems.len() - 1;
        self.selected = Some(idx);
        self.active_slot = slot;
        self.use_studio_systems = true;
        Some(idx)
    }

    pub fn add_subsystem(&mut self, parent_uid: u32) -> Option<usize> {
        let slot = self.first_free_slot()?;
        let uid = self.next_uid.max(1);
        self.next_uid = uid.saturating_add(1);
        let sub_count = self
            .systems
            .iter()
            .filter(|s| s.parent_uid() == Some(parent_uid))
            .count()
            + 1;
        let mut node = ParticleSystemNode::default();
        node.uid = uid;
        node.slot = slot;
        node.name = format!("子系统 {sub_count}");
        node.seed = 500 + uid as u64 * 53;
        node.particles_per_sec = 22.0;
        node.life_sec = 0.75;
        node.size = 6.0;
        node.velocity = 65.0;
        node.gravity = 160.0;
        node.opacity = 0.85;
        node.role = SystemRole::SubSystem {
            parent_uid,
            trigger: AuxEmitMode::Continuously,
            inherit_velocity: 0.35,
            inherit_color: 0.85,
            inherit_size: 0.45,
        };
        node.color_ramp = vec![
            (0.0, [1.0, 0.92, 0.7, 1.0]),
            (0.5, [1.0, 0.55, 0.25, 1.0]),
            (1.0, [0.4, 0.12, 0.08, 0.0]),
        ];

        // Insert right after parent and its existing children
        let insert_at = self
            .systems
            .iter()
            .enumerate()
            .rfind(|(_, s)| s.uid == parent_uid || s.parent_uid() == Some(parent_uid))
            .map(|(i, _)| i + 1)
            .unwrap_or(self.systems.len());
        self.systems.insert(insert_at, node);
        self.selected = Some(insert_at);
        self.active_slot = slot;
        self.use_studio_systems = true;
        Some(insert_at)
    }

    pub fn duplicate_system(&mut self, idx: usize) -> Option<usize> {
        if idx >= self.systems.len() {
            return None;
        }
        let slot = self.first_free_slot()?;
        let uid = self.next_uid.max(1);
        self.next_uid = uid.saturating_add(1);
        let mut clone = self.systems[idx].clone();
        clone.uid = uid;
        clone.slot = slot;
        clone.name = format!("{} 副本", clone.name);
        clone.seed = clone.seed.wrapping_add(19);
        clone.solo = false;
        let insert_at = idx + 1;
        self.systems.insert(insert_at, clone);
        self.selected = Some(insert_at);
        self.active_slot = slot;
        self.use_studio_systems = true;
        Some(insert_at)
    }

    pub fn delete_system(&mut self, idx: usize) {
        if idx >= self.systems.len() {
            return;
        }
        let removed_uid = self.systems[idx].uid;
        let was_primary = !self.systems[idx].is_subsystem();
        self.systems.remove(idx);
        if was_primary {
            // Detach children back to Primary so deleting one slot doesn't wipe another occupied slot
            for s in &mut self.systems {
                if s.parent_uid() == Some(removed_uid) {
                    s.role = SystemRole::Primary;
                }
            }
        }
        if self.systems.is_empty() {
            self.selected = None;
        } else {
            let next = idx.min(self.systems.len() - 1);
            self.selected = Some(next);
            self.active_slot = self.systems[next].slot;
        }
        self.use_studio_systems = true;
    }

    pub fn move_system(&mut self, from: usize, to: usize) {
        if from >= self.systems.len() || to >= self.systems.len() || from == to {
            return;
        }
        let item = self.systems.remove(from);
        let dst = to.min(self.systems.len());
        self.systems.insert(dst, item);
        self.selected = Some(dst);
    }

    pub fn primary_systems(&self) -> Vec<(u32, String)> {
        self.systems
            .iter()
            .filter(|s| !s.is_subsystem())
            .map(|s| (s.uid, s.name.clone()))
            .collect()
    }

    pub fn active_for_render(&self) -> Vec<&ParticleSystemNode> {
        let any_solo = self.systems.iter().any(|s| s.solo);
        self.systems
            .iter()
            .filter(|s| {
                if any_solo {
                    s.solo
                } else {
                    s.enabled
                }
            })
            .collect()
    }

    /// Return a cloned state isolating a single system (and its parent if it's a sub-system)
    /// for live solo mini-thumbnails in the bottom stack.
    pub fn isolated_state(&self, uid: u32) -> Self {
        let mut st = self.clone();
        st.use_studio_systems = true;
        let target_parent = st
            .systems
            .iter()
            .find(|s| s.uid == uid)
            .and_then(|s| s.parent_uid());
        for s in &mut st.systems {
            s.solo = false;
            s.enabled = s.uid == uid || Some(s.uid) == target_parent;
        }
        st
    }
}

pub fn parse_state(s: &str) -> ParticularStudioState {
    let t = s.trim();
    if t.is_empty() {
        return ParticularStudioState::default();
    }
    let mut st = serde_json::from_str::<ParticularStudioState>(t).unwrap_or_default();
    st.normalize_slots();
    st
}

pub fn try_parse_active_state(s: &str) -> Option<ParticularStudioState> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    let mut st = serde_json::from_str::<ParticularStudioState>(t).ok()?;
    st.normalize_slots();
    if st.use_studio_systems && !st.systems.is_empty() {
        Some(st)
    } else {
        None
    }
}

pub fn serialize_state(st: &ParticularStudioState) -> String {
    serde_json::to_string(st).unwrap_or_default()
}

/// Convenience wrapper forwarding directly to `engine::render_multi_system`.
pub fn render_multi_system(
    buf: &mut [f32],
    w: usize,
    h: usize,
    time: f64,
    origin: [f64; 2],
    layer_size: [f64; 2],
    scale: f64,
    st: &ParticularStudioState,
) -> Result<(), String> {
    engine::render_multi_system(buf, w, h, time, origin, layer_size, scale, st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_slot_normalization_and_cap() {
        let mut st = ParticularStudioState::default();
        for _ in 0..12 {
            let _ = st.add_primary();
        }
        assert_eq!(st.systems.len(), MAX_SLOTS);
        assert!(st.first_free_slot().is_none());
        let mut seen = [false; MAX_SLOTS];
        for s in &st.systems {
            assert!(!seen[s.slot as usize]);
            seen[s.slot as usize] = true;
        }
    }

    #[test]
    fn ensure_slot_draft_and_parent_switching() {
        let mut st = ParticularStudioState::default();
        let i0 = st.ensure_slot_draft(0);
        let p0 = st.systems[i0].uid;
        let i3 = st.ensure_slot_draft(3);
        assert_eq!(st.systems[i3].slot, 3);
        assert_eq!(st.active_slot, 3);

        st.set_system_parent(i3, Some(p0));
        assert_eq!(st.systems[i3].parent_uid(), Some(p0));
        // Self-parent is rejected
        st.set_system_parent(i0, Some(p0));
        assert!(st.systems[i0].parent_uid().is_none());
        // Detaching returns to Primary
        st.set_system_parent(i3, None);
        assert!(!st.systems[i3].is_subsystem());
    }

    #[test]
    fn apply_preset_to_slot_allocates_sub_in_free_slot() {
        let mut st = ParticularStudioState::default();
        let p_uid = st.systems[0].uid;
        let mut preset = ParticularStudioState::default();
        preset.preset_name = "测试预设".to_string();
        let _ = preset.add_subsystem(preset.systems[0].uid);
        st.apply_preset_to_slot(preset, 2);
        assert_eq!(st.active_slot, 2);
        assert_eq!(st.systems.iter().filter(|s| s.slot == 2).count(), 1);
        let sub = st.systems.iter().find(|s| s.is_subsystem()).unwrap();
        assert_ne!(sub.slot, 2);
        assert_ne!(sub.uid, p_uid);
    }
}
