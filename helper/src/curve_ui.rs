// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! Pure-Rust interactive `custom_ui` editors for `mos_particular`:
//! - `size_curve_ui` / `opacity_curve_ui`: pen-node & freehand curve editors with luminous glow fill
//! - `color_ramp_ui`: multi-stop Color Over Life gradient ramp with inline HSV stop editor
//!
//! State is serialized as compact JSON directly inside each `custom_ui` parameter string so it
//! persists inside `.ecproj`, supports Undo/Redo, and decouples cleanly from any host UI framework.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const CURVE_LUT_LEN: usize = 65;
pub const MAX_RAMP_STOPS: usize = 12;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CurveState {
    #[serde(default = "default_curve_mode")]
    pub mode: String, // "pen" | "draw"
    #[serde(default)]
    pub active: bool, // false => fall back to popup preset
    #[serde(default)]
    pub pts: Vec<[f32; 2]>, // sorted by x in [0, 1], y in [0, 1]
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
    #[serde(default)]
    pub active: bool, // false => fall back to color_start / mid / end
    #[serde(default)]
    pub stops: Vec<RampStop>,
    #[serde(default)]
    pub sel: usize,
    #[serde(default)]
    pub drag: Option<usize>,
    #[serde(default)]
    pub drag_bar: Option<u8>, // 0=hue, 1=sat, 2=val
}

pub fn default_size_curve_json() -> String {
    serde_json::to_string(&CurveState {
        mode: "pen".into(),
        active: false,
        pts: vec![[0.0, 0.0], [0.22, 1.0], [0.68, 0.9], [1.0, 0.0]],
        sel: None,
        drag: None,
    })
    .unwrap_or_default()
}

pub fn default_opacity_curve_json() -> String {
    serde_json::to_string(&CurveState {
        mode: "pen".into(),
        active: false,
        pts: vec![[0.0, 0.0], [0.16, 1.0], [0.72, 1.0], [1.0, 0.0]],
        sel: None,
        drag: None,
    })
    .unwrap_or_default()
}

pub fn default_ramp_json() -> String {
    serde_json::to_string(&RampState {
        active: false,
        stops: vec![
            RampStop { t: 0.0, c: [1.0, 0.92, 0.72, 1.0] },
            RampStop { t: 0.5, c: [1.0, 0.52, 0.18, 1.0] },
            RampStop { t: 1.0, c: [0.45, 0.16, 0.65, 1.0] },
        ],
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
        stops: vec![
            RampStop { t: 0.0, c: [1.0, 0.92, 0.72, 1.0] },
            RampStop { t: 0.5, c: [1.0, 0.52, 0.18, 1.0] },
            RampStop { t: 1.0, c: [0.45, 0.16, 0.65, 1.0] },
        ],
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

/// Smooth Catmull-Rom spline evaluation clamped to `[0, 1]`.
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
    if state.trim().is_empty() {
        return None;
    }
    let s: CurveState = serde_json::from_str(state).ok()?;
    if !s.active || s.pts.len() < 2 {
        return None;
    }
    let mut pts = s.pts;
    normalize_curve_pts(&mut pts);
    let _ = is_size;
    let mut lut = [1.0f32; CURVE_LUT_LEN];
    for (i, slot) in lut.iter_mut().enumerate() {
        let x = i as f32 / (CURVE_LUT_LEN - 1) as f32;
        *slot = eval_curve_pts(&pts, x);
    }
    Some(lut)
}

pub fn bake_ramp(state: &str) -> Option<([(f32, [f32; 4]); MAX_RAMP_STOPS], usize)> {
    if state.trim().is_empty() {
        return None;
    }
    let mut s: RampState = serde_json::from_str(state).ok()?;
    if !s.active || s.stops.len() < 2 {
        return None;
    }
    normalize_stops(&mut s.stops);
    let mut arr = [(0.0f32, [1.0f32; 4]); MAX_RAMP_STOPS];
    let n = s.stops.len().min(MAX_RAMP_STOPS);
    for (i, st) in s.stops.iter().take(n).enumerate() {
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

fn curve_layout(w: f32, h: f32) -> (f32, f32, f32, f32, f32) {
    let pad_l = 22.0;
    let pad_r = 26.0; // leave breathing room for the ↗ pop-out button
    let pad_t = 28.0;
    let pad_b = 14.0;
    let gw = (w - pad_l - pad_r).max(40.0);
    let gh = (h - pad_t - pad_b).max(30.0);
    (pad_l, pad_t, gw, gh, 22.0)
}

fn curve_preset_pts(preset_idx: usize, is_size: bool) -> Vec<[f32; 2]> {
    if is_size {
        match preset_idx {
            0 => vec![[0.0, 1.0], [1.0, 1.0]],                                           // 恒定
            1 => vec![[0.0, 0.0], [0.20, 1.0], [0.70, 0.92], [1.0, 0.0]],                // 淡入淡出
            2 => vec![[0.0, 1.0], [0.35, 0.72], [1.0, 0.0]],                             // 缩小
            _ => vec![[0.0, 0.15], [0.2, 0.95], [0.4, 0.25], [0.6, 1.0], [0.8, 0.25], [1.0, 0.05]], // 脉冲
        }
    } else {
        match preset_idx {
            0 => vec![[0.0, 1.0], [1.0, 1.0]],                                           // 恒定
            1 => vec![[0.0, 0.0], [0.16, 1.0], [0.72, 1.0], [1.0, 0.0]],                 // 淡入淡出
            2 => vec![[0.0, 1.0], [0.45, 0.65], [1.0, 0.0]],                             // 淡出
            _ => vec![[0.0, 0.0], [0.55, 0.68], [1.0, 1.0]],                             // 淡入
        }
    }
}

fn toolbar_pills(is_size: bool) -> [(&'static str, f32, f32); 6] {
    let labels = if is_size {
        ["钢笔", "手绘", "恒定", "淡入淡出", "缩小", "脉冲"]
    } else {
        ["钢笔", "手绘", "恒定", "淡入淡出", "淡出", "淡入"]
    };
    let mut x = 6.0;
    let mut out = [("", 0.0, 0.0); 6];
    for (i, label) in labels.iter().enumerate() {
        let bw = if label.chars().count() >= 4 { 52.0 } else { 36.0 };
        out[i] = (*label, x, bw);
        x += bw + 4.0 + if i == 1 { 6.0 } else { 0.0 };
    }
    out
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
    let cs = parse_curve(state, is_size);
    let (gx, gy, gw, gh, _th) = curve_layout(w, h);
    let (accent, glow_top, glow_bot) = if is_size {
        ([0.28, 0.86, 1.0, 1.0], [0.22, 0.82, 1.0, 0.48], [0.06, 0.25, 0.42, 0.08])
    } else {
        ([1.0, 0.74, 0.26, 1.0], [1.0, 0.76, 0.28, 0.50], [0.38, 0.20, 0.04, 0.06])
    };

    let mut ops = Vec::with_capacity(96);
    // Panel background
    ops.push(json!({"kind":"rect","min":[0,0],"max":[w,h],"fill":[0.085,0.095,0.118,1.0]}));

    // Toolbar pills
    for (idx, (label, px, pw)) in toolbar_pills(is_size).iter().enumerate() {
        let active = (idx == 0 && cs.mode == "pen") || (idx == 1 && cs.mode == "draw");
        let fill = if active {
            [accent[0] * 0.32, accent[1] * 0.32, accent[2] * 0.36, 1.0]
        } else {
            [0.145, 0.16, 0.195, 1.0]
        };
        let stroke = if active { accent } else { [0.25, 0.275, 0.32, 1.0] };
        ops.push(json!({
            "kind":"rect","min":[px,4.0],"max":[px+pw,22.0],
            "fill":fill,"stroke":stroke,"stroke_width":1.0,"rounding":3.0
        }));
        ops.push(json!({
            "kind":"text","at":[px+pw*0.5,13.0],"text":label,"size":10.5,
            "color": if active { [1.0,1.0,1.0,1.0] } else { [0.78,0.82,0.88,1.0] },
            "align":"center"
        }));
    }

    // Plot area background
    ops.push(json!({
        "kind":"rect","min":[gx,gy],"max":[gx+gw,gy+gh],
        "fill":[0.06,0.068,0.086,1.0],"stroke":[0.24,0.28,0.34,1.0],"stroke_width":1.0,"rounding":3.0
    }));

    // Subtle checkerboard hint for opacity curve
    if !is_size {
        let cell = 10.0;
        let cols = (gw / cell).ceil() as i32;
        let rows = (gh / cell).ceil() as i32;
        ops.push(json!({"kind":"clip","min":[gx,gy],"max":[gx+gw,gy+gh]}));
        for ry in 0..rows.min(18) {
            for rx in 0..cols.min(48) {
                if (rx + ry) % 2 == 0 {
                    ops.push(json!({
                        "kind":"rect",
                        "min":[gx + rx as f32 * cell, gy + ry as f32 * cell],
                        "max":[gx + (rx + 1) as f32 * cell, gy + (ry + 1) as f32 * cell],
                        "fill":[0.095,0.105,0.125,0.45]
                    }));
                }
            }
        }
        ops.push(json!({"kind":"unclip"}));
    }

    // 4x4 grid + axis labels
    for i in 1..4 {
        let f = i as f32 * 0.25;
        let xx = gx + gw * f;
        let yy = gy + gh * f;
        ops.push(json!({"kind":"polyline","points":[[xx,gy],[xx,gy+gh]],"stroke":[0.22,0.25,0.31,0.45],"stroke_width":0.75,"dashed": i != 2}));
        ops.push(json!({"kind":"polyline","points":[[gx,yy],[gx+gw,yy]],"stroke":[0.22,0.25,0.31,0.45],"stroke_width":0.75,"dashed": i != 2}));
    }
    ops.push(json!({"kind":"text","at":[gx-4.0,gy+4.0],"text":"1","size":9.0,"color":[0.55,0.6,0.68,1.0],"align":"right","mono":true}));
    ops.push(json!({"kind":"text","at":[gx-4.0,gy+gh*0.5],"text":".5","size":9.0,"color":[0.55,0.6,0.68,1.0],"align":"right","mono":true}));
    ops.push(json!({"kind":"text","at":[gx-4.0,gy+gh-3.0],"text":"0","size":9.0,"color":[0.55,0.6,0.68,1.0],"align":"right","mono":true}));

    // Build sampled curve & luminous under-curve mesh fill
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
        let top_a = (glow_top[3] * (0.45 + 0.55 * yv)).clamp(0.05, 0.72);
        vertices.push([px, py, glow_top[0], glow_top[1], glow_top[2], top_a]);
        vertices.push([px, gy + gh, glow_bot[0], glow_bot[1], glow_bot[2], glow_bot[3]]);
        if i > 0 {
            let b = (i * 2) as u32;
            indices.extend_from_slice(&[b - 2, b - 1, b, b - 1, b + 1, b]);
        }
    }
    ops.push(json!({"kind":"mesh","vertices":vertices,"indices":indices}));
    // Luminous outer glow stroke + crisp inner curve
    ops.push(json!({
        "kind":"polyline","points":curve_pts,"stroke":[accent[0],accent[1],accent[2],0.32],"stroke_width":6.0
    }));
    ops.push(json!({
        "kind":"polyline","points":curve_pts,"stroke":accent,"stroke_width":2.0
    }));

    // Control nodes (pen handles)
    for (i, pt) in cs.pts.iter().enumerate() {
        let px = gx + pt[0] * gw;
        let py = gy + (1.0 - pt[1]) * gh;
        let is_sel = cs.sel == Some(i) || cs.drag == Some(i);
        if is_sel {
            ops.push(json!({
                "kind":"circle","center":[px,py],"radius":8.0,
                "fill":[accent[0],accent[1],accent[2],0.26]
            }));
        }
        ops.push(json!({
            "kind":"circle","center":[px,py],"radius": if is_sel { 4.8 } else { 3.8 },
            "fill":[0.08,0.09,0.11,1.0],"stroke": if is_sel { [1.0,1.0,1.0,1.0] } else { accent },
            "stroke_width":1.6
        }));
    }

    // Status tag (bottom-right inside plot)
    let badge = if cs.active {
        format!("{} 点 · {}", cs.pts.len(), if cs.mode == "draw" { "手绘" } else { "钢笔" })
    } else {
        "预设联动（点击自定义）".to_string()
    };
    ops.push(json!({
        "kind":"text","at":[gx+gw-4.0,gy+gh+8.0],"text":badge,"size":9.0,"color":[0.60,0.66,0.75,1.0],"align":"right"
    }));
    Value::Array(ops)
}

fn draw_ramp(w: f32, h: f32, state: &str) -> Value {
    let rs = parse_ramp(state);
    let pad_l = 8.0;
    let pad_r = 28.0;
    let bw = (w - pad_l - pad_r).max(60.0);
    let bar_y = 8.0;
    let bar_h = ((h - 60.0).max(20.0)).min(42.0);

    let mut ops = Vec::with_capacity(64);
    ops.push(json!({"kind":"rect","min":[0,0],"max":[w,h],"fill":[0.085,0.095,0.118,1.0]}));

    let stops_json: Vec<Value> = rs
        .stops
        .iter()
        .map(|s| json!({"t": s.t, "color": s.c}))
        .collect();
    // Main luminous gradient bar
    ops.push(json!({
        "kind":"linearGradient","min":[pad_l,bar_y],"max":[pad_l+bw,bar_y+bar_h],
        "from":[pad_l,bar_y],"to":[pad_l+bw,bar_y],"stops":stops_json,"rounding":4.0
    }));
    ops.push(json!({
        "kind":"rect","min":[pad_l,bar_y],"max":[pad_l+bw,bar_y+bar_h],
        "stroke":[0.35,0.42,0.52,0.9],"stroke_width":1.0,"rounding":4.0
    }));

    // Stop handles right under the bar
    let hy = bar_y + bar_h + 7.0;
    for (i, st) in rs.stops.iter().enumerate() {
        let sx = pad_l + st.t * bw;
        let is_sel = i == rs.sel;
        ops.push(json!({
            "kind":"polyline","points":[[sx, bar_y+bar_h-1.0],[sx-5.0,hy+5.0],[sx+5.0,hy+5.0]],
            "closed":true,"fill":st.c,"stroke": if is_sel { [1.0,1.0,1.0,1.0] } else { [0.22,0.25,0.3,1.0] },
            "stroke_width": if is_sel { 1.6 } else { 1.0 }
        }));
    }

    // Mini HSV strips for the selected stop
    let sel_rgb = rs.stops.get(rs.sel).map(|s| [s.c[0], s.c[1], s.c[2]]).unwrap_or([1.0; 3]);
    let (sh, ss, sv) = rgb_to_hsv(sel_rgb);
    let sy0 = hy + 12.0;
    let strip_h = 8.0;
    let gap = 4.0;
    let hue_stops: Vec<Value> = (0..=6)
        .map(|k| {
            let t = k as f32 / 6.0;
            let c = hsv_to_rgb(t, 1.0, 1.0);
            json!({"t": t, "color": [c[0], c[1], c[2], 1.0]})
        })
        .collect();
    let sat0 = hsv_to_rgb(sh, 0.0, sv);
    let sat1 = hsv_to_rgb(sh, 1.0, sv);
    let val1 = hsv_to_rgb(sh, ss, 1.0);

    let strips = [
        (sy0, hue_stops, sh),
        (sy0 + strip_h + gap, vec![json!({"t":0,"color":[sat0[0],sat0[1],sat0[2],1]}), json!({"t":1,"color":[sat1[0],sat1[1],sat1[2],1]})], ss),
        (sy0 + (strip_h + gap) * 2.0, vec![json!({"t":0,"color":[0,0,0,1]}), json!({"t":1,"color":[val1[0],val1[1],val1[2],1]})], sv),
    ];
    for (yy, stops, val) in strips {
        ops.push(json!({
            "kind":"linearGradient","min":[pad_l,yy],"max":[pad_l+bw,yy+strip_h],
            "from":[pad_l,yy],"to":[pad_l+bw,yy],"stops":stops,"rounding":2.0
        }));
        let kx = pad_l + val.clamp(0.0, 1.0) * bw;
        ops.push(json!({
            "kind":"rect","min":[kx-2.0,yy-1.5],"max":[kx+2.0,yy+strip_h+1.5],
            "fill":[1.0,1.0,1.0,0.95],"stroke":[0.08,0.09,0.12,1.0],"stroke_width":1.0,"rounding":1.0
        }));
    }
    Value::Array(ops)
}

pub fn handle_event(param_id: &str, state: &str, event: &Value) -> Value {
    let w = event.get("width").and_then(|v| v.as_f64()).unwrap_or(280.0) as f32;
    let h = event.get("height").and_then(|v| v.as_f64()).unwrap_or(150.0) as f32;
    let x = event.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let y = event.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let kind = event.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let button = event.get("button").and_then(|v| v.as_str()).unwrap_or("none");

    match param_id {
        "size_curve_ui" => handle_curve_event(param_id, state, true, w, h, x, y, kind, button),
        "opacity_curve_ui" => handle_curve_event(param_id, state, false, w, h, x, y, kind, button),
        "color_ramp_ui" => handle_ramp_event(param_id, state, w, h, x, y, kind, button),
        _ => json!({"setParams":[],"repaint":false}),
    }
}

fn handle_curve_event(
    param_id: &str,
    state: &str,
    is_size: bool,
    w: f32,
    h: f32,
    x: f32,
    y: f32,
    kind: &str,
    button: &str,
) -> Value {
    let mut cs = parse_curve(state, is_size);
    let (gx, gy, gw, gh, _th) = curve_layout(w, h);
    let mut changed = false;

    if kind == "down" && y <= 24.0 {
        for (idx, (_, px, pw)) in toolbar_pills(is_size).iter().enumerate() {
            if x >= *px && x <= *px + *pw {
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
        let u = ((x - gx) / gw).clamp(0.0, 1.0);
        let v = (1.0 - (y - gy) / gh).clamp(0.0, 1.0);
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
                    cs.drag = Some(usize::MAX); // sentinel for freehand drag
                    changed = true;
                } else if let Some(hit) = find_near(&cs.pts) {
                    cs.sel = Some(hit);
                    cs.drag = Some(hit);
                    changed = true;
                } else {
                    cs.pts.push([u, v]);
                    normalize_curve_pts(&mut cs.pts);
                    let new_idx = cs.pts.iter().position(|p| (p[0] - u).abs() < 1e-4 && (p[1] - v).abs() < 1e-4);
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
            "cursor": if cs.mode == "draw" { "crosshair" } else { "pointer" },
            "repaint": true
        })
    } else {
        json!({"setParams":[],"cursor": if cs.mode == "draw" { "crosshair" } else { "default" },"repaint":false})
    }
}

fn freehand_paint(pts: &mut Vec<[f32; 2]>, u: f32, v: f32) {
    // Keep 17 evenly-spaced nodes for smooth freehand curve sculpting.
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
    // Gentle neighbor blend so strokes feel silky rather than jagged.
    if idx > 0 {
        pts[idx - 1][1] = pts[idx - 1][1] * 0.55 + v.clamp(0.0, 1.0) * 0.45;
    }
    if idx < 16 {
        pts[idx + 1][1] = pts[idx + 1][1] * 0.55 + v.clamp(0.0, 1.0) * 0.45;
    }
}

fn handle_ramp_event(
    param_id: &str,
    state: &str,
    w: f32,
    h: f32,
    x: f32,
    y: f32,
    kind: &str,
    button: &str,
) -> Value {
    let mut rs = parse_ramp(state);
    let pad_l = 8.0;
    let pad_r = 28.0;
    let bw = (w - pad_l - pad_r).max(60.0);
    let bar_y = 8.0;
    let bar_h = ((h - 60.0).max(20.0)).min(42.0);
    let hy = bar_y + bar_h + 7.0;
    let sy0 = hy + 12.0;
    let strip_h = 8.0;
    let gap = 4.0;
    let t = ((x - pad_l) / bw).clamp(0.0, 1.0);
    let mut changed = false;

    let find_stop = |stops: &[RampStop]| -> Option<usize> {
        let mut best = None;
        let mut best_d = 9.0_f32;
        for (i, st) in stops.iter().enumerate() {
            let sx = pad_l + st.t * bw;
            let d = (x - sx).abs();
            if d < best_d {
                best_d = d;
                best = Some(i);
            }
        }
        best
    };

    match kind {
        "down" => {
            if y >= bar_y && y <= bar_y + bar_h && x >= pad_l && x <= pad_l + bw {
                rs.active = true;
                let col = eval_ramp_stops(&rs.stops, t);
                if rs.stops.len() < MAX_RAMP_STOPS {
                    rs.stops.push(RampStop { t, c: col });
                    normalize_stops(&mut rs.stops);
                    rs.sel = rs.stops.iter().position(|s| (s.t - t).abs() < 1e-4).unwrap_or(0);
                    rs.drag = Some(rs.sel);
                    changed = true;
                }
            } else if y >= bar_y + bar_h && y <= sy0 {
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
            } else if y >= sy0 - 2.0 && y <= sy0 + (strip_h + gap) * 3.0 {
                let bar_idx = if y < sy0 + strip_h + gap * 0.5 {
                    0u8
                } else if y < sy0 + (strip_h + gap) * 1.5 {
                    1u8
                } else {
                    2u8
                };
                rs.active = true;
                rs.drag_bar = Some(bar_idx);
                apply_hsv_bar(&mut rs, bar_idx, t);
                changed = true;
            }
        }
        "doubleClick" => {
            if y >= bar_y + bar_h && y <= sy0 && rs.stops.len() > 2 {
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
                    rs.stops[di].t = t;
                    normalize_stops(&mut rs.stops);
                    rs.sel = rs.stops.iter().position(|s| (s.t - t).abs() < 1e-4 && s.c == col).unwrap_or(di.min(rs.stops.len() - 1));
                    rs.drag = Some(rs.sel);
                    changed = true;
                }
            } else if let Some(bar_idx) = rs.drag_bar {
                rs.active = true;
                apply_hsv_bar(&mut rs, bar_idx, t);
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
        json!({"setParams":[{"id": param_id, "value": s}],"cursor":"pointer","repaint":true})
    } else {
        json!({"setParams":[],"repaint":false})
    }
}

fn apply_hsv_bar(rs: &mut RampState, bar_idx: u8, t: f32) {
    if let Some(st) = rs.stops.get_mut(rs.sel) {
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
