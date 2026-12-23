// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! Pure-Rust deterministic 3D particle system engine (`mos_particular`).
//!
//! Strictly decoupled from protocol, JSON, I/O, and localization crates.
//! Every frame is computed statelessly as a pure function of `(time, params)`,
//! so scrubbing forward or backward produces bit-exact identical frames.

use std::f64::consts::PI;

/// Maximum particles simulated per frame for responsive interactive scrubbing.
pub const MAX_ACTIVE_PARTICLES: usize = 5000;

/// Maximum sprite half-extent in buffer pixels (guards against near-plane blowup).
const MAX_SPRITE_RADIUS_PX: f32 = 420.0;

/// Maximum motion-streak length in buffer pixels.
const MAX_STREAK_LEN_PX: f64 = 320.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmitterType {
    Point = 0,
    Box = 1,
    Sphere = 2,
    Ring = 3,
}

impl EmitterType {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::Box,
            2 => Self::Sphere,
            3 => Self::Ring,
            _ => Self::Point,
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
}

impl ParticleType {
    pub fn from_index(idx: i32) -> Self {
        match idx {
            1 => Self::HardCircle,
            2 => Self::Starburst,
            3 => Self::MotionStreak,
            4 => Self::Polygon,
            _ => Self::SoftGlowSphere,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeOverLife {
    Constant = 0,
    FadeInOut = 1,
    Shrink = 2,
    Pulse = 3,
}

impl SizeOverLife {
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
pub enum OpacityOverLife {
    Constant = 0,
    FadeInOut = 1,
    FadeOut = 2,
    FadeIn = 3,
}

impl OpacityOverLife {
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
    pub velocity: f64,
    /// 0.0..=1.0
    pub velocity_random: f64,
    /// Cone axis tilt X (degrees).
    pub direction_x: f64,
    /// Cone axis yaw Y (degrees).
    pub direction_y: f64,
    /// Cone half-angle (degrees, 0..=180; 180 = full sphere).
    pub spread_angle: f64,
    pub pre_run_sec: f64,
    pub seed: u64,

    // Particle
    pub life_sec: f64,
    /// 0.0..=1.0
    pub life_random: f64,
    pub particle_type: ParticleType,
    /// Nominal diameter in layer pixels at camera reference depth.
    pub size: f64,
    /// 0.0..=1.0
    pub size_random: f64,
    pub size_over_life: SizeOverLife,
    /// Optional baked LUT sampled from `size_curve_ui` (`custom_ui`).
    pub size_curve_lut: Option<[f32; 65]>,
    /// 0.0..=1.0
    pub opacity: f64,
    pub opacity_over_life: OpacityOverLife,
    /// Optional baked LUT sampled from `opacity_curve_ui` (`custom_ui`).
    pub opacity_curve_lut: Option<[f32; 65]>,
    pub color_start: [f32; 4],
    pub color_mid: [f32; 4],
    pub color_end: [f32; 4],
    /// Optional multi-stop gradient ramp from `color_ramp_ui` (`custom_ui`).
    pub color_ramp: Option<([(f32, [f32; 4]); 12], usize)>,

    // Physics
    /// Downward acceleration (+Y) in layer px/s².
    pub gravity: f64,
    /// Linear drag coefficient k >= 0 in dv/dt = a - k*v.
    pub air_resistance: f64,
    pub wind_x: f64,
    pub wind_y: f64,
    pub wind_z: f64,
    /// Swirl turbulence strength in layer px/s.
    pub turbulence_affect: f64,
    /// Spatial frequency multiplier (cycles per ~500 layer px).
    pub turbulence_freq: f64,
    /// Temporal evolution speed.
    pub turbulence_speed: f64,

    // Camera & Render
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
            velocity: 180.0,
            velocity_random: 0.35,
            direction_x: 0.0,
            direction_y: 0.0,
            spread_angle: 180.0,
            pre_run_sec: 1.5,
            seed: 42,

            life_sec: 2.5,
            life_random: 0.30,
            particle_type: ParticleType::SoftGlowSphere,
            size: 14.0,
            size_random: 0.40,
            size_over_life: SizeOverLife::FadeInOut,
            size_curve_lut: None,
            opacity: 0.90,
            opacity_over_life: OpacityOverLife::FadeInOut,
            opacity_curve_lut: None,
            color_start: [1.0, 0.92, 0.72, 1.0],
            color_mid: [1.0, 0.52, 0.18, 1.0],
            color_end: [0.45, 0.16, 0.65, 1.0],
            color_ramp: None,

            gravity: 120.0,
            air_resistance: 0.4,
            wind_x: 0.0,
            wind_y: 0.0,
            wind_z: 0.0,
            turbulence_affect: 60.0,
            turbulence_freq: 1.2,
            turbulence_speed: 0.8,

            camera_fov: 45.0,
            camera_orbit_x: 0.0,
            camera_orbit_y: 0.0,
            camera_distance: 1000.0,
            dof_enable: false,
            dof_focus_z: 0.0,
            dof_aperture: 12.0,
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
    // Top 53 bits -> uniform [0, 1)
    ((h >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
}

#[inline]
fn hash_lattice(ix: i32, iy: i32, iz: i32, salt: u64) -> f64 {
    let mut k = (ix as u64).wrapping_mul(0x9E37_79B1_85EB_CA87);
    k ^= (iy as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    k ^= (iz as u64).wrapping_mul(0x1656_67B1_9E37_79F9);
    k ^= salt;
    let h = splitmix64(k);
    // [-1, 1]
    ((h >> 11) as f64) * (2.0 / ((1u64 << 53) as f64)) - 1.0
}

// ---------------------------------------------------------------------------
// Divergence-free 3D analytic Curl Noise (2-octave smooth value-noise potential)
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
fn fbm3_grad(x: f64, y: f64, z: f64, salt: u64) -> [f64; 3] {
    let g0 = noise3_grad(x, y, z, salt);
    let g1 = noise3_grad(
        x * 2.03 + 11.7,
        y * 2.03 - 5.3,
        z * 2.03 + 7.9,
        salt ^ 0x517C_C1B7_2722_0A95,
    );
    // For f(x) = n0(x) + 0.5 * n1(2.03*x), df/dx = g0 + 0.5 * 2.03 * g1.
    // Slightly dampen high-frequency weight (0.7) for smooth organic swirls.
    [
        g0[0] + 0.7 * g1[0],
        g0[1] + 0.7 * g1[1],
        g0[2] + 0.7 * g1[2],
    ]
}

/// Evaluates a smooth divergence-free 3D curl velocity field (approx RMS ~1.0).
#[inline]
fn curl_field(pos: [f64; 3], sim_t: f64, freq: f64, speed: f64, seed: u64) -> [f64; 3] {
    let inv_scale = freq * (1.0 / 500.0);
    let drift = sim_t * speed * 0.45;
    let px = pos[0] * inv_scale + drift * 0.71;
    let py = pos[1] * inv_scale - drift * 0.53;
    let pz = pos[2] * inv_scale + drift * 0.61;

    let s0 = splitmix64(seed ^ 0x243F_6A88_85A3_08D3);
    let s1 = splitmix64(seed ^ 0x1319_8A2E_0370_7344);
    let s2 = splitmix64(seed ^ 0xA409_3822_299F_31D0);

    let g0 = fbm3_grad(px, py, pz, s0);
    let g1 = fbm3_grad(px + 31.4, py + 17.2, pz - 13.7, s1);
    let g2 = fbm3_grad(px - 19.3, py + 43.1, pz + 29.8, s2);

    // curl(psi) = (d(psi2)/dy - d(psi1)/dz, d(psi0)/dz - d(psi2)/dx, d(psi1)/dx - d(psi0)/dy)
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
    /// Precomputed rotation cos/sin (for Starburst / Polygon) or streak dir (ux, uy).
    dir_x: f32,
    dir_y: f32,
    /// Streak half-length in buffer pixels (MotionStreak only).
    streak_half_len: f32,
    /// Streak perpendicular half-width in buffer pixels (MotionStreak only).
    streak_width: f32,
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
        // Rotate by -orbit_y around Y, then -orbit_x around X.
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
fn sample_emitter_pos(p: &Params, seed: u64, idx: u64) -> [f64; 3] {
    let base = [
        finite_f64(p.emitter_pos[0], 0.0),
        finite_f64(p.emitter_pos[1], 0.0),
        finite_f64(p.emitter_pos[2], 0.0),
    ];
    let sx = finite_f64(p.emitter_size_x, 0.0).max(0.0);
    let sy = finite_f64(p.emitter_size_y, 0.0).max(0.0);
    let sz = finite_f64(p.emitter_size_z, 0.0).max(0.0);

    match p.emitter_type {
        EmitterType::Point => base,
        EmitterType::Box => {
            let ux = hash_u01(seed, idx, 0x101) - 0.5;
            let uy = hash_u01(seed, idx, 0x102) - 0.5;
            let uz = hash_u01(seed, idx, 0x103) - 0.5;
            [base[0] + ux * sx, base[1] + uy * sy, base[2] + uz * sz]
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
                base[0] + 0.5 * sx * r * sin_t * phi.cos(),
                base[1] + 0.5 * sy * r * sin_t * phi.sin(),
                base[2] + 0.5 * sz * r * cos_t,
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
                base[0] + 0.5 * sx * radial_jitter * theta.cos(),
                base[1] + 0.5 * sy * radial_jitter * theta.sin(),
                base[2] + z_jitter,
            ]
        }
    }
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
    let base_size = finite_f64(params.size, 10.0).max(0.1);
    let size_rand = finite_f64(params.size_random, 0.0).clamp(0.0, 1.0);
    let vel_base = finite_f64(params.velocity, 0.0).max(0.0);
    let vel_rand = finite_f64(params.velocity_random, 0.0).clamp(0.0, 1.0);
    let spread_rad = finite_f64(params.spread_angle, 180.0)
        .clamp(0.0, 180.0)
        .to_radians();
    let drag = finite_f64(params.air_resistance, 0.0).max(0.0);
    let accel = [
        finite_f64(params.wind_x, 0.0),
        finite_f64(params.gravity, 0.0) + finite_f64(params.wind_y, 0.0),
        finite_f64(params.wind_z, 0.0),
    ];
    let turb_affect = finite_f64(params.turbulence_affect, 0.0).max(0.0);
    let turb_freq = finite_f64(params.turbulence_freq, 1.0).max(0.01);
    let turb_speed = finite_f64(params.turbulence_speed, 0.0).max(0.0);

    if rate <= 0.0 || base_opacity <= 0.0 {
        return Vec::new();
    }

    let t_sim = time + pre_run;
    if t_sim <= 0.0 {
        return Vec::new();
    }

    let max_life = life_base * (1.0 + 0.5 * life_rand);
    let i_end_f = (t_sim * rate).floor();
    if i_end_f < 0.0 {
        return Vec::new();
    }
    let i_end = i_end_f.min((i64::MAX / 2) as f64) as i64;
    let i_start_f = ((t_sim - max_life) * rate).floor().max(0.0);
    let i_start = (i_start_f as i64 - 1).max(0);

    // Deterministic stride independent of `time` so scrubbing never pops when rate*max_life is huge.
    let expected_window = (max_life * rate).ceil().max(1.0);
    let stride = if expected_window > MAX_ACTIVE_PARTICLES as f64 {
        (expected_window / MAX_ACTIVE_PARTICLES as f64).ceil() as i64
    } else {
        1
    };
    let i_start_aligned = (i_start / stride) * stride;

    let layer_w = finite_f64(layer_size[0], w as f64).max(1.0);
    let layer_h = finite_f64(layer_size[1], h as f64).max(1.0);
    let safe_scale = finite_f64(scale, 1.0).max(1e-4);
    let cam = Camera::new(params, layer_w, layer_h, origin, safe_scale);
    let (dir_axis, dir_u, dir_v) = build_direction_basis(params.direction_x, params.direction_y);
    let cos_spread = spread_rad.cos();
    let seed = params.seed;
    let max_cap = (MAX_SPRITE_RADIUS_PX * safe_scale as f32)
        .min(0.55 * (w.max(h) as f32))
        .max(2.0);
    let max_streak_cap = (MAX_STREAK_LEN_PX * safe_scale).min(w.max(h) as f64);

    let shape_halo_mult = match params.particle_type {
        ParticleType::SoftGlowSphere => 1.95,
        ParticleType::HardCircle => 1.06,
        ParticleType::Starburst => 1.75,
        ParticleType::MotionStreak => 1.0,
        ParticleType::Polygon => 1.12,
    };

    let mut out = Vec::with_capacity(MAX_ACTIVE_PARTICLES.min((i_end - i_start_aligned + 1).max(0) as usize));
    let mut i = i_start_aligned;
    while i <= i_end && out.len() < MAX_ACTIVE_PARTICLES {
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
        if tau >= life {
            continue;
        }
        let age_u = (tau / life).clamp(0.0, 1.0);

        let opacity_mul = match params.opacity_curve_lut {
            Some(ref lut) => sample_lut65(lut, age_u),
            None => eval_opacity_curve(params.opacity_over_life, age_u),
        };
        let color = match params.color_ramp {
            Some(ref ramp) => eval_color_ramp(ramp, age_u as f32),
            None => eval_color(
                params.color_start,
                params.color_mid,
                params.color_end,
                age_u as f32,
            ),
        };
        let mut p_alpha = (base_opacity * opacity_mul * color[3] as f64) as f32;
        if p_alpha <= 1e-4 {
            continue;
        }

        let u_size = hash_u01(seed, idx, 0x003);
        let size_curve = match params.size_curve_lut {
            Some(ref lut) => sample_lut65(lut, age_u),
            None => eval_size_curve(params.size_over_life, age_u),
        };
        let size_mult = (1.0 + size_rand * (u_size * 2.0 - 1.0)).max(0.12);
        let diam_layer = base_size * size_mult * size_curve;
        if diam_layer <= 0.02 {
            continue;
        }

        // Initial position & velocity.
        let p0 = sample_emitter_pos(params, seed, idx);
        let u_vel = hash_u01(seed, idx, 0x201);
        let u_c1 = hash_u01(seed, idx, 0x202);
        let u_c2 = hash_u01(seed, idx, 0x203);
        let speed = vel_base * (1.0 + vel_rand * (u_vel * 2.0 - 1.0)).max(0.0);
        let cos_t = 1.0 - (1.0 - cos_spread) * u_c1;
        let sin_t = (1.0 - cos_t * cos_t).max(0.0).sqrt();
        let phi = 2.0 * PI * u_c2;
        let cp = phi.cos();
        let sp = phi.sin();
        let v0 = [
            speed * (dir_axis[0] * cos_t + (dir_u[0] * cp + dir_v[0] * sp) * sin_t),
            speed * (dir_axis[1] * cos_t + (dir_u[1] * cp + dir_v[1] * sp) * sin_t),
            speed * (dir_axis[2] * cos_t + (dir_u[2] * cp + dir_v[2] * sp) * sin_t),
        ];

        // Analytical base kinematics.
        let (mut pos, mut vel) = analytic_state(p0, v0, accel, drag, tau);

        // Smooth 4-step midpoint integration of divergence-free 3D curl turbulence.
        if turb_affect > 0.0 && tau > 0.0 {
            let steps = 4usize;
            let dt = tau / steps as f64;
            let mut disp = [0.0f64; 3];
            for s_idx in 0..steps {
                let s = (s_idx as f64 + 0.5) * dt;
                let (p_mid, _) = analytic_state(p0, v0, accel, drag, s);
                let sample_p = [
                    p_mid[0] + disp[0],
                    p_mid[1] + disp[1],
                    p_mid[2] + disp[2],
                ];
                let cv = curl_field(sample_p, birth_sim + s, turb_freq, turb_speed, seed);
                let env = (s / 0.2).min(1.0);
                let amp = turb_affect * env * dt;
                disp[0] += cv[0] * amp;
                disp[1] += cv[1] * amp;
                disp[2] += cv[2] * amp;
            }
            pos[0] += disp[0];
            pos[1] += disp[1];
            pos[2] += disp[2];

            if matches!(params.particle_type, ParticleType::MotionStreak) {
                let cv_end = curl_field(pos, t_sim, turb_freq, turb_speed, seed);
                let env = (tau / 0.2).min(1.0);
                let amp = turb_affect * env;
                vel[0] += cv_end[0] * amp;
                vel[1] += cv_end[1] * amp;
                vel[2] += cv_end[2] * amp;
            }
        }

        let Some((sx, sy, depth)) = cam.project(pos) else {
            continue;
        };

        let persp = cam.focal / depth;
        let r_core_buf = (0.5 * diam_layer * persp * safe_scale) as f32;
        if !r_core_buf.is_finite() || r_core_buf <= 0.02 {
            continue;
        }
        let coc = cam.coc_buf(depth) as f32;

        // Per-particle rotation & spin (Starburst / Polygon).
        let u_rot = hash_u01(seed, idx, 0x301);
        let u_spin = hash_u01(seed, idx, 0x302) - 0.5;
        let rot = u_rot * 2.0 * PI + tau * u_spin * 1.4;

        let (r_eff, blur_ratio, dir_x, dir_y, streak_half_len, streak_width, pad_x, pad_y) =
            if matches!(params.particle_type, ParticleType::MotionStreak) {
                let streak_dt = 0.048_f64.min(tau.max(0.008));
                let p_prev = [
                    pos[0] - vel[0] * streak_dt,
                    pos[1] - vel[1] * streak_dt,
                    pos[2] - vel[2] * streak_dt,
                ];
                let (dx, dy) = if let Some((px_s, py_s, _)) = cam.project(p_prev) {
                    (sx - px_s, sy - py_s)
                } else {
                    (0.0, 0.0)
                };
                let raw_len = dx.hypot(dy);
                let (ux, uy) = if raw_len > 1e-3 {
                    (dx / raw_len, dy / raw_len)
                } else {
                    (rot.cos(), rot.sin())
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
                (
                    w_eff,
                    br,
                    ux as f32,
                    uy as f32,
                    half_len,
                    w_eff,
                    extent_x,
                    extent_y,
                )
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
                    rot.cos() as f32,
                    rot.sin() as f32,
                    0.0,
                    0.0,
                    r_eff_c + 1.0,
                    r_eff_c + 1.0,
                )
            };

        if p_alpha <= 1e-4 {
            continue;
        }

        let fx0 = (sx as f32 - pad_x).floor();
        let fy0 = (sy as f32 - pad_y).floor();
        let fx1 = (sx as f32 + pad_x).ceil() + 1.0;
        let fy1 = (sy as f32 + pad_y).ceil() + 1.0;
        if fx1 <= 0.0 || fy1 <= 0.0 || fx0 >= w as f32 || fy0 >= h as f32 {
            continue;
        }
        let x0 = fx0.max(0.0) as u32;
        let y0 = fy0.max(0.0) as u32;
        let x1 = (fx1.min(w as f32) as u32).min(w as u32);
        let y1 = (fy1.min(h as f32) as u32).min(h as u32);
        if x1 <= x0 || y1 <= y0 {
            continue;
        }

        out.push(ProjectedParticle {
            depth: depth as f32,
            sx: sx as f32,
            sy: sy as f32,
            x0,
            y0,
            x1,
            y1,
            r_eff,
            blur_ratio,
            alpha: p_alpha.clamp(0.0, 1.0),
            rgb: [color[0], color[1], color[2]],
            dir_x,
            dir_y,
            streak_half_len,
            streak_width,
        });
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
fn eval_soft_glow(lx: f32, ly: f32, r_eff: f32, blur_ratio: f32) -> f32 {
    let d2 = (lx * lx + ly * ly) / (r_eff * r_eff);
    if d2 >= 1.0 {
        return 0.0;
    }
    let d = d2.sqrt();
    // Exact zero at d=1 so bounding boxes never clip visibly.
    const K: f32 = 6.5;
    let e_end = (-K).exp();
    let inv_norm = 1.0 / (1.0 - e_end);
    let glow = (((-K * d2).exp() - e_end) * inv_norm).max(0.0);
    let core = (1.0 - d).max(0.0).powi(4) * 0.45;
    let sharp = (glow + core).min(1.0);

    if blur_ratio <= 0.02 {
        return sharp;
    }
    // Optical bokeh disc cross-fade under DOF.
    let bokeh_fill = smoothstep(1.0, 0.72, d) * 0.72;
    let bokeh_ring = smoothstep(0.60, 0.88, d) * smoothstep(1.0, 0.88, d) * 0.32;
    let bokeh = (bokeh_fill + bokeh_ring).clamp(0.0, 1.0);
    sharp + (bokeh - sharp) * blur_ratio
}

#[inline]
fn eval_hard_circle(lx: f32, ly: f32, r_eff: f32, blur_ratio: f32) -> f32 {
    let d = (lx * lx + ly * ly).sqrt() / r_eff;
    if d >= 1.0 {
        return 0.0;
    }
    let aa = (1.5 / r_eff).max(0.03);
    let edge = aa.max(blur_ratio * 0.58);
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

    // 45-degree rotated secondary diffraction spikes.
    const INV_SQRT2: f32 = std::f32::consts::FRAC_1_SQRT_2;
    let dx = (rx + ry) * INV_SQRT2;
    let dy = (ry - rx) * INV_SQRT2;
    let s_d1 = (-dy * dy * inv_w2 * 1.4).exp() * (1.0 - dx.abs() * 1.35).max(0.0).powi(2) * 0.55;
    let s_d2 = (-dx * dx * inv_w2 * 1.4).exp() * (1.0 - dy.abs() * 1.35).max(0.0).powi(2) * 0.55;

    let core = (-d2 * 16.0).exp();
    let window = (1.0 - d2).max(0.0);
    let sharp = ((core + (s_h + s_v + s_d1 + s_d2) * window)).min(1.0);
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
    // Head is at +half_len along (ux, uy); tail at -half_len.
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
    // Regular hexagon (6 sides) exact apothem SDF.
    let angle = ry.atan2(rx);
    const SECTOR: f32 = std::f32::consts::PI / 3.0;
    const TWO_SECTOR: f32 = 2.0 * SECTOR;
    let a = (angle + SECTOR).rem_euclid(TWO_SECTOR) - SECTOR;
    const APOTHEM: f32 = 0.866_025_4; // cos(pi/6)
    let d_poly = rad * a.cos() / APOTHEM;
    if d_poly >= 1.0 {
        return 0.0;
    }
    let aa = (1.6 / r_eff).max(0.035);
    let edge = aa.max(blur_ratio * 0.52);
    let fill = smoothstep(1.0, (1.0 - edge).max(0.0), d_poly);
    // Subtle crystalline sheen gradient inside the hexagon.
    let sheen = 0.82 + 0.18 * (0.5 - 0.5 * rx + 0.35 * ry).clamp(0.0, 1.0);
    (fill * sheen).clamp(0.0, 1.0)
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
        // Bit-exact identity at mix == 0.
        return Ok(());
    }

    let particles = simulate_and_project(params, time, w, h, origin, layer_size, scale);
    let particle_type = params.particle_type;
    let blend_mode = params.blend_mode;
    let render_on_transparent = params.render_on_transparent;

    // Decide band partitioning for lock-free deterministic parallel rasterization.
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

    // Bin particle indices into each overlapping band in exact back-to-front order.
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
                    particle_type,
                    blend_mode,
                    render_on_transparent,
                    mix,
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
    particle_type: ParticleType,
    blend_mode: BlendMode,
    render_on_transparent: bool,
    mix: f32,
) {
    let band_h = by1 - by0;
    let npix = w * band_h;

    if plist.is_empty() {
        // Fast path when no particle touches this band.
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

    // Work buffer initialized either to transparent or sanitized input.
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

        for y in py0..py1 {
            let ly = (y as f32 + 0.5) - p.sy;
            let row_off = (y - by0) * w * 4;
            for x in px0..px1 {
                let lx = (x as f32 + 0.5) - p.sx;
                let cov = match particle_type {
                    ParticleType::SoftGlowSphere => eval_soft_glow(lx, ly, p.r_eff, p.blur_ratio),
                    ParticleType::HardCircle => eval_hard_circle(lx, ly, p.r_eff, p.blur_ratio),
                    ParticleType::Starburst => {
                        eval_starburst(lx, ly, p.r_eff, p.blur_ratio, p.dir_x, p.dir_y)
                    }
                    ParticleType::MotionStreak => {
                        eval_motion_streak(lx, ly, p.dir_x, p.dir_y, p.streak_half_len, p.streak_width)
                    }
                    ParticleType::Polygon => {
                        eval_polygon(lx, ly, p.r_eff, p.blur_ratio, p.dir_x, p.dir_y)
                    }
                };
                if cov <= 1e-5 {
                    continue;
                }
                let pa = (p.alpha * cov).clamp(0.0, 1.0);
                let idx = row_off + x * 4;
                let mut dst = [work[idx], work[idx + 1], work[idx + 2], work[idx + 3]];
                blend_pixel(&mut dst, p.rgb, pa, blend_mode);
                work[idx] = dst[0];
                work[idx + 1] = dst[1];
                work[idx + 2] = dst[2];
                work[idx + 3] = dst[3];
            }
        }
    }

    // Write back with finite sanitization, mix blending, and EffectCraft transparent-alpha guarantee.
    let inv_mix = 1.0 - mix;
    for (dst, src) in band_buf.chunks_exact_mut(4).zip(work.chunks_exact(4)) {
        let mut r = finite_f32(src[0]);
        let mut g = finite_f32(src[1]);
        let mut b = finite_f32(src[2]);
        let mut a = finite_f32(src[3]).clamp(0.0, 1.0);

        // EffectCraft's `over` compositor discards RGB where alpha == 0.0.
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

        // Cross-check nonzero drag (k = 0.6) against fine RK4 numerical integration.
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
        assert_eq!(a.len(), c.len());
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
        ] {
            for pt in [
                ParticleType::SoftGlowSphere,
                ParticleType::HardCircle,
                ParticleType::Starburst,
                ParticleType::MotionStreak,
                ParticleType::Polygon,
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
    fn sanitizes_nan_and_inf_inputs() {
        let (w, h) = (64, 64);
        let mut buf = vec![f32::NAN; w * h * 4];
        for i in (0..buf.len()).step_by(7) {
            buf[i] = f32::INFINITY;
        }
        let mut p = Params::default();
        p.gravity = f64::NAN;
        p.turbulence_affect = f64::INFINITY;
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
