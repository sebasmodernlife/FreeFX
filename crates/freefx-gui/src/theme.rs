use egui::{Color32, CornerRadius, Stroke, Style, Visuals};

pub const BG_DARK: Color32 = Color32::from_rgb(13, 15, 19);
pub const PANEL_BG: Color32 = Color32::from_rgb(22, 26, 33);
pub const PANEL_ELEVATED: Color32 = Color32::from_rgb(30, 35, 44);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(46, 53, 66);
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 240, 246);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(142, 152, 168);

pub const ACCENT_GOLD: Color32 = Color32::from_rgb(245, 166, 35);
pub const ACCENT_CYAN: Color32 = Color32::from_rgb(34, 211, 238);
pub const ACCENT_EMERALD: Color32 = Color32::from_rgb(16, 185, 129);
pub const ACCENT_CRIMSON: Color32 = Color32::from_rgb(239, 68, 68);
pub const ACCENT_VIOLET: Color32 = Color32::from_rgb(168, 85, 247);
pub const ACCENT_BLUE: Color32 = Color32::from_rgb(59, 130, 246);

pub fn apply_studio_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.panel_fill = BG_DARK;
    visuals.window_fill = PANEL_BG;
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.extreme_bg_color = Color32::from_rgb(9, 11, 14);
    visuals.faint_bg_color = PANEL_ELEVATED;

    visuals.widgets.noninteractive.bg_fill = PANEL_BG;
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);

    visuals.widgets.inactive.bg_fill = PANEL_ELEVATED;
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 49, 62);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.2_f32, Color32::WHITE);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, ACCENT_GOLD);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = Color32::from_rgb(52, 60, 76);
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, Color32::WHITE);
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, ACCENT_GOLD);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(245, 166, 35, 55);
    visuals.selection.stroke = Stroke::new(1.0_f32, ACCENT_GOLD);

    let mut style = Style::default();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    ctx.set_style(style);
}
