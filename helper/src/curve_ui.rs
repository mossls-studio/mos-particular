// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! Studio-grade interactive `custom_ui` editors for `mos_particular` v3.0.0:
//! - `size_curve_ui` / `opacity_curve_ui`: pen-node & freehand Catmull-Rom curve editors with
//!   SDF-antialiased obsidian wells, MOSSLS Teal / Cobalt glow fills, and Shift grid snap.
//! - `color_ramp_ui`: multi-stop Color Over Life gradient ramp with SDF-antialiased rounded bar
//!   and interactive H/S/V/A capsule tracks rendered in `ui_pixels`.

use crate::lang;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const CURVE_LUT_LEN: usize = 65;
pub const MAX_RAMP_STOPS: usize = 12;

// MOSSLS brand palette.
const BRAND_TEAL: [f32; 4] = [0.27, 0.83, 0.86, 1.0];
const BRAND_COBALT: [f32; 4] = [0.36, 0.55, 1.0, 1.0];
const OBSIDIAN_WELL: [f32; 3] = [0.043, 0.047, 0.059];
const OBSIDIAN_TOGGLE: [f32; 4] = [0.035, 0.040, 0.052, 0.94];
const OBSIDIAN_PILL: [f32; 4] = [0.090, 0.102, 0.128, 0.94];
const OBSIDIAN_RIM: [f32; 4] = [0.22, 0.27, 0.34, 0.55];

fn is_en() -> bool {
    lang::is_en(lang::current().params)
}

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CurveState {
    #[serde(default = "default_curve_mode")]
    pub mode: String, // "pen" | "draw"
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub pts: Vec<[f32; 2]>,
    #[serde(default)]
    pub sel: Option<usize>,
    #[serde(default)]
    pub drag: Option<usize>,
}

fn default_curve_mode() -> String {
    "pen".to_string()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RampStop {
    pub t: f32,
    pub c: [f32; 4],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RampState {
    #[serde(default = "default_true")]
    pub active: bool,
    #[serde(default)]
    pub stops: Vec<RampStop>,
    #[serde(default)]
    pub sel: usize,
    #[serde(default)]
    pub drag: Option<usize>,
    #[serde(default)]
    pub drag_bar: Option<u8>, // 0=hue, 1=sat, 2=val, 3=alpha
}

pub fn default_size_curve_json() -> String {
    serde_json::to_string(&CurveState {
        mode: "pen".into(),
        active: true,
        pts: vec![[0.0, 0.0], [0.22, 1.0], [0.68, 0.9], [1.0, 0.0]],
        sel: None,
        drag: None,
    })
    .unwrap_or_default()
}

pub fn default_opacity_curve_json() -> String {
    serde_json::to_string(&CurveState {
        mode: "pen".into(),
        active: true,
        pts: vec![[0.0, 0.0], [0.16, 1.0], [0.72, 1.0], [1.0, 0.0]],
        sel: None,
        drag: None,
    })
    .unwrap_or_default()
}

fn default_ramp_stops() -> Vec<RampStop> {
    vec![
        RampStop { t: 0.0, c: [1.0, 0.92, 0.72, 1.0] },
        RampStop { t: 0.5, c: [1.0, 0.52, 0.18, 1.0] },
        RampStop { t: 1.0, c: [0.45, 0.16, 0.65, 1.0] },
    ]
}

pub fn default_ramp_json() -> String {
    serde_json::to_string(&RampState {
        active: true,
        stops: default_ramp_stops(),
        sel: 0,
        drag: None,
        drag_bar: None,
    })
    .unwrap_or_default()
}

fn parse_curve(state: &str, is_size: bool) -> CurveState {
    let mut s = serde_json::from_str::<CurveState>(state).unwrap_or_else(|_| {
        let def = if is_size { default_size_curve_json() } else { default_opacity_curve_json() };
        serde_json::from_str(&def).unwrap_or(CurveState {
            mode: "pen".into(),
            active: false,
            pts: vec![[0.0, 1.0], [1.0, 1.0]],
            sel: None,
            drag: None,
        })
    });
    if s.pts.len() < 2 {
        s.pts = vec![[0.0, 1.0], [1.0, 1.0]];
    }
    normalize_curve_pts(&mut s.pts);
    s
}

fn parse_ramp(state: &str) -> RampState {
    let mut s = serde_json::from_str::<RampState>(state).unwrap_or_else(|_| RampState {
        active: false,
        stops: default_ramp_stops(),
        sel: 0,
        drag: None,
        drag_bar: None,
    });
    if s.stops.len() < 2 {
        s.stops = vec![
            RampStop { t: 0.0, c: [1.0, 0.92, 0.72, 1.0] },
            RampStop { t: 1.0, c: [0.45, 0.16, 0.65, 1.0] },
        ];
    }
    normalize_stops(&mut s.stops);
    s.sel = s.sel.min(s.stops.len() - 1);
    s
}

fn normalize_curve_pts(pts: &mut Vec<[f32; 2]>) {
    for p in pts.iter_mut() {
        p[0] = if p[0].is_finite() { p[0].clamp(0.0, 1.0) } else { 0.0 };
        p[1] = if p[1].is_finite() { p[1].clamp(0.0, 1.0) } else { 0.0 };
    }
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    if let Some(first) = pts.first_mut() {
        first[0] = 0.0;
    }
    if let Some(last) = pts.last_mut() {
        last[0] = 1.0;
    }
    if pts.len() > 28 {
        let step = (pts.len() - 1) as f32 / 27.0;
        let mut out = Vec::with_capacity(28);
        for i in 0..28 {
            let idx = ((i as f32) * step).round() as usize;
            out.push(pts[idx.min(pts.len() - 1)]);
        }
        *pts = out;
    }
}

fn normalize_stops(stops: &mut Vec<RampStop>) {
    for s in stops.iter_mut() {
        s.t = if s.t.is_finite() { s.t.clamp(0.0, 1.0) } else { 0.0 };
        for ch in &mut s.c {
            *ch = if ch.is_finite() { ch.clamp(0.0, 1.0) } else { 1.0 };
        }
    }
    stops.sort_by(|a, b| a.t.total_cmp(&b.t));
    if stops.len() > MAX_RAMP_STOPS {
        stops.truncate(MAX_RAMP_STOPS);
    }
}

pub fn eval_curve_pts(pts: &[[f32; 2]], x: f32) -> f32 {
    if pts.is_empty() {
        return 1.0;
    }
    if pts.len() == 1 || x <= pts[0][0] {
        return pts[0][1].clamp(0.0, 1.0);
    }
    let n = pts.len();
    if x >= pts[n - 1][0] {
        return pts[n - 1][1].clamp(0.0, 1.0);
    }
    let mut seg = 0usize;
    for i in 0..(n - 1) {
        if x <= pts[i + 1][0] {
            seg = i;
            break;
        }
    }
    let p1 = pts[seg];
    let p2 = pts[seg + 1];
    let dx = (p2[0] - p1[0]).max(1e-5);
    let t = ((x - p1[0]) / dx).clamp(0.0, 1.0);
    let p0 = if seg > 0 { pts[seg - 1] } else { [p1[0] - dx, p1[1]] };
    let p3 = if seg + 2 < n { pts[seg + 2] } else { [p2[0] + dx, p2[1]] };
    let m1 = (p2[1] - p0[1]) / (p2[0] - p0[0]).max(1e-5) * dx * 0.5;
    let m2 = (p3[1] - p1[1]) / (p3[0] - p1[0]).max(1e-5) * dx * 0.5;
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    (h00 * p1[1] + h10 * m1 + h01 * p2[1] + h11 * m2).clamp(0.0, 1.0)
}

pub fn bake_curve_lut(state: &str, is_size: bool) -> Option<[f32; CURVE_LUT_LEN]> {
    let cs = parse_curve(state, is_size);
    if cs.pts.len() < 2 {
        return None;
    }
    let mut lut = [1.0f32; CURVE_LUT_LEN];
    for (i, slot) in lut.iter_mut().enumerate() {
        let x = i as f32 / (CURVE_LUT_LEN - 1) as f32;
        *slot = eval_curve_pts(&cs.pts, x);
    }
    Some(lut)
}

pub fn bake_ramp(state: &str) -> Option<([(f32, [f32; 4]); MAX_RAMP_STOPS], usize)> {
    let rs = parse_ramp(state);
    if rs.stops.len() < 2 {
        return None;
    }
    let mut arr = [(0.0f32, [1.0f32; 4]); MAX_RAMP_STOPS];
    let n = rs.stops.len().min(MAX_RAMP_STOPS);
    for (i, st) in rs.stops.iter().take(n).enumerate() {
        arr[i] = (st.t, st.c);
    }
    Some((arr, n))
}

fn eval_ramp_stops(stops: &[RampStop], t: f32) -> [f32; 4] {
    if stops.is_empty() {
        return [1.0; 4];
    }
    let tc = t.clamp(0.0, 1.0);
    if stops.len() == 1 || tc <= stops[0].t {
        return stops[0].c;
    }
    for w in stops.windows(2) {
        if tc <= w[1].t {
            let span = (w[1].t - w[0].t).max(1e-5);
            let f = (tc - w[0].t) / span;
            return [
                w[0].c[0] + (w[1].c[0] - w[0].c[0]) * f,
                w[0].c[1] + (w[1].c[1] - w[0].c[1]) * f,
                w[0].c[2] + (w[1].c[2] - w[0].c[2]) * f,
                w[0].c[3] + (w[1].c[3] - w[0].c[3]) * f,
            ];
        }
    }
    stops[stops.len() - 1].c
}

fn rgb_to_hsv(rgb: [f32; 3]) -> (f32, f32, f32) {
    let (r, g, b) = (rgb[0].clamp(0.0, 1.0), rgb[1].clamp(0.0, 1.0), rgb[2].clamp(0.0, 1.0));
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d < 1e-6 {
        0.0
    } else if (max - r).abs() < 1e-6 {
        ((g - b) / d).rem_euclid(6.0) / 6.0
    } else if (max - g).abs() < 1e-6 {
        ((b - r) / d + 2.0) / 6.0
    } else {
        ((r - g) / d + 4.0) / 6.0
    };
    let s = if max > 1e-6 { d / max } else { 0.0 };
    (h, s, max)
}

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
    let h6 = h.rem_euclid(1.0) * 6.0;
    let i = h6.floor() as i32;
    let f = h6 - i as f32;
    let p = v * (1.0 - s);
    let q = v * (1.0 - s * f);
    let t = v * (1.0 - s * (1.0 - f));
    match i.rem_euclid(6) {
        0 => [v, t, p],
        1 => [q, v, p],
        2 => [p, v, t],
        3 => [p, q, v],
        4 => [t, p, v],
        _ => [v, p, q],
    }
}

#[inline]
fn sd_round_rect(px: f32, py: f32, r: [f32; 4], rad: f32) -> f32 {
    let cx = (r[0] + r[2]) * 0.5;
    let cy = (r[1] + r[3]) * 0.5;
    let hx = ((r[2] - r[0]) * 0.5 - rad).max(0.0);
    let hy = ((r[3] - r[1]) * 0.5 - rad).max(0.0);
    let qx = (px - cx).abs() - hx;
    let qy = (py - cy).abs() - hy;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - rad
}

#[inline]
fn composite_px(rgba: &mut [u8], o: usize, sr: f32, sg: f32, sb: f32, sa: f32) {
    let sa = sa.clamp(0.0, 1.0);
    if sa <= 0.001 {
        return;
    }
    let da = rgba[o + 3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 1e-5 {
        return;
    }
    let dr = rgba[o] as f32 / 255.0;
    let dg = rgba[o + 1] as f32 / 255.0;
    let db = rgba[o + 2] as f32 / 255.0;
    let inv = da * (1.0 - sa);
    rgba[o] = (((sr * sa + dr * inv) / out_a) * 255.0).round().clamp(0.0, 255.0) as u8;
    rgba[o + 1] = (((sg * sa + dg * inv) / out_a) * 255.0).round().clamp(0.0, 255.0) as u8;
    rgba[o + 2] = (((sb * sa + db * inv) / out_a) * 255.0).round().clamp(0.0, 255.0) as u8;
    rgba[o + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

#[inline]
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0).max(1e-6)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn hit_rect(x: f32, y: f32, r: [f32; 4], pad: f32) -> bool {
    x >= r[0] - pad && x <= r[2] + pad && y >= r[1] - pad && y <= r[3] + pad
}

fn curve_card(w: f32, h: f32) -> [f32; 4] {
    let left = (w * 0.16).clamp(36.0, 62.0);
    let right = (w - 10.0).max(left + 80.0);
    [left, 1.0, right, (h - 1.0).max(40.0)]
}

fn curve_layout(w: f32, h: f32) -> (f32, f32, f32, f32) {
    let card = curve_card(w, h);
    let gx = card[0] + 22.0;
    let gy = card[1] + 34.0;
    let gw = (card[2] - gx - 6.0).max(40.0);
    let gh = (card[3] - gy - 20.0).max(40.0);
    (gx, gy, gw, gh)
}

/// Returns `(card, reset_btn, bar, sy0, s_step, strip_h)` dynamically sized to fit H/S/V/A bars.
fn ramp_layout(w: f32, h: f32) -> ([f32; 4], [f32; 4], [f32; 4], f32, f32, f32) {
    let left = (w * 0.16).clamp(36.0, 62.0);
    let right = (w - 10.0).max(left + 80.0);
    let card = [left, 1.0, right, (h - 1.0).max(60.0)];
    let reset_btn = [card[2] - 50.0, card[1] + 3.0, card[2] - 2.0, card[1] + 22.0];
    let bar_y = card[1] + 26.0;
    let bar_h = (h - 114.0).clamp(26.0, 42.0);
    let bar = [card[0] + 4.0, bar_y, card[2] - 4.0, bar_y + bar_h];
    let sy0 = bar[3] + 16.0;
    let avail_h = (card[3] - sy0 - 4.0).max(44.0);
    let s_step = (avail_h / 4.0).clamp(13.0, 19.0);
    let strip_h = (s_step - 5.5).clamp(9.0, 12.0);
    (card, reset_btn, bar, sy0, s_step, strip_h)
}

fn curve_preset_pts(preset_idx: usize, is_size: bool) -> Vec<[f32; 2]> {
    if is_size {
        match preset_idx {
            0 => vec![[0.0, 1.0], [1.0, 1.0]],
            1 => vec![[0.0, 0.0], [0.20, 1.0], [0.70, 0.92], [1.0, 0.0]],
            2 => vec![[0.0, 1.0], [0.35, 0.72], [1.0, 0.0]],
            _ => vec![[0.0, 0.15], [0.2, 0.95], [0.4, 0.25], [0.6, 1.0], [0.8, 0.25], [1.0, 0.05]],
        }
    } else {
        match preset_idx {
            0 => vec![[0.0, 1.0], [1.0, 1.0]],
            1 => vec![[0.0, 0.0], [0.16, 1.0], [0.72, 1.0], [1.0, 0.0]],
            2 => vec![[0.0, 1.0], [0.45, 0.65], [1.0, 0.0]],
            _ => vec![[0.0, 0.0], [0.55, 0.68], [1.0, 1.0]],
        }
    }
}

fn toolbar_pills(w: f32, is_size: bool) -> [(&'static str, f32, f32); 6] {
    let en = is_en();
    let labels = match (en, is_size) {
        (true, true) => ["Pen", "Draw", "Const", "Fade", "Shrink", "Pulse"],
        (true, false) => ["Pen", "Draw", "Const", "Fade", "Out", "In"],
        (false, true) => ["钢笔", "手绘", "恒定", "淡入淡出", "缩小", "脉冲"],
        (false, false) => ["钢笔", "手绘", "恒定", "淡入淡出", "淡出", "淡入"],
    };
    let card = curve_card(w, 168.0);
    let mut x = card[0] + 8.0;
    let mut out = [("", 0.0, 0.0); 6];
    for (i, label) in labels.iter().enumerate() {
        let bw = if label.is_ascii() {
            ((label.len() as f32) * 5.8 + 14.0).max(34.0)
        } else if label.chars().count() >= 4 {
            48.0
        } else {
            36.0
        };
        out[i] = (*label, x, bw);
        x += bw + if i == 0 { 2.0 } else if i == 1 { 10.0 } else { 4.0 };
    }
    out
}

pub fn render_pixels(param_id: &str, width: u32, height: u32, state: &str) -> Option<Vec<u8>> {
    let w = width.clamp(1, 1024) as usize;
    let h = height.clamp(1, 1024) as usize;
    match param_id {
        "size_curve_ui" => Some(render_curve_pixels(w, h, true)),
        "opacity_curve_ui" => Some(render_curve_pixels(w, h, false)),
        "color_ramp_ui" => Some(render_ramp_pixels(w, h, state)),
        _ => None,
    }
}

fn render_curve_pixels(w: usize, h: usize, is_size: bool) -> Vec<u8> {
    let mut rgba = vec![0u8; w * h * 4];
    let (gx, gy, gw, gh) = curve_layout(w as f32, h as f32);
    let well = [gx - 2.0, gy - 6.0, gx + gw + 2.0, gy + gh + 6.0];
    let x0 = (well[0] - 2.0).floor().max(0.0) as usize;
    let x1 = (well[2] + 2.0).ceil().min(w as f32) as usize;
    let y0 = (well[1] - 2.0).floor().max(0.0) as usize;
    let y1 = (well[3] + 2.0).ceil().min(h as f32) as usize;
    let rim = if is_size { BRAND_TEAL } else { BRAND_COBALT };

    for y in y0..y1 {
        let py = y as f32 + 0.5;
        let vt = ((py - gy) / gh).clamp(0.0, 1.0);
        for x in x0..x1 {
            let px = x as f32 + 0.5;
            let d = sd_round_rect(px, py, well, 8.0);
            if d < 1.0 {
                let cov = (0.5 - d).clamp(0.0, 1.0);
                let mut cr = OBSIDIAN_WELL[0] + 0.008 * vt;
                let mut cg = OBSIDIAN_WELL[1] + 0.010 * vt;
                let mut cb = OBSIDIAN_WELL[2] + 0.014 * vt;
                if !is_size {
                    let cx = ((px - gx) / 10.0).floor() as i32;
                    let cy = ((py - gy) / 10.0).floor() as i32;
                    if (cx + cy) & 1 == 0 {
                        cr += 0.018;
                        cg += 0.020;
                        cb += 0.028;
                    }
                }
                if d > -2.0 && d < 0.8 {
                    let edge_a = smoothstep(-2.0, -0.7, d) * (1.0 - smoothstep(-0.3, 0.4, d));
                    cr += (0.04 + 0.07 * rim[0]) * edge_a;
                    cg += (0.04 + 0.07 * rim[1]) * edge_a;
                    cb += (0.05 + 0.07 * rim[2]) * edge_a;
                }
                composite_px(&mut rgba, (y * w + x) * 4, cr, cg, cb, cov);
            }
        }
    }
    rgba
}

fn render_ramp_pixels(w: usize, h: usize, state: &str) -> Vec<u8> {
    let mut rgba = vec![0u8; w * h * 4];
    let rs = parse_ramp(state);
    let (card, _, bar, sy0, s_step, strip_h) = ramp_layout(w as f32, h as f32);

    // Rounded main gradient bar with subtle checkerboard behind alpha stops.
    let bw = (bar[2] - bar[0]).max(1.0);
    let bx0 = (bar[0] - 2.0).floor().max(0.0) as usize;
    let bx1 = (bar[2] + 2.0).ceil().min(w as f32) as usize;
    let by0 = (bar[1] - 2.0).floor().max(0.0) as usize;
    let by1 = (bar[3] + 2.0).ceil().min(h as f32) as usize;
    for y in by0..by1 {
        let py = y as f32 + 0.5;
        let vt = ((py - bar[1]) / (bar[3] - bar[1]).max(1.0)).clamp(0.0, 1.0);
        for x in bx0..bx1 {
            let px = x as f32 + 0.5;
            let d = sd_round_rect(px, py, bar, 7.0);
            if d < 1.0 {
                let cov = (0.5 - d).clamp(0.0, 1.0);
                let u = ((px - bar[0]) / bw).clamp(0.0, 1.0);
                let col = eval_ramp_stops(&rs.stops, u);
                let ck = ((((px - bar[0]) / 7.0).floor() as i32
                    + ((py - bar[1]) / 7.0).floor() as i32)
                    & 1)
                    == 0;
                let bg = if ck { 0.14 } else { 0.08 };
                let a = col[3].clamp(0.0, 1.0);
                let sheen = 1.03 - 0.08 * vt;
                let mut cr = (bg * (1.0 - a) + col[0] * a) * sheen;
                let mut cg = (bg * (1.0 - a) + col[1] * a) * sheen;
                let mut cb = (bg * (1.0 - a) + col[2] * a) * sheen;
                if d > -2.0 && d < 0.8 {
                    let edge_a = smoothstep(-2.0, -0.7, d) * (1.0 - smoothstep(-0.3, 0.4, d));
                    cr = cr * (1.0 - edge_a * 0.48) + BRAND_TEAL[0] * 0.52 * edge_a * 0.48;
                    cg = cg * (1.0 - edge_a * 0.48) + BRAND_TEAL[1] * 0.52 * edge_a * 0.48;
                    cb = cb * (1.0 - edge_a * 0.48) + BRAND_TEAL[2] * 0.52 * edge_a * 0.48;
                }
                composite_px(&mut rgba, (y * w + x) * 4, cr, cg, cb, cov);
            }
        }
    }

    // 4 SDF-rounded H / S / V / A capsule slider tracks.
    let sel_rgb = rs.stops.get(rs.sel).map(|s| [s.c[0], s.c[1], s.c[2]]).unwrap_or([1.0; 3]);
    let (sh, ss, sv) = rgb_to_hsv(sel_rgb);
    let sx0 = card[0] + 24.0;
    let sx1 = card[2] - 10.0;
    let sw = (sx1 - sx0).max(1.0);
    let rad = strip_h * 0.5;
    for si in 0..4 {
        let yy = sy0 + si as f32 * s_step;
        let rect = [sx0, yy, sx1, yy + strip_h];
        let x0 = (rect[0] - 2.0).floor().max(0.0) as usize;
        let x1 = (rect[2] + 2.0).ceil().min(w as f32) as usize;
        let y0 = (rect[1] - 2.0).floor().max(0.0) as usize;
        let y1 = (rect[3] + 2.0).ceil().min(h as f32) as usize;
        for y in y0..y1 {
            let py = y as f32 + 0.5;
            let vt = ((py - rect[1]) / strip_h).clamp(0.0, 1.0);
            for x in x0..x1 {
                let px = x as f32 + 0.5;
                let d = sd_round_rect(px, py, rect, rad);
                if d < 1.0 {
                    let cov = (0.5 - d).clamp(0.0, 1.0);
                    let u = ((px - rect[0]) / sw).clamp(0.0, 1.0);
                    let mut rgb = match si {
                        0 => hsv_to_rgb(u, 0.90, 0.94),
                        1 => hsv_to_rgb(sh, u, sv.max(0.18)),
                        2 => hsv_to_rgb(sh, ss, u),
                        _ => {
                            let ck = ((((px - rect[0]) / 5.0).floor() as i32
                                + ((py - rect[1]) / 5.0).floor() as i32)
                                & 1)
                                == 0;
                            let bg = if ck { 0.20 } else { 0.09 };
                            [
                                bg * (1.0 - u) + sel_rgb[0] * u,
                                bg * (1.0 - u) + sel_rgb[1] * u,
                                bg * (1.0 - u) + sel_rgb[2] * u,
                            ]
                        }
                    };
                    let shade = 0.92 + 0.14 * vt;
                    for ch in &mut rgb {
                        *ch *= shade;
                    }
                    if d > -1.8 && d < 0.7 {
                        let edge_a = smoothstep(-1.8, -0.6, d) * (1.0 - smoothstep(-0.25, 0.35, d));
                        rgb[0] = rgb[0] * (1.0 - edge_a * 0.34) + 0.16 * edge_a * 0.34;
                        rgb[1] = rgb[1] * (1.0 - edge_a * 0.34) + 0.20 * edge_a * 0.34;
                        rgb[2] = rgb[2] * (1.0 - edge_a * 0.34) + 0.26 * edge_a * 0.34;
                    }
                    composite_px(&mut rgba, (y * w + x) * 4, rgb[0], rgb[1], rgb[2], cov);
                }
            }
        }
    }

    rgba
}

pub fn draw(param_id: &str, size: [f32; 2], state: &str) -> Value {
    let w = size[0].max(120.0);
    let h = size[1].max(64.0);
    match param_id {
        "size_curve_ui" => draw_curve(w, h, state, true),
        "opacity_curve_ui" => draw_curve(w, h, state, false),
        "color_ramp_ui" => draw_ramp(w, h, state),
        _ => json!([]),
    }
}

fn draw_curve(w: f32, h: f32, state: &str, is_size: bool) -> Value {
    let en = is_en();
    let cs = parse_curve(state, is_size);
    let card = curve_card(w, h);
    let (gx, gy, gw, gh) = curve_layout(w, h);
    let (accent, glow_top, glow_bot) = if is_size {
        (BRAND_TEAL, [0.27, 0.83, 0.86, 0.38], [0.05, 0.16, 0.20, 0.03])
    } else {
        (BRAND_COBALT, [0.36, 0.55, 1.0, 0.38], [0.06, 0.10, 0.26, 0.03])
    };
    let right_limit = if w >= 480.0 { card[2] - 6.0 } else { (w - 30.0).max(card[0] + 100.0) };

    let mut ops = Vec::with_capacity(96);
    let pills = toolbar_pills(w, is_size);
    ops.push(json!({
        "kind":"rect","min":[pills[0].1-2.0, card[1]+4.0],"max":[pills[1].1+pills[1].2+2.0, card[1]+25.0],
        "fill":OBSIDIAN_TOGGLE,"rounding":8.0
    }));
    for (idx, (label, px, pw)) in pills.iter().enumerate() {
        if *px + *pw > right_limit {
            continue;
        }
        let active = (idx == 0 && cs.mode == "pen") || (idx == 1 && cs.mode == "draw");
        if idx < 2 {
            if active {
                ops.push(json!({
                    "kind":"rect","min":[px, card[1]+6.0],"max":[px+pw, card[1]+23.0],
                    "fill":[accent[0]*0.24, accent[1]*0.24, accent[2]*0.24, 1.0],
                    "stroke":[accent[0], accent[1], accent[2], 0.68],"stroke_width":0.85,"rounding":6.5
                }));
            }
            ops.push(json!({
                "kind":"text","at":[px+pw*0.5, card[1]+14.5],"text":label,"size":9.2,
                "color": if active { accent } else { [0.60,0.65,0.74,0.88] },
                "align":"center"
            }));
        } else {
            ops.push(json!({
                "kind":"rect","min":[px, card[1]+6.0],"max":[px+pw, card[1]+23.0],
                "fill":OBSIDIAN_PILL,"stroke":OBSIDIAN_RIM,"stroke_width":0.7,"rounding":6.5
            }));
            ops.push(json!({
                "kind":"text","at":[px+pw*0.5, card[1]+14.5],"text":label,"size":8.9,
                "color":[0.80,0.85,0.92,0.92],"align":"center"
            }));
        }
    }

    // Subtle 4x4 dashed grid + mono axis labels.
    for i in 1..4 {
        let f = i as f32 * 0.25;
        let xx = gx + gw * f;
        let yy = gy + gh * f;
        ops.push(json!({"kind":"polyline","points":[[xx,gy+2.0],[xx,gy+gh-2.0]],"stroke":[0.72,0.84,0.96, if i == 2 { 0.14 } else { 0.06 }],"stroke_width":0.7,"dashed": i != 2}));
        ops.push(json!({"kind":"polyline","points":[[gx+2.0,yy],[gx+gw-2.0,yy]],"stroke":[0.72,0.84,0.96, if i == 2 { 0.14 } else { 0.06 }],"stroke_width":0.7,"dashed": i != 2}));
    }
    ops.push(json!({"kind":"text","at":[gx-5.0,gy+5.0],"text":"1","size":8.5,"color":[0.50,0.57,0.66,0.90],"align":"right","mono":true}));
    ops.push(json!({"kind":"text","at":[gx-5.0,gy+gh*0.5],"text":".5","size":8.5,"color":[0.50,0.57,0.66,0.90],"align":"right","mono":true}));
    ops.push(json!({"kind":"text","at":[gx-5.0,gy+gh-4.0],"text":"0","size":8.5,"color":[0.50,0.57,0.66,0.90],"align":"right","mono":true}));

    let steps = 56usize;
    let mut curve_pts = Vec::with_capacity(steps + 1);
    let mut vertices = Vec::with_capacity((steps + 1) * 2);
    let mut indices = Vec::with_capacity(steps * 6);
    for i in 0..=steps {
        let u = i as f32 / steps as f32;
        let yv = eval_curve_pts(&cs.pts, u);
        let px = gx + u * gw;
        let py = gy + (1.0 - yv) * gh;
        curve_pts.push([px, py]);
        let top_a = (glow_top[3] * (0.40 + 0.60 * yv)).clamp(0.05, 0.56);
        vertices.push([px, py, glow_top[0], glow_top[1], glow_top[2], top_a]);
        vertices.push([px, gy + gh - 1.0, glow_bot[0], glow_bot[1], glow_bot[2], glow_bot[3]]);
        if i > 0 {
            let b = (i * 2) as u32;
            indices.extend_from_slice(&[b - 2, b - 1, b, b - 1, b + 1, b]);
        }
    }
    ops.push(json!({"kind":"mesh","vertices":vertices,"indices":indices}));
    ops.push(json!({"kind":"polyline","points":curve_pts,"stroke":[accent[0],accent[1],accent[2],0.26],"stroke_width":5.5}));
    ops.push(json!({"kind":"polyline","points":curve_pts,"stroke":accent,"stroke_width":2.0}));

    for (i, pt) in cs.pts.iter().enumerate() {
        let px = gx + pt[0] * gw;
        let py = gy + (1.0 - pt[1]) * gh;
        let is_sel = cs.sel == Some(i) || cs.drag == Some(i);
        if is_sel {
            ops.push(json!({"kind":"circle","center":[px,py],"radius":9.5,"fill":[accent[0],accent[1],accent[2],0.25]}));
        }
        ops.push(json!({"kind":"circle","center":[px,py+1.2],"radius": if is_sel { 6.2 } else { 5.2 },"fill":[0,0,0,0.44]}));
        ops.push(json!({
            "kind":"circle","center":[px,py],"radius": if is_sel { 5.8 } else { 5.0 },
            "fill":[0.055,0.062,0.078,1.0],
            "stroke": if is_sel { [1.0,1.0,1.0,1.0] } else { accent },
            "stroke_width": if is_sel { 1.9 } else { 1.6 }
        }));
    }

    let foot_y = card[3] - 9.5;
    let left_txt = if let Some(idx) = cs.sel.and_then(|s| cs.pts.get(s)) {
        format!("t {:.2} · v {:.2}", idx[0], idx[1])
    } else if en {
        "Shift Snap · DblClick Del".to_string()
    } else {
        "Shift 吸附 · 双击删点".to_string()
    };
    ops.push(json!({"kind":"text","at":[gx, foot_y],"text":left_txt,"size":8.6,"color":[0.54,0.60,0.70,0.88],"align":"left","mono":cs.sel.is_some()}));
    let badge = if en {
        format!("{} pts · {}", cs.pts.len(), if cs.mode == "draw" { "Draw" } else { "Pen" })
    } else {
        format!("{} 点 · {}", cs.pts.len(), if cs.mode == "draw" { "手绘" } else { "钢笔" })
    };
    ops.push(json!({"kind":"text","at":[gx+gw, foot_y],"text":badge,"size":8.6,"color":[0.58,0.66,0.76,0.90],"align":"right"}));

    Value::Array(ops)
}

fn draw_ramp(w: f32, h: f32, state: &str) -> Value {
    let en = is_en();
    let rs = parse_ramp(state);
    let (card, reset_btn, bar, sy0, s_step, strip_h) = ramp_layout(w, h);
    let bw = (bar[2] - bar[0]).max(1.0);
    let sel_c = rs.stops.get(rs.sel).map(|s| s.c).unwrap_or([1.0; 4]);
    let sel_rgb = [sel_c[0], sel_c[1], sel_c[2]];
    let sel_alpha = sel_c[3].clamp(0.0, 1.0);
    let (sh, ss, sv) = rgb_to_hsv(sel_rgb);
    let hex = format!(
        "#{:02X}{:02X}{:02X}",
        (sel_rgb[0] * 255.0).round().clamp(0.0, 255.0) as u8,
        (sel_rgb[1] * 255.0).round().clamp(0.0, 255.0) as u8,
        (sel_rgb[2] * 255.0).round().clamp(0.0, 255.0) as u8
    );
    let alpha_pct = (sel_alpha * 100.0).round() as u32;
    let info_txt = if en {
        format!("{hex} · {} stops · A{alpha_pct}%", rs.stops.len())
    } else {
        format!("{hex} · {} 色标 · A{alpha_pct}%", rs.stops.len())
    };
    let reset_txt = if en { "Reset" } else { "复位" };

    let mut ops = Vec::with_capacity(64);
    let top_cy = card[1] + 13.5;
    ops.push(json!({"kind":"circle","center":[bar[0]+6.0, top_cy],"radius":5.5,"fill":[sel_rgb[0],sel_rgb[1],sel_rgb[2],sel_alpha.max(0.25)],"stroke":BRAND_TEAL,"stroke_width":0.95}));
    ops.push(json!({"kind":"text","at":[bar[0]+16.0, top_cy],"text":info_txt,"size":8.8,"color":[0.76,0.82,0.90,0.92],"align":"left","mono":true}));
    ops.push(json!({
        "kind":"rect","min":[reset_btn[0],reset_btn[1]],"max":[reset_btn[2],reset_btn[3]],
        "fill":OBSIDIAN_PILL,"stroke":[BRAND_TEAL[0],BRAND_TEAL[1],BRAND_TEAL[2],0.45],"stroke_width":0.8,"rounding":8.0
    }));
    ops.push(json!({"kind":"text","at":[(reset_btn[0]+reset_btn[2])*0.5, top_cy],"text":reset_txt,"size":8.7,"color":[0.86,0.92,0.96,0.94],"align":"center"}));

    // Stop pins right underneath gradient bar.
    let pin_y = bar[3] + 5.5;
    for (i, st) in rs.stops.iter().enumerate() {
        let sx = bar[0] + st.t * bw;
        let is_sel = i == rs.sel;
        ops.push(json!({
            "kind":"polyline","points":[[sx, bar[3]+0.5],[sx-5.2, pin_y+6.0],[sx+5.2, pin_y+6.0]],
            "closed":true,"fill":[0,0,0,0.42]
        }));
        ops.push(json!({
            "kind":"polyline","points":[[sx, bar[3]-0.5],[sx-4.8, pin_y+5.0],[sx+4.8, pin_y+5.0]],
            "closed":true,"fill":st.c,
            "stroke": if is_sel { BRAND_TEAL } else { [0.16,0.19,0.25,0.95] },
            "stroke_width": if is_sel { 1.7 } else { 0.9 }
        }));
    }

    // Tactile circular thumbs + H / S / V / A mono labels.
    let sx0 = card[0] + 24.0;
    let sx1 = card[2] - 10.0;
    let sw = (sx1 - sx0).max(1.0);
    for (si, (lbl, val)) in [("H", sh), ("S", ss), ("V", sv), ("A", sel_alpha)].iter().enumerate() {
        let yy = sy0 + si as f32 * s_step;
        let cy = yy + strip_h * 0.5;
        let lbl_col = if si == 3 { BRAND_TEAL } else { [0.58, 0.65, 0.74, 0.90] };
        ops.push(json!({"kind":"text","at":[card[0]+13.0, cy],"text":lbl,"size":8.4,"color":lbl_col,"align":"center","mono":true}));
        let kx = sx0 + val.clamp(0.0, 1.0) * sw;
        let tr = (strip_h * 0.5).clamp(4.8, 6.0);
        ops.push(json!({"kind":"circle","center":[kx, cy+1.0],"radius":tr + 0.6,"fill":[0,0,0,0.45]}));
        ops.push(json!({"kind":"circle","center":[kx, cy],"radius":tr,"fill":[0.95,0.98,1.0,1.0],"stroke": if si == 3 { BRAND_TEAL } else { [0.12,0.15,0.20,0.95] },"stroke_width":1.2}));
    }

    Value::Array(ops)
}

pub fn handle_event(param_id: &str, state: &str, event: &Value) -> Value {
    let w = event.get("width").and_then(|v| v.as_f64()).unwrap_or(380.0) as f32;
    let h = event.get("height").and_then(|v| v.as_f64()).unwrap_or(168.0) as f32;
    let x = event.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let y = event.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let shift = event.get("shift").and_then(|v| v.as_bool()).unwrap_or(false);
    let kind = event.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let button = event.get("button").and_then(|v| v.as_str()).unwrap_or("none");

    match param_id {
        "size_curve_ui" => handle_curve_event(param_id, state, true, w, h, x, y, shift, kind, button),
        "opacity_curve_ui" => handle_curve_event(param_id, state, false, w, h, x, y, shift, kind, button),
        "color_ramp_ui" => handle_ramp_event(param_id, state, w, h, x, y, shift, kind, button),
        _ => json!({"setParams":[],"repaint":false}),
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_curve_event(
    param_id: &str,
    state: &str,
    is_size: bool,
    w: f32,
    h: f32,
    x: f32,
    y: f32,
    shift: bool,
    kind: &str,
    button: &str,
) -> Value {
    let mut cs = parse_curve(state, is_size);
    let card = curve_card(w, h);
    let (gx, gy, gw, gh) = curve_layout(w, h);
    let pills = toolbar_pills(w, is_size);
    let right_limit = if w >= 480.0 { card[2] - 6.0 } else { (w - 30.0).max(card[0] + 100.0) };
    let mut changed = false;

    let find_near = |pts: &[[f32; 2]]| -> Option<usize> {
        let mut best = None;
        let mut best_d = 11.0_f32;
        for (i, p) in pts.iter().enumerate() {
            let px = gx + p[0] * gw;
            let py = gy + (1.0 - p[1]) * gh;
            let d = (x - px).hypot(y - py);
            if d < best_d {
                best_d = d;
                best = Some(i);
            }
        }
        best
    };

    if kind == "hover" {
        let cursor = if y <= card[1] + 26.0
            && pills
                .iter()
                .any(|(_, px, pw)| *px + *pw <= right_limit && x >= *px && x <= *px + *pw)
        {
            "pointer"
        } else if x >= gx && x <= gx + gw && y >= gy && y <= gy + gh {
            if cs.mode == "draw" {
                "crosshair"
            } else if find_near(&cs.pts).is_some() {
                "grab"
            } else {
                "crosshair"
            }
        } else {
            "default"
        };
        return json!({"setParams":[],"cursor":cursor,"repaint":false});
    }

    if kind == "down" && y <= card[1] + 26.0 {
        for (idx, (_, px, pw)) in pills.iter().enumerate() {
            if *px + *pw <= right_limit && x >= *px && x <= *px + *pw {
                if idx == 0 {
                    cs.mode = "pen".into();
                } else if idx == 1 {
                    cs.mode = "draw".into();
                } else {
                    cs.pts = curve_preset_pts(idx - 2, is_size);
                    cs.active = true;
                    cs.sel = None;
                }
                cs.drag = None;
                changed = true;
                break;
            }
        }
    } else {
        let mut u = ((x - gx) / gw).clamp(0.0, 1.0);
        let mut v = (1.0 - (y - gy) / gh).clamp(0.0, 1.0);
        if shift && cs.mode == "pen" {
            u = (u * 20.0).round() / 20.0;
            v = (v * 20.0).round() / 20.0;
        }
        match kind {
            "down" if x >= gx - 6.0 && x <= gx + gw + 6.0 && y >= gy - 6.0 && y <= gy + gh + 6.0 => {
                cs.active = true;
                if button == "secondary" {
                    if let Some(hit) = find_near(&cs.pts) {
                        if hit > 0 && hit + 1 < cs.pts.len() && cs.pts.len() > 2 {
                            cs.pts.remove(hit);
                            cs.sel = None;
                            cs.drag = None;
                            changed = true;
                        }
                    }
                } else if cs.mode == "draw" {
                    freehand_paint(&mut cs.pts, u, v);
                    cs.drag = Some(usize::MAX);
                    changed = true;
                } else if let Some(hit) = find_near(&cs.pts) {
                    cs.sel = Some(hit);
                    cs.drag = Some(hit);
                    changed = true;
                } else {
                    cs.pts.push([u, v]);
                    normalize_curve_pts(&mut cs.pts);
                    let new_idx = cs
                        .pts
                        .iter()
                        .position(|p| (p[0] - u).abs() < 1e-4 && (p[1] - v).abs() < 1e-4);
                    cs.sel = new_idx;
                    cs.drag = new_idx;
                    changed = true;
                }
            }
            "doubleClick" => {
                if let Some(hit) = find_near(&cs.pts) {
                    if hit > 0 && hit + 1 < cs.pts.len() && cs.pts.len() > 2 {
                        cs.pts.remove(hit);
                        cs.active = true;
                        cs.sel = None;
                        cs.drag = None;
                        changed = true;
                    }
                }
            }
            "drag" => {
                if let Some(d_idx) = cs.drag {
                    cs.active = true;
                    if d_idx == usize::MAX || cs.mode == "draw" {
                        freehand_paint(&mut cs.pts, u, v);
                        changed = true;
                    } else if d_idx < cs.pts.len() {
                        let last = cs.pts.len() - 1;
                        let new_x = if d_idx == 0 {
                            0.0
                        } else if d_idx == last {
                            1.0
                        } else {
                            let lo = cs.pts[d_idx - 1][0] + 0.015;
                            let hi = cs.pts[d_idx + 1][0] - 0.015;
                            u.clamp(lo.min(hi), hi.max(lo))
                        };
                        cs.pts[d_idx] = [new_x, v];
                        cs.sel = Some(d_idx);
                        changed = true;
                    }
                }
            }
            "up" => {
                if cs.drag.is_some() {
                    cs.drag = None;
                    changed = true;
                }
            }
            _ => {}
        }
    }

    if changed {
        let s = serde_json::to_string(&cs).unwrap_or_else(|_| state.to_string());
        json!({
            "setParams": [{"id": param_id, "value": s}],
            "cursor": if cs.mode == "draw" { "crosshair" } else { "grabbing" },
            "repaint": true
        })
    } else {
        json!({"setParams":[],"cursor": if cs.mode == "draw" { "crosshair" } else { "default" },"repaint":false})
    }
}

fn freehand_paint(pts: &mut Vec<[f32; 2]>, u: f32, v: f32) {
    if pts.len() != 17 {
        let old = pts.clone();
        pts.clear();
        for i in 0..17 {
            let x = i as f32 / 16.0;
            pts.push([x, eval_curve_pts(&old, x)]);
        }
    }
    let idx = (u.clamp(0.0, 1.0) * 16.0).round() as usize;
    let idx = idx.min(16);
    pts[idx][1] = v.clamp(0.0, 1.0);
    if idx > 0 {
        pts[idx - 1][1] = pts[idx - 1][1] * 0.55 + v.clamp(0.0, 1.0) * 0.45;
    }
    if idx < 16 {
        pts[idx + 1][1] = pts[idx + 1][1] * 0.55 + v.clamp(0.0, 1.0) * 0.45;
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_ramp_event(
    param_id: &str,
    state: &str,
    w: f32,
    h: f32,
    x: f32,
    y: f32,
    shift: bool,
    kind: &str,
    button: &str,
) -> Value {
    let mut rs = parse_ramp(state);
    let (card, reset_btn, bar, sy0, s_step, _strip_h) = ramp_layout(w, h);
    let bw = (bar[2] - bar[0]).max(1.0);
    let sx0 = card[0] + 24.0;
    let sx1 = card[2] - 10.0;
    let sw = (sx1 - sx0).max(1.0);
    let mut t_bar = ((x - bar[0]) / bw).clamp(0.0, 1.0);
    if shift {
        t_bar = (t_bar * 20.0).round() / 20.0;
    }
    let t_hsva = ((x - sx0) / sw).clamp(0.0, 1.0);
    let mut changed = false;

    let find_stop = |stops: &[RampStop]| -> Option<usize> {
        let mut best = None;
        let mut best_d = 9.0_f32;
        for (i, st) in stops.iter().enumerate() {
            let sx = bar[0] + st.t * bw;
            let d = (x - sx).abs();
            if d < best_d {
                best_d = d;
                best = Some(i);
            }
        }
        best
    };

    if kind == "hover" {
        let cursor = if hit_rect(x, y, reset_btn, 0.0) {
            "pointer"
        } else if y >= bar[1] && y <= bar[3] && x >= bar[0] && x <= bar[2] {
            "crosshair"
        } else if y > bar[3] && y <= sy0 - 2.0 && find_stop(&rs.stops).is_some() {
            "grab"
        } else if y >= sy0 - 3.0 && y <= sy0 + s_step * 4.0 && x >= sx0 - 4.0 && x <= sx1 + 4.0 {
            "resizeHorizontal"
        } else {
            "default"
        };
        return json!({"setParams":[],"cursor":cursor,"repaint":false});
    }

    match kind {
        "down" => {
            if hit_rect(x, y, reset_btn, 1.0) {
                rs.active = true;
                rs.stops = default_ramp_stops();
                rs.sel = 0;
                rs.drag = None;
                rs.drag_bar = None;
                changed = true;
            } else if y >= bar[1] && y <= bar[3] && x >= bar[0] && x <= bar[2] {
                rs.active = true;
                let col = eval_ramp_stops(&rs.stops, t_bar);
                if rs.stops.len() < MAX_RAMP_STOPS {
                    rs.stops.push(RampStop { t: t_bar, c: col });
                    normalize_stops(&mut rs.stops);
                    rs.sel = rs.stops.iter().position(|s| (s.t - t_bar).abs() < 1e-4).unwrap_or(0);
                    rs.drag = Some(rs.sel);
                    changed = true;
                }
            } else if y > bar[3] && y <= sy0 - 2.0 {
                if let Some(hit) = find_stop(&rs.stops) {
                    if button == "secondary" && rs.stops.len() > 2 {
                        rs.stops.remove(hit);
                        rs.sel = rs.sel.min(rs.stops.len() - 1);
                        rs.active = true;
                    } else {
                        rs.sel = hit;
                        rs.drag = Some(hit);
                    }
                    changed = true;
                }
            } else if y >= sy0 - 3.0 && y <= sy0 + s_step * 4.0 && x >= sx0 - 4.0 && x <= sx1 + 4.0 {
                let bar_idx = (((y - sy0) / s_step).floor().clamp(0.0, 3.0)) as u8;
                rs.active = true;
                rs.drag_bar = Some(bar_idx);
                apply_hsva_bar(&mut rs, bar_idx, t_hsva);
                changed = true;
            }
        }
        "doubleClick" => {
            if y > bar[3] && y <= sy0 - 2.0 && rs.stops.len() > 2 {
                if let Some(hit) = find_stop(&rs.stops) {
                    rs.stops.remove(hit);
                    rs.sel = rs.sel.min(rs.stops.len() - 1);
                    rs.active = true;
                    changed = true;
                }
            }
        }
        "drag" => {
            if let Some(di) = rs.drag {
                if di < rs.stops.len() {
                    rs.active = true;
                    let col = rs.stops[di].c;
                    rs.stops[di].t = t_bar;
                    normalize_stops(&mut rs.stops);
                    rs.sel = rs
                        .stops
                        .iter()
                        .position(|s| (s.t - t_bar).abs() < 1e-4 && s.c == col)
                        .unwrap_or(di.min(rs.stops.len() - 1));
                    rs.drag = Some(rs.sel);
                    changed = true;
                }
            } else if let Some(bar_idx) = rs.drag_bar {
                rs.active = true;
                apply_hsva_bar(&mut rs, bar_idx, t_hsva);
                changed = true;
            }
        }
        "up" => {
            if rs.drag.is_some() || rs.drag_bar.is_some() {
                rs.drag = None;
                rs.drag_bar = None;
                changed = true;
            }
        }
        _ => {}
    }

    if changed {
        let s = serde_json::to_string(&rs).unwrap_or_else(|_| state.to_string());
        json!({"setParams":[{"id": param_id, "value": s}],"cursor":"grabbing","repaint":true})
    } else {
        json!({"setParams":[],"repaint":false})
    }
}

fn apply_hsva_bar(rs: &mut RampState, bar_idx: u8, t: f32) {
    if let Some(st) = rs.stops.get_mut(rs.sel) {
        if bar_idx == 3 {
            st.c[3] = t.clamp(0.0, 1.0);
            return;
        }
        let (mut h, mut s, mut v) = rgb_to_hsv([st.c[0], st.c[1], st.c[2]]);
        match bar_idx {
            0 => h = t.clamp(0.0, 0.9999),
            1 => s = t.clamp(0.0, 1.0),
            _ => v = t.clamp(0.0, 1.0),
        }
        let rgb = hsv_to_rgb(h, s, v);
        st.c = [rgb[0], rgb[1], rgb[2], st.c[3]];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curve_and_ramp_render_smoke() {
        let px_c = render_pixels("size_curve_ui", 420, 184, &default_size_curve_json()).unwrap();
        assert_eq!(px_c.len(), 420 * 184 * 4);
        assert_eq!(px_c[3], 0);
        let px_r = render_pixels("color_ramp_ui", 420, 162, &default_ramp_json()).unwrap();
        assert_eq!(px_r.len(), 420 * 162 * 4);
        assert_eq!(px_r[3], 0);
        let px_r_140 = render_pixels("color_ramp_ui", 420, 140, &default_ramp_json()).unwrap();
        assert_eq!(px_r_140.len(), 420 * 140 * 4);
        let ops_c = draw("size_curve_ui", [420.0, 184.0], &default_size_curve_json());
        assert!(ops_c.as_array().unwrap().len() > 20);
        let ops_r = draw("color_ramp_ui", [420.0, 162.0], &default_ramp_json());
        assert!(ops_r.as_array().unwrap().len() > 18);
        assert!(bake_curve_lut("", true).is_some());
        assert!(bake_ramp("").is_some());
    }

    #[test]
    fn ramp_alpha_bar_updates_selected_stop_alpha_without_shifting_rgb() {
        let init = default_ramp_json();
        let orig = parse_ramp(&init).stops[0].c;
        let (card, _, _, sy0, s_step, strip_h) = ramp_layout(420.0, 162.0);
        let sx0 = card[0] + 24.0;
        let sx1 = card[2] - 10.0;
        let click_x = sx0 + (sx1 - sx0) * 0.25;
        let click_y = sy0 + 3.0 * s_step + strip_h * 0.5;
        let ev = json!({
            "kind": "down",
            "button": "primary",
            "width": 420.0,
            "height": 162.0,
            "x": click_x,
            "y": click_y,
            "shift": false
        });
        let resp = handle_event("color_ramp_ui", &init, &ev);
        assert_eq!(resp["repaint"], true);
        let next_state = resp["setParams"][0]["value"].as_str().unwrap();
        let updated = parse_ramp(next_state).stops[0].c;
        assert!((updated[3] - 0.25).abs() < 0.02, "alpha={}", updated[3]);
        assert!((updated[0] - orig[0]).abs() < 1e-4);
        assert!((updated[1] - orig[1]).abs() < 1e-4);
        assert!((updated[2] - orig[2]).abs() < 1e-4);
    }
}
