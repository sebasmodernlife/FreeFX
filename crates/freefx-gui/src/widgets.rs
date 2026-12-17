use std::f32::consts::PI;

use egui::{Color32, Pos2, Rect, Response, Sense, Stroke, Ui, Vec2, pos2, vec2};

use crate::theme::{ACCENT_CRIMSON, ACCENT_EMERALD, ACCENT_GOLD, BORDER_SUBTLE, TEXT_MUTED, TEXT_PRIMARY};

/// Custom studio rotary knob with arc indicator, vertical drag, Shift fine-tune, and double-click reset.
pub fn rotary_knob(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    default_val: f32,
    accent: Color32,
    diameter: f32,
    unit: &str,
) -> Response {
    let min = *range.start();
    let max = *range.end();
    let span = (max - min).max(1e-6);

    let mut changed = false;
    let resp = ui
        .vertical_centered(|ui| {
            let (rect, mut response) =
                ui.allocate_exact_size(vec2(diameter + 8.0, diameter + 8.0), Sense::click_and_drag());

            if response.double_clicked() {
                *value = default_val.clamp(min, max);
                changed = true;
            } else if response.dragged() {
                let delta = -response.drag_delta().y;
                let fine = if ui.input(|i| i.modifiers.shift) {
                    0.2
                } else {
                    1.0
                };
                let speed = span / 160.0 * fine;
                *value = (*value + delta * speed).clamp(min, max);
                changed = true;
            }

            if changed {
                response.mark_changed();
            }

            let norm = ((*value - min) / span).clamp(0.0, 1.0);
            let painter = ui.painter();
            let center = rect.center();
            let radius = diameter * 0.46;

            // Start angle at 135 deg (bottom-left), sweep 270 deg clockwise to 45 deg (bottom-right)
            let start_angle = 0.75 * PI;
            let sweep = 1.5 * PI;
            let current_angle = start_angle + norm * sweep;

            // Background track arc
            draw_arc(
                painter,
                center,
                radius + 4.0,
                start_angle,
                start_angle + sweep,
                Stroke::new(3.0_f32, Color32::from_rgb(38, 44, 56)),
            );

            // Active value arc
            if norm > 0.005 {
                draw_arc(
                    painter,
                    center,
                    radius + 4.0,
                    start_angle,
                    current_angle,
                    Stroke::new(3.2_f32, accent),
                );
            }

            // Outer metallic ring
            painter.circle(
                center,
                radius,
                Color32::from_rgb(24, 28, 36),
                Stroke::new(1.5_f32, if response.hovered() || response.dragged() { accent } else { BORDER_SUBTLE }),
            );

            // Inner machined cap
            painter.circle_filled(center, radius * 0.78, Color32::from_rgb(35, 40, 50));
            painter.circle_stroke(
                center,
                radius * 0.78,
                Stroke::new(1.0_f32, Color32::from_rgb(56, 63, 78)),
            );

            // Pointer line
            let inner_p = pos2(
                center.x + current_angle.cos() * (radius * 0.28),
                center.y + current_angle.sin() * (radius * 0.28),
            );
            let outer_p = pos2(
                center.x + current_angle.cos() * (radius * 0.86),
                center.y + current_angle.sin() * (radius * 0.86),
            );
            painter.line_segment([inner_p, outer_p], Stroke::new(2.4_f32, accent));

            // Label
            ui.label(
                egui::RichText::new(label)
                    .size(11.0)
                    .strong()
                    .color(TEXT_PRIMARY),
            );

            // Value text
            let val_text = if span >= 100.0 {
                format!("{:.0}{}", *value, unit)
            } else if span >= 10.0 {
                format!("{:.1}{}", *value, unit)
            } else {
                format!("{:.2}{}", *value, unit)
            };
            ui.label(egui::RichText::new(val_text).size(10.0).color(TEXT_MUTED));

            response
        })
        .inner;

    resp
}

fn draw_arc(
    painter: &egui::Painter,
    center: Pos2,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    stroke: Stroke,
) {
    let steps = 28;
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let a = start_angle + t * (end_angle - start_angle);
        points.push(pos2(center.x + a.cos() * radius, center.y + a.sin() * radius));
    }
    painter.add(egui::Shape::line(points, stroke));
}

/// Glowing LED power/bypass button
pub fn led_toggle(ui: &mut Ui, enabled: &mut bool, on_color: Color32, label: &str) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let (rect, resp) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::click());
        if resp.clicked() {
            *enabled = !*enabled;
            changed = true;
        }
        let center = rect.center();
        let painter = ui.painter();
        if *enabled {
            painter.circle_filled(
                center,
                7.5,
                Color32::from_rgba_unmultiplied(on_color.r(), on_color.g(), on_color.b(), 55),
            );
            painter.circle_filled(center, 4.8, on_color);
            painter.circle_filled(center + vec2(-1.2, -1.2), 1.4, Color32::WHITE);
        } else {
            painter.circle_filled(center, 4.8, Color32::from_rgb(48, 52, 62));
            painter.circle_stroke(center, 4.8, Stroke::new(1.0_f32, BORDER_SUBTLE));
        }

        if !label.is_empty() {
            let lbl_resp = ui.add(
                egui::Label::new(
                    egui::RichText::new(label)
                        .size(11.5)
                        .strong()
                        .color(if *enabled { TEXT_PRIMARY } else { TEXT_MUTED }),
                )
                .sense(Sense::click()),
            );
            if lbl_resp.clicked() {
                *enabled = !*enabled;
                changed = true;
            }
        }
    });
    changed
}

/// Vertical studio peak level meter (0.0 to 1.0 linear)
pub fn peak_meter(ui: &mut Ui, level: f32, size: Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, 3.0, Color32::from_rgb(10, 12, 16));
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0_f32, BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );

    // Convert linear peak to perceptual dB fraction (-60dB to 0dB)
    let db = if level > 1e-5 {
        20.0 * level.log10()
    } else {
        -60.0
    };
    let frac = ((db + 60.0) / 60.0).clamp(0.0, 1.0);

    let segments = 14;
    let pad = 2.0;
    let inner = rect.shrink(pad);
    let seg_h = (inner.height() - (segments - 1) as f32 * 1.5) / segments as f32;

    for i in 0..segments {
        let seg_frac = (i as f32 + 1.0) / segments as f32;
        let lit = frac >= seg_frac - 0.04;
        let y_bottom = inner.bottom() - i as f32 * (seg_h + 1.5);
        let seg_rect = Rect::from_min_max(
            pos2(inner.left(), y_bottom - seg_h),
            pos2(inner.right(), y_bottom),
        );
        let base_color = if seg_frac > 0.88 {
            ACCENT_CRIMSON
        } else if seg_frac > 0.70 {
            ACCENT_GOLD
        } else {
            ACCENT_EMERALD
        };
        let col = if lit {
            base_color
        } else {
            Color32::from_rgba_unmultiplied(base_color.r(), base_color.g(), base_color.b(), 28)
        };
        painter.rect_filled(seg_rect, 1.0, col);
    }
}
