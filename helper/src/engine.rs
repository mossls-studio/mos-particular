// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! Pure-Rust deterministic 3D particle system engine (`mos_particular` v3.0.0).
//!
//! Strictly decoupled from protocol, JSON, I/O, and localization crates.
//! Every frame is computed statelessly as a pure function of `(time, params)`,
//! so scrubbing forward or backward produces bit-exact identical frames.

use std::f64::consts::PI;

/// Maximum main particles simulated per frame for responsive interactive scrubbing.
pub const MAX_ACTIVE_PARTICLES: usize = 5000;

/// Maximum auxiliary particles emitted per frame to keep 1080p renders fast (< 80 ms).
pub const MAX_AUX_PARTICLES: usize = 4000;

/// Fixed integration timestep when Bounce, Turbulence, or Spin is active (24 Hz).
const FIXED_DT: f64 = 1.0 / 24.0;

/// Hard cap on integration steps per particle per frame.
const MAX_SIM_STEPS: usize = 96;

/// Maximum sprite half-extent in buffer pixels (guards against near-plane blowup).
const MAX_SPRITE_RADIUS_PX: f32 = 420.0;

/// Maximum motion-streak length in buffer pixels.
const MAX_STREAK_LEN_PX: f64 = 320.0;

/// Maximum motion-blur smear length in buffer pixels.
const MAX_BLUR_SMEAR_PX: f64 = 240.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmitterType {
    Point = 0,
    Box = 1,
    Sphere = 2,
    Ring = 3,
    Grid = 4,
}

impl EmitterType {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Box,
            2 => Self::Sphere,
            3 => Self::Ring,
            4 => Self::Grid,
            _ => Self::Point,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectionMode {
    Uniform = 0,
    Directional = 1,
    BiDirectional = 2,
    Disc = 3,
    Outwards = 4,
}

impl DirectionMode {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Directional,
            2 => Self::BiDirectional,
            3 => Self::Disc,
            4 => Self::Outwards,
            _ => Self::Uniform,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParticleType {
    SoftGlowSphere = 0,
    HardCircle = 1,
    Starburst = 2,
    MotionStreak = 3,
    Polygon = 4,
    Cloudlet = 5,
}

impl ParticleType {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::HardCircle,
            2 => Self::Starburst,
            3 => Self::MotionStreak,
            4 => Self::Polygon,
            5 => Self::Cloudlet,
            _ => Self::SoftGlowSphere,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorMode {
    OverLife = 0,
    RandomFromGradient = 1,
    FixedAtBirth = 2,
}

impl ColorMode {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::RandomFromGradient,
            2 => Self::FixedAtBirth,
            _ => Self::OverLife,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhysicsModel {
    Air = 0,
    Bounce = 1,
}

impl PhysicsModel {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Bounce,
            _ => Self::Air,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuxEmitMode {
    Off = 0,
    Continuously = 1,
    AtBounce = 2,
    AtDeath = 3,
}

impl AuxEmitMode {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Continuously,
            2 => Self::AtBounce,
            3 => Self::AtDeath,
            _ => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SizeOverLife {
    Constant = 0,
    FadeInOut = 1,
    Shrink = 2,
    Pulse = 3,
}

impl SizeOverLife {
    #[allow(dead_code)]
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::FadeInOut,
            2 => Self::Shrink,
            3 => Self::Pulse,
            _ => Self::Constant,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum OpacityOverLife {
    Constant = 0,
    FadeInOut = 1,
    FadeOut = 2,
    FadeIn = 3,
}

impl OpacityOverLife {
    #[allow(dead_code)]
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::FadeInOut,
            2 => Self::FadeOut,
            3 => Self::FadeIn,
            _ => Self::Constant,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendMode {
    Add = 0,
    Screen = 1,
    Normal = 2,
}

impl BlendMode {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Screen,
            2 => Self::Normal,
            _ => Self::Add,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Params {
    // Emitter
    pub emitter_type: EmitterType,
    /// Emitter position in world layer pixels relative to layer center `(0, 0, 0)`.
    pub emitter_pos: [f64; 3],
    pub emitter_size_x: f64,
    pub emitter_size_y: f64,
    pub emitter_size_z: f64,
    pub particles_per_sec: f64,
    pub pre_run_sec: f64,
    pub seed: u64,

    // Emitter / Direction & Velocity
    pub direction_mode: DirectionMode,
    pub velocity: f64,
    /// 0.0..=1.0
    pub velocity_random: f64,
    /// Cone axis tilt X (degrees).
    pub direction_x: f64,
    /// Cone axis yaw Y (degrees).
    pub direction_y: f64,
    /// Cone half-angle (degrees, 0..=180; 180 = full sphere).
    pub spread_angle: f64,
    /// Emitter Euler rotation X/Y/Z (degrees).
    pub emitter_rot_x: f64,
    pub emitter_rot_y: f64,
    pub emitter_rot_z: f64,

    // Particle
    pub life_sec: f64,
    /// 0.0..=1.0
    pub life_random: f64,
    pub particle_type: ParticleType,
    /// 0.0..=1.0 feather amount for spherical/cloudlet particles.
    pub sphere_feather: f64,
    /// Nominal diameter in layer pixels at camera reference depth.
    pub size: f64,
    /// 0.0..=1.0
    pub size_random: f64,
    pub size_over_life: SizeOverLife,
    /// Optional baked LUT sampled from `size_curve_ui` (`custom_ui`).
    pub size_curve_lut: Option<[f32; 65]>,
    /// 0.0..=1.0
    pub opacity: f64,
    /// 0.0..=1.0
    pub opacity_random: f64,
    pub opacity_over_life: OpacityOverLife,
    /// Optional baked LUT sampled from `opacity_curve_ui` (`custom_ui`).
    pub opacity_curve_lut: Option<[f32; 65]>,
    pub color_mode: ColorMode,
    pub color_start: [f32; 4],
    pub color_mid: [f32; 4],
    pub color_end: [f32; 4],
    /// Optional multi-stop gradient ramp from `color_ramp_ui` (`custom_ui`).
    pub color_ramp: Option<([(f32, [f32; 4]); 12], usize)>,

    // Particle / Rotation
    /// Base 2D rotation offset (degrees).
    pub rotation: f64,
    /// 0.0..=1.0 initial angle randomization.
    pub rotation_random: f64,
    /// Angular speed (degrees/sec).
    pub rotation_speed: f64,
    pub orient_to_motion: bool,

    // Physics
    pub physics_model: PhysicsModel,
    /// Downward acceleration (+Y) in layer px/s².
    pub gravity: f64,
    /// Time scale multiplier for physics stepping (default 1.0).
    pub physics_time_factor: f64,

    // Physics / Air
    /// Linear drag coefficient k >= 0 in dv/dt = a - k*v.
    pub air_resistance: f64,
    pub wind_x: f64,
    pub wind_y: f64,
    pub wind_z: f64,
    /// Helical spin velocity amplitude (layer px/s).
    pub spin_amplitude: f64,
    /// Helical spin frequency (Hz).
    pub spin_freq: f64,

    // Physics / Turbulence Field
    /// Swirl turbulence strength in layer px/s.
    pub turbulence_affect: f64,
    /// 0.0..=1.0 turbulence modulation of particle size.
    pub turbulence_affect_size: f64,
    /// Spatial frequency multiplier (cycles per ~500 layer px).
    pub turbulence_freq: f64,
    /// Temporal evolution speed.
    pub turbulence_speed: f64,
    /// Number of FBM octaves (1..=3).
    pub turbulence_octaves: u32,
    /// Fade-in ramp duration (seconds).
    pub turbulence_fade_in: f64,

    // Physics / Bounce Plane
    /// Floor plane Y coordinate in world layer pixels (+Y down).
    pub floor_y: f64,
    /// Bounce restitution coefficient (0.0..=1.5).
    pub bounce_restitution: f64,
    /// 0.0..=1.0 bounce energy randomness.
    pub bounce_random: f64,
    /// 0.0..=1.0 tangential velocity damping on impact.
    pub bounce_slide: f64,

    // Aux System
    pub aux_emit: AuxEmitMode,
    /// Emission rate (pps for Continuously) or burst count (AtBounce / AtDeath).
    pub aux_particles_per_sec: f64,
    pub aux_life_sec: f64,
    pub aux_size: f64,
    /// 0.0..=1.0
    pub aux_opacity: f64,
    pub aux_velocity: f64,
    /// 0.0..=1.0 blend from `aux_color` (0) to parent particle color (1).
    pub aux_color_from_main: f64,
    pub aux_color: [f32; 4],
    pub aux_gravity: f64,

    // Shading
    pub shading_enable: bool,
    /// Light azimuth angle (degrees).
    pub light_angle: f64,
    /// Light elevation angle (degrees, -90..=90; positive toward camera).
    pub light_elevation: f64,
    /// 0.0..=1.0
    pub ambient: f64,
    /// 0.0..=2.0
    pub diffuse: f64,
    /// 0.0..=2.0
    pub specular: f64,

    // World Transform
    pub world_offset_x: f64,
    pub world_offset_y: f64,
    pub world_offset_z: f64,
    pub world_rot_x: f64,
    pub world_rot_y: f64,
    pub world_rot_z: f64,

    // Visibility
    pub near_vanish: f64,
    pub near_start_fade: f64,
    pub far_start_fade: f64,
    pub far_vanish: f64,

    // Camera & DOF
    /// Vertical FOV in degrees (10..=140).
    pub camera_fov: f64,
    /// Orbit pitch around X axis (degrees).
    pub camera_orbit_x: f64,
    /// Orbit yaw around Y axis (degrees).
    pub camera_orbit_y: f64,
    /// Distance from camera to world origin (layer px).
    pub camera_distance: f64,
    pub dof_enable: bool,
    /// Focus plane Z offset relative to world origin (layer px).
    pub dof_focus_z: f64,
    /// Bokeh blur aperture coefficient (layer px).
    pub dof_aperture: f64,

    // Motion Blur
    pub motion_blur_enable: bool,
    /// Shutter angle in degrees (0..=720).
    pub shutter_angle: f64,
    /// Sub-samples along velocity vector (2..=16).
    pub motion_blur_samples: u32,

    // Render
    pub blend_mode: BlendMode,
    pub render_on_transparent: bool,
    /// 0.0..=1.0
    pub mix: f64,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            emitter_type: EmitterType::Point,
            emitter_pos: [0.0, 0.0, 0.0],
            emitter_size_x: 120.0,
            emitter_size_y: 120.0,
            emitter_size_z: 120.0,
            particles_per_sec: 150.0,
            pre_run_sec: 1.5,
            seed: 42,

            direction_mode: DirectionMode::Uniform,
            velocity: 180.0,
            velocity_random: 0.35,
            direction_x: 0.0,
            direction_y: 0.0,
            spread_angle: 180.0,
            emitter_rot_x: 0.0,
            emitter_rot_y: 0.0,
            emitter_rot_z: 0.0,

            life_sec: 2.5,
            life_random: 0.30,
            particle_type: ParticleType::SoftGlowSphere,
            sphere_feather: 0.50,
            size: 14.0,
            size_random: 0.40,
            size_over_life: SizeOverLife::FadeInOut,
            size_curve_lut: None,
            opacity: 0.90,
            opacity_random: 0.0,
            opacity_over_life: OpacityOverLife::FadeInOut,
            opacity_curve_lut: None,
            color_mode: ColorMode::OverLife,
            color_start: [1.0, 0.92, 0.72, 1.0],
            color_mid: [1.0, 0.52, 0.18, 1.0],
            color_end: [0.45, 0.16, 0.65, 1.0],
            color_ramp: None,

            rotation: 0.0,
            rotation_random: 1.0,
            rotation_speed: 0.0,
            orient_to_motion: false,

            physics_model: PhysicsModel::Air,
            gravity: 120.0,
            physics_time_factor: 1.0,

            air_resistance: 0.4,
            wind_x: 0.0,
            wind_y: 0.0,
            wind_z: 0.0,
            spin_amplitude: 0.0,
            spin_freq: 1.5,

            turbulence_affect: 60.0,
            turbulence_affect_size: 0.0,
            turbulence_freq: 1.2,
            turbulence_speed: 0.8,
            turbulence_octaves: 2,
            turbulence_fade_in: 0.2,

            floor_y: 320.0,
            bounce_restitution: 0.65,
            bounce_random: 0.15,
            bounce_slide: 0.15,

            aux_emit: AuxEmitMode::Off,
            aux_particles_per_sec: 12.0,
            aux_life_sec: 0.6,
            aux_size: 6.0,
            aux_opacity: 0.75,
            aux_velocity: 40.0,
            aux_color_from_main: 0.60,
            aux_color: [0.27, 0.83, 0.86, 1.0],
            aux_gravity: 80.0,

            shading_enable: false,
            light_angle: -45.0,
            light_elevation: 45.0,
            ambient: 0.30,
            diffuse: 0.75,
            specular: 0.45,

            world_offset_x: 0.0,
            world_offset_y: 0.0,
            world_offset_z: 0.0,
            world_rot_x: 0.0,
            world_rot_y: 0.0,
            world_rot_z: 0.0,

            near_vanish: 0.0,
            near_start_fade: 0.0,
            far_start_fade: 8000.0,
            far_vanish: 10000.0,

            camera_fov: 45.0,
            camera_orbit_x: 0.0,
            camera_orbit_y: 0.0,
            camera_distance: 1000.0,
            dof_enable: false,
            dof_focus_z: 0.0,
            dof_aperture: 12.0,

            motion_blur_enable: false,
            shutter_angle: 180.0,
            motion_blur_samples: 6,

            blend_mode: BlendMode::Add,
            render_on_transparent: false,
            mix: 1.0,
        }
    }
}

/// External padding required outside the layer bounds (`mos_particular` renders in-frame).
#[inline]
pub fn padding(_params: &Params, _scale: f64) -> u32 {
    0
}

#[inline]
fn finite_f64(v: f64, fallback: f64) -> f64 {
    if v.is_finite() {
        v
    } else {
        fallback
    }
}

#[inline]
fn finite_f32(v: f32) -> f32 {
    if v.is_finite() {
        v
    } else {
        0.0
    }
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let denom = edge1 - edge0;
    if denom.abs() < 1e-6 {
        return if x >= edge1 { 1.0 } else { 0.0 };
    }
    let t = ((x - edge0) / denom).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// ---------------------------------------------------------------------------
// 3D Euler XYZ rotation helpers
// ---------------------------------------------------------------------------

#[inline]
fn euler_xyz_matrix(rx_deg: f64, ry_deg: f64, rz_deg: f64) -> [[f64; 3]; 3] {
    let rx = finite_f64(rx_deg, 0.0).to_radians();
    let ry = finite_f64(ry_deg, 0.0).to_radians();
    let rz = finite_f64(rz_deg, 0.0).to_radians();
    let (sx, cx) = rx.sin_cos();
    let (sy, cy) = ry.sin_cos();
    let (sz, cz) = rz.sin_cos();
    // R = Rz * Ry * Rx
    [
        [cy * cz, cz * sx * sy - cx * sz, cx * cz * sy + sx * sz],
        [cy * sz, cx * cz + sx * sy * sz, cx * sy * sz - cz * sx],
        [-sy, cy * sx, cx * cy],
    ]
}

#[inline]
fn is_identity_rot(rx_deg: f64, ry_deg: f64, rz_deg: f64) -> bool {
    rx_deg.abs() < 1e-7 && ry_deg.abs() < 1e-7 && rz_deg.abs() < 1e-7
}

#[inline]
fn mat3_mul_vec(m: &[[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

#[inline]
fn apply_world_transform(
    pos: [f64; 3],
    offset: [f64; 3],
    rot: Option<&[[f64; 3]; 3]>,
) -> [f64; 3] {
    let r = match rot {
        Some(m) => mat3_mul_vec(m, pos),
        None => pos,
    };
    [r[0] + offset[0], r[1] + offset[1], r[2] + offset[2]]
}

// ---------------------------------------------------------------------------
// Deterministic SplitMix64 hashing
// ---------------------------------------------------------------------------

#[inline]
fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[inline]
fn hash_u01(seed: u64, idx: u64, salt: u64) -> f64 {
    let h = splitmix64(
        splitmix64(seed ^ 0xD1B5_4A32_D192_ED03)
            ^ splitmix64(idx.wrapping_mul(0x9E37_79B1_85EB_CA87).wrapping_add(salt)),
    );
    ((h >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
}

#[inline]
fn hash_lattice(ix: i32, iy: i32, iz: i32, salt: u64) -> f64 {
    let mut k = (ix as u64).wrapping_mul(0x9E37_79B1_85EB_CA87);
    k ^= (iy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    k ^= (iz as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    k ^= salt;
    let h = splitmix64(k);
    ((h >> 11) as f64) * (2.0 / ((1u64 << 53) as f64)) - 1.0
}

// ---------------------------------------------------------------------------
// Divergence-free 3D analytic Curl Noise (1..3 octave smooth value-noise potential)
// ---------------------------------------------------------------------------

#[inline]
fn fade5(t: f64) -> (f64, f64) {
    let t2 = t * t;
    let t3 = t2 * t;
    let s = t3 * (t * (t * 6.0 - 15.0) + 10.0);
    let ds = 30.0 * t2 * (t - 1.0) * (t - 1.0);
    (s, ds)
}

#[inline]
fn noise3_grad(x: f64, y: f64, z: f64, salt: u64) -> [f64; 3] {
    let fx = x.floor();
    let fy = y.floor();
    let fz = z.floor();
    let ix = fx as i32;
    let iy = fy as i32;
    let iz = fz as i32;

    let ux = x - fx;
    let uy = y - fy;
    let uz = z - fz;

    let (sx, dsx) = fade5(ux);
    let (sy, dsy) = fade5(uy);
    let (sz, dsz) = fade5(uz);

    let c000 = hash_lattice(ix, iy, iz, salt);
    let c100 = hash_lattice(ix.wrapping_add(1), iy, iz, salt);
    let c010 = hash_lattice(ix, iy.wrapping_add(1), iz, salt);
    let c110 = hash_lattice(ix.wrapping_add(1), iy.wrapping_add(1), iz, salt);
    let c001 = hash_lattice(ix, iy, iz.wrapping_add(1), salt);
    let c101 = hash_lattice(ix.wrapping_add(1), iy, iz.wrapping_add(1), salt);
    let c011 = hash_lattice(ix, iy.wrapping_add(1), iz.wrapping_add(1), salt);
    let c111 = hash_lattice(ix.wrapping_add(1), iy.wrapping_add(1), iz.wrapping_add(1), salt);

    let dx00 = c100 - c000;
    let dx10 = c110 - c010;
    let dx01 = c101 - c001;
    let dx11 = c111 - c011;

    let x00 = c000 + sx * dx00;
    let x10 = c010 + sx * dx10;
    let x01 = c001 + sx * dx01;
    let x11 = c011 + sx * dx11;

    let y0 = x00 + sy * (x10 - x00);
    let y1 = x01 + sy * (x11 - x01);

    let dxy0 = dx00 + sy * (dx10 - dx00);
    let dxy1 = dx01 + sy * (dx11 - dx01);

    let gx = dsx * (dxy0 + sz * (dxy1 - dxy0));
    let gy = dsy * ((x10 - x00) + sz * ((x11 - x01) - (x10 - x00)));
    let gz = dsz * (y1 - y0);
    [gx, gy, gz]
}

#[inline]
fn fbm3_grad(x: f64, y: f64, z: f64, salt: u64, octaves: u32) -> [f64; 3] {
    let g0 = noise3_grad(x, y, z, salt);
    if octaves <= 1 {
        return [g0[0] * 1.35, g0[1] * 1.35, g0[2] * 1.35];
    }
    let g1 = noise3_grad(
        x * 2.03 + 11.7,
        y * 2.03 - 5.3,
        z * 2.03 + 7.9,
        salt ^ 0x517C_C1B7_2722_0A95,
    );
    if octaves == 2 {
        return [g0[0] + 0.7 * g1[0], g0[1] + 0.7 * g1[1], g0[2] + 0.7 * g1[2]];
    }
    let g2 = noise3_grad(
        x * 4.07 - 7.1,
        y * 4.07 + 19.3,
        z * 4.07 - 13.5,
        salt ^ 0x9E37_79B9_7F4A_7C15,
    );
    let inv = 0.87;
    [
        (g0[0] + 0.7 * g1[0] + 0.45 * g2[0]) * inv,
        (g0[1] + 0.7 * g1[1] + 0.45 * g2[1]) * inv,
        (g0[2] + 0.7 * g1[2] + 0.45 * g2[2]) * inv,
    ]
}

/// Evaluates a smooth divergence-free 3D curl velocity field (approx RMS ~1.0).
#[inline]
fn curl_field(
    pos: [f64; 3],
    sim_t: f64,
    freq: f64,
    speed: f64,
    octaves: u32,
    s0: u64,
    s1: u64,
    s2: u64,
) -> [f64; 3] {
    let inv_scale = freq * (1.0 / 500.0);
    let drift = sim_t * speed * 0.45;
    let px = pos[0] * inv_scale + drift * 0.71;
    let py = pos[1] * inv_scale - drift * 0.53;
    let pz = pos[2] * inv_scale + drift * 0.61;

    let g0 = fbm3_grad(px, py, pz, s0, octaves);
    let g1 = fbm3_grad(px + 31.4, py + 17.2, pz - 13.7, s1, octaves);
    let g2 = fbm3_grad(px - 19.3, py + 43.1, pz + 29.8, s2, octaves);

    let scale = 0.55;
    [
        (g2[1] - g1[2]) * scale,
        (g0[2] - g2[0]) * scale,
        (g1[0] - g0[1]) * scale,
    ]
}

// ---------------------------------------------------------------------------
// Analytical closed-form linear-drag kinematics
// ---------------------------------------------------------------------------

#[inline]
fn drag_integrals(k: f64, tau: f64) -> (f64, f64, f64) {
    let x = k * tau;
    if k <= 1e-4 || x.abs() < 1e-2 {
        let e = (-x).exp();
        let x2 = x * x;
        let x3 = x2 * x;
        let f1 = tau * (1.0 - x * 0.5 + x2 * (1.0 / 6.0) - x3 * (1.0 / 24.0));
        let f2 = tau * tau * (0.5 - x * (1.0 / 6.0) + x2 * (1.0 / 24.0) - x3 * (1.0 / 120.0));
        (e, f1, f2)
    } else {
        let one_minus_e = -(-x).exp_m1();
        let e = 1.0 - one_minus_e;
        let f1 = one_minus_e / k;
        let f2 = (tau - f1) / k;
        (e, f1, f2)
    }
}

#[inline]
fn analytic_state(
    p0: [f64; 3],
    v0: [f64; 3],
    accel: [f64; 3],
    drag: f64,
    tau: f64,
) -> ([f64; 3], [f64; 3]) {
    let (e, f1, f2) = drag_integrals(drag, tau);
    let p = [
        p0[0] + v0[0] * f1 + accel[0] * f2,
        p0[1] + v0[1] * f1 + accel[1] * f2,
        p0[2] + v0[2] * f1 + accel[2] * f2,
    ];
    let v = [
        v0[0] * e + accel[0] * f1,
        v0[1] * e + accel[1] * f1,
        v0[2] * e + accel[2] * f1,
    ];
    (p, v)
}

// ---------------------------------------------------------------------------
// Projected particle representation
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct ProjectedParticle {
    depth: f32,
    sx: f32,
    sy: f32,
    x0: u32,
    y0: u32,
    x1: u32, // exclusive
    y1: u32, // exclusive
    r_eff: f32,
    blur_ratio: f32,
    alpha: f32,
    rgb: [f32; 3],
    /// Precomputed rotation cos/sin (Starburst / Polygon / Cloudlet) or streak dir (ux, uy).
    dir_x: f32,
    dir_y: f32,
    /// Streak half-length in buffer pixels (MotionStreak only).
    streak_half_len: f32,
    /// Streak perpendicular half-width in buffer pixels (MotionStreak only).
    streak_width: f32,
    /// Per-particle shape so Aux particles can render as soft spheres alongside main shapes.
    shape: ParticleType,
    /// Screen-space motion blur delta `(sx - prev_sx, sy - prev_sy)`.
    mb_dx: f32,
    mb_dy: f32,
    /// Number of shutter smear samples (1 = disabled).
    mb_samples: u8,
    /// Per-particle feather (supports multi-system mixed feather values).
    feather: f32,
    /// Per-particle blend mode (supports multi-system mixed blend modes).
    blend_mode: BlendMode,
}

struct Camera {
    focal: f64,
    cx: f64,
    sx: f64,
    cy: f64,
    sy: f64,
    distance: f64,
    half_w: f64,
    half_h: f64,
    scale: f64,
    origin_x: f64,
    origin_y: f64,
    focus_depth: f64,
    dof_enable: bool,
    dof_aperture: f64,
}

impl Camera {
    fn new(p: &Params, layer_w: f64, layer_h: f64, origin: [f64; 2], scale: f64) -> Self {
        let fov_rad = finite_f64(p.camera_fov, 45.0).clamp(10.0, 140.0).to_radians();
        let focal = (layer_h.max(1.0) * 0.5) / (fov_rad * 0.5).tan();
        let ox = finite_f64(p.camera_orbit_x, 0.0).to_radians();
        let oy = finite_f64(p.camera_orbit_y, 0.0).to_radians();
        let distance = finite_f64(p.camera_distance, 1000.0).max(50.0);
        let focus_depth = (distance + finite_f64(p.dof_focus_z, 0.0)).max(10.0);
        Self {
            focal,
            cx: ox.cos(),
            sx: ox.sin(),
            cy: oy.cos(),
            sy: oy.sin(),
            distance,
            half_w: layer_w * 0.5,
            half_h: layer_h * 0.5,
            scale,
            origin_x: finite_f64(origin[0], 0.0),
            origin_y: finite_f64(origin[1], 0.0),
            focus_depth,
            dof_enable: p.dof_enable,
            dof_aperture: finite_f64(p.dof_aperture, 0.0).max(0.0),
        }
    }

    #[inline]
    fn project(&self, world: [f64; 3]) -> Option<(f64, f64, f64)> {
        let x1 = world[0] * self.cy - world[2] * self.sy;
        let z1 = world[0] * self.sy + world[2] * self.cy;
        let y1 = world[1];

        let xc = x1;
        let yc = y1 * self.cx - z1 * self.sx;
        let zc = y1 * self.sx + z1 * self.cx + self.distance;
        if !zc.is_finite() || zc <= 2.0 {
            return None;
        }
        let inv_z = self.focal / zc;
        let sx = (self.half_w + xc * inv_z) * self.scale - self.origin_x;
        let sy = (self.half_h + yc * inv_z) * self.scale - self.origin_y;
        if !sx.is_finite() || !sy.is_finite() {
            return None;
        }
        Some((sx, sy, zc))
    }

    #[inline]
    fn coc_buf(&self, zc: f64) -> f64 {
        if !self.dof_enable || self.dof_aperture <= 0.0 {
            return 0.0;
        }
        let ratio = ((zc - self.focus_depth).abs() / zc.max(10.0)).min(2.5);
        self.dof_aperture * ratio * self.scale
    }
}

#[derive(Clone, Copy)]
struct ShadingRig {
    enabled: bool,
    light_dir: [f32; 3],
    ambient: f32,
    diffuse: f32,
    specular: f32,
}

impl ShadingRig {
    fn from_params(p: &Params) -> Self {
        if !p.shading_enable {
            return Self {
                enabled: false,
                light_dir: [0.0, 0.0, 1.0],
                ambient: 1.0,
                diffuse: 0.0,
                specular: 0.0,
            };
        }
        let az = finite_f64(p.light_angle, -45.0).to_radians();
        let el = finite_f64(p.light_elevation, 45.0).clamp(-90.0, 90.0).to_radians();
        let lx = el.cos() * az.cos();
        let ly = el.cos() * az.sin();
        let lz = el.sin();
        let len = (lx * lx + ly * ly + lz * lz).sqrt().max(1e-6);
        Self {
            enabled: true,
            light_dir: [(lx / len) as f32, (ly / len) as f32, (lz / len) as f32],
            ambient: finite_f64(p.ambient, 0.30).clamp(0.0, 1.0) as f32,
            diffuse: finite_f64(p.diffuse, 0.75).clamp(0.0, 2.0) as f32,
            specular: finite_f64(p.specular, 0.45).clamp(0.0, 2.0) as f32,
        }
    }

    #[inline]
    fn shade(&self, base_rgb: [f32; 3], lx: f32, ly: f32, r_eff: f32, is_cloud: bool) -> [f32; 3] {
        let inv_r = 1.0 / r_eff.max(0.5);
        let nx = (lx * inv_r).clamp(-1.0, 1.0);
        let ny = (ly * inv_r).clamp(-1.0, 1.0);
        let nz = (1.0 - nx * nx - ny * ny).max(0.0).sqrt();
        let raw_ndotl = nx * self.light_dir[0] + ny * self.light_dir[1] + nz * self.light_dir[2];
        let ndotl = if is_cloud {
            ((raw_ndotl + 0.35) / 1.35).clamp(0.0, 1.0)
        } else {
            raw_ndotl.max(0.0)
        };
        let spec_term = if is_cloud {
            0.0
        } else {
            let hx = self.light_dir[0];
            let hy = self.light_dir[1];
            let hz = self.light_dir[2] + 1.0;
            let hlen = (hx * hx + hy * hy + hz * hz).sqrt().max(1e-5);
            let ndoth = ((nx * hx + ny * hy + nz * hz) / hlen).max(0.0);
            ndoth.powi(18) * self.specular
        };
        let lit = self.ambient + self.diffuse * ndotl;
        [
            (base_rgb[0] * lit + spec_term).max(0.0),
            (base_rgb[1] * lit + spec_term).max(0.0),
            (base_rgb[2] * lit + spec_term).max(0.0),
        ]
    }
}

#[inline]
fn eval_size_curve(mode: SizeOverLife, u: f64) -> f64 {
    let uf = u.clamp(0.0, 1.0);
    match mode {
        SizeOverLife::Constant => 1.0,
        SizeOverLife::FadeInOut => (PI * uf).sin().max(0.0).powf(0.65),
        SizeOverLife::Shrink => (1.0 - uf).max(0.0).powf(0.8),
        SizeOverLife::Pulse => {
            let env = (smoothstep(0.0, 0.08, uf as f32) * smoothstep(1.0, 0.92, uf as f32)) as f64;
            let wave = 0.55 + 0.45 * (uf * 6.0 * PI).sin().abs();
            env * wave
        }
    }
}

#[inline]
fn eval_opacity_curve(mode: OpacityOverLife, u: f64) -> f64 {
    let uf = u.clamp(0.0, 1.0) as f32;
    let val = match mode {
        OpacityOverLife::Constant => 1.0,
        OpacityOverLife::FadeInOut => smoothstep(0.0, 0.15, uf) * smoothstep(1.0, 0.72, uf),
        OpacityOverLife::FadeOut => (1.0 - uf).max(0.0).powf(1.2),
        OpacityOverLife::FadeIn => uf.max(0.0).powf(1.2),
    };
    val as f64
}

#[inline]
fn sample_lut65(lut: &[f32; 65], u: f64) -> f64 {
    let pos = (u.clamp(0.0, 1.0) * 64.0) as f32;
    let i0 = (pos.floor() as usize).min(64);
    let i1 = (i0 + 1).min(64);
    let f = pos - i0 as f32;
    (lut[i0] + (lut[i1] - lut[i0]) * f).clamp(0.0, 1.0) as f64
}

#[inline]
fn eval_color_ramp(ramp: &([(f32, [f32; 4]); 12], usize), u: f32) -> [f32; 4] {
    let n = ramp.1.clamp(1, 12);
    let uc = u.clamp(0.0, 1.0);
    if n == 1 || uc <= ramp.0[0].0 {
        return ramp.0[0].1;
    }
    for i in 0..(n - 1) {
        let a = ramp.0[i];
        let b = ramp.0[i + 1];
        if uc <= b.0 {
            let span = (b.0 - a.0).max(1e-5);
            let t = (uc - a.0) / span;
            return [
                (finite_f32(a.1[0]) + (finite_f32(b.1[0]) - finite_f32(a.1[0])) * t).max(0.0),
                (finite_f32(a.1[1]) + (finite_f32(b.1[1]) - finite_f32(a.1[1])) * t).max(0.0),
                (finite_f32(a.1[2]) + (finite_f32(b.1[2]) - finite_f32(a.1[2])) * t).max(0.0),
                (finite_f32(a.1[3]) + (finite_f32(b.1[3]) - finite_f32(a.1[3])) * t).clamp(0.0, 1.0),
            ];
        }
    }
    ramp.0[n - 1].1
}

#[inline]
fn eval_color(start: [f32; 4], mid: [f32; 4], end: [f32; 4], u: f32) -> [f32; 4] {
    let uc = u.clamp(0.0, 1.0);
    let (a, b, t) = if uc < 0.5 {
        (start, mid, uc * 2.0)
    } else {
        (mid, end, (uc - 0.5) * 2.0)
    };
    let mut out = [0.0f32; 4];
    for c in 0..3 {
        let va = finite_f32(a[c]).max(0.0);
        let vb = finite_f32(b[c]).max(0.0);
        out[c] = va + (vb - va) * t;
    }
    let aa = finite_f32(a[3]).clamp(0.0, 1.0);
    let ab = finite_f32(b[3]).clamp(0.0, 1.0);
    out[3] = (aa + (ab - aa) * t).clamp(0.0, 1.0);
    out
}

#[inline]
fn sample_particle_color(params: &Params, color_u: f32) -> [f32; 4] {
    match params.color_ramp {
        Some(ref ramp) => eval_color_ramp(ramp, color_u),
        None => eval_color(params.color_start, params.color_mid, params.color_end, color_u),
    }
}

fn build_direction_basis(dir_x_deg: f64, dir_y_deg: f64) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let ax = finite_f64(dir_x_deg, 0.0).to_radians();
    let ay = finite_f64(dir_y_deg, 0.0).to_radians();
    // Default (0, 0) points upward (0, -1, 0) in Y-down screen coordinates.
    let axis = [ax.sin() * ay.cos(), -ax.cos() * ay.cos(), ay.sin()];
    let len = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let axis = if len > 1e-8 {
        [axis[0] / len, axis[1] / len, axis[2] / len]
    } else {
        [0.0, -1.0, 0.0]
    };
    let ref_v = if axis[1].abs() < 0.9 {
        [0.0, 1.0, 0.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let ux = axis[1] * ref_v[2] - axis[2] * ref_v[1];
    let uy = axis[2] * ref_v[0] - axis[0] * ref_v[2];
    let uz = axis[0] * ref_v[1] - axis[1] * ref_v[0];
    let ulen = (ux * ux + uy * uy + uz * uz).sqrt().max(1e-8);
    let u = [ux / ulen, uy / ulen, uz / ulen];
    let v = [
        axis[1] * u[2] - axis[2] * u[1],
        axis[2] * u[0] - axis[0] * u[2],
        axis[0] * u[1] - axis[1] * u[0],
    ];
    (axis, u, v)
}

#[inline]
fn sample_emitter_offset_and_pos(
    p: &Params,
    seed: u64,
    idx: u64,
    em_rot: Option<&[[f64; 3]; 3]>,
) -> ([f64; 3], [f64; 3]) {
    let base = [
        finite_f64(p.emitter_pos[0], 0.0),
        finite_f64(p.emitter_pos[1], 0.0),
        finite_f64(p.emitter_pos[2], 0.0),
    ];
    let sx = finite_f64(p.emitter_size_x, 0.0).max(0.0);
    let sy = finite_f64(p.emitter_size_y, 0.0).max(0.0);
    let sz = finite_f64(p.emitter_size_z, 0.0).max(0.0);

    let local = match p.emitter_type {
        EmitterType::Point => [0.0, 0.0, 0.0],
        EmitterType::Box => {
            let ux = hash_u01(seed, idx, 0x101) - 0.5;
            let uy = hash_u01(seed, idx, 0x102) - 0.5;
            let uz = hash_u01(seed, idx, 0x103) - 0.5;
            [ux * sx, uy * sy, uz * sz]
        }
        EmitterType::Sphere => {
            let u1 = hash_u01(seed, idx, 0x101);
            let u2 = hash_u01(seed, idx, 0x102);
            let u3 = hash_u01(seed, idx, 0x103);
            let cos_t = 1.0 - 2.0 * u1;
            let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
            let phi = 2.0 * PI * u2;
            let r = u3.cbrt();
            [
                0.5 * sx * r * sin_t * phi.cos(),
                0.5 * sy * r * sin_t * phi.sin(),
                0.5 * sz * r * cos_t,
            ]
        }
        EmitterType::Ring => {
            let u1 = hash_u01(seed, idx, 0x101);
            let u2 = hash_u01(seed, idx, 0x102);
            let u3 = hash_u01(seed, idx, 0x103);
            let theta = 2.0 * PI * u1;
            let radial_jitter = 1.0 + (u2 - 0.5) * 0.08;
            let z_jitter = (u3 - 0.5) * 0.15 * sz;
            [
                0.5 * sx * radial_jitter * theta.cos(),
                0.5 * sy * radial_jitter * theta.sin(),
                z_jitter,
            ]
        }
        EmitterType::Grid => {
            let has_x = sx > 1.0;
            let has_y = sy > 1.0;
            let has_z = sz > 1.0;
            let (nx, ny, nz): (u64, u64, u64) = match (has_x, has_y, has_z) {
                (true, true, true) => (5, 5, 5),
                (true, true, false) => (8, 8, 1),
                (true, false, true) => (8, 1, 8),
                (false, true, true) => (1, 8, 8),
                (true, false, false) => (12, 1, 1),
                (false, true, false) => (1, 12, 1),
                (false, false, true) => (1, 1, 12),
                (false, false, false) => (1, 1, 1),
            };
            let total = nx * ny * nz;
            // Deterministic permutation avoids sweeping row-by-row visibly.
            let cell = splitmix64(idx.wrapping_add(seed & 0xFFFF)) % total;
            let ix = cell % nx;
            let iy = (cell / nx) % ny;
            let iz = cell / (nx * ny);
            let fx = if nx > 1 { ix as f64 / (nx - 1) as f64 - 0.5 } else { 0.0 };
            let fy = if ny > 1 { iy as f64 / (ny - 1) as f64 - 0.5 } else { 0.0 };
            let fz = if nz > 1 { iz as f64 / (nz - 1) as f64 - 0.5 } else { 0.0 };
            [fx * sx, fy * sy, fz * sz]
        }
    };

    let offset = match em_rot {
        Some(m) => mat3_mul_vec(m, local),
        None => local,
    };
    (offset, [base[0] + offset[0], base[1] + offset[1], base[2] + offset[2]])
}

#[inline]
fn sample_direction(
    mode: DirectionMode,
    local_offset: [f64; 3],
    dir_axis: [f64; 3],
    dir_u: [f64; 3],
    dir_v: [f64; 3],
    cos_spread: f64,
    spread_rad: f64,
    seed: u64,
    idx: u64,
    em_rot: Option<&[[f64; 3]; 3]>,
) -> [f64; 3] {
    let u_c1 = hash_u01(seed, idx, 0x202);
    let u_c2 = hash_u01(seed, idx, 0x203);
    let phi = 2.0 * PI * u_c2;
    let (sp, cp) = phi.sin_cos();

    let dir_local = match mode {
        DirectionMode::Uniform => {
            let cos_t = 1.0 - 2.0 * u_c1;
            let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
            [sin_t * cp, sin_t * sp, cos_t]
        }
        DirectionMode::Directional => {
            let cos_t = 1.0 - (1.0 - cos_spread) * u_c1;
            let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
            [
                dir_axis[0] * cos_t + (dir_u[0] * cp + dir_v[0] * sp) * sin_t,
                dir_axis[1] * cos_t + (dir_u[1] * cp + dir_v[1] * sp) * sin_t,
                dir_axis[2] * cos_t + (dir_u[2] * cp + dir_v[2] * sp) * sin_t,
            ]
        }
        DirectionMode::BiDirectional => {
            let sign = if hash_u01(seed, idx, 0x204) < 0.5 { 1.0 } else { -1.0 };
            let cos_t = 1.0 - (1.0 - cos_spread) * u_c1;
            let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
            [
                sign * dir_axis[0] * cos_t + (dir_u[0] * cp + dir_v[0] * sp) * sin_t,
                sign * dir_axis[1] * cos_t + (dir_u[1] * cp + dir_v[1] * sp) * sin_t,
                sign * dir_axis[2] * cos_t + (dir_u[2] * cp + dir_v[2] * sp) * sin_t,
            ]
        }
        DirectionMode::Disc => {
            let jitter = (u_c1 - 0.5) * (spread_rad / PI) * 0.5;
            let raw = [
                dir_u[0] * cp + dir_v[0] * sp + dir_axis[0] * jitter,
                dir_u[1] * cp + dir_v[1] * sp + dir_axis[1] * jitter,
                dir_u[2] * cp + dir_v[2] * sp + dir_axis[2] * jitter,
            ];
            let l = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt().max(1e-8);
            [raw[0] / l, raw[1] / l, raw[2] / l]
        }
        DirectionMode::Outwards => {
            let len = (local_offset[0] * local_offset[0]
                + local_offset[1] * local_offset[1]
                + local_offset[2] * local_offset[2])
                .sqrt();
            if len > 1e-4 {
                return [
                    local_offset[0] / len,
                    local_offset[1] / len,
                    local_offset[2] / len,
                ];
            }
            let cos_t = 1.0 - 2.0 * u_c1;
            let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
            [sin_t * cp, sin_t * sp, cos_t]
        }
    };

    match em_rot {
        Some(m) => mat3_mul_vec(m, dir_local),
        None => dir_local,
    }
}

#[inline]
fn spin_basis(v0: [f64; 3], seed: u64, idx: u64) -> ([f64; 3], [f64; 3], f64) {
    let vlen = (v0[0] * v0[0] + v0[1] * v0[1] + v0[2] * v0[2]).sqrt();
    let ax = if vlen > 1e-3 {
        [v0[0] / vlen, v0[1] / vlen, v0[2] / vlen]
    } else {
        let u1 = hash_u01(seed, idx, 0x402);
        let u2 = hash_u01(seed, idx, 0x403);
        let ct = 1.0 - 2.0 * u1;
        let st = (1.0 - ct * ct).max(0.0).sqrt();
        let ph = 2.0 * PI * u2;
        [st * ph.cos(), ct, st * ph.sin()]
    };
    let ref_v = if ax[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let ux = ax[1] * ref_v[2] - ax[2] * ref_v[1];
    let uy = ax[2] * ref_v[0] - ax[0] * ref_v[2];
    let uz = ax[0] * ref_v[1] - ax[1] * ref_v[0];
    let ul = (ux * ux + uy * uy + uz * uz).sqrt().max(1e-8);
    let u = [ux / ul, uy / ul, uz / ul];
    let v = [
        ax[1] * u[2] - ax[2] * u[1],
        ax[2] * u[0] - ax[0] * u[2],
        ax[0] * u[1] - ax[1] * u[0],
    ];
    let phase = hash_u01(seed, idx, 0x401) * 2.0 * PI;
    (u, v, phase)
}

#[inline]
fn eval_visibility(params: &Params, depth: f32) -> f32 {
    let mut vis = 1.0f32;
    let nv = finite_f64(params.near_vanish, 0.0).max(0.0) as f32;
    let ns = finite_f64(params.near_start_fade, 0.0).max(nv as f64) as f32;
    if ns > 1e-3 && depth < ns {
        vis *= if ns - nv < 1e-3 {
            if depth <= nv { 0.0 } else { 1.0 }
        } else {
            smoothstep(nv, ns, depth)
        };
    }
    let fs = finite_f64(params.far_start_fade, 8000.0).max(0.0) as f32;
    let fv = finite_f64(params.far_vanish, 10000.0).max(fs as f64) as f32;
    if depth > fs {
        vis *= if fv - fs < 1e-3 {
            if depth >= fv { 0.0 } else { 1.0 }
        } else {
            smoothstep(fv, fs, depth)
        };
    }
    vis
}

struct StepOutcome {
    pos: [f64; 3],
    vel: [f64; 3],
    vel_render: [f64; 3],
    turb_size_mul: f64,
    first_bounce: Option<(f64, [f64; 3], [f64; 3])>,
}

struct SimCtx {
    accel: [f64; 3],
    drag: f64,
    time_factor: f64,
    is_bounce: bool,
    floor_y: f64,
    bounce_restitution: f64,
    bounce_random: f64,
    bounce_slide: f64,
    turb_affect: f64,
    turb_affect_size: f64,
    turb_freq: f64,
    turb_speed: f64,
    turb_octaves: u32,
    turb_fade_in: f64,
    spin_amp: f64,
    spin_freq: f64,
    seed: u64,
    s0: u64,
    s1: u64,
    s2: u64,
}

impl SimCtx {
    #[inline]
    fn needs_stepping(&self) -> bool {
        self.is_bounce || self.turb_affect > 0.0 || self.spin_amp > 0.0
    }

    #[inline]
    fn step_particle(
        &self,
        idx: u64,
        birth_sim: f64,
        p0: [f64; 3],
        v0: [f64; 3],
        tau_life: f64,
        mut traj: Option<&mut Vec<(f64, [f64; 3], [f64; 3])>>,
    ) -> StepOutcome {
        let tau_phys = (tau_life * self.time_factor).max(0.0);
        if let Some(ref mut tr) = traj {
            tr.clear();
            tr.push((0.0, p0, v0));
        }

        // Fast analytical path when air-only + no turbulence + no spin.
        if !self.needs_stepping() || tau_phys <= 1e-6 {
            let (p, v) = analytic_state(p0, v0, self.accel, self.drag, tau_phys);
            if let Some(ref mut tr) = traj {
                tr.push((tau_life, p, v));
            }
            return StepOutcome {
                pos: p,
                vel: v,
                vel_render: v,
                turb_size_mul: 1.0,
                first_bounce: None,
            };
        }

        let (n_full, rem) = if tau_phys <= FIXED_DT * MAX_SIM_STEPS as f64 {
            let n = (tau_phys / FIXED_DT).floor() as usize;
            (n, tau_phys - n as f64 * FIXED_DT)
        } else {
            (MAX_SIM_STEPS, 0.0)
        };
        let uniform_dt = if tau_phys <= FIXED_DT * MAX_SIM_STEPS as f64 {
            FIXED_DT
        } else {
            tau_phys / MAX_SIM_STEPS as f64
        };
        let total_steps = n_full + usize::from(rem > 1e-7);

        let (spin_u, spin_v_ax, spin_phase) = if self.spin_amp > 0.0 {
            spin_basis(v0, self.seed, idx)
        } else {
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 0.0)
        };

        let mut pos = p0;
        let mut vel = v0;
        let mut t_cur = 0.0f64;
        let mut last_drift = [0.0f64; 3];
        let mut last_turb_size_mul = 1.0f64;
        let mut first_bounce: Option<(f64, [f64; 3], [f64; 3])> = None;

        for step_idx in 0..total_steps {
            let dt = if step_idx < n_full { uniform_dt } else { rem };
            let (e, f1, f2) = drag_integrals(self.drag, dt);
            let t_mid = t_cur + 0.5 * dt;
            let env = if self.turb_fade_in > 1e-5 {
                (t_mid / self.turb_fade_in).min(1.0)
            } else {
                1.0
            };

            let mut drift_v = [0.0f64; 3];
            if self.turb_affect > 0.0 {
                let cv = curl_field(
                    pos,
                    birth_sim + t_mid,
                    self.turb_freq,
                    self.turb_speed,
                    self.turb_octaves,
                    self.s0,
                    self.s1,
                    self.s2,
                );
                let amp = self.turb_affect * env;
                drift_v[0] += cv[0] * amp;
                drift_v[1] += cv[1] * amp;
                drift_v[2] += cv[2] * amp;

                if self.turb_affect_size > 0.0 {
                    let mag = (cv[0] * cv[0] + cv[1] * cv[1] + cv[2] * cv[2]).sqrt();
                    last_turb_size_mul =
                        (1.0 + (mag - 0.8) * self.turb_affect_size * env).clamp(0.2, 3.0);
                }
            }
            if self.spin_amp > 0.0 {
                let ph = spin_phase + t_mid * self.spin_freq * 2.0 * PI;
                let (sph, cph) = ph.sin_cos();
                let amp = self.spin_amp * env;
                drift_v[0] += (spin_u[0] * cph + spin_v_ax[0] * sph) * amp;
                drift_v[1] += (spin_u[1] * cph + spin_v_ax[1] * sph) * amp;
                drift_v[2] += (spin_u[2] * cph + spin_v_ax[2] * sph) * amp;
            }
            last_drift = drift_v;

            pos[0] += vel[0] * f1 + self.accel[0] * f2 + drift_v[0] * dt;
            pos[1] += vel[1] * f1 + self.accel[1] * f2 + drift_v[1] * dt;
            pos[2] += vel[2] * f1 + self.accel[2] * f2 + drift_v[2] * dt;
            vel[0] = vel[0] * e + self.accel[0] * f1;
            vel[1] = vel[1] * e + self.accel[1] * f1;
            vel[2] = vel[2] * e + self.accel[2] * f1;
            t_cur += dt;

            if self.is_bounce && pos[1] >= self.floor_y {
                pos[1] = self.floor_y;
                let slide_keep = (1.0 - self.bounce_slide).clamp(0.0, 1.0);
                if vel[1] > 0.0 {
                    let b_jit = 1.0
                        + self.bounce_random
                            * (hash_u01(self.seed, idx ^ ((step_idx as u64).wrapping_mul(0x9E37)), 0x501)
                                * 2.0
                                - 1.0);
                    let rest = (self.bounce_restitution * b_jit).clamp(0.0, 1.5);
                    vel[1] = -vel[1] * rest;
                    vel[0] *= slide_keep;
                    vel[2] *= slide_keep;
                    if first_bounce.is_none() {
                        let life_t = if self.time_factor > 1e-6 {
                            t_cur / self.time_factor
                        } else {
                            0.0
                        };
                        first_bounce = Some((birth_sim + life_t, pos, vel));
                    }
                } else {
                    vel[0] *= slide_keep;
                    vel[2] *= slide_keep;
                }
            }

            if let Some(ref mut tr) = traj {
                let life_t = if self.time_factor > 1e-6 {
                    t_cur / self.time_factor
                } else {
                    0.0
                };
                tr.push((life_t, pos, vel));
            }
        }

        StepOutcome {
            pos,
            vel,
            vel_render: [
                vel[0] + last_drift[0],
                vel[1] + last_drift[1],
                vel[2] + last_drift[2],
            ],
            turb_size_mul: last_turb_size_mul,
            first_bounce,
        }
    }
}

#[inline]
fn sample_traj(traj: &[(f64, [f64; 3], [f64; 3])], t_life: f64) -> ([f64; 3], [f64; 3]) {
    if traj.is_empty() {
        return ([0.0; 3], [0.0; 3]);
    }
    if traj.len() == 1 || t_life <= traj[0].0 {
        return (traj[0].1, traj[0].2);
    }
    for win in traj.windows(2) {
        let a = win[0];
        let b = win[1];
        if t_life <= b.0 {
            let span = (b.0 - a.0).max(1e-6);
            let f = ((t_life - a.0) / span).clamp(0.0, 1.0);
            return (
                [
                    a.1[0] + (b.1[0] - a.1[0]) * f,
                    a.1[1] + (b.1[1] - a.1[1]) * f,
                    a.1[2] + (b.1[2] - a.1[2]) * f,
                ],
                [
                    a.2[0] + (b.2[0] - a.2[0]) * f,
                    a.2[1] + (b.2[1] - a.2[1]) * f,
                    a.2[2] + (b.2[2] - a.2[2]) * f,
                ],
            );
        }
    }
    let last = traj[traj.len() - 1];
    (last.1, last.2)
}

#[allow(clippy::too_many_arguments)]
fn push_projected(
    out: &mut Vec<ProjectedParticle>,
    params: &Params,
    cam: &Camera,
    w: usize,
    h: usize,
    safe_scale: f64,
    max_cap: f32,
    max_streak_cap: f64,
    max_smear_cap: f64,
    world_offset: [f64; 3],
    world_rot: Option<&[[f64; 3]; 3]>,
    shape: ParticleType,
    pos_sim: [f64; 3],
    vel_render: [f64; 3],
    tau_life: f64,
    diam_layer: f64,
    mut p_alpha: f32,
    rgb: [f32; 3],
    rot_rad_base: f64,
    allow_motion_blur: bool,
) {
    let pos_w = apply_world_transform(pos_sim, world_offset, world_rot);
    let Some((sx, sy, depth)) = cam.project(pos_w) else {
        return;
    };

    p_alpha *= eval_visibility(params, depth as f32);
    if p_alpha <= 1e-4 {
        return;
    }

    let persp = cam.focal / depth;
    let r_core_buf = (0.5 * diam_layer * persp * safe_scale) as f32;
    if !r_core_buf.is_finite() || r_core_buf <= 0.02 {
        return;
    }
    let coc = cam.coc_buf(depth) as f32;

    let shape_halo_mult = match shape {
        ParticleType::SoftGlowSphere => 1.95,
        ParticleType::HardCircle => 1.06,
        ParticleType::Starburst => 1.75,
        ParticleType::MotionStreak => 1.0,
        ParticleType::Polygon => 1.12,
        ParticleType::Cloudlet => 1.55,
    };

    // Orient to screen-projected velocity if enabled (for non-streak shapes).
    let mut final_rot = rot_rad_base;
    if params.orient_to_motion && !matches!(shape, ParticleType::MotionStreak) {
        let p_prev_sim = [
            pos_sim[0] - vel_render[0] * 0.025,
            pos_sim[1] - vel_render[1] * 0.025,
            pos_sim[2] - vel_render[2] * 0.025,
        ];
        let p_prev_w = apply_world_transform(p_prev_sim, world_offset, world_rot);
        if let Some((px_s, py_s, _)) = cam.project(p_prev_w) {
            let dx = sx - px_s;
            let dy = sy - py_s;
            if dx.hypot(dy) > 1e-3 {
                final_rot = dy.atan2(dx) + rot_rad_base;
            }
        }
    }

    let (r_eff, blur_ratio, dir_x, dir_y, streak_half_len, streak_width, pad_x, pad_y) =
        if matches!(shape, ParticleType::MotionStreak) {
            let streak_dt = 0.048_f64.min(tau_life.max(0.008));
            let p_prev_sim = [
                pos_sim[0] - vel_render[0] * streak_dt,
                pos_sim[1] - vel_render[1] * streak_dt,
                pos_sim[2] - vel_render[2] * streak_dt,
            ];
            let p_prev_w = apply_world_transform(p_prev_sim, world_offset, world_rot);
            let (dx, dy) = if let Some((px_s, py_s, _)) = cam.project(p_prev_w) {
                (sx - px_s, sy - py_s)
            } else {
                (0.0, 0.0)
            };
            let raw_len = dx.hypot(dy);
            let (ux, uy) = if raw_len > 1e-3 {
                (dx / raw_len, dy / raw_len)
            } else {
                (final_rot.cos(), final_rot.sin())
            };
            let base_w = (r_core_buf * 0.62).max(0.8);
            let w_eff = base_w.hypot(coc).min(max_cap).max(0.95);
            let dof_energy = if coc > 0.01 {
                (base_w / w_eff).powf(1.25).max(0.10)
            } else {
                1.0
            };
            p_alpha *= dof_energy;
            let half_len = (0.5 * raw_len)
                .max((r_core_buf * 0.6) as f64)
                .min(0.5 * max_streak_cap) as f32;
            let br = (coc / (base_w + coc + 1e-4)).clamp(0.0, 1.0);
            let extent_x = (ux.abs() as f32) * half_len + w_eff * 1.45;
            let extent_y = (uy.abs() as f32) * half_len + w_eff * 1.45;
            (w_eff, br, ux as f32, uy as f32, half_len, w_eff, extent_x, extent_y)
        } else {
            let r_base = (r_core_buf * shape_halo_mult).max(0.5);
            let r_eff_raw = r_base.hypot(coc);
            let r_eff_c = r_eff_raw.min(max_cap).max(0.85);
            let dof_energy = if coc > 0.01 {
                (r_base / r_eff_raw.max(0.5)).powf(1.45).max(0.08)
            } else {
                1.0
            };
            let tiny_atten = if r_eff_raw < 0.85 {
                (r_eff_raw / 0.85).powi(2).max(0.08)
            } else {
                1.0
            };
            p_alpha *= dof_energy * tiny_atten;
            let br = (coc / (r_base + coc + 1e-4)).clamp(0.0, 1.0);
            (
                r_eff_c,
                br,
                final_rot.cos() as f32,
                final_rot.sin() as f32,
                0.0,
                0.0,
                r_eff_c + 1.0,
                r_eff_c + 1.0,
            )
        };

    if p_alpha <= 1e-4 {
        return;
    }

    // Motion blur shutter smear along projected velocity vector.
    let (mb_dx, mb_dy, mb_samples) = if allow_motion_blur
        && params.motion_blur_enable
        && !matches!(shape, ParticleType::MotionStreak)
        && params.shutter_angle > 0.0
        && params.motion_blur_samples >= 2
    {
        let shutter_dt = (finite_f64(params.shutter_angle, 180.0).clamp(0.0, 720.0) / 360.0) / 24.0;
        let p_prev_sim = [
            pos_sim[0] - vel_render[0] * shutter_dt,
            pos_sim[1] - vel_render[1] * shutter_dt,
            pos_sim[2] - vel_render[2] * shutter_dt,
        ];
        let p_prev_w = apply_world_transform(p_prev_sim, world_offset, world_rot);
        if let Some((px_s, py_s, _)) = cam.project(p_prev_w) {
            let mut dx = sx - px_s;
            let mut dy = sy - py_s;
            let len = dx.hypot(dy);
            if len > 0.75 {
                if len > max_smear_cap {
                    let s = max_smear_cap / len;
                    dx *= s;
                    dy *= s;
                }
                (dx as f32, dy as f32, params.motion_blur_samples.clamp(2, 16) as u8)
            } else {
                (0.0, 0.0, 1)
            }
        } else {
            (0.0, 0.0, 1)
        }
    } else {
        (0.0, 0.0, 1)
    };

    let sx_f = sx as f32;
    let sy_f = sy as f32;
    let (min_cx, max_cx) = if mb_samples > 1 {
        (sx_f.min(sx_f - mb_dx), sx_f.max(sx_f - mb_dx))
    } else {
        (sx_f, sx_f)
    };
    let (min_cy, max_cy) = if mb_samples > 1 {
        (sy_f.min(sy_f - mb_dy), sy_f.max(sy_f - mb_dy))
    } else {
        (sy_f, sy_f)
    };

    let fx0 = (min_cx - pad_x).floor();
    let fy0 = (min_cy - pad_y).floor();
    let fx1 = (max_cx + pad_x).ceil() + 1.0;
    let fy1 = (max_cy + pad_y).ceil() + 1.0;
    if fx1 <= 0.0 || fy1 <= 0.0 || fx0 >= w as f32 || fy0 >= h as f32 {
        return;
    }
    let x0 = fx0.max(0.0) as u32;
    let y0 = fy0.max(0.0) as u32;
    let x1 = (fx1.min(w as f32) as u32).min(w as u32);
    let y1 = (fy1.min(h as f32) as u32).min(h as u32);
    if x1 <= x0 || y1 <= y0 {
        return;
    }

    out.push(ProjectedParticle {
        depth: depth as f32,
        sx: sx_f,
        sy: sy_f,
        x0,
        y0,
        x1,
        y1,
        r_eff,
        blur_ratio,
        alpha: p_alpha.clamp(0.0, 1.0),
        rgb,
        dir_x,
        dir_y,
        streak_half_len,
        streak_width,
        shape,
        mb_dx,
        mb_dy,
        mb_samples,
        feather: finite_f64(params.sphere_feather, 0.5).clamp(0.0, 1.0) as f32,
        blend_mode: params.blend_mode,
    });
}

fn simulate_and_project(
    params: &Params,
    time: f64,
    w: usize,
    h: usize,
    origin: [f64; 2],
    layer_size: [f64; 2],
    scale: f64,
) -> Vec<ProjectedParticle> {
    if !time.is_finite() {
        return Vec::new();
    }
    let rate = finite_f64(params.particles_per_sec, 0.0).max(0.0);
    let life_base = finite_f64(params.life_sec, 1.0).max(0.02);
    let life_rand = finite_f64(params.life_random, 0.0).clamp(0.0, 1.0);
    let pre_run = finite_f64(params.pre_run_sec, 0.0).max(0.0);
    let base_opacity = finite_f64(params.opacity, 1.0).clamp(0.0, 1.0);
    let op_rand = finite_f64(params.opacity_random, 0.0).clamp(0.0, 1.0);
    let base_size = finite_f64(params.size, 10.0).max(0.1);
    let size_rand = finite_f64(params.size_random, 0.0).clamp(0.0, 1.0);
    let vel_base = finite_f64(params.velocity, 0.0).max(0.0);
    let vel_rand = finite_f64(params.velocity_random, 0.0).clamp(0.0, 1.0);
    let spread_rad = finite_f64(params.spread_angle, 180.0)
        .clamp(0.0, 180.0)
        .to_radians();
    let drag = finite_f64(params.air_resistance, 0.0).max(0.0);
    let wind_x = finite_f64(params.wind_x, 0.0);
    let wind_y = finite_f64(params.wind_y, 0.0);
    let wind_z = finite_f64(params.wind_z, 0.0);
    let time_factor = finite_f64(params.physics_time_factor, 1.0).clamp(0.0, 4.0);

    let aux_emit = params.aux_emit;
    let aux_life = finite_f64(params.aux_life_sec, 0.6).max(0.05);
    let aux_rate = finite_f64(params.aux_particles_per_sec, 0.0).max(0.0);
    let aux_size = finite_f64(params.aux_size, 6.0).max(0.2);
    let aux_opacity = finite_f64(params.aux_opacity, 0.75).clamp(0.0, 1.0);
    let aux_vel = finite_f64(params.aux_velocity, 0.0).max(0.0);
    let aux_color_mix = finite_f64(params.aux_color_from_main, 0.6).clamp(0.0, 1.0) as f32;
    let aux_base_col = [
        finite_f32(params.aux_color[0]).max(0.0),
        finite_f32(params.aux_color[1]).max(0.0),
        finite_f32(params.aux_color[2]).max(0.0),
    ];
    let aux_accel = [
        wind_x,
        finite_f64(params.aux_gravity, 80.0) + wind_y,
        wind_z,
    ];
    let aux_active = aux_emit != AuxEmitMode::Off
        && aux_rate > 0.0
        && aux_opacity > 0.0
        && (aux_emit != AuxEmitMode::AtBounce || params.physics_model == PhysicsModel::Bounce);

    if rate <= 0.0 || (base_opacity <= 0.0 && !aux_active) {
        return Vec::new();
    }

    let t_sim = time + pre_run;
    if t_sim <= 0.0 {
        return Vec::new();
    }

    let max_life = life_base * (1.0 + 0.5 * life_rand);
    let scan_back = max_life + if aux_active { aux_life } else { 0.0 };
    let i_end_f = (t_sim * rate).floor();
    if i_end_f < 0.0 {
        return Vec::new();
    }
    let i_end = i_end_f.min((i64::MAX / 2) as f64) as i64;
    let i_start_f = ((t_sim - scan_back) * rate).floor().max(0.0);
    let i_start = (i_start_f as i64 - 1).max(0);

    // Deterministic stride independent of `time` so scrubbing never pops.
    let expected_window = (max_life * rate).ceil().max(1.0);
    let stride = if expected_window > MAX_ACTIVE_PARTICLES as f64 {
        (expected_window / MAX_ACTIVE_PARTICLES as f64).ceil() as i64
    } else {
        1
    };
    let i_start_aligned = (i_start / stride) * stride;

    // Estimate aux emission stride if burst/trail count would exceed MAX_AUX_PARTICLES.
    let aux_per_parent_est = match aux_emit {
        AuxEmitMode::Off => 0.0,
        AuxEmitMode::Continuously => aux_rate * aux_life.min(max_life),
        AuxEmitMode::AtBounce | AuxEmitMode::AtDeath => aux_rate.round().max(0.0),
    };
    let expected_aux_total = (expected_window / stride as f64) * aux_per_parent_est;
    let aux_stride = if expected_aux_total > MAX_AUX_PARTICLES as f64 {
        (expected_aux_total / MAX_AUX_PARTICLES as f64).ceil() as usize
    } else {
        1
    };

    let seed = params.seed;
    let ctx = SimCtx {
        accel: [wind_x, finite_f64(params.gravity, 0.0) + wind_y, wind_z],
        drag,
        time_factor,
        is_bounce: params.physics_model == PhysicsModel::Bounce,
        floor_y: finite_f64(params.floor_y, 320.0),
        bounce_restitution: finite_f64(params.bounce_restitution, 0.65).clamp(0.0, 1.5),
        bounce_random: finite_f64(params.bounce_random, 0.15).clamp(0.0, 1.0),
        bounce_slide: finite_f64(params.bounce_slide, 0.15).clamp(0.0, 1.0),
        turb_affect: finite_f64(params.turbulence_affect, 0.0).max(0.0),
        turb_affect_size: finite_f64(params.turbulence_affect_size, 0.0).clamp(0.0, 1.0),
        turb_freq: finite_f64(params.turbulence_freq, 1.2).max(0.01),
        turb_speed: finite_f64(params.turbulence_speed, 0.8).max(0.0),
        turb_octaves: params.turbulence_octaves.clamp(1, 3),
        turb_fade_in: finite_f64(params.turbulence_fade_in, 0.2).max(0.0),
        spin_amp: finite_f64(params.spin_amplitude, 0.0).max(0.0),
        spin_freq: finite_f64(params.spin_freq, 1.5).max(0.01),
        seed,
        s0: splitmix64(seed ^ 0x243F_6A88_85A3_08D3),
        s1: splitmix64(seed ^ 0x1319_8A2E_0370_7344),
        s2: splitmix64(seed ^ 0xA409_3822_299F_31D0),
    };

    let em_rot_mat = if is_identity_rot(params.emitter_rot_x, params.emitter_rot_y, params.emitter_rot_z) {
        None
    } else {
        Some(euler_xyz_matrix(params.emitter_rot_x, params.emitter_rot_y, params.emitter_rot_z))
    };
    let world_rot_mat = if is_identity_rot(params.world_rot_x, params.world_rot_y, params.world_rot_z) {
        None
    } else {
        Some(euler_xyz_matrix(params.world_rot_x, params.world_rot_y, params.world_rot_z))
    };
    let world_offset = [
        finite_f64(params.world_offset_x, 0.0),
        finite_f64(params.world_offset_y, 0.0),
        finite_f64(params.world_offset_z, 0.0),
    ];

    let layer_w = finite_f64(layer_size[0], w as f64).max(1.0);
    let layer_h = finite_f64(layer_size[1], h as f64).max(1.0);
    let safe_scale = finite_f64(scale, 1.0).max(1e-4);
    let cam = Camera::new(params, layer_w, layer_h, origin, safe_scale);
    let (dir_axis, dir_u, dir_v) = build_direction_basis(params.direction_x, params.direction_y);
    let cos_spread = spread_rad.cos();
    let max_cap = (MAX_SPRITE_RADIUS_PX * safe_scale as f32)
        .min(0.55 * (w.max(h) as f32))
        .max(2.0);
    let max_streak_cap = (MAX_STREAK_LEN_PX * safe_scale).min(w.max(h) as f64);
    let max_smear_cap = (MAX_BLUR_SMEAR_PX * safe_scale).min(w.max(h) as f64);

    let init_cap = MAX_ACTIVE_PARTICLES.min((i_end - i_start_aligned + 1).max(0) as usize)
        + if aux_active { 512 } else { 0 };
    let mut out = Vec::with_capacity(init_cap);
    let mut traj_buf: Vec<(f64, [f64; 3], [f64; 3])> = Vec::new();
    let mut main_count = 0usize;
    let mut aux_count = 0usize;
    let need_traj = aux_active && aux_emit == AuxEmitMode::Continuously && ctx.needs_stepping();

    let mut i = i_start_aligned;
    while i <= i_end {
        if main_count >= MAX_ACTIVE_PARTICLES && (!aux_active || aux_count >= MAX_AUX_PARTICLES) {
            break;
        }
        let idx = i as u64;
        i += stride;

        let u_jitter = hash_u01(seed, idx, 0x001);
        let birth_sim = (idx as f64 + u_jitter) / rate;
        let tau = t_sim - birth_sim;
        if tau < 0.0 {
            continue;
        }

        let u_life = hash_u01(seed, idx, 0x002);
        let life = (life_base * (1.0 + life_rand * (u_life - 0.5))).max(0.02);
        let main_alive = tau < life;
        let aux_window_alive = aux_active && tau < life + aux_life;
        if !main_alive && !aux_window_alive {
            continue;
        }
        // Skip stepping dead parents if AtDeath won't even be visible or AtBounce has no aux room.
        if !main_alive && aux_count >= MAX_AUX_PARTICLES {
            continue;
        }

        let (local_offset, p0) =
            sample_emitter_offset_and_pos(params, seed, idx, em_rot_mat.as_ref());
        let u_vel = hash_u01(seed, idx, 0x201);
        let speed = vel_base * (1.0 + vel_rand * (u_vel * 2.0 - 1.0)).max(0.0);
        let dir = sample_direction(
            params.direction_mode,
            local_offset,
            dir_axis,
            dir_u,
            dir_v,
            cos_spread,
            spread_rad,
            seed,
            idx,
            em_rot_mat.as_ref(),
        );
        let v0 = [speed * dir[0], speed * dir[1], speed * dir[2]];

        let sim_tau = tau.min(life);
        let age_u = (sim_tau / life).clamp(0.0, 1.0);
        let color_u = match params.color_mode {
            ColorMode::OverLife => age_u as f32,
            ColorMode::RandomFromGradient => hash_u01(seed, idx, 0x005) as f32,
            ColorMode::FixedAtBirth => (birth_sim * 0.35).rem_euclid(1.0) as f32,
        };
        let parent_col = sample_particle_color(params, color_u);

        let step_out = ctx.step_particle(
            idx,
            birth_sim,
            p0,
            v0,
            sim_tau,
            if need_traj { Some(&mut traj_buf) } else { None },
        );

        // Emit main particle
        if main_alive && main_count < MAX_ACTIVE_PARTICLES && base_opacity > 0.0 {
            let opacity_mul = match params.opacity_curve_lut {
                Some(ref lut) => sample_lut65(lut, age_u),
                None => eval_opacity_curve(params.opacity_over_life, age_u),
            };
            let op_jit = (1.0 - op_rand * hash_u01(seed, idx, 0x004)).clamp(0.0, 1.0);
            let p_alpha = (base_opacity * op_jit * opacity_mul * parent_col[3] as f64) as f32;

            let u_size = hash_u01(seed, idx, 0x003);
            let size_curve = match params.size_curve_lut {
                Some(ref lut) => sample_lut65(lut, age_u),
                None => eval_size_curve(params.size_over_life, age_u),
            };
            let size_mult = (1.0 + size_rand * (u_size * 2.0 - 1.0)).max(0.12);
            let diam_layer = base_size * size_mult * size_curve * step_out.turb_size_mul;

            if p_alpha > 1e-4 && diam_layer > 0.02 {
                let u_rot = hash_u01(seed, idx, 0x301);
                let rot_rad = (params.rotation
                    + (u_rot - 0.5) * 360.0 * params.rotation_random
                    + tau * params.rotation_speed)
                    .to_radians();

                push_projected(
                    &mut out,
                    params,
                    &cam,
                    w,
                    h,
                    safe_scale,
                    max_cap,
                    max_streak_cap,
                    max_smear_cap,
                    world_offset,
                    world_rot_mat.as_ref(),
                    params.particle_type,
                    step_out.pos,
                    step_out.vel_render,
                    tau,
                    diam_layer,
                    p_alpha,
                    [parent_col[0], parent_col[1], parent_col[2]],
                    rot_rad,
                    true,
                );
                main_count += 1;
            }
        }

        // Emit Auxiliary System particles
        if aux_active && aux_count < MAX_AUX_PARTICLES {
            let aux_rgb = [
                aux_base_col[0] + (parent_col[0] - aux_base_col[0]) * aux_color_mix,
                aux_base_col[1] + (parent_col[1] - aux_base_col[1]) * aux_color_mix,
                aux_base_col[2] + (parent_col[2] - aux_base_col[2]) * aux_color_mix,
            ];

            match aux_emit {
                AuxEmitMode::Off => {}
                AuxEmitMode::Continuously => {
                    let t_lo = (tau - aux_life).max(0.0);
                    let t_hi = tau.min(life);
                    if t_hi > t_lo {
                        let j0 = (t_lo * aux_rate).floor() as usize;
                        let j1 = (t_hi * aux_rate).floor() as usize;
                        let mut j = (j0 / aux_stride) * aux_stride;
                        while j <= j1 && aux_count < MAX_AUX_PARTICLES {
                            let aux_seed = idx.wrapping_mul(0x9E37_79B1).wrapping_add(j as u64 ^ 0xA001);
                            let t_emit = (j as f64 + hash_u01(seed, aux_seed, 0x601)) / aux_rate;
                            j += aux_stride;
                            if t_emit < t_lo || t_emit > t_hi {
                                continue;
                            }
                            let aux_tau = tau - t_emit;
                            if aux_tau < 0.0 || aux_tau >= aux_life {
                                continue;
                            }
                            let (ep, ev) = if need_traj {
                                sample_traj(&traj_buf, t_emit)
                            } else {
                                analytic_state(p0, v0, ctx.accel, drag, t_emit * time_factor)
                            };
                            let u1 = hash_u01(seed, aux_seed, 0x602);
                            let u2 = hash_u01(seed, aux_seed, 0x603);
                            let ct = 1.0 - 2.0 * u1;
                            let st = (1.0 - ct * ct).max(0.0).sqrt();
                            let ph = 2.0 * PI * u2;
                            let av0 = [
                                ev[0] * 0.25 + aux_vel * st * ph.cos(),
                                ev[1] * 0.25 + aux_vel * ct,
                                ev[2] * 0.25 + aux_vel * st * ph.sin(),
                            ];
                            let (ap, av) = analytic_state(ep, av0, aux_accel, drag, aux_tau * time_factor);
                            let au = (aux_tau / aux_life).clamp(0.0, 1.0) as f32;
                            let aa = (aux_opacity
                                * (smoothstep(0.0, 0.08, au) * (1.0 - au).powf(1.35)) as f64)
                                as f32;
                            let ad = aux_size * (1.0 - 0.55 * au as f64);
                            push_projected(
                                &mut out,
                                params,
                                &cam,
                                w,
                                h,
                                safe_scale,
                                max_cap,
                                max_streak_cap,
                                max_smear_cap,
                                world_offset,
                                world_rot_mat.as_ref(),
                                ParticleType::SoftGlowSphere,
                                ap,
                                av,
                                aux_tau,
                                ad,
                                aa,
                                aux_rgb,
                                0.0,
                                false,
                            );
                            aux_count += 1;
                        }
                    }
                }
                AuxEmitMode::AtBounce => {
                    if let Some((bounce_sim_t, bp, bv)) = step_out.first_bounce {
                        let aux_tau = t_sim - bounce_sim_t;
                        if aux_tau >= 0.0 && aux_tau < aux_life {
                            let burst_n = aux_rate.round().clamp(0.0, 128.0) as usize;
                            let mut j = 0usize;
                            while j < burst_n && aux_count < MAX_AUX_PARTICLES {
                                let aux_seed = idx.wrapping_mul(0xBF58_476D).wrapping_add(j as u64 ^ 0xB002);
                                j += aux_stride;
                                let u1 = hash_u01(seed, aux_seed, 0x611);
                                let u2 = hash_u01(seed, aux_seed, 0x612);
                                let u3 = hash_u01(seed, aux_seed, 0x613);
                                // Upward hemisphere splash (-Y) from bounce plane.
                                let ct = u1;
                                let st = (1.0 - ct * ct).max(0.0).sqrt();
                                let ph = 2.0 * PI * u2;
                                let spd = aux_vel.max(40.0) * (0.45 + 0.9 * u3);
                                let av0 = [
                                    bv[0] * 0.35 + spd * st * ph.cos(),
                                    -spd * ct.max(0.15) + bv[1] * 0.25,
                                    bv[2] * 0.35 + spd * st * ph.sin(),
                                ];
                                let (mut ap, av) =
                                    analytic_state(bp, av0, aux_accel, drag, aux_tau * time_factor);
                                if ap[1] > ctx.floor_y {
                                    ap[1] = ctx.floor_y;
                                }
                                let au = (aux_tau / aux_life).clamp(0.0, 1.0) as f32;
                                let aa = (aux_opacity
                                    * (smoothstep(0.0, 0.05, au) * (1.0 - au).powf(1.25)) as f64)
                                    as f32;
                                let ad = aux_size * (1.0 - 0.45 * au as f64);
                                push_projected(
                                    &mut out,
                                    params,
                                    &cam,
                                    w,
                                    h,
                                    safe_scale,
                                    max_cap,
                                    max_streak_cap,
                                    max_smear_cap,
                                    world_offset,
                                    world_rot_mat.as_ref(),
                                    ParticleType::SoftGlowSphere,
                                    ap,
                                    av,
                                    aux_tau,
                                    ad,
                                    aa,
                                    aux_rgb,
                                    0.0,
                                    false,
                                );
                                aux_count += 1;
                            }
                        }
                    }
                }
                AuxEmitMode::AtDeath => {
                    if !main_alive {
                        let aux_tau = tau - life;
                        if aux_tau >= 0.0 && aux_tau < aux_life {
                            let burst_n = aux_rate.round().clamp(0.0, 128.0) as usize;
                            let mut j = 0usize;
                            while j < burst_n && aux_count < MAX_AUX_PARTICLES {
                                let aux_seed = idx.wrapping_mul(0x94D0_49BB).wrapping_add(j as u64 ^ 0xD003);
                                j += aux_stride;
                                let u1 = hash_u01(seed, aux_seed, 0x621);
                                let u2 = hash_u01(seed, aux_seed, 0x622);
                                let u3 = hash_u01(seed, aux_seed, 0x623);
                                let ct = 1.0 - 2.0 * u1;
                                let st = (1.0 - ct * ct).max(0.0).sqrt();
                                let ph = 2.0 * PI * u2;
                                let spd = aux_vel.max(30.0) * (0.4 + 0.9 * u3);
                                let av0 = [
                                    step_out.vel[0] * 0.2 + spd * st * ph.cos(),
                                    step_out.vel[1] * 0.2 + spd * ct,
                                    step_out.vel[2] * 0.2 + spd * st * ph.sin(),
                                ];
                                let (ap, av) = analytic_state(
                                    step_out.pos,
                                    av0,
                                    aux_accel,
                                    drag,
                                    aux_tau * time_factor,
                                );
                                let au = (aux_tau / aux_life).clamp(0.0, 1.0) as f32;
                                let aa = (aux_opacity
                                    * (smoothstep(0.0, 0.06, au) * (1.0 - au).powf(1.3)) as f64)
                                    as f32;
                                let ad = aux_size * (1.0 - 0.5 * au as f64);
                                push_projected(
                                    &mut out,
                                    params,
                                    &cam,
                                    w,
                                    h,
                                    safe_scale,
                                    max_cap,
                                    max_streak_cap,
                                    max_smear_cap,
                                    world_offset,
                                    world_rot_mat.as_ref(),
                                    ParticleType::SoftGlowSphere,
                                    ap,
                                    av,
                                    aux_tau,
                                    ad,
                                    aa,
                                    aux_rgb,
                                    0.0,
                                    false,
                                );
                                aux_count += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    // Back-to-front depth sort (largest camera Z drawn first).
    out.sort_unstable_by(|a, b| {
        b.depth
            .partial_cmp(&a.depth)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    out
}

// ---------------------------------------------------------------------------
// Analytical particle shape coverage evaluators
// ---------------------------------------------------------------------------

#[inline]
fn eval_soft_glow(lx: f32, ly: f32, r_eff: f32, blur_ratio: f32, feather: f32) -> f32 {
    let d2 = (lx * lx + ly * ly) / (r_eff * r_eff);
    if d2 >= 1.0 {
        return 0.0;
    }
    let d = d2.sqrt();
    // k ranges from ~10.0 (crisp glowing sphere at feather=0) to ~4.2 (wide soft halo at feather=1).
    let k = 9.5 - 5.3 * feather;
    let e_end = (-k).exp();
    let inv_norm = 1.0 / (1.0 - e_end);
    let glow = (((-k * d2).exp() - e_end) * inv_norm).max(0.0);
    let core = (1.0 - d).max(0.0).powi(4) * (0.42 + 0.25 * (1.0 - feather));
    let mut sharp = (glow + core).min(1.0);
    if feather < 0.35 {
        let crisp_w = (1.0 - feather / 0.35).clamp(0.0, 1.0) * 0.65;
        let disc = smoothstep(0.62, 0.50 + 0.08 * feather, d);
        sharp = sharp * (1.0 - crisp_w) + disc.max(sharp) * crisp_w;
    }

    if blur_ratio <= 0.02 {
        return sharp;
    }
    let bokeh_fill = smoothstep(1.0, 0.72, d) * 0.72;
    let bokeh_ring = smoothstep(0.60, 0.88, d) * smoothstep(1.0, 0.88, d) * 0.32;
    let bokeh = (bokeh_fill + bokeh_ring).clamp(0.0, 1.0);
    sharp + (bokeh - sharp) * blur_ratio
}

#[inline]
fn eval_hard_circle(lx: f32, ly: f32, r_eff: f32, blur_ratio: f32, feather: f32) -> f32 {
    let d = (lx * lx + ly * ly).sqrt() / r_eff;
    if d >= 1.0 {
        return 0.0;
    }
    let aa = (1.5 / r_eff).max(0.03);
    let edge = aa.max(feather * 0.78).max(blur_ratio * 0.58);
    let fill = smoothstep(1.0, (1.0 - edge).max(0.0), d);
    if blur_ratio > 0.05 {
        let ring = smoothstep(0.62, 0.90, d) * smoothstep(1.0, 0.90, d) * blur_ratio * 0.28;
        (fill * (1.0 - blur_ratio * 0.22) + ring).clamp(0.0, 1.0)
    } else {
        fill
    }
}

#[inline]
fn eval_starburst(lx: f32, ly: f32, r_eff: f32, blur_ratio: f32, cos_r: f32, sin_r: f32) -> f32 {
    let inv_r = 1.0 / r_eff;
    let nx = lx * inv_r;
    let ny = ly * inv_r;
    let d2 = nx * nx + ny * ny;
    if d2 >= 1.0 {
        return 0.0;
    }
    let d = d2.sqrt();
    let rx = nx * cos_r + ny * sin_r;
    let ry = -nx * sin_r + ny * cos_r;

    let w_spike = 0.075 + 0.16 * blur_ratio;
    let inv_w2 = 1.0 / (w_spike * w_spike);
    let s_h = (-ry * ry * inv_w2).exp() * (1.0 - rx.abs()).max(0.0).powi(2);
    let s_v = (-rx * rx * inv_w2).exp() * (1.0 - ry.abs()).max(0.0).powi(2);

    const INV_SQRT2: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let dx = (rx + ry) * INV_SQRT2;
    let dy = (ry - rx) * INV_SQRT2;
    let s_d1 = (-dy * dy * inv_w2 * 1.4).exp() * (1.0 - dx.abs() * 1.35).max(0.0).powi(2) * 0.55;
    let s_d2 = (-dx * dx * inv_w2 * 1.4).exp() * (1.0 - dy.abs() * 1.35).max(0.0).powi(2) * 0.55;

    let core = (-d2 * 16.0).exp();
    let window = (1.0 - d2).max(0.0);
    let sharp = (core + (s_h + s_v + s_d1 + s_d2) * window).min(1.0);
    if blur_ratio <= 0.05 {
        return sharp;
    }
    let bokeh = smoothstep(1.0, 0.72, d) * 0.78;
    sharp + (bokeh - sharp) * (blur_ratio * 0.85)
}

#[inline]
fn eval_motion_streak(
    lx: f32,
    ly: f32,
    ux: f32,
    uy: f32,
    half_len: f32,
    width: f32,
) -> f32 {
    let rx = lx * ux + ly * uy;
    let ry = -lx * uy + ly * ux;
    let clamped_x = rx.clamp(-half_len, half_len);
    let dx = rx - clamped_x;
    let dist2 = dx * dx + ry * ry;
    let inv_w2 = 1.0 / (width * width).max(0.25);
    let norm_d2 = dist2 * inv_w2;
    if norm_d2 >= 2.1 {
        return 0.0;
    }
    let radial = ((-norm_d2 * 3.0).exp() - (-6.3_f32).exp()).max(0.0);
    let t_head = if half_len > 1e-3 {
        0.5 * (clamped_x / half_len + 1.0)
    } else {
        1.0
    };
    let tail_fade = 0.08 + 0.92 * t_head.powf(0.85);
    (radial * tail_fade * 1.04).clamp(0.0, 1.0)
}

#[inline]
fn eval_polygon(lx: f32, ly: f32, r_eff: f32, blur_ratio: f32, cos_r: f32, sin_r: f32) -> f32 {
    let inv_r = 1.0 / r_eff;
    let nx = lx * inv_r;
    let ny = ly * inv_r;
    let rad = (nx * nx + ny * ny).sqrt();
    if rad >= 1.0 {
        return 0.0;
    }
    let rx = nx * cos_r + ny * sin_r;
    let ry = -nx * sin_r + ny * cos_r;
    let angle = ry.atan2(rx);
    const SECTOR: f32 = std::f32::consts::PI / 3.0;
    const TWO_SECTOR: f32 = 2.0 * SECTOR;
    let a = (angle + SECTOR).rem_euclid(TWO_SECTOR) - SECTOR;
    const APOTHEM: f32 = 0.866_025_4;
    let d_poly = rad * a.cos() / APOTHEM;
    if d_poly >= 1.0 {
        return 0.0;
    }
    let aa = (1.6 / r_eff).max(0.035);
    let edge = aa.max(blur_ratio * 0.52);
    let fill = smoothstep(1.0, (1.0 - edge).max(0.0), d_poly);
    let sheen = 0.82 + 0.18 * (0.5 - 0.5 * rx + 0.35 * ry).clamp(0.0, 1.0);
    (fill * sheen).clamp(0.0, 1.0)
}

#[inline]
fn eval_cloudlet(
    lx: f32,
    ly: f32,
    r_eff: f32,
    blur_ratio: f32,
    cos_r: f32,
    sin_r: f32,
    feather: f32,
) -> f32 {
    let inv_r = 1.0 / r_eff;
    let nx = lx * inv_r;
    let ny = ly * inv_r;
    let d2 = nx * nx + ny * ny;
    if d2 >= 1.0 {
        return 0.0;
    }
    let rx = nx * cos_r + ny * sin_r;
    let ry = -nx * sin_r + ny * cos_r;

    // 5-lobe asymmetric soft puff silhouette.
    const LOBES: [(f32, f32, f32, f32); 5] = [
        (0.00, 0.00, 0.54, 0.56),
        (0.32, -0.14, 0.42, 0.44),
        (-0.30, 0.15, 0.44, 0.46),
        (-0.18, -0.27, 0.38, 0.40),
        (0.22, 0.26, 0.36, 0.38),
    ];
    let softness = 0.28 + 0.72 * feather.max(blur_ratio * 0.7);
    let mut sum = 0.0f32;
    for (cx, cy, rad, wt) in LOBES {
        let dx = rx - cx;
        let dy = ry - cy;
        let ld = (dx * dx + dy * dy).sqrt() / rad;
        if ld < 1.0 {
            let puff = smoothstep(1.0, (1.0 - softness).max(0.0), ld);
            sum += puff * wt;
        }
    }
    let window = (1.0 - d2).max(0.0).powf(1.25);
    (sum * window * 1.12).clamp(0.0, 1.0)
}

#[inline]
fn eval_shape_cov(p: &ProjectedParticle, lx: f32, ly: f32, feather: f32) -> f32 {
    match p.shape {
        ParticleType::SoftGlowSphere => eval_soft_glow(lx, ly, p.r_eff, p.blur_ratio, feather),
        ParticleType::HardCircle => eval_hard_circle(lx, ly, p.r_eff, p.blur_ratio, feather),
        ParticleType::Starburst => eval_starburst(lx, ly, p.r_eff, p.blur_ratio, p.dir_x, p.dir_y),
        ParticleType::MotionStreak => {
            eval_motion_streak(lx, ly, p.dir_x, p.dir_y, p.streak_half_len, p.streak_width)
        }
        ParticleType::Polygon => eval_polygon(lx, ly, p.r_eff, p.blur_ratio, p.dir_x, p.dir_y),
        ParticleType::Cloudlet => {
            eval_cloudlet(lx, ly, p.r_eff, p.blur_ratio, p.dir_x, p.dir_y, feather)
        }
    }
}

#[inline]
fn blend_pixel(dst: &mut [f32; 4], rgb: [f32; 3], pa: f32, mode: BlendMode) {
    if pa <= 1e-6 {
        return;
    }
    match mode {
        BlendMode::Add => {
            let sr = rgb[0] * pa;
            let sg = rgb[1] * pa;
            let sb = rgb[2] * pa;
            dst[0] += sr;
            dst[1] += sg;
            dst[2] += sb;
            let eff_a = sr.max(sg).max(sb).clamp(0.0, 1.0);
            dst[3] = (dst[3] + eff_a - dst[3] * eff_a).clamp(0.0, 1.0);
        }
        BlendMode::Screen => {
            let sr = rgb[0] * pa;
            let sg = rgb[1] * pa;
            let sb = rgb[2] * pa;
            dst[0] = dst[0] + sr - dst[0].clamp(0.0, 1.0) * sr.clamp(0.0, 1.0);
            dst[1] = dst[1] + sg - dst[1].clamp(0.0, 1.0) * sg.clamp(0.0, 1.0);
            dst[2] = dst[2] + sb - dst[2].clamp(0.0, 1.0) * sb.clamp(0.0, 1.0);
            dst[3] = (dst[3] + pa - dst[3] * pa).clamp(0.0, 1.0);
        }
        BlendMode::Normal => {
            let inv_a = 1.0 - pa;
            dst[0] = dst[0] * inv_a + rgb[0] * pa;
            dst[1] = dst[1] * inv_a + rgb[1] * pa;
            dst[2] = dst[2] * inv_a + rgb[2] * pa;
            dst[3] = (dst[3] * inv_a + pa).clamp(0.0, 1.0);
        }
    }
}

/// Renders `mos_particular` in place onto premultiplied RGBA `f32` buffer `buf`.
pub fn render(
    buf: &mut [f32],
    w: usize,
    h: usize,
    origin: [f64; 2],
    layer_size: [f64; 2],
    scale: f64,
    time: f64,
    params: &Params,
) -> Result<(), String> {
    let needed = w
        .checked_mul(h)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "frame dimensions overflow".to_owned())?;
    if buf.len() < needed {
        return Err(format!(
            "buffer too small: got {} floats, expected at least {}",
            buf.len(),
            needed
        ));
    }
    if w == 0 || h == 0 {
        return Ok(());
    }

    let mix = finite_f64(params.mix, 1.0).clamp(0.0, 1.0) as f32;
    if mix == 0.0 {
        return Ok(());
    }

    let particles = simulate_and_project(params, time, w, h, origin, layer_size, scale);
    let blend_mode = params.blend_mode;
    let render_on_transparent = params.render_on_transparent;
    let feather = finite_f64(params.sphere_feather, 0.5).clamp(0.0, 1.0) as f32;
    let shading = ShadingRig::from_params(params);

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(16);
    let num_bands = if w * h >= 64 * 64 && !particles.is_empty() {
        (threads * 2).min(h).max(1)
    } else if w * h >= 128 * 128 && render_on_transparent {
        threads.min(h).max(1)
    } else {
        1
    };
    let rows_per_band = (h + num_bands - 1) / num_bands;
    let actual_bands = (h + rows_per_band - 1) / rows_per_band;

    let mut band_lists: Vec<Vec<u32>> = vec![Vec::new(); actual_bands];
    for (p_idx, p) in particles.iter().enumerate() {
        let b0 = (p.y0 as usize) / rows_per_band;
        let b1 = ((p.y1 as usize).saturating_sub(1)) / rows_per_band;
        for b in b0..=b1.min(actual_bands - 1) {
            band_lists[b].push(p_idx as u32);
        }
    }

    let band_stride = rows_per_band * w * 4;
    let active_buf = &mut buf[..needed];

    std::thread::scope(|scope| {
        for (band_idx, band_slice) in active_buf.chunks_mut(band_stride).enumerate() {
            let by0 = band_idx * rows_per_band;
            let band_h = band_slice.len() / (w * 4);
            let by1 = by0 + band_h;
            let plist = &band_lists[band_idx];
            let all_particles = &particles;

            scope.spawn(move || {
                render_band(
                    band_slice,
                    w,
                    by0,
                    by1,
                    plist,
                    all_particles,
                    blend_mode,
                    render_on_transparent,
                    mix,
                    feather,
                    shading,
                );
            });
        }
    });

    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn render_band(
    band_buf: &mut [f32],
    w: usize,
    by0: usize,
    by1: usize,
    plist: &[u32],
    particles: &[ProjectedParticle],
    _blend_mode: BlendMode,
    render_on_transparent: bool,
    mix: f32,
    _feather: f32,
    shading: ShadingRig,
) {
    let band_h = by1 - by0;
    let npix = w * band_h;

    if plist.is_empty() {
        if render_on_transparent {
            let inv_mix = 1.0 - mix;
            for px in band_buf.chunks_exact_mut(4) {
                for c in 0..3 {
                    px[c] = finite_f32(px[c]) * inv_mix;
                }
                px[3] = (finite_f32(px[3]) * inv_mix).clamp(0.0, 1.0);
            }
        } else {
            for px in band_buf.chunks_exact_mut(4) {
                for c in 0..3 {
                    px[c] = finite_f32(px[c]);
                }
                px[3] = finite_f32(px[3]).clamp(0.0, 1.0);
            }
        }
        return;
    }

    let need_orig = mix < 1.0;
    let mut work: Vec<f32> = if render_on_transparent {
        vec![0.0f32; npix * 4]
    } else {
        let mut tmp = vec![0.0f32; npix * 4];
        for (dst, src) in tmp.chunks_exact_mut(4).zip(band_buf.chunks_exact(4)) {
            dst[0] = finite_f32(src[0]);
            dst[1] = finite_f32(src[1]);
            dst[2] = finite_f32(src[2]);
            dst[3] = finite_f32(src[3]).clamp(0.0, 1.0);
        }
        tmp
    };

    for &p_idx in plist {
        let p = &particles[p_idx as usize];
        let py0 = (p.y0 as usize).max(by0);
        let py1 = (p.y1 as usize).min(by1);
        let px0 = p.x0 as usize;
        let px1 = (p.x1 as usize).min(w);
        let shade_this = shading.enabled
            && matches!(
                p.shape,
                ParticleType::SoftGlowSphere
                    | ParticleType::HardCircle
                    | ParticleType::Polygon
                    | ParticleType::Cloudlet
            );
        let is_cloud = p.shape == ParticleType::Cloudlet;
        let feather = p.feather;
        let blend_mode = p.blend_mode;

        for y in py0..py1 {
            let ly = (y as f32 + 0.5) - p.sy;
            let row_off = (y - by0) * w * 4;
            for x in px0..px1 {
                let lx = (x as f32 + 0.5) - p.sx;
                let (cov, rgb) = if p.mb_samples <= 1 {
                    let c = eval_shape_cov(p, lx, ly, feather);
                    if c <= 1e-5 {
                        continue;
                    }
                    let col = if shade_this {
                        shading.shade(p.rgb, lx, ly, p.r_eff, is_cloud)
                    } else {
                        p.rgb
                    };
                    (c, col)
                } else {
                    let n = p.mb_samples as usize;
                    let inv_n = 1.0 / n as f32;
                    let denom = (n - 1).max(1) as f32;
                    let mut c_sum = 0.0f32;
                    let mut slx_acc = 0.0f32;
                    let mut sly_acc = 0.0f32;
                    for s in 0..n {
                        let t = s as f32 / denom;
                        let slx = lx + p.mb_dx * t;
                        let sly = ly + p.mb_dy * t;
                        let c = eval_shape_cov(p, slx, sly, feather);
                        if c > 1e-5 {
                            c_sum += c;
                            slx_acc += slx * c;
                            sly_acc += sly * c;
                        }
                    }
                    if c_sum <= 1e-5 {
                        continue;
                    }
                    let col = if shade_this {
                        shading.shade(p.rgb, slx_acc / c_sum, sly_acc / c_sum, p.r_eff, is_cloud)
                    } else {
                        p.rgb
                    };
                    (c_sum * inv_n, col)
                };

                let pa = (p.alpha * cov).clamp(0.0, 1.0);
                let idx = row_off + x * 4;
                let mut dst = [work[idx], work[idx + 1], work[idx + 2], work[idx + 3]];
                blend_pixel(&mut dst, rgb, pa, blend_mode);
                work[idx] = dst[0];
                work[idx + 1] = dst[1];
                work[idx + 2] = dst[2];
                work[idx + 3] = dst[3];
            }
        }
    }

    let inv_mix = 1.0 - mix;
    for (dst, src) in band_buf.chunks_exact_mut(4).zip(work.chunks_exact(4)) {
        let mut r = finite_f32(src[0]);
        let mut g = finite_f32(src[1]);
        let mut b = finite_f32(src[2]);
        let mut a = finite_f32(src[3]).clamp(0.0, 1.0);

        let max_c = r.max(g).max(b);
        if max_c > 1e-6 && a < max_c.min(1.0) && (render_on_transparent || a < 1e-4) {
            a = max_c.clamp(0.0, 1.0);
        }

        if need_orig {
            let or = finite_f32(dst[0]);
            let og = finite_f32(dst[1]);
            let ob = finite_f32(dst[2]);
            let oa = finite_f32(dst[3]).clamp(0.0, 1.0);
            r = or * inv_mix + r * mix;
            g = og * inv_mix + g * mix;
            b = ob * inv_mix + b * mix;
            a = (oa * inv_mix + a * mix).clamp(0.0, 1.0);
        }

        dst[0] = finite_f32(r);
        dst[1] = finite_f32(g);
        dst[2] = finite_f32(b);
        dst[3] = finite_f32(a).clamp(0.0, 1.0);
    }
}

/// Hard cap on total merged sprites across all Primary + Sub-Systems for smooth Studio playback.
pub const MAX_MULTI_SPRITES: usize = 8000;

struct ParentParticleEvent {
    idx: u64,
    birth_sim: f64,
    life: f64,
    alive: bool,
    rgb: [f32; 3],
    diam_layer: f64,
    traj: Vec<(f64, [f64; 3], [f64; 3])>,
    first_bounce: Option<(f64, [f64; 3], [f64; 3])>,
    death_state: Option<([f64; 3], [f64; 3])>,
}

fn build_sim_ctx(params: &Params) -> SimCtx {
    let seed = params.seed;
    let wind_x = finite_f64(params.wind_x, 0.0);
    let wind_y = finite_f64(params.wind_y, 0.0);
    let wind_z = finite_f64(params.wind_z, 0.0);
    SimCtx {
        accel: [wind_x, finite_f64(params.gravity, 0.0) + wind_y, wind_z],
        drag: finite_f64(params.air_resistance, 0.0).max(0.0),
        time_factor: finite_f64(params.physics_time_factor, 1.0).clamp(0.0, 4.0),
        is_bounce: params.physics_model == PhysicsModel::Bounce,
        floor_y: finite_f64(params.floor_y, 320.0),
        bounce_restitution: finite_f64(params.bounce_restitution, 0.65).clamp(0.0, 1.5),
        bounce_random: finite_f64(params.bounce_random, 0.15).clamp(0.0, 1.0),
        bounce_slide: finite_f64(params.bounce_slide, 0.15).clamp(0.0, 1.0),
        turb_affect: finite_f64(params.turbulence_affect, 0.0).max(0.0),
        turb_affect_size: finite_f64(params.turbulence_affect_size, 0.0).clamp(0.0, 1.0),
        turb_freq: finite_f64(params.turbulence_freq, 1.2).max(0.01),
        turb_speed: finite_f64(params.turbulence_speed, 0.8).max(0.0),
        turb_octaves: params.turbulence_octaves.clamp(1, 3),
        turb_fade_in: finite_f64(params.turbulence_fade_in, 0.2).max(0.0),
        spin_amp: finite_f64(params.spin_amplitude, 0.0).max(0.0),
        spin_freq: finite_f64(params.spin_freq, 1.5).max(0.0),
        seed,
        s0: splitmix64(seed ^ 0xA17B_1234_9E37_79B9),
        s1: splitmix64(seed ^ 0xC2B2_AE3D_27D4_EB4F),
        s2: splitmix64(seed ^ 0x1656_67B1_9E37_79F9),
    }
}

#[allow(clippy::too_many_arguments)]
fn simulate_primary_node(
    params: &Params,
    time: f64,
    cam: &Camera,
    w: usize,
    h: usize,
    safe_scale: f64,
    max_cap: f32,
    max_streak_cap: f64,
    max_smear_cap: f64,
    world_offset: [f64; 3],
    world_rot: Option<&[[f64; 3]; 3]>,
    emit_sprites: bool,
    record_events: bool,
    child_scan_extra: f64,
    out_sprites: &mut Vec<ProjectedParticle>,
) -> Vec<ParentParticleEvent> {
    let mut events = Vec::new();
    let rate = finite_f64(params.particles_per_sec, 0.0).max(0.0);
    let life_base = finite_f64(params.life_sec, 1.0).max(0.02);
    let life_rand = finite_f64(params.life_random, 0.0).clamp(0.0, 1.0);
    let pre_run = finite_f64(params.pre_run_sec, 0.0).max(0.0);
    let base_opacity = finite_f64(params.opacity, 1.0).clamp(0.0, 1.0);
    let op_rand = finite_f64(params.opacity_random, 0.0).clamp(0.0, 1.0);
    let base_size = finite_f64(params.size, 10.0).max(0.1);
    let size_rand = finite_f64(params.size_random, 0.0).clamp(0.0, 1.0);
    let vel_base = finite_f64(params.velocity, 0.0).max(0.0);
    let vel_rand = finite_f64(params.velocity_random, 0.0).clamp(0.0, 1.0);
    let spread_rad = finite_f64(params.spread_angle, 180.0)
        .clamp(0.0, 180.0)
        .to_radians();

    if rate <= 0.0 || (!record_events && base_opacity <= 0.0) {
        return events;
    }

    let t_sim = time + pre_run;
    if t_sim <= 0.0 {
        return events;
    }

    let max_life = life_base * (1.0 + 0.5 * life_rand);
    let scan_back = max_life + child_scan_extra;
    let i_end_f = (t_sim * rate).floor();
    if i_end_f < 0.0 {
        return events;
    }
    let i_end = i_end_f.min((i64::MAX / 2) as f64) as i64;
    let i_start_f = ((t_sim - scan_back) * rate).floor().max(0.0);
    let i_start = (i_start_f as i64 - 1).max(0);

    let per_sys_cap = 2600.0;
    let expected_window = (max_life * rate).ceil().max(1.0);
    let stride = if expected_window > per_sys_cap {
        (expected_window / per_sys_cap).ceil() as i64
    } else {
        1
    };
    let i_start_aligned = (i_start / stride) * stride;

    let seed = params.seed;
    let ctx = build_sim_ctx(params);
    let dir_basis = build_direction_basis(
        finite_f64(params.direction_x, 0.0),
        finite_f64(params.direction_y, 0.0),
    );
    let emit_rot = if is_identity_rot(
        params.emitter_rot_x,
        params.emitter_rot_y,
        params.emitter_rot_z,
    ) {
        None
    } else {
        Some(euler_xyz_matrix(
            finite_f64(params.emitter_rot_x, 0.0),
            finite_f64(params.emitter_rot_y, 0.0),
            finite_f64(params.emitter_rot_z, 0.0),
        ))
    };
    let ex_base = finite_f64(params.emitter_pos[0], 0.0);
    let ey_base = finite_f64(params.emitter_pos[1], 0.0);
    let ez_base = finite_f64(params.emitter_pos[2], 0.0);
    let _emitter_center = [ex_base, ey_base, ez_base];
    let _size_xyz = [
        finite_f64(params.emitter_size_x, 0.0).max(0.0),
        finite_f64(params.emitter_size_y, 0.0).max(0.0),
        finite_f64(params.emitter_size_z, 0.0).max(0.0),
    ];
    let rot_base = finite_f64(params.rotation, 0.0);
    let rot_rand = finite_f64(params.rotation_random, 0.0).clamp(0.0, 1.0);
    let rot_spd = finite_f64(params.rotation_speed, 0.0);
    let mut traj_buf: Vec<(f64, [f64; 3], [f64; 3])> = Vec::with_capacity(48);

    let mut idx_i64 = i_start_aligned;
    while idx_i64 <= i_end {
        if out_sprites.len() >= MAX_MULTI_SPRITES && !record_events {
            break;
        }
        let idx = idx_i64 as u64;
        let jitter = (hash_u01(seed, idx, 1) - 0.5) * 0.96;
        let birth_sim = (idx_i64 as f64 + 0.5 + jitter) / rate;
        if birth_sim >= 0.0 && birth_sim <= t_sim {
            let age = t_sim - birth_sim;
            let life = (life_base * (1.0 + life_rand * (hash_u01(seed, idx, 2) - 0.5))).max(0.02);
            let alive = age <= life;
            if alive || record_events {
                let u_life = (age / life).clamp(0.0, 1.0);
                let (local_off, p0) = sample_emitter_offset_and_pos(
                    params,
                    seed,
                    idx,
                    emit_rot.as_ref(),
                );
                let speed =
                    (vel_base * (1.0 + vel_rand * (hash_u01(seed, idx, 6) - 0.5) * 2.0)).max(0.0);
                let dir = sample_direction(
                    params.direction_mode,
                    local_off,
                    dir_basis.0,
                    dir_basis.1,
                    dir_basis.2,
                    spread_rad.cos(),
                    spread_rad,
                    seed,
                    idx,
                    emit_rot.as_ref(),
                );
                let v0 = [dir[0] * speed, dir[1] * speed, dir[2] * speed];

                let size_mul =
                    (1.0 + size_rand * (hash_u01(seed, idx, 9) - 0.5) * 2.0).max(0.05);
                let curve_sz = match params.size_curve_lut {
                    Some(ref lut) => sample_lut65(lut, u_life),
                    None => eval_size_curve(params.size_over_life, u_life),
                };
                let op_mul =
                    (1.0 + op_rand * (hash_u01(seed, idx, 10) - 0.5) * 2.0).clamp(0.0, 1.0);
                let curve_op = match params.opacity_curve_lut {
                    Some(ref lut) => sample_lut65(lut, u_life),
                    None => eval_opacity_curve(params.opacity_over_life, u_life),
                };
                let color_u = match params.color_mode {
                    ColorMode::OverLife => u_life as f32,
                    ColorMode::RandomFromGradient | ColorMode::FixedAtBirth => {
                        hash_u01(seed, idx, 13) as f32
                    }
                };
                let rgba = sample_particle_color(params, color_u);
                let rgb = [
                    finite_f32(rgba[0]).max(0.0),
                    finite_f32(rgba[1]).max(0.0),
                    finite_f32(rgba[2]).max(0.0),
                ];

                let step_t = if alive { age } else { life };
                let out = ctx.step_particle(
                    idx,
                    birth_sim,
                    p0,
                    v0,
                    step_t,
                    if record_events { Some(&mut traj_buf) } else { None },
                );
                let diam_layer = base_size * size_mul * curve_sz * out.turb_size_mul;

                if alive && emit_sprites && out_sprites.len() < MAX_MULTI_SPRITES {
                    let p_alpha = (base_opacity * op_mul * curve_op * rgba[3] as f64)
                        .clamp(0.0, 1.0) as f32;
                    if p_alpha > 1e-4 {
                        let rot_deg = rot_base
                            + rot_rand * (hash_u01(seed, idx, 11) - 0.5) * 360.0
                            + rot_spd * age;
                        push_projected(
                            out_sprites,
                            params,
                            cam,
                            w,
                            h,
                            safe_scale,
                            max_cap,
                            max_streak_cap,
                            max_smear_cap,
                            world_offset,
                            world_rot,
                            params.particle_type,
                            out.pos,
                            out.vel_render,
                            age,
                            diam_layer,
                            p_alpha,
                            rgb,
                            rot_deg.to_radians(),
                            true,
                        );
                    }
                }

                if record_events && events.len() < 1000 {
                    events.push(ParentParticleEvent {
                        idx,
                        birth_sim,
                        life,
                        alive,
                        rgb,
                        diam_layer: base_size * size_mul,
                        traj: traj_buf.clone(),
                        first_bounce: out.first_bounce,
                        death_state: if !alive {
                            Some((out.pos, out.vel))
                        } else {
                            None
                        },
                    });
                }
            }
        }
        idx_i64 = idx_i64.saturating_add(stride);
    }

    events
}

#[allow(clippy::too_many_arguments)]
fn simulate_subsystem_node(
    sub_params: &Params,
    trigger: AuxEmitMode,
    inherit_vel: f32,
    inherit_col: f32,
    inherit_sz: f32,
    parent_events: &[ParentParticleEvent],
    time: f64,
    cam: &Camera,
    w: usize,
    h: usize,
    safe_scale: f64,
    max_cap: f32,
    max_streak_cap: f64,
    max_smear_cap: f64,
    world_offset: [f64; 3],
    world_rot: Option<&[[f64; 3]; 3]>,
    out_sprites: &mut Vec<ProjectedParticle>,
) {
    if trigger == AuxEmitMode::Off || parent_events.is_empty() {
        return;
    }
    let sub_rate = finite_f64(sub_params.particles_per_sec, 0.0).max(0.0);
    let sub_life_base = finite_f64(sub_params.life_sec, 0.6).max(0.05);
    let sub_life_rand = finite_f64(sub_params.life_random, 0.0).clamp(0.0, 1.0);
    let sub_size_base = finite_f64(sub_params.size, 6.0).max(0.2);
    let sub_size_rand = finite_f64(sub_params.size_random, 0.0).clamp(0.0, 1.0);
    let sub_op_base = finite_f64(sub_params.opacity, 0.9).clamp(0.0, 1.0);
    let sub_op_rand = finite_f64(sub_params.opacity_random, 0.0).clamp(0.0, 1.0);
    let sub_vel = finite_f64(sub_params.velocity, 40.0).max(0.0);
    let sub_vel_rand = finite_f64(sub_params.velocity_random, 0.0).clamp(0.0, 1.0);
    let sub_spread = finite_f64(sub_params.spread_angle, 180.0)
        .clamp(0.0, 180.0)
        .to_radians();
    let sub_pre_run = finite_f64(sub_params.pre_run_sec, 0.0).max(0.0);
    let t_sim = time + sub_pre_run;
    if sub_rate <= 0.0 || sub_op_base <= 0.0 || t_sim <= 0.0 {
        return;
    }

    let iv = finite_f32(inherit_vel).clamp(0.0, 2.0) as f64;
    let ic = finite_f32(inherit_col).clamp(0.0, 1.0);
    let isz = finite_f32(inherit_sz).clamp(0.0, 2.0) as f64;
    let seed = sub_params.seed;
    let ctx = build_sim_ctx(sub_params);
    let dir_basis = build_direction_basis(
        finite_f64(sub_params.direction_x, 0.0),
        finite_f64(sub_params.direction_y, 0.0),
    );
    let rot_base = finite_f64(sub_params.rotation, 0.0);
    let rot_rand = finite_f64(sub_params.rotation_random, 0.0).clamp(0.0, 1.0);
    let rot_spd = finite_f64(sub_params.rotation_speed, 0.0);

    let per_sub_budget = 2400usize.min(MAX_MULTI_SPRITES.saturating_sub(out_sprites.len()));
    if per_sub_budget == 0 {
        return;
    }
    let est_per_parent = match trigger {
        AuxEmitMode::Continuously => (sub_rate * sub_life_base.min(2.5)).max(1.0),
        AuxEmitMode::AtBounce | AuxEmitMode::AtDeath => sub_rate.round().max(1.0),
        AuxEmitMode::Off => 0.0,
    };
    let stride = (((parent_events.len() as f64 * est_per_parent) / per_sub_budget as f64).ceil()
        as usize)
        .max(1);

    let emit_child = |out_sprites: &mut Vec<ProjectedParticle>,
                      child_id: u64,
                      origin_pos: [f64; 3],
                      parent_vel: [f64; 3],
                      parent_rgb: [f32; 3],
                      parent_diam: f64,
                      child_age: f64,
                      child_birth: f64| {
        if out_sprites.len() >= MAX_MULTI_SPRITES {
            return;
        }
        let life = (sub_life_base
            * (1.0 + sub_life_rand * (hash_u01(seed, child_id, 21) - 0.5)))
            .max(0.04);
        if child_age < 0.0 || child_age > life {
            return;
        }
        let u_life = (child_age / life).clamp(0.0, 1.0);
        let speed =
            (sub_vel * (1.0 + sub_vel_rand * (hash_u01(seed, child_id, 22) - 0.5) * 2.0)).max(0.0);
        let dir = sample_direction(
            sub_params.direction_mode,
            [0.0, 0.0, 0.0],
            dir_basis.0,
            dir_basis.1,
            dir_basis.2,
            sub_spread.cos(),
            sub_spread,
            seed,
            child_id,
            None,
        );
        let v0 = [
            parent_vel[0] * iv + dir[0] * speed,
            parent_vel[1] * iv + dir[1] * speed,
            parent_vel[2] * iv + dir[2] * speed,
        ];
        let step_out = ctx.step_particle(child_id, child_birth, origin_pos, v0, child_age, None);

        let curve_sz = match sub_params.size_curve_lut {
            Some(ref lut) => sample_lut65(lut, u_life),
            None => eval_size_curve(sub_params.size_over_life, u_life),
        };
        let curve_op = match sub_params.opacity_curve_lut {
            Some(ref lut) => sample_lut65(lut, u_life),
            None => eval_opacity_curve(sub_params.opacity_over_life, u_life),
        };
        let color_u = match sub_params.color_mode {
            ColorMode::OverLife => u_life as f32,
            ColorMode::RandomFromGradient | ColorMode::FixedAtBirth => {
                hash_u01(seed, child_id, 25) as f32
            }
        };
        let c_rgba = sample_particle_color(sub_params, color_u);
        let rgb = [
            c_rgba[0] * (1.0 - ic) + parent_rgb[0] * ic,
            c_rgba[1] * (1.0 - ic) + parent_rgb[1] * ic,
            c_rgba[2] * (1.0 - ic) + parent_rgb[2] * ic,
        ];
        let base_diam = sub_size_base * (1.0 - isz * 0.5) + (parent_diam * isz * 0.5);
        let size_mul =
            (1.0 + sub_size_rand * (hash_u01(seed, child_id, 23) - 0.5) * 2.0).max(0.05);
        let diam = (base_diam * size_mul * curve_sz * step_out.turb_size_mul).max(0.2);
        let op_mul =
            (1.0 + sub_op_rand * (hash_u01(seed, child_id, 24) - 0.5) * 2.0).clamp(0.0, 1.0);
        let alpha = (sub_op_base * op_mul * curve_op * c_rgba[3] as f64).clamp(0.0, 1.0) as f32;
        if alpha <= 1e-4 {
            return;
        }
        let rot_deg = rot_base
            + rot_rand * (hash_u01(seed, child_id, 26) - 0.5) * 360.0
            + rot_spd * child_age;
        push_projected(
            out_sprites,
            sub_params,
            cam,
            w,
            h,
            safe_scale,
            max_cap,
            max_streak_cap,
            max_smear_cap,
            world_offset,
            world_rot,
            sub_params.particle_type,
            step_out.pos,
            step_out.vel_render,
            child_age,
            diam,
            alpha,
            rgb,
            rot_deg.to_radians(),
            true,
        );
    };

    for pe in parent_events {
        if out_sprites.len() >= MAX_MULTI_SPRITES {
            break;
        }
        match trigger {
            AuxEmitMode::Continuously => {
                let t_end = if pe.alive {
                    (t_sim - pe.birth_sim).min(pe.life)
                } else {
                    pe.life
                };
                if t_end <= 0.0 || pe.traj.is_empty() {
                    continue;
                }
                let max_k = (t_end * sub_rate).floor() as usize;
                let mut k = 0usize;
                while k <= max_k {
                    let emit_t = (k as f64 + 0.5) / sub_rate;
                    let birth_sim = pe.birth_sim + emit_t;
                    let age = t_sim - birth_sim;
                    if age >= 0.0 && age <= sub_life_base * (1.0 + 0.5 * sub_life_rand) {
                        let (op, pv) = sample_traj(&pe.traj, emit_t);
                        let cid = splitmix64(pe.idx ^ ((k as u64).wrapping_mul(0x9E37_79B9)));
                        emit_child(out_sprites, cid, op, pv, pe.rgb, pe.diam_layer, age, birth_sim);
                    }
                    k += stride;
                }
            }
            AuxEmitMode::AtBounce => {
                if let Some((tb, bp, bv)) = pe.first_bounce {
                    let birth_sim = pe.birth_sim + tb;
                    let age = t_sim - birth_sim;
                    if age >= 0.0 && age <= sub_life_base * (1.0 + 0.5 * sub_life_rand) {
                        let count = (sub_rate.round() as usize).clamp(1, 64);
                        let mut k = 0usize;
                        while k < count {
                            let cid = splitmix64(pe.idx ^ ((k as u64).wrapping_mul(0x517C_C1B7)));
                            emit_child(out_sprites, cid, bp, bv, pe.rgb, pe.diam_layer, age, birth_sim);
                            k += stride;
                        }
                    }
                }
            }
            AuxEmitMode::AtDeath => {
                if let Some((dp, dv)) = pe.death_state {
                    let birth_sim = pe.birth_sim + pe.life;
                    let age = t_sim - birth_sim;
                    if age >= 0.0 && age <= sub_life_base * (1.0 + 0.5 * sub_life_rand) {
                        let count = (sub_rate.round() as usize).clamp(1, 96);
                        let mut k = 0usize;
                        while k < count {
                            let cid = splitmix64(pe.idx ^ ((k as u64).wrapping_mul(0xBF58_476D)));
                            emit_child(out_sprites, cid, dp, dv, pe.rgb, pe.diam_layer, age, birth_sim);
                            k += stride;
                        }
                    }
                }
            }
            AuxEmitMode::Off => {}
        }
    }
}

/// Multi-system + sub-particle system renderer sharing one Z-sorted sprite list,
/// 3D camera, world transform, shading rig, DOF, visibility fade, and motion blur.
#[allow(clippy::too_many_arguments)]
pub fn render_multi_system(
    buf: &mut [f32],
    w: usize,
    h: usize,
    time: f64,
    origin: [f64; 2],
    layer_size: [f64; 2],
    scale: f64,
    st: &crate::systems::ParticularStudioState,
) -> Result<(), String> {
    let needed = w
        .checked_mul(h)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "frame dimensions overflow".to_owned())?;
    if buf.len() < needed {
        return Err(format!(
            "buffer too small: got {} floats, expected at least {}",
            buf.len(),
            needed
        ));
    }
    if w == 0 || h == 0 || !time.is_finite() {
        return Ok(());
    }

    let shared = st.shared_params();
    let mix = finite_f64(shared.mix, 1.0).clamp(0.0, 1.0) as f32;
    if mix == 0.0 {
        return Ok(());
    }

    let safe_scale = if scale.is_finite() && scale > 0.0 {
        scale
    } else {
        1.0
    };
    let lw = if layer_size[0].is_finite() && layer_size[0] > 0.0 {
        layer_size[0]
    } else {
        w as f64 / safe_scale
    };
    let lh = if layer_size[1].is_finite() && layer_size[1] > 0.0 {
        layer_size[1]
    } else {
        h as f64 / safe_scale
    };

    let cam = Camera::new(&shared, lw, lh, origin, safe_scale);
    let max_cap = (MAX_SPRITE_RADIUS_PX * safe_scale as f32).clamp(24.0, 640.0);
    let max_streak_cap = (MAX_STREAK_LEN_PX * safe_scale).clamp(24.0, 480.0);
    let max_smear_cap = (MAX_BLUR_SMEAR_PX * safe_scale).clamp(16.0, 360.0);
    let world_offset = [
        finite_f64(shared.world_offset_x, 0.0),
        finite_f64(shared.world_offset_y, 0.0),
        finite_f64(shared.world_offset_z, 0.0),
    ];
    let world_rot = if is_identity_rot(shared.world_rot_x, shared.world_rot_y, shared.world_rot_z) {
        None
    } else {
        Some(euler_xyz_matrix(
            finite_f64(shared.world_rot_x, 0.0),
            finite_f64(shared.world_rot_y, 0.0),
            finite_f64(shared.world_rot_z, 0.0),
        ))
    };

    let any_solo = st.systems.iter().any(|s| s.solo);
    let is_visible = |s: &crate::systems::ParticleSystemNode| -> bool {
        if any_solo {
            s.solo
        } else {
            s.enabled
        }
    };

    // Map each primary uid to the max life of any visible child sub-system so scan_back catches
    // sub-particles born from parents that have already died.
    let mut parent_extra_scan: std::collections::HashMap<u32, f64> =
        std::collections::HashMap::new();
    for s in &st.systems {
        if is_visible(s) {
            if let crate::systems::SystemRole::SubSystem { parent_uid, .. } = s.role {
                let extra = s.life_sec * (1.0 + 0.5 * s.life_random);
                let e = parent_extra_scan.entry(parent_uid).or_insert(0.0);
                if extra > *e {
                    *e = extra;
                }
            }
        }
    }

    let mut particles: Vec<ProjectedParticle> = Vec::with_capacity(2048);
    let mut parent_events_map: std::collections::HashMap<u32, Vec<ParentParticleEvent>> =
        std::collections::HashMap::new();

    // Pass 1: Primary systems (including invisible primaries that have visible soloed children).
    for s in &st.systems {
        if matches!(s.role, crate::systems::SystemRole::Primary) {
            let emit = is_visible(s);
            let record = parent_extra_scan.contains_key(&s.uid);
            if !emit && !record {
                continue;
            }
            let extra = parent_extra_scan.get(&s.uid).copied().unwrap_or(0.0);
            let p = s.to_params(st);
            let ev = simulate_primary_node(
                &p,
                time,
                &cam,
                w,
                h,
                safe_scale,
                max_cap,
                max_streak_cap,
                max_smear_cap,
                world_offset,
                world_rot.as_ref(),
                emit,
                record,
                extra,
                &mut particles,
            );
            if record {
                parent_events_map.insert(s.uid, ev);
            }
        }
    }

    // Pass 2: Sub-Systems emitting from parent trajectories / bounce / death events.
    for s in &st.systems {
        if !is_visible(s) {
            continue;
        }
        if let crate::systems::SystemRole::SubSystem {
            parent_uid,
            trigger,
            inherit_velocity,
            inherit_color,
            inherit_size,
        } = s.role
        {
            if let Some(events) = parent_events_map.get(&parent_uid) {
                let p = s.to_params(st);
                simulate_subsystem_node(
                    &p,
                    trigger,
                    inherit_velocity,
                    inherit_color,
                    inherit_size,
                    events,
                    time,
                    &cam,
                    w,
                    h,
                    safe_scale,
                    max_cap,
                    max_streak_cap,
                    max_smear_cap,
                    world_offset,
                    world_rot.as_ref(),
                    &mut particles,
                );
            }
        }
    }

    // Single shared Z-sort across ALL Primary + Sub-System sprites (far to near).
    particles.sort_unstable_by(|a, b| b.depth.total_cmp(&a.depth));

    let render_on_transparent = shared.render_on_transparent;
    let shading = ShadingRig::from_params(&shared);

    let threads = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .min(16);
    let num_bands = if w * h >= 64 * 64 && !particles.is_empty() {
        (threads * 2).min(h).max(1)
    } else if w * h >= 128 * 128 && render_on_transparent {
        threads.min(h).max(1)
    } else {
        1
    };
    let rows_per_band = (h + num_bands - 1) / num_bands;
    let actual_bands = (h + rows_per_band - 1) / rows_per_band;

    let mut band_lists: Vec<Vec<u32>> = vec![Vec::new(); actual_bands];
    for (p_idx, p) in particles.iter().enumerate() {
        let b0 = (p.y0 as usize) / rows_per_band;
        let b1 = ((p.y1 as usize).saturating_sub(1)) / rows_per_band;
        for b in b0..=b1.min(actual_bands - 1) {
            band_lists[b].push(p_idx as u32);
        }
    }

    let band_stride = rows_per_band * w * 4;
    let active_buf = &mut buf[..needed];

    std::thread::scope(|scope| {
        for (band_idx, band_slice) in active_buf.chunks_mut(band_stride).enumerate() {
            let by0 = band_idx * rows_per_band;
            let band_h = band_slice.len() / (w * 4);
            let by1 = by0 + band_h;
            let plist = &band_lists[band_idx];
            let all_particles = &particles;

            scope.spawn(move || {
                render_band(
                    band_slice,
                    w,
                    by0,
                    by1,
                    plist,
                    all_particles,
                    BlendMode::Add,
                    render_on_transparent,
                    mix,
                    0.5,
                    shading,
                );
            });
        }
    });

    Ok(())
}

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn energy(buf: &[f32]) -> f64 {
        buf.chunks_exact(4)
            .map(|p| (p[0].max(0.0) + p[1].max(0.0) + p[2].max(0.0)) as f64)
            .sum()
    }

    fn centroid_y(buf: &[f32], w: usize, h: usize) -> f64 {
        let mut num = 0.0f64;
        let mut den = 0.0f64;
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 4;
                let lum = (buf[i] + buf[i + 1] + buf[i + 2]) as f64;
                num += lum * y as f64;
                den += lum;
            }
        }
        if den > 1e-6 {
            num / den
        } else {
            h as f64 * 0.5
        }
    }

    #[test]
    fn analytic_drag_matches_no_drag_limit() {
        let p0 = [10.0, -5.0, 3.0];
        let v0 = [100.0, -40.0, 25.0];
        let a = [12.0, 120.0, -8.0];
        let tau = 1.7;

        let (p_zero, v_zero) = analytic_state(p0, v0, a, 0.0, tau);
        let (p_tiny, v_tiny) = analytic_state(p0, v0, a, 1e-7, tau);

        for c in 0..3 {
            let p_exp = p0[c] + v0[c] * tau + 0.5 * a[c] * tau * tau;
            let v_exp = v0[c] + a[c] * tau;
            assert!((p_zero[c] - p_exp).abs() < 1e-9);
            assert!((v_zero[c] - v_exp).abs() < 1e-9);
            assert!((p_tiny[c] - p_exp).abs() < 1e-4);
            assert!((v_tiny[c] - v_exp).abs() < 1e-4);
        }

        let k = 0.6;
        let (p_ana, v_ana) = analytic_state(p0, v0, a, k, tau);
        let n = 1000usize;
        let dt = tau / n as f64;
        let mut p_num = p0;
        let mut v_num = v0;
        for _ in 0..n {
            for c in 0..3 {
                let k1_v = a[c] - k * v_num[c];
                let k1_p = v_num[c];
                let k2_v = a[c] - k * (v_num[c] + 0.5 * dt * k1_v);
                let k2_p = v_num[c] + 0.5 * dt * k1_v;
                let k3_v = a[c] - k * (v_num[c] + 0.5 * dt * k2_v);
                let k3_p = v_num[c] + 0.5 * dt * k2_v;
                let k4_v = a[c] - k * (v_num[c] + dt * k3_v);
                let k4_p = v_num[c] + dt * k3_v;
                p_num[c] += dt / 6.0 * (k1_p + 2.0 * k2_p + 2.0 * k3_p + k4_p);
                v_num[c] += dt / 6.0 * (k1_v + 2.0 * k2_v + 2.0 * k3_v + k4_v);
            }
        }
        for c in 0..3 {
            assert!((p_ana[c] - p_num[c]).abs() < 1e-6);
            assert!((v_ana[c] - v_num[c]).abs() < 1e-6);
        }
    }

    #[test]
    fn determinism_scrub_is_bit_exact() {
        let (w, h) = (320, 180);
        let p = Params::default();
        let mut a = vec![0.0f32; w * h * 4];
        let mut b = vec![0.0f32; w * h * 4];
        let mut c = vec![0.0f32; w * h * 4];

        render(&mut a, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 0.5, &p).unwrap();
        render(&mut b, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 1.5, &p).unwrap();
        render(&mut c, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 0.5, &p).unwrap();

        assert_ne!(a, b);
        for (i, (&x, &y)) in a.iter().zip(c.iter()).enumerate() {
            assert_eq!(x.to_bits(), y.to_bits(), "mismatch at float index {i}");
        }
    }

    #[test]
    fn mix_zero_is_bit_exact_identity() {
        let (w, h) = (64, 48);
        let mut buf = vec![0.0f32; w * h * 4];
        for (i, v) in buf.iter_mut().enumerate() {
            *v = (i as f32 * 0.0137).sin();
        }
        let orig = buf.clone();
        let mut p = Params::default();
        p.mix = 0.0;
        render(&mut buf, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 1.0, &p).unwrap();
        assert_eq!(buf, orig);
    }

    #[test]
    fn gravity_pulls_particles_downward() {
        let (w, h) = (320, 240);
        let mut p_zero = Params::default();
        p_zero.gravity = 0.0;
        p_zero.turbulence_affect = 0.0;
        p_zero.particles_per_sec = 200.0;
        p_zero.pre_run_sec = 1.0;

        let mut p_down = p_zero;
        p_down.gravity = 260.0;

        let mut b0 = vec![0.0f32; w * h * 4];
        let mut b1 = vec![0.0f32; w * h * 4];
        render(&mut b0, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 0.5, &p_zero).unwrap();
        render(&mut b1, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 0.5, &p_down).unwrap();

        let cy0 = centroid_y(&b0, w, h);
        let cy1 = centroid_y(&b1, w, h);
        assert!(cy1 > cy0 + 25.0, "expected gravity to pull downward: cy0={cy0}, cy1={cy1}");
    }

    #[test]
    fn transparent_particles_have_nonzero_alpha() {
        let (w, h) = (256, 144);
        let mut p = Params::default();
        p.render_on_transparent = true;
        for mode in [BlendMode::Add, BlendMode::Screen, BlendMode::Normal] {
            p.blend_mode = mode;
            let mut buf = vec![0.0f32; w * h * 4];
            render(&mut buf, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 0.5, &p).unwrap();
            assert!(energy(&buf) > 50.0, "mode {mode:?} produced empty frame");
            for px in buf.chunks_exact(4) {
                let max_c = px[0].max(px[1]).max(px[2]);
                if max_c > 1e-4 {
                    assert!(
                        px[3] > 0.0,
                        "mode {mode:?} emitted RGB {px:?} with zero alpha"
                    );
                }
            }
        }
    }

    #[test]
    fn all_emitters_and_particle_types_finite() {
        let (w, h) = (192, 128);
        for em in [
            EmitterType::Point,
            EmitterType::Box,
            EmitterType::Sphere,
            EmitterType::Ring,
            EmitterType::Grid,
        ] {
            for pt in [
                ParticleType::SoftGlowSphere,
                ParticleType::HardCircle,
                ParticleType::Starburst,
                ParticleType::MotionStreak,
                ParticleType::Polygon,
                ParticleType::Cloudlet,
            ] {
                let mut p = Params::default();
                p.emitter_type = em;
                p.particle_type = pt;
                p.dof_enable = true;
                let mut buf = vec![0.0f32; w * h * 4];
                render(&mut buf, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 0.7, &p).unwrap();
                assert!(buf.iter().all(|v| v.is_finite()), "NaN/Inf in {em:?}/{pt:?}");
                assert!(energy(&buf) > 10.0, "empty frame for {em:?}/{pt:?}");
            }
        }
    }

    #[test]
    fn bounce_reflects_and_clamps_floor() {
        let ctx = SimCtx {
            accel: [0.0, 400.0, 0.0],
            drag: 0.0,
            time_factor: 1.0,
            is_bounce: true,
            floor_y: 80.0,
            bounce_restitution: 0.7,
            bounce_random: 0.0,
            bounce_slide: 0.25,
            turb_affect: 0.0,
            turb_affect_size: 0.0,
            turb_freq: 1.0,
            turb_speed: 0.0,
            turb_octaves: 1,
            turb_fade_in: 0.0,
            spin_amp: 0.0,
            spin_freq: 1.0,
            seed: 42,
            s0: 1,
            s1: 2,
            s2: 3,
        };
        let out = ctx.step_particle(7, 0.0, [0.0, 0.0, 0.0], [100.0, 0.0, 0.0], 2.0, None);
        assert!(out.pos[1] <= 80.0 + 1e-6, "particle fell below floor: {}", out.pos[1]);
        assert!(out.first_bounce.is_some(), "expected bounce event recorded");
        assert!(out.vel[0] < 100.0, "expected bounce_slide to dampen vx: {}", out.vel[0]);
    }

    #[test]
    fn aux_modes_emit_additional_particles() {
        let mut base = Params::default();
        base.particles_per_sec = 40.0;
        base.life_sec = 1.2;
        base.pre_run_sec = 1.5;
        base.turbulence_affect = 0.0;
        let base_n = simulate_and_project(&base, 0.5, 640, 360, [0.0, 0.0], [640.0, 360.0], 1.0).len();

        let mut cont = base;
        cont.aux_emit = AuxEmitMode::Continuously;
        cont.aux_particles_per_sec = 10.0;
        let cont_n = simulate_and_project(&cont, 0.5, 640, 360, [0.0, 0.0], [640.0, 360.0], 1.0).len();
        assert!(cont_n > base_n, "expected continuous aux > base: {cont_n} vs {base_n}");

        let mut bounce = base;
        bounce.physics_model = PhysicsModel::Bounce;
        bounce.floor_y = 60.0;
        bounce.gravity = 400.0;
        bounce.aux_emit = AuxEmitMode::AtBounce;
        bounce.aux_particles_per_sec = 8.0;
        let bounce_n = simulate_and_project(&bounce, 0.5, 640, 360, [0.0, 0.0], [640.0, 360.0], 1.0).len();
        assert!(bounce_n > base_n, "expected bounce aux > base: {bounce_n} vs {base_n}");

        let mut death = base;
        death.aux_emit = AuxEmitMode::AtDeath;
        death.aux_particles_per_sec = 8.0;
        let death_n = simulate_and_project(&death, 0.5, 640, 360, [0.0, 0.0], [640.0, 360.0], 1.0).len();
        assert!(death_n > base_n, "expected death aux > base: {death_n} vs {base_n}");
    }

    #[test]
    fn v3_features_direction_modes_shading_world_visibility_blur() {
        let (w, h) = (256, 144);
        for dm in [
            DirectionMode::Uniform,
            DirectionMode::Directional,
            DirectionMode::BiDirectional,
            DirectionMode::Disc,
            DirectionMode::Outwards,
        ] {
            let mut p = Params::default();
            p.emitter_type = EmitterType::Grid;
            p.direction_mode = dm;
            p.emitter_rot_x = 25.0;
            p.emitter_rot_y = -15.0;
            p.emitter_rot_z = 10.0;
            p.shading_enable = true;
            p.motion_blur_enable = true;
            p.motion_blur_samples = 4;
            p.spin_amplitude = 40.0;
            p.turbulence_affect_size = 0.5;
            p.turbulence_octaves = 3;
            p.world_offset_x = 15.0;
            p.world_rot_y = 20.0;
            p.color_mode = ColorMode::RandomFromGradient;
            p.orient_to_motion = true;
            let mut buf = vec![0.0f32; w * h * 4];
            render(&mut buf, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 0.8, &p).unwrap();
            assert!(buf.iter().all(|v| v.is_finite()), "NaN/Inf in {dm:?}");
            assert!(energy(&buf) > 5.0, "empty frame in {dm:?}");
        }

        // Visibility far vanish must clear particles beyond far_vanish.
        let mut pv = Params::default();
        pv.far_start_fade = 10.0;
        pv.far_vanish = 20.0;
        pv.camera_distance = 1000.0;
        let vis_list = simulate_and_project(&pv, 0.5, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0);
        assert!(vis_list.is_empty(), "expected all particles faded out beyond far_vanish");

        // Physics time factor 0 freezes particles at birth positions.
        let mut pf = Params::default();
        pf.physics_time_factor = 0.0;
        pf.emitter_type = EmitterType::Point;
        pf.turbulence_affect = 0.0;
        let frozen_list = simulate_and_project(&pf, 0.5, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0);
        assert!(!frozen_list.is_empty());
        for pt in &frozen_list {
            assert!((pt.sx - w as f32 * 0.5).abs() < 1.5, "frozen particle drifted x={}", pt.sx);
            assert!((pt.sy - h as f32 * 0.5).abs() < 1.5, "frozen particle drifted y={}", pt.sy);
        }
    }

    #[test]
    fn sanitizes_nan_and_inf_inputs() {
        let (w, h) = (64, 64);
        let mut buf = vec![f32::NAN; w * h * 4];
        for i in (0..buf.len()).step_by(7) {
            buf[i] = f32::INFINITY;
        }
        let mut p = Params::default();
        p.gravity = f64::NAN;
        p.turbulence_affect = f64::INFINITY;
        p.physics_time_factor = f64::NAN;
        p.sphere_feather = f64::INFINITY;
        render(&mut buf, w, h, [0.0, 0.0], [w as f64, h as f64], 1.0, 0.5, &p).unwrap();
        assert!(buf.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn respects_max_active_particle_cap() {
        let mut p = Params::default();
        p.particles_per_sec = 5000.0;
        p.life_sec = 20.0;
        p.pre_run_sec = 10.0;
        let list = simulate_and_project(&p, 5.0, 640, 360, [0.0, 0.0], [640.0, 360.0], 1.0);
        assert!(list.len() <= MAX_ACTIVE_PARTICLES);
        assert!(!list.is_empty());
    }
}
