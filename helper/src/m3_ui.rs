// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! MOSSLS Brand × Material Design 3 Expressive component kit for `eframe 0.37.0` / `egui`.
//!
//! Colors are derived from the MOSSLS brand mark (`#00a9b1`, `#004eff`, `#cfffbc`, `#13161b`,
//! `#b1b4bf`, `#e4e5eb`). Layout, tonal hierarchy (zero 1px borders / zero dividers), typography,
//! spring physics, sliding pill tabs, press feedback, zero-overflow rounded ripples, segmented
//! card corners, and the clean 5-shape morphing polygon loader follow 空光's M3-Rust spec.

#![allow(dead_code)]

use egui::{
    Align, Align2, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId,
    FontTweak, Id, Mesh, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextStyle, Ui, pos2, vec2,
};
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

// --- MOSSLS Dark M3 Semantic Palette ---

#[derive(Clone, Copy, Debug)]
pub struct M3Scheme {
    pub surface: Color32,
    pub surface_container_lowest: Color32,
    pub surface_container_low: Color32,
    pub surface_container: Color32,
    pub surface_container_high: Color32,
    pub surface_container_highest: Color32,
    pub primary: Color32,
    pub on_primary: Color32,
    pub primary_container: Color32,
    pub on_primary_container: Color32,
    pub secondary: Color32,
    pub secondary_container: Color32,
    pub on_secondary_container: Color32,
    pub tertiary: Color32,
    pub on_tertiary: Color32,
    pub on_surface: Color32,
    pub on_surface_variant: Color32,
    pub outline_variant: Color32,
    pub error: Color32,
}

pub const MOSSLS: M3Scheme = M3Scheme {
    surface: Color32::from_rgb(14, 17, 22),                    // #0E1116
    surface_container_lowest: Color32::from_rgb(10, 13, 18),   // #0A0D12
    surface_container_low: Color32::from_rgb(19, 22, 27),      // #13161B (MOSSLS Obsidian)
    surface_container: Color32::from_rgb(25, 30, 38),          // #191E26
    surface_container_high: Color32::from_rgb(33, 40, 52),     // #212834
    surface_container_highest: Color32::from_rgb(42, 51, 66),  // #2A3342
    primary: Color32::from_rgb(69, 212, 219),                  // #45D4DB (MOSSLS Teal)
    on_primary: Color32::from_rgb(4, 38, 41),                  // #042629
    primary_container: Color32::from_rgb(0, 75, 82),           // #004B52
    on_primary_container: Color32::from_rgb(166, 245, 248),    // #A6F5F8
    secondary: Color32::from_rgb(91, 141, 255),                // #5B8DFF (MOSSLS Cobalt)
    secondary_container: Color32::from_rgb(20, 43, 102),       // #142B66
    on_secondary_container: Color32::from_rgb(216, 228, 255),  // #D8E4FF
    tertiary: Color32::from_rgb(207, 255, 188),                // #CFFFBC (MOSSLS Mint-Lime)
    on_tertiary: Color32::from_rgb(18, 38, 12),                // #12260C
    on_surface: Color32::from_rgb(234, 238, 245),              // #EAEEF5
    on_surface_variant: Color32::from_rgb(154, 163, 181),      // #9AA3B5
    outline_variant: Color32::from_rgb(50, 59, 75),            // #323B4B (guides/focus only)
    error: Color32::from_rgb(255, 123, 114),                   // #FF7B72
};

impl M3Scheme {
    /// Overlay foreground state layer on top of `base` with opacity `alpha` (`0..=1`).
    pub fn state_layer(base: Color32, fg: Color32, alpha: f32) -> Color32 {
        lerp_color(base, fg, alpha.clamp(0.0, 1.0))
    }
}

#[inline]
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgba_unmultiplied(
        mix(a.r(), b.r()),
        mix(a.g(), b.g()),
        mix(a.b(), b.b()),
        mix(a.a(), b.a()),
    )
}

// --- M3 Typography (Regular 400 + Medium 500, Integer Type Scale) ---

pub fn font_medium() -> FontFamily {
    FontFamily::Name("medium".into())
}

fn load_first_file(candidates: &[&str]) -> Option<Vec<u8>> {
    for p in candidates {
        if Path::new(p).is_file() {
            if let Ok(b) = std::fs::read(p) {
                return Some(b);
            }
        }
    }
    None
}

fn fc_match_font(query: &str) -> Option<Vec<u8>> {
    #[cfg(unix)]
    {
        if let Ok(out) = std::process::Command::new("fc-match")
            .args(["-f", "%{file}\n", query])
            .output()
        {
            if out.status.success() {
                let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !path.is_empty() && Path::new(&path).is_file() {
                    if let Ok(b) = std::fs::read(&path) {
                        return Some(b);
                    }
                }
            }
        }
    }
    None
}

pub fn install_m3_typography(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let reg_bytes = load_first_file(&[
        "/home/koggua/.local/share/fonts/material/ResourceHanRoundedCN-Regular.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/droid/DroidSansFallbackFull.ttf",
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc",
        "C:\\Windows\\Fonts\\msyh.ttc",
        "/System/Library/Fonts/PingFang.ttc",
    ])
    .or_else(|| fc_match_font(":lang=zh:weight=regular"));

    let med_bytes = load_first_file(&[
        "/home/koggua/.local/share/fonts/material/ResourceHanRoundedCN-Medium.ttf",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Bold.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Medium.ttc",
        "C:\\Windows\\Fonts\\msyhbd.ttc",
    ])
    .or_else(|| fc_match_font(":lang=zh:weight=medium"));

    if let Some(bytes) = reg_bytes {
        let mut reg = FontData::from_owned(bytes);
        reg.tweak = FontTweak {
            scale: 1.0,
            y_offset_factor: 0.03,
            ..Default::default()
        };
        fonts.font_data.insert("m3-reg".into(), Arc::new(reg));
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "m3-reg".into());
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("m3-reg".into());
    }

    if let Some(bytes) = med_bytes {
        let mut med = FontData::from_owned(bytes);
        med.tweak = FontTweak {
            scale: 1.0,
            y_offset_factor: 0.03,
            ..Default::default()
        };
        fonts.font_data.insert("m3-med".into(), Arc::new(med));
        fonts.families.insert(
            font_medium(),
            vec!["m3-med".into(), "m3-reg".into()],
        );
    } else if fonts.font_data.contains_key("m3-reg") {
        fonts.families.insert(font_medium(), vec!["m3-reg".into()]);
    } else {
        fonts
            .families
            .insert(font_medium(), vec!["Ubuntu-Light".into()]);
    }

    ctx.set_fonts(fonts);

    // Lock strict M3 integer sizes (no odd fractional sizes that blur CJK glyphs).
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.text_styles = [
            (TextStyle::Heading, FontId::new(22.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(12.0, font_medium())),
            (TextStyle::Small, FontId::new(11.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace)),
        ]
        .into();
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.spacing.scroll.floating = true;
    });
}

pub fn install_m3_theme(ctx: &Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = MOSSLS.surface;
    visuals.panel_fill = MOSSLS.surface_container_low;
    visuals.extreme_bg_color = MOSSLS.surface_container_lowest;
    visuals.faint_bg_color = MOSSLS.surface_container;
    visuals.override_text_color = Some(MOSSLS.on_surface);
    // Global zero-border tonal hierarchy: no 1px borders on standard widgets.
    visuals.widgets.noninteractive.bg_fill = MOSSLS.surface_container;
    visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, MOSSLS.on_surface_variant);
    visuals.widgets.inactive.bg_fill = MOSSLS.surface_container_high;
    visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    visuals.widgets.inactive.corner_radius = CornerRadius::same(12);
    visuals.widgets.hovered.bg_fill =
        M3Scheme::state_layer(MOSSLS.surface_container_high, MOSSLS.on_surface, 0.08);
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.corner_radius = CornerRadius::same(12);
    visuals.widgets.active.bg_fill =
        M3Scheme::state_layer(MOSSLS.surface_container_high, MOSSLS.on_surface, 0.12);
    visuals.widgets.active.bg_stroke = Stroke::NONE;
    visuals.widgets.active.corner_radius = CornerRadius::same(12);
    visuals.selection.bg_fill = MOSSLS.primary_container;
    visuals.selection.stroke = Stroke::new(1.5, MOSSLS.primary);
    visuals.slider_trailing_fill = true;
    visuals.window_corner_radius = CornerRadius::same(16);
    ctx.set_visuals_of(egui::Theme::Dark, visuals);
}

// --- Interruptible 2nd-Order Spring Physics (with Idle-CPU Guard!) ---

#[derive(Clone, Copy, Debug)]
pub struct SpringSpec {
    pub damping: f32,
    pub stiffness: f32,
}

impl SpringSpec {
    /// Expand / collapse / drawers (critically damped, zero bounce).
    pub const EMPHASIZED_DECELERATE: Self = Self { damping: 1.0, stiffness: 460.0 };
    /// Sliding tabs / primary selection pills (bouncy expressive snap).
    pub const EXPRESSIVE_BOUNCE_DOT: Self = Self { damping: 0.52, stiffness: 660.0 };
    /// Press scale & corner radius lift (fast spatial, slight overshoot on release).
    pub const EXPRESSIVE_FAST_SPATIAL: Self = Self { damping: 0.60, stiffness: 800.0 };
    /// State layers / opacity / color (critically damped, zero overshoot).
    pub const EXPRESSIVE_FAST_EFFECTS: Self = Self { damping: 1.0, stiffness: 3800.0 };
    /// 5-shape clean petal loader step.
    pub const LOADER_MORPH: Self = Self { damping: 0.60, stiffness: 200.0 };
}

#[derive(Clone, Copy, Debug)]
struct SpringState {
    value: f32,
    velocity: f32,
}

pub fn spring_reset(ctx: &Context, id: Id, value: f32, velocity: f32) {
    ctx.data_mut(|d| d.insert_temp(id, SpringState { value, velocity }));
}

/// Advance spring toward `target`. Calls `ctx.request_repaint()` ONLY while still moving so idle
/// studio frames consume zero CPU.
pub fn spring_with_velocity(ctx: &Context, id: Id, target: f32, spec: SpringSpec) -> (f32, f32) {
    let dt = ctx.input(|i| i.stable_dt).clamp(1.0 / 240.0, 1.0 / 30.0);
    let mut s = ctx.data_mut(|d| {
        d.get_temp::<SpringState>(id)
            .unwrap_or(SpringState { value: target, velocity: 0.0 })
    });
    if (s.value - target).abs() < 0.0005 && s.velocity.abs() < 0.001 {
        if s.value != target || s.velocity != 0.0 {
            s.value = target;
            s.velocity = 0.0;
            ctx.data_mut(|d| d.insert_temp(id, s));
        }
        return (s.value, 0.0);
    }
    let h = dt * 0.25;
    let c = 2.0 * spec.damping * spec.stiffness.sqrt();
    for _ in 0..4 {
        let acc = -spec.stiffness * (s.value - target) - c * s.velocity;
        s.velocity += acc * h;
        s.value += s.velocity * h;
    }
    let moving = (s.value - target).abs() >= 0.0005 || s.velocity.abs() >= 0.001;
    if !moving {
        s.value = target;
        s.velocity = 0.0;
    } else {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, s));
    (s.value, s.velocity)
}

pub fn spring(ctx: &Context, id: Id, target: f32, spec: SpringSpec) -> f32 {
    spring_with_velocity(ctx, id, target, spec).0
}

// --- Zero-Overflow Rounded-Rect Ripple (personal-rust-spec §8) ---

#[derive(Clone, Copy)]
struct RippleState {
    origin: Pos2,
    started: Instant,
}

pub fn trigger_m3_ripple(ctx: &Context, id: Id, origin: Pos2) {
    ctx.data_mut(|d| {
        d.insert_temp(id.with("m3_ripple"), RippleState { origin, started: Instant::now() });
    });
    ctx.request_repaint();
}

fn clamp_to_rounded_rect(p: Pos2, rect: Rect, r: f32) -> Pos2 {
    let r = r.clamp(0.0, rect.width().min(rect.height()) * 0.5);
    let x = p.x.clamp(rect.left(), rect.right());
    let y = p.y.clamp(rect.top(), rect.bottom());
    if r <= 0.5 {
        return pos2(x, y);
    }
    let corners = [
        (rect.left() + r, rect.top() + r, x < rect.left() + r && y < rect.top() + r),
        (rect.right() - r, rect.top() + r, x > rect.right() - r && y < rect.top() + r),
        (rect.left() + r, rect.bottom() - r, x < rect.left() + r && y > rect.bottom() - r),
        (rect.right() - r, rect.bottom() - r, x > rect.right() - r && y > rect.bottom() - r),
    ];
    for (cx, cy, inside) in corners {
        if inside {
            let dx = x - cx;
            let dy = y - cy;
            let dist = dx.hypot(dy);
            if dist > r && dist > 1e-4 {
                let s = r / dist;
                return pos2(cx + dx * s, cy + dy * s);
            }
        }
    }
    pos2(x, y)
}

fn ray_rounded_rect_dist(origin: Pos2, dx: f32, dy: f32, rect: Rect, r: f32) -> f32 {
    let r = r.clamp(0.0, rect.width().min(rect.height()) * 0.5);
    let tx = if dx > 1e-6 {
        (rect.right() - origin.x) / dx
    } else if dx < -1e-6 {
        (rect.left() - origin.x) / dx
    } else {
        f32::INFINITY
    };
    let ty = if dy > 1e-6 {
        (rect.bottom() - origin.y) / dy
    } else if dy < -1e-6 {
        (rect.top() - origin.y) / dy
    } else {
        f32::INFINITY
    };
    let t_box = tx.min(ty).max(0.0);
    if r <= 0.5 || !t_box.is_finite() {
        return t_box;
    }
    let px = origin.x + dx * t_box;
    let py = origin.y + dy * t_box;
    let corner = if px < rect.left() + r && py < rect.top() + r {
        Some((rect.left() + r, rect.top() + r))
    } else if px > rect.right() - r && py < rect.top() + r {
        Some((rect.right() - r, rect.top() + r))
    } else if px < rect.left() + r && py > rect.bottom() - r {
        Some((rect.left() + r, rect.bottom() - r))
    } else if px > rect.right() - r && py > rect.bottom() - r {
        Some((rect.right() - r, rect.bottom() - r))
    } else {
        None
    };
    if let Some((cx, cy)) = corner {
        let ox = origin.x - cx;
        let oy = origin.y - cy;
        let b = ox * dx + oy * dy;
        let c = ox * ox + oy * oy - r * r;
        let disc = (b * b - c).max(0.0);
        return (-b + disc.sqrt()).max(0.0).min(t_box);
    }
    t_box
}

pub fn paint_m3_ripple_rounded(
    ctx: &Context,
    painter: &egui::Painter,
    id: Id,
    clip_rect: Rect,
    corner_radius: f32,
    color: Color32,
) {
    let Some(st) = ctx.data_mut(|d| d.get_temp::<RippleState>(id.with("m3_ripple"))) else {
        return;
    };
    let dur = 0.40_f32;
    let elapsed = st.started.elapsed().as_secs_f32();
    if elapsed >= dur {
        ctx.data_mut(|d| d.remove::<RippleState>(id.with("m3_ripple")));
        return;
    }
    if clip_rect.width() <= 2.0 || clip_rect.height() <= 2.0 {
        return;
    }
    let t = (elapsed / dur).clamp(0.0, 1.0);
    let ease = 1.0 - (1.0 - t).powi(3);
    let center = clamp_to_rounded_rect(st.origin, clip_rect.shrink(0.5), (corner_radius - 0.5).max(0.0));
    let max_r = clip_rect.center().distance(center) + clip_rect.size().length() * 0.55;
    let radius = 4.0 + max_r * ease;
    let alpha = ((1.0 - t).powf(1.35) * 0.22 * 255.0).round() as u8;
    if alpha > 0 {
        let col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha);
        let col_zero = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0);
        let feather = 1.5_f32;
        let r = corner_radius.clamp(0.0, clip_rect.width().min(clip_rect.height()) * 0.5);

        let mut angles: Vec<f32> = (0..48).map(|i| (i as f32 / 48.0) * TAU - PI).collect();
        let arcs = [
            (clip_rect.right() - r, clip_rect.bottom() - r, 0.0, FRAC_PI_2),
            (clip_rect.left() + r, clip_rect.bottom() - r, FRAC_PI_2, PI),
            (clip_rect.left() + r, clip_rect.top() + r, -PI, -FRAC_PI_2),
            (clip_rect.right() - r, clip_rect.top() + r, -FRAC_PI_2, 0.0),
        ];
        for (cx, cy, a0, a1) in arcs {
            for k in 0..=4 {
                let ca = a0 + (a1 - a0) * (k as f32 / 4.0);
                let dx = (cx + ca.cos() * r) - center.x;
                let dy = (cy + ca.sin() * r) - center.y;
                if dx * dx + dy * dy > 1.0 {
                    angles.push(dy.atan2(dx));
                }
            }
        }
        angles.sort_by(|a, b| a.total_cmp(b));
        angles.dedup_by(|a, b| (*a - *b).abs() < 0.008);
        let steps = angles.len();
        if steps >= 3 {
            let mut mesh = Mesh::default();
            mesh.colored_vertex(center, col);
            let dirs: Vec<(f32, f32)> = angles.iter().map(|&a| (a.cos(), a.sin())).collect();
            let r_edges: Vec<f32> = dirs
                .iter()
                .map(|&(dx, dy)| ray_rounded_rect_dist(center, dx, dy, clip_rect, corner_radius))
                .collect();
            for i in 0..steps {
                let (dx, dy) = dirs[i];
                let r_out = (radius + feather).min(r_edges[i]);
                let r_in = (r_out - feather * 1.4).max(0.0).min((radius - feather * 0.6).max(0.0));
                mesh.colored_vertex(pos2(center.x + dx * r_in, center.y + dy * r_in), col);
            }
            for i in 0..steps {
                let (dx, dy) = dirs[i];
                let r_out = (radius + feather).min(r_edges[i]);
                mesh.colored_vertex(pos2(center.x + dx * r_out, center.y + dy * r_out), col_zero);
            }
            for i in 0..steps {
                let i0 = 1 + i as u32;
                let i1 = 1 + ((i + 1) % steps) as u32;
                let o0 = 1 + steps as u32 + i as u32;
                let o1 = 1 + steps as u32 + ((i + 1) % steps) as u32;
                mesh.add_triangle(0, i0, i1);
                mesh.add_triangle(i0, o0, o1);
                mesh.add_triangle(i0, o1, i1);
            }
            painter.add(Shape::mesh(mesh));
        }
    }
    ctx.request_repaint();
}

// --- Segmented Card Corners (personal-rust-spec §9) ---

pub fn segmented_card_corners(idx: usize, len: usize) -> CornerRadius {
    let outer = 18u8;
    let inner = 8u8;
    if len <= 1 {
        return CornerRadius::same(outer);
    }
    if idx == 0 {
        CornerRadius { nw: outer, ne: outer, sw: inner, se: inner }
    } else if idx + 1 >= len {
        CornerRadius { nw: inner, ne: inner, sw: outer, se: outer }
    } else {
        CornerRadius::same(inner)
    }
}

// --- MOSSLS Geometric Folded-M Logo Badge ---

pub fn draw_mossls_logo_badge(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(rect, CornerRadius::same((rect.height() * 0.28).round() as u8), Color32::from_rgb(10, 12, 16));
    let pad = rect.width() * 0.16;
    let b = rect.shrink(pad);
    let p = |u: f32, v: f32| pos2(b.min.x + u * b.width(), b.min.y + v * b.height());

    // Left lime-teal folded ribbon corner
    painter.add(Shape::convex_polygon(
        vec![p(0.02, 0.84), p(0.26, 0.84), p(0.36, 0.56), p(0.22, 0.52)],
        MOSSLS.tertiary,
        Stroke::NONE,
    ));
    // Primary cyan-teal ascending wing
    painter.add(Shape::convex_polygon(
        vec![p(0.02, 0.84), p(0.32, 0.16), p(0.50, 0.16), p(0.68, 0.52), p(0.24, 0.72)],
        Color32::from_rgb(0, 169, 177), // #00a9b1
        Stroke::NONE,
    ));
    // Bright specular cyan highlight edge
    painter.add(Shape::convex_polygon(
        vec![p(0.04, 0.82), p(0.32, 0.16), p(0.42, 0.16), p(0.18, 0.78)],
        Color32::from_rgb(176, 242, 245),
        Stroke::NONE,
    ));
    // Right cobalt deep wing
    painter.add(Shape::convex_polygon(
        vec![p(0.76, 0.28), p(0.98, 0.82), p(0.78, 0.82), p(0.66, 0.52)],
        Color32::from_rgb(0, 78, 255), // #004eff
        Stroke::NONE,
    ));
    // Center silver-white folded leg
    painter.add(Shape::convex_polygon(
        vec![p(0.44, 0.54), p(0.68, 0.22), p(0.82, 0.22), p(0.62, 0.84), p(0.46, 0.84)],
        Color32::from_rgb(228, 229, 235), // #e4e5eb
        Stroke::NONE,
    ));
    // Small mint accent tip
    painter.add(Shape::convex_polygon(
        vec![p(0.88, 0.82), p(0.98, 0.82), p(0.92, 0.68)],
        MOSSLS.tertiary,
        Stroke::NONE,
    ));
}

// --- M3 Pressable Button (scale 0.97 + radius lift to 16 + rounded ripple) ---

#[derive(Clone, Copy)]
pub enum BtnKind {
    Filled,      // Single primary action per view
    Tonal,       // Secondary emphasized action
    Surface,     // Neutral surface-container button
    DangerTonal, // Destructive tonal action
    ChipActive,  // Active filter/toggle chip (rounded morph 8dp)
}

pub fn m3_button(ui: &mut Ui, id_salt: impl std::hash::Hash, label: &str, kind: BtnKind, h: f32) -> egui::Response {
    let ctx = ui.ctx().clone();
    let font = FontId::new(12.0, font_medium());
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE);
    let pad_x = if h <= 28.0 { 11.0 } else { 15.0 };
    let w = (galley.size().x + pad_x * 2.0).max(h);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    if resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            trigger_m3_ripple(&ctx, resp.id, pos);
        } else {
            trigger_m3_ripple(&ctx, resp.id, rect.center());
        }
    }
    paint_m3_button_visual(&ctx, ui.painter(), resp.id, rect, &resp, label, kind, font, h * 0.5, id_salt);
    resp
}

pub fn m3_icon_button(ui: &mut Ui, id_salt: impl std::hash::Hash, label: &str, active: bool, accent: Color32, size: egui::Vec2) -> egui::Response {
    let ctx = ui.ctx().clone();
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        trigger_m3_ripple(&ctx, resp.id, resp.interact_pointer_pos().unwrap_or(rect.center()));
    }
    let press = spring(
        &ctx,
        resp.id.with("press"),
        if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 },
        SpringSpec::EXPRESSIVE_FAST_SPATIAL,
    )
    .clamp(0.0, 1.04);
    let hov = spring(
        &ctx,
        resp.id.with("hov"),
        if resp.is_pointer_button_down_on() {
            0.12
        } else if resp.hovered() {
            0.08
        } else {
            0.0
        },
        SpringSpec::EXPRESSIVE_FAST_EFFECTS,
    );
    let draw = Rect::from_center_size(rect.center(), rect.size() * (1.0 - 0.03 * press));
    let normal_r = if active { 7.0 } else { (size.y * 0.5).min(10.0) };
    let r = (normal_r + (10.0 - normal_r) * press).min(size.y * 0.5);
    let base_bg = if active {
        lerp_color(MOSSLS.surface_container_high, accent, 0.24)
    } else {
        MOSSLS.surface_container_high
    };
    let fg = if active { accent } else { MOSSLS.on_surface_variant };
    let bg = M3Scheme::state_layer(base_bg, fg, hov);
    let _ = id_salt;
    ui.painter().rect_filled(draw, CornerRadius::same(r.round() as u8), bg);
    paint_m3_ripple_rounded(&ctx, ui.painter(), resp.id, draw, r, fg);
    ui.painter().text(
        draw.center() + vec2(0.0, -0.5),
        Align2::CENTER_CENTER,
        label,
        FontId::new(11.0, font_medium()),
        fg,
    );
    resp
}

#[allow(clippy::too_many_arguments)]
fn paint_m3_button_visual(
    ctx: &Context,
    painter: &egui::Painter,
    id: Id,
    rect: Rect,
    resp: &egui::Response,
    label: &str,
    kind: BtnKind,
    font: FontId,
    base_r: f32,
    _salt: impl std::hash::Hash,
) {
    let press = spring(
        ctx,
        id.with("press"),
        if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 },
        SpringSpec::EXPRESSIVE_FAST_SPATIAL,
    )
    .clamp(0.0, 1.04);
    let hov = spring(
        ctx,
        id.with("hov"),
        if resp.is_pointer_button_down_on() {
            0.10
        } else if resp.hovered() {
            0.08
        } else {
            0.0
        },
        SpringSpec::EXPRESSIVE_FAST_EFFECTS,
    );
    let (base_bg, fg, norm_r) = match kind {
        BtnKind::Filled => (MOSSLS.primary, MOSSLS.on_primary, base_r),
        BtnKind::Tonal => (MOSSLS.secondary_container, MOSSLS.on_secondary_container, base_r),
        BtnKind::Surface => (MOSSLS.surface_container_high, MOSSLS.on_surface, base_r),
        BtnKind::DangerTonal => (Color32::from_rgb(66, 28, 30), MOSSLS.error, base_r),
        BtnKind::ChipActive => (MOSSLS.primary_container, MOSSLS.on_primary_container, 8.0),
    };
    let draw = Rect::from_center_size(rect.center(), rect.size() * (1.0 - 0.03 * press));
    let target_press_r = 16.0_f32.min(draw.height() * 0.5);
    let r = (norm_r + (target_press_r - norm_r) * press).clamp(0.0, draw.height() * 0.5);
    let bg = M3Scheme::state_layer(base_bg, fg, hov);
    painter.rect_filled(draw, CornerRadius::same(r.round() as u8), bg);
    paint_m3_ripple_rounded(ctx, painter, id, draw, r, fg);
    if resp.has_focus() {
        painter.rect_stroke(draw.expand(2.0), CornerRadius::same((r + 2.0).round() as u8), Stroke::new(2.0, MOSSLS.primary), StrokeKind::Outside);
    }
    painter.text(draw.center() + vec2(0.0, -0.5), Align2::CENTER_CENTER, label, font, fg);
}

/// Independent morphing filter/toggle pill (no sliding track, uses radius morph + ripple).
pub fn m3_toggle_chip(ui: &mut Ui, id_salt: impl std::hash::Hash, label: &str, active: bool, h: f32) -> egui::Response {
    let ctx = ui.ctx().clone();
    let kind = if active { BtnKind::ChipActive } else { BtnKind::Surface };
    let font = FontId::new(11.0, font_medium());
    let galley = ui.painter().layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE);
    let w = (galley.size().x + 20.0).max(h);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
    if resp.clicked() {
        trigger_m3_ripple(&ctx, resp.id, resp.interact_pointer_pos().unwrap_or(rect.center()));
    }
    let sel_t = spring(&ctx, resp.id.with("sel"), if active { 1.0 } else { 0.0 }, SpringSpec::EXPRESSIVE_FAST_SPATIAL).clamp(0.0, 1.0);
    let base_r = (h * 0.5) + (8.0 - h * 0.5) * sel_t;
    paint_m3_button_visual(&ctx, ui.painter(), resp.id, rect, &resp, label, kind, font, base_r, id_salt);
    resp
}

// --- Sliding Pill Tabs (4-Layer Draw, EXPRESSIVE_BOUNCE_DOT, NO Ripple!) ---

pub fn m3_sliding_tabs(
    ui: &mut Ui,
    id: Id,
    labels: &[&str],
    selected: usize,
    accent: Color32,
    height: f32,
) -> Option<usize> {
    if labels.is_empty() {
        return None;
    }
    let ctx = ui.ctx().clone();
    let total_w = ui.available_width().max(labels.len() as f32 * 40.0);
    let (track, _) = ui.allocate_exact_size(vec2(total_w, height), Sense::hover());
    let pad = 3.0;
    let inner_w = (track.width() - pad * 2.0).max(40.0);
    let inner_h = (track.height() - pad * 2.0).max(18.0);
    let tab_w = inner_w / labels.len() as f32;
    let mut rects = Vec::with_capacity(labels.len());
    let mut resps = Vec::with_capacity(labels.len());
    let mut clicked = None;

    for (i, _) in labels.iter().enumerate() {
        let r = Rect::from_min_size(
            pos2(track.min.x + pad + i as f32 * tab_w, track.min.y + pad),
            vec2(tab_w, inner_h),
        );
        let resp = ui.interact(r, id.with(("tab", i)), Sense::click());
        if resp.clicked() && i != selected {
            clicked = Some(i);
        }
        rects.push(r);
        resps.push(resp);
    }

    let sel_i = selected.min(labels.len() - 1);
    let target_x = rects[sel_i].center().x;
    let (pill_x, pill_v) = spring_with_velocity(&ctx, id.with("pill_x"), target_x, SpringSpec::EXPRESSIVE_BOUNCE_DOT);
    let stretch = (pill_v.abs() * 0.012).clamp(0.0, 14.0);

    let painter = ui.painter();
    let outer_r = CornerRadius::same((height * 0.5).round() as u8);
    // Layer 1: Container tonal track
    painter.rect_filled(track, outer_r, MOSSLS.surface_container);

    // Layer 2: Inactive hover state layer
    let pill_r = CornerRadius::same((inner_h * 0.5).round() as u8);
    for (i, resp) in resps.iter().enumerate() {
        if i == sel_i {
            continue;
        }
        let h_a = spring(&ctx, id.with(("hv", i)), if resp.hovered() { 0.08 } else { 0.0 }, SpringSpec::EXPRESSIVE_FAST_EFFECTS);
        if h_a > 0.004 {
            painter.rect_filled(rects[i], pill_r, MOSSLS.on_surface.linear_multiply(h_a));
        }
    }

    // Layer 3: Single shared bouncy sliding pill
    let pill_rect = Rect::from_center_size(pos2(pill_x, track.center().y), vec2(tab_w + stretch, inner_h));
    let pill_bg = lerp_color(MOSSLS.secondary_container, accent, 0.22);
    painter.rect_filled(pill_rect, pill_r, pill_bg);

    // Layer 4: Labels (optical centering, animated fg color)
    let font = FontId::new(12.0, font_medium());
    for (i, &lbl) in labels.iter().enumerate() {
        let active_t = spring(&ctx, id.with(("fg", i)), if i == sel_i { 1.0 } else { 0.0 }, SpringSpec::EXPRESSIVE_FAST_EFFECTS);
        let fg = lerp_color(MOSSLS.on_surface_variant, accent, active_t);
        painter.text(rects[i].center() + vec2(0.0, -0.5), Align2::CENTER_CENTER, lbl, font.clone(), fg);
    }

    clicked
}

// --- M3 Expressive Thick Gradient Slider (vertical capsule thumb + cutout gap) ---

#[allow(clippy::too_many_arguments)]
pub fn m3_expressive_slider(
    ui: &mut Ui,
    label: &str,
    val: f32,
    min: f32,
    max: f32,
    def: f32,
    decimals: usize,
    left: [f32; 3],
    right: [f32; 3],
    is_hue: bool,
) -> (f32, bool, bool, bool) {
    let mut out = val;
    let mut changed = false;
    let mut dragging = false;
    let mut released = false;

    ui.horizontal(|ui| {
        ui.label(egui::RichText::new(label).font(FontId::new(12.0, FontFamily::Proportional)).color(MOSSLS.on_surface));
        ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
            let dv = ui.add(
                egui::DragValue::new(&mut out)
                    .range(min..=max)
                    .fixed_decimals(decimals)
                    .speed((max - min) / 200.0),
            );
            if dv.changed() {
                changed = true;
            }
            if dv.dragged() {
                dragging = true;
            }
            if dv.drag_stopped() {
                released = true;
            }
        });
    });

    let w = ui.available_width().max(80.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 22.0), Sense::click_and_drag());
    let track_h = 10.0;
    let track = Rect::from_center_size(rect.center(), vec2((w - 8.0).max(48.0), track_h));
    let ctx = ui.ctx().clone();

    if resp.double_clicked() {
        out = def;
        changed = true;
        released = true;
    } else if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let frac = ((pos.x - track.min.x) / track.width().max(1.0)).clamp(0.0, 1.0);
            out = min + frac * (max - min);
            changed = true;
        }
        if resp.dragged() {
            dragging = true;
        }
    }
    if resp.drag_stopped() {
        released = true;
    }

    let frac = ((out - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
    let kx = track.min.x + frac * track.width();
    let p = ui.painter();

    // Smooth vertex-colored gradient mesh track
    let segs = if is_hue { 24 } else { 1 };
    let mut mesh = Mesh::default();
    for i in 0..=segs {
        let t = i as f32 / segs as f32;
        let c = if is_hue {
            hsv_to_rgb(t, 0.85, 0.94)
        } else {
            [
                left[0] + (right[0] - left[0]) * t,
                left[1] + (right[1] - left[1]) * t,
                left[2] + (right[2] - left[2]) * t,
            ]
        };
        let col = Color32::from_rgb(
            (c[0].clamp(0.0, 1.0) * 255.0) as u8,
            (c[1].clamp(0.0, 1.0) * 255.0) as u8,
            (c[2].clamp(0.0, 1.0) * 255.0) as u8,
        );
        let x = track.min.x + track.width() * t;
        mesh.colored_vertex(pos2(x, track.min.y), col);
        mesh.colored_vertex(pos2(x, track.max.y), col);
        if i > 0 {
            let b = (i as u32 - 1) * 2;
            mesh.add_triangle(b, b + 1, b + 2);
            mesh.add_triangle(b + 1, b + 3, b + 2);
        }
    }
    // Draw rounded caps matching track ends so the gradient sits in a clean pill silhouette.
    let cap_l = if is_hue { hsv_to_rgb(0.0, 0.85, 0.94) } else { left };
    let cap_r = if is_hue { hsv_to_rgb(1.0, 0.85, 0.94) } else { right };
    p.circle_filled(pos2(track.min.x + 1.0, track.center().y), track_h * 0.5, Color32::from_rgb((cap_l[0] * 255.0) as u8, (cap_l[1] * 255.0) as u8, (cap_l[2] * 255.0) as u8));
    p.circle_filled(pos2(track.max.x - 1.0, track.center().y), track_h * 0.5, Color32::from_rgb((cap_r[0] * 255.0) as u8, (cap_r[1] * 255.0) as u8, (cap_r[2] * 255.0) as u8));
    p.add(Shape::mesh(mesh));

    // M3 Expressive vertical capsule thumb with crisp surface cutout gap
    let active_t = spring(
        &ctx,
        resp.id.with("act"),
        if resp.dragged() { 1.0 } else if resp.hovered() { 0.5 } else { 0.0 },
        SpringSpec::EXPRESSIVE_FAST_SPATIAL,
    )
    .clamp(0.0, 1.15);
    let gap_w = 10.0 + active_t * 2.0;
    p.rect_filled(
        Rect::from_center_size(pos2(kx, track.center().y), vec2(gap_w, track_h + 2.0)),
        CornerRadius::ZERO,
        MOSSLS.surface_container,
    );
    let thumb_w = 4.0 + active_t * 1.4;
    let thumb_h = 18.0 + active_t * 2.5;
    p.rect_filled(
        Rect::from_center_size(pos2(kx, track.center().y), vec2(thumb_w, thumb_h)),
        CornerRadius::same(3),
        if resp.dragged() { MOSSLS.primary } else { MOSSLS.on_surface },
    );

    (out, changed, dragging, released)
}

/// Compact M3 horizontal slider for top bars (single line, no label above).
pub fn m3_compact_slider(ui: &mut Ui, id: Id, val: f32, min: f32, max: f32, width: f32) -> (f32, bool, bool, bool) {
    let mut out = val;
    let mut changed = false;
    let mut dragging = false;
    let mut released = false;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, 22.0), Sense::click_and_drag());
    let track = Rect::from_center_size(rect.center(), vec2((width - 8.0).max(32.0), 8.0));
    if resp.dragged() || resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let frac = ((pos.x - track.min.x) / track.width().max(1.0)).clamp(0.0, 1.0);
            out = min + frac * (max - min);
            changed = true;
        }
        if resp.dragged() {
            dragging = true;
        }
    }
    if resp.drag_stopped() {
        released = true;
    }
    let frac = ((out - min) / (max - min).max(1e-5)).clamp(0.0, 1.0);
    let kx = track.min.x + frac * track.width();
    let p = ui.painter();
    p.rect_filled(track, CornerRadius::same(4), MOSSLS.surface_container_highest);
    let active_r = Rect::from_min_max(track.min, pos2((kx - 3.0).max(track.min.x), track.max.y));
    if active_r.width() > 2.0 {
        p.rect_filled(active_r, CornerRadius::same(4), MOSSLS.primary);
    }
    let active_t = spring(
        ui.ctx(),
        id.with("act"),
        if resp.dragged() { 1.0 } else if resp.hovered() { 0.5 } else { 0.0 },
        SpringSpec::EXPRESSIVE_FAST_SPATIAL,
    )
    .clamp(0.0, 1.15);
    p.rect_filled(
        Rect::from_center_size(pos2(kx, track.center().y), vec2(4.0 + active_t, 16.0 + active_t * 2.0)),
        CornerRadius::same(2),
        MOSSLS.on_surface,
    );
    (out, changed, dragging, released)
}

// --- Clean 5-Shape Low-Petal Loading Indicator (personal-rust-spec §7) ---

pub fn draw_m3_clean_polygon_loader(
    ctx: &Context,
    painter: &egui::Painter,
    id: Id,
    center: Pos2,
    base_r: f32,
    elapsed: f32,
    color: Color32,
) {
    let (t0, reset_spring) = ctx.data_mut(|d| {
        let key_t0 = id.with("poly_t0");
        let key_last = id.with("poly_last_t");
        let prev_t0 = d.get_temp::<f32>(key_t0);
        let prev_last = d.get_temp::<f32>(key_last);
        let stale = match (prev_t0, prev_last) {
            (Some(t0), Some(last)) => elapsed < t0 || (elapsed - last) > 0.25 || (elapsed - t0) > 3600.0,
            _ => true,
        };
        d.insert_temp(key_last, elapsed);
        if stale {
            d.insert_temp(key_t0, elapsed);
            (elapsed, true)
        } else {
            (prev_t0.unwrap_or(elapsed), false)
        }
    });
    if reset_spring {
        spring_reset(ctx, id, 0.0, 0.0);
    }

    let rel = (elapsed - t0).max(0.0);
    let target_step = (rel / 0.65).floor();
    let step = spring(ctx, id, target_step, SpringSpec::LOADER_MORPH);
    let base_idx = step.floor();
    let local_t = (step - base_idx).clamp(-0.25, 1.25);
    let idx0 = (base_idx.rem_euclid(5.0) as usize) % 5;
    let idx1 = (idx0 + 1) % 5;
    let rot = rel * 0.45 + step * (PI * 0.5);

    let steps = 72usize;
    let mut mesh = Mesh::default();
    let mut outline = Vec::with_capacity(steps);
    mesh.colored_vertex(center, color);
    for i in 0..steps {
        let theta = (i as f32 / steps as f32) * TAU;
        let r0 = clean_preset_radius(idx0, theta);
        let r1 = clean_preset_radius(idx1, theta);
        let r = base_r * (r0 + (r1 - r0) * local_t);
        let a = theta + rot;
        let pt = pos2(center.x + a.cos() * r, center.y + a.sin() * r);
        mesh.colored_vertex(pt, color);
        outline.push(pt);
    }
    for i in 0..steps {
        mesh.add_triangle(0, 1 + i as u32, 1 + ((i + 1) % steps) as u32);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::closed_line(outline, Stroke::new(1.2, color)));
    ctx.request_repaint();
}

fn clean_preset_radius(idx: usize, theta: f32) -> f32 {
    match idx {
        0 => 0.94 + 0.20 * (theta * 4.0).cos(), // 4-petal clover
        1 => 0.96 + 0.09 * (theta * 5.0).cos(), // Soft pentagon
        2 => {
            let (c, s) = (theta.cos(), theta.sin());
            1.0 / (c * c / 1.39 + s * s / 0.52).sqrt().max(0.2) // Pill
        }
        3 => 0.95 + 0.14 * (theta * 6.0).cos(), // 6-petal soft flower
        _ => {
            let a = theta - 0.45;
            1.0 / (a.cos().powi(2) / 1.25 + a.sin().powi(2) / 0.67).sqrt().max(0.2) // Oval
        }
    }
}

pub fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 3] {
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

/// Center-cover UV rect so any image aspect fits cleanly into a target card without stretching.
pub fn cover_uv(src_w: usize, src_h: usize, dst_rect: Rect) -> Rect {
    let sa = src_w.max(1) as f32 / src_h.max(1) as f32;
    let da = dst_rect.width().max(1.0) / dst_rect.height().max(1.0);
    if sa > da {
        let vis = (da / sa).clamp(0.1, 1.0);
        let pad = (1.0 - vis) * 0.5;
        Rect::from_min_max(pos2(pad, 0.0), pos2(1.0 - pad, 1.0))
    } else {
        let vis = (sa / da).clamp(0.1, 1.0);
        let pad = (1.0 - vis) * 0.5;
        Rect::from_min_max(pos2(0.0, pad), pos2(1.0, 1.0 - pad))
    }
}

// --- Shared Vector Icon Kit (zero Unicode glyphs!) ---

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum M3Icon {
    EyeOpen,
    EyeClosed,
    SoloOff,
    SoloOn,
    Reset,
    Delete,
    Duplicate,
    Scopes,
    Wipe,
    Refresh,
    Clear,
    Folder,
    FolderOpen,
    ChevronLeft,
    ChevronRight,
    ChevronDown,
    Play,
    Pause,
    Plus,
    Rewind,
    Loop,
}

pub fn draw_m3_icon(painter: &egui::Painter, center: Pos2, size: f32, icon: M3Icon, color: Color32) {
    let r = size * 0.5;
    let sw = (size * 0.11).clamp(1.25, 2.1);
    let st = Stroke::new(sw, color);
    let p = |ux: f32, uy: f32| pos2(center.x + ux * r, center.y + uy * r);

    match icon {
        M3Icon::EyeOpen => {
            let top: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    let x = -0.92 + 1.84 * t;
                    let y = -0.62 * (t * PI).sin();
                    p(x, y)
                })
                .collect();
            let bot: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    let x = -0.92 + 1.84 * t;
                    let y = 0.62 * (t * PI).sin();
                    p(x, y)
                })
                .collect();
            painter.add(Shape::line(top, st));
            painter.add(Shape::line(bot, st));
            painter.circle_filled(center, r * 0.28, color);
        }
        M3Icon::EyeClosed => {
            let top: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    let x = -0.92 + 1.84 * t;
                    let y = -0.50 * (t * PI).sin();
                    p(x, y)
                })
                .collect();
            let bot: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    let x = -0.92 + 1.84 * t;
                    let y = 0.50 * (t * PI).sin();
                    p(x, y)
                })
                .collect();
            let dim = Stroke::new(sw * 0.9, color.linear_multiply(0.7));
            painter.add(Shape::line(top, dim));
            painter.add(Shape::line(bot, dim));
            painter.line_segment([p(-0.78, -0.78), p(0.78, 0.78)], st);
        }
        M3Icon::SoloOff => {
            painter.circle_stroke(center, r * 0.68, st);
        }
        M3Icon::SoloOn => {
            painter.circle_filled(center, r * 0.68, color);
        }
        M3Icon::Reset => {
            let a0 = -PI * 0.22;
            let a1 = PI * 1.48;
            let pts: Vec<Pos2> = (0..=18)
                .map(|i| {
                    let a = a0 + (a1 - a0) * (i as f32 / 18.0);
                    p(a.cos() * 0.70, a.sin() * 0.70)
                })
                .collect();
            painter.add(Shape::line(pts, st));
            // Arrowhead at a0
            let tip = p(a0.cos() * 0.70, a0.sin() * 0.70);
            painter.line_segment([tip, tip + vec2(-r * 0.42, -r * 0.04)], st);
            painter.line_segment([tip, tip + vec2(-r * 0.08, -r * 0.42)], st);
        }
        M3Icon::Delete => {
            painter.line_segment([p(-0.56, -0.56), p(0.56, 0.56)], st);
            painter.line_segment([p(0.56, -0.56), p(-0.56, 0.56)], st);
        }
        M3Icon::Duplicate => {
            let r1 = Rect::from_min_max(p(-0.70, -0.70), p(0.28, 0.28));
            let r2 = Rect::from_min_max(p(-0.24, -0.24), p(0.74, 0.74));
            painter.rect_stroke(r1, CornerRadius::same(2), st, StrokeKind::Inside);
            painter.rect_stroke(r2, CornerRadius::same(2), st, StrokeKind::Inside);
        }
        M3Icon::Scopes => {
            let pts = [
                (-0.78, 0.65, -0.78, 0.08),
                (-0.26, 0.65, -0.26, -0.62),
                (0.26, 0.65, 0.26, -0.18),
                (0.78, 0.65, 0.78, -0.45),
            ];
            for (x0, y0, x1, y1) in pts {
                painter.line_segment([p(x0, y0), p(x1, y1)], st);
            }
            painter.line_segment([p(-0.90, 0.68), p(0.90, 0.68)], Stroke::new(sw * 0.8, color.linear_multiply(0.65)));
        }
        M3Icon::Wipe => {
            let box_r = Rect::from_min_max(p(-0.82, -0.62), p(0.82, 0.62));
            painter.rect_stroke(box_r, CornerRadius::same(2), st, StrokeKind::Inside);
            painter.line_segment([p(0.0, -0.82), p(0.0, 0.82)], st);
            let left_fill = Rect::from_min_max(p(-0.68, -0.46), p(-0.14, 0.46));
            painter.rect_filled(left_fill, CornerRadius::same(1), color.linear_multiply(0.32));
        }
        M3Icon::Refresh => {
            let arc1: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = -PI * 0.85 + (PI * 0.78) * (i as f32 / 10.0);
                    p(a.cos() * 0.70, a.sin() * 0.70)
                })
                .collect();
            let arc2: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = PI * 0.15 + (PI * 0.78) * (i as f32 / 10.0);
                    p(a.cos() * 0.70, a.sin() * 0.70)
                })
                .collect();
            painter.add(Shape::line(arc1, st));
            painter.add(Shape::line(arc2, st));
            let t1 = p((-0.07 * PI).cos() * 0.70, (-0.07 * PI).sin() * 0.70);
            painter.line_segment([t1, t1 + vec2(-r * 0.34, -r * 0.08)], st);
            painter.line_segment([t1, t1 + vec2(-r * 0.04, -r * 0.36)], st);
            let t2 = p((0.93 * PI).cos() * 0.70, (0.93 * PI).sin() * 0.70);
            painter.line_segment([t2, t2 + vec2(r * 0.34, r * 0.08)], st);
            painter.line_segment([t2, t2 + vec2(r * 0.04, r * 0.36)], st);
        }
        M3Icon::Clear => {
            // Trash can
            painter.line_segment([p(-0.76, -0.46), p(0.76, -0.46)], st);
            painter.line_segment([p(-0.28, -0.74), p(0.28, -0.74)], st);
            painter.line_segment([p(-0.28, -0.74), p(-0.28, -0.46)], st);
            painter.line_segment([p(0.28, -0.74), p(0.28, -0.46)], st);
            let body = vec![p(-0.56, -0.46), p(0.56, -0.46), p(0.44, 0.74), p(-0.44, 0.74)];
            painter.add(Shape::closed_line(body, st));
            painter.line_segment([p(-0.18, -0.18), p(-0.14, 0.44)], Stroke::new(sw * 0.85, color));
            painter.line_segment([p(0.18, -0.18), p(0.14, 0.44)], Stroke::new(sw * 0.85, color));
        }
        M3Icon::Folder => {
            let pts = vec![
                p(-0.82, -0.62), p(-0.20, -0.62), p(0.02, -0.36),
                p(0.82, -0.36), p(0.82, 0.64), p(-0.82, 0.64),
            ];
            painter.add(Shape::closed_line(pts, st));
        }
        M3Icon::FolderOpen => {
            let back = vec![p(-0.82, -0.58), p(-0.22, -0.58), p(0.0, -0.34), p(0.72, -0.34), p(0.72, -0.06)];
            painter.add(Shape::line(back, st));
            let front = vec![p(-0.82, 0.62), p(-0.60, -0.04), p(0.88, -0.04), p(0.68, 0.62)];
            painter.add(Shape::convex_polygon(front.clone(), color.linear_multiply(0.22), Stroke::NONE));
            painter.add(Shape::closed_line(front, st));
        }
        M3Icon::ChevronLeft => {
            painter.add(Shape::line(vec![p(0.28, -0.62), p(-0.34, 0.0), p(0.28, 0.62)], st));
        }
        M3Icon::ChevronRight => {
            painter.add(Shape::line(vec![p(-0.28, -0.62), p(0.34, 0.0), p(-0.28, 0.62)], st));
        }
        M3Icon::ChevronDown => {
            painter.add(Shape::line(vec![p(-0.62, -0.28), p(0.0, 0.34), p(0.62, -0.28)], st));
        }
        M3Icon::Play => {
            let tri = vec![p(-0.42, -0.68), p(0.68, 0.0), p(-0.42, 0.68)];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        M3Icon::Pause => {
            painter.rect_filled(Rect::from_min_max(p(-0.56, -0.66), p(-0.16, 0.66)), CornerRadius::same(1), color);
            painter.rect_filled(Rect::from_min_max(p(0.16, -0.66), p(0.56, 0.66)), CornerRadius::same(1), color);
        }
        M3Icon::Plus => {
            painter.line_segment([p(-0.66, 0.0), p(0.66, 0.0)], st);
            painter.line_segment([p(0.0, -0.66), p(0.0, 0.66)], st);
        }
        M3Icon::Rewind => {
            painter.line_segment([p(-0.56, -0.64), p(-0.56, 0.64)], Stroke::new(sw * 1.15, color));
            let tri = vec![p(0.62, -0.64), p(-0.34, 0.0), p(0.62, 0.64)];
            painter.add(Shape::convex_polygon(tri, color, Stroke::NONE));
        }
        M3Icon::Loop => {
            let n = 14usize;
            let rr = 0.62;
            // Top-right arc
            let mut top_pts = Vec::with_capacity(n + 1);
            for i in 0..=n {
                let a = (-155.0_f32 + (i as f32 / n as f32) * 145.0).to_radians();
                top_pts.push(p(a.cos() * rr, a.sin() * rr));
            }
            painter.add(Shape::line(top_pts, st));
            painter.line_segment([p(0.60, -0.10), p(0.32, -0.28)], st);
            painter.line_segment([p(0.60, -0.10), p(0.76, -0.38)], st);
            // Bottom-left arc
            let mut bot_pts = Vec::with_capacity(n + 1);
            for i in 0..=n {
                let a = (25.0_f32 + (i as f32 / n as f32) * 145.0).to_radians();
                bot_pts.push(p(a.cos() * rr, a.sin() * rr));
            }
            painter.add(Shape::line(bot_pts, st));
            painter.line_segment([p(-0.60, 0.10), p(-0.32, 0.28)], st);
            painter.line_segment([p(-0.60, 0.10), p(-0.76, 0.38)], st);
        }
    }
}

pub fn m3_vector_icon_button(
    ui: &mut Ui,
    id_salt: impl std::hash::Hash,
    icon: M3Icon,
    active: bool,
    accent: Color32,
    size: egui::Vec2,
    tooltip: &str,
) -> egui::Response {
    let ctx = ui.ctx().clone();
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    if resp.clicked() {
        trigger_m3_ripple(&ctx, resp.id, resp.interact_pointer_pos().unwrap_or(rect.center()));
    }
    let press = spring(
        &ctx,
        resp.id.with("press"),
        if resp.is_pointer_button_down_on() { 1.0 } else { 0.0 },
        SpringSpec::EXPRESSIVE_FAST_SPATIAL,
    )
    .clamp(0.0, 1.04);
    let hov = spring(
        &ctx,
        resp.id.with("hov"),
        if resp.is_pointer_button_down_on() {
            0.12
        } else if resp.hovered() {
            0.09
        } else {
            0.0
        },
        SpringSpec::EXPRESSIVE_FAST_EFFECTS,
    );
    let draw = Rect::from_center_size(rect.center(), rect.size() * (1.0 - 0.03 * press));
    let normal_r = if active { 8.0 } else { (size.y * 0.5).min(11.0) };
    let r = (normal_r + (11.0 - normal_r) * press).min(size.y * 0.5);
    let base_bg = if active {
        lerp_color(MOSSLS.surface_container_high, accent, 0.24)
    } else {
        MOSSLS.surface_container_high
    };
    let fg = if active { accent } else { MOSSLS.on_surface_variant };
    let bg = M3Scheme::state_layer(base_bg, fg, hov);
    let _ = id_salt;
    ui.painter().rect_filled(draw, CornerRadius::same(r.round() as u8), bg);
    paint_m3_ripple_rounded(&ctx, ui.painter(), resp.id, draw, r, fg);
    let icon_sz = size.x.min(size.y) * 0.52;
    draw_m3_icon(ui.painter(), draw.center(), icon_sz, icon, fg);
    resp.on_hover_text(tooltip)
}

// --- Sleek Resizable Splitters (invisible at rest, pill grip on hover/drag) ---

pub fn m3_resize_handle_v(
    ui: &mut Ui,
    id: Id,
    width: &mut f32,
    min_w: f32,
    max_w: f32,
    invert_dir: bool,
) -> egui::Response {
    let h = ui.available_height().max(40.0);
    let (rect, _) = ui.allocate_exact_size(vec2(6.0, h), Sense::hover());
    let resp = ui.interact(rect, id, Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if resp.dragged() {
        let dx = ui.input(|i| i.pointer.delta().x);
        let delta = if invert_dir { -dx } else { dx };
        *width = (*width + delta).clamp(min_w, max_w);
    }
    let grip_a = spring(
        ui.ctx(),
        id.with("ga"),
        if resp.dragged() { 1.0 } else if resp.hovered() { 0.65 } else { 0.0 },
        SpringSpec::EXPRESSIVE_FAST_EFFECTS,
    );
    if grip_a > 0.01 {
        let col = if resp.dragged() { MOSSLS.primary } else { MOSSLS.on_surface_variant };
        let pill = Rect::from_center_size(rect.center(), vec2(3.0, (h * 0.24).clamp(24.0, 56.0)));
        ui.painter().rect_filled(pill, CornerRadius::same(2), col.linear_multiply(grip_a));
    }
    resp
}

pub fn m3_resize_handle_h(
    ui: &mut Ui,
    id: Id,
    height: &mut f32,
    min_h: f32,
    max_h: f32,
    invert_dir: bool,
) -> egui::Response {
    let w = ui.available_width().max(40.0);
    let (rect, _) = ui.allocate_exact_size(vec2(w, 6.0), Sense::hover());
    let resp = ui.interact(rect, id, Sense::drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if resp.dragged() {
        let dy = ui.input(|i| i.pointer.delta().y);
        let delta = if invert_dir { -dy } else { dy };
        *height = (*height + delta).clamp(min_h, max_h);
    }
    let grip_a = spring(
        ui.ctx(),
        id.with("ga"),
        if resp.dragged() { 1.0 } else if resp.hovered() { 0.65 } else { 0.0 },
        SpringSpec::EXPRESSIVE_FAST_EFFECTS,
    );
    if grip_a > 0.01 {
        let col = if resp.dragged() { MOSSLS.primary } else { MOSSLS.on_surface_variant };
        let pill = Rect::from_center_size(rect.center(), vec2((w * 0.18).clamp(28.0, 64.0), 3.0));
        ui.painter().rect_filled(pill, CornerRadius::same(2), col.linear_multiply(grip_a));
    }
    resp
}

// --- Smooth Alpha + Slide Transition on State Key Change ---

pub fn m3_transition_alpha_slide(ctx: &Context, id: Id, state_key: u64, dir: f32) -> (f32, f32) {
    let key_id = id.with("last_key");
    let prog_id = id.with("prog");
    let prev = ctx.data_mut(|d| d.get_temp::<u64>(key_id));
    if prev != Some(state_key) {
        ctx.data_mut(|d| d.insert_temp(key_id, state_key));
        spring_reset(ctx, prog_id, 0.0, 0.0);
    }
    let t = spring(ctx, prog_id, 1.0, SpringSpec::EMPHASIZED_DECELERATE).clamp(0.0, 1.0);
    (t, (1.0 - t) * 14.0 * dir)
}
