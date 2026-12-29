// SPDX-License-Identifier: Apache-2.0
// Copyright (C) 2026 MOSSLS

//! Standalone MOSSLS × M3 Expressive GPU Studio Window for `mos_particular` v4.0.0.
//!
//! Spawned via `--mos-editor` with one JSON line of `OpenEditorPayload` on stdin.
//! Provides a live interactive 3D particle viewport, 6-folder collapsible preset browser
//! with hover preview, Multi-System + Sub-Particle System hierarchy stack with drag-to-reorder
//! and live solo mini-thumbnails, and animated M3 sliding parameter tabs.

use crate::editor_ipc::{
    read_exchange_frame, ClientEvent, EditorSessionClient, EditorToHost, HostToEditor,
    LoadedFrame, OpenEditorPayload, UiParamUpdate,
};
use crate::engine::{self, AuxEmitMode};
use crate::m3_ui::{
    self, draw_m3_icon, draw_mossls_logo_badge, font_medium, install_m3_theme,
    install_m3_typography, m3_button, m3_expressive_slider, m3_resize_handle_h,
    m3_resize_handle_v, m3_sliding_tabs, m3_toggle_chip, m3_transition_alpha_slide,
    m3_vector_icon_button, BtnKind, M3Icon, MOSSLS,
};
use crate::manifest;
use crate::presets::{self, FOLDER_NAMES, PRESETS};
use crate::systems::{self, ParticleSystemNode, ParticularStudioState, SystemRole};
use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, CornerRadius, FontId, Id, Layout, Pos2, Rect,
    RichText, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2,
};
use serde_json::Value;
use std::collections::HashMap;
use std::io::BufRead;
use std::sync::Arc;
use std::time::Instant;

const TIMELINE_MAX_SEC: f64 = 6.0;
const PREVIEW_MAX_W: usize = 768;
const PREVIEW_MAX_H: usize = 432;
const MINI_W: usize = 64;
const MINI_H: usize = 34;
const PRESET_THUMB_W: usize = 120;
const PRESET_THUMB_H: usize = 68;

pub fn run_from_stdin() -> Result<(), String> {
    let stdin = std::io::stdin();
    let mut reader = stdin.lock();
    let mut line = String::new();
    reader
        .read_line(&mut line)
        .map_err(|e| format!("read stdin payload: {e}"))?;
    let payload: OpenEditorPayload = serde_json::from_str(line.trim())
        .map_err(|e| format!("parse OpenEditorPayload: {e}"))?;

    let initial_size = [1120.0, 680.0];
    let viewport = egui::ViewportBuilder::default()
        .with_title("MOSSLS · Particular Studio")
        .with_inner_size(initial_size)
        .with_min_inner_size([840.0, 520.0])
        .with_transparent(false);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "MOSSLS Particular Studio",
        options,
        Box::new(move |cc| {
            install_m3_typography(&cc.egui_ctx);
            install_m3_theme(&cc.egui_ctx);
            Ok(Box::new(ParticularStudioApp::new(payload, &cc.egui_ctx)))
        }),
    )
    .map_err(|e| format!("eframe error: {e}"))
}

fn premul_f32_to_color_image(rgba: &[f32], w: usize, h: usize) -> ColorImage {
    let mut px = Vec::with_capacity(w * h);
    for c in rgba.chunks_exact(4) {
        let r = (c[0].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8;
        let g = (c[1].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8;
        let b = (c[2].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8;
        let a = (c[3].clamp(0.0, 1.0) * 255.0).round() as u8;
        px.push(Color32::from_rgba_unmultiplied(r, g, b, a));
    }
    ColorImage::new([w, h], px)
}

fn make_backdrop(w: usize, h: usize, host_frame: Option<&LoadedFrame>) -> Vec<f32> {
    let mut buf = vec![0.0f32; w * h * 4];
    if let Some(src) = host_frame {
        if src.width > 0 && src.height > 0 && src.rgba.len() >= src.width * src.height * 4 {
            for y in 0..h {
                let sy = ((y as f32 + 0.5) * src.height as f32 / h as f32) as usize;
                let sy = sy.min(src.height - 1);
                for x in 0..w {
                    let sx = ((x as f32 + 0.5) * src.width as f32 / w as f32) as usize;
                    let sx = sx.min(src.width - 1);
                    let si = (sy * src.width + sx) * 4;
                    let di = (y * w + x) * 4;
                    buf[di] = src.rgba[si];
                    buf[di + 1] = src.rgba[si + 1];
                    buf[di + 2] = src.rgba[si + 2];
                    buf[di + 3] = src.rgba[si + 3];
                }
            }
            return buf;
        }
    }
    for px in buf.chunks_exact_mut(4) {
        px[0] = 0.032;
        px[1] = 0.036;
        px[2] = 0.052;
        px[3] = 1.0;
    }
    buf
}

fn studio_slider(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    val: &mut f64,
    min: f64,
    max: f64,
    fmt: impl Fn(f64) -> String,
) -> bool {
    let mut changed = false;
    let decimals = if (max - min).abs() >= 20.0 { 1 } else { 2 };
    let _ = fmt;
    ui.push_id(&id, |ui| {
        let (nv, ch, _dragging, _rel) = m3_expressive_slider(
            ui,
            label,
            *val as f32,
            min as f32,
            max as f32,
            (min.max(0.0).min(max)) as f32,
            decimals,
            [0.16, 0.20, 0.26],
            [0.27, 0.83, 0.86],
            false,
        );
        if ch {
            *val = (nv as f64).clamp(min, max);
            changed = true;
        }
    });
    ui.add_space(3.0);
    changed
}

fn studio_slider_f32(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    label: &str,
    val: &mut f32,
    min: f32,
    max: f32,
    fmt: impl Fn(f32) -> String,
) -> bool {
    let mut d = *val as f64;
    let ch = studio_slider(ui, id, label, &mut d, min as f64, max as f64, |v| fmt(v as f32));
    if ch {
        *val = d as f32;
    }
    ch
}

fn choice_chips(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    selected: &mut i32,
    options: &[&str],
) -> bool {
    ui.label(
        RichText::new(label)
            .size(10.5)
            .color(MOSSLS.on_surface_variant),
    );
    ui.add_space(2.0);
    let mut changed = false;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for (i, &opt) in options.iter().enumerate() {
            let active = *selected == i as i32;
            if m3_toggle_chip(ui, (id_salt, i), opt, active, 24.0).clicked() && !active {
                *selected = i as i32;
                changed = true;
            }
        }
    });
    ui.add_space(5.0);
    changed
}

fn draw_curve_editor(
    ui: &mut egui::Ui,
    id_salt: &str,
    label: &str,
    pts: &mut Vec<[f32; 2]>,
    accent: Color32,
) -> bool {
    ui.label(
        RichText::new(label)
            .size(10.5)
            .color(MOSSLS.on_surface_variant),
    );
    let desired = Vec2::new(ui.available_width().max(120.0), 76.0);
    let (rect, resp) = ui.allocate_exact_size(desired, Sense::click_and_drag());
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(8), Color32::from_rgb(16, 18, 25));
    p.rect_stroke(
        rect,
        CornerRadius::same(8),
        Stroke::new(1.0, MOSSLS.outline_variant),
        StrokeKind::Inside,
    );

    // Grid lines
    for i in 1..4 {
        let t = i as f32 / 4.0;
        let gx = rect.left() + rect.width() * t;
        let gy = rect.top() + rect.height() * t;
        let gc = Color32::from_rgba_unmultiplied(255, 255, 255, 16);
        p.line_segment([Pos2::new(gx, rect.top() + 2.0), Pos2::new(gx, rect.bottom() - 2.0)], Stroke::new(1.0, gc));
        p.line_segment([Pos2::new(rect.left() + 2.0, gy), Pos2::new(rect.right() - 2.0, gy)], Stroke::new(1.0, gc));
    }

    let inner = rect.shrink(6.0);
    let mut changed = false;
    let drag_id = Id::new((id_salt, "drag_pt"));
    let mut active_idx: Option<usize> = ui.ctx().data(|d| d.get_temp(drag_id));

    if let Some(pos) = resp.interact_pointer_pos() {
        let nx = ((pos.x - inner.left()) / inner.width().max(1.0)).clamp(0.0_f32, 1.0_f32);
        let ny = (1.0_f32 - (pos.y - inner.top()) / inner.height().max(1.0)).clamp(0.0_f32, 1.0_f32);
        if resp.drag_started() {
            let mut best = None;
            let mut best_d = 14.0f32;
            for (i, pt) in pts.iter().enumerate() {
                let sx = inner.left() + pt[0] * inner.width();
                let sy = inner.bottom() - pt[1] * inner.height();
                let dist = Pos2::new(sx, sy).distance(pos);
                if dist < best_d {
                    best_d = dist;
                    best = Some(i);
                }
            }
            active_idx = best;
            ui.ctx().data_mut(|d| d.insert_temp(drag_id, active_idx));
        }
        if resp.dragged() {
            if let Some(idx) = active_idx {
                if idx < pts.len() {
                    let is_first = idx == 0;
                    let is_last = idx + 1 == pts.len();
                    let new_x = if is_first {
                        0.0
                    } else if is_last {
                        1.0
                    } else {
                        let lo = pts[idx - 1][0] + 0.02;
                        let hi = pts[idx + 1][0] - 0.02;
                        nx.clamp(lo, hi)
                    };
                    pts[idx] = [new_x, ny];
                    changed = true;
                }
            }
        }
    }
    if resp.drag_stopped() {
        ui.ctx().data_mut(|d| d.remove::<Option<usize>>(drag_id));
    }

    // Draw curve polyline
    let segs = 48usize;
    let mut curve_pts = Vec::with_capacity(segs + 1);
    for i in 0..=segs {
        let u = i as f32 / segs as f32;
        let y = crate::curve_ui::eval_curve_pts(pts, u).clamp(0.0, 1.0);
        curve_pts.push(Pos2::new(
            inner.left() + u * inner.width(),
            inner.bottom() - y * inner.height(),
        ));
    }
    p.add(egui::Shape::line(curve_pts, Stroke::new(2.0, accent)));

    // Draw handles
    for pt in pts.iter() {
        let cp = Pos2::new(
            inner.left() + pt[0] * inner.width(),
            inner.bottom() - pt[1] * inner.height(),
        );
        p.circle_filled(cp, 4.5, Color32::WHITE);
        p.circle_stroke(cp, 4.5, Stroke::new(1.5, accent));
    }
    ui.add_space(4.0);
    changed
}

fn draw_color_ramp_bar(
    ui: &mut egui::Ui,
    id_salt: &str,
    stops: &mut Vec<(f32, [f32; 4])>,
) -> bool {
    if stops.is_empty() {
        stops.push((0.0, [1.0, 1.0, 1.0, 1.0]));
        stops.push((1.0, [0.3, 0.6, 1.0, 1.0]));
    }
    stops.sort_by(|a, b| a.0.total_cmp(&b.0));

    ui.label(
        RichText::new("生命周期渐变色")
            .size(10.5)
            .color(MOSSLS.on_surface_variant),
    );
    let bar_w = ui.available_width().max(120.0);
    let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(bar_w, 18.0), Sense::hover());
    let painter = ui.painter();
    let samples = 36usize;
    let sw = bar_rect.width() / samples as f32;
    for i in 0..samples {
        let u = (i as f32 + 0.5) / samples as f32;
        let col = sample_ramp_local(stops, u);
        let c32 = Color32::from_rgba_unmultiplied(
            (col[0].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8,
            (col[1].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8,
            (col[2].clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0).round() as u8,
            255,
        );
        let r = Rect::from_min_max(
            Pos2::new(bar_rect.left() + i as f32 * sw, bar_rect.top()),
            Pos2::new(bar_rect.left() + (i + 1) as f32 * sw + 0.5, bar_rect.bottom()),
        );
        painter.rect_filled(r, CornerRadius::same(0), c32);
    }
    painter.rect_stroke(
        bar_rect,
        CornerRadius::same(4),
        Stroke::new(1.0, MOSSLS.outline_variant),
        StrokeKind::Inside,
    );

    let mut changed = false;
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
        for (i, stop) in stops.iter_mut().enumerate() {
            let mut rgb = [stop.1[0], stop.1[1], stop.1[2]];
            ui.push_id((id_salt, i), |ui| {
                if ui.color_edit_button_rgb(&mut rgb).changed() {
                    stop.1[0] = rgb[0];
                    stop.1[1] = rgb[1];
                    stop.1[2] = rgb[2];
                    changed = true;
                }
            });
        }
    });
    ui.add_space(4.0);
    changed
}

fn sample_ramp_local(stops: &[(f32, [f32; 4])], u: f32) -> [f32; 4] {
    if stops.is_empty() {
        return [1.0; 4];
    }
    if u <= stops[0].0 {
        return stops[0].1;
    }
    let last = stops[stops.len() - 1];
    if u >= last.0 {
        return last.1;
    }
    for w in stops.windows(2) {
        let (p0, c0) = w[0];
        let (p1, c1) = w[1];
        if u >= p0 && u <= p1 {
            let t = ((u - p0) / (p1 - p0).max(1e-5)).clamp(0.0, 1.0);
            return [
                c0[0] + (c1[0] - c0[0]) * t,
                c0[1] + (c1[1] - c0[1]) * t,
                c0[2] + (c1[2] - c0[2]) * t,
                c0[3] + (c1[3] - c0[3]) * t,
            ];
        }
    }
    last.1
}

struct ParticularStudioApp {
    payload: OpenEditorPayload,
    client: Option<EditorSessionClient>,
    state: ParticularStudioState,
    initial_state_json: String,

    host_frame: Option<LoadedFrame>,
    play_time: f64,
    playing: bool,
    loop_enabled: bool,
    loop_duration: f64,
    last_frame_instant: Instant,

    // Layout dimensions (resizable)
    left_w: f32,
    right_w: f32,
    bottom_h: f32,
    right_tab: usize,
    prev_tab: usize,

    // Preview cache
    preview_tex: Option<TextureHandle>,
    preview_dirty: bool,
    last_preview_push: Instant,
    pending_preview_push: bool,

    // Preset thumbnails & mini-previews
    preset_thumbs: HashMap<usize, TextureHandle>,
    mini_thumbs: HashMap<(u32, u64), TextureHandle>,

    // Drag-to-reorder state for bottom hierarchy stack
    drag_row: Option<usize>,
    closing: bool,
}

impl ParticularStudioApp {
    fn new(payload: OpenEditorPayload, ctx: &egui::Context) -> Self {
        let mut state = if let Some(s) = systems::try_parse_active_state(&payload.state) {
            s
        } else {
            let p = manifest::parse_params(
                &payload.flat,
                &payload.texts,
                [0.0, 0.0],
                payload.layer_size,
                1.0,
            );
            let mut st = ParticularStudioState::from_legacy_params(&p);
            st.use_studio_systems = true;
            st
        };
        let initial_state_json = systems::serialize_state(&state);
        // Ensure the clicked slot has a live editable draft inside Studio
        // (Cancel leaves the host untouched; 确认 commits it as a saved history slot).
        let _ = state.ensure_slot_draft(state.active_slot);

        let host_frame = payload.input.and_then(|img| {
            read_exchange_frame(&payload.exchange_path, &img).ok().map(|rgba| LoadedFrame {
                width: img.width as usize,
                height: img.height as usize,
                origin: img.origin,
                scale: img.scale,
                layer_size: payload.layer_size,
                rgba,
                gen: 1,
                is_synthetic: false,
            })
        });

        let wake_ctx = ctx.clone();
        let wake = Arc::new(move || wake_ctx.request_repaint());
        let client = EditorSessionClient::connect(
            &payload.ipc_addr,
            &payload.session_id,
            &payload.auth_token,
            wake,
        )
        .ok();

        let play_time = payload.time.clamp(0.0, TIMELINE_MAX_SEC);

        Self {
            payload,
            client,
            state,
            initial_state_json,
            host_frame,
            play_time,
            playing: false,
            loop_enabled: true,
            loop_duration: TIMELINE_MAX_SEC,
            last_frame_instant: Instant::now(),
            left_w: 238.0,
            right_w: 288.0,
            bottom_h: 138.0,
            right_tab: 0,
            prev_tab: 0,
            preview_tex: None,
            preview_dirty: true,
            last_preview_push: Instant::now(),
            pending_preview_push: false,
            preset_thumbs: HashMap::new(),
            mini_thumbs: HashMap::new(),
            drag_row: None,
            closing: false,
        }
    }

    fn mark_dirty(&mut self) {
        self.state.use_studio_systems = true;
        self.preview_dirty = true;
        self.pending_preview_push = true;
    }

    fn push_live_preview_if_due(&mut self) {
        if !self.pending_preview_push {
            return;
        }
        if self.last_preview_push.elapsed().as_millis() < 65 {
            return;
        }
        self.pending_preview_push = false;
        self.last_preview_push = Instant::now();
        if let Some(ref client) = self.client {
            let val = systems::serialize_state(&self.state);
            client.send(EditorToHost::PreviewParams {
                set_params: vec![UiParamUpdate {
                    id: "particular_studio_ui".to_string(),
                    value: Value::String(val),
                }],
                merge_key: Some("particular_studio".to_string()),
            });
        }
    }

    fn commit_and_close(&mut self, ctx: &egui::Context) {
        if self.closing {
            return;
        }
        self.closing = true;
        self.state.use_studio_systems = true;
        let json = systems::serialize_state(&self.state);
        if let Some(ref mut client) = self.client {
            client.send(EditorToHost::Commit {
                set_params: vec![UiParamUpdate {
                    id: "particular_studio_ui".to_string(),
                    value: Value::String(json),
                }],
            });
            client.send(EditorToHost::Closed {});
            client.flush_on_exit();
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn cancel_and_close(&mut self, ctx: &egui::Context) {
        if self.closing {
            return;
        }
        self.closing = true;
        if let Some(ref mut client) = self.client {
            client.send(EditorToHost::Cancel {});
            client.send(EditorToHost::Closed {});
            client.flush_on_exit();
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn poll_ipc(&mut self, ctx: &egui::Context) {
        let mut events = Vec::new();
        if let Some(ref client) = self.client {
            while let Some(ev) = client.try_recv() {
                events.push(ev);
            }
        }
        for ev in events {
            match ev {
                ClientEvent::Message(HostToEditor::FrameReady { image, layer_size, .. }) => {
                    if let Ok(rgba) = read_exchange_frame(&self.payload.exchange_path, &image) {
                        let gen = self.host_frame.as_ref().map(|f| f.gen + 1).unwrap_or(1);
                        self.host_frame = Some(LoadedFrame {
                            width: image.width as usize,
                            height: image.height as usize,
                            origin: image.origin,
                            scale: image.scale,
                            layer_size,
                            rgba,
                            gen,
                            is_synthetic: false,
                        });
                        self.preview_dirty = true;
                    }
                }
                ClientEvent::Message(HostToEditor::Focus {}) => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                ClientEvent::Message(HostToEditor::Close {}) => {
                    self.closing = true;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                ClientEvent::Message(HostToEditor::ParamsChanged { state, .. }) => {
                    if let Some(mut st) = systems::try_parse_active_state(&state) {
                        let slot = st.active_slot;
                        let _ = st.ensure_slot_draft(slot);
                        self.state = st;
                        self.preview_dirty = true;
                    }
                }
                ClientEvent::Message(HostToEditor::FrameError { .. }) | ClientEvent::Disconnected(_) => {}
            }
        }
    }

    fn ensure_preview_texture(&mut self, ctx: &egui::Context) {
        if !self.preview_dirty && self.preview_tex.is_some() {
            return;
        }
        self.preview_dirty = false;

        let aspect = if let Some(ref f) = self.host_frame {
            (f.width as f64 / f.height.max(1) as f64).clamp(0.4, 2.8)
        } else {
            let ls = self.payload.layer_size;
            if ls[0] > 1.0 && ls[1] > 1.0 {
                (ls[0] / ls[1]).clamp(0.4, 2.8)
            } else {
                16.0 / 9.0
            }
        };
        let (pw, ph) = if aspect >= 1.0 {
            let w = PREVIEW_MAX_W;
            let h = ((w as f64 / aspect).round() as usize).clamp(160, PREVIEW_MAX_H);
            (w, h)
        } else {
            let h = PREVIEW_MAX_H;
            let w = ((h as f64 * aspect).round() as usize).clamp(160, PREVIEW_MAX_W);
            (w, h)
        };

        let mut buf = make_backdrop(pw, ph, self.host_frame.as_ref());
        let lw = if self.payload.layer_size[0] > 1.0 {
            self.payload.layer_size[0]
        } else {
            1920.0
        };
        let lh = if self.payload.layer_size[1] > 1.0 {
            self.payload.layer_size[1]
        } else {
            1080.0
        };
        let scale = (pw as f64 / lw).max(0.05);

        let _ = engine::render_multi_system(
            &mut buf,
            pw,
            ph,
            self.play_time,
            [0.0, 0.0],
            [lw, lh],
            scale,
            &self.state,
        );

        let img = premul_f32_to_color_image(&buf, pw, ph);
        if let Some(ref mut tex) = self.preview_tex {
            tex.set(img, TextureOptions::LINEAR);
        } else {
            self.preview_tex = Some(ctx.load_texture("particular_preview", img, TextureOptions::LINEAR));
        }
    }

    fn get_or_build_preset_thumb(&mut self, ctx: &egui::Context, idx: usize) -> &TextureHandle {
        self.preset_thumbs.entry(idx).or_insert_with(|| {
            let st = (PRESETS[idx].build)();
            let mut buf = make_backdrop(PRESET_THUMB_W, PRESET_THUMB_H, None);
            let scale = PRESET_THUMB_W as f64 / 1280.0;
            let _ = engine::render_multi_system(
                &mut buf,
                PRESET_THUMB_W,
                PRESET_THUMB_H,
                1.6,
                [0.0, 0.0],
                [1280.0, 720.0],
                scale,
                &st,
            );
            let img = premul_f32_to_color_image(&buf, PRESET_THUMB_W, PRESET_THUMB_H);
            ctx.load_texture(format!("preset_thumb_{idx}"), img, TextureOptions::LINEAR)
        })
    }

    fn get_or_build_mini_thumb(&mut self, ctx: &egui::Context, sys: &ParticleSystemNode) -> &TextureHandle {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        use std::hash::{Hash, Hasher};
        sys.particle_type.hash(&mut h);
        sys.emitter_type.hash(&mut h);
        sys.size.to_bits().hash(&mut h);
        sys.particles_per_sec.to_bits().hash(&mut h);
        sys.opacity.to_bits().hash(&mut h);
        sys.velocity.to_bits().hash(&mut h);
        sys.gravity.to_bits().hash(&mut h);
        sys.enabled.hash(&mut h);
        for &(p, c) in &sys.color_ramp {
            p.to_bits().hash(&mut h);
            for ch in c {
                ch.to_bits().hash(&mut h);
            }
        }
        let key = (sys.uid, h.finish());
        self.mini_thumbs.entry(key).or_insert_with(|| {
            let iso = self.state.isolated_state(sys.uid);
            let mut buf = make_backdrop(MINI_W, MINI_H, None);
            let scale = MINI_W as f64 / 960.0;
            let _ = engine::render_multi_system(
                &mut buf,
                MINI_W,
                MINI_H,
                1.4,
                [0.0, 0.0],
                [960.0, 540.0],
                scale,
                &iso,
            );
            let img = premul_f32_to_color_image(&buf, MINI_W, MINI_H);
            ctx.load_texture(format!("mini_{}_{}", key.0, key.1), img, TextureOptions::LINEAR)
        })
    }

    fn draw_top_bar(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.horizontal_centered(|ui| {
            // Left: ONLY MOSSLS square logo badge
            let (logo_rect, _) = ui.allocate_exact_size(Vec2::new(28.0, 28.0), Sense::hover());
            draw_mossls_logo_badge(ui.painter(), logo_rect);

            ui.add_space(12.0);

            // Center: 10-slot quick switcher (S1..S10)
            ui.spacing_mut().item_spacing.x = 4.0;
            for s in 0..systems::MAX_SLOTS as u8 {
                let occ = self.state.system_in_slot(s).map(|(_, n)| (n.is_subsystem(), n.enabled));
                let is_active = self.state.active_slot == s;
                let (sr, sresp) = ui.allocate_exact_size(Vec2::new(26.0, 26.0), Sense::click());
                let bg = if is_active {
                    MOSSLS.primary
                } else if occ.is_some() {
                    MOSSLS.surface_container_high
                } else if sresp.hovered() {
                    MOSSLS.surface_container_highest
                } else {
                    MOSSLS.surface_container
                };
                let p = ui.painter();
                p.rect_filled(sr, CornerRadius::same(7), bg);
                if !is_active && occ.is_some() {
                    p.rect_stroke(sr, CornerRadius::same(7), Stroke::new(1.0, MOSSLS.primary.linear_multiply(0.55)), StrokeKind::Inside);
                }
                let text_col = if is_active {
                    MOSSLS.on_primary
                } else if occ.is_some() {
                    MOSSLS.on_surface
                } else {
                    MOSSLS.on_surface_variant
                };
                p.text(
                    sr.center(),
                    Align2::CENTER_CENTER,
                    format!("{}", s + 1),
                    FontId::new(11.0, if is_active || occ.is_some() { font_medium() } else { egui::FontFamily::Monospace }),
                    text_col,
                );
                if let Some((is_sub, enabled)) = occ {
                    let dot_col = if is_active {
                        MOSSLS.on_primary
                    } else if is_sub {
                        MOSSLS.secondary
                    } else if enabled {
                        MOSSLS.primary
                    } else {
                        MOSSLS.on_surface_variant
                    };
                    p.circle_filled(Pos2::new(sr.center().x, sr.max.y - 4.0), 1.8, dot_col);
                }
                if sresp.clicked() {
                    let _ = self.state.ensure_slot_draft(s);
                    self.preview_dirty = true;
                }
            }

            // Right: Clear / Reset vector icons + 取消 + 确认
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if m3_button(ui, "done_btn", "确认", BtnKind::Filled, 28.0).clicked() {
                    self.commit_and_close(ctx);
                }
                if m3_button(ui, "cancel_btn", "取消", BtnKind::Tonal, 28.0).clicked() {
                    self.cancel_and_close(ctx);
                }
                ui.add_space(4.0);
                if m3_vector_icon_button(
                    ui,
                    "reset_all_btn",
                    M3Icon::Reset,
                    false,
                    MOSSLS.on_surface_variant,
                    Vec2::new(26.0, 26.0),
                    "重置",
                )
                .clicked()
                {
                    let mut st = systems::parse_state(&self.initial_state_json);
                    let _ = st.ensure_slot_draft(self.state.active_slot);
                    self.state = st;
                    self.mark_dirty();
                }
                if m3_vector_icon_button(
                    ui,
                    "clear_all_btn",
                    M3Icon::Clear,
                    false,
                    MOSSLS.error,
                    Vec2::new(26.0, 26.0),
                    "清空系统",
                )
                .clicked()
                {
                    self.state.systems.clear();
                    self.state.selected = None;
                    self.state.preset_name = "空白工程".to_string();
                    self.mark_dirty();
                }
            });
        });
    }

    fn draw_left_presets(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        egui::ScrollArea::vertical()
            .id_salt("preset_browser_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                for f_idx in 0..FOLDER_NAMES.len() {
                    let is_open = self.state.open_folders[f_idx];
                    let header_resp = ui.horizontal(|ui| {
                        let avail_w = ui.available_width();
                        let (row_rect, resp) = ui.allocate_exact_size(Vec2::new(avail_w, 26.0), Sense::click());
                        let bg = if resp.hovered() {
                            MOSSLS.surface_container_highest
                        } else {
                            Color32::TRANSPARENT
                        };
                        ui.painter().rect_filled(row_rect, CornerRadius::same(6), bg);
                        let chev = if is_open { M3Icon::ChevronDown } else { M3Icon::ChevronRight };
                        draw_m3_icon(
                            ui.painter(),
                            Pos2::new(row_rect.left() + 10.0, row_rect.center().y),
                            11.0,
                            chev,
                            MOSSLS.on_surface_variant,
                        );
                        draw_m3_icon(
                            ui.painter(),
                            Pos2::new(row_rect.left() + 26.0, row_rect.center().y),
                            13.0,
                            if is_open { M3Icon::FolderOpen } else { M3Icon::Folder },
                            if is_open { MOSSLS.primary } else { MOSSLS.on_surface_variant },
                        );
                        ui.painter().text(
                            Pos2::new(row_rect.left() + 40.0, row_rect.center().y),
                            Align2::LEFT_CENTER,
                            FOLDER_NAMES[f_idx],
                            FontId::new(11.5, font_medium()),
                            if is_open { MOSSLS.on_surface } else { MOSSLS.on_surface_variant },
                        );
                        resp
                    });
                    if header_resp.inner.clicked() {
                        self.state.open_folders[f_idx] = !self.state.open_folders[f_idx];
                    }

                    if self.state.open_folders[f_idx] {
                        let items = presets::presets_in_folder(f_idx);
                        let col_gap = 6.0;
                        let thumb_w = ((ui.available_width() - col_gap) * 0.5).max(76.0);
                        let thumb_h = (thumb_w * (9.0 / 16.0)).max(44.0);
                        for chunk in items.chunks(2) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = col_gap;
                                for &(p_idx, entry) in chunk {
                                    let tex_id = self.get_or_build_preset_thumb(ctx, p_idx).id();
                                    let is_current = self.state.preset_name == entry.name;
                                    let (card_rect, resp) = ui.allocate_exact_size(
                                        Vec2::new(thumb_w, thumb_h + 18.0),
                                        Sense::click(),
                                    );
                                    let img_rect = Rect::from_min_size(card_rect.min, Vec2::new(thumb_w, thumb_h));
                                    ui.painter().image(
                                        tex_id,
                                        img_rect,
                                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                                        Color32::WHITE,
                                    );
                                    if is_current || resp.hovered() {
                                        let stroke_col = if is_current {
                                            MOSSLS.primary
                                        } else {
                                            Color32::from_rgba_unmultiplied(180, 210, 255, 160)
                                        };
                                        ui.painter().rect_stroke(
                                            img_rect,
                                            CornerRadius::same(4),
                                            Stroke::new(1.5, stroke_col),
                                            StrokeKind::Inside,
                                        );
                                    }
                                    ui.painter().text(
                                        Pos2::new(img_rect.center().x, img_rect.bottom() + 9.0),
                                        Align2::CENTER_CENTER,
                                        entry.name,
                                        FontId::new(10.0, font_medium()),
                                        if is_current || resp.hovered() {
                                            MOSSLS.on_surface
                                        } else {
                                            MOSSLS.on_surface_variant
                                        },
                                    );
                                    if resp.clicked() {
                                        let target_slot = self.state.active_slot;
                                        self.state.apply_preset_to_slot((entry.build)(), target_slot);
                                        self.mark_dirty();
                                    }
                                }
                            });
                        }
                        ui.add_space(4.0);
                    }
                }
            });
    }

    fn draw_timeline_bar(&mut self, ui: &mut egui::Ui) {
        let bar_rect = ui.available_rect_before_wrap();
        let p = ui.painter();
        p.rect_filled(bar_rect, CornerRadius::same(10), MOSSLS.surface_container_low);
        p.rect_stroke(
            bar_rect,
            CornerRadius::same(10),
            Stroke::new(1.0, MOSSLS.outline_variant.linear_multiply(0.55)),
            StrokeKind::Inside,
        );

        ui.scope_builder(egui::UiBuilder::new().max_rect(bar_rect.shrink2(Vec2::new(10.0, 6.0))), |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if m3_vector_icon_button(
                    ui,
                    "tl_rewind",
                    M3Icon::Rewind,
                    false,
                    MOSSLS.on_surface_variant,
                    Vec2::new(26.0, 26.0),
                    "回到起点",
                )
                .clicked()
                {
                    self.play_time = 0.0;
                    self.preview_dirty = true;
                }
                let play_icon = if self.playing { M3Icon::Pause } else { M3Icon::Play };
                if m3_vector_icon_button(
                    ui,
                    "tl_play",
                    play_icon,
                    self.playing,
                    MOSSLS.primary,
                    Vec2::new(28.0, 26.0),
                    if self.playing { "暂停 (Space)" } else { "播放 (Space)" },
                )
                .clicked()
                {
                    self.playing = !self.playing;
                    self.last_frame_instant = Instant::now();
                }
                if m3_vector_icon_button(
                    ui,
                    "tl_loop",
                    M3Icon::Loop,
                    self.loop_enabled,
                    MOSSLS.primary,
                    Vec2::new(26.0, 26.0),
                    "循环播放",
                )
                .clicked()
                {
                    self.loop_enabled = !self.loop_enabled;
                }

                ui.add_space(4.0);

                // Custom interactive timeline ruler with ticks + playhead
                let right_reserve = 112.0;
                let ruler_w = (ui.available_width() - right_reserve).max(120.0);
                let (ruler_r, ruler_resp) = ui.allocate_exact_size(Vec2::new(ruler_w, 30.0), Sense::click_and_drag());
                let rp = ui.painter();
                rp.rect_filled(ruler_r, CornerRadius::same(6), MOSSLS.surface_container_lowest);

                let dur = self.loop_duration.max(1.0);
                let t_norm = (self.play_time / dur).clamp(0.0, 1.0) as f32;
                let px_head = ruler_r.left() + t_norm * ruler_r.width();

                // Progress glow track
                let fill_r = Rect::from_min_max(
                    Pos2::new(ruler_r.left(), ruler_r.bottom() - 4.0),
                    Pos2::new(px_head, ruler_r.bottom()),
                );
                rp.rect_filled(fill_r, CornerRadius::same(2), MOSSLS.primary.linear_multiply(0.85));

                // Second & half-second ticks
                let max_sec = dur.ceil() as i32;
                let step = if max_sec <= 8 { 1 } else if max_sec <= 16 { 2 } else { 4 };
                for s in 0..=max_sec {
                    let frac = (s as f64 / dur).clamp(0.0, 1.0) as f32;
                    let tx = ruler_r.left() + frac * ruler_r.width();
                    if s % step == 0 {
                        rp.line_segment(
                            [Pos2::new(tx, ruler_r.top() + 3.0), Pos2::new(tx, ruler_r.bottom() - 5.0)],
                            Stroke::new(1.0, Color32::from_rgba_unmultiplied(180, 195, 220, 72)),
                        );
                        if tx < ruler_r.right() - 16.0 {
                            rp.text(
                                Pos2::new(tx + 3.0, ruler_r.top() + 9.0),
                                Align2::LEFT_CENTER,
                                format!("{s}s"),
                                FontId::new(8.5, egui::FontFamily::Monospace),
                                MOSSLS.on_surface_variant,
                            );
                        }
                    } else {
                        rp.line_segment(
                            [Pos2::new(tx, ruler_r.bottom() - 10.0), Pos2::new(tx, ruler_r.bottom() - 5.0)],
                            Stroke::new(1.0, Color32::from_rgba_unmultiplied(160, 175, 200, 42)),
                        );
                    }
                }

                // Playhead line + diamond thumb
                rp.line_segment(
                    [Pos2::new(px_head, ruler_r.top()), Pos2::new(px_head, ruler_r.bottom())],
                    Stroke::new(2.0, MOSSLS.primary),
                );
                let top_tri = vec![
                    Pos2::new(px_head, ruler_r.top() + 7.0),
                    Pos2::new(px_head - 5.0, ruler_r.top()),
                    Pos2::new(px_head + 5.0, ruler_r.top()),
                ];
                rp.add(egui::Shape::convex_polygon(top_tri, MOSSLS.primary, Stroke::NONE));

                if (ruler_resp.clicked() || ruler_resp.dragged()) && ruler_r.width() > 1.0 {
                    if let Some(pos) = ruler_resp.interact_pointer_pos() {
                        let frac = ((pos.x - ruler_r.left()) / ruler_r.width()).clamp(0.0, 1.0) as f64;
                        self.play_time = frac * dur;
                        self.preview_dirty = true;
                    }
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let mut d = self.loop_duration;
                    if ui
                        .add(
                            egui::DragValue::new(&mut d)
                                .range(1.0..=20.0)
                                .speed(0.25)
                                .fixed_decimals(0)
                                .suffix("s"),
                        )
                        .changed()
                    {
                        self.loop_duration = d.clamp(1.0, 20.0);
                        if self.play_time > self.loop_duration {
                            self.play_time = self.loop_duration;
                        }
                        self.preview_dirty = true;
                    }
                    ui.label(
                        RichText::new(format!("{:.2}s /", self.play_time))
                            .size(10.0)
                            .monospace()
                            .color(MOSSLS.on_surface),
                    );
                });
            });
        });
    }

    fn draw_center_viewport(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        self.ensure_preview_texture(ctx);
        let full = ui.available_rect_before_wrap();
        let tl_h = 46.0_f32;
        let gap = 6.0_f32;
        let vp_rect = Rect::from_min_max(full.min, Pos2::new(full.max.x, (full.max.y - tl_h - gap).max(full.min.y + 120.0))).shrink(6.0);
        let tl_rect = Rect::from_min_max(Pos2::new(full.min.x + 6.0, vp_rect.max.y + gap), Pos2::new(full.max.x - 6.0, full.max.y - 4.0));
        let painter = ui.painter();
        painter.rect_filled(vp_rect, CornerRadius::same(10), Color32::from_rgb(10, 11, 15));

        let mut move_emitter: Option<(usize, f64, f64)> = None;
        let mut orbit_cam: Option<(f64, f64)> = None;
        if let Some(ref tex) = self.preview_tex {
            let ts = tex.size_vec2();
            let aspect = (ts.x / ts.y.max(1.0)).max(0.2);
            let mut fit_w = vp_rect.width();
            let mut fit_h = fit_w / aspect;
            if fit_h > vp_rect.height() {
                fit_h = vp_rect.height();
                fit_w = fit_h * aspect;
            }
            let img_rect = Rect::from_center_size(vp_rect.center(), Vec2::new(fit_w, fit_h));
            let resp = ui.allocate_rect(img_rect, Sense::drag());

            // Left-drag moves selected emitter XY; Right-drag or Alt-drag orbits 3D camera
            if resp.dragged() {
                let delta = resp.drag_delta();
                let alt = ui.input(|i| i.modifiers.alt);
                let right_down = ui.input(|i| i.pointer.secondary_down());
                if alt || right_down {
                    orbit_cam = Some((
                        (self.state.camera_orbit_y + delta.x as f64 * 0.35).clamp(-180.0, 180.0),
                        (self.state.camera_orbit_x + delta.y as f64 * 0.35).clamp(-89.0, 89.0),
                    ));
                } else if let Some(sel) = self.state.selected {
                    let lw = self.payload.layer_size[0].max(640.0);
                    let lh = self.payload.layer_size[1].max(360.0);
                    move_emitter = Some((
                        sel,
                        delta.x as f64 * (lw / fit_w.max(1.0) as f64),
                        delta.y as f64 * (lh / fit_h.max(1.0) as f64),
                    ));
                }
            }

            ui.painter().image(
                tex.id(),
                img_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            ui.painter().rect_stroke(
                img_rect,
                CornerRadius::same(4),
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20)),
                StrokeKind::Inside,
            );
        }
        if let Some((oy, ox)) = orbit_cam {
            self.state.camera_orbit_y = oy;
            self.state.camera_orbit_x = ox;
            self.mark_dirty();
        } else if let Some((sel, dx, dy)) = move_emitter {
            if let Some(sys) = self.state.systems.get_mut(sel) {
                sys.emitter_pos[0] += dx;
                sys.emitter_pos[1] += dy;
                self.mark_dirty();
            }
        }
        // Dedicated Timeline & Loop bar strictly below the viewport
        ui.scope_builder(egui::UiBuilder::new().max_rect(tl_rect), |ui| {
            self.draw_timeline_bar(ui);
        });
    }

    fn draw_bottom_hierarchy(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let mut pending_action: Option<HierarchyAction> = None;

        egui::ScrollArea::vertical()
            .id_salt("hierarchy_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 3.0;
                let count = self.state.systems.len();
                let mut row_rects: Vec<Rect> = Vec::with_capacity(count);

                for idx in 0..count {
                    let sys = self.state.systems[idx].clone();
                    let is_sub = sys.is_subsystem();
                    let is_sel = self.state.selected == Some(idx);
                    let tex_id = self.get_or_build_mini_thumb(ctx, &sys).id();

                    let row_w = ui.available_width();
                    let (row_rect, resp) = ui.allocate_exact_size(Vec2::new(row_w, 42.0), Sense::click_and_drag());
                    row_rects.push(row_rect);

                    let bg = if is_sel {
                        MOSSLS.surface_container_highest
                    } else if resp.hovered() {
                        MOSSLS.surface_container_high
                    } else {
                        MOSSLS.surface_container_low
                    };
                    ui.painter().rect_filled(row_rect, CornerRadius::same(8), bg);

                    if resp.clicked() {
                        self.state.selected = Some(idx);
                        self.state.active_slot = sys.slot;
                    }
                    if resp.drag_started() {
                        self.drag_row = Some(idx);
                    }

                    let indent = if is_sub { 26.0 } else { 8.0 };
                    let thumb_rect = Rect::from_min_size(
                        Pos2::new(row_rect.left() + indent, row_rect.center().y - MINI_H as f32 * 0.5),
                        Vec2::new(MINI_W as f32, MINI_H as f32),
                    );
                    ui.painter().image(
                        tex_id,
                        thumb_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        if sys.enabled { Color32::WHITE } else { Color32::from_gray(110) },
                    );
                    ui.painter().rect_stroke(
                        thumb_rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 28)),
                        StrokeKind::Inside,
                    );

                    // Slot badge + System name + parent link badge
                    let slot_tag = format!("槽 {}", sys.slot + 1);
                    let label = if is_sub {
                        if let Some(puid) = sys.parent_uid() {
                            if let Some(parent) = self.state.systems.iter().find(|p| p.uid == puid) {
                                format!("{slot_tag}  {}  (父:槽 {} · {})", sys.name, parent.slot + 1, sys.trigger_label())
                            } else {
                                format!("{slot_tag}  {}  · {}", sys.name, sys.trigger_label())
                            }
                        } else {
                            format!("{slot_tag}  {}  · {}", sys.name, sys.trigger_label())
                        }
                    } else {
                        format!("{slot_tag}  {}", sys.name)
                    };
                    ui.painter().text(
                        Pos2::new(thumb_rect.right() + 10.0, row_rect.center().y),
                        Align2::LEFT_CENTER,
                        &label,
                        FontId::new(11.5, font_medium()),
                        if sys.enabled { MOSSLS.on_surface } else { MOSSLS.on_surface_variant },
                    );

                    // Right-aligned vector action controls inside row_rect
                    let actions_rect = Rect::from_min_max(
                        Pos2::new(row_rect.right() - 210.0, row_rect.top()),
                        Pos2::new(row_rect.right() - 6.0, row_rect.bottom()),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(actions_rect), |ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if m3_vector_icon_button(
                                ui,
                                ("del_sys", sys.uid),
                                M3Icon::Delete,
                                false,
                                MOSSLS.error,
                                Vec2::new(24.0, 24.0),
                                "删除",
                            )
                            .clicked()
                            {
                                pending_action = Some(HierarchyAction::Delete(idx));
                            }
                            if m3_vector_icon_button(
                                ui,
                                ("dup_sys", sys.uid),
                                M3Icon::Duplicate,
                                false,
                                MOSSLS.on_surface_variant,
                                Vec2::new(24.0, 24.0),
                                "复制",
                            )
                            .clicked()
                            {
                                pending_action = Some(HierarchyAction::Duplicate(idx));
                            }
                            if !is_sub {
                                if m3_button(ui, ("add_sub", sys.uid), "+子", BtnKind::Tonal, 22.0).clicked() {
                                    pending_action = Some(HierarchyAction::AddSub(sys.uid));
                                }
                            }
                            if m3_vector_icon_button(
                                ui,
                                ("solo_sys", sys.uid),
                                if sys.solo { M3Icon::SoloOn } else { M3Icon::SoloOff },
                                sys.solo,
                                MOSSLS.primary,
                                Vec2::new(24.0, 24.0),
                                "独奏",
                            )
                            .clicked()
                            {
                                pending_action = Some(HierarchyAction::ToggleSolo(idx));
                            }
                            if m3_vector_icon_button(
                                ui,
                                ("eye_sys", sys.uid),
                                if sys.enabled { M3Icon::EyeOpen } else { M3Icon::EyeClosed },
                                sys.enabled,
                                MOSSLS.primary,
                                Vec2::new(24.0, 24.0),
                                "显隐",
                            )
                            .clicked()
                            {
                                pending_action = Some(HierarchyAction::ToggleEnabled(idx));
                            }
                        });
                    });
                }

                // Handle drag-to-reorder drop
                if let Some(from) = self.drag_row {
                    if ui.input(|i| i.pointer.any_released()) {
                        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
                            for (i, r) in row_rects.iter().enumerate() {
                                if r.contains(pos) && i != from {
                                    pending_action = Some(HierarchyAction::Move(from, i));
                                    break;
                                }
                            }
                        }
                        self.drag_row = None;
                    }
                }

                let slots_full = self.state.first_free_slot().is_none();
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    if slots_full {
                        ui.label(
                            RichText::new("已满 10/10 槽")
                                .size(10.5)
                                .color(MOSSLS.on_surface_variant),
                        );
                    } else if m3_button(ui, "add_primary_btn", "+ 主系统", BtnKind::Tonal, 26.0).clicked() {
                        pending_action = Some(HierarchyAction::AddPrimary);
                    }
                });
            });

        if let Some(act) = pending_action {
            match act {
                HierarchyAction::AddPrimary => {
                    let _ = self.state.add_primary();
                }
                HierarchyAction::AddSub(parent_uid) => {
                    let _ = self.state.add_subsystem(parent_uid);
                }
                HierarchyAction::Duplicate(idx) => {
                    self.state.duplicate_system(idx);
                }
                HierarchyAction::Delete(idx) => {
                    self.state.delete_system(idx);
                }
                HierarchyAction::ToggleEnabled(idx) => {
                    if let Some(s) = self.state.systems.get_mut(idx) {
                        s.enabled = !s.enabled;
                    }
                }
                HierarchyAction::ToggleSolo(idx) => {
                    if let Some(s) = self.state.systems.get_mut(idx) {
                        s.solo = !s.solo;
                    }
                }
                HierarchyAction::Move(from, to) => {
                    self.state.move_system(from, to);
                }
            }
            self.mark_dirty();
        }
    }

    fn draw_right_inspector(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let tabs = ["发射器", "粒子", "物理", "世界与相机"];
        if let Some(new_tab) = m3_sliding_tabs(ui, Id::new("inspector_tabs"), &tabs, self.right_tab, MOSSLS.primary, 28.0) {
            if new_tab != self.right_tab {
                self.prev_tab = self.right_tab;
                self.right_tab = new_tab;
            }
        }
        ui.add_space(6.0);

        let dir = if self.right_tab >= self.prev_tab { 1.0 } else { -1.0 };
        let (alpha, slide_x) = m3_transition_alpha_slide(
            ctx,
            Id::new("inspector_tab_anim"),
            self.right_tab as u64,
            dir,
        );

        let mut changed = false;
        let mut parent_change: Option<(usize, Option<u32>)> = None;
        let parent_candidates: Vec<(u32, u8, String)> = self
            .state
            .systems
            .iter()
            .filter(|s| !s.is_subsystem())
            .map(|s| (s.uid, s.slot, s.name.clone()))
            .collect();

        egui::ScrollArea::vertical()
            .id_salt("inspector_scroll")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_opacity(alpha.clamp(0.15, 1.0));
                ui.add_space(0.0);
                if slide_x.abs() > 0.5 {
                    ui.horizontal(|ui| ui.add_space(slide_x.max(0.0)));
                }

                match self.right_tab {
                    0..=2 => {
                        let Some(sel) = self.state.selected else {
                            ui.label(
                                RichText::new("请在下方选择或新建粒子系统")
                                    .size(11.5)
                                    .color(MOSSLS.on_surface_variant),
                            );
                            return;
                        };
                        let Some(sys) = self.state.systems.get_mut(sel) else {
                            return;
                        };

                        match self.right_tab {
                            0 => {
                                // Universal Parent/Primary Emitter selector: lets ANY slot act as a Sub-Particle system of another primary slot
                                let my_uid = sys.uid;
                                let mut cur_parent = sys.parent_uid();
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new("主粒子 (父系统)")
                                            .size(10.5)
                                            .color(MOSSLS.primary),
                                    );
                                    let cur_text = match cur_parent {
                                        None => "无 (独立主系统)".to_string(),
                                        Some(puid) => parent_candidates
                                            .iter()
                                            .find(|(uid, _, _)| *uid == puid)
                                            .map(|(_, sl, n)| format!("槽 {} · {}", sl + 1, n))
                                            .unwrap_or_else(|| "无 (独立主系统)".to_string()),
                                    };
                                    egui::ComboBox::from_id_salt("emitter_parent_combo")
                                        .selected_text(cur_text)
                                        .show_ui(ui, |ui| {
                                            if ui
                                                .selectable_value(&mut cur_parent, None, "无 (独立主系统)")
                                                .changed()
                                            {
                                                parent_change = Some((sel, None));
                                            }
                                            for (uid, sl, name) in &parent_candidates {
                                                if *uid == my_uid {
                                                    continue;
                                                }
                                                let lbl = format!("槽 {} · {}", sl + 1, name);
                                                if ui.selectable_value(&mut cur_parent, Some(*uid), lbl).changed() {
                                                    parent_change = Some((sel, Some(*uid)));
                                                }
                                            }
                                        });
                                });
                                ui.add_space(4.0);

                                // Auto-show Sub-System controls when a Sub-System is selected
                                if let SystemRole::SubSystem {
                                    parent_uid: _,
                                    ref mut trigger,
                                    ref mut inherit_velocity,
                                    ref mut inherit_color,
                                    ref mut inherit_size,
                                } = sys.role
                                {
                                    let mut trig_idx = *trigger as i32;
                                    if choice_chips(
                                        ui,
                                        "sub_trigger",
                                        "触发方式",
                                        &mut trig_idx,
                                        &["关闭", "持续", "反弹", "消亡"],
                                    ) {
                                        *trigger = AuxEmitMode::from_index(trig_idx);
                                        changed = true;
                                    }
                                    changed |= studio_slider_f32(ui, "sub_iv", "速度继承", inherit_velocity, 0.0, 1.5, |v| format!("{:.0}%", v * 100.0));
                                    changed |= studio_slider_f32(ui, "sub_ic", "颜色继承", inherit_color, 0.0, 1.0, |v| format!("{:.0}%", v * 100.0));
                                    changed |= studio_slider_f32(ui, "sub_is", "大小继承", inherit_size, 0.0, 1.5, |v| format!("{:.0}%", v * 100.0));
                                    ui.separator();
                                } else {
                                    changed |= choice_chips(
                                        ui,
                                        "emitter_type",
                                        "发射器形状",
                                        &mut sys.emitter_type,
                                        &["点", "盒", "球", "环", "网格"],
                                    );
                                    changed |= studio_slider(ui, "em_x", "位置 X", &mut sys.emitter_pos[0], -1200.0, 1200.0, |v| format!("{v:.0} px"));
                                    changed |= studio_slider(ui, "em_y", "位置 Y", &mut sys.emitter_pos[1], -800.0, 800.0, |v| format!("{v:.0} px"));
                                    changed |= studio_slider(ui, "em_z", "位置 Z", &mut sys.emitter_pos[2], -1200.0, 1200.0, |v| format!("{v:.0} px"));
                                    changed |= studio_slider(ui, "em_sx", "尺寸 X", &mut sys.emitter_size_x, 0.0, 2000.0, |v| format!("{v:.0}"));
                                    changed |= studio_slider(ui, "em_sy", "尺寸 Y", &mut sys.emitter_size_y, 0.0, 1200.0, |v| format!("{v:.0}"));
                                    changed |= studio_slider(ui, "em_sz", "尺寸 Z", &mut sys.emitter_size_z, 0.0, 1200.0, |v| format!("{v:.0}"));
                                }

                                changed |= studio_slider(ui, "pps", "发射率", &mut sys.particles_per_sec, 0.0, 300.0, |v| format!("{v:.0}/s"));
                                changed |= studio_slider(ui, "vel", "初速度", &mut sys.velocity, 0.0, 900.0, |v| format!("{v:.0}"));
                                changed |= studio_slider(ui, "vel_r", "速度随机", &mut sys.velocity_random, 0.0, 1.0, |v| format!("{:.0}%", v * 100.0));
                                changed |= choice_chips(
                                    ui,
                                    "dir_mode",
                                    "方向模式",
                                    &mut sys.direction_mode,
                                    &["均匀", "定向", "双向", "盘面", "向外"],
                                );
                                changed |= studio_slider(ui, "spread", "扩散角", &mut sys.spread_angle, 0.0, 180.0, |v| format!("{v:.0}°"));
                                changed |= studio_slider(ui, "prerun", "预运行", &mut sys.pre_run_sec, 0.0, 6.0, |v| format!("{v:.1}s"));
                            }
                            1 => {
                                changed |= choice_chips(
                                    ui,
                                    "p_type",
                                    "粒子形状",
                                    &mut sys.particle_type,
                                    &["柔光球", "实心圆", "星芒", "流光", "多边形", "云团"],
                                );
                                changed |= choice_chips(
                                    ui,
                                    "blend_mode",
                                    "混合模式",
                                    &mut sys.blend_mode,
                                    &["相加", "滤色", "正常"],
                                );
                                changed |= studio_slider(ui, "life", "生命周期", &mut sys.life_sec, 0.1, 10.0, |v| format!("{v:.2}s"));
                                changed |= studio_slider(ui, "life_r", "生命随机", &mut sys.life_random, 0.0, 1.0, |v| format!("{:.0}%", v * 100.0));
                                changed |= studio_slider(ui, "sz", "大小", &mut sys.size, 1.0, 220.0, |v| format!("{v:.1}"));
                                changed |= studio_slider(ui, "sz_r", "大小随机", &mut sys.size_random, 0.0, 1.0, |v| format!("{:.0}%", v * 100.0));
                                changed |= studio_slider(ui, "op", "不透明度", &mut sys.opacity, 0.0, 1.0, |v| format!("{:.0}%", v * 100.0));
                                changed |= studio_slider(ui, "feather", "羽化", &mut sys.sphere_feather, 0.0, 1.0, |v| format!("{:.0}%", v * 100.0));
                                changed |= draw_curve_editor(ui, "sz_curve", "大小生命周期曲线", &mut sys.size_curve_pts, MOSSLS.primary);
                                changed |= draw_curve_editor(ui, "op_curve", "不透明度曲线", &mut sys.opacity_curve_pts, Color32::from_rgb(130, 225, 195));
                                changed |= draw_color_ramp_bar(ui, "col_ramp", &mut sys.color_ramp);
                            }
                            _ => {
                                changed |= choice_chips(
                                    ui,
                                    "phys_model",
                                    "物理模型",
                                    &mut sys.physics_model,
                                    &["空气", "反弹"],
                                );
                                changed |= studio_slider(ui, "grav", "重力", &mut sys.gravity, -500.0, 700.0, |v| format!("{v:.0}"));
                                changed |= studio_slider(ui, "drag", "空气阻力", &mut sys.air_resistance, 0.0, 3.0, |v| format!("{v:.2}"));
                                changed |= studio_slider(ui, "wind_x", "风力 X", &mut sys.wind_x, -400.0, 400.0, |v| format!("{v:.0}"));
                                changed |= studio_slider(ui, "wind_y", "风力 Y", &mut sys.wind_y, -400.0, 400.0, |v| format!("{v:.0}"));
                                changed |= studio_slider(ui, "wind_z", "风力 Z", &mut sys.wind_z, -600.0, 600.0, |v| format!("{v:.0}"));
                                changed |= studio_slider(ui, "turb", "湍流强度", &mut sys.turbulence_affect, 0.0, 300.0, |v| format!("{v:.0}"));
                                changed |= studio_slider(ui, "turb_f", "湍流频率", &mut sys.turbulence_freq, 0.1, 4.0, |v| format!("{v:.2}"));
                                if sys.physics_model == 1 {
                                    changed |= studio_slider(ui, "floor_y", "地板高度 Y", &mut sys.floor_y, -400.0, 700.0, |v| format!("{v:.0}"));
                                    changed |= studio_slider(ui, "bounce_r", "弹性系数", &mut sys.bounce_restitution, 0.0, 1.3, |v| format!("{v:.2}"));
                                }
                            }
                        }
                    }
                    _ => {
                        changed |= studio_slider(ui, "cam_fov", "摄像机视场角", &mut self.state.camera_fov, 15.0, 110.0, |v| format!("{v:.0}°"));
                        changed |= studio_slider(ui, "cam_ox", "环绕俯仰 X", &mut self.state.camera_orbit_x, -85.0, 85.0, |v| format!("{v:.0}°"));
                        changed |= studio_slider(ui, "cam_oy", "环绕偏航 Y", &mut self.state.camera_orbit_y, -180.0, 180.0, |v| format!("{v:.0}°"));
                        changed |= studio_slider(ui, "cam_dist", "摄像机距离", &mut self.state.camera_distance, 300.0, 3500.0, |v| format!("{v:.0}"));
                        changed |= ui.checkbox(&mut self.state.dof_enable, "景深虚化 (DOF)").changed();
                        if self.state.dof_enable {
                            changed |= studio_slider(ui, "dof_z", "焦点 Z", &mut self.state.dof_focus_z, -800.0, 800.0, |v| format!("{v:.0}"));
                            changed |= studio_slider(ui, "dof_ap", "光圈强度", &mut self.state.dof_aperture, 0.0, 60.0, |v| format!("{v:.1}"));
                        }
                        changed |= ui.checkbox(&mut self.state.shading_enable, "3D 光照着色").changed();
                        if self.state.shading_enable {
                            changed |= studio_slider(ui, "light_ang", "光照角度", &mut self.state.light_angle, -180.0, 180.0, |v| format!("{v:.0}°"));
                            changed |= studio_slider(ui, "light_el", "光照仰角", &mut self.state.light_elevation, -90.0, 90.0, |v| format!("{v:.0}°"));
                        }
                        changed |= ui.checkbox(&mut self.state.motion_blur_enable, "运动模糊").changed();
                        if self.state.motion_blur_enable {
                            changed |= studio_slider(ui, "shutter", "快门角度", &mut self.state.shutter_angle, 0.0, 360.0, |v| format!("{v:.0}°"));
                        }
                        changed |= ui.checkbox(&mut self.state.render_on_transparent, "仅渲染粒子 (透明背景)").changed();
                        changed |= studio_slider(ui, "global_mix", "全局混合", &mut self.state.mix, 0.0, 1.0, |v| format!("{:.0}%", v * 100.0));
                    }
                }
            });

        if let Some((idx, new_parent)) = parent_change {
            self.state.set_system_parent(idx, new_parent);
            changed = true;
        }
        if changed {
            self.mark_dirty();
        }
    }
}

enum HierarchyAction {
    AddPrimary,
    AddSub(u32),
    Duplicate(usize),
    Delete(usize),
    ToggleEnabled(usize),
    ToggleSolo(usize),
    Move(usize, usize),
}

impl eframe::App for ParticularStudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.poll_ipc(&ctx);

        if ctx.input(|i| i.viewport().close_requested()) && !self.closing {
            self.cancel_and_close(&ctx);
            return;
        }

        // Space toggles play/pause when no text field has focus
        if ctx.memory(|m| m.focused()).is_none() && ctx.input(|i| i.key_pressed(egui::Key::Space)) {
            self.playing = !self.playing;
            self.last_frame_instant = Instant::now();
        }

        // Playback animation tick with optional Loop toggle
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame_instant).as_secs_f64().min(0.1);
        self.last_frame_instant = now;
        if self.playing {
            self.play_time += dt;
            if self.play_time >= self.loop_duration {
                if self.loop_enabled {
                    self.play_time %= self.loop_duration.max(0.1);
                } else {
                    self.play_time = self.loop_duration;
                    self.playing = false;
                }
            }
            self.preview_dirty = true;
            ctx.request_repaint();
        }

        self.push_live_preview_if_due();

        egui::Panel::top("studio_top_bar")
            .exact_size(44.0)
            .frame(
                egui::Frame::NONE
                    .fill(MOSSLS.surface_container_low)
                    .inner_margin(egui::Margin::symmetric(12, 6)),
            )
            .show_inside(ui, |ui| {
                self.draw_top_bar(ui, &ctx);
            });

        egui::Panel::left("studio_left_panel")
            .exact_size(self.left_w)
            .frame(
                egui::Frame::NONE
                    .fill(MOSSLS.surface_container_low)
                    .inner_margin(egui::Margin::symmetric(8, 8)),
            )
            .show_inside(ui, |ui| {
                self.draw_left_presets(ui, &ctx);
            });

        egui::Panel::left("studio_left_res")
            .exact_size(6.0)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(MOSSLS.surface))
            .show_inside(ui, |ui| {
                m3_resize_handle_v(ui, Id::new("left_resize"), &mut self.left_w, 180.0, 380.0, false);
            });

        egui::Panel::right("studio_right_panel")
            .exact_size(self.right_w)
            .frame(
                egui::Frame::NONE
                    .fill(MOSSLS.surface_container_low)
                    .inner_margin(egui::Margin::symmetric(10, 8)),
            )
            .show_inside(ui, |ui| {
                self.draw_right_inspector(ui, &ctx);
            });

        egui::Panel::right("studio_right_res")
            .exact_size(6.0)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(MOSSLS.surface))
            .show_inside(ui, |ui| {
                m3_resize_handle_v(ui, Id::new("right_resize"), &mut self.right_w, 230.0, 420.0, true);
            });

        egui::Panel::bottom("studio_bottom_panel")
            .exact_size(self.bottom_h)
            .frame(
                egui::Frame::NONE
                    .fill(MOSSLS.surface_container)
                    .inner_margin(egui::Margin::symmetric(10, 8)),
            )
            .show_inside(ui, |ui| {
                self.draw_bottom_hierarchy(ui, &ctx);
            });

        egui::Panel::bottom("studio_bottom_res")
            .exact_size(6.0)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(MOSSLS.surface))
            .show_inside(ui, |ui| {
                m3_resize_handle_h(ui, Id::new("bottom_resize"), &mut self.bottom_h, 96.0, 280.0, true);
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(MOSSLS.surface))
            .show_inside(ui, |ui| {
                self.draw_center_viewport(ui, &ctx);
            });
    }
}
