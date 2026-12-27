//! GPU-painted crisp vector icons for VoltOpt Pure Rust Native UI (zero external icon fonts).

use egui::{Color32, CornerRadius, Pos2, Rect, Stroke, Ui, Vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Dashboard,
    Monitor,
    Audit,
    Gaming,
    Benchmarks,
    Tweaks,
    Ram,
    Startup,
    Cleaner,
    Processes,
    Hardware,
    Network,
    Storage,
    Security,
    Drivers,
    Restore,
    Tools,
    Settings,
    Bolt,
    Refresh,
    Sun,
    Moon,
    Check,
    Warn,
    Trash,
    Shield,
    Folder,
    Stop,
}

pub fn paint_icon(ui: &mut Ui, icon: Icon, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    paint_icon_at(ui.painter(), rect, icon, color);
}

pub fn paint_icon_at(painter: &egui::Painter, rect: Rect, icon: Icon, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let stroke = Stroke::new((s * 0.11).clamp(1.2, 2.0), color);
    let r = s * 0.36;

    match icon {
        Icon::Dashboard => {
            let g = s * 0.08;
            let half = s * 0.38;
            let tl = Rect::from_min_max(Pos2::new(c.x - half, c.y - half), Pos2::new(c.x - g, c.y - g));
            let tr = Rect::from_min_max(Pos2::new(c.x + g, c.y - half), Pos2::new(c.x + half, c.y - g));
            let bl = Rect::from_min_max(Pos2::new(c.x - half, c.y + g), Pos2::new(c.x - g, c.y + half));
            let br = Rect::from_min_max(Pos2::new(c.x + g, c.y + g), Pos2::new(c.x + half, c.y + half));
            for q in [tl, tr, bl, br] {
                painter.rect_stroke(q, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            }
        }
        Icon::Monitor => {
            let pts = vec![
                Pos2::new(c.x - r * 1.15, c.y),
                Pos2::new(c.x - r * 0.5, c.y),
                Pos2::new(c.x - r * 0.2, c.y - r * 0.8),
                Pos2::new(c.x + r * 0.2, c.y + r * 0.8),
                Pos2::new(c.x + r * 0.5, c.y),
                Pos2::new(c.x + r * 1.15, c.y),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::Audit => {
            let box_r = Rect::from_center_size(c, Vec2::new(s * 0.64, s * 0.78));
            painter.rect_stroke(box_r, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            for dy in [-0.14, 0.04, 0.22] {
                painter.line_segment(
                    [Pos2::new(c.x - r * 0.55, c.y + s * dy), Pos2::new(c.x + r * 0.55, c.y + s * dy)],
                    stroke,
                );
            }
        }
        Icon::Gaming => {
            let body = Rect::from_center_size(c, Vec2::new(s * 0.84, s * 0.52));
            painter.rect_stroke(body, CornerRadius::same(5), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(c.x - r * 0.65, c.y), Pos2::new(c.x - r * 0.2, c.y)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - r * 0.42, c.y - r * 0.22), Pos2::new(c.x - r * 0.42, c.y + r * 0.22)],
                stroke,
            );
            painter.circle_filled(Pos2::new(c.x + r * 0.35, c.y - r * 0.12), s * 0.06, color);
            painter.circle_filled(Pos2::new(c.x + r * 0.6, c.y + r * 0.12), s * 0.06, color);
        }
        Icon::Benchmarks => {
            let bw = s * 0.16;
            for (dx, h) in [(-0.28, 0.35), (0.0, 0.72), (0.28, 0.54)] {
                let bar = Rect::from_min_max(
                    Pos2::new(c.x + s * dx - bw * 0.5, c.y + r - s * h),
                    Pos2::new(c.x + s * dx + bw * 0.5, c.y + r),
                );
                painter.rect_filled(bar, CornerRadius::same(2), color);
            }
        }
        Icon::Tweaks => {
            for (dy, knob_x) in [(-0.22, -0.14), (0.0, 0.18), (0.22, -0.05)] {
                let y = c.y + s * dy;
                painter.line_segment([Pos2::new(c.x - r, y), Pos2::new(c.x + r, y)], stroke);
                painter.circle_filled(Pos2::new(c.x + s * knob_x, y), s * 0.09, color);
            }
        }
        Icon::Ram => {
            let body = Rect::from_center_size(c, Vec2::new(s * 0.82, s * 0.46));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            for dx in [-0.22, 0.0, 0.22] {
                painter.line_segment(
                    [Pos2::new(c.x + s * dx, body.bottom()), Pos2::new(c.x + s * dx, body.bottom() + s * 0.14)],
                    stroke,
                );
            }
        }
        Icon::Startup => {
            painter.circle_stroke(c, r * 0.88, stroke);
            painter.line_segment([Pos2::new(c.x, c.y - r * 1.1), Pos2::new(c.x, c.y)], stroke);
        }
        Icon::Cleaner | Icon::Trash => {
            let lid_y = c.y - r * 0.65;
            painter.line_segment([Pos2::new(c.x - r * 0.9, lid_y), Pos2::new(c.x + r * 0.9, lid_y)], stroke);
            let bin = Rect::from_min_max(
                Pos2::new(c.x - r * 0.65, lid_y),
                Pos2::new(c.x + r * 0.65, c.y + r * 0.9),
            );
            painter.rect_stroke(bin, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
        }
        Icon::Processes => {
            for dy in [-0.24, 0.0, 0.24] {
                let y = c.y + s * dy;
                painter.circle_filled(Pos2::new(c.x - r * 0.85, y), s * 0.06, color);
                painter.line_segment([Pos2::new(c.x - r * 0.45, y), Pos2::new(c.x + r, y)], stroke);
            }
        }
        Icon::Hardware => {
            let chip = Rect::from_center_size(c, Vec2::splat(s * 0.52));
            painter.rect_stroke(chip, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            for off in [-0.14, 0.14] {
                painter.line_segment([Pos2::new(c.x + s * off, chip.top() - s * 0.14), Pos2::new(c.x + s * off, chip.top())], stroke);
                painter.line_segment([Pos2::new(c.x + s * off, chip.bottom()), Pos2::new(c.x + s * off, chip.bottom() + s * 0.14)], stroke);
                painter.line_segment([Pos2::new(chip.left() - s * 0.14, c.y + s * off), Pos2::new(chip.left(), c.y + s * off)], stroke);
                painter.line_segment([Pos2::new(chip.right(), c.y + s * off), Pos2::new(chip.right() + s * 0.14, c.y + s * off)], stroke);
            }
        }
        Icon::Network => {
            painter.circle_filled(Pos2::new(c.x, c.y + r * 0.72), s * 0.08, color);
            for rad in [r * 0.65, r * 1.05] {
                let pts: Vec<Pos2> = (0..=8)
                    .map(|i| {
                        let a = -std::f32::consts::FRAC_PI_4 - (i as f32 / 8.0) * std::f32::consts::FRAC_PI_2;
                        Pos2::new(c.x + rad * a.cos(), c.y + r * 0.72 + rad * a.sin())
                    })
                    .collect();
                painter.add(egui::Shape::line(pts, stroke));
            }
        }
        Icon::Storage => {
            let drv = Rect::from_center_size(c, Vec2::new(s * 0.78, s * 0.56));
            painter.rect_stroke(drv, CornerRadius::same(3), stroke, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(drv.left(), c.y + s * 0.06), Pos2::new(drv.right(), c.y + s * 0.06)], stroke);
            painter.circle_filled(Pos2::new(drv.right() - s * 0.14, drv.bottom() - s * 0.12), s * 0.05, color);
        }
        Icon::Security | Icon::Shield => {
            let pts = vec![
                Pos2::new(c.x, c.y - r * 1.05),
                Pos2::new(c.x + r * 0.85, c.y - r * 0.65),
                Pos2::new(c.x + r * 0.75, c.y + r * 0.25),
                Pos2::new(c.x, c.y + r * 1.05),
                Pos2::new(c.x - r * 0.75, c.y + r * 0.25),
                Pos2::new(c.x - r * 0.85, c.y - r * 0.65),
                Pos2::new(c.x, c.y - r * 1.05),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::Drivers => {
            let card = Rect::from_center_size(c, Vec2::new(s * 0.78, s * 0.66));
            painter.rect_stroke(card, CornerRadius::same(3), stroke, egui::StrokeKind::Inside);
            painter.line_segment([Pos2::new(c.x - r * 0.6, c.y - r * 0.25), Pos2::new(c.x + r * 0.6, c.y - r * 0.25)], stroke);
            painter.line_segment([Pos2::new(c.x - r * 0.6, c.y + r * 0.2), Pos2::new(c.x + r * 0.2, c.y + r * 0.2)], stroke);
        }
        Icon::Restore | Icon::Refresh => {
            let pts: Vec<Pos2> = (0..=14)
                .map(|i| {
                    let a = -0.3 + (i as f32 / 14.0) * (std::f32::consts::TAU * 0.78);
                    Pos2::new(c.x + r * 0.85 * a.cos(), c.y + r * 0.85 * a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(pts, stroke));
            let tip = Pos2::new(c.x + r * 0.85, c.y - r * 0.25);
            painter.line_segment([tip, Pos2::new(tip.x - r * 0.35, tip.y - r * 0.1)], stroke);
            painter.line_segment([tip, Pos2::new(tip.x - r * 0.05, tip.y - r * 0.4)], stroke);
        }
        Icon::Tools => {
            painter.line_segment(
                [Pos2::new(c.x - r * 0.8, c.y + r * 0.8), Pos2::new(c.x + r * 0.75, c.y - r * 0.75)],
                stroke,
            );
            painter.circle_stroke(Pos2::new(c.x + r * 0.55, c.y - r * 0.55), r * 0.38, stroke);
        }
        Icon::Settings => {
            painter.circle_stroke(c, r * 0.42, stroke);
            painter.circle_stroke(c, r * 0.88, Stroke::new(stroke.width * 0.85, color));
        }
        Icon::Bolt => {
            let pts = vec![
                Pos2::new(c.x + r * 0.15, c.y - r * 1.05),
                Pos2::new(c.x - r * 0.65, c.y + r * 0.1),
                Pos2::new(c.x + r * 0.05, c.y + r * 0.1),
                Pos2::new(c.x - r * 0.15, c.y + r * 1.05),
                Pos2::new(c.x + r * 0.65, c.y - r * 0.1),
                Pos2::new(c.x - r * 0.05, c.y - r * 0.1),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Sun => {
            painter.circle_stroke(c, r * 0.48, stroke);
            for i in 0..8 {
                let a = (i as f32 / 8.0) * std::f32::consts::TAU;
                painter.line_segment(
                    [
                        Pos2::new(c.x + r * 0.75 * a.cos(), c.y + r * 0.75 * a.sin()),
                        Pos2::new(c.x + r * 1.05 * a.cos(), c.y + r * 1.05 * a.sin()),
                    ],
                    stroke,
                );
            }
        }
        Icon::Moon => {
            painter.circle_stroke(c, r * 0.82, stroke);
            painter.circle_filled(Pos2::new(c.x + r * 0.35, c.y - r * 0.25), r * 0.52, Color32::from_rgba_unmultiplied(0, 0, 0, 0));
        }
        Icon::Check => {
            let pts = vec![
                Pos2::new(c.x - r * 0.8, c.y),
                Pos2::new(c.x - r * 0.15, c.y + r * 0.65),
                Pos2::new(c.x + r * 0.85, c.y - r * 0.65),
            ];
            painter.add(egui::Shape::line(pts, stroke));
        }
        Icon::Warn => {
            let pts = vec![
                Pos2::new(c.x, c.y - r * 0.95),
                Pos2::new(c.x + r * 0.95, c.y + r * 0.85),
                Pos2::new(c.x - r * 0.95, c.y + r * 0.85),
                Pos2::new(c.x, c.y - r * 0.95),
            ];
            painter.add(egui::Shape::line(pts, stroke));
            painter.line_segment([Pos2::new(c.x, c.y - r * 0.3), Pos2::new(c.x, c.y + r * 0.25)], stroke);
            painter.circle_filled(Pos2::new(c.x, c.y + r * 0.55), s * 0.06, color);
        }
        Icon::Folder => {
            let body = Rect::from_min_max(
                Pos2::new(c.x - r * 0.95, c.y - r * 0.4),
                Pos2::new(c.x + r * 0.95, c.y + r * 0.85),
            );
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Inside);
            painter.line_segment(
                [Pos2::new(c.x - r * 0.95, c.y - r * 0.4), Pos2::new(c.x - r * 0.7, c.y - r * 0.8)],
                stroke,
            );
            painter.line_segment(
                [Pos2::new(c.x - r * 0.7, c.y - r * 0.8), Pos2::new(c.x - r * 0.1, c.y - r * 0.8)],
                stroke,
            );
        }
        Icon::Stop => {
            let sq = Rect::from_center_size(c, Vec2::splat(s * 0.54));
            painter.rect_filled(sq, CornerRadius::same(2), color);
        }
    }
}
