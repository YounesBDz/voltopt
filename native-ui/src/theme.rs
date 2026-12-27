//! VoltOpt v4.1 — Pure Rust Midnight Obsidian-Indigo Glassmorphic Design System
//! Inspired by modern frameless floating-panel performance suites: deep midnight obsidian canvas,
//! detached rounded glass sidebar & main container, violet-to-sky gradient pills, sky-blue
//! segmented tabs, structured data tables, and recessed monospace activity terminal dock.

use std::sync::Arc;

use egui::{
    Color32, ColorImage, CornerRadius, CursorIcon, FontData, FontDefinitions, FontFamily, Frame,
    Margin, Pos2, Rect, Sense, Shadow, Stroke, TextureHandle, TextureOptions, Ui, Vec2, Visuals,
};

use crate::icons::{paint_icon_at, Icon};

#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: Color32,
    pub surface: Color32,
    pub raised: Color32,
    pub recessed: Color32,
    pub table_head: Color32,
    pub border: Color32,
    pub primary: Color32,
    pub accent: Color32,
    pub sky: Color32,
    pub danger: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub text: Color32,
    pub muted: Color32,
    pub is_dark: bool,
}

pub const DARK: Palette = Palette {
    bg: Color32::from_rgb(0x0B, 0x0D, 0x18),
    surface: Color32::from_rgb(0x12, 0x14, 0x24),
    raised: Color32::from_rgb(0x19, 0x1D, 0x32),
    recessed: Color32::from_rgb(0x0D, 0x0F, 0x1B),
    table_head: Color32::from_rgb(0x1D, 0x22, 0x3B),
    border: Color32::from_rgb(0x28, 0x2E, 0x4C),
    primary: Color32::from_rgb(0x7C, 0x5C, 0xFF),
    accent: Color32::from_rgb(0x38, 0xBD, 0xF8),
    sky: Color32::from_rgb(0x29, 0xA8, 0xF6),
    danger: Color32::from_rgb(0xEF, 0x44, 0x44),
    success: Color32::from_rgb(0x22, 0xC5, 0x5E),
    warning: Color32::from_rgb(0xF5, 0x9E, 0x0B),
    text: Color32::from_rgb(0xF8, 0xFA, 0xFC),
    muted: Color32::from_rgb(0x8E, 0x9A, 0xB4),
    is_dark: true,
};

pub const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(0xEE, 0xF2, 0xF9),
    surface: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    raised: Color32::from_rgb(0xF1, 0xF5, 0xFC),
    recessed: Color32::from_rgb(0xE8, 0xEE, 0xF7),
    table_head: Color32::from_rgb(0xE4, 0xEB, 0xF7),
    border: Color32::from_rgb(0xCF, 0xD9, 0xEB),
    primary: Color32::from_rgb(0x6D, 0x48, 0xFF),
    accent: Color32::from_rgb(0x02, 0x84, 0xC7),
    sky: Color32::from_rgb(0x0E, 0xA5, 0xE9),
    danger: Color32::from_rgb(0xDC, 0x26, 0x26),
    success: Color32::from_rgb(0x05, 0x96, 0x69),
    warning: Color32::from_rgb(0xD9, 0x77, 0x06),
    text: Color32::from_rgb(0x0F, 0x17, 0x2A),
    muted: Color32::from_rgb(0x47, 0x55, 0x69),
    is_dark: false,
};

pub fn with_alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    Color32::from_rgb(
        (a.r() as f32 + (b.r() as f32 - a.r() as f32) * t) as u8,
        (a.g() as f32 + (b.g() as f32 - a.g() as f32) * t) as u8,
        (a.b() as f32 + (b.b() as f32 - a.b() as f32) * t) as u8,
    )
}

pub fn setup_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "Inter".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Inter.ttf"
        ))),
    );
    fonts.font_data.insert(
        "Sora".to_owned(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Sora.ttf"
        ))),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, "Inter".to_owned());
    fonts.families.insert(
        FontFamily::Name("Sora".into()),
        vec!["Sora".to_owned(), "Inter".to_owned()],
    );
    ctx.set_fonts(fonts);
}

pub fn sora_font(size: f32) -> egui::FontId {
    egui::FontId::new(size, FontFamily::Name("Sora".into()))
}

pub fn load_logo_texture(ctx: &egui::Context) -> Option<TextureHandle> {
    let bytes = include_bytes!("../../src-tauri/icons/icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let size = [img.width() as usize, img.height() as usize];
    let color_img = ColorImage::from_rgba_unmultiplied(size, img.as_raw());
    Some(ctx.load_texture("voltopt_logo", color_img, TextureOptions::LINEAR))
}

pub fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../../src-tauri/icons/icon.png");
    let img = image::load_from_memory(bytes).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}

pub fn apply_visuals(ctx: &egui::Context, dark: bool) -> Palette {
    let p = if dark { DARK } else { LIGHT };
    let mut v = if dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = p.bg;
    v.window_fill = p.surface;
    v.extreme_bg_color = p.recessed;
    v.faint_bg_color = p.raised;
    v.override_text_color = Some(p.text);
    v.widgets.noninteractive.bg_fill = p.surface;
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.noninteractive.corner_radius = CornerRadius::same(12);
    v.widgets.inactive.bg_fill = p.raised;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.inactive.corner_radius = CornerRadius::same(12);
    v.widgets.hovered.bg_fill = lerp_color(p.raised, p.border, 0.7);
    v.widgets.hovered.bg_stroke = Stroke::new(1.2, p.accent);
    v.widgets.hovered.corner_radius = CornerRadius::same(12);
    v.widgets.active.bg_fill = p.primary;
    v.widgets.active.corner_radius = CornerRadius::same(12);
    v.selection.bg_fill = p.sky;
    v.selection.stroke = Stroke::new(1.2, p.accent);
    ctx.set_visuals(v);
    p
}

/// Paints a subtle radial violet/blue ambient backdrop glow behind the floating glass shells.
pub fn paint_ambient_backdrop(painter: &egui::Painter, rect: Rect, p: Palette) {
    painter.rect_filled(rect, CornerRadius::ZERO, p.bg);
    if !p.is_dark {
        return;
    }
    // Soft ambient top-left violet aurora + top-center sky tint
    let glow_a = Pos2::new(rect.left() + rect.width() * 0.14, rect.top() + 140.0);
    let glow_b = Pos2::new(rect.left() + rect.width() * 0.56, rect.top() + 30.0);
    for (r, a) in [(320.0, 14u8), (210.0, 12u8), (120.0, 10u8)] {
        painter.circle_filled(glow_a, r, with_alpha(p.primary, a));
        painter.circle_filled(glow_b, r * 0.9, with_alpha(p.sky, a.saturating_sub(3)));
    }
}

/// Floating glassmorphic outer shell card (detached Sidebar & Main Content Panel).
pub fn floating_shell_frame(p: Palette) -> Frame {
    Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, with_alpha(p.border, if p.is_dark { 205 } else { 220 })))
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::same(18))
        .shadow(Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(if p.is_dark { 90 } else { 22 }),
        })
}

/// Inner content card with rounded corners and clean hairline border.
pub fn card_frame(p: Palette) -> Frame {
    Frame::new()
        .fill(if p.is_dark {
            Color32::from_rgb(0x16, 0x19, 0x2C)
        } else {
            p.surface
        })
        .stroke(Stroke::new(1.0, with_alpha(p.border, 195)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(16))
        .shadow(Shadow {
            offset: [0, 3],
            blur: 10,
            spread: 0,
            color: Color32::from_black_alpha(if p.is_dark { 45 } else { 14 }),
        })
}

/// Paints a gradient wordmark if needed (kept available for accent headers).
#[allow(dead_code)]
pub fn paint_gradient_wordmark(ui: &mut Ui, brand: &str, subtitle: &str, p: Palette) {
    let chars: Vec<char> = brand.chars().collect();
    let count = chars.len().max(1);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, ch) in chars.iter().enumerate() {
                let t = if count > 1 {
                    i as f32 / (count - 1) as f32
                } else {
                    0.0
                };
                let col = lerp_color(p.primary, p.accent, t);
                ui.label(
                    egui::RichText::new(ch.to_string())
                        .font(sora_font(21.0))
                        .strong()
                        .color(col),
                );
            }
        });
        ui.label(
            egui::RichText::new(subtitle)
                .size(9.5)
                .strong()
                .color(p.muted),
        );
    });
}

/// Pill status chip (like MICROSOFT / UNKNOWN / OPTIMAL / SYSTEM in the reference data table).
pub fn badge_pill(ui: &mut Ui, text: &str, color: Color32) {
    Frame::new()
        .fill(with_alpha(color, 34))
        .stroke(Stroke::new(1.0, with_alpha(color, 115)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(9, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(10.5).strong().color(color));
        });
}

/// Segmented pill tab bar (sky-blue active pill inside recessed track, like OMNIFLOW's switcher).
pub fn segmented_tabs<'a>(
    ui: &mut Ui,
    id_salt: &str,
    items: &[&'a str],
    active: &str,
    p: Palette,
) -> Option<&'a str> {
    let mut clicked = None;
    Frame::new()
        .fill(p.recessed)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for &item in items {
                    let is_act = item == active;
                    let galley = ui.painter().layout_no_wrap(
                        item.to_string(),
                        sora_font(12.0),
                        Color32::WHITE,
                    );
                    let w = (galley.size().x + 26.0).max(76.0);
                    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 30.0), Sense::click());
                    resp.widget_info(|| {
                        egui::WidgetInfo::selected(egui::Role::Button, true, is_act, item)
                    });
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    let hov = ui.ctx().animate_bool_with_time(
                        egui::Id::unique(("vseg_h", id_salt, item)),
                        resp.hovered() || resp.has_focus(),
                        0.12,
                    );
                    let bg = if is_act {
                        p.sky
                    } else if hov > 0.01 {
                        with_alpha(p.raised, (hov * 210.0) as u8)
                    } else {
                        Color32::TRANSPARENT
                    };
                    ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
                    if resp.has_focus() {
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(8),
                            Stroke::new(1.2, p.accent),
                            egui::StrokeKind::Inside,
                        );
                    }
                    let fg = if is_act {
                        Color32::WHITE
                    } else if hov > 0.2 {
                        p.text
                    } else {
                        p.muted
                    };
                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        item,
                        sora_font(12.0),
                        fg,
                    );
                    if resp.clicked() {
                        clicked = Some(item);
                    }
                }
            });
        });
    clicked
}

/// Smooth animated toggle switch painted natively on GPU (zero HTML/CSS).
pub fn toggle_switch(ui: &mut Ui, id_salt: &str, on: bool, enabled: bool, p: Palette) -> egui::Response {
    let desired = Vec2::new(44.0, 24.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::CheckBox, enabled, on, id_salt)
    });
    if response.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let anim = ui.ctx().animate_bool_with_time(
        egui::Id::unique(("volt_sw", id_salt)),
        on,
        0.16,
    );
    let hov = ui.ctx().animate_bool_with_time(
        egui::Id::unique(("volt_sw_h", id_salt)),
        (response.hovered() || response.has_focus()) && enabled,
        0.12,
    );

    let bg = lerp_color(p.recessed, p.sky, anim);
    let bg = if enabled { bg } else { with_alpha(bg, 110) };
    let border = if response.has_focus() {
        p.accent
    } else {
        lerp_color(p.border, p.accent, hov * 0.8 + anim * 0.35)
    };

    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(12), bg);
    painter.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.1, border), egui::StrokeKind::Inside);

    let knob_r = 8.5;
    let x = rect.left() + 12.0 + anim * (rect.width() - 24.0);
    let knob_center = Pos2::new(x, rect.center().y);
    painter.circle_filled(
        Pos2::new(knob_center.x, knob_center.y + 1.0),
        knob_r,
        Color32::from_black_alpha(60),
    );
    painter.circle_filled(knob_center, knob_r, Color32::WHITE);
    response
}

/// Sleek full-pill outlined or filled action button (like "Select Recommended", "Clear Selection", "Uninstall Selected").
#[allow(clippy::too_many_arguments)]
pub fn studio_button(
    ui: &mut Ui,
    id_salt: &str,
    icon: Option<Icon>,
    label: &str,
    accent: Color32,
    filled: bool,
    width: f32,
    height: f32,
    enabled: bool,
    p: Palette,
    tooltip: &str,
) -> egui::Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), sense);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, enabled, label)
    });
    if response.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let hov = ui.ctx().animate_bool_with_time(
        egui::Id::unique(("vbtn_h", id_salt)),
        (response.hovered() || response.has_focus()) && enabled,
        0.14,
    );
    let press = if response.is_pointer_button_down_on() && enabled { 1.0 } else { 0.0 };
    let draw_rect = rect.translate(Vec2::new(0.0, press * 1.0));
    let rad = CornerRadius::same(((height * 0.5).round() as u8).min(20));

    let painter = ui.painter();
    if enabled && (filled || hov > 0.05) {
        painter.rect_filled(
            draw_rect.translate(Vec2::new(0.0, 2.5)),
            rad,
            if filled {
                with_alpha(accent, (52.0 + hov * 36.0) as u8)
            } else {
                Color32::from_black_alpha((32.0 + hov * 24.0) as u8)
            },
        );
    }

    let bg = if !enabled {
        with_alpha(p.raised, 120)
    } else if filled {
        lerp_color(accent, Color32::WHITE, hov * 0.14)
    } else {
        lerp_color(
            if p.is_dark {
                Color32::from_rgb(0x18, 0x1B, 0x2F)
            } else {
                p.raised
            },
            with_alpha(accent, 42),
            hov * 0.85,
        )
    };
    let stroke_col = if !enabled {
        with_alpha(p.border, 110)
    } else if filled {
        lerp_color(accent, Color32::WHITE, hov * 0.25)
    } else if response.has_focus() {
        p.accent
    } else {
        lerp_color(p.border, accent, 0.22 + hov * 0.72)
    };

    painter.rect_filled(draw_rect, rad, bg);
    painter.rect_stroke(draw_rect, rad, Stroke::new(1.1, stroke_col), egui::StrokeKind::Inside);

    let fg = if !enabled {
        p.muted
    } else if filled {
        Color32::WHITE
    } else {
        p.text
    };
    let icon_col = if !enabled {
        p.muted
    } else if filled {
        Color32::WHITE
    } else {
        accent
    };

    if let Some(ico) = icon {
        let ico_rect = Rect::from_center_size(
            Pos2::new(draw_rect.left() + 18.0, draw_rect.center().y),
            Vec2::splat(13.5),
        );
        paint_icon_at(painter, ico_rect, ico, icon_col);
        painter.text(
            Pos2::new(draw_rect.left() + 31.0, draw_rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            sora_font(12.0),
            fg,
        );
    } else {
        painter.text(
            draw_rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            sora_font(12.0),
            fg,
        );
    }

    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Hero violet-to-sky full-pill gradient CTA button (like "Scan Installed Apps" in the reference).
pub fn gradient_button(
    ui: &mut Ui,
    icon: Option<Icon>,
    label: &str,
    width: f32,
    enabled: bool,
    tooltip: &str,
) -> egui::Response {
    let desired = Vec2::new(width, 38.0);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(desired, sense);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::Role::Button, enabled, label)
    });
    if response.hovered() && enabled {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let painter = ui.painter();
    let press = if response.is_pointer_button_down_on() && enabled { 1.0 } else { 0.0 };
    let draw_rect = rect.translate(Vec2::new(0.0, press));
    let pill_r: u8 = 19;

    if enabled {
        painter.rect_filled(
            draw_rect.translate(Vec2::new(0.0, 3.0)),
            CornerRadius::same(pill_r),
            Color32::from_rgba_unmultiplied(0x7C, 0x5C, 0xFF, 72),
        );
    }

    let steps = 28usize;
    let w = draw_rect.width() / steps as f32;
    let boost = if !enabled {
        0.55
    } else if response.hovered() || response.has_focus() {
        1.10
    } else {
        1.0
    };
    for i in 0..steps {
        let t = i as f32 / (steps - 1) as f32;
        let r = ((0x7C as f32 * (1.0 - t) + 0x38 as f32 * t) * boost).min(255.0) as u8;
        let g = ((0x5C as f32 * (1.0 - t) + 0xBD as f32 * t) * boost).min(255.0) as u8;
        let b = ((0xFF as f32 * (1.0 - t) + 0xF8 as f32 * t) * boost).min(255.0) as u8;
        let seg = Rect::from_min_max(
            Pos2::new(draw_rect.left() + i as f32 * w, draw_rect.top()),
            Pos2::new(draw_rect.left() + (i + 1) as f32 * w + 0.8, draw_rect.bottom()),
        );
        let cr = CornerRadius {
            nw: if i == 0 { pill_r } else { 0 },
            sw: if i == 0 { pill_r } else { 0 },
            ne: if i == steps - 1 { pill_r } else { 0 },
            se: if i == steps - 1 { pill_r } else { 0 },
        };
        painter.rect_filled(seg, cr, Color32::from_rgb(r, g, b));
    }

    if response.has_focus() {
        painter.rect_stroke(
            draw_rect,
            CornerRadius::same(pill_r),
            Stroke::new(1.5, Color32::WHITE),
            egui::StrokeKind::Inside,
        );
    }

    let fg = if enabled { Color32::WHITE } else { Color32::from_gray(195) };
    if let Some(ico) = icon {
        let ico_rect = Rect::from_center_size(
            Pos2::new(draw_rect.left() + 20.0, draw_rect.center().y),
            Vec2::splat(14.5),
        );
        paint_icon_at(painter, ico_rect, ico, fg);
        painter.text(
            Pos2::new(draw_rect.left() + 35.0, draw_rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            sora_font(12.5),
            fg,
        );
    } else {
        painter.text(
            draw_rect.center(),
            egui::Align2::CENTER_CENTER,
            label,
            sora_font(12.5),
            fg,
        );
    }

    if tooltip.is_empty() {
        response
    } else {
        response.on_hover_text(tooltip)
    }
}

/// Paints a structured dark-indigo table header strip (matching the reference table header).
pub fn paint_table_header(ui: &mut Ui, columns: &[(&str, f32)], p: Palette) {
    let w = ui.available_width().max(200.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 32.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(
        rect,
        CornerRadius {
            nw: 10,
            ne: 10,
            sw: 0,
            se: 0,
        },
        p.table_head,
    );
    painter.line_segment(
        [Pos2::new(rect.left(), rect.bottom()), Pos2::new(rect.right(), rect.bottom())],
        Stroke::new(1.0, p.border),
    );
    let mut x = rect.left() + 14.0;
    for &(title, frac) in columns {
        painter.text(
            Pos2::new(x, rect.center().y),
            egui::Align2::LEFT_CENTER,
            title,
            sora_font(11.5),
            p.text,
        );
        x += (w - 28.0) * frac;
    }
}

/// Paints a recessed monospace terminal log box (like the bottom console in the reference screenshot).
pub fn paint_terminal_box(ui: &mut Ui, entries: &[(String, String, String, Color32)], p: Palette) {
    Frame::new()
        .fill(p.recessed)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if entries.is_empty() {
                ui.label(
                    egui::RichText::new("[Ready] VoltOpt engine online — zero background telemetry.")
                        .monospace()
                        .size(11.5)
                        .color(p.muted),
                );
            } else {
                for (ts, tag, msg, col) in entries.iter().rev().take(3).rev() {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!("[{ts}] [{tag}] {msg}"))
                                .monospace()
                                .size(11.5)
                                .color(*col),
                        )
                        .truncate(),
                    );
                }
            }
        });
}

/// Paints a circular Gaming Readiness Score Ring (0..=100) with subtle aura.
pub fn paint_score_ring(ui: &mut Ui, score: u32, p: Palette) {
    let size = 90.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let painter = ui.painter();
    let center = rect.center();
    let radius = size * 0.41;

    let ring_col = if score >= 75 {
        p.success
    } else if score >= 45 {
        p.accent
    } else {
        p.warning
    };

    painter.circle_stroke(center, radius, Stroke::new(11.0, with_alpha(ring_col, 24)));
    painter.circle_stroke(center, radius, Stroke::new(7.0, p.raised));

    let frac = (score.min(100) as f32) / 100.0;
    let segs = 48usize;
    let active_segs = ((segs as f32) * frac).round() as usize;

    if active_segs > 0 {
        let mut pts = Vec::with_capacity(active_segs + 1);
        for i in 0..=active_segs {
            let a = -std::f32::consts::FRAC_PI_2
                + (i as f32 / segs as f32) * std::f32::consts::TAU;
            pts.push(Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin()));
        }
        painter.add(egui::Shape::line(pts, Stroke::new(7.0, ring_col)));
    }

    painter.text(
        Pos2::new(center.x, center.y - 6.0),
        egui::Align2::CENTER_CENTER,
        format!("{score}%"),
        sora_font(18.5),
        p.text,
    );
    painter.text(
        Pos2::new(center.x, center.y + 13.0),
        egui::Align2::CENTER_CENTER,
        "READY",
        egui::FontId::proportional(9.5),
        p.muted,
    );
}

/// Paints a smooth progress bar with rounded corners.
pub fn paint_bar(ui: &mut Ui, frac: f32, color: Color32, p: Palette) {
    let desired = Vec2::new(ui.available_width().max(60.0), 7.0);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(4), p.recessed);
    let w = (rect.width() * frac.clamp(0.0, 1.0)).max(0.0);
    if w > 1.0 {
        let fill = Rect::from_min_size(rect.min, Vec2::new(w, rect.height()));
        painter.rect_filled(fill, CornerRadius::same(4), color);
    }
}

/// Paints a dual-series CPU (violet) + RAM (sky-emerald) live performance chart with grid & scale labels.
pub fn paint_dual_chart(ui: &mut Ui, cpu: &[f32], ram: &[f32], height: f32, p: Palette) {
    let desired = Vec2::new(ui.available_width().max(240.0), height);
    let (rect, _) = ui.allocate_exact_size(desired, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(12), p.recessed);
    painter.rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, p.border), egui::StrokeKind::Inside);

    for (frac, lbl) in [(0.25f32, "25%"), (0.5, "50%"), (0.75, "75%")] {
        let y = rect.bottom() - rect.height() * frac;
        painter.line_segment(
            [Pos2::new(rect.left() + 34.0, y), Pos2::new(rect.right() - 8.0, y)],
            Stroke::new(1.0, with_alpha(p.border, 145)),
        );
        painter.text(
            Pos2::new(rect.left() + 6.0, y),
            egui::Align2::LEFT_CENTER,
            lbl,
            egui::FontId::proportional(9.5),
            p.muted,
        );
    }

    let draw_series = |data: &[f32], col: Color32| {
        if data.len() < 2 {
            return;
        }
        let n = data.len();
        let pad_l = 36.0;
        let pad_r = 10.0;
        let pad_v = 10.0;
        let w = (rect.width() - pad_l - pad_r).max(1.0);
        let h = (rect.height() - pad_v * 2.0).max(1.0);
        let pts: Vec<Pos2> = data
            .iter()
            .enumerate()
            .map(|(i, &val)| {
                let x = rect.left() + pad_l + (i as f32 / (n - 1) as f32) * w;
                let y = rect.bottom() - pad_v - (val.clamp(0.0, 100.0) / 100.0) * h;
                Pos2::new(x, y)
            })
            .collect();
        painter.add(egui::Shape::line(pts.clone(), Stroke::new(4.5, with_alpha(col, 32))));
        painter.add(egui::Shape::line(pts, Stroke::new(2.0, col)));
    };

    draw_series(cpu, p.primary);
    draw_series(ram, p.accent);
}
