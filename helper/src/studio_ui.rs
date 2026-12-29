// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! 10-Slot Effect Controls inline launcher grid for `particular_studio_ui`.
//!
//! Layout:
//! - Left margin (`38px`) clears EffectCraft-m's `x = 26px` effect guide line.
//! - 2 rows × 5 columns of compact slot cards (`S1` .. `S10`).
//! - Occupied slots display a cached dark-backed mini particle preview + name
//!   (and `↳S{p+1}` badge for Sub-Systems linked to a primary emitter).
//! - Empty slots display `+ 槽 N` and open Particular Studio bound to that slot;
//!   clicking `确认` commits the slot as a saved history system, while `取消` leaves it empty.

use crate::engine;
use crate::manifest;
use crate::systems::{self, ParticularStudioState, MAX_SLOTS};
use serde_json::{json, Value};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

const ACCENT: [f32; 3] = [0.27, 0.83, 0.86]; // MOSSLS Teal
const SUB_ACCENT: [f32; 3] = [0.58, 0.68, 1.0]; // Soft Cobalt for sub-systems

#[derive(Default)]
pub struct ThumbCache {
    key: u64,
    w: u32,
    h: u32,
    rgba: Vec<u8>,
}

pub fn slot_rects(w: f32, h: f32) -> [[f32; 4]; MAX_SLOTS] {
    let left_x = 38.0_f32.min((w * 0.14).max(28.0));
    let right_x = (w - 14.0).max(left_x + 180.0);
    let top_y = 6.0_f32;
    let bot_y = (h - 6.0).max(top_y + 52.0);
    let cols = 5usize;
    let rows = 2usize;
    let gap_x = 5.0_f32;
    let gap_y = 5.0_f32;
    let cw = ((right_x - left_x - gap_x * (cols as f32 - 1.0)) / cols as f32).max(28.0);
    let ch = ((bot_y - top_y - gap_y * (rows as f32 - 1.0)) / rows as f32).max(22.0);

    let mut out = [[0.0; 4]; MAX_SLOTS];
    for s in 0..MAX_SLOTS {
        let col = s % cols;
        let row = s / cols;
        let x0 = left_x + col as f32 * (cw + gap_x);
        let y0 = top_y + row as f32 * (ch + gap_y);
        out[s] = [x0, y0, x0 + cw, y0 + ch];
    }
    out
}

fn short_name(name: &str, max_chars: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= max_chars {
        name.to_string()
    } else {
        let mut s: String = chars[..max_chars.saturating_sub(1)].iter().collect();
        s.push('…');
        s
    }
}

fn slot_is_occupied(st: &ParticularStudioState, slot: u8) -> Option<&systems::ParticleSystemNode> {
    if !st.use_studio_systems {
        return None;
    }
    st.system_in_slot(slot).map(|(_, n)| n)
}

pub fn draw(size: [f32; 2], state: &str) -> Value {
    let w = size[0].max(220.0);
    let h = size[1].max(64.0);
    let st = systems::parse_state(state);
    let rects = slot_rects(w, h);
    let mut ops = Vec::with_capacity(MAX_SLOTS * 5);

    for s in 0..MAX_SLOTS {
        let r = rects[s];
        let is_active = st.active_slot as usize == s;
        let cw = r[2] - r[0];
        let ch = r[3] - r[1];
        let max_chars = ((cw / 11.5).floor() as usize).clamp(3, 8);

        if let Some(sys) = slot_is_occupied(&st, s as u8) {
            let accent = if sys.is_subsystem() { SUB_ACCENT } else { ACCENT };
            let stroke_a = if is_active {
                0.92
            } else if sys.enabled {
                0.48
            } else {
                0.22
            };
            ops.push(json!({
                "kind": "rect",
                "min": [r[0], r[1]],
                "max": [r[2], r[3]],
                "stroke": [accent[0], accent[1], accent[2], stroke_a],
                "stroke_width": if is_active { 1.4 } else { 0.85 },
                "rounding": 6.0
            }));
            // Slot number badge at top-left
            ops.push(json!({
                "kind": "text",
                "at": [r[0] + 5.0, r[1] + 9.0],
                "text": format!("S{}", s + 1),
                "size": 7.6,
                "color": [accent[0], accent[1], accent[2], if sys.enabled { 0.96 } else { 0.50 }],
                "align": "left",
                "mono": true
            }));
            // Optional sub-system link badge at top-right
            if let Some(puid) = sys.parent_uid() {
                if let Some(parent) = st.systems.iter().find(|p| p.uid == puid) {
                    ops.push(json!({
                        "kind": "text",
                        "at": [r[2] - 4.5, r[1] + 9.0],
                        "text": format!("P{}", parent.slot + 1),
                        "size": 7.2,
                        "color": [SUB_ACCENT[0], SUB_ACCENT[1], SUB_ACCENT[2], 0.92],
                        "align": "right",
                        "mono": true
                    }));
                }
            }
            // Name at bottom
            ops.push(json!({
                "kind": "text",
                "at": [(r[0] + r[2]) * 0.5, r[3] - (ch * 0.20).clamp(8.0, 12.0)],
                "text": short_name(&sys.name, max_chars),
                "size": 8.4,
                "color": [0.92, 0.95, 0.99, if sys.enabled { 0.96 } else { 0.52 }],
                "align": "center"
            }));
        } else {
            ops.push(json!({
                "kind": "rect",
                "min": [r[0], r[1]],
                "max": [r[2], r[3]],
                "fill": [0.065, 0.075, 0.098, 0.88],
                "stroke": if is_active {
                    [ACCENT[0], ACCENT[1], ACCENT[2], 0.55]
                } else {
                    [1.0, 1.0, 1.0, 0.13]
                },
                "stroke_width": if is_active { 1.1 } else { 0.7 },
                "rounding": 6.0
            }));
            ops.push(json!({
                "kind": "text",
                "at": [(r[0] + r[2]) * 0.5, (r[1] + r[3]) * 0.5],
                "text": format!("+ 槽 {}", s + 1),
                "size": 8.4,
                "color": [0.56, 0.62, 0.72, if is_active { 0.92 } else { 0.70 }],
                "align": "center"
            }));
        }
    }

    Value::Array(ops)
}

pub fn render_pixels_into(
    width: u32,
    height: u32,
    time: f64,
    state: &str,
    flat: &[f64],
    texts: &[String],
    cache: &mut ThumbCache,
    out: &mut Vec<u8>,
) -> bool {
    if width == 0 || height == 0 {
        return false;
    }
    let w = width as usize;
    let h = height as usize;
    let need = w * h * 4;
    out.resize(need, 0);

    let st = systems::parse_state(state);
    let rects = slot_rects(width as f32, height as f32);

    // Cache key across full state + time bucket + dimensions
    let mut hasher = DefaultHasher::new();
    state.hash(&mut hasher);
    ((time * 10.0).round() as i64).hash(&mut hasher);
    w.hash(&mut hasher);
    h.hash(&mut hasher);
    for &v in flat.iter().take(12) {
        v.to_bits().hash(&mut hasher);
    }
    let key = hasher.finish();

    if cache.key == key && cache.w == width && cache.h == height && cache.rgba.len() == need {
        out.copy_from_slice(&cache.rgba);
        return true;
    }

    out.fill(0);
    let render_time = if time.is_finite() && time > 0.05 { time } else { 1.4 };
    let _ = (flat, texts, manifest::EFFECT_ID);

    if st.use_studio_systems {
        for s in 0..MAX_SLOTS {
            let Some(sys) = slot_is_occupied(&st, s as u8) else {
                continue;
            };
            let r = rects[s];
            let x0 = r[0].round().clamp(0.0, width as f32) as usize;
            let y0 = r[1].round().clamp(0.0, height as f32) as usize;
            let x1 = r[2].round().clamp(0.0, width as f32) as usize;
            let y1 = r[3].round().clamp(0.0, height as f32) as usize;
            let tw = x1.saturating_sub(x0);
            let th = y1.saturating_sub(y0);
            if tw < 6 || th < 6 {
                continue;
            }
            let iso = st.isolated_state(sys.uid);
            let mut fbuf = vec![0.0f32; tw * th * 4];
            for px in fbuf.chunks_exact_mut(4) {
                px[0] = 0.036;
                px[1] = 0.044;
                px[2] = 0.064;
                px[3] = 1.0;
            }
            let scale = (tw as f64 / 640.0).max(0.06);
            let _ = engine::render_multi_system(
                &mut fbuf,
                tw,
                th,
                render_time,
                [0.0, 0.0],
                [640.0, 360.0],
                scale,
                &iso,
            );
            for y in 0..th {
                let vt = y as f32 / th.max(1) as f32;
                let dim = if vt > 0.56 {
                    1.0 - ((vt - 0.56) / 0.44) * 0.62
                } else {
                    1.0
                };
                let dst_row = (y0 + y) * w * 4 + x0 * 4;
                for x in 0..tw {
                    let si = (y * tw + x) * 4;
                    let di = dst_row + x * 4;
                    let rr = (fbuf[si].clamp(0.0, 1.0) * dim).powf(1.0 / 2.2);
                    let gg = (fbuf[si + 1].clamp(0.0, 1.0) * dim).powf(1.0 / 2.2);
                    let bb = (fbuf[si + 2].clamp(0.0, 1.0) * dim).powf(1.0 / 2.2);
                    out[di] = (rr * 255.0).round() as u8;
                    out[di + 1] = (gg * 255.0).round() as u8;
                    out[di + 2] = (bb * 255.0).round() as u8;
                    out[di + 3] = 255;
                }
            }
        }
    }

    cache.rgba.resize(need, 0);
    cache.rgba.copy_from_slice(out);
    cache.key = key;
    cache.w = width;
    cache.h = height;
    true
}

pub fn handle_event(state: &str, event: &Value) -> (Value, Option<u8>) {
    let kind = event.get("kind").and_then(|v| v.as_str()).unwrap_or("");
    let w = event.get("width").and_then(|v| v.as_f64()).unwrap_or(360.0) as f32;
    let h = event.get("height").and_then(|v| v.as_f64()).unwrap_or(128.0) as f32;
    let x = event.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let y = event.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
    let rects = slot_rects(w, h);
    let hit = rects
        .iter()
        .position(|r| x >= r[0] && x <= r[2] && y >= r[1] && y <= r[3])
        .map(|i| i as u8);

    match kind {
        "hover" => {
            let cur = if hit.is_some() { "pointer" } else { "default" };
            (json!({"setParams": [], "cursor": cur, "repaint": false}), None)
        }
        "down" => {
            let mut st = systems::parse_state(state);
            let slot = hit.unwrap_or(st.active_slot);
            st.active_slot = slot;
            let val = systems::serialize_state(&st);
            (
                json!({
                    "setParams": [{"id": "particular_studio_ui", "value": val}],
                    "cursor": "pointer",
                    "repaint": true,
                    "openExternalEditor": true,
                    "openPopout": true
                }),
                Some(slot),
            )
        }
        _ => (json!({"setParams": [], "cursor": "default", "repaint": false}), None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ten_slot_grid_clears_left_guide_and_hits_cleanly() {
        let rects = slot_rects(380.0, 128.0);
        for (i, r) in rects.iter().enumerate() {
            assert!(r[0] >= 36.0, "slot {i} overlaps left guide line: {}", r[0]);
            assert!(r[2] > r[0] && r[3] > r[1]);
        }
        // Click slot 6 (row 1, col 1)
        let cx = (rects[6][0] + rects[6][2]) * 0.5;
        let cy = (rects[6][1] + rects[6][3]) * 0.5;
        let (resp, sl) = handle_event(
            "",
            &json!({"kind": "down", "x": cx, "y": cy, "width": 380.0, "height": 128.0}),
        );
        assert_eq!(sl, Some(6));
        assert_eq!(resp["openExternalEditor"], true);
        assert_eq!(resp["openPopout"], true);
    }
}
